#!/usr/bin/env python3
"""Prepare the SURFACE extraction for translation.

`REDALERT/SURFACE.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py --defines shipped REDALERT/SURFACE.CPP`): the
whole unit is inside `#if (0)//PG` (`SURFACE.CPP:34-160`), and the
`#include "surface.h"` is inside that guard too, so no `Surface` method
is defined in the shipped build. `SURFACE.H` itself is not wrapped in
`#if (0)` -- it declares `class Surface` -- but no TU in this unit
includes it, so it contributes no live line to SURFACE.CPP. The live
translation is an empty translation unit and the external closure is
empty. This script checks exactly that:

* the header is routed at `surfacestub.h` (the K1 include point);
* the single `#if (0)` guard survives in `surface.cpp`, keeping the
  dead `Surface` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_surface.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "surface"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("surface.cpp", "surface.h", "surfacestub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_surface: %s is missing" % (root / name))

    source = strip_comments((root / "surface.cpp").read_text())
    header = strip_comments((root / "surface.h").read_text())
    stub = strip_comments((root / "surfacestub.h").read_text())

    if not re.search(r'#\s*include\s*"surfacestub\.h"', header):
        raise SystemExit("prepare_surface: surface.h does not include surfacestub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit in the
    # cpp. Keep it visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_surface: expected the single #if (0) guard in surface.cpp")
    if "Surface" not in source or "Surface" not in header:
        raise SystemExit("prepare_surface: dead member lost: Surface")
    if "class Surface" not in header:
        raise SystemExit("prepare_surface: header lost its Surface declaration")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_surface: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "surface.cpp"),
         "-o", "/tmp/cnc_surface_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_surface: %d errors remain" % errors)
    print("prepare_surface: whole unit inside #if (0); empty closure; "
          "surface.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
