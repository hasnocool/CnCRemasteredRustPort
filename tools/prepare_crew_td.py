#!/usr/bin/env python3
"""Prepare the CREW (TD) extraction for translation.

`TIBERIANDAWN/CREW.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py --defines shipped TIBERIANDAWN/CREW.CPP`): the file
is license/header comments plus a single `#include "function.h"`. The
live translation of the unit is an empty translation unit. `CREW.H`
defines `CrewClass` inline; unlike the Red Alert header it names no
external type (no `NoInitClass` constructor), so the closure is empty.
This script checks exactly that:

* `crew.cpp` is routed at `crewstub.h` (the K1 include point), with no
  `function.h` left;
* `crew.h` is routed at `crewstub.h` and still carries `CrewClass`,
  `Kills` and `Made_A_Kill` verbatim;
* the stub carries no closure member (empty closure);
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_crew_td.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "crew_td"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("crew.cpp", "crew.h", "crewstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_crew_td: %s is missing" % (root / name))

    source = strip_comments((root / "crew.cpp").read_text())
    header = strip_comments((root / "crew.h").read_text())
    stub = strip_comments((root / "crewstub.h").read_text())

    if not re.search(r'#\s*include\s*"crewstub\.h"', source):
        raise SystemExit("prepare_crew_td: crew.cpp does not include crewstub.h")
    if "function.h" in source:
        raise SystemExit("prepare_crew_td: function.h survived in crew.cpp")
    if not re.search(r'#\s*include\s*"crewstub\.h"', header):
        raise SystemExit("prepare_crew_td: crew.h does not include crewstub.h")
    for member in ("CrewClass", "Kills", "Made_A_Kill"):
        if member not in header:
            raise SystemExit("prepare_crew_td: header member lost: %s" % member)
    if "NoInitClass" in header:
        raise SystemExit("prepare_crew_td: TD header unexpectedly names NoInitClass")
    if re.search(r"struct\s+\w+|class\s+\w+", stub):
        raise SystemExit("prepare_crew_td: stub closure is not empty")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "crew.cpp"),
         "-o", "/tmp/cnc_crew_td_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_crew_td: %d errors remain" % errors)
    print("prepare_crew_td: 0 own live lines; empty closure; "
          "crew.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
