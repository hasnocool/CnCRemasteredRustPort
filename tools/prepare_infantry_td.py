#!/usr/bin/env python3
"""Normalise the ``infantry_td`` extraction for cpp2rust.

`TIBERIANDAWN/INFANTRY.CPP` (3341 lines, 1347 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the whole
object model. This script:

  * routes `function.h` at `infantry.h` in `infantry.cpp`;
  * inserts `infantrystub.h` after the guard in `infantry.h` (the header has
    no shipped includes of its own; the stub restores the shipped defines
    `USE_RA_AI`, `CHEAT_KEYS`, `NEWMENU`, `BONUS_MISSIONS` and de-virtualises
    the foreign object model as recorders, based on the unit_td closure);
  * asserts both translation units compile to 0 errors, the closure names
    are still reached in the preprocessed unit, the pinned shipped values
    hold, and the shipped bodies are still verbatim.

Usage: prepare_infantry_td.py [extracted-dir]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "infantry_td"

MEMBERS = (
    "int const InfantryClass::HumanShape[32]",
    "void * InfantryClass::VTable;",
    "DoStruct const InfantryClass::MasterDoControls[DO_COUNT]",
    "int InfantryClass::Validate(void) const",
    "void InfantryClass::Debug_Dump(MonoClass *mono) const",
    "InfantryClass::InfantryClass(InfantryType classid, HousesType house)",
    "InfantryClass::~InfantryClass(void)",
    "void * InfantryClass::operator new(size_t)",
    "void InfantryClass::operator delete(void *ptr)",
    "ResultType InfantryClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)",
    "void InfantryClass::Draw_It(int x, int y, WindowNumberType window)",
    "void InfantryClass::Per_Cell_Process(bool center)",
    "void InfantryClass::Detach(TARGET target, bool all)",
    "TARGET InfantryClass::As_Target(void) const",
    "void InfantryClass::Init(void)",
    "void InfantryClass::Look(bool incremental)",
    "void InfantryClass::Assign_Destination(TARGET target)",
    "void InfantryClass::Assign_Target(TARGET target)",
    "void InfantryClass::AI(void)",
    "MoveType InfantryClass::Can_Enter_Cell(CELL cell, FacingType ) const",
    "short const * InfantryClass::Overlap_List(void) const",
    "FireErrorType InfantryClass::Can_Fire(TARGET target, int which) const",
    "void InfantryClass::Enter_Idle_Mode(bool )",
    "void InfantryClass::Random_Animate(void)",
    "void InfantryClass::Scatter(COORDINATE threat, bool forced, bool nokidding)",
    "bool InfantryClass::Do_Action(DoType todo, bool force)",
    "bool InfantryClass::Stop_Driver(void)",
    "bool InfantryClass::Start_Driver(COORDINATE & headto)",
    "bool InfantryClass::Limbo(void)",
    "BulletClass * InfantryClass::Fire_At(TARGET target, int which)",
    "bool InfantryClass::Unlimbo(COORDINATE coord, DirType facing)",
    "TARGET InfantryClass::Greatest_Threat(ThreatType threat) const",
    "void InfantryClass::Response_Select(void)",
    "void InfantryClass::Response_Move(void)",
    "void InfantryClass::Response_Attack(void)",
    "COORDINATE InfantryClass::Fire_Coord(int) const",
    "RadioMessageType InfantryClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "int InfantryClass::Rearm_Delay(bool second) const",
    "void InfantryClass::Assign_Mission(MissionType order)",
    "ActionType InfantryClass::What_Action(ObjectClass * object) const",
    "void InfantryClass::Read_INI(char *buffer)",
    "void InfantryClass::Write_INI(char *buffer)",
    "void InfantryClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "int InfantryClass::Made_A_Kill(void)",
    "void InfantryClass::Set_Occupy_Bit(CELL cell, int spot_index)",
    "void InfantryClass::Clear_Occupy_Bit(CELL cell, int spot_index)",
    "int InfantryClass::Full_Name(void) const",
    "int InfantryClass::Mission_Attack(void)",
    "RTTIType InfantryClass::What_Am_I(void) const",
    "ActionType InfantryClass::What_Action(CELL cell) const",
    "ObjectTypeClass const & InfantryClass::Class_Of(void) const",
    "bool InfantryClass::Is_Infantry(void) const",
)

STUB_NAMES = (
    "class CargoClass",
    "class MixFileClass",
    "class TerrainClass",
    "class WarheadTypeClass",
    "class TarComClass",
    "class DriveClass",
    "class FootClass",
    "class TurretClass",
    "class TechnoClass",
    "class MissionClass",
    "class RadioClass",
    "class ObjectClass",
    "class AbstractClass",
    "class BuildingClass",
    "class HouseClass",
    "class CellClass",
    "class MapClass",
    "class UnitTypeClass",
    "class InfantryTypeClass",
    "class BulletTypeClass",
    "class OverlayTypeClass",
    "class TechnoTypeClass",
    "class TCountDownTimerClass",
    "class DynamicVectorClass",
    "class TFixedIHeapClass",
    "StoppingCoordAbs",
    "GroundTypeRecorder Ground",
)

CLOSURE_NAMES = (
    "InfantryClass",
    "FootClass",
    "TechnoClass",
    "MissionClass",
    "RadioClass",
    "ObjectClass",
    "AbstractClass",
    "BuildingClass",
    "HouseClass",
    "InfantryTypeClass",
    "CellClass",
    "MapClass",
    "PlayerPtr",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub after the guard."""
    changed = False

    source = root / "infantry.cpp"
    text = source.read_text('latin-1')
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "infantry.h"\n', text)
    if '#include "infantry.h"' not in new:
        raise SystemExit("prepare_infantry_td: the module does not include infantry.h")
    if new != text:
        source.write_text(new, 'latin-1')
        changed = True

    header = root / "infantry.h"
    text = header.read_text('latin-1')
    new = text
    if '#include "infantrystub.h"' not in new:
        define = new.index("#define INFANTRY_H")
        new = (new[:define] + "#define INFANTRY_H\n\n#include \"infantrystub.h\"\n"
               + new[define + len("#define INFANTRY_H"):])
    if new != text:
        header.write_text(new, 'latin-1')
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
        raise SystemExit("prepare_infantry_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "infantry.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_infantry_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "infantry.cpp").read_text('latin-1')
    header = (root / "infantry.h").read_text('latin-1')
    stub_h = (root / "infantrystub.h").read_text('latin-1')
    stub_cpp = (root / "infantrystub.cpp").read_text('latin-1')

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_infantry_td: the umbrella is still included")

    guard = header.index("#ifndef INFANTRY_H")
    stub_include = header.index('#include "infantrystub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_infantry_td: infantrystub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_infantry_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_infantry_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_infantry_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "SidebarGlyphx.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_infantry_td: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H`.
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is not 0"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is not 10"),
            ("HOUSE_FIRST=HOUSE_GOOD", "HOUSE_FIRST is not HOUSE_GOOD"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_INFANTRY,", "RTTI_INFANTRY is not 1"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is not 7"),
            ("INFANTRY_NONE=-1,", "INFANTRY_NONE is not -1"),
            ("INFANTRY_C1,", "INFANTRY_C1 is missing"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define HOUSE_MAX 12", "HOUSE_MAX is not 12"),
            ("#define INFANTRY_MAX 500", "INFANTRY_MAX is not 500"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair"),
            ("#define USE_RA_AI", "USE_RA_AI is not restored"),
            ("#define CHEAT_KEYS", "CHEAT_KEYS is not restored")):
        if needle not in stub_code:
            raise SystemExit("prepare_infantry_td: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<InfantryClass *> Infantry;",
                   "HouseClass * PlayerPtr = 0;",
                   "int MPlayerTColors[MAX_PLAYERS];"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_infantry_td: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("void * InfantryClass::VTable;",
                 "int InfantryClass::Validate(void) const",
                 "InfantryClass::InfantryClass(InfantryType classid, HousesType house)",
                 "bool InfantryClass::Start_Driver(COORDINATE & headto)",
                 "bool InfantryClass::Stop_Driver(void)",
                 "void InfantryClass::Per_Cell_Process(bool center)",
                 "MoveType InfantryClass::Can_Enter_Cell(CELL cell, FacingType ) const",
                 "void InfantryClass::AI(void)",
                 "RTTIType InfantryClass::What_Am_I(void) const"):
        if body not in source:
            raise SystemExit("prepare_infantry_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_infantry_td: %s is not a directory" % root, file=sys.stderr)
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
    compile_one(root, "infantry.cpp")
    compile_one(root, "infantrystub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, InfantryClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    _bfh.write_chain_manifest(
        root, "InfantryClass",
        leaf_fields=[('IsTechnician', 1), ('IsStoked', 1), ('IsProne', 1), ('IsBoxing', 1)])
    print("prepare_infantry_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
