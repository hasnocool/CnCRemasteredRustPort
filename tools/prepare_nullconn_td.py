#!/usr/bin/env python3
"""Prepare the nullconn_td extraction for translation.

`TIBERIANDAWN/NULLCONN.CPP` measures 0 own live lines and an empty
class set (`tools/measure_units.py --defines shipped
TIBERIANDAWN/NULLCONN.CPP`): the whole `NullModemConnClass`
implementation is inside `#if (0)` (line 46 through line 267), so no
constructor, destructor, `Init`, `Send`, `Compute_CRC`, or
`Packet_Overhead_Size` is defined in the shipped build. (The live
unit is the separate `REDALERT/NULLCONN.CPP`, `cnc_nullconn`.)
The live translation is an empty translation unit and the external
closure is empty. This script checks exactly that:

* the header is routed at `nullconnstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `nullconn.cpp`, keeping the
  dead bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure
  is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_nullconn_td.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "nullconn_td"
DEAD = ("NullModemConnClass", "Init", "Send", "Compute_CRC", "Packet_Overhead_Size")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("nullconn.cpp", "nullconn_td.h", "nullconnstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_nullconn_td: %s is missing" % (root / name))

    source = strip_comments((root / "nullconn.cpp").read_text())
    header = strip_comments((root / "nullconn_td.h").read_text())
    stub = strip_comments((root / "nullconnstub.h").read_text())

    if not re.search(r'#\s*include\s*"nullconnstub\.h"', header):
        raise SystemExit("prepare_nullconn_td: nullconn_td.h does not include nullconnstub.h")

    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_nullconn_td: expected the single #if (0) guard in nullconn.cpp")
    for member in DEAD:
        if member not in source:
            raise SystemExit("prepare_nullconn_td: dead member lost: %s" % member)

    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_nullconn_td: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "nullconn.cpp"),
         "-o", "/tmp/cnc_nullconn_td_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_nullconn_td: %d errors remain" % errors)
    print("prepare_nullconn_td: whole unit inside #if (0); empty closure; "
          "nullconn.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
