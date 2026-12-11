#!/usr/bin/env python3
"""Prepare the BENCH extraction for translation.

`REDALERT/BENCH.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/BENCH.CPP`): the whole unit is inside
`#if (0)` (`BENCH.CPP:40-165`), and `REDALERT/BENCH.H` is likewise inside
`#if (0)` (`BENCH.H:38-120`), so neither `Benchmark` nor
`PentiumTimerClass` is declared or defined in the shipped build. The live
translation is an empty translation unit and the external closure is empty.
This script checks exactly that:

* the header is routed at `benchstub.h` (the K1 include point);
* the single `#if (0)` guard survives in both `bench.cpp` and `bench.h`,
  keeping the dead `Benchmark` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_bench.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "bench"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("bench.cpp", "bench.h", "benchstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_bench: %s is missing" % (root / name))

    source = strip_comments((root / "bench.cpp").read_text())
    header = strip_comments((root / "bench.h").read_text())
    stub = strip_comments((root / "benchstub.h").read_text())

    if not re.search(r'#\s*include\s*"benchstub\.h"', header):
        raise SystemExit("prepare_bench: bench.h does not include benchstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit in each
    # file. Keep it visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_bench: expected the single #if (0) guard in bench.cpp")
    if header.count("#if (0)") != 1:
        raise SystemExit("prepare_bench: expected the single #if (0) guard in bench.h")
    if "Benchmark" not in source or "Benchmark" not in header:
        raise SystemExit("prepare_bench: dead member lost: Benchmark")
    if "PentiumTimerClass" not in header:
        raise SystemExit("prepare_bench: dead member lost: PentiumTimerClass")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_bench: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "bench.cpp"),
         "-o", "/tmp/cnc_bench_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_bench: %d errors remain" % errors)
    print("prepare_bench: whole unit inside #if (0); empty closure; "
          "bench.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
