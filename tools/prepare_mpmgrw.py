#!/usr/bin/env python3
"""Prepare the MPMGRW extraction for translation.

`REDALERT/MPMGRW.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/MPMGRW.CPP`): the whole unit is inside
`#if (0)` (`MPMGRW.CPP:16-297`), and `REDALERT/MPMGRW.H` declares `MPlayerManClass` (derived from
`ConnManClass`), but no definition is live in the shipped build. The live
translation is an empty translation unit and the external closure is empty.
This script checks exactly that:

* the header is routed at `mpmgrwstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `mpmgrw.cpp`, keeping the dead
  `MPlayerManClass` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_mpmgrw.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mpmgrw"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("mpmgrw.cpp", "mpmgrw.h", "mpmgrwstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_mpmgrw: %s is missing" % (root / name))

    source = strip_comments((root / "mpmgrw.cpp").read_text())
    header = strip_comments((root / "mpmgrw.h").read_text())
    stub = strip_comments((root / "mpmgrwstub.h").read_text())

    if not re.search(r'#\s*include\s*"mpmgrwstub\.h"', header):
        raise SystemExit("prepare_mpmgrw: mpmgrw.h does not include mpmgrwstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole cpp unit.
    # Keep it visible; do not delete the dead bodies during extraction.
    # The header is live declarations only (no live definitions).
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_mpmgrw: expected the single #if (0) guard in mpmgrw.cpp")
    if header.count("#if (0)") != 0:
        raise SystemExit("prepare_mpmgrw: expected no #if (0) guard in mpmgrw.h")
    if "MPlayerManClass" not in source or "MPlayerManClass" not in header:
        raise SystemExit("prepare_mpmgrw: dead member lost: MPlayerManClass")
    if "ConnManClass" not in header:
        raise SystemExit("prepare_mpmgrw: dead member lost: ConnManClass")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_mpmgrw: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "mpmgrw.cpp"),
         "-o", "/tmp/cnc_mpmgrw_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_mpmgrw: %d errors remain" % errors)
    print("prepare_mpmgrw: whole unit inside #if (0); empty closure; "
          "mpmgrw.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
