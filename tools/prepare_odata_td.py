#!/usr/bin/env python3
"""Normalise the ``odata_td`` extraction for cpp2rust.

``TIBERIANDAWN/ODATA.CPP`` is 642 own live lines: the thirty static
``OverlayTypeClass`` objects, their ``Pointers`` array, the constructor, the
two factory methods, ``From_Name``, ``Init``, ``Occupy_List``, ``Radar_Icon``,
``Draw_It`` and ``One_Time``. It includes ``function.h``/``type.h``, the
umbrella that pulls in the whole object model.

The closure is ``odatastub.h``: the shipped ``AbstractTypeClass`` and
``ObjectTypeClass`` bases with their constructor bodies, ``OverlayTypeClass``
de-virtualised, the theatre table, ``Map``, ``MixFileClass::Retrieve``,
``Get_Radar_Icon``, ``CC_Draw_Shape``, ``IsTheaterShape``, ``_makepath`` and
``stricmp``. ``OverlayClass`` is a recorder: its shipped body is
``OVERLAY.CPP``, not this unit.

What this pre-pass does, idempotently:

1. Routes ``function.h`` and ``type.h`` at ``odatastub.h``.
2. Rewrites the three MSVC enum increments to clang's cast form.
3. Asserts every member and the thirty statics survived.
4. Compiles both TUs to 0 errors and pins ``OVERLAY_COUNT``/``THEATER_COUNT``.

Usage: prepare_odata_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "odata_td"

STATICS = (
    "Road", "Concrete", "Sandbag", "Cyclone", "Brick", "Barbwire", "Wood",
    "Tiberium1", "Tiberium2", "Tiberium3", "Tiberium4", "Tiberium5",
    "Tiberium6", "Tiberium7", "Tiberium8", "Tiberium9", "Tiberium10",
    "Tiberium11", "Tiberium12", "Squish", "V12", "V13", "V14", "V15",
    "V16", "V17", "V18", "FlagSpot", "WoodCrate", "SteelCrate",
)

MEMBERS = (
    "OverlayTypeClass::OverlayTypeClass",
    "OverlayTypeClass::One_Time",
    "OverlayTypeClass::From_Name",
    "OverlayTypeClass::Occupy_List",
    "OverlayTypeClass::Radar_Icon",
    "OverlayTypeClass::Create_And_Place",
    "OverlayTypeClass::Create_One_Of",
    "OverlayTypeClass::Draw_It",
    "OverlayTypeClass::Init",
    "OverlayTypeClass::Pointers",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

PROBE = """
#include "odatastub.h"
static_assert(OVERLAY_COUNT == 30, "OVERLAY_COUNT");
static_assert(THEATER_COUNT == 4, "THEATER_COUNT");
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
        print("prepare_odata_td: %s is not a directory" % root, file=sys.stderr)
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
        raise SystemExit("prepare_odata_td: an umbrella include survived")
    if "index < OVERLAY_COUNT; index++)" in body:
        raise SystemExit("prepare_odata_td: an enum increment survived")
    for member in MEMBERS:
        if member not in text:
            raise SystemExit("prepare_odata_td: %s is missing" % member)
    for name in STATICS:
        if not re.search(r"static\s+OverlayTypeClass\s+const\s+%s\s*\(" % name,
                         text):
            raise SystemExit("prepare_odata_td: the static `%s` is missing"
                             % name)
    if "OverlayTypeClass::Pointers[OVERLAY_COUNT]" not in text:
        raise SystemExit("prepare_odata_td: the Pointers array is missing")

    errors = compile_errors(root, "odata.cpp") + \
        compile_errors(root, "odatastub.cpp") + probe_errors(root)
    for leftover in ("odata.cpp.o", "odatastub.cpp.o"):
        (root / leftover).unlink(missing_ok=True)
    if errors:
        raise SystemExit("prepare_odata_td: the extraction still has %d "
                         "compile errors" % errors)
    print("prepare_odata_td: 30 statics, %d members, 30 overlays, 0 compile "
          "errors" % len(MEMBERS))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
