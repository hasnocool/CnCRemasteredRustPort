#!/usr/bin/env python3
"""Prepare the SENDFILE extraction for translation.

`REDALERT/SENDFILE.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py --defines shipped REDALERT/SENDFILE.CPP`, and the
same with the true-false protocol defines): the whole unit is inside
`#if (0)//PG` (`SENDFILE.CPP:42` to end of file). There is no vendor
`SENDFILE.H`; the externs live in `EXTERNS.H`. The live
translation is an empty translation unit and the external closure is empty.
This script checks exactly that:

* the header is routed at `sendfilestub.h` (the K1 include point);
* the single `#if (0)` guard survives in `sendfile.cpp`, keeping the dead
  `Get_Scenario_File_From_Host`/`Send_Remote_File` bodies visible instead
  of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_sendfile.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "sendfile"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("sendfile.cpp", "sendfile.h", "sendfilestub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_sendfile: %s is missing" % (root / name))

    source = strip_comments((root / "sendfile.cpp").read_text())
    header = strip_comments((root / "sendfile.h").read_text())
    stub = strip_comments((root / "sendfilestub.h").read_text())

    if not re.search(r'#\s*include\s*"sendfilestub\.h"', header):
        raise SystemExit("prepare_sendfile: sendfile.h does not include sendfilestub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit. Keep it
    # visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_sendfile: expected the single #if (0) guard in sendfile.cpp")
    if "Get_Scenario_File_From_Host" not in source or "Send_Remote_File" not in source:
        raise SystemExit("prepare_sendfile: dead member lost: Get_Scenario_File_From_Host/Send_Remote_File")
    if "Receive_Remote_File" not in source:
        raise SystemExit("prepare_sendfile: dead member lost: Receive_Remote_File")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_sendfile: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "sendfile.cpp"),
         "-o", "/tmp/cnc_sendfile_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_sendfile: %d errors remain" % errors)
    print("prepare_sendfile: whole unit inside #if (0); empty closure; "
          "sendfile.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
