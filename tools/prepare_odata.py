#!/usr/bin/env python3
"""Normalise the ``odata`` extraction for cpp2rust.

``REDALERT/ODATA.CPP`` is 571 own live lines: the twenty-five static
``OverlayTypeClass`` objects, the fixed-heap constructor/allocator/delete, the
constructor, the two factory methods, ``From_Name``, ``Init_Heap``, ``Init``,
``Occupy_List``, ``Radar_Icon``, ``Draw_It``, ``One_Time``, ``As_Reference``
and ``Coord_Fixup``. It includes ``function.h``/``type.h``, the umbrella that
pulls in the whole object model.

The closure is ``odatastub.h``: the shipped ``AbstractTypeClass`` and
``ObjectTypeClass`` bases with their constructor bodies, ``OverlayTypeClass``
de-virtualised, the fixed heap, the theatre table, ``Map``,
``MFCD::Retrieve``, ``Get_Radar_Icon``, ``CC_Draw_Shape``, ``IsTheaterShape``,
``Coord_Whole``, ``_makepath`` and ``stricmp``. ``OverlayClass`` is a
recorder: its shipped body is ``OVERLAY.CPP``, not this unit.

What this pre-pass does, idempotently:

1. Routes ``function.h`` and ``type.h`` at ``odatastub.h``.
2. Rewrites the two MSVC enum increments to clang's cast form.
3. Asserts every member and the twenty-five statics survived.
4. Compiles both TUs to 0 errors and pins ``OVERLAY_COUNT``/``THEATER_COUNT``.

Usage: prepare_odata.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "odata"

STATICS = (
    "Sandbag", "Cyclone", "Brick", "Barbwire", "Wood", "Fence", "Gold1",
    "Gold2", "Gold3", "Gold4", "Gems1", "Gems2", "Gems3", "Gems4", "V12",
    "V13", "V14", "V15", "V16", "V17", "V18", "FlagSpot", "WoodCrate",
    "WaterCrate", "SteelCrate",
)

MEMBERS = (
    "OverlayTypeClass::OverlayTypeClass",
    "OverlayTypeClass::operator new",
    "OverlayTypeClass::operator delete",
    "OverlayTypeClass::Init_Heap",
    "OverlayTypeClass::One_Time",
    "OverlayTypeClass::From_Name",
    "OverlayTypeClass::Occupy_List",
    "OverlayTypeClass::Radar_Icon",
    "OverlayTypeClass::Create_And_Place",
    "OverlayTypeClass::Create_One_Of",
    "OverlayTypeClass::Draw_It",
    "OverlayTypeClass::Init",
    "OverlayTypeClass::As_Reference",
    "OverlayTypeClass::Coord_Fixup",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

PROBE = """
#include "odatastub.h"
static_assert(OVERLAY_COUNT == 25, "OVERLAY_COUNT");
static_assert(THEATER_COUNT == 3, "THEATER_COUNT");
int main() { return 0; }
"""


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root, source):
    out = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-c", str(root / source), "-o", str(root / (source + ".o"))],
        capture_output=True, text=True, errors="replace")
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def probe_errors(root):
    probe = root / "_prepare_probe.cpp"
    probe.write_text(PROBE)
    try:
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-fsyntax-only", str(probe)],
            capture_output=True, text=True, errors="replace")
        if out.returncode != 0:
            sys.stderr.write(out.stderr)
        return sum(1 for line in out.stderr.splitlines() if ": error:" in line)
    finally:
        probe.unlink(missing_ok=True)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_odata: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "odata.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include\s+"(?:function|type)\.h"',
                  '#include "odatastub.h"', text)
    text = text.replace(
        "for (OverlayType index = OVERLAY_FIRST; index < OVERLAY_COUNT; index++) {",
        "for (OverlayType index = OVERLAY_FIRST; index < OVERLAY_COUNT; "
        "index = (OverlayType)(index + 1)) {")
    cpp.write_text(text)

    body = strip_comments(text)
    if re.search(r'#include\s+"(?:function|type)\.h"', body):
        raise SystemExit("prepare_odata: an umbrella include survived")
    if "index < OVERLAY_COUNT; index++)" in body:
        raise SystemExit("prepare_odata: an enum increment survived")
    for member in MEMBERS:
        if member not in text:
            raise SystemExit("prepare_odata: %s is missing" % member)
    for name in STATICS:
        if not re.search(r"static\s+OverlayTypeClass\s+const\s+%s\s*\(" % name,
                         text):
            raise SystemExit("prepare_odata: the static `%s` is missing" % name)
    if text.count("new OverlayTypeClass(") != len(STATICS):
        raise SystemExit("prepare_odata: Init_Heap is not the %d shipped "
                         "allocations" % len(STATICS))

    errors = compile_errors(root, "odata.cpp") + \
        compile_errors(root, "odatastub.cpp") + probe_errors(root)
    for leftover in ("odata.cpp.o", "odatastub.cpp.o"):
        (root / leftover).unlink(missing_ok=True)
    if errors:
        raise SystemExit("prepare_odata: the extraction still has %d "
                         "compile errors" % errors)
    print("prepare_odata: 25 statics, %d members, 25 overlays, 0 compile "
          "errors" % len(MEMBERS))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
