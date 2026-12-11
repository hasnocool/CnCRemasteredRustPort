#!/usr/bin/env python3
"""Prepare the INIBIN extraction for translation.

`REDALERT/INIBIN.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/INIBIN.CPP`): the 36-line unit is only
the license/header comment block plus `#include "function.h"` (line 36),
and no `INIBIN.H` exists in the shipped tree. The live translation is an
empty translation unit and the external closure is empty. This script
checks exactly that:

* the cpp is routed at `inibinstub.h` (the K1 include point, in place of
  the umbrella `function.h`);
* no live code survives comment/preprocessor stripping in `inibin.cpp`;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_inibin.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "inibin"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("inibin.cpp", "inibinstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_inibin: %s is missing" % (root / name))

    source = strip_comments((root / "inibin.cpp").read_text())
    stub = strip_comments((root / "inibinstub.h").read_text())

    if not re.search(r'#\s*include\s*"inibinstub\.h"', source):
        raise SystemExit("prepare_inibin: inibin.cpp does not include inibinstub.h")
    if "function.h" in source:
        raise SystemExit("prepare_inibin: umbrella function.h survived in inibin.cpp")

    # The measured fact: no live code at all beyond the include line.
    live = re.sub(r"^#.*$", "", source, flags=re.M)
    if live.strip():
        raise SystemExit("prepare_inibin: live code grew beyond the empty unit: %r" % live.strip()[:200])

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_inibin: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "inibin.cpp"),
         "-o", "/tmp/cnc_inibin_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_inibin: %d errors remain" % errors)
    print("prepare_inibin: include-only unit; empty closure; "
          "inibin.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
