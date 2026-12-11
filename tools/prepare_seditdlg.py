#!/usr/bin/env python3
"""Prepare the SEDITDLG extraction for translation.

`REDALERT/SEDITDLG.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/SEDITDLG.CPP`): the whole body is inside
`#ifdef WOLAPI_INTEGRATION` (`SEDITDLG.CPP:16-383`), and `REDALERT/SEDITDLG.H`
carries the matching guard (line 16 to line 53), so none of `SimpleEditDlgClass` is declared or defined in the shipped build.
The live translation is an empty translation unit and the external closure
is empty. This script checks exactly that:

* the header is routed at `seditdlgstub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in both
  `seditdlg.cpp` and `seditdlg.h`, keeping the dead `SimpleEditDlgClass`
  bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_seditdlg.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "seditdlg"


def strip_comments(text: str) -> str:
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("seditdlg.cpp", "seditdlg.h", "seditdlgstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_seditdlg: %s is missing" % (root / name))

    source = strip_comments((root / "seditdlg.cpp").read_text())
    header = strip_comments((root / "seditdlg.h").read_text())
    stub = strip_comments((root / "seditdlgstub.h").read_text())

    if not re.search(r'#\s*include\s*"seditdlgstub\.h"', header):
        raise SystemExit("prepare_seditdlg: seditdlg.h does not include seditdlgstub.h")

    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_seditdlg: expected the single WOLAPI_INTEGRATION guard in seditdlg.cpp")
    if header.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_seditdlg: expected the single WOLAPI_INTEGRATION guard in seditdlg.h")
    for dead in ("SimpleEditDlgClass",):
        if dead not in source or dead not in header:
            raise SystemExit("prepare_seditdlg: dead member lost: %s" % dead)

    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_seditdlg: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "seditdlg.cpp"),
         "-o", "/tmp/cnc_seditdlg_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_seditdlg: %d errors remain" % errors)
    print("prepare_seditdlg: whole unit inside #ifdef WOLAPI_INTEGRATION; empty closure; "
          "seditdlg.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
