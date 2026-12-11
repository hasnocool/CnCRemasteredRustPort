#!/usr/bin/env python3
"""Prepare the EGOS extraction for translation.

`REDALERT/EGOS.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/EGOS.CPP`): the whole unit is inside
`#if(0)` (`EGOS.CPP:39-974`), so `EgoClass`, `EgoList`, and `Slide_Show`
are neither defined nor used in the shipped build. The live translation
is an empty translation unit and the external closure is empty. This
script checks exactly that:

* the header is routed at `egosstub.h` (the K1 include point);
* the outer `#if(0)` guard survives in `egos.cpp`, keeping the dead
  `EgoClass` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_egos.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "egos"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("egos.cpp", "egos.h", "egosstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_egos: %s is missing" % (root / name))

    source = strip_comments((root / "egos.cpp").read_text())
    header = strip_comments((root / "egos.h").read_text())
    stub = strip_comments((root / "egosstub.h").read_text())

    if not re.search(r'#\s*include\s*"egosstub\.h"', header):
        raise SystemExit("prepare_egos: egos.h does not include egosstub.h")

    # The measured fact: one outer `#if(0)` guard wraps the whole unit.
    # (A second, inner `#if (0)` at EGOS.CPP:905 guards only the KN_Z/KN_X
    # speed keys and is inside the outer guard.)
    if source.count("#if(0)") != 1:
        raise SystemExit("prepare_egos: expected the single outer #if(0) guard in egos.cpp")
    if "EgoClass" not in source or "EgoClass" not in header:
        raise SystemExit("prepare_egos: dead member lost: EgoClass")
    if "Slide_Show" not in source or "EgoList" not in source:
        raise SystemExit("prepare_egos: dead member lost: Slide_Show/EgoList")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_egos: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "egos.cpp"),
         "-o", "/tmp/cnc_egos_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_egos: %d errors remain" % errors)
    print("prepare_egos: whole unit inside #if(0); empty closure; "
          "egos.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
