#!/usr/bin/env python3
"""Normalise the ``debug_td`` extraction for cpp2rust.

``TIBERIANDAWN/DEBUG.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured with ``tools/measure_units.py``: the
unit has **240 own live lines** with the umbrella on, and 0 stripped --
because the umbrella is what defines ``CHEAT_KEYS`` (``DEFINES.H:88``
defines it unconditionally in the Tiberian Dawn tree, unlike the Red Alert
copy where it needs ``INTERNAL_VERSION``/``PLAYTEST_VERSION`` and the unit
is compiled out of the shipped build).

The whole file sits under ``#ifdef CHEAT_KEYS`` (lines 41-690), and inside
it the ``#ifdef NEVER`` blocks and the ``#if (0)`` screenshot block are
dead in every build. What is live is two free functions: ``Debug_Key``,
a keyboard cheat switch over game globals, and ``Self_Regulate``, the
monochrome debug-page refresh. Both are pure side effects on globals, so
the closure is a recorder stub (``debugtdstub.h``/``.cpp``): the globals
they reach plus stand-ins for the classes they touch, spelled as the
shipped headers spell them. The stub defines ``CHEAT_KEYS`` the way
``DEFINES.H:88`` does.

What the pre-pass does:

1. routes ``function.h`` at ``debugtdstub.h``;
2. drops ``<filepcx.h>`` and ``<io.h>`` -- their only uses are inside the
   ``#if (0)`` screenshot block, which never reaches the translation unit;
3. asserts the module's own functions survive preprocessing and the
   ``NEVER``-only names (``Mono_Printf``, ``Flag_Attach``, ``Blowup_All``,
   ``Scenario_Editor``) are gone -- the same check that proved the closure.

Idempotent: it rewrites the checked-in extraction in place and asserts no
umbrella include survives.

Usage: prepare_debug_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "debug_td"
ROOT = Path(__file__).resolve().parent.parent

FUNCTIONS = ("Debug_Key", "Self_Regulate")
# Names that only appear inside #ifdef NEVER / #if (0) blocks.
DEAD = ("Mono_Printf", "Flag_Attach", "Blowup_All", "Scenario_Editor", "Write_PCX_File")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    """What the compiler sees: the file after the preprocessor, comments gone."""
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I.", "-isystem", str(ROOT / "cpp" / "win32shim"),
         str(path.name)],
        cwd=str(path.parent), capture_output=True, text=True,
        errors="replace", timeout=120)
    return out.stdout if out.returncode == 0 else ""


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_debug_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("debug.cpp", "debugtdstub.h", "debugtdstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_debug_td: %s is missing" % (root / name))

    cpp = root / "debug.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "debugtdstub.h"\n', text, flags=re.I)
    text = re.sub(r'#include[ \t]*<filepcx\.h>[ \t]*\n', "", text)
    text = re.sub(r'#include[ \t]*<io\.h>[ \t]*\n', "", text)
    cpp.write_text(text)

    stub = (root / "debugtdstub.h").read_text()
    if "#define CHEAT_KEYS" not in stub:
        raise SystemExit(
            "prepare_debug_td: debugtdstub.h no longer defines CHEAT_KEYS, "
            "but TIBERIANDAWN/DEFINES.H:88 defines it unconditionally")

    for name in ("debug.cpp",):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "FUNCTION.H", "filepcx.h", "io.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body \
                    or ('#include <%s>' % bad) in body or ('#include\t<%s>' % bad) in body:
                raise SystemExit(
                    "prepare_debug_td: %s still includes %s" % (name, bad))

    live = preprocess(cpp)
    if not live:
        raise SystemExit("prepare_debug_td: clang -E produced nothing for debug.cpp")
    missing = [f for f in FUNCTIONS if not re.search(r"\b%s\b" % f, live)]
    if missing:
        raise SystemExit(
            "prepare_debug_td: %d of the 2 functions are missing from the "
            "preprocessed output (%s)" % (len(missing), ", ".join(missing)))
    present_dead = [d for d in DEAD if re.search(r"\b%s\b" % d, live)]
    if present_dead:
        raise SystemExit(
            "prepare_debug_td: NEVER/#if(0)-only names reached the translation "
            "unit (%s) -- the closure no longer matches the shipped live code"
            % ", ".join(present_dead))
    print("prepare_debug_td: function.h routed at debugtdstub.h, CHEAT_KEYS "
          "live, Debug_Key/Self_Regulate present, NEVER names absent")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
