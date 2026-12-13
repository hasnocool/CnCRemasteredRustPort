#!/usr/bin/env python3
"""Normalise the ``aircraft`` extraction for cpp2rust.

`REDALERT/AIRCRAFT.CPP` (4450 lines) includes `function.h`, the whole
object model. `AIRCRAFT.H` includes the stub after its guard. This script:

  * routes `function.h` at `aircraft.h` in `aircraft.cpp`;
  * asserts both translation units compile to 0 errors, the closure names
    are still reached in the preprocessed unit, the pinned shipped values
    hold, and the shipped bodies are still verbatim.

Usage: prepare_aircraft.py [extracted-dir]
  * rewrites the seven function-local anonymous enumerations (in
    `Mission_Hunt`, `Mission_Unload`, `Mission_Retreat`, `Mission_Move`,
    `Process_Fly_To`, `Mission_Attack` and `Mission_Enter`) as `static int const` locals with the same values:
    cpp2rust asserts out on every function-local enum decl (visited
    twice), while the static-const spelling keeps the shipped switch
    bodies and `Status` assignments intact;
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "aircraft"

MEMBERS = (
    "static bool _Counts_As_Civ_Evac(ObjectClass const * candidate)",
    "void * AircraftClass::operator new(size_t)",
    "void AircraftClass::operator delete(void * ptr)",
    "AircraftClass::AircraftClass(AircraftType classid, HousesType house)",
    "bool AircraftClass::Unlimbo(COORDINATE coord, DirType dir)",
    "int AircraftClass::Shape_Number(void) const",
    "void AircraftClass::Draw_It(int x, int y, WindowNumberType window) const",
    "void AircraftClass::Draw_Rotors(int x, int y, WindowNumberType window) const",
    "void AircraftClass::Read_INI(CCINIClass & ini)",
    "int AircraftClass::Mission_Hunt(void)",
    "void AircraftClass::AI(void)",
    "short const * AircraftClass::Overlap_List(bool redraw) const",
    "void AircraftClass::Init(void)",
    "int AircraftClass::Mission_Unload(void)",
    "bool AircraftClass::Is_LZ_Clear(TARGET target) const",
    "COORDINATE AircraftClass::Sort_Y(void) const",
    "int AircraftClass::Mission_Retreat(void)",
    "int AircraftClass::Exit_Object(TechnoClass * unit)",
    "int AircraftClass::Paradrop_Cargo(void)",
    "BulletClass * AircraftClass::Fire_At(TARGET target, int which)",
    "ResultType AircraftClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "int AircraftClass::Mission_Move(void)",
    "void AircraftClass::Enter_Idle_Mode(bool )",
    "int AircraftClass::Process_Fly_To(bool slowdown, TARGET dest)",
    "void AircraftClass::Debug_Dump(MonoClass * mono) const",
    "void AircraftClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "void AircraftClass::Active_Click_With(ActionType action, CELL cell)",
    "void AircraftClass::Player_Assign_Mission(MissionType mission, TARGET target, TARGET destination)",
    "ActionType AircraftClass::What_Action(ObjectClass const * target) const",
    "ActionType AircraftClass::What_Action(CELL cell) const",
    "DirType AircraftClass::Pose_Dir(void) const",
    "int AircraftClass::Mission_Attack(void)",
    "TARGET AircraftClass::New_LZ(TARGET oldlz) const",
    "RadioMessageType AircraftClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "DirType AircraftClass::Desired_Load_Dir(ObjectClass * object, CELL & moveto) const",
    "bool AircraftClass::Process_Take_Off(void)",
    "bool AircraftClass::Process_Landing(void)",
    "MoveType AircraftClass::Can_Enter_Cell(CELL cell, FacingType ) const",
    "TARGET AircraftClass::Good_Fire_Location(TARGET target) const",
    "bool AircraftClass::Cell_Seems_Ok(CELL cell, bool strict) const",
    "int AircraftClass::Pip_Count(void) const",
    "int AircraftClass::Mission_Enter(void)",
    "TARGET AircraftClass::Good_LZ(void) const",
    "void AircraftClass::Set_Speed(int speed)",
    "DirType AircraftClass::Fire_Direction(void) const",
    "void AircraftClass::Scatter(COORDINATE , bool, bool )",
    "int AircraftClass::Mission_Guard(void)",
    "int AircraftClass::Mission_Guard_Area(void)",
    "void AircraftClass::Response_Attack(void)",
    "void AircraftClass::Response_Move(void)",
    "void AircraftClass::Response_Select(void)",
    "FireErrorType AircraftClass::Can_Fire(TARGET target, int which) const",
    "bool AircraftClass::Landing_Takeoff_AI(void)",
    "bool AircraftClass::Edge_Of_World_AI(void)",
    "void AircraftClass::Movement_AI(void)",
    "void AircraftClass::Rotation_AI(void)",
    "void AircraftClass::Per_Cell_Process(PCPType why)",
    "void AircraftClass::Assign_Destination(TARGET dest)",
    "LayerType AircraftClass::In_Which_Layer(void) const",
    "void AircraftClass::Look(bool incremental)",
    "unsigned AircraftClass::Spied_By() const",
    "AircraftClass::~AircraftClass(void)",
)

STUB_NAMES = (
    "class TechnoClass",
    "class BuildingClass",
    "class UnitClass",
    "class InfantryClass",
    "class FootClass",
    "class ObjectClass",
    "class TeamClass",
    "class TeamTypeClass",
    "class FactoryClass",
    "class CellClass",
    "class MapClass",
    "class DisplayClass",
    "class SidebarClass",
    "class TriggerClass",
    "class AnimClass",
    "class BulletClass",
    "class FlyClass",
    "class VesselClass",
    "class HouseTypeClass",
    "class BuildingTypeClass",
    "class UnitTypeClass",
    "class InfantryTypeClass",
    "class AircraftTypeClass",
    "class TechnoTypeClass",
    "class UnitTrackerClass",
    "class TCountDownTimerClass",
    "class CDTimerClass",
    "class SuperClass",
    "class CreditClass",
    "class RegionClass",
    "class FileClass",
    "class CCINIClass",
    "class DynamicVectorClass",
    "class TFixedIHeapClass",
    "Sidebar_Glyphx_Add",
    "WWGetPrivateProfileInt",
    "Move_Point",
    "Is_Target_Building",
    "Queue_Mission",
)

CLOSURE_NAMES = (
    "AircraftClass",
    "BuildingClass",
    "TechnoClass",
    "MapClass",
    "DisplayClass",
    "TeamTypeClass",
    "FactoryClass",
    "UnitTrackerClass",
    "TCountDownTimerClass",
    "SuperClass",
    "Sidebar_Glyphx_Add",
    "PlayerPtr",
    "FlyClass",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub after the guard."""
    changed = False

    source = root / "aircraft.cpp"
    text = source.read_text(encoding="latin1")
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "aircraft.h"\n', text)
    # Function-local anonymous enums crash cpp2rust (double visit);
    # spell them as static const locals with identical values.
    def _local_consts(m):
        names = [x.strip().split("=")[0].strip()
                 for x in m.group(1).split(",") if x.strip()]
        return "\n".join("static int const %s = %d;" % (n, i)
                         for i, n in enumerate(names))
    new, n_local = re.subn(r"enum\s*\{([^}]*)\};", _local_consts, new, flags=re.S)
    if n_local not in (0, 7):
        raise SystemExit("prepare_aircraft: expected 7 local enums, found %d" % n_local)
    if '#include "aircraft.h"' not in new:
        raise SystemExit("prepare_aircraft: the module does not include aircraft.h")
    if new != text:
        source.write_text(new, encoding="latin1")
        changed = True

    header = root / "aircraft.h"
    text = header.read_text(encoding="latin1")
    new = text
    if '#include "aircraftstub.h"' not in new:
        define = new.index("#define AIRCRAFT_H")
        new = (new[:define] + "#define AIRCRAFT_H\n\n#include \"aircraftstub.h\"\n"
               + new[define + len("#define AIRCRAFT_H"):])
    if new != text:
        header.write_text(new, encoding="latin1")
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
        raise SystemExit("prepare_aircraft: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "aircraft.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_aircraft: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "aircraft.cpp").read_text(encoding="latin1")
    header = (root / "aircraft.h").read_text(encoding="latin1")
    stub_h = (root / "aircraftstub.h").read_text(encoding="latin1")
    stub_cpp = (root / "aircraftstub.cpp").read_text(encoding="latin1")

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_aircraft: the umbrella is still included")

    guard = header.index("#ifndef AIRCRAFT_H")
    stub_include = header.index('#include "aircraftstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_aircraft: aircraftstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_aircraft: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_aircraft: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_aircraft: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "SidebarGlyphx.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_aircraft: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H`.
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is missing"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
            ("HOUSE_FIRST=0", "HOUSE_FIRST is not 0"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is missing"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair"),
            ("enum {FLIGHT_LEVEL=256}", "FLIGHT_LEVEL is not 256"),
            ("#define HIGH_COORD_MASK 0x80008000L", "HIGH_COORD_MASK is not restored"),
            ("WAYPT_HOME = 98", "WAYPT_HOME is not 98")):
        if needle not in stub_code and needle not in header:
            raise SystemExit("prepare_aircraft: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<HouseClass *> Houses;",
                   "HouseClass * PlayerPtr = 0;",
                   "int MPlayerTColors[MAX_PLAYERS];",
                   "unsigned DisplayClass::IsToRedraw = 0;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_aircraft: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("Height = FLIGHT_LEVEL;",
                 "Map.DisplayClass::IsToRedraw = true;",
                 "obj->House->IsCivEvacuated = true;",
                 "return(Class->Overlap_List());",
                 "Map.Remove(this, layer);",
                 "Map.Submit(this, In_Which_Layer());",
                 "ShapeFlags_Type flags = SHAPE_CENTER|SHAPE_WIN_REL;",
                 "int AircraftClass::Shape_Number(void) const",
                 "unsigned AircraftClass::Spied_By() const",
                 "void AircraftClass::AI(void)",
                 "int AircraftClass::Mission_Guard_Area(void)"):
        if body not in source:
            raise SystemExit("prepare_aircraft: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_aircraft: %s is not a directory" % root, file=sys.stderr)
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
    compile_one(root, "aircraft.cpp")
    compile_one(root, "aircraftstub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, AircraftClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    _bfh.write_chain_manifest(
        root, "AircraftClass",
        leaf_fields=[('IsLanding', 1), ('IsTakingOff', 1), ('IsHoming', 1), ('IsHovering', 1)])
    print("prepare_aircraft: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
