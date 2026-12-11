#!/usr/bin/env python3
"""Prepare the ROTBMP extraction for translation.

`REDALERT/ROTBMP.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/ROTBMP.CPP`): the whole unit is inside
`#if (0)//PG` (`ROTBMP.CPP:35-414`), and its `#include "rotbmp.h"` is
inside that guard too, so neither `Rotate_Bitmap` nor the header's
`Cos256`/`Sin256` tables reach this translation unit in the shipped
build. The live translation is an empty translation unit and the
external closure is empty. This script checks exactly that:

* the header is routed at `rotbmpstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `rotbmp.cpp`, keeping the dead
  `Rotate_Bitmap` body visible instead of deleting it;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_rotbmp.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "rotbmp"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("rotbmp.cpp", "rotbmp.h", "rotbmpstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_rotbmp: %s is missing" % (root / name))

    source = strip_comments((root / "rotbmp.cpp").read_text())
    header = strip_comments((root / "rotbmp.h").read_text())
    stub = strip_comments((root / "rotbmpstub.h").read_text())

    if not re.search(r'#\s*include\s*"rotbmpstub\.h"', header):
        raise SystemExit("prepare_rotbmp: rotbmp.h does not include rotbmpstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit. Keep it
    # visible; do not delete the dead body during extraction. The header is
    # not itself guarded, but the cpp includes it only inside the guard, so
    # its tables never reach this translation unit.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_rotbmp: expected the single #if (0) guard in rotbmp.cpp")
    if "Rotate_Bitmap" not in source:
        raise SystemExit("prepare_rotbmp: dead member lost: Rotate_Bitmap")
    if "Cos256" not in header or "Sin256" not in header:
        raise SystemExit("prepare_rotbmp: dead member lost: Cos256/Sin256")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_rotbmp: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "rotbmp.cpp"),
         "-o", "/tmp/cnc_rotbmp_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_rotbmp: %d errors remain" % errors)
    print("prepare_rotbmp: whole unit inside #if (0); empty closure; "
          "rotbmp.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
