#!/usr/bin/env python3
"""Normalise the ``ipx95_td`` extraction for cpp2rust.

``TIBERIANDAWN/IPX95.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit is 33 live lines whose only external names are ``BOOL`` and
``__stdcall`` -- both spellings, not behaviour. So the closure is two words and the
module is fifteen constant-returning functions.

And it is a *complete* unit, not a slice. The shipped source defines exactly the
five ``IPX_*`` wrappers plus the ten ``extern "C"`` stubs that stand in for the
Win95 IPX API, and every one of them survives the preprocessor. The file's own
comment says what it is -- "Stub in old IPX here ST - 12/20/2018" -- the path the
game takes when the IPX protocol is unavailable, compiled in.

So the pre-pass routes ``function.h`` at ``ipx95tdstub.h``, which supplies the two
words, and asserts that all fifteen functions survive and that neither the
umbrella nor ``<windows.h>`` is reached. This is the sixth ``function.h`` unit to
migrate and the first whose closure is *only* spellings -- the module's whole
behaviour is its constants.

Usage: prepare_ipx95_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ipx95_td"

SPELLINGS = ("BOOL", "__stdcall")

# The fifteen functions the shipped source defines: the five `IPX_*` wrappers and
# the ten `extern "C"` stubs that stand in for the Win95 IPX API.
FUNCTIONS = (
    "IPX_Initialise",
    "IPX_Get_Outstanding_Buffer95",
    "IPX_Shut_Down95",
    "IPX_Send_Packet95",
    "IPX_Broadcast_Packet95",
    "IPX_Start_Listening95",
    "IPX_Open_Socket95",
    "IPX_Close_Socket95",
    "IPX_Get_Connection_Number95",
    "IPX_Get_Local_Target95",
    "IPX_Open_Socket",
    "IPX_Close_Socket",
    "IPX_Get_Connection_Number",
    "IPX_Broadcast_Packet",
    "IPX_Get_Local_Target",
)


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    """What the compiler sees, which is the only way to know the closure."""
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", str(path)],
        capture_output=True, text=True, errors="replace", timeout=120)
    return out.stdout if out.returncode == 0 else ""


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_ipx95_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("ipx95_td.cpp", "ipx95_td.h", "ipx95tdstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_ipx95_td: %s is missing" % (root / name))

    cpp = root / "ipx95_td.cpp"
    text = cpp.read_text()
    if '#include\t"function.h"' in text:
        text = text.replace('#include\t"function.h"',
                            '#include "ipx95tdstub.h"', 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"',
                            '#include "ipx95tdstub.h"', 1)
    # The extracted header carries the unit suffix; route the pristine
    # `#include "ipx95.h"` at it (idempotent once prepared).
    text = text.replace('#include "ipx95.h"', '#include "ipx95_td.h"')
    cpp.write_text(text)

    # `ipx95_td.h` spells `BOOL` before the class, and it has no includes of its own
    # -- so the stub has to be in front of it, the way `facing.h` and `intro.h`
    # are.
    header = root / "ipx95_td.h"
    htext = header.read_text()
    # The shipped header has no include guard, so the insert goes in front of the
    # `extern "C"` block rather than after a `#ifndef`.
    if '#include "ipx95tdstub.h"' not in htext:
        htext = htext.replace('extern "C"{',
                              '// The two spellings the umbrella `function.h` '
                              'used to supply.\n'
                              '#include "ipx95tdstub.h"\n\n'
                              'extern "C"{', 1)
        if '#include "ipx95tdstub.h"' not in htext:
            raise SystemExit(
                "prepare_ipx95_td: could not route ipx95_td.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("ipx95_td.cpp", "ipx95_td.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "windows.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_ipx95_td: %s still includes %s" % (name, bad))

    # The two spellings are still reached, and all fifteen functions are still
    # there -- measured against the preprocessed output, which is the check that
    # found them.
    live = preprocess(root / "ipx95_td.cpp")
    source = (root / "ipx95_td.cpp").read_text(errors="replace")
    # `__stdcall` is a macro, so it never survives preprocessing -- its use sites
    # expand in place -- and it is checked in the source instead. `BOOL` is a
    # typedef, so it does survive and is checked in the output.
    for name in SPELLINGS:
        haystack = source if name == "__stdcall" else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_ipx95_td: the spelling `%s` is no longer reached, so the "
                "closure no longer matches what the shipped unit used" % name)
    missing = [f for f in FUNCTIONS if f not in live]
    if missing:
        raise SystemExit(
            "prepare_ipx95_td: %d of the 15 functions are missing (%s), so the unit "
            "is not the one the tree ships" % (len(missing), ", ".join(missing[:4])))
    print("prepare_ipx95_td: function.h routed at the two-word closure stub (%s); all "
          "15 functions survive" % ", ".join(SPELLINGS))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())