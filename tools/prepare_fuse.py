#!/usr/bin/env python3
"""Normalise the ``fuse`` extraction for cpp2rust.

``REDALERT/FUSE.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit is 46 live lines whose only external names are
``COORDINATE``, ``Distance``, ``max``, ``min``, ``ICON_LEPTON_W``, ``Coord_X``,
``Coord_Y``, ``NoInitClass``, ``FileClass`` and the ``LEPTON`` /
``COORD_COMPOSITE`` type spellings. Every one is supplied by ``fusestub.h``, and
eight of the nine come from headers that *are* in the tree.

One decision is worth recording rather than burying: ``Distance(COORDINATE,
COORDINATE)`` lives in ``COORD.CPP``, and the *rest* of that file -- ``Move_Point``,
``calcx``, ``calcy`` -- is raw MSVC ``__asm``. clang rejects the syntax outright
(``error: expected '}'`` at the first instruction), so the closure is built from
the one function the shipped tree still compiles, and the rest of the file is left
alone. ``fusestub.cpp`` carries the body verbatim.

``FileClass`` is the pure abstract base -- the E0038 blocker -- and it is spelled
here non-virtual and inline over stdio, the same shape ``xstub.h`` spells it for
the ``xstraw`` slice. That is what lets ``Fuse_Write``/``Fuse_Read``'s calls
through the reference resolve.

``COORDINATE`` is pinned to 32 bits: the shipped ``DEFINES.H`` spells it
``unsigned long``, which is the Win32 32-bit long and 64-bit on this host. Unpinned
the ``COORD_COMPOSITE`` union offsets disagree with the shipped ones and
``Coord_X`` reads the other half of the coordinate.

What the pre-pass does:

1. routes ``function.h`` at ``fusestub.h`` in the source, and ``fuse.h`` at it too
   (the header spells the same names before the class);
2. asserts the closure names are still reached and the module's own members are
   still present.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives.

Usage: prepare_fuse.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "fuse"

# The umbrella `function.h` did two jobs for this file: it carried the module's
# own header (which `fuse.cpp` never names) and the names the object model
# supplies. The stub does the second, and the `#include` below does the first.
STUB = '#include "fuse.h"\n#include "fusestub.h"'
UMBRELLA = '#include\t"function.h"'

# The names the object model supplied, and where each shipped spelling lives.
SUPPLIED = {
    "COORDINATE": "DEFINES.H (pinned to 32 bits)",
    "LEPTON_COMPOSITE": "DEFINES.H",
    "COORD_COMPOSITE": "DEFINES.H",
    "Coord_X": "INLINE.H",
    "Coord_Y": "INLINE.H",
    "Distance": "COORD.CPP, its live body",
    "max": "JSHELL.H",
    "min": "JSHELL.H",
    "ICON_LEPTON_W": "DISPLAY.H",
    "NoInitClass": "FTIMER.H",
    "FileClass": "spelled here, non-virtual, over stdio",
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
        print("prepare_fuse: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("fuse.cpp", "fuse.h", "fusestub.h", "fusestub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_fuse: %s is missing" % (root / name))

    cpp = root / "fuse.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"', STUB, 1)
    cpp.write_text(text)

    # The header spells the same names before the class and has no includes of
    # its own, so the stub has to be in front of it.
    header = root / "fuse.h"
    htext = header.read_text()
    if '#include "fusestub.h"' not in htext:
        htext = htext.replace("#ifndef FUSE_H\n",
                              '#ifndef FUSE_H\n\n// The names the umbrella '
                              '`function.h` used to supply.\n'
                              '#include "fusestub.h"\n', 1)
        if '#include "fusestub.h"' not in htext:
            raise SystemExit("prepare_fuse: could not route fuse.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("fuse.cpp", "fuse.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_fuse: %s still includes %s" % (name, bad))

    # The closure names are still reached -- measured against the preprocessed
    # output, which is the check that found them in the first place.
    live = preprocess(root / "fuse.cpp")
    source = (root / "fuse.cpp").read_text(errors="replace")
    # `ICON_LEPTON_W` is a macro, so it never survives preprocessing -- its use
    # site expands in place -- and it is checked in the source instead.
    for name in SUPPLIED:
        haystack = source if name == "ICON_LEPTON_W" else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_fuse: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, SUPPLIED[name]))

    # The module's own members must still be there.
    for marker in ("FuseClass::Arm_Fuse", "FuseClass::Fuse_Checkup",
                   "FuseClass::Fuse_Write", "FuseClass::Fuse_Read"):
        if marker not in live:
            raise SystemExit(
                "prepare_fuse: %r is missing from the source" % marker)
    print("prepare_fuse: function.h routed at the closure stub (COORDINATE, the "
          "coordinate unions, Distance, max/min, ICON_LEPTON_W, and a "
          "non-virtual FileClass over stdio)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())