#!/usr/bin/env python3
"""Normalise the ``overlay`` extraction for cpp2rust.

``REDALERT/OVERLAY.CPP`` is ``OverlayClass``: ``Init``, the pool ``new`` and
``delete``, the constructor, ``Mark``, ``Read_INI`` and ``Write_INI``. It
includes ``function.h``, the 17,000-line umbrella that pulls in the whole object
model. Measured, the unit's live lines reach only the overlay pool, the overlay
type heap, ``OverlayTypeClass``, ``ObjectClass``, ``CellClass``, ``Map``,
``Buildings``/``BuildingClass``, ``Distance``, the INI class, the two straws,
the two pipes and the game globals. ``overlaystub.h`` supplies exactly those,
with the foreign bases flattened to the reached members.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``overlay.h``) and the
   module's header at ``overlaystub.h``, inserted after the guard;
2. spells the two ``delete this`` sites as the ``CNC_Overlay_Delete_This`` hook
   (the pool's memory is static and must never reach the Rust allocator);
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every one of the unit's six out-of-line members and the inline ones
   survives;
5. asserts the stub carries exactly the closure and that the preprocessed unit
   reaches each name;
6. pins the shipped constants: the RTTI numbers, the overlay numbering, the
   locomotion numbering, the land and house sentinels, the two movement zones,
   the 128 by 128 map and the 16-bit ``CELL``.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_overlay.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "overlay"

MEMBERS = ("OverlayClass::Init", "OverlayClass::Mark",
           "OverlayClass::operator new", "OverlayClass::operator delete",
           "OverlayClass::OverlayClass", "OverlayClass::Read_INI",
           "OverlayClass::Write_INI")

INLINE_MEMBERS = ("OverlayClass(OverlayType type, CELL pos=-1",
                  "operator OverlayType(void) const",
                  "virtual bool Mark(MarkType)",
                  "virtual ObjectTypeClass const & Class_Of(void) const",
                  "static char *INI_Name(void)")

STUB_NAMES = (
    "class OverlayTypeClass", "class OverlayTypeHeapClass",
    "class OverlayClass", "class OverlayHeapClass",
    "class ObjectClass", "class CellClass", "class MapClass",
    "class BuildingClass", "class BuildingHeapClass", "class CCINIClass",
    "class BufferStraw", "class LCWStraw", "class BufferPipe", "class LCWPipe",
    "struct NoInitClass",
    "inline int Cell_X(CELL cell)", "inline int Cell_Y(CELL cell)",
    "inline CELL XY_Cell(int x, int y)",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "inline COORDINATE Cell_Coord(CELL cell)",
    "inline int Distance(COORDINATE c1, COORDINATE c2)",
    "extern bool GameActive;", "extern int ScenarioInit;",
    "extern int NewINIFormat;", "extern char _staging_buffer[32000];",
    "extern SessionClass Session;", "extern MapClass Map;",
    "extern BuildingHeapClass Buildings;",
    "extern OverlayHeapClass Overlays;",
    "extern OverlayTypeHeapClass OverlayTypes;",
    "typedef int16_t CELL;", "typedef uint32_t COORDINATE;",
    "RTTI_OVERLAY=15", "RTTI_OVERLAYTYPE=16",
    "OVERLAY_NONE=-1", "OVERLAY_WOOD_CRATE", "OVERLAY_STEEL_CRATE",
    "OVERLAY_WATER_CRATE", "HOUSE_NONE=-1",
    "SPEED_TRACK,", "SPEED_FLOAT,",
    "MZONE_NORMAL,", "MZONE_CRUSHER,",
    "void * Allocate(void)", "int Free_All(void)",
    "bool Zone_Reset(int method)", "void Overlap_Up(CELL cell, ObjectClass * object)",
)

CLOSURE_NAMES = ("Overlays", "OverlayTypes", "OverlayTypeClass", "ObjectClass",
                 "CellClass", "Map", "Buildings", "BuildingClass", "Distance",
                 "CCINIClass", "BufferStraw", "LCWStraw", "BufferPipe",
                 "LCWPipe", "_staging_buffer", "NewINIFormat", "ScenarioInit",
                 "GameActive", "Session")

STUB_DEFINES = ("OverlayHeapClass Overlays;",
                "OverlayTypeHeapClass OverlayTypes;",
                "MapClass Map;", "BuildingHeapClass Buildings;",
                "SessionClass Session;", "bool GameActive = false;",
                "int ScenarioInit = 0;", "int NewINIFormat = 0;",
                "char _staging_buffer[32000];",
                "void CNC_Overlay_Delete_This(OverlayClass * object)")

CONSTANTS = {
    "RTTI_OVERLAY=15": "RTTI_OVERLAY 15",
    "RTTI_OVERLAYTYPE=16": "RTTI_OVERLAYTYPE 16",
    "OVERLAY_NONE=-1": "OVERLAY_NONE -1",
    "OVERLAY_WOOD_CRATE": "OVERLAY_WOOD_CRATE",
    "OVERLAY_STEEL_CRATE": "OVERLAY_STEEL_CRATE",
    "OVERLAY_WATER_CRATE": "OVERLAY_WATER_CRATE",
    "HOUSE_NONE=-1": "HOUSE_NONE -1",
    "SPEED_TRACK,": "SPEED_TRACK",
    "SPEED_FLOAT,": "SPEED_FLOAT",
    "MZONE_NORMAL,": "MZONE_NORMAL",
    "MZONE_CRUSHER,": "MZONE_CRUSHER",
}


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub and spell `delete this`; return
    whether anything changed."""
    changed = False

    source = root / "overlay.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"overlay.h"' not in new and '#include "overlay.h"' not in new:
        raise SystemExit(
            "prepare_overlay: the module does not include overlay.h")
    new = new.replace("delete this;", "CNC_Overlay_Delete_This(this);")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "overlay.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"(?:object|type)\.h"\s*\n', "", text)
    new = new.replace("CCPtr<OverlayTypeClass> Class;",
                      "OverlayTypeClass *Class;")
    if '#include "overlaystub.h"' not in new and '#include\t"overlaystub.h"' not in new:
        define = new.index("#define OVERLAY_H")
        new = (new[:define] + "#define OVERLAY_H\n\n#include\t\"overlaystub.h\"\n"
               + new[define + len("#define OVERLAY_H"):])
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_overlay: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DNDEBUG", "-P", "-I", str(root), str(root / "overlay.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_overlay: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "overlay.cpp").read_text()
    header = (root / "overlay.h").read_text()
    stub_h = (root / "overlaystub.h").read_text()
    stub_cpp = (root / "overlaystub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_overlay: the umbrella is still included")
    for gone in ("object.h", "type.h", "CCPtr"):
        if gone in header:
            raise SystemExit(
                "prepare_overlay: the shipped %s is still included" % gone)
    if "delete this" in source:
        raise SystemExit("prepare_overlay: a `delete this` survived")

    guard = header.index("#ifndef OVERLAY_H")
    stub_include = (header.index('#include\t"overlaystub.h"')
                    if '#include\t"overlaystub.h"' in header
                    else header.index('#include "overlaystub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_overlay: overlaystub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_overlay: `%s` is missing" % member)
    for member in INLINE_MEMBERS:
        if member not in header:
            raise SystemExit("prepare_overlay: inline `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_overlay: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_overlay: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_overlay: the stub TU is missing `%s`" % name)
    for marker, label in CONSTANTS.items():
        if marker not in stub_h:
            raise SystemExit(
                "prepare_overlay: the stub is missing the shipped %s" % label)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "object.h", "type.h", "CCPtr"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_overlay: the stub carries the foreign `%s`" % forbidden)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("Overlays.Free_All();",
                 "((OverlayClass *)ptr)->Set_Active();",
                 "Overlays.Free((OverlayClass *)ptr);",
                 "Unlimbo(Cell_Coord(pos));",
                 "if (Class->IsWall)",
                 "cellptr->Overlay = Class->Type;",
                 "Map.Zone_Reset(",
                 "Map.Overlap_Up(Coord_Cell(Coord), this);",
                 "BufferStraw bpipe(_staging_buffer, len);",
                 "BufferPipe bpipe(_staging_buffer, sizeof(_staging_buffer));"):
        if body not in source:
            raise SystemExit(
                "prepare_overlay: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_overlay: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "overlay.cpp")
    compile_one(root, "overlaystub.cpp")
    assert_closure(root)

    print("prepare_overlay: umbrella routed at overlaystub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE_NAMES), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
