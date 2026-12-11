#!/usr/bin/env python3
"""Prepare the BIGCHECK extraction for translation.

`REDALERT/BIGCHECK.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py BIGCHECK.CPP`): the whole body is inside
`#ifdef WOLAPI_INTEGRATION` (`BIGCHECK.CPP:19-81`), and `REDALERT/BIGCHECK.H`
carries the matching guard (line 19), so neither `BigCheckBoxClass::Draw_Me`
nor `BigCheckBoxClass::Action` is declared or defined in the shipped build.
The live translation is an empty translation unit and the external closure
is empty. This script checks exactly that:

* the header is routed at `bigcheckstub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in both
  `bigcheck.cpp` and `bigcheck.h`, keeping the dead `BigCheckBoxClass`
  bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_bigcheck.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "bigcheck"


def strip_comments(text: str) -> str:
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("bigcheck.cpp", "bigcheck.h", "bigcheckstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_bigcheck: %s is missing" % (root / name))

    source = strip_comments((root / "bigcheck.cpp").read_text())
    header = strip_comments((root / "bigcheck.h").read_text())
    stub = strip_comments((root / "bigcheckstub.h").read_text())

    if not re.search(r'#\s*include\s*"bigcheckstub\.h"', header):
        raise SystemExit("prepare_bigcheck: bigcheck.h does not include bigcheckstub.h")

    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_bigcheck: expected the single WOLAPI_INTEGRATION guard in bigcheck.cpp")
    if header.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_bigcheck: expected the single WOLAPI_INTEGRATION guard in bigcheck.h")
    if "BigCheckBoxClass" not in source or "BigCheckBoxClass" not in header:
        raise SystemExit("prepare_bigcheck: dead member lost: BigCheckBoxClass")
    if "Draw_Me" not in source or "Action" not in source:
        raise SystemExit("prepare_bigcheck: dead member lost: Draw_Me/Action")

    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_bigcheck: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "bigcheck.cpp"),
         "-o", "/tmp/cnc_bigcheck_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_bigcheck: %d errors remain" % errors)
    print("prepare_bigcheck: whole unit inside #ifdef WOLAPI_INTEGRATION; empty closure; "
          "bigcheck.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
