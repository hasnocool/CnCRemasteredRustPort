#!/usr/bin/env python3
"""Prepare the TOOLTIP extraction for translation.

`REDALERT/TOOLTIP.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/TOOLTIP.CPP`, both protocol and shipped
defines): the whole unit is inside `#if (0)//PG` (`TOOLTIP.CPP:17-294`),
and `REDALERT/TOOLTIP.H` is likewise inside `#ifdef WOLAPI_INTEGRATION`
(`TOOLTIP.H:18-74`), a macro neither define set defines, so
`ToolTipClass` is not declared in the shipped build. The live translation
is an empty translation unit and the external closure is empty. This
script checks exactly that:

* the header is routed at `tooltipstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `tooltip.cpp` and the
  `WOLAPI_INTEGRATION` guard survives in `tooltip.h`, keeping the dead
  `ToolTipClass` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_tooltip.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "tooltip"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("tooltip.cpp", "tooltip.h", "tooltipstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_tooltip: %s is missing" % (root / name))

    source = strip_comments((root / "tooltip.cpp").read_text())
    header = strip_comments((root / "tooltip.h").read_text())
    stub = strip_comments((root / "tooltipstub.h").read_text())

    if not re.search(r'#\s*include\s*"tooltipstub\.h"', header):
        raise SystemExit("prepare_tooltip: tooltip.h does not include tooltipstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit in the
    # .cpp, and the header is wrapped whole in `#ifdef WOLAPI_INTEGRATION`.
    # Keep both visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_tooltip: expected the single #if (0) guard in tooltip.cpp")
    if header.count("#ifdef WOLAPI_INTEGRATION") != 1:
        raise SystemExit("prepare_tooltip: expected the single WOLAPI_INTEGRATION guard in tooltip.h")
    if "ToolTipClass" not in source or "ToolTipClass" not in header:
        raise SystemExit("prepare_tooltip: dead member lost: ToolTipClass")
    if "GadgetClass" not in header:
        raise SystemExit("prepare_tooltip: dead member lost: GadgetClass")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_tooltip: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "tooltip.cpp"),
         "-o", "/tmp/cnc_tooltip_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_tooltip: %d errors remain" % errors)
    print("prepare_tooltip: whole unit inside #if (0); empty closure; "
          "tooltip.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
