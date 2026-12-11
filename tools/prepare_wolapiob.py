#!/usr/bin/env python3
"""Prepare the WOLAPIOB extraction for translation.

`REDALERT/WOLAPIOB.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/WOLAPIOB.CPP`): the whole body is inside
`#ifdef WOLAPI_INTEGRATION` (`WOLAPIOB.CPP:16-3432`), and `REDALERT/WOLAPIOB.H`
carries the matching guard (line 16), so neither `WolapiObject` methods
nor `HostNameFromGameChannelName` is declared or defined in the shipped build.
The live translation is an empty translation unit and the external closure
is empty. This script checks exactly that:

* the header is routed at `wolapiobstub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in both
  `wolapiob.cpp` and `wolapiob.h`, keeping the dead `WolapiObject`
  bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_wolapiob.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "wolapiob"


def strip_comments(text: str) -> str:
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("wolapiob.cpp", "wolapiob.h", "wolapiobstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_wolapiob: %s is missing" % (root / name))

    source = strip_comments((root / "wolapiob.cpp").read_text(errors="replace"))
    header = strip_comments((root / "wolapiob.h").read_text(errors="replace"))
    stub = strip_comments((root / "wolapiobstub.h").read_text(errors="replace"))

    if not re.search(r'#\s*include\s*"wolapiobstub\.h"', header):
        raise SystemExit("prepare_wolapiob: wolapiob.h does not include wolapiobstub.h")

    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_wolapiob: expected the single WOLAPI_INTEGRATION guard in wolapiob.cpp")
    if header.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_wolapiob: expected the single WOLAPI_INTEGRATION guard in wolapiob.h")
    if "WolapiObject" not in source or "WolapiObject" not in header:
        raise SystemExit("prepare_wolapiob: dead member lost: WolapiObject")
    if "HostNameFromGameChannelName" not in source:
        raise SystemExit("prepare_wolapiob: dead member lost: WolapiObject/HostNameFromGameChannelName")

    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_wolapiob: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "wolapiob.cpp"),
         "-o", "/tmp/cnc_wolapiob_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_wolapiob: %d errors remain" % errors)
    print("prepare_wolapiob: whole unit inside #ifdef WOLAPI_INTEGRATION; empty closure; "
          "wolapiob.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
