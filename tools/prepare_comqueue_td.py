#!/usr/bin/env python3
"""Prepare the COMQUEUE extraction for translation.

`TIBERIANDAWN/COMQUEUE.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py TIBERIANDAWN/COMQUEUE.CPP`): the whole unit is inside
`#if (0)` (line 52 to the closing `#endif` at line 1009), and the guard
even precedes `#include "function.h"`, so no `CommQueueClass` method is
defined in the shipped build. `TIBERIANDAWN/COMQUEUE.H` is NOT inside
`#if (0)`: it declares `SendQueueType`, `ReceiveQueueType`, and
`CommQueueClass` (included by `SEQCONN.H`), but it carries declarations
only, no definitions, and needs no external type. The live translation
of the .CPP unit is an empty translation unit and the external closure
is empty. This script checks exactly that:

* the header is routed at `comqueuestub.h` (the K1 include point);
* the single `#if (0)` guard survives in `comqueue.cpp`, keeping the
  dead `CommQueueClass` bodies visible instead of deleting them;
* the header still declares the three live types (declarations only);
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_comqueue_td.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "comqueue_td"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("comqueue.cpp", "comqueue_td.h", "comqueuestub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_comqueue_td: %s is missing" % (root / name))

    source = strip_comments((root / "comqueue.cpp").read_text(errors="replace"))
    header = strip_comments((root / "comqueue_td.h").read_text(errors="replace"))
    stub = strip_comments((root / "comqueuestub.h").read_text(errors="replace"))

    if not re.search(r'#\s*include\s*"comqueuestub\.h"', header):
        raise SystemExit("prepare_comqueue_td: comqueue_td.h does not include comqueuestub.h")

    # The measured fact: one `#if (0)` guard wraps the whole .CPP unit.
    # Keep it visible; do not delete the dead bodies during extraction.
    # The header is live declarations only: no `#if (0)` there.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_comqueue_td: expected the single #if (0) guard in comqueue.cpp")
    if header.count("#if (0)") != 0:
        raise SystemExit("prepare_comqueue_td: comqueue_td.h unexpectedly gained an #if (0) guard")
    if "CommQueueClass" not in source or "CommQueueClass" not in header:
        raise SystemExit("prepare_comqueue_td: dead member lost: CommQueueClass")
    if "SendQueueType" not in header or "ReceiveQueueType" not in header:
        raise SystemExit("prepare_comqueue_td: live declaration lost: SendQueueType/ReceiveQueueType")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_comqueue_td: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "comqueue.cpp"),
         "-o", "/tmp/cnc_comqueue_td_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_comqueue_td: %d errors remain" % errors)
    print("prepare_comqueue_td: whole .CPP unit inside #if (0); header declarations "
          "only; empty closure; comqueue.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
