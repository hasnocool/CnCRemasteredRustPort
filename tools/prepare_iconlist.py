#!/usr/bin/env python3
"""Prepare the ICONLIST extraction for translation.

`REDALERT/ICONLIST.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/ICONLIST.CPP`): the whole unit sits
under `#ifdef WOLAPI_INTEGRATION` (`ICONLIST.CPP:16-907`), and
`REDALERT/ICONLIST.H` is likewise wrapped whole in that guard
(`ICONLIST.H:16-190`), so `IconListClass` is not declared or defined in
the shipped build. The live translation is an empty translation unit
and the external closure is empty. This script checks exactly that:

* the header is routed at `iconliststub.h` (the K1 include point);
* the `WOLAPI_INTEGRATION` guard survives in both `iconlist.cpp` and
  `iconlist.h`, keeping the dead `IconListClass` bodies visible instead
  of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_iconlist.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "iconlist"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("iconlist.cpp", "iconlist.h", "iconliststub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_iconlist: %s is missing" % (root / name))

    source = strip_comments((root / "iconlist.cpp").read_text())
    header = strip_comments((root / "iconlist.h").read_text())
    stub = strip_comments((root / "iconliststub.h").read_text())

    if not re.search(r'#\s*include\s*"iconliststub\.h"', header):
        raise SystemExit("prepare_iconlist: iconlist.h does not include iconliststub.h")

    # The measured fact: one `#ifdef WOLAPI_INTEGRATION` guard wraps the
    # whole unit in each file. Keep it visible; do not delete dead bodies.
    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_iconlist: expected the single WOLAPI_INTEGRATION guard in iconlist.cpp")
    if header.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_iconlist: expected the single WOLAPI_INTEGRATION guard in iconlist.h")
    if "IconListClass" not in source or "IconListClass" not in header:
        raise SystemExit("prepare_iconlist: dead member lost: IconListClass")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_iconlist: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "iconlist.cpp"),
         "-o", "/tmp/cnc_iconlist_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_iconlist: %d errors remain" % errors)
    print("prepare_iconlist: whole unit inside WOLAPI_INTEGRATION; empty closure; "
          "iconlist.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
