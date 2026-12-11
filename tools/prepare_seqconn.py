#!/usr/bin/env python3
"""Prepare the SEQCONN extraction for translation.

`REDALERT/SEQCONN.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/SEQCONN.CPP`): the whole unit is inside
`#if (0)//PG` (`SEQCONN.CPP:42-560`), so every `SequencedConnClass` method
definition is compiled out of every build. `REDALERT/SEQCONN.H` is not
guarded -- it declares `SequencedConnClass : public ConnectionClass` --
but a declaration with no live definition contributes no function, global,
or type to the translation unit. The live translation is an empty
translation unit and the external closure is empty. This script checks
exactly that:

* the header is routed at `seqconnstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `seqconn.cpp`, keeping the dead
  `SequencedConnClass` bodies visible instead of deleting them;
* the header still declares `SequencedConnClass` over its shipped
  `connect.h`/`comqueue.h` includes;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_seqconn.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "seqconn"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("seqconn.cpp", "seqconn.h", "seqconnstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_seqconn: %s is missing" % (root / name))

    source = strip_comments((root / "seqconn.cpp").read_text())
    header = strip_comments((root / "seqconn.h").read_text())
    stub = strip_comments((root / "seqconnstub.h").read_text())

    if not re.search(r'#\s*include\s*"seqconnstub\.h"', header):
        raise SystemExit("prepare_seqconn: seqconn.h does not include seqconnstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit in the
    # .cpp. Keep it visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_seqconn: expected the single #if (0) guard in seqconn.cpp")
    if "SequencedConnClass" not in source or "SequencedConnClass" not in header:
        raise SystemExit("prepare_seqconn: dead member lost: SequencedConnClass")
    if "Send_Packet" not in source or "Receive_Packet" not in source:
        raise SystemExit("prepare_seqconn: dead member lost: Send_Packet/Receive_Packet")
    if '#include "connect.h"' not in header or '#include "comqueue.h"' not in header:
        raise SystemExit("prepare_seqconn: shipped header includes lost")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_seqconn: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "seqconn.cpp"),
         "-o", "/tmp/cnc_seqconn_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_seqconn: %d errors remain" % errors)
    print("prepare_seqconn: whole unit inside #if (0); empty closure; "
          "seqconn.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
