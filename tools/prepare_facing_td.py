#!/usr/bin/env python3
"""Normalise the ``facing_td`` extraction for cpp2rust.

``TIBERIANDAWN/FACING.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit's live lines reach ``DirType``, ``Facing32``, ``MIN``,
``ABS`` and ``NoInitClass`` plus ``Facing_To_32``. Every one is supplied by
``facingstub.h``, and five of the six are spelled from headers that *are* in the
tree -- ``DEFINES.H`` for ``DirType`` and its operators and ``MIN``,
``CONST.CPP``'s live ``Facing32`` table, ``FUNCTION.H``'s ``Facing_To_32``,
``FTIMER.H``'s ``NoInitClass``.

``ABS`` is the exception, and the exception is the whole reason this pre-pass
documents itself so carefully: it is defined nowhere in the tree and reaches this
translation unit only through ``<wwlib32.h>``, the vendor library that is not
present. It is spelled as the two-line macro its one use site has to mean, and
the ``facingstub.h`` preamble says so. Both halves of the differential harness
compile the same spelling, so what the comparison proves is ``FacingClass``'s own
logic against a shared helper -- not the helper, because there is no shipped
helper to prove it against. The disposition table records the same thing.

**Constant sweep warning (from the plan):** the twin's constants must NOT be
assumed from the RA crate. The TD ``DirType`` enum differs at ``DIR_MAX`` (254
vs 255) and has two extra enumerators (``DIR_SW_X1``, ``DIR_SW_X2``). The
``patch_facing_td_output.py`` post-pass asserts the shipped values and fails on
a disagreement. The facing rounding at every ratio, the eight compass values,
and the diagonals are the sweep.

What the pre-pass does:

1. routes ``function.h`` at ``facingstub.h``, which supplies the six names;
2. asserts the module's own logic survives: ``Rotation_Adjust`` and the two
   setters still present.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives and that the six names are still reached.

Usage: prepare_facing_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "facing_td"

STUB = '#include "facingstub.h"'
UMBRELLA = '#include\t"function.h"'

# The six names the object model supplied, and which stub file each comes from.
SUPPLIED = {
    "DirType": "DEFINES.H",
    "Facing32": "CONST.CPP",
    "MIN": "DEFINES.H",
    "ABS": "(no shipped source -- see facingstub.h's preamble)",
    "NoInitClass": "FTIMER.H",
    "Facing_To_32": "FUNCTION.H",
}

# Enumerator names and macros, which expand at the use site rather than
# surviving preprocessing.
MACROS = {"ABS", "MIN", "Facing_To_32"}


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
        print("prepare_facing_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("facing.cpp", "facing.h", "facingstub.h", "facingstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_facing_td: %s is missing" % (root / name))

    cpp = root / "facing.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"', STUB, 1)
    cpp.write_text(text)

    # The header spells `DirType` and `NoInitClass` before the class, and it has
    # no includes of its own -- so the stub has to be in front of it, the way
    # `flasher.h` is.
    header = root / "facing.h"
    htext = header.read_text()
    if '#include "facingstub.h"' not in htext:
        htext = htext.replace("#ifndef FACING_H\n",
                              "#ifndef FACING_H\n\n// The two names the umbrella "
                              "`function.h` used to supply.\n"
                              '#include "facingstub.h"\n', 1)
        if '#include "facingstub.h"' not in htext:
            raise SystemExit("prepare_facing_td: could not route facing.h at the stub")
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("facing.cpp", "facing.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_facing_td: %s still includes %s" % (name, bad))

    # The six names are still reached. Macros are checked in the source because
    # they expand at the use site; the rest are checked in the preprocessed
    # output, which is the check that found them in the first place.
    live = preprocess(root / "facing.cpp")
    source = (root / "facing.cpp").read_text(errors="replace")
    for name in SUPPLIED:
        haystack = source if name in MACROS else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_facing_td: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, SUPPLIED[name]))

    # The module's own members must still be there.
    for marker in ("FacingClass::Rotation_Adjust", "FacingClass::Set_Desired",
                   "FacingClass::Set_Current", "FacingClass::FacingClass"):
        if marker not in live:
            raise SystemExit(
                "prepare_facing_td: %r is missing from the source" % marker)
    print("prepare_facing_td: function.h routed at the six-name closure stub; "
          "ABS is the one with no shipped source (facingstub.h's preamble); "
          "TD DirType has DIR_MAX=254 and DIR_SW_X1/DIR_SW_X2")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())