#!/usr/bin/env python3
"""Prepare the RAWOLAPI extraction for translation.

`REDALERT/RAWOLAPI.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/RAWOLAPI.CPP`): the whole body is inside
`#ifdef WOLAPI_INTEGRATION` (`RAWOLAPI.CPP:16-2099`), and `REDALERT/RAWOLAPI.H`
carries the matching guard (line 16 to line 337), so none of `RAChatEventSink` / `RADownloadEventSink` /
`RANetUtilEventSink` is declared or defined in the shipped build.
The live translation is an empty translation unit and the external closure
is empty. This script checks exactly that:

* the header is routed at `rawolapistub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in both
  `rawolapi.cpp` and `rawolapi.h`, keeping the dead `RAChatEventSink`
  bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_rawolapi.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "rawolapi"


def strip_comments(text: str) -> str:
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("rawolapi.cpp", "rawolapi.h", "rawolapistub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_rawolapi: %s is missing" % (root / name))

    source = strip_comments((root / "rawolapi.cpp").read_text())
    header = strip_comments((root / "rawolapi.h").read_text())
    stub = strip_comments((root / "rawolapistub.h").read_text())

    if not re.search(r'#\s*include\s*"rawolapistub\.h"', header):
        raise SystemExit("prepare_rawolapi: rawolapi.h does not include rawolapistub.h")

    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_rawolapi: expected the single WOLAPI_INTEGRATION guard in rawolapi.cpp")
    if header.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_rawolapi: expected the single WOLAPI_INTEGRATION guard in rawolapi.h")
    for dead in ("RAChatEventSink", "RADownloadEventSink", "RANetUtilEventSink"):
        if dead not in source or dead not in header:
            raise SystemExit("prepare_rawolapi: dead member lost: %s" % dead)

    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_rawolapi: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "rawolapi.cpp"),
         "-o", "/tmp/cnc_rawolapi_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_rawolapi: %d errors remain" % errors)
    print("prepare_rawolapi: whole unit inside #ifdef WOLAPI_INTEGRATION; empty closure; "
          "rawolapi.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
