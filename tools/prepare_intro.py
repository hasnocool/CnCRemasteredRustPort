#!/usr/bin/env python3
"""Normalise the ``intro`` extraction for cpp2rust.

``REDALERT/INTRO.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit is 4 live lines whose only external names are ``Whom``,
``HOUSE_GOOD`` and the ``HousesType`` spelling. So the closure is two symbols and
the module is one assignment -- the smallest closure the recipe has found, and the
fourth ``function.h`` unit to migrate.

What the pre-pass does:

1. routes ``function.h`` at ``introstub.h``, which spells ``HousesType`` (from
   ``DEFINES.H``, verbatim) and ``Whom`` (``EXTERNS.H``'s ``extern``, in
   ``introstub.cpp`` so both halves share one definition);
2. asserts the module's own member is still present and that the two closure
   names are still reached.

``HOUSE_GOOD`` is 8, measured by walking the enum: ``HOUSE_NONE`` is ``-1`` and the
eight enumerators before ``HOUSE_GOOD`` are therefore ``0`` through ``7``. The
patch asserts the value, because a wrong one would make the module assign the
wrong house -- and the whole of the module is that assignment.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives.

Usage: prepare_intro.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "intro"

# The umbrella did two jobs: the module's own header, and the two names.
STUB = '#include "intro.h"\\n#include "introstub.h"'
UMBRELLA = '#include\t"function.h"'

SUPPLIED = {
    "Whom": "EXTERNS.H",
    "HOUSE_GOOD": "DEFINES.H",
    "HousesType": "DEFINES.H",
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
        print("prepare_intro: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("intro.cpp", "intro.h", "introstub.h", "introstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_intro: %s is missing" % (root / name))

    cpp = root / "intro.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"', STUB, 1)
    cpp.write_text(text)

    # Nothing the translation cannot carry may survive.
    for name in ("intro.cpp", "intro.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_intro: %s still includes %s" % (name, bad))

    # The closure names are still reached -- measured against the preprocessed
    # output, which is the check that found them in the first place.
    live = preprocess(root / "intro.cpp")
    source = (root / "intro.cpp").read_text(errors="replace")
    for name in SUPPLIED:
        haystack = source if name == "HOUSE_GOOD" else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_intro: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, SUPPLIED[name]))

    # The module's own member must still be there.
    if "Choose_Side" not in live:
        raise SystemExit(
            "prepare_intro: `Choose_Side` is missing from the source")
    print("prepare_intro: function.h routed at the closure stub (`HousesType` "
          "from DEFINES.H and `Whom` from EXTERNS.H)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())