#!/usr/bin/env python3
"""Prepare the DIBFILE extraction for translation.

`REDALERT/DIBFILE.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/DIBFILE.CPP`): the whole unit is inside
`#if (0)` (`DIBFILE.CPP:45-702`), and there is no `REDALERT/DIBFILE.H`, so
neither `LoadDIB`/`SaveDIB`/`DestroyDIB` nor `LoadDIB_FromMemory` is
declared or defined in the shipped build. The live translation is an empty
translation unit and the external closure is empty. This script checks
exactly that:

* the header is routed at `dibfilestub.h` (the K1 include point);
* the single `#if (0)` guard survives in `dibfile.cpp`, keeping the dead
  DIB bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_dibfile.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "dibfile"


def strip_comments(text: str) -> str:
    # Line comments first: `//***...` banner lines contain a spurious `/*`
    # that would otherwise swallow the `#if (0)` guard.
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("dibfile.cpp", "dibfile.h", "dibfilestub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_dibfile: %s is missing" % (root / name))

    source = strip_comments((root / "dibfile.cpp").read_text())
    header = strip_comments((root / "dibfile.h").read_text())
    stub = strip_comments((root / "dibfilestub.h").read_text())

    if not re.search(r'#\s*include\s*"dibfilestub\.h"', header):
        raise SystemExit("prepare_dibfile: dibfile.h does not include dibfilestub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit.
    # Keep it visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_dibfile: expected the single #if (0) guard in dibfile.cpp")
    for dead in ("LoadDIB", "SaveDIB", "DestroyDIB", "LoadDIB_FromMemory"):
        if dead not in source:
            raise SystemExit("prepare_dibfile: dead member lost: %s" % dead)

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_dibfile: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "dibfile.cpp"),
         "-o", "/tmp/cnc_dibfile_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_dibfile: %d errors remain" % errors)
    print("prepare_dibfile: whole unit inside #if (0); empty closure; "
          "dibfile.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
