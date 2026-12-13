#!/usr/bin/env python3
"""Normalise the ``building`` extraction for cpp2rust.

`REDALERT/BUILDING.CPP` (6087 lines, 2978 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the whole
object model, plus `SidebarGlyphx.h`. `BUILDING.H` includes `radio.h`,
`cargo.h`, `mission.h`, `bullet.h`, `target.h`, `factory.h` and `techno.h`.
This script:

  * routes `function.h` at `building.h` in `building.cpp` and drops the
    `SidebarGlyphx.h` include (the stub carries the reached surface);
  * drops the seven shipped includes from `building.h` and inserts
    `buildingstub.h` after the guard (the stub restores the shipped defines
    `CHEAT_KEYS` and de-virtualises the foreign object model as recorders,
    with `TechnoClass` as the recorder base);
  * asserts both translation units compile to 0 errors, the closure names
    are still reached in the preprocessed unit, and the shipped bodies are
    still verbatim.

Usage: prepare_building.py [extracted-dir]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "building"

MEMBERS = (
    "RadioMessageType BuildingClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "void BuildingClass::Debug_Dump(MonoClass * mono) const",
    "void BuildingClass::Draw_It(int x, int y, WindowNumberType window) const",
    "int BuildingClass::Shape_Number(void) const",
    "bool BuildingClass::Mark(MarkType mark)",
    "void BuildingClass::AI(void)",
    "bool BuildingClass::Unlimbo(COORDINATE coord, DirType dir)",
    "ResultType BuildingClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "void * BuildingClass::operator new(size_t )",
    "void BuildingClass::operator delete(void *ptr)",
    "void BuildingClass::Drop_Debris(TARGET source)",
    "void BuildingClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "void BuildingClass::Active_Click_With(ActionType action, CELL cell)",
    "void BuildingClass::Assign_Target(TARGET target)",
    "void BuildingClass::Init(void)",
    "int BuildingClass::Exit_Object(TechnoClass * base)",
    "void BuildingClass::Update_Buildables(void)",
    "void BuildingClass::Fire_Out(void)",
    "bool BuildingClass::Limbo(void)",
    "DirType BuildingClass::Turret_Facing(void) const",
    "TARGET BuildingClass::Greatest_Threat(ThreatType threat) const",
    "void BuildingClass::Grand_Opening(bool captured)",
    "void BuildingClass::Repair(int control)",
    "void BuildingClass::Sell_Back(int control)",
    "ActionType BuildingClass::What_Action(ObjectClass const * object) const",
    "ActionType BuildingClass::What_Action(CELL cell) const",
    "void BuildingClass::Begin_Mode(BStateType bstate)",
    "COORDINATE BuildingClass::Center_Coord(void) const",
    "COORDINATE BuildingClass::Docking_Coord(void) const",
    "FireErrorType BuildingClass::Can_Fire(TARGET target, int which) const",
    "bool BuildingClass::Toggle_Primary(void)",
    "bool BuildingClass::Captured(HouseClass * newowner)",
    "COORDINATE BuildingClass::Sort_Y(void) const",
    "MoveType BuildingClass::Can_Enter_Cell(CELL cell, FacingType) const",
    "bool BuildingClass::Can_Demolish(void) const",
    "bool BuildingClass::Can_Demolish_Unit(void) const",
    "bool BuildingClass::Can_Capture(void) const",
    "int BuildingClass::Mission_Guard(void)",
    "int BuildingClass::Mission_Construction(void)",
    "int BuildingClass::Mission_Deconstruction(void)",
    "int BuildingClass::Mission_Attack(void)",
    "int BuildingClass::Mission_Harvest(void)",
    "int BuildingClass::Mission_Repair(void)",
    "int BuildingClass::Mission_Missile(void)",
    "bool BuildingClass::Revealed(HouseClass * house)",
    "void BuildingClass::Enter_Idle_Mode(bool initial)",
    "int BuildingClass::Pip_Count(void) const",
    "void BuildingClass::Death_Announcement(TechnoClass const * source) const",
    "DirType BuildingClass::Fire_Direction(void) const",
    "void const * BuildingClass::Remap_Table(void)",
    "int BuildingClass::Mission_Unload(void)",
    "int BuildingClass::Power_Output(void) const",
    "void BuildingClass::Detach(TARGET target, bool all)",
    "InfantryType BuildingClass::Crew_Type(void) const",
    "void BuildingClass::Detach_All(bool all)",
    "bool BuildingClass::Flush_For_Placement(TechnoClass * techno, CELL cell)",
    "CELL BuildingClass::Find_Exit_Cell(TechnoClass const * techno) const",
    "bool BuildingClass::Can_Player_Move(void) const",
    "COORDINATE BuildingClass::Exit_Coord(void) const",
    "CELL BuildingClass::Check_Point(CheckPointType cp) const",
    "void BuildingClass::Update_Radar_Spied(void)",
    "void BuildingClass::Read_INI(CCINIClass & ini)",
    "void BuildingClass::Write_INI(CCINIClass & ini)",
    "COORDINATE BuildingClass::Target_Coord(void) const",
    "void BuildingClass::Factory_AI(void)",
    "void BuildingClass::Rotation_AI(void)",
    "void BuildingClass::Charging_AI(void)",
    "void BuildingClass::Repair_AI(void)",
    "void BuildingClass::Animation_AI(void)",
    "int BuildingClass::How_Many_Survivors(void) const",
    "void const * BuildingClass::Get_Image_Data(void) const",
    "int BuildingClass::Value(void) const",
    "void BuildingClass::Remove_Gap_Effect(void)",
    "short const * BuildingClass::Overlap_List(bool redraw) const",
    "unsigned BuildingClass::Spied_By() const",
)

STUB_NAMES = (
    "class TechnoClass",
    "class HouseClass",
    "class UnitClass",
    "class InfantryClass",
    "class AircraftClass",
    "class FootClass",
    "class ObjectClass",
    "class FactoryClass",
    "class CellClass",
    "class MapClass",
    "class BuildingTypeClass",
    "class TechnoTypeClass",
    "class SmudgeClass",
    "class OverlayClass",
    "class WeaponTypeClass",
    "class BulletClass",
    "class AnimClass",
    "Sidebar_Glyphx_Add",
    "class VesselClass",
    "class VesselTypeClass",
    "class HouseClass",
    "class TriggerClass",
    "class CCPtr",
)

CLOSURE_NAMES = (
    "BuildingClass",
    "TechnoClass",
    "BuildingTypeClass",
    "MapClass",
    "FactoryClass",
    "HouseClass",
    "VesselClass",
)


def rd(p: Path) -> str:
    return p.read_bytes().decode("latin-1")


def wr(p: Path, s: str) -> None:
    p.write_bytes(s.encode("latin-1"))


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False
    source = root / "building.cpp"
    text = rd(source)
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "building.h"\n', text)
    new = re.sub(r'#include\s+"SidebarGlyphx\.h"\s*\n', '', new)
    if not re.search(r'#include\s+"building\.h"', new):
        raise SystemExit("prepare_building: the module does not include building.h")
    if new != text:
        wr(source, new)
        changed = True

    header = root / "building.h"
    text = rd(header)
    new = text
    for inc in ("radio.h", "cargo.h", "mission.h", "bullet.h", "target.h", "factory.h", "techno.h"):
        new = re.sub(r'#include\s+"' + re.escape(inc) + r'"\s*\n', '', new, flags=re.I)
    if '#include "buildingstub.h"' not in new:
        define = new.index("#define BUILDING_H")
        new = (new[:define] + "#define BUILDING_H\n\n#include \"buildingstub.h\"\n"
               + new[define + len("#define BUILDING_H"):])
    if new != text:
        wr(header, new)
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
        raise SystemExit("prepare_building: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "building.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_building: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = rd(root / "building.cpp")
    header = rd(root / "building.h")
    stub_h = rd(root / "buildingstub.h")
    stub_cpp = rd(root / "buildingstub.cpp")

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_building: the umbrella is still included")
    if "SidebarGlyphx.h" in source:
        raise SystemExit("prepare_building: a shipped include is still present")

    guard = header.index("#ifndef BUILDING_H")
    stub_include = header.index('#include "buildingstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_building: buildingstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_building: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_building: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_building: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "SidebarGlyphx.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_building: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is not 5"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("#define CHEAT_KEYS", "CHEAT_KEYS is not restored")):
        if needle not in stub_code:
            raise SystemExit("prepare_building: " + why)

    for needle in ("MapClass Map;",
                   "DynamicVectorClass<BuildingClass *> Buildings;",
                   "HouseClass * PlayerPtr = 0;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_building: the stub is missing `%s`" % needle)

    for body in ("BuildingClass::BuildingClass(StructType type, HousesType house)",
                 "COORDINATE const BuildingClass::CenterOffset[BSIZE_COUNT]",
                 "int BuildingClass::Power_Output(void) const",
                 "void BuildingClass::Factory_AI(void)"):
        if body not in source:
            raise SystemExit("prepare_building: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_building: %s is not a directory" % root, file=sys.stderr)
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
    compile_one(root, "building.cpp")
    compile_one(root, "buildingstub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, BuildingClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    _bfh.write_chain_manifest(
        root, "BuildingClass",
        leaf_fields=[('IsToRebuild', 1), ('IsToRepair', 1), ('IsAllowedToSell', 1), ('IsReadyToCommence', 1), ('IsRepairing', 1), ('IsWrenchVisible', 1), ('IsGoingToBlow', 1), ('IsSurvivorless', 1), ('IsCharging', 1), ('IsCharged', 1), ('IsCaptured', 1), ('IsJamming', 1), ('IsJammed', 1), ('HasFired', 1), ('HasOpened', 1)])
    print("prepare_building: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
