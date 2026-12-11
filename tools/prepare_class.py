#!/usr/bin/env python3
"""Prepare the CLASS extraction for translation.

`REDALERT/CLASS.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/CLASS.CPP`): the file is 16 lines of
copyright comment only, with no include, declaration, or definition, and
there is no `CLASS.H` in the shipped source. The live translation is an
empty translation unit and the external closure is empty. This script
checks exactly that:

* the header is routed at `classstub.h` (the K1 include point);
* `class.cpp` carries no code after comment stripping (copyright only);
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_class.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "class"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("class.cpp", "class.h", "classstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_class: %s is missing" % (root / name))

    source = strip_comments((root / "class.cpp").read_text())
    header = strip_comments((root / "class.h").read_text())
    stub = strip_comments((root / "classstub.h").read_text())

    if not re.search(r'#\s*include\s*"classstub\.h"', header):
        raise SystemExit("prepare_class: class.h does not include classstub.h")

    # The measured fact: CLASS.CPP is copyright comments only. No code
    # survives comment stripping; do not invent any during extraction.
    if source.strip():
        raise SystemExit("prepare_class: class.cpp grew beyond copyright comments: %r" % source.strip()[:200])

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_class: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "class.cpp"),
         "-o", "/tmp/cnc_class_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_class: %d errors remain" % errors)
    print("prepare_class: copyright-only unit; empty closure; "
          "class.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
