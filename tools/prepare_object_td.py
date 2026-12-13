#!/usr/bin/env python3
"""Normalise the ``object_td`` extraction for cpp2rust.

`TIBERIANDAWN/OBJECT.CPP` includes `function.h`, the umbrella. Measured:
538 own live lines; classes reached AbstractTypeClass, BuildingClass,
FootClass, HouseClass, MixFileClass, ObjectClass, ObjectTypeClass,
RadioClass, TechnoClass, TechnoTypeClass.

The extraction routes `function.h` at `object.h`, drops the shipped
`abstract.h` include, inserts `objectstub.h` after the guard, and removes
the shipped `ObjectClass` body from `object.h` (its de-virtualised
definition lives in the stub, the `technostub.h` pattern; the bodies stay
in `object.cpp`). This script asserts the routing, that both TUs compile
to 0 errors, that every member and closure name is reached, and that the
shipped constants and bodies are still the shipped text.
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "object_td"

MEMBERS = (
    "ObjectClass::Is_Infantry", "ObjectTypeClass::ObjectTypeClass",
    "ObjectTypeClass::Max_Pips", "ObjectTypeClass::Dimensions",
    "ObjectTypeClass::Cost_Of", "ObjectTypeClass::Time_To_Build",
    "ObjectTypeClass::Who_Can_Build_Me", "ObjectTypeClass::Get_Cameo_Data",
    "ObjectClass::ObjectClass", "ObjectClass::What_Am_I",
    "ObjectClass::What_Action", "ObjectClass::In_Which_Layer",
    "ObjectClass::Is_Techno", "ObjectClass::Get_Ownable",
    "ObjectClass::Can_Repair", "ObjectClass::Can_Demolish",
    "ObjectClass::Can_Demolish_Unit", "ObjectClass::Can_Capture",
    "ObjectClass::Can_Player_Fire", "ObjectClass::Can_Player_Move",
    "ObjectClass::Target_Coord", "ObjectClass::Center_Coord",
    "ObjectClass::Render_Coord", "ObjectClass::Docking_Coord",
    "ObjectClass::Sort_Y", "ObjectClass::Fire_Data", "ObjectClass::Fire_Coord",
    "ObjectClass::Record_The_Kill", "ObjectClass::Do_Shimmer",
    "ObjectClass::Exit_Object", "ObjectClass::Hidden", "ObjectClass::Look",
    "ObjectClass::Active_Click_With", "ObjectClass::Clicked_As_Target",
    "ObjectClass::In_Range", "ObjectClass::Weapon_Range",
    "ObjectClass::As_Target", "ObjectClass::Scatter", "ObjectClass::Catch_Fire",
    "ObjectClass::Fire_Out", "ObjectClass::Value", "ObjectClass::Get_Mission",
    "ObjectClass::Repair", "ObjectClass::Sell_Back", "ObjectClass::Move",
    "ObjectClass::Unselect", "ObjectClass::Unselect_All_Players",
    "ObjectClass::Unselect_All_Players_Except_Owner", "ObjectClass::Select",
    "ObjectClass::Render", "ObjectClass::Debug_Dump",
    "ObjectTypeClass::Occupy_List", "ObjectTypeClass::Overlap_List",
    "ObjectTypeClass::One_Time", "ObjectClass::Mark_For_Redraw",
    "ObjectClass::Limbo", "ObjectClass::Unlimbo", "ObjectClass::Detach_All",
    "ObjectClass::Detach_This_From_All", "ObjectClass::Receive_Message",
    "ObjectClass::Take_Damage", "ObjectClass::Mark", "ObjectClass::Init",
    "ObjectClass::Revealed", "ObjectClass::Set_Selected_By_Player",
    "ObjectClass::Set_Unselected_By_Player", "ObjectClass::Is_Selected_By_Player",
    "ObjectClass::Occupy_List", "ObjectClass::Overlap_List",
    "ObjectClass::Who_Can_Build_Me", "ObjectClass::Health_Ratio",
    "ObjectClass::Full_Name",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE;", "typedef int16_t CELL;",
    "typedef uint16_t TARGET;", "#define TARGET_NONE ((TARGET)0)",
    "#define REFRESH_EOL 32767", "#define CHEAT_KEYS 1",
    "RTTI_OBJECT", "RTTI_ABSTRACTTYPE", "HOUSE_NONE=-1",
    "class AbstractTypeClass", "class AbstractClass",
    "class ObjectTypeClass : public AbstractTypeClass",
    "class TechnoTypeClass : public ObjectTypeClass",
    "class ObjectClass : public AbstractClass",
    "ObjectTypeClass const * ClassOf;",
    "class TechnoClass : public ObjectClass",
    "class FootClass : public ObjectClass",
    "class MonoClass", "class MapClass", "class LogicClass",
    "class SelectedObjectsType", "extern MapClass Map;",
    "extern SelectedObjectsType CurrentObject;",
    "extern HouseClass * PlayerPtr;", "extern bool GameActive;",
    "int Modify_Damage(int damage, WarheadType warhead, ArmorType armor, int distance);",
    "bool Target_Legal(TARGET target);",
    "void const * Hires_Retrieve(char const * name);",
    "inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "0xFF000000L",
)

CLOSURE_NAMES = (
    "ObjectClass", "ObjectTypeClass", "AbstractClass", "AbstractTypeClass",
    "TechnoClass", "FootClass", "HouseClass", "MonoClass", "MapClass",
    "LogicClass", "CurrentObject", "Modify_Damage", "Target_Legal",
    "Cardinal_To_Fixed", "32767",
)

PINS = (
    ("#define REFRESH_EOL 32767", "REFRESH_EOL is not 32767"),
    ("#define TARGET_NONE ((TARGET)0)", "TARGET_NONE is not 0"),
    ("RTTI_OBJECT,", "RTTI_OBJECT is missing"),
    ("HOUSE_NONE=-1", "HOUSE_NONE is not -1"),
    ("LAYER_GROUND,", "LAYER_GROUND is missing"),
    ("MARK_OVERLAP_DOWN, MARK_OVERLAP_UP", "mark numbering changed"),
    ("RESULT_DESTROYED", "RESULT_DESTROYED is missing"),
    ("RADIO_REDRAW,", "RADIO_REDRAW is missing"),
    ("EVENT_ATTACKED,", "EVENT_ATTACKED is missing"),
    ("#define CHEAT_KEYS 1", "CHEAT_KEYS is not defined"),
)

BODIES = (
    "Coord = 0xFFFFFFFFL;", "IsInLimbo = true;", "Strength = 255;",
    "return(RTTI_OBJECT);", "return(ACTION_NONE);", "return(LAYER_GROUND);",
    "return(0xff);", "width = 10;", "height = 10;",
    "SelectShapes = MixFileClass::Retrieve(\"SELECT.SHP\");",
    "damage = Modify_Damage(damage, warhead, Class_Of().Armor, distance);",
    "result = RESULT_DESTROYED;", "CurrentObject.Clear_All();",
    "return(house != NULL);", "IsSelectedMask |= (1 << shift);",
    "Cardinal_To_Fixed(Class_Of().MaxStrength, Strength)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "object.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"object.h"\n', text)
    if '#include\t"object.h"' not in new and '#include "object.h"' not in new:
        raise SystemExit("prepare_object_td: the module does not include object.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "object.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"abstract\.h"\s*\n', "", text)
    if '#include "objectstub.h"' not in new and '#include\t"objectstub.h"' not in new:
        define = new.index("#define OBJECT_H")
        new = (new[:define] + "#define OBJECT_H\n\n#include\t\"objectstub.h\"\n"
               + new[define + len("#define OBJECT_H"):])
    # The shipped ObjectClass body lives de-virtualised in the stub.
    new2 = re.sub(
        r"\nclass ObjectClass : public AbstractClass\s*\{.*?\n\};\n",
        "\n", new, flags=re.S)
    if "class ObjectClass : public AbstractClass" in new2:
        raise SystemExit("prepare_object_td: the shipped ObjectClass body survived")
    new = new2
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_object_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()[:3000]))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "object.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_object_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "object.cpp").read_text()
    header = (root / "object.h").read_text()
    stub_h = (root / "objectstub.h").read_text()
    stub_cpp = (root / "objectstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_object_td: the umbrella is still included")
    if "abstract.h" in header:
        raise SystemExit("prepare_object_td: the shipped abstract.h is still included")

    guard = header.index("#ifndef OBJECT_H")
    stub_include = (header.index('#include\t"objectstub.h"')
                    if '#include\t"objectstub.h"' in header
                    else header.index('#include "objectstub.h"'))
    if not (guard < stub_include):
        raise SystemExit("prepare_object_td: objectstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_object_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_object_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_object_td: the stub is missing `%s`" % name)
    for needle in ("MapClass Map;", "int Modify_Damage(int damage,",
                   "bool Target_Legal(TARGET target)",
                   "void ObjectClass::Code_Pointers(void)",
                   "void ObjectClass::Draw_It(int x, int y, WindowNumberType window)"):
        if needle not in stub_cpp:
            raise SystemExit("prepare_object_td: the stub TU is missing `%s`" % needle)

    stub_code = strip_comments(stub_h)
    for needle, why in PINS:
        if needle not in stub_code:
            raise SystemExit("prepare_object_td: " + why)

    for body in BODIES:
        if body not in source:
            raise SystemExit("prepare_object_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_object_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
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
        leaf_fields=[('IsDown', 1), ('IsToDamage', 1), ('IsToDisplay', 1), ('IsInLimbo', 1), ('IsSelected', 1), ('IsAnimAttached', 1)])
    print("prepare_object_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
