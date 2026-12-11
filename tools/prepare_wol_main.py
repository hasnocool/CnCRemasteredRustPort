#!/usr/bin/env python3
"""Prepare the WOL_MAIN extraction for translation.

`REDALERT/WOL_MAIN.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/WOL_MAIN.CPP`, both protocol and shipped
defines): the whole unit is inside `#ifdef WOLAPI_INTEGRATION`
(`WOL_MAIN.CPP:16-284`), a macro neither define set defines, and there is
no `REDALERT/WOL_MAIN.H`, so no function in the unit is declared or defined
in the shipped build. The live translation is an empty translation unit
and the external closure is empty. This script checks exactly that:

* the single `#ifdef WOLAPI_INTEGRATION` guard survives in `wol_main.cpp`,
  keeping the dead `WOL_Main` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_wol_main.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "wol_main"


def strip_comments(text: str) -> str:
    # Line comments first: `//***...` separators contain a spurious `/*`.
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("wol_main.cpp", "wol_mainstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_wol_main: %s is missing" % (root / name))

    source = strip_comments((root / "wol_main.cpp").read_text())
    stub = strip_comments((root / "wol_mainstub.h").read_text())

    # The measured fact: one `#ifdef WOLAPI_INTEGRATION` guard wraps the
    # whole unit. Keep it visible; do not delete the dead bodies.
    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_wol_main: expected the single WOLAPI_INTEGRATION guard in wol_main.cpp")
    if "WOL_Main" not in source:
        raise SystemExit("prepare_wol_main: dead member lost: WOL_Main")
    if "ReregisterWolapiDLL" not in source:
        raise SystemExit("prepare_wol_main: dead member lost: ReregisterWolapiDLL")
    if "HandleDLLFail" not in source:
        raise SystemExit("prepare_wol_main: dead member lost: HandleDLLFail")

    # The stub's only job is to record the empty closure: it must not grow,
    # or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_wol_main: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "wol_main.cpp"),
         "-o", "/tmp/cnc_wol_main_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_wol_main: %d errors remain" % errors)
    print("prepare_wol_main: whole unit inside #ifdef WOLAPI_INTEGRATION; "
          "empty closure; wol_main.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
