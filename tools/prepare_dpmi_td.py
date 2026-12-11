#!/usr/bin/env python3
"""Prepare the DPMI extraction for translation.

`TIBERIANDAWN/DPMI.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py TIBERIANDAWN/DPMI.CPP`): the whole unit is inside
`#if (0)` (`DPMI.CPP:36-172`), and `TIBERIANDAWN/DPMI.H` is only included from inside that dead guard,
so it contributes nothing to this translation unit. The live
translation is an empty translation unit and the external closure is empty.
This script checks exactly that:

* the header is routed at `dpmistub.h` (the K1 include point);
* the single `#if (0)` guard survives in `dpmi.cpp`, keeping the dead
  `DOSSegmentClass` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_dpmi_td.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "dpmi_td"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("dpmi.cpp", "dpmi.h", "dpmistub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_dpmi_td: %s is missing" % (root / name))

    source = strip_comments((root / "dpmi.cpp").read_text())
    header = strip_comments((root / "dpmi.h").read_text())
    stub = strip_comments((root / "dpmistub.h").read_text())

    if not re.search(r'#\s*include\s*"dpmistub\.h"', header):
        raise SystemExit("prepare_dpmi_td: dpmi.h does not include dpmistub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit.
    # Keep it visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_dpmi_td: expected the single #if (0) guard in dpmi.cpp")
    # DPMI.H is not itself dead-guarded; it is only included from inside
    # the dead guard in DPMI.CPP, so it contributes nothing to this unit.
    if header.count("#if (0)") != 0:
        raise SystemExit("prepare_dpmi_td: dpmi.h unexpectedly gained a #if (0) guard")
    if "DOSSegmentClass" not in source or "DOSSegmentClass" not in header:
        raise SystemExit("prepare_dpmi_td: dead member lost: DOSSegmentClass")
    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_dpmi_td: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "dpmi.cpp"),
         "-o", "/tmp/cnc_dpmi_td_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_dpmi_td: %d errors remain" % errors)
    print("prepare_dpmi_td: whole unit inside #if (0); empty closure; "
          "dpmi.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
