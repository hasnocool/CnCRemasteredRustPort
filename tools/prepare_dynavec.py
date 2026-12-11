#!/usr/bin/env python3
"""Prepare the DYNAVEC extraction for translation.

`REDALERT/DYNAVEC.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/DYNAVEC.CPP`): the whole unit is inside
`#if (0)` (`DYNAVEC.CPP:40-300`). There is no `DYNAVEC.H` in the shipped
source; the `DynamicVectorClass` declaration lives in `REDALERT/VECTOR.H`
and belongs to the vector unit. The live translation is an empty
translation unit and the external closure is empty. This script checks
exactly that:

* the shim header is routed at `dynavecstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `dynavec.cpp`, keeping the dead
  `DynamicVectorClass` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_dynavec.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "dynavec"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("dynavec.cpp", "dynavec.h", "dynavecstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_dynavec: %s is missing" % (root / name))

    source = strip_comments((root / "dynavec.cpp").read_text())
    header = strip_comments((root / "dynavec.h").read_text())
    stub = strip_comments((root / "dynavecstub.h").read_text())

    if not re.search(r'#\s*include\s*"dynavecstub\.h"', header):
        raise SystemExit("prepare_dynavec: dynavec.h does not include dynavecstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit. Keep it
    # visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_dynavec: expected the single #if (0) guard in dynavec.cpp")
    if "DynamicVectorClass" not in source:
        raise SystemExit("prepare_dynavec: dead member lost: DynamicVectorClass")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_dynavec: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "dynavec.cpp"),
         "-o", "/tmp/cnc_dynavec_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_dynavec: %d errors remain" % errors)
    print("prepare_dynavec: whole unit inside #if (0); empty closure; "
          "dynavec.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
