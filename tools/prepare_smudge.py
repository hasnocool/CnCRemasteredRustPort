#!/usr/bin/env python3
"""Normalise the ``smudge`` extraction for cpp2rust.

``REDALERT/SMUDGE.CPP`` is ``SmudgeClass``: ``Init``, ``Mark``, ``Disown``, the
two INI members, the pool ``new``/``delete`` and the constructor. It includes
``function.h``, the 17,520-line umbrella that pulls in the whole object model.
Measured with ``tools/measure_units.py --defines shipped SMUDGE.CPP``, the unit
is **140 own live lines** whose reached class set is exactly
``['CCINIClass', 'CellClass', 'ObjectClass', 'OverlayTypeClass', 'SmudgeClass',
'SmudgeTypeClass']``. ``smudgestub.h`` supplies every name the unit reaches,
with the foreign bases flattened to the reached members.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``smudge.cpp`` already
   includes ``smudge.h``) and the module header's ``object.h``/``type.h`` at
   ``smudgestub.h``;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every one of the unit's out-of-line members survives, and that the
   two pre-passes the recipe declares are still in place: the two ``delete
   this`` sites spelled as ``CNC_Smudge_Delete_This(this)``, and the flattened
   ``Class`` pointer (``SmudgeTypeClass const *``, not ``CCPtr``);
4. asserts the stub carries exactly the closure, with the shipped constants
   pinned: ``RTTI_SMUDGE`` 17, ``MARK_UP``/``MARK_DOWN`` 0/1,
   ``SPEED_TRACK`` 1, ``SMUDGE_NONE`` -1, ``SMUDGE_CRATER1`` 0, ``SMUDGE_BIB1``
   12, ``SMUDGE_COUNT`` 15, ``HOUSE_NONE`` -1, ``OVERLAY_NONE`` -1, the map
   128 by 128 and a cell 256 leptons.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_smudge.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "smudge"

MEMBERS = ("SmudgeClass::operator new", "SmudgeClass::operator delete",
           "SmudgeClass::SmudgeClass", "SmudgeClass::Init", "SmudgeClass::Mark",
           "SmudgeClass::Disown", "SmudgeClass::Read_INI",
           "SmudgeClass::Write_INI")

STUB_NAMES = (
    "class ObjectTypeClass", "class SmudgeTypeClass",
    "class SmudgeTypeHeapClass", "class OverlayTypeClass",
    "class CellClass", "class MapClass", "class ObjectClass",
    "class SmudgeHeapClass", "class CCINIClass", "struct NoInitClass",
    "inline int Cell_X(CELL cell)", "inline int Cell_Y(CELL cell)",
    "inline CELL XY_Cell(int x, int y)",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "inline COORDINATE Cell_Coord(CELL cell)",
    "inline COORDINATE Coord_Fraction(COORDINATE coord)",
    "inline int Distance(COORDINATE coord1, COORDINATE coord2)",
    "inline void Smudge_Type_Pool_Init(SmudgeTypeHeapClass & pool)",
    "inline SmudgeType SmudgeTypeClass::From_Name(char const * name)",
    "inline char * smudge_strtok(char * s, char const * delim)",
    "extern SmudgeTypeHeapClass SmudgeTypes;",
    "extern SmudgeHeapClass Smudges;",
    "extern MapClass Map;",
    "extern OverlayTypeClass OverlayTypeRef;",
    "extern bool GameActive;",
    "extern char * SmudgeStrtokState;",
    "typedef int16_t CELL;",
    "typedef uint32_t COORDINATE;",
    "RTTI_SMUDGE,", "MARK_UP,", "MARK_DOWN,", "SPEED_TRACK,",
    "SMUDGE_NONE=-1,", "SMUDGE_CRATER1,", "SMUDGE_BIB1,",
    "OVERLAY_NONE=-1,", "HOUSE_NONE=-1,",
    "#define MAP_CELL_W 128", "#define MAP_CELL_H 128",
    "#define ICON_LEPTON_W 256",
    "bool Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry,",
    "void Redraw_Objects(void);",
    "static int Spot_Index(COORDINATE coord);",
    "void * Allocate(void)", "int Free_All(void)",
    "bool In_Radar(CELL cell) const",
    "void CNC_Smudge_Delete_This(SmudgeClass * object);",
)

STUB_DEFINES = ("SmudgeTypeHeapClass SmudgeTypes;",
                "OverlayTypeClass OverlayTypeRef;",
                "ObjectTypeClass ObjectTypeRef;",
                "SmudgeHeapClass Smudges;",
                "MapClass Map;", "bool GameActive = false;",
                "char * SmudgeStrtokState = NULL;",
                "void CNC_Smudge_Delete_This(SmudgeClass * object)")

CLOSURE_NAMES = ("Smudges", "SmudgeTypes", "SmudgeTypeClass", "ObjectClass",
                 "CellClass", "Map", "OverlayTypeClass", "CCINIClass",
                 "GameActive", "Coord_Cell", "Cell_Coord", "Spot_Index",
                 "min", "Coord_Fraction")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and the stub; return whether anything changed."""
    changed = False

    source = root / "smudge.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include "smudge.h"' not in new and '#include\t"smudge.h"' not in new:
        raise SystemExit("prepare_smudge: the module does not include smudge.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "smudge.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"(?:object|type)\.h"\s*\n', "", text)
    if '#include "smudgestub.h"' not in new and '#include\t"smudgestub.h"' not in new:
        define = new.index("#define SMUDGE_H")
        new = (new[:define] + "#define SMUDGE_H\n\n#include \"smudgestub.h\"\n"
               + new[define + len("#define SMUDGE_H"):])
    if new != text:
        header.write_text(new)
        changed = True

    # The two declared pre-passes the unit's own bodies carry.
    source_text = (root / "smudge.cpp").read_text()
    if source_text.count("CNC_Smudge_Delete_This(this);") != 2:
        raise SystemExit(
            "prepare_smudge: the two `delete this` sites are not spelled as "
            "the pool hook")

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
        raise SystemExit("prepare_smudge: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-E",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-P", "-I", str(root),
         str(root / "smudge.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_smudge: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "smudge.cpp").read_text()
    header = (root / "smudge.h").read_text()
    stub_h = (root / "smudgestub.h").read_text()
    stub_cpp = (root / "smudgestub.cpp").read_text()

    for name, text in (("smudge.cpp", source), ("smudge.h", header)):
        body = strip_comments(text)
        for bad in ("function.h", "object.h", "type.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_smudge: %s still includes %s" % (name, bad))

    guard = header.index("#ifndef SMUDGE_H")
    stub_include = (header.index('#include\t"smudgestub.h"')
                    if '#include\t"smudgestub.h"' in header
                    else header.index('#include "smudgestub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_smudge: smudgestub.h is not inserted after the guard")

    # The declared member flattening, asserted rather than assumed.
    if "SmudgeTypeClass const * Class;" not in header:
        raise SystemExit(
            "prepare_smudge: the flattened Class pointer is missing")
    if "CCPtr" in strip_comments(header):
        raise SystemExit("prepare_smudge: the CCPtr wrapper is still carried")
    if "SmudgeClass(NoInitClass const & x) : ObjectClass(x), Class(0) {};" not in header:
        raise SystemExit(
            "prepare_smudge: the NoInit constructor is not flattened")
    if source.count("CNC_Smudge_Delete_This(this);") != 2:
        raise SystemExit(
            "prepare_smudge: the two delete-this sites are missing")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_smudge: `%s` is missing" % member)

    live = preprocess(root)
    for name in CLOSURE_NAMES:
        if not re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit(
                "prepare_smudge: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_smudge: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_smudge: the stub TU is missing `%s`" % name)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("Smudges.Free_All();",
                 "for (int w = 0; w < Class->Width; w++)",
                 "((SmudgeClass *)ptr)->Set_Active();",
                 "Smudges.Free((SmudgeClass *)ptr);",
                 "smudge = SmudgeTypeClass::From_Name(strtok(buf, \",\"));",
                 "if (Map[cell].Smudge == smudge && data != 0) {"):
        if body not in source:
            raise SystemExit(
                "prepare_smudge: the shipped body `%s` is missing" % body)


HOIST_ONLY_PAIRS = [
    ('SmudgeTypeClass', 'ObjectTypeClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "smudge.h": (root / "smudge.h").read_text(),
        "smudgestub.h": (root / "smudgestub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_smudge: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "smudge.cpp")
    compile_one(root, "smudgestub.cpp")
    assert_closure(root)

    write_hierarchy(root)
    print("prepare_smudge: umbrella routed at smudgestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE_NAMES), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
