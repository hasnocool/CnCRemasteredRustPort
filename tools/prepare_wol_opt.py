#!/usr/bin/env python3
"""Prepare the WOL_OPT extraction for translation.

`REDALERT/WOL_OPT.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/WOL_OPT.CPP`, under both the protocol
defines and `--defines shipped`): the whole unit is inside
`#ifdef WOLAPI_INTEGRATION` (`WOL_OPT.CPP:16-254`), a macro no shipped
build defines, so `WOL_Options_Dialog` is neither declared nor defined
in the shipped build. The live translation is an empty translation
unit and the external closure is empty. This script checks exactly
that:

* the stub is routed at `wol_optstub.h` (the K1 include point);
* the single `#ifdef WOLAPI_INTEGRATION` guard survives in
  `wol_opt.cpp`, keeping the dead `WOL_Options_Dialog` body visible
  instead of deleting it;
* the stub carries no closure member, because the measured closure is
  empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_wol_opt.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "wol_opt"


def strip_comments(text: str) -> str:
    # Line comments first: a `//***...` banner contains `/*`, which would
    # otherwise swallow the code up to the next `*/`.
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("wol_opt.cpp", "wol_optstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_wol_opt: %s is missing" % (root / name))

    source = strip_comments((root / "wol_opt.cpp").read_text())
    stub = strip_comments((root / "wol_optstub.h").read_text())

    if not re.search(r'#\s*include\s*"wol_optstub\.h"', source):
        raise SystemExit("prepare_wol_opt: wol_opt.cpp does not include wol_optstub.h")

    # The measured fact: one `#ifdef WOLAPI_INTEGRATION` guard wraps the
    # whole unit. Keep it visible; do not delete the dead body.
    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit(
            "prepare_wol_opt: expected the single #ifdef WOLAPI_INTEGRATION guard in wol_opt.cpp")
    if "WOL_Options_Dialog" not in source:
        raise SystemExit("prepare_wol_opt: dead member lost: WOL_Options_Dialog")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_wol_opt: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "wol_opt.cpp"),
         "-o", "/tmp/cnc_wol_opt_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_wol_opt: %d errors remain" % errors)
    print("prepare_wol_opt: whole unit inside #ifdef WOLAPI_INTEGRATION; "
          "empty closure; wol_opt.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
