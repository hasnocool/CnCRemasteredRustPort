#!/usr/bin/env python3
"""Validate findpath_td extraction (TIBERIANDAWN/FINDPATH.CPP). Idempotent."""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "findpath_td"

MEMBERS = (
    "Point_Relative_To_Line",
    "FootClass::Unravel_Loop",
    "FootClass::Register_Cell",
    "FootClass::Find_Path",
    "FootClass::Follow_Edge",
    "FootClass::Optimize_Moves",
    "FootClass::Safety_Point",
    "FootClass::Passable_Cell",
    "FootClass::Debug_Draw_Map",
    "FootClass::Debug_Draw_Path",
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
    "class GraphicViewPortClass",
    "extern bool Debug_Find_Path;",
    "class SpecialClass",
    "bool IsShowPath;",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")

CONSTANTS = (
    r"#define\s+MAX_MLIST_SIZE\s+300",
    r"#define\s+THREAT_THRESHOLD\s+5",
    r"#define\s+MAX_PATH_EDGE_FOLLOW\s+400",
)


def route(root: Path) -> bool:
    changed = False
    source = root / "findpath_td.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"', '#include "findpath_td.h"', text)
    if not re.search(r'#include\s+"findpath_td\.h"', new):
        raise SystemExit("prepare_findpath_td: the module no longer includes findpath_td.h")
    if new != text:
        source.write_text(new)
        changed = True
    return changed


def compile_all(root: Path) -> None:
    for name in ("findpath_td.cpp", "findpathstub.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_findpath_td: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "findpath_td.cpp").read_text()
    stub = (root / "findpathstub.h").read_text()
    if "function.h" in source:
        raise SystemExit("prepare_findpath_td: an umbrella is still included")
    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_findpath_td: `%s` is missing" % member)
    for name in STUB_REQUIRED:
        if name not in stub:
            raise SystemExit("prepare_findpath_td: stub lost `%s`" % name)
    for name in CONSTANTS:
        if not re.search(name, source):
            raise SystemExit("prepare_findpath_td: constant `%s` is missing" % name)
    for marker in ("MOVE_OK", "MOVE_MOVING_BLOCK", "MOVE_NO", "BENCH_FINDPATH"):
        if marker not in source and marker not in stub:
            raise SystemExit("prepare_findpath_td: `%s` is missing" % marker)


def main(argv):
    root = Path(argv[1]) if len(argv) > 1 else DEFAULT
    route(root)
    compile_all(root)
    assert_closure(root)
    print("prepare_findpath_td: ok")
    return 0


if __name__ == "__main__":
    main(sys.argv)
