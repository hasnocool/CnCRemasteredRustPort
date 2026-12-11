#!/usr/bin/env python3
"""Prepare the DEBUG (Red Alert) extraction for translation.

`REDALERT/DEBUG.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/DEBUG.CPP`): the whole unit sits under
`#ifdef CHEAT_KEYS` (`DEBUG.CPP:44-557`), and `REDALERT/DEFINES.H:153-155`
defines `CHEAT_KEYS` only under `INTERNAL_VERSION`/`PLAYTEST_VERSION`,
neither of which the shipped build defines. The live translation is an
empty translation unit and the external closure is empty. This script
checks exactly that:

* `function.h` is routed at `debugstub.h` (the K1 include point), and the
  `vortex.h`/`<stdarg.h>` includes -- whose only uses are inside the
  `CHEAT_KEYS` body -- are gone;
* the single `#ifdef CHEAT_KEYS` guard survives in `debug.cpp`, keeping
  the dead `Debug_Key`/`Self_Regulate` bodies visible instead of deleting
  them;
* the stub carries no closure member, because the measured closure is empty;
* the preprocessed output under the shipped defines contains none of the
  dead bodies' names, and `debug.cpp` compiles with 0 errors under the
  flags `compile_commands.json` uses.

Usage: prepare_debug.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "debug"
ROOT = Path(__file__).resolve().parent.parent
DEAD = ("Debug_Key", "Self_Regulate", "Bench_Time", "Benchmarks", "DebugTimer", "VortexFrame")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def preprocess(path: Path) -> str:
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I.", "-isystem", str(ROOT / "cpp" / "win32shim"),
         str(path.name)],
        cwd=str(path.parent), capture_output=True, text=True,
        errors="replace", timeout=120)
    return out.stdout if out.returncode == 0 else ""


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("debug.cpp", "debug.h", "debugstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_debug: %s is missing" % (root / name))

    source = strip_comments((root / "debug.cpp").read_text())
    stub = strip_comments((root / "debugstub.h").read_text())

    if not re.search(r'#\s*include\s*"debugstub\.h"', source):
        raise SystemExit("prepare_debug: debug.cpp does not include debugstub.h")
    for bad in ("function.h", "FUNCTION.H", "vortex.h", "stdarg.h"):
        if re.search(r'#\s*include\s*[<"]%s[>"]' % re.escape(bad), source):
            raise SystemExit("prepare_debug: %s still included" % bad)

    # The measured fact: one `#ifdef CHEAT_KEYS` guard wraps the whole unit.
    # Keep it visible; do not delete the dead bodies during extraction.
    if source.count("#ifdef CHEAT_KEYS") != 1:
        raise SystemExit("prepare_debug: expected the single #ifdef CHEAT_KEYS guard in debug.cpp")
    for name in DEAD:
        if name not in source:
            raise SystemExit("prepare_debug: dead member lost: %s" % name)

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_debug: the stub grew beyond the empty closure")

    # Under the shipped defines (no CHEAT_KEYS) none of the dead bodies may
    # reach the translation unit.
    live = preprocess(root / "debug.cpp")
    if not live:
        raise SystemExit("prepare_debug: clang -E produced nothing for debug.cpp")
    present_dead = [d for d in DEAD if re.search(r"\b%s\b" % d, live)]
    if present_dead:
        raise SystemExit(
            "prepare_debug: CHEAT_KEYS-only names reached the translation "
            "unit (%s) -- CHEAT_KEYS must stay undefined in the shipped build"
            % ", ".join(present_dead))

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "debug.cpp"),
         "-o", "/tmp/cnc_debug_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_debug: %d errors remain" % errors)
    print("prepare_debug: whole unit inside #ifdef CHEAT_KEYS (undefined in "
          "shipped build); empty closure; debug.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
