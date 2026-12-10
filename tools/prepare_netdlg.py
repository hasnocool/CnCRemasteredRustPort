#!/usr/bin/env python3
"""Normalise the ``netdlg`` extraction for cpp2rust.

``REDALERT/NETDLG.CPP`` (7843 lines) includes ``function.h``, the umbrella
that pulls in the whole object model. Measured with
``tools/measure_units.py --defines shipped REDALERT/NETDLG.CPP``: **6 own
live lines**, and the only ``*Class`` name reached is ``IPXAddressClass``.

The six live lines are the ``//PG`` stubs at the top of the shipped file
(lines 109-114): ``Destroy_Connection`` (empty body) and five predicates
that all ``return false`` -- ``Process_Global_Packet``,
``Client_Remote_Connect``, ``Server_Remote_Connect``, ``Init_Network`` and
``Remote_Connect``. Everything from line 116 (`#if (0) //PG`) to EOF is
compiled out of every build. The extraction keeps that body verbatim (as
`intro.cpp` keeps its `#if (0)` blocks) and the translation carries only
the six live definitions; resurrecting the dead body would invent behaviour
the shipped game does not have.

What the pre-pass does:

1. routes ``function.h`` at ``netdlg.h`` (the six declarations, from
   ``FUNCTION.H``'s NETDLG.CPP block and ``EXTERNS.H``) plus
   ``netdlgstub.h``, which forward-declares the two pointer-only types the
   live lines name -- ``GlobalPacketType`` (``SESSION.H:339``) and
   ``IPXAddressClass`` (``IPXADDR.H:50``). Neither is ever dereferenced, so
   the forward declarations are the whole closure;
2. asserts no ``function.h`` include survives and all six functions plus
   both closure type names are still reached in the preprocessed output.

Idempotent: it rewrites the checked-in extraction in place.

Usage: prepare_netdlg.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "netdlg"

STUB = '#include "netdlg.h"\n#include "netdlgstub.h"'
UMBRELLA = '#include "function.h"'

FUNCTIONS = (
    "Destroy_Connection",
    "Process_Global_Packet",
    "Client_Remote_Connect",
    "Server_Remote_Connect",
    "Init_Network",
    "Remote_Connect",
)

SUPPLIED = {
    "GlobalPacketType": "SESSION.H",
    "IPXAddressClass": "IPXADDR.H",
}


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
        print("prepare_netdlg: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("netdlg.cpp", "netdlg.h", "netdlgstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_netdlg: %s is missing" % (root / name))

    cpp = root / "netdlg.cpp"
    text = cpp.read_text(encoding="latin-1")
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
        cpp.write_text(text, encoding="latin-1")

    # Nothing the translation cannot carry may survive.
    for name in ("netdlg.cpp", "netdlg.h", "netdlgstub.h"):
        body = strip_comments((root / name).read_text(encoding="latin-1"))
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_netdlg: %s still includes %s" % (name, bad))

    # The closure names and all six live functions are still reached --
    # measured against the preprocessed output, which is the check that
    # found them in the first place. The `#if (0)` body contributes nothing.
    live = preprocess(root / "netdlg.cpp")
    if not live:
        raise SystemExit("prepare_netdlg: preprocessed output is empty")
    for name, src in SUPPLIED.items():
        if not re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_netdlg: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, src))
    missing = [f for f in FUNCTIONS
               if not re.search(r"\b%s\s*\(" % re.escape(f), live)]
    if missing:
        raise SystemExit(
            "prepare_netdlg: %d of the 6 live functions are missing (%s)"
            % (len(missing), ", ".join(missing)))
    print("prepare_netdlg: function.h routed at netdlg.h + netdlgstub.h "
          "(6 live stub definitions; the #if (0) body stays compiled out)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
