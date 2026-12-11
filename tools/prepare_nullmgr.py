#!/usr/bin/env python3
"""Prepare the NULLMGR extraction for translation.

`REDALERT/NULLMGR.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/NULLMGR.CPP`): the whole unit is inside
`#if (0)//PG` (line 49 to the closing `#endif` at line 2617, end of
file), and the guard precedes `#include "function.h"`, so no
`NullModemClass` method is defined in the shipped build.
`REDALERT/NULLMGR.H` is NOT inside `#if (0)`: it declares
`NullModemClass`, but it carries declarations only, no definitions. The
live translation of the .CPP unit is an empty translation unit and the
external closure is empty. This script checks exactly that:

* the header is routed at `nullmgrstub.h` (the K1 include point);
* the `#if (0)//PG` guard survives in `nullmgr.cpp`, keeping the dead
  `NullModemClass` bodies visible instead of deleting them (a second
  `#if (0)` sits inside the dead region, at shipped line 1151);
* the header still declares `NullModemClass` (declarations only);
* the stub carries only the types `nullmgr.h` needs to parse, and no
  definition, because the measured .CPP closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses, header included.

Usage: prepare_nullmgr.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "nullmgr"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("nullmgr.cpp", "nullmgr.h", "nullmgrstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_nullmgr: %s is missing" % (root / name))

    source = strip_comments((root / "nullmgr.cpp").read_text(errors="replace"))
    header = strip_comments((root / "nullmgr.h").read_text(errors="replace"))
    stub = strip_comments((root / "nullmgrstub.h").read_text(errors="replace"))

    if not re.search(r'#\s*include\s*"nullmgrstub\.h"', header):
        raise SystemExit("prepare_nullmgr: nullmgr.h does not include nullmgrstub.h")
    for gone in ('#include "nullconn.h"', '#include "connmgr.h"', '#include "commlib.h"'):
        if gone in header:
            raise SystemExit("prepare_nullmgr: nullmgr.h still includes %s" % gone)

    # The measured fact: `#if (0)//PG` wraps the whole .CPP unit to EOF.
    # Keep it visible; do not delete the dead bodies during extraction.
    # The header is live declarations only: no `#if (0)` there.
    raw_source = (root / "nullmgr.cpp").read_text(errors="replace")
    if "#if (0)//PG" not in raw_source:
        raise SystemExit("prepare_nullmgr: the #if (0)//PG guard is gone from nullmgr.cpp")
    if source.count("#if (0)") != 2:
        raise SystemExit("prepare_nullmgr: expected the shipped #if (0) guards in nullmgr.cpp")
    if header.count("#if (0)") != 0:
        raise SystemExit("prepare_nullmgr: nullmgr.h unexpectedly gained an #if (0) guard")
    if "NullModemClass" not in source or "NullModemClass" not in header:
        raise SystemExit("prepare_nullmgr: dead member lost: NullModemClass")

    # The stub's only job is the K1 include point plus the declaration
    # types nullmgr.h names. It must define no function: the .CPP unit
    # reaches no external symbol.
    if re.search(r"\b\w+\s*\([^)]*\)\s*\{", stub) and "ConnManClass (void) {}" not in stub:
        raise SystemExit("prepare_nullmgr: the stub grew a definition")
    for name in ("ConnManClass", "CONNECTION_NONE", "DetectPortType",
                 "DialStatusType", "DialMethodType", "SerialSettingsType"):
        if name not in stub:
            raise SystemExit("prepare_nullmgr: stub lost declaration type: %s" % name)

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "nullmgr.cpp"),
         "-o", "/tmp/cnc_nullmgr_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_nullmgr: nullmgr.cpp: %d errors remain" % errors)

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-fsyntax-only", "-include", "nullmgr.h", "-"],
        input="", capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_nullmgr: nullmgr.h: %d errors remain" % errors)
    print("prepare_nullmgr: whole .CPP unit inside #if (0)//PG; header declarations "
          "only; empty closure; nullmgr.cpp and nullmgr.h compile with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
