#!/usr/bin/env python3
"""Normalise the ``aircraft_td`` extraction for cpp2rust.

`TIBERIANDAWN/AIRCRAFT.CPP` (3591 lines, 1653 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the whole
object model. `AIRCRAFT.H` includes the stub after its guard. This script:

  * routes `function.h` at `aircraft.h` in `aircraft.cpp`;
  * asserts both translation units compile to 0 errors, the closure names
    are still reached in the preprocessed unit, the pinned shipped values
    hold, and the shipped bodies are still verbatim.

Usage: prepare_aircraft_td.py [extracted-dir]
  * rewrites the eight function-local anonymous enumerations (in
    `Mission_Hunt`, `Mission_Unload`, `Mission_Enter`, `Mission_Retreat`,
    `Mission_Move`, `Process_Landing`, `Mission_Attack` and
    `Mission_Enter`) as `static int const` locals with the same values:
    cpp2rust asserts out on every function-local enum decl (visited
    twice), while the static-const spelling keeps the shipped switch
    bodies and `Status` assignments intact;
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "aircraft_td"

MEMBERS = (
    "int AircraftClass::Validate(void) const",
    "TARGET AircraftClass::As_Target(void) const",
    "AircraftClass::AircraftClass(AircraftType classid, HousesType house)",
    "bool AircraftClass::Unlimbo(COORDINATE coord, DirType dir)",
    "void AircraftClass::Draw_It(int x, int y, WindowNumberType window)",
    "void AircraftClass::Read_INI(char *buffer)",
    "void AircraftClass::Write_INI(char *buffer)",
    "int AircraftClass::Mission_Hunt(void)",
    "void AircraftClass::AI(void)",
    "bool AircraftClass::Mark(MarkType mark)",
    "void AircraftClass::Init(void)",
    "int AircraftClass::Mission_Unload(void)",
    "bool AircraftClass::Is_LZ_Clear(TARGET target) const",
    "LayerType AircraftClass::In_Which_Layer(void) const",
    "COORDINATE AircraftClass::Sort_Y(void) const",
    "int AircraftClass::Mission_Retreat(void)",
    "int AircraftClass::Exit_Object(TechnoClass * unit)",
    "BulletClass * AircraftClass::Fire_At(TARGET target, int which)",
    "ResultType AircraftClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)",
    "int AircraftClass::Mission_Move(void)",
    "void AircraftClass::Enter_Idle_Mode(bool )",
    "int AircraftClass::Process_Fly_To(bool slowdown)",
    "void AircraftClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "void AircraftClass::Active_Click_With(ActionType action, CELL cell)",
    "void AircraftClass::Player_Assign_Mission(MissionType mission, TARGET target, TARGET destination)",
    "ActionType AircraftClass::What_Action(ObjectClass * target) const",
    "ActionType AircraftClass::What_Action(CELL cell) const",
    "DirType AircraftClass::Pose_Dir(void) const",
    "int AircraftClass::Mission_Attack(void)",
    "TARGET AircraftClass::New_LZ(TARGET oldlz, bool stable) const",
    "COORDINATE AircraftClass::Target_Coord(void) const",
    "RadioMessageType AircraftClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "DirType AircraftClass::Desired_Load_Dir(ObjectClass * object, CELL & moveto) const",
    "bool AircraftClass::Process_Take_Off(void)",
    "bool AircraftClass::Process_Landing(void)",
    "TARGET AircraftClass::Good_Fire_Location(TARGET target) const",
    "bool AircraftClass::Cell_Seems_Ok(CELL cell, bool strict) const",
    "int AircraftClass::Pip_Count(void) const",
    "int AircraftClass::Mission_Enter(void)",
    "TARGET AircraftClass::Good_LZ(void) const",
    "void AircraftClass::Set_Speed(int speed)",
    "DirType AircraftClass::Fire_Direction(void) const",
    "int AircraftClass::Rearm_Delay(bool second) const",

    "int AircraftClass::Threat_Range(int control) const",
    "int AircraftClass::Mission_Guard(void)",
    "int AircraftClass::Mission_Guard_Area(void)",
    "void AircraftClass::Response_Attack(void)",
    "void AircraftClass::Response_Move(void)",
    "void AircraftClass::Response_Select(void)",
    "void AircraftClass::Set_Reinforcement_Delay(cnc_long delay)",
    "void * AircraftClass::VTable;",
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
    "class HouseTypeClass",
    "class BuildingTypeClass",
    "class UnitTypeClass",
    "class InfantryTypeClass",
    "class AircraftTypeClass",
    "class TechnoTypeClass",
    "class UnitTrackerClass",
    "class TCountDownTimerClass",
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
    new, n_local = re.subn(r"enum \{([^}]*)\};", _local_consts, new, flags=re.S)
    if n_local not in (0, 8):
        raise SystemExit("prepare_aircraft_td: expected 8 local enums, found %d" % n_local)
    if '#include "aircraft.h"' not in new:
        raise SystemExit("prepare_aircraft_td: the module does not include aircraft.h")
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
        raise SystemExit("prepare_aircraft_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "aircraft.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_aircraft_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "aircraft.cpp").read_text(encoding="latin1")
    header = (root / "aircraft.h").read_text(encoding="latin1")
    stub_h = (root / "aircraftstub.h").read_text(encoding="latin1")
    stub_cpp = (root / "aircraftstub.cpp").read_text(encoding="latin1")

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_aircraft_td: the umbrella is still included")

    guard = header.index("#ifndef AIRCRAFT_H")
    stub_include = header.index('#include "aircraftstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_aircraft_td: aircraftstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_aircraft_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_aircraft_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_aircraft_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "SidebarGlyphx.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_aircraft_td: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H`.
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is not 0"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is not 10"),
            ("HOUSE_FIRST=HOUSE_GOOD", "HOUSE_FIRST is not HOUSE_GOOD"),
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
            ("enum {FLIGHT_LEVEL=24}", "FLIGHT_LEVEL is not 24")):
        if needle not in stub_code and needle not in header:
            raise SystemExit("prepare_aircraft_td: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<HouseClass *> Houses;",
                   "HouseClass * PlayerPtr = 0;",
                   "int MPlayerTColors[MAX_PLAYERS];",
                   "unsigned DisplayClass::IsToRedraw = 0;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_aircraft_td: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("UnitClass::BodyShape[facing]",
                 "Map.DisplayClass::IsToRedraw = true;",
                 "House->IsCivEvacuated = true;",
                 "return(Class->Overlap_List());",
                 "if (Distance(TarCom) < 0x0380)",
                 "Map.Remove(this, layer);",
                 "Map.Submit(this, In_Which_Layer());",
                 "ShapeFlags_Type flags = SHAPE_CENTER|SHAPE_WIN_REL;",
                 "void * AircraftClass::VTable;",
                 "int AircraftClass::Validate(void) const",
                 "void AircraftClass::AI(void)",
                 "int AircraftClass::Mission_Guard_Area(void)"):
        if body not in source:
            raise SystemExit("prepare_aircraft_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_aircraft_td: %s is not a directory" % root, file=sys.stderr)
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
    print("prepare_aircraft_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
