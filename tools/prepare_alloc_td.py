#!/usr/bin/env python3
"""Prepare the alloc_td extraction for translation.

`TIBERIANDAWN/ALLOC.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py TIBERIANDAWN/ALLOC.CPP`): the whole unit is inside
`#if (0)` (`ALLOC.CPP:40-EOF`), so no `Alloc`/`Free`/`Resize_Alloc`/
`Ram_Free`/`Heap_Size`/`Total_Ram_Free` is defined in the shipped build.
(The live allocator is the separate `TIBERIANDAWN/WIN32LIB/ALLOC.CPP`.)
The live translation is an empty translation unit and the external closure
is empty. This script checks exactly that:

* the header is routed at `allocstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `alloc.cpp`, keeping the dead
  bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_alloc_td.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "alloc_td"
DEAD = ("Alloc", "Free", "Resize_Alloc", "Ram_Free", "Heap_Size", "Total_Ram_Free")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("alloc.cpp", "alloc_td.h", "allocstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_alloc_td: %s is missing" % (root / name))

    source = strip_comments((root / "alloc.cpp").read_text())
    header = strip_comments((root / "alloc_td.h").read_text())
    stub = strip_comments((root / "allocstub.h").read_text())

    if not re.search(r'#\s*include\s*"allocstub\.h"', header):
        raise SystemExit("prepare_alloc_td: alloc_td.h does not include allocstub.h")

    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_alloc_td: expected the single #if (0) guard in alloc.cpp")
    for member in DEAD:
        if member not in source:
            raise SystemExit("prepare_alloc_td: dead member lost: %s" % member)

    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_alloc_td: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "alloc.cpp"),
         "-o", "/tmp/cnc_alloc_td_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_alloc_td: %d errors remain" % errors)
    print("prepare_alloc_td: whole unit inside #if (0); empty closure; "
          "alloc.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
