#!/usr/bin/env python3
"""Prepare the MPU extraction for translation.

`REDALERT/MPU.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/MPU.CPP`): its only body,
`Get_CPU_Clock`, sits under `#ifdef __BORLANDC__` (`MPU.CPP:38-45`),
which the shipped clang build does not define, and `REDALERT/MPU.H`
wraps the declaration in `#if (0)` (`MPU.H:57-66`), so `Get_CPU_Clock`
is neither declared nor defined in the shipped build. The live
translation is an empty translation unit and the external closure is
empty. This script checks exactly that:

* the header is routed at `mpustub.h` (the K1 include point);
* the `#ifdef __BORLANDC__` guard survives in `mpu.cpp` and the single
  `#if (0)` guard survives in `mpu.h`, keeping the dead `Get_CPU_Clock`
  bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_mpu.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mpu"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("mpu.cpp", "mpu.h", "mpustub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_mpu: %s is missing" % (root / name))

    source = strip_comments((root / "mpu.cpp").read_text())
    header = strip_comments((root / "mpu.h").read_text())
    stub = strip_comments((root / "mpustub.h").read_text())

    if not re.search(r'#\s*include\s*"mpustub\.h"', header):
        raise SystemExit("prepare_mpu: mpu.h does not include mpustub.h")

    # The measured facts: the Borland-only guard wraps the sole body in
    # mpu.cpp, and one `#if (0)` guard wraps the declaration in mpu.h.
    # Keep both visible; do not delete the dead bodies during extraction.
    if source.count("#ifdef __BORLANDC__") != 1:
        raise SystemExit("prepare_mpu: expected the single #ifdef __BORLANDC__ guard in mpu.cpp")
    if header.count("#if (0)") != 1:
        raise SystemExit("prepare_mpu: expected the single #if (0) guard in mpu.h")
    if "Get_CPU_Clock" not in source or "Get_CPU_Clock" not in header:
        raise SystemExit("prepare_mpu: dead member lost: Get_CPU_Clock")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_mpu: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "mpu.cpp"),
         "-o", "/tmp/cnc_mpu_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_mpu: %d errors remain" % errors)
    print("prepare_mpu: sole body under #ifdef __BORLANDC__ and declaration "
          "under #if (0); empty closure; mpu.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
