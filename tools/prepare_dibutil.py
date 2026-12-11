#!/usr/bin/env python3
"""Prepare the DIBUTIL extraction for translation.

`REDALERT/DIBUTIL.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/DIBUTIL.CPP`): the whole unit is inside
`#if (0)` (`DIBUTIL.CPP:57-1313`), so every DIB function definition is dead
in the shipped build. `REDALERT/DIBUTIL.H` is not itself guarded, but its
only prototype, `AllocRoomForDIB`, is defined solely inside that dead body,
and its macros are expanded nowhere in the live unit. The live translation
is an empty translation unit and the external closure is empty. This script
checks exactly that:

* the header is routed at `dibutilstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `dibutil.cpp`, keeping the dead
  DIB bodies visible instead of deleting them;
* the header retains its `PALVERSION` constant and the `AllocRoomForDIB`
  prototype whose definition is dead;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_dibutil.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "dibutil"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("dibutil.cpp", "dibutil.h", "dibutilstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_dibutil: %s is missing" % (root / name))

    source = strip_comments((root / "dibutil.cpp").read_text())
    header = strip_comments((root / "dibutil.h").read_text())
    stub = strip_comments((root / "dibutilstub.h").read_text())

    if not re.search(r'#\s*include\s*"dibutilstub\.h"', header):
        raise SystemExit("prepare_dibutil: dibutil.h does not include dibutilstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit. Keep it
    # visible; do not delete the dead bodies during extraction.
    # Count the guard on the raw text: the file banner opens `/*` at line 16
    # and closes only with `//` lines, so a naive block-comment strip would
    # swallow the `#if (0)` line at line 57.
    if (root / "dibutil.cpp").read_text().count("#if (0)") != 1:
        raise SystemExit("prepare_dibutil: expected the single #if (0) guard in dibutil.cpp")
    if "CreateDIB" not in source or "AllocRoomForDIB" not in source:
        raise SystemExit("prepare_dibutil: dead member lost: CreateDIB/AllocRoomForDIB")
    if "PALVERSION" not in header or "AllocRoomForDIB" not in header:
        raise SystemExit("prepare_dibutil: dead member lost: PALVERSION/AllocRoomForDIB")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_dibutil: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "dibutil.cpp"),
         "-o", "/tmp/cnc_dibutil_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_dibutil: %d errors remain" % errors)
    print("prepare_dibutil: whole unit inside #if (0); empty closure; "
          "dibutil.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
