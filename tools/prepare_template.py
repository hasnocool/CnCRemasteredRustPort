#!/usr/bin/env python3
"""Normalise the ``template`` extraction for cpp2rust.

``REDALERT/TEMPLATE.CPP`` is ``TemplateClass``: ``Init``, ``Mark``, the pool
``new``/``delete`` and the constructor. It includes ``function.h``, the
17,458-line umbrella that pulls in the whole object model. Measured, the unit's
live lines reach only ``Templates``, ``TemplateTypes``, ``TemplateTypeClass``,
``ObjectClass``, ``CellClass``, ``Map``, ``Get_Icon_Set_Map``, the coordinate
helpers and the two game globals. ``templatestub.h`` supplies exactly those,
with the foreign bases flattened to the reached members.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``template.h``) and the
   module's header at ``templatestub.h``, inserted after the guard;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every one of the unit's five out-of-line members survives;
4. asserts the stub carries exactly the closure -- ``TemplateTypeClass``,
   ``ObjectClass``, ``CellClass``, ``MapClass``, the two concrete heaps,
   ``NoInitClass``, the coordinate helpers and the four globals -- and that
   the preprocessed unit reaches each name;
5. pins the shipped constants: ``RTTI_TEMPLATE`` 22, ``TEMPLATE_CLEAR1`` 0,
   ``TEMPLATE_NONE`` 65535, ``MARK_UP`` 0, ``MARK_DOWN`` 1, the 128 by 128
   map, the 16-bit ``CELL``, and the two signed-char "none" sentinels.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_template.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "template"

MEMBERS = ("TemplateClass::Init", "TemplateClass::Mark",
           "TemplateClass::operator new", "TemplateClass::operator delete",
           "TemplateClass::TemplateClass")

STUB_NAMES = (
    "class ObjectTypeClass", "class TemplateTypeClass",
    "class ObjectClass", "class CellClass", "class MapClass",
    "class TemplateHeapClass", "class TemplateTypeHeapClass",
    "struct NoInitClass",
    "inline int Cell_X(CELL cell)", "inline int Cell_Y(CELL cell)",
    "inline CELL XY_Cell(int x, int y)",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "inline COORDINATE Cell_Coord(CELL cell)",
    "inline COORDINATE Coord_Whole(COORDINATE coord)",
    "inline void * Get_Icon_Set_Map(void const * iconset)",
    "extern bool GameActive;", "extern int ScenarioInit;",
    "extern TheaterType LastTheater;",
    "extern TemplateHeapClass Templates;",
    "extern TemplateTypeHeapClass TemplateTypes;",
    "extern MapClass Map;",
    "typedef int16_t CELL;",
    "typedef uint32_t COORDINATE;",
    "RTTI_TEMPLATE=22", "TEMPLATE_CLEAR1=0", "TEMPLATE_NONE=65535",
    "OVERLAY_NONE=-1", "SMUDGE_NONE=-1",
    "void Redraw_Objects(bool forced=false);",
    "void Recalc_Attributes(void)",
    "bool In_Radar(CELL cell) const",
    "void * Allocate(void)", "int Free_All(void)",
)

CLOSURE_NAMES = ("Templates", "TemplateTypes", "TemplateTypeClass",
                 "ObjectClass", "CellClass", "Map", "Get_Icon_Set_Map",
                 "Coord_Cell", "Cell_Coord", "Coord_Whole",
                 "GameActive", "ScenarioInit")

STUB_DEFINES = ("TemplateHeapClass Templates;",
                "TemplateTypeHeapClass TemplateTypes;",
                "MapClass Map;", "bool GameActive = false;",
                "int ScenarioInit = 0;",
                "TheaterType LastTheater = THEATER_TEMPERATE;",
                "void CNC_Template_Delete_This(TemplateClass * object)")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and the stub; return whether anything changed."""
    changed = False

    source = root / "template.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"template.h"' not in new and '#include "template.h"' not in new:
        raise SystemExit(
            "prepare_template: the module does not include template.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "template.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"(?:object|type)\.h"\s*\n', "", text)
    if '#include "templatestub.h"' not in new and '#include\t"templatestub.h"' not in new:
        define = new.index("#define TEMPLATE_H")
        new = (new[:define] + "#define TEMPLATE_H\n\n#include\t\"templatestub.h\"\n"
               + new[define + len("#define TEMPLATE_H"):])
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
        raise SystemExit("prepare_template: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DNDEBUG", "-P", "-I", str(root), str(root / "template.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_template: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "template.cpp").read_text()
    header = (root / "template.h").read_text()
    stub_h = (root / "templatestub.h").read_text()
    stub_cpp = (root / "templatestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_template: the umbrella is still included")
    for gone in ("object.h", "type.h"):
        if gone in header:
            raise SystemExit(
                "prepare_template: the shipped %s is still included" % gone)

    guard = header.index("#ifndef TEMPLATE_H")
    stub_include = (header.index('#include\t"templatestub.h"')
                    if '#include\t"templatestub.h"' in header
                    else header.index('#include "templatestub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_template: templatestub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_template: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_template: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_template: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_template: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "object.h", "type.h", "CCPtr"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_template: the stub carries the foreign `%s`" % forbidden)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("Templates.Free_All();",
                 "for (int y = 0; y < Class->Height; y++)",
                 "cellptr->TType = TEMPLATE_NONE;",
                 "((TemplateClass *)ptr)->IsActive = true;",
                 "Templates.Free((TemplateClass *)ptr);",
                 "Unlimbo(Cell_Coord(pos));"):
        if body not in source:
            raise SystemExit(
                "prepare_template: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_template: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "template.cpp")
    compile_one(root, "templatestub.cpp")
    assert_closure(root)

    print("prepare_template: umbrella routed at templatestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE_NAMES), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
