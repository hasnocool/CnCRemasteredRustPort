#!/usr/bin/env python3
"""Prepare the WOL_CGAM extraction for translation.

`REDALERT/WOL_CGAM.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/WOL_CGAM.CPP`, both `--defines shipped`
and the default true-false set): the whole body is inside
`#ifdef WOLAPI_INTEGRATION` (`WOL_CGAM.CPP:16-386`), and there is no
`REDALERT/WOL_CGAM.H` header at all, so neither `WOL_CreateGame_Dialog`
nor `SetPlayerCountList` is declared or defined in the shipped build.
The live translation is an empty translation unit and the external
closure is empty. This script checks exactly that:

* the cpp is routed at `wol_cgamstub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in `wol_cgam.cpp`,
  keeping the dead `WOL_CreateGame_Dialog` / `SetPlayerCountList`
  bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_wol_cgam.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "wol_cgam"


def strip_comments(text: str) -> str:
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("wol_cgam.cpp", "wol_cgamstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_wol_cgam: %s is missing" % (root / name))

    source = strip_comments((root / "wol_cgam.cpp").read_text())
    stub = strip_comments((root / "wol_cgamstub.h").read_text())

    if not re.search(r'#\s*include\s*"wol_cgamstub\.h"', source):
        raise SystemExit("prepare_wol_cgam: wol_cgam.cpp does not include wol_cgamstub.h")

    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_wol_cgam: expected the single WOLAPI_INTEGRATION guard in wol_cgam.cpp")
    if "WOL_CreateGame_Dialog" not in source:
        raise SystemExit("prepare_wol_cgam: dead member lost: WOL_CreateGame_Dialog")
    if "SetPlayerCountList" not in source:
        raise SystemExit("prepare_wol_cgam: dead member lost: SetPlayerCountList")

    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_wol_cgam: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "wol_cgam.cpp"),
         "-o", "/tmp/cnc_wol_cgam_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_wol_cgam: %d errors remain" % errors)
    print("prepare_wol_cgam: whole unit inside #ifdef WOLAPI_INTEGRATION; empty closure; "
          "wol_cgam.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
