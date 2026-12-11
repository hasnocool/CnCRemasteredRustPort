#!/usr/bin/env python3
"""Prepare the WOL_LOGN extraction for translation.

`REDALERT/WOL_LOGN.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/WOL_LOGN.CPP`, both protocol and shipped
defines): the whole unit is inside `#ifdef WOLAPI_INTEGRATION`
(`WOL_LOGN.CPP:16-662`), a macro neither define set defines, and there is
no `REDALERT/WOL_LOGN.H`, so no function in the unit is declared or defined
in the shipped build. The live translation is an empty translation unit
and the external closure is empty. This script checks exactly that:

* the single `#ifdef WOLAPI_INTEGRATION` guard survives in `wol_logn.cpp`,
  keeping the dead `WOL_Login_Dialog` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_wol_logn.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "wol_logn"


def strip_comments(text: str) -> str:
    # Line comments first: `//***...` separators contain a spurious `/*`.
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.S)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("wol_logn.cpp", "wol_lognstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_wol_logn: %s is missing" % (root / name))

    source = strip_comments((root / "wol_logn.cpp").read_text())
    stub = strip_comments((root / "wol_lognstub.h").read_text())

    # The measured fact: one `#ifdef WOLAPI_INTEGRATION` guard wraps the
    # whole unit. Keep it visible; do not delete the dead bodies.
    if source.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_wol_logn: expected the single WOLAPI_INTEGRATION guard in wol_logn.cpp")
    if "WOL_Login_Dialog" not in source:
        raise SystemExit("prepare_wol_logn: dead member lost: WOL_Login_Dialog")
    if "ReadSavedNicks" not in source:
        raise SystemExit("prepare_wol_logn: dead member lost: ReadSavedNicks")

    # The stub's only job is to record the empty closure: it must not grow,
    # or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_wol_logn: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "wol_logn.cpp"),
         "-o", "/tmp/cnc_wol_logn_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_wol_logn: %d errors remain" % errors)
    print("prepare_wol_logn: whole unit inside #ifdef WOLAPI_INTEGRATION; "
          "empty closure; wol_logn.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
