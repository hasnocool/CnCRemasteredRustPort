#!/usr/bin/env python3
"""Prepare the WOLEDIT extraction for translation.

`REDALERT/WOLEDIT.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/WOLEDIT.CPP`, both default and
`--defines shipped`): the whole unit is inside
`#ifdef WOLAPI_INTEGRATION` (`WOLEDIT.CPP:16-164`), and
`REDALERT/WOLEDIT.H` is likewise inside `#ifdef WOLAPI_INTEGRATION`
(`WOLEDIT.H:16-40`), so `WOLEditClass` is not declared or defined in the
shipped build. `WOLAPI_INTEGRATION` is never defined anywhere in the
tree (only `#ifdef` uses exist). The live translation is an empty
translation unit and the external closure is empty. This script checks
exactly that:

* the header is routed at `woleditstub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in both
  `woledit.cpp` and `woledit.h`, keeping the dead `WOLEditClass` bodies
  visible instead of deleting them;
* the stub carries no closure member, because the measured closure is
  empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_woledit.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "woledit"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("woledit.cpp", "woledit.h", "woleditstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_woledit: %s is missing" % (root / name))

    source = strip_comments((root / "woledit.cpp").read_text())
    header = strip_comments((root / "woledit.h").read_text())
    stub = strip_comments((root / "woleditstub.h").read_text())

    if not re.search(r'#\s*include\s*"woleditstub\.h"', header):
        raise SystemExit("prepare_woledit: woledit.h does not include woleditstub.h")
    # The measured fact: one `#ifdef WOLAPI_INTEGRATION` guard wraps the
    # whole unit in each file. Keep it visible; do not delete the dead
    # bodies during extraction.
    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_woledit: expected the single #ifdef WOLAPI_INTEGRATION guard in woledit.cpp")
    if header.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_woledit: expected the single #ifdef WOLAPI_INTEGRATION guard in woledit.h")

    # Member presence is checked on the raw text: the dead bodies contain
    # a `/* ... */` comment block whose naive stripping would swallow the
    # `WOLEditClass::Draw_Text` definition that follows it.
    raw_source = (root / "woledit.cpp").read_text()
    raw_header = (root / "woledit.h").read_text()
    if "WOLEditClass" not in raw_source or "WOLEditClass" not in raw_header:
        raise SystemExit("prepare_woledit: dead member lost: WOLEditClass")
    if "bTabKeyPressedHack" not in raw_source:
        raise SystemExit("prepare_woledit: dead member lost: bTabKeyPressedHack")
    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_woledit: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "woledit.cpp"),
         "-o", "/tmp/cnc_woledit_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_woledit: %d errors remain" % errors)
    print("prepare_woledit: whole unit inside #ifdef WOLAPI_INTEGRATION; "
          "empty closure; woledit.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
