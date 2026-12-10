#!/usr/bin/env python3
"""Normalise the ``findpath`` extraction for cpp2rust.

``REDALERT/FINDPATH.CPP`` is the movement pathfinder: Point_Relative_To_Line,
FootClass::Unravel_Loop/Register_Cell/Find_Path/Follow_Edge/Optimize_Moves/
Safety_Point/Passable_Cell. Measured with
``tools/measure_units.py --defines shipped REDALERT/FINDPATH.CPP``: **497 own
live lines**, class set exactly ``['FootClass']``.

The pre-pass, idempotently:

1. routes ``#include "function.h"`` at ``findpath.h``;
2. asserts the extraction compiles to **0 errors** under the exact flags
   ``compile_commands.json`` uses (both TUs);
3. asserts every member of the module survived, the stub carries exactly
   the closure, and the shipped constants (map width, threat threshold,
   edge-follow cap, move costs) are still present.

Usage: prepare_findpath.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "findpath"

MEMBERS = (
    "Point_Relative_To_Line",
    "FootClass::Unravel_Loop",
    "FootClass::Register_Cell",
    "FootClass::Find_Path",
    "FootClass::Follow_Edge",
    "FootClass::Optimize_Moves",
    "FootClass::Safety_Point",
    "FootClass::Passable_Cell",
)

STUB_REQUIRED = (
    "typedef enum FacingType : char",
    "FACING_NONE = -1",
    "typedef struct {",
    "extern CELL const AdjacentCell[FACING_COUNT];",
    "extern long PathCount;",
    "class SessionClass",
    "class MapClass",
    "int Cell_Threat(CELL cell, HousesType owner) const",
    "bool IsRoundAbout;",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

CONSTANTS = (
    r"#define\s+MAX_MLIST_SIZE\s+300",
    r"#define\s+THREAT_THRESHOLD\s+5",
    r"#define\s+MAX_PATH_EDGE_FOLLOW\s+400",
)


def route(root: Path) -> bool:
    changed = False
    source = root / "findpath.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"', '#include "findpath.h"', text)
    if '#include "findpath.h"' not in new:
        raise SystemExit("prepare_findpath: the module no longer includes findpath.h")
    if new != text:
        source.write_text(new)
        changed = True
    return changed


def compile_all(root: Path) -> None:
    for name in ("findpath.cpp", "findpathstub.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_findpath: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "findpath.cpp").read_text()
    stub = (root / "findpathstub.h").read_text()
    if "function.h" in source:
        raise SystemExit("prepare_findpath: an umbrella is still included")
    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_findpath: `%s` is missing" % member)
    for name in STUB_REQUIRED:
        if name not in stub:
            raise SystemExit("prepare_findpath: stub lost `%s`" % name)
    for name in CONSTANTS:
        if not re.search(name, source):
            raise SystemExit("prepare_findpath: constant `%s` is missing" % name)
    # Shipped move-cost table of Passable_Cell.
    for marker in ("MOVE_OK", "MOVE_MOVING_BLOCK", "MOVE_NO", "BENCH_FINDPATH"):
        if marker not in source and marker not in stub:
            raise SystemExit("prepare_findpath: `%s` is missing" % marker)


def main(argv):
    root = Path(argv[1]) if len(argv) > 1 else DEFAULT
    route(root)
    compile_all(root)
    assert_closure(root)
    print("prepare_findpath: ok")


if __name__ == "__main__":
    main(sys.argv)
