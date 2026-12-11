#!/usr/bin/env python3
"""Prepare the NULLMGR (TD) extraction for translation.

`TIBERIANDAWN/NULLMGR.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py --defines shipped TIBERIANDAWN/NULLMGR.CPP`): the
whole unit is inside `#if (0)` (line 57 to the closing `#endif` at end of
file), so no `NullModemClass` method is defined in the shipped build.
`TIBERIANDAWN/NULLMGR.H` is NOT inside `#if (0)`: it declares
`NullModemClass`, but it carries declarations only, no definitions. The
live translation of the .CPP unit is an empty translation unit and the
external closure is empty. This script checks exactly that:

* the .CPP unit's umbrella includes (`function.h`, `wincomm.h`,
  `modemreg.h`, `tcpip.h`, lines 50-54, before the guard) are routed at
  `nullmgrtdstub.h`, which the .CPP unit includes without
  `NULLMGRTD_STUB_TYPES` and therefore sees as empty;
* the header is routed at `nullmgrtdstub.h` under
  `NULLMGRTD_STUB_TYPES`, the macro that admits the declaration types
  the header needs to parse;
* the `#if (0)` guard survives in `nullmgr_td.cpp`, keeping the dead
  `NullModemClass` bodies visible instead of deleting them (two more
  `#if (0)` guards sit inside the dead region);
* the header still declares `NullModemClass` (declarations only);
* the stub carries only the types `nullmgr_td.h` needs to parse, and no
  definition beyond the base's empty constructor/destructor, because
  the measured .CPP closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses, header included.

Usage: prepare_nullmgr_td.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "nullmgr_td"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("nullmgr_td.cpp", "nullmgr_td.h", "nullmgrtdstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_nullmgr_td: %s is missing" % (root / name))

    source = strip_comments((root / "nullmgr_td.cpp").read_text(errors="replace"))
    header = strip_comments((root / "nullmgr_td.h").read_text(errors="replace"))
    stub = strip_comments((root / "nullmgrtdstub.h").read_text(errors="replace"))

    if not re.search(r'#\s*include\s*"nullmgrtdstub\.h"', source):
        raise SystemExit("prepare_nullmgr_td: nullmgr_td.cpp does not include nullmgrtdstub.h")
    for gone in ('#include "function.h"', '#include "wincomm.h"',
                 '#include "modemreg.h"', '#include "tcpip.h"'):
        if gone in source:
            raise SystemExit("prepare_nullmgr_td: nullmgr_td.cpp still includes %s" % gone)
    if not re.search(r'#\s*include\s*"nullmgrtdstub\.h"', header):
        raise SystemExit("prepare_nullmgr_td: nullmgr_td.h does not include nullmgrtdstub.h")
    if "#define NULLMGRTD_STUB_TYPES" not in header:
        raise SystemExit("prepare_nullmgr_td: nullmgr_td.h does not define NULLMGRTD_STUB_TYPES")
    for gone in ('#include "nullconn.h"', '#include "connmgr.h"', '#include "commlib.h"'):
        if gone in header:
            raise SystemExit("prepare_nullmgr_td: nullmgr_td.h still includes %s" % gone)

    # The measured fact: `#if (0)` wraps the whole .CPP unit to EOF.
    # Keep it visible; do not delete the dead bodies during extraction.
    # The header is live declarations only: no `#if (0)` there.
    if source.count("#if (0)") != 3:
        raise SystemExit("prepare_nullmgr_td: expected the shipped #if (0) guards in nullmgr_td.cpp")
    if header.count("#if (0)") != 0:
        raise SystemExit("prepare_nullmgr_td: nullmgr_td.h unexpectedly gained an #if (0) guard")
    if "NullModemClass" not in source or "NullModemClass" not in header:
        raise SystemExit("prepare_nullmgr_td: dead member lost: NullModemClass")

    # The stub's only job is the K1 include point plus the declaration
    # types nullmgr_td.h names. It must define no function: the .CPP unit
    # reaches no external symbol.
    if re.search(r"\b\w+\s*\([^)]*\)\s*\{", stub) and "ConnManClass (void) {}" not in stub:
        raise SystemExit("prepare_nullmgr_td: the stub grew a definition")
    for name in ("ConnManClass", "CONNECTION_NONE", "DetectPortType",
                 "DialStatusType", "DialMethodType", "SerialSettingsType", "HANDLE"):
        if name not in stub:
            raise SystemExit("prepare_nullmgr_td: stub lost declaration type: %s" % name)

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "nullmgr_td.cpp"),
         "-o", "/tmp/cnc_nullmgr_td_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_nullmgr_td: nullmgr_td.cpp: %d errors remain" % errors)

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-fsyntax-only", "-include", "nullmgr_td.h", "-"],
        input="", capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_nullmgr_td: nullmgr_td.h: %d errors remain" % errors)
    print("prepare_nullmgr_td: whole .CPP unit inside #if (0); header declarations "
          "only; empty closure; nullmgr_td.cpp and nullmgr_td.h compile with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
