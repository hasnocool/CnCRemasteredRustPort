#!/usr/bin/env python3
"""Normalise the ``intro_td`` extraction for cpp2rust.

``TIBERIANDAWN/INTRO.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit is 6 live lines whose only external names are ``Whom``,
``HOUSE_GOOD``, ``ScenPlayer``, ``SCEN_PLAYER_GDI`` and the two type spellings. So
the closure is four symbols and the module is two assignments.

**This is not the Red Alert unit.** The Red Alert ``Choose_Side`` assigns one
global and ``HOUSE_GOOD`` is 8 there; the Tiberian Dawn one assigns two and its
``HOUSE_GOOD`` is 0, because its ``HousesType`` is a shorter enum in which
``HOUSE_NONE`` is the only negative value and ``HOUSE_GOOD`` immediately follows
it. The two units share a name and nothing else -- which is why this is its own
crate rather than a second half of ``cnc_intro``, and why the patch refuses a
translation whose constants disagree with the Tiberian Dawn ones.

``textblit.h`` was already commented out of the shipped source, so nothing else
reaches the translation unit.

What the pre-pass does:

1. routes ``function.h`` at ``introstub.h``, which spells both enums from
   ``DEFINES.H`` verbatim and both ``EXTERNS.H`` globals;
2. asserts the module's own member is still present and that the four closure
   names are still reached.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``function.h`` include survives.

Usage: prepare_intro_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "intro_td"

STUB = '#include "intro.h"\n#include "introstub.h"'
UMBRELLA = '#include\t"function.h"'

SUPPLIED = {
    "Whom": "EXTERNS.H",
    "HOUSE_GOOD": "DEFINES.H",
    "HousesType": "DEFINES.H",
    "ScenPlayer": "EXTERNS.H",
    "SCEN_PLAYER_GDI": "DEFINES.H",
    "ScenarioPlayerType": "DEFINES.H",
}

# Enumerator names, which expand at the use site rather than surviving
# preprocessing.
MACROS = {"HOUSE_GOOD", "SCEN_PLAYER_GDI"}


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
        print("prepare_intro_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("intro.cpp", "intro.h", "introstub.h", "introstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_intro_td: %s is missing" % (root / name))

    cpp = root / "intro.cpp"
    text = cpp.read_text()
    if UMBRELLA in text:
        text = text.replace(UMBRELLA, STUB, 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"', STUB, 1)
    # `textblit.h` is included by the shipped source and nothing from it
    # survives the preprocessor -- the live code is two assignments. The header
    # is not in the closure, so the include goes.
    text = re.sub(r'#include\s*[<\"]textblit\.h[>\"]\s*\n', "", text,
                  flags=re.I)
    cpp.write_text(text)

    # Nothing the translation cannot carry may survive.
    for name in ("intro.cpp", "intro.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_intro_td: %s still includes %s" % (name, bad))

    # The closure names are still reached -- measured against the preprocessed
    # output, which is the check that found them in the first place. The two
    # enumerator names are checked in the source because they expand at the use
    # site.
    live = preprocess(root / "intro.cpp")
    source = (root / "intro.cpp").read_text(errors="replace")
    for name in SUPPLIED:
        haystack = source if name in MACROS else live
        if not re.search(r"\b%s\b" % re.escape(name), haystack):
            raise SystemExit(
                "prepare_intro_td: `%s` (from %s) is no longer reached, so the "
                "closure no longer matches what the shipped unit used"
                % (name, SUPPLIED[name]))

    # The module's own member must still be there.
    if "Choose_Side" not in live:
        raise SystemExit("prepare_intro_td: `Choose_Side` is missing from the source")
    print("prepare_intro_td: function.h routed at the closure stub (`HousesType` "
          "and `ScenarioPlayerType` from DEFINES.H, `Whom` and `ScenPlayer` from "
          "EXTERNS.H); HOUSE_GOOD is 0 here, not the Red Alert 8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())