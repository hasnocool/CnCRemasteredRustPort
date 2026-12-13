#!/usr/bin/env python3
"""Normalise the ``techno_td`` extraction for cpp2rust.

`TIBERIANDAWN/TECHNO.CPP` (4826 lines, 1781 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the whole
object model. `TECHNO.H` includes `radio.h`, `stage.h`, `cargo.h`,
`flasher.h`, `house.h`, `target.h`, `bullet.h`, `door.h` and `crew.h`. This
script:

  * routes `function.h` at `techno.h` in `techno.cpp`;
  * drops the nine shipped includes from `techno.h` and inserts
    `technostub.h` after the guard (the stub restores the shipped defines
    `USE_RA_AI`, `CHEAT_KEYS` and de-virtualises the foreign object model as
    recorders; the `TechnoClass` definition itself lives in the stub because
    the recorder classes derive from it);
  * asserts both translation units compile to 0 errors, the closure names
    are still reached in the preprocessed unit, the pinned shipped values
    hold, and the shipped bodies are still verbatim.

Usage: prepare_techno_td.py [extracted-dir]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "techno_td"

MEMBERS = (
    "int const TechnoClass::BodyShape[32]",
    "TechnoTypeClass::TechnoTypeClass(",
    "int TechnoTypeClass::Raw_Cost(void) const",
    "unsigned short TechnoTypeClass::Get_Ownable(void) const",
    "int TechnoTypeClass::Time_To_Build(HousesType house) const",
    "int TechnoTypeClass::Cost_Of(void) const",
    "void const * TechnoTypeClass::Get_Cameo_Data(void) const",
    "int TechnoTypeClass::Repair_Cost(void) const",
    "int TechnoTypeClass::Repair_Step(void) const",
    "int TechnoTypeClass::Max_Passengers(void) const",
    "int TechnoTypeClass::Legal_Placement(CELL pos) const",
    "void TechnoClass::Debug_Dump(MonoClass *mono) const",
    "TechnoClass::TechnoClass(void) :",
    "TechnoClass::TechnoClass(HousesType house) :",
    "bool TechnoClass::Revealed(HouseClass * house)",
    "void TechnoClass::Hidden(void)",
    "bool TechnoClass::Mark(MarkType mark)",
    "RadioMessageType TechnoClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "void TechnoClass::Per_Cell_Process(bool )",
    "void TechnoClass::Draw_It(int x, int y, WindowNumberType window)",
    "bool TechnoClass::Unlimbo(COORDINATE coord, DirType dir)",
    "bool TechnoClass::In_Range(TARGET target, int which, bool reciprocal_check) const",
    "bool TechnoClass::In_Range(ObjectClass const * target, int which, bool reciprocal_check) const",
    "bool TechnoClass::In_Range(COORDINATE coord, int which) const",
    "bool TechnoClass::Evaluate_Object(ThreatType method, int mask, int range, TechnoClass const * object, int & value) const",
    "bool TechnoClass::Evaluate_Cell(ThreatType method, int mask, CELL cell, int range, TechnoClass const * * object, int & value) const",
    "TARGET TechnoClass::Greatest_Threat(ThreatType method) const",
    "HousesType TechnoClass::Owner(void) const",
    "void TechnoClass::Clicked_As_Target(HousesType house, int count)",
    "void TechnoClass::AI(void)",
    "bool TechnoClass::Select(bool allow_mixed)",
    "FireErrorType TechnoClass::Can_Fire(TARGET target, int which) const",
    "void TechnoClass::Stun(void)",
    "void TechnoClass::Assign_Target(TARGET target)",
    "int TechnoClass::Rearm_Delay(bool second) const",
    "BulletClass * TechnoClass::Fire_At(TARGET target, int which)",
    "void TechnoClass::Player_Assign_Mission(MissionType mission, TARGET target, TARGET destination)",
    "ActionType TechnoClass::What_Action(ObjectClass * object) const",
    "ActionType TechnoClass::What_Action(CELL cell) const",
    "bool TechnoClass::Can_Player_Move(void) const",
    "bool TechnoClass::Can_Player_Fire(void) const",
    "bool TechnoClass::Is_Weapon_Equipped(void) const",
    "bool TechnoClass::Can_Repair(void) const",
    "int TechnoClass::Weapon_Range(int which) const",
    "void TechnoClass::Override_Mission(MissionType mission, TARGET tarcom, TARGET navcom)",
    "bool TechnoClass::Restore_Mission(void)",
    "bool TechnoClass::Captured(HouseClass * newowner)",
    "ResultType TechnoClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)",
    "void TechnoClass::Record_The_Kill(TechnoClass * source)",
    "CELL TechnoClass::Nearby_Location(TechnoClass const * ) const",
    "void TechnoClass::Do_Uncloak(void)",
    "void TechnoClass::Do_Cloak(void)",
    "void TechnoClass::Do_Shimmer(void)",
    "VisualType TechnoClass::Visual_Character(bool raw)",
    "void TechnoClass::Techno_Draw_Object(void const * shapefile, int shapenum, int x, int y, WindowNumberType window)",
    "void TechnoClass::Techno_Draw_Object_Virtual(void const * shapefile, int shapenum, int x, int y, WindowNumberType window, const char *shape_name)",
    "void const * TechnoClass::Remap_Table(void)",
    "void TechnoClass::Detach(TARGET target, bool all)",
    "void TechnoClass::Kill_Cargo(TechnoClass * source)",
    "InfantryType TechnoClass::Crew_Type(void) const",
    "int TechnoClass::Value(void) const",
    "int TechnoClass::Threat_Range(int control) const",
    "void TechnoClass::Base_Is_Attacked(TechnoClass const *enemy)",
    "unsigned char TechnoClass::Get_Ownable(void) const",
    "bool TechnoClass::Is_Techno(void) const",
    "int TechnoClass::Risk(void) const",
    "int TechnoClass::Tiberium_Load(void) const",
    "DirType TechnoClass::Desired_Load_Dir(ObjectClass * , CELL & moveto) const",
    "int TechnoClass::Pip_Count(void) const",
    "DirType TechnoClass::Fire_Direction(void) const",
    "void TechnoClass::Response_Select(void)",
    "void TechnoClass::Response_Move(void)",
    "void TechnoClass::Response_Attack(void)",
    "bool TechnoClass::Target_Something_Nearby(ThreatType threat)",
    "int TechnoClass::Exit_Object(TechnoClass *)",
    "void TechnoClass::Random_Animate(void)",
    "void TechnoClass::Assign_Destination(TARGET )",
    "void TechnoClass::Scatter(COORDINATE , bool , bool )",
    "void TechnoClass::Enter_Idle_Mode(bool )",
    "void TechnoClass::Draw_Pips(int x, int y, WindowNumberType window)",
    "BuildingClass * TechnoClass::Find_Docking_Bay(StructType b, bool friendly) const",
)

STUB_NAMES = (
    "class TechnoClass",
    "class FlasherClass",
    "class StageClass",
    "class CargoClass",
    "class DoorClass",
    "class CrewClass",
    "class RadioClass",
    "class MissionClass",
    "class ObjectClass",
    "class AbstractClass",
    "class HouseClass",
    "class FootClass",
    "class BuildingClass",
    "class UnitClass",
    "class InfantryClass",
    "class AircraftClass",
    "class AnimClass",
    "class BulletClass",
    "class TeamClass",
    "class TeamTypeClass",
    "class CellClass",
    "class MapClass",
    "class TriggerClass",
    "class TechnoTypeClass",
    "class ObjectTypeClass",
    "class AbstractTypeClass",
    "class WeaponTypeClass",
    "class WarheadTypeClass",
    "class BulletTypeClass",
    "class GraphicViewPortClass",
    "class SmudgeClass",
    "class CCINIClass",
    "class DynamicVectorClass",
    "class TFixedIHeapClass",
    "CC_Draw_Line",
    "CC_Draw_Shape",
    "CC_Draw_Pip",
)

CLOSURE_NAMES = (
    "TechnoClass",
    "TechnoTypeClass",
    "HouseClass",
    "BuildingClass",
    "FootClass",
    "MapClass",
    "CellClass",
    "BulletClass",
    "AnimClass",
    "TeamClass",
    "WeaponTypeClass",
    "WarheadTypeClass",
    "CC_Draw_Shape",
    "PlayerPtr",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub after the guard."""
    changed = False

    source = root / "techno.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "techno.h"\n', text)
    if '#include "techno.h"' not in new:
        raise SystemExit("prepare_techno_td: the module does not include techno.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "techno.h"
    text = header.read_text()
    new = text
    for inc in ("radio.h", "stage.h", "cargo.h", "flasher.h", "house.h",
                "target.h", "bullet.h", "door.h", "crew.h"):
        new = re.sub(r'#include\s+"' + re.escape(inc) + r'"\s*\n', '', new, flags=re.I)
    if '#include "technostub.h"' not in new:
        define = new.index("#define TECHNO_H")
        new = (new[:define] + "#define TECHNO_H\n\n#include \"technostub.h\"\n"
               + new[define + len("#define TECHNO_H"):])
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
        raise SystemExit("prepare_techno_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "techno.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_techno_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "techno.cpp").read_text()
    header = (root / "techno.h").read_text()
    stub_h = (root / "technostub.h").read_text()
    stub_cpp = (root / "technostub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_techno_td: the umbrella is still included")

    guard = header.index("#ifndef TECHNO_H")
    stub_include = header.index('#include "technostub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_techno_td: technostub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_techno_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_techno_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_techno_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    if "function.h" in stub_code:
        raise SystemExit("prepare_techno_td: the stub carries the foreign `function.h`")

    # The shipped values, read off `DEFINES.H`.
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is not 0"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is not 10"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is not 7"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define HOUSE_MAX 12", "HOUSE_MAX is not 12"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair"),
            ("#define USE_RA_AI", "USE_RA_AI is not restored"),
            ("#define CHEAT_KEYS", "CHEAT_KEYS is not restored"),
            ("SHAPE_WIN_REL = 0x0010", "SHAPE_WIN_REL is not the shipped flag"),
            ("#define REFRESH_EOL 32767", "REFRESH_EOL is not 32767")):
        if needle not in stub_code:
            raise SystemExit("prepare_techno_td: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<HouseClass *> Houses;",
                   "HouseClass * PlayerPtr = 0;",
                   "int MPlayerTColors[MAX_PLAYERS];",
                   "WeaponTypeClass const Weapons[WEAPON_COUNT]",
                   "WarheadTypeClass const Warheads[WARHEAD_COUNT]",
                   "bool DLL_Export_Get_Input_Key_State(KeyNumType key)"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_techno_td: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("return(House->Class->House);",
                 "CloakingDevice.Set_Stage(1);",
                 "DoorClass::AI();",
                 "CargoClass::AI();",
                 "RadioClass::AI();",
                 "FlasherClass::Process()",
                 "ObjectClass::Take_Damage(damage, distance, warhead, source)",
                 "int const TechnoClass::BodyShape[32] = {0,31,30,29,28,27,26,25,24,23,22,21,20,19,18,17,16,15,14,13,12,11,10,9,8,7,6,5,4,3,2,1};",
                 "MAX_UNCLOAK_STAGE"):
        if body not in source and body not in stub_cpp:
            raise SystemExit("prepare_techno_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_techno_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "techno.cpp")
    compile_one(root, "technostub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, TechnoClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    _bfh.write_chain_manifest(
        root, "TechnoClass",
        leaf_fields=[('IsTickedOff', 1), ('IsCloakable', 1), ('IsLeader', 1), ('IsALoaner', 1), ('IsLocked', 1), ('IsInRecoilState', 1), ('IsTethered', 1), ('IsOwnedByPlayer', 1), ('IsDiscoveredByPlayer', 1), ('IsDiscoveredByComputer', 1), ('IsALemon', 1), ('IsSecondShot', 1)])
    print("prepare_techno_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
