#!/usr/bin/env python3
"""Prepare the WOL_DNLD extraction for translation.

`REDALERT/WOL_DNLD.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/WOL_DNLD.CPP`, and likewise with
`--defines shipped`): the whole unit is inside
`#ifdef WOLAPI_INTEGRATION` (`WOL_DNLD.CPP:16-260`), and that macro is
never defined in the shipped build, so `WOL_Download_Dialog` is neither
declared nor defined in the shipped build. There is no shipped
`WOL_DNLD.H`. The live translation is an empty translation unit and the
external closure is empty. This script checks exactly that:

* the header is routed at `wol_dnldstub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in `wol_dnld.cpp`,
  keeping the dead `WOL_Download_Dialog` body visible instead of deleting it;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_wol_dnld.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "wol_dnld"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("wol_dnld.cpp", "wol_dnld.h", "wol_dnldstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_wol_dnld: %s is missing" % (root / name))

    raw_source = (root / "wol_dnld.cpp").read_text()
    source = strip_comments(raw_source)
    header = strip_comments((root / "wol_dnld.h").read_text())
    stub = strip_comments((root / "wol_dnldstub.h").read_text())

    if not re.search(r'#\s*include\s*"wol_dnldstub\.h"', header):
        raise SystemExit("prepare_wol_dnld: wol_dnld.h does not include wol_dnldstub.h")

    # The measured fact: one `#ifdef WOLAPI_INTEGRATION` guard wraps the
    # whole unit. Keep it visible; do not delete the dead body.
    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_wol_dnld: expected the single #ifdef WOLAPI_INTEGRATION guard in wol_dnld.cpp")
    if "WOL_Download_Dialog" not in raw_source:
        raise SystemExit("prepare_wol_dnld: dead member lost: WOL_Download_Dialog")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_wol_dnld: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "wol_dnld.cpp"),
         "-o", "/tmp/cnc_wol_dnld_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_wol_dnld: %d errors remain" % errors)
    print("prepare_wol_dnld: whole unit inside #ifdef WOLAPI_INTEGRATION; empty closure; "
          "wol_dnld.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
