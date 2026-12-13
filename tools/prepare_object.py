#!/usr/bin/env python3
"""Normalise the ``object`` extraction for cpp2rust.

`REDALERT/OBJECT.CPP` (2505 lines, 799 own live lines measured with
`tools/measure_units.py --defines shipped REDALERT/OBJECT.CPP`) includes
`function.h`. `OBJECT.H` includes `abstract.h`. This script:

  * routes `function.h` at `object.h` in `object.cpp`;
  * drops the shipped `abstract.h` include from `object.h` and inserts
    `objectstub.h` after the guard (stub restores shipped defines and
    de-virtualises the foreign object model as recorders);
  * asserts both TUs compile to 0 errors, closure names reached, pinned
    RA values hold, shipped bodies verbatim.

Usage: prepare_object.py [extracted-dir]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ENC = "latin-1"
DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "object"

MEMBERS = (
    "ObjectClass::ObjectClass(RTTIType rtti, int id)",
    "void const * ObjectClass::Get_Image_Data(void) const",
    "char const * ObjectClass::Name(void) const",
    "COORDINATE ObjectClass::Exit_Coord(void) const",
    "void ObjectClass::AI(void)",
    "ActionType ObjectClass::What_Action(ObjectClass const *) const",
    "ActionType ObjectClass::What_Action(CELL) const",
    "LayerType ObjectClass::In_Which_Layer(void) const",
    "int ObjectClass::Get_Ownable(void) const",
    "bool ObjectClass::Can_Repair(void) const",
    "bool ObjectClass::Can_Demolish(void) const",
    "bool ObjectClass::Can_Demolish_Unit(void) const",
    "bool ObjectClass::Can_Capture(void) const",
    "bool ObjectClass::Can_Player_Fire(void) const",
    "bool ObjectClass::Can_Player_Move(void) const",
    "COORDINATE ObjectClass::Target_Coord(void) const",
    "COORDINATE ObjectClass::Center_Coord(void) const",
    "COORDINATE ObjectClass::Render_Coord(void) const",
    "COORDINATE ObjectClass::Docking_Coord(void) const",
    "COORDINATE ObjectClass::Sort_Y(void) const",
    "FireDataType ObjectClass::Fire_Data(int which) const",
    "COORDINATE ObjectClass::Fire_Coord(int ) const",
    "void ObjectClass::Record_The_Kill(TechnoClass * )",
    "void ObjectClass::Do_Shimmer(void)",
    "int ObjectClass::Exit_Object(TechnoClass *)",
    "void ObjectClass::Hidden(void)",
    "void ObjectClass::Look(bool )",
    "void ObjectClass::Active_Click_With(ActionType , ObjectClass *)",
    "void ObjectClass::Active_Click_With(ActionType , CELL )",
    "bool ObjectClass::In_Range(COORDINATE , int) const",
    "int ObjectClass::Weapon_Range(int) const",
    "void ObjectClass::Scatter(COORDINATE , bool, bool)",
    "bool ObjectClass::Catch_Fire(void)",
    "void ObjectClass::Fire_Out(void)",
    "int ObjectClass::Value(void) const",
    "MissionType ObjectClass::Get_Mission(void) const",
    "void ObjectClass::Repair(int )",
    "void ObjectClass::Sell_Back(int )",
    "void ObjectClass::Move(FacingType facing)",
    "void ObjectClass::Unselect(void)",
    "void ObjectClass::Unselect_All_Players(void)",
    "void ObjectClass::Unselect_All_Players_Except_Owner(void)",
    "bool ObjectClass::Select(bool allow_mixed)",
    "bool ObjectClass::Render(bool forced) const",
    "void ObjectClass::Debug_Dump(MonoClass * mono) const",
    "void ObjectClass::Mark_For_Redraw(void)",
    "bool ObjectClass::Limbo(void)",
    "bool ObjectClass::Unlimbo(COORDINATE coord, DirType )",
    "void ObjectClass::Detach(TARGET target, bool )",
    "void ObjectClass::Detach_All(bool all)",
    "RadioMessageType ObjectClass::Receive_Message(RadioClass *, RadioMessageType message, cnc_long & )",
    "ResultType ObjectClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "bool ObjectClass::Mark(MarkType mark)",
    "void ObjectClass::Init(void)",
    "bool ObjectClass::Revealed(HouseClass * house)",
    "void ObjectClass::Set_Selected_By_Player(HouseClass *player)",
    "void ObjectClass::Set_Unselected_By_Player(HouseClass *player)",
    "bool ObjectClass::Is_Selected_By_Player(HouseClass *player) const",
    "bool ObjectClass::Paradrop(COORDINATE coord)",
    "bool ObjectClass::Attach_Trigger(TriggerClass * trigger)",
    "ObjectTypeClass::ObjectTypeClass(",
    "int ObjectTypeClass::Max_Pips(void) const",
    "void ObjectTypeClass::Dimensions(int &width, int &height) const",
    "int ObjectTypeClass::Cost_Of(void) const",
    "int ObjectTypeClass::Time_To_Build(HousesType ) const",
    "void const * ObjectTypeClass::Get_Cameo_Data(void) const",
    "short const * ObjectTypeClass::Occupy_List(bool) const",
    "short const * ObjectTypeClass::Overlap_List(void) const",
    "void ObjectTypeClass::One_Time(void)",
    "void const * ObjectTypeClass::SelectShapes = 0;",
)

STUB_NAMES = (
    "class AbstractClass",
    "class AbstractTypeClass",
    "class ObjectTypeClass",
    "class TechnoClass",
    "class FootClass",
    "class BuildingClass",
    "class InfantryClass",
    "class AircraftClass",
    "class AnimClass",
    "class RadioClass",
    "class MissionClass",
    "class StageClass",
    "class CargoClass",
    "class FlasherClass",
    "class DoorClass",
    "class CellClass",
    "class MapClass",
    "class HouseClass",
    "class TriggerClass",
    "class CDTimerClass",
    "class CCPtr",
    "class fixed",
    "class SelectedObjectsClass",
    "class LogicTrackerClass",
)

CLOSURE_NAMES = (
    "ObjectClass",
    "ObjectTypeClass",
    "TechnoClass",
    "BuildingClass",
    "InfantryClass",
    "HouseClass",
    "MapClass",
    "CellClass",
    "AnimClass",
    "PlayerPtr",
    "CurrentObject",
)


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root):
    changed = False
    source = root / "object.cpp"
    text = source.read_text(encoding=ENC)
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "object.h"\n', text)
    if '#include "object.h"' not in new:
        raise SystemExit("prepare_object: the module does not include object.h")
    if new != text:
        source.write_text(new, encoding=ENC)
        changed = True
    header = root / "object.h"
    text = header.read_text(encoding=ENC)
    new = text
    new = re.sub(r'#include\s+"abstract\.h"\s*\n', '', new, flags=re.I)
    if '#include "objectstub.h"' not in new:
        define = new.index("#define OBJECT_H")
        new = (new[:define] + "#define OBJECT_H\n\n#include \"objectstub.h\"\n"
               + new[define + len("#define OBJECT_H"):])
    if new != text:
        header.write_text(new, encoding=ENC)
        changed = True
    return changed


def compile_one(root, name):
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-Wno-non-pod-varargs", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_object: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()[:2000]))


def preprocess(root):
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "object.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_object: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root):
    source = (root / "object.cpp").read_text(encoding=ENC)
    header = (root / "object.h").read_text(encoding=ENC)
    stub_h = (root / "objectstub.h").read_text(encoding=ENC)
    stub_cpp = (root / "objectstub.cpp").read_text(encoding=ENC)
    derived = (root / "objectderived.h").read_text(encoding=ENC)

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_object: the umbrella is still included")
    guard = header.index("#ifndef OBJECT_H")
    stub_include = header.index('#include "objectstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_object: objectstub.h is not inserted after the guard")
    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_object: `%s` is missing" % member)
    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit("prepare_object: the closure name `%s` is no longer reached" % name)
    for name in STUB_NAMES:
        if name not in stub_h and name not in derived:
            raise SystemExit("prepare_object: the stub is missing `%s`" % name)
    stub_code = strip_comments(stub_h)
    for needle, why in (
            ("RTTI_VESSEL,", "RTTI_VESSEL is missing"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
            ("VESSEL_SS,", "VESSEL_SS is missing"),
            ("#define FIXIT_CSII", "FIXIT_CSII is not restored"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15")):
        if needle not in stub_code:
            raise SystemExit("prepare_object: " + why)
    for needle in ("MapClass Map;", "HouseClass * PlayerPtr = 0;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_object: the stub is missing `%s`" % needle)
    for body in ("void const * ObjectTypeClass::SelectShapes = 0;",
                 "void const * ObjectTypeClass::PipShapes = 0;",
                 "IsSelectedMask(0)",
                 "REFRESH_EOL"):
        if body not in source and body not in stub_h:
            raise SystemExit("prepare_object: the shipped body `%s` is missing" % body)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_object: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    # Pin Win32 long widths (32-bit) before the shipped-body asserts:
    # route() is in-place (no vendor re-extract), so a pinned extraction
    # must stay pinned or the asserts and the compile disagree.
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    assert_closure(root)
    compile_one(root, "object.cpp")
    compile_one(root, "objectstub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, ObjectClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    _bfh.write_chain_manifest(
        root, "ObjectClass",
        leaf_fields=[("IsDown", 1), ("IsToDamage", 1), ("IsToDisplay", 1),
                     ("IsInLimbo", 1), ("IsSelected", 1),
                     ("IsAnimAttached", 1), ("IsFalling", 1)])
    print("prepare_object: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
