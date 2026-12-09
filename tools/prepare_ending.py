#!/usr/bin/env python3
"""Prepare the ENDING extraction for translation.

`REDALERT/ENDING.CPP` measures 6 own live lines and an empty class set. Both
functions it defines -- `GDI_Ending` and `Nod_Ending` -- have their entire
bodies inside `#ifdef NEVER`, so the live translation is two empty functions
and the external closure is empty. This script checks exactly that:

* the umbrella is routed at `ending.h` and the stub at `endingstub.h`;
* both defined members survive;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses;
* the stub carries no closure member, because the measured closure is empty.

Every rewrite is guarded, so a second run changes nothing and the post state is
asserted rather than the reduction.

Usage: prepare_ending.py <extraction-dir>
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ending"
MEMBERS = ("GDI_Ending", "Nod_Ending")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("ending.cpp", "ending.h", "endingstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_ending: %s is missing" % (root / name))

    source = strip_comments((root / "ending.cpp").read_text())
    header = strip_comments((root / "ending.h").read_text())
    stub = strip_comments((root / "endingstub.h").read_text())

    if re.search(r'#\s*include\s*"function\.h"', source):
        raise SystemExit("prepare_ending: the umbrella survived in ending.cpp")
    if not re.search(r'#\s*include\s*"ending\.h"', source):
        raise SystemExit("prepare_ending: ending.cpp is not routed at ending.h")
    if not re.search(r'#\s*include\s*"endingstub\.h"', header):
        raise SystemExit("prepare_ending: ending.h does not include endingstub.h")

    for bad in ("function.h", "FUNCTION.H", "windows.h", "__asm", "#pragma aux"):
        if bad in source or bad in stub:
            raise SystemExit("prepare_ending: non-portable spelling survived: " + bad)

    for member in MEMBERS:
        if not re.search(r"\bvoid\s+%s\s*\(\s*void\s*\)" % re.escape(member), source):
            raise SystemExit("prepare_ending: source member missing: " + member)
        if not re.search(r"\bvoid\s+%s\s*\(\s*void\s*\)\s*;" % re.escape(member), header):
            raise SystemExit("prepare_ending: header declaration missing: " + member)

    # Both bodies are compiled out by the shipped `#ifdef NEVER` guard. Keep
    # that measured fact visible instead of dropping it during extraction.
    if source.count("#ifdef NEVER") != 2:
        raise SystemExit("prepare_ending: expected both bodies inside #ifdef NEVER")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_ending: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-isystem", str(root.parent.parent / "win32shim"),
         "-c", str(root / "ending.cpp"),
         "-o", "/tmp/cnc_ending_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_ending: %d errors remain" % errors)
    print("prepare_ending: both bodies under #ifdef NEVER; empty closure; "
          "ending.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
