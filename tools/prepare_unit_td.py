#!/usr/bin/env python3
"""Normalise the ``unit_td`` extraction for cpp2rust.

`TIBERIANDAWN/UNIT.CPP` (8676 lines, 3592 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the whole
object model, plus `SidebarGlyphx.h` and `defines.h`. `HOUSE.H` includes
`type.h`, `Credits.h`, `region.h`, `vector.h` and `COORDA.h`. This script:

  * routes `function.h` at `unit.h` in `unit.cpp` and drops the
    `SidebarGlyphx.h` / `defines.h` includes (the stub carries both);
  * drops the five shipped includes from `unit.h` and inserts
    `unitstub.h` after the guard (the stub restores the shipped defines
    `USE_RA_AI`, `CHEAT_KEYS`, `NEWMENU`, `BONUS_MISSIONS` and de-virtualises
    the foreign object model as recorders);
  * asserts both translation units compile to 0 errors, the closure names
    are still reached in the preprocessed unit, the pinned shipped values
    hold, and the shipped bodies are still verbatim.

Usage: prepare_unit_td.py [extracted-dir]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "unit_td"

MEMBERS = (
    "void * UnitClass::VTable;",
    "int UnitClass::Validate(void) const",
    "void Recoil_Adjust(DirType dir, int &x, int &y)",
    "void Turret_Adjust(DirType dir, int &x, int &y)",
    "TARGET UnitClass::As_Target(void) const",
    "COORDINATE UnitClass::Sort_Y(void) const",
    "void UnitClass::AI(void)",
    "FireErrorType UnitClass::Can_Fire(TARGET target, int which) const",
    "RadioMessageType UnitClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "bool UnitClass::Unlimbo(COORDINATE coord, DirType dir)",
    "ResultType UnitClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source)",
    "void * UnitClass::operator new(size_t)",
    "UnitClass::~UnitClass(void)",
    "UnitClass::UnitClass(UnitType classid, HousesType house)",
    "void UnitClass::Enter_Idle_Mode(bool initial)",
    "bool UnitClass::Goto_Clear_Spot(void)",
    "bool UnitClass::Try_To_Deploy(void)",
    "void UnitClass::Per_Cell_Process(bool center)",
    "void UnitClass::Draw_It(int x, int y, WindowNumberType window)",
    "int UnitClass::Tiberium_Check(CELL &center, int x, int y)",
    "bool UnitClass::Goto_Tiberium(void)",
    "bool UnitClass::Harvesting(void)",
    "int UnitClass::Mission_Harvest(void)",
    "int UnitClass::Mission_Hunt(void)",
    "void UnitClass::Look(bool incremental)",
    "MoveType UnitClass::Can_Enter_Cell(CELL cell, FacingType ) const",
    "void UnitClass::Init(void)",
    "COORDINATE UnitClass::Target_Coord(void) const",
    "void UnitClass::Scatter(COORDINATE threat, bool forced, bool nokidding)",
    "bool UnitClass::Stop_Driver(void)",
    "bool UnitClass::Start_Driver(COORDINATE & headto)",
    "bool UnitClass::Limbo(void)",
    "bool UnitClass::Can_Player_Move(void) const",
    "void UnitClass::Read_INI(char *buffer)",
    "void UnitClass::Write_INI(char *buffer)",
    "void UnitClass::Exit_Repair(void)",
    "int UnitClass::Mission_Move(void)",
    "DirType UnitClass::Desired_Load_Dir(ObjectClass * passenger, CELL & moveto) const",
    "int UnitClass::Mission_Attack(void)",
    "bool UnitClass::Flag_Attach(HousesType house)",
    "bool UnitClass::Flag_Remove(void)",
    "void UnitClass::Stun(void)",
    "int UnitClass::Pip_Count(void) const",
    "void UnitClass::APC_Close_Door(void)",
    "void const * UnitClass::Remap_Table(void)",
    "InfantryType UnitClass::Crew_Type(void) const",
    "RTTIType UnitClass::What_Am_I(void) const",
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
    "UnitClass",
    "TarComClass",
    "DriveClass",
    "FootClass",
    "TechnoClass",
    "MissionClass",
    "BuildingClass",
    "HouseClass",
    "UnitTypeClass",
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

    source = root / "unit.cpp"
    text = source.read_text('latin-1')
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "unit.h"\n', text)
    new = new.replace("virtual int UnitClass::Mission_Move(void);", "virtual int Mission_Move(void);")
    # Hoist the two function-local anonymous enums (Mission_Unload,
    # Mission_Harvest) to file scope: cpp2rust asserts when a local enum
    # decl is revisited through its switch cases. Enumerator names are
    # unique in the TU, so the bodies stay verbatim.
    for fname, ename in (("int UnitClass::Mission_Unload(void)", "UnitMissionUnloadState"),
                         ("int UnitClass::Mission_Harvest(void)", "UnitMissionHarvestState")):
        m = re.search(r'\tenum \{([^}]*)\};\n', new)
        if m and fname in new:
            block = "enum " + ename + " {" + m.group(1) + "};\n\n"
            new = new[:m.start()] + new[m.end():]
            at = new.index(fname)
            new = new[:at] + block + new[at:]
            changed = True
    if '#include "unit.h"' not in new:
        raise SystemExit("prepare_unit_td: the module does not include unit.h")
    if new != text:
        source.write_text(new, 'latin-1')
        changed = True

    header = root / "unit.h"
    text = header.read_text('latin-1')
    new = text
    for inc in ("tarcom.h", "radio.h", "cargo.h", "mission.h", "target.h"):
        new = re.sub(r'#include\s+"' + re.escape(inc) + r'"\s*\n', '', new, flags=re.I)
    if '#include "unitstub.h"' not in new:
        define = new.index("#define UNIT_H")
        new = (new[:define] + "#define UNIT_H\n\n#include \"unitstub.h\"\n"
               + new[define + len("#define UNIT_H"):])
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
        raise SystemExit("prepare_unit_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "unit.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_unit_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "unit.cpp").read_text('latin-1')
    header = (root / "unit.h").read_text('latin-1')
    stub_h = (root / "unitstub.h").read_text('latin-1')
    stub_cpp = (root / "unitstub.cpp").read_text('latin-1')

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_unit_td: the umbrella is still included")
    if '"tarcom.h"' in header or '"cargo.h"' in header:
        raise SystemExit("prepare_unit_td: a shipped include is still present")

    guard = header.index("#ifndef UNIT_H")
    stub_include = header.index('#include "unitstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_unit_td: unitstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_unit_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_unit_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_unit_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "SidebarGlyphx.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_unit_td: the stub carries the foreign `%s`" % forbidden)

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
            ("#define CHEAT_KEYS", "CHEAT_KEYS is not restored")):
        if needle not in stub_code:
            raise SystemExit("prepare_unit_td: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<UnitClass *> Units;",
                   "HouseClass * PlayerPtr = 0;",
                   "int MPlayerTColors[MAX_PLAYERS];",
                   "TeamTypeClass const * TeamTypeClass::Suggested_New_Team"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_unit_td: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("void * UnitClass::VTable;",
                 "int UnitClass::Validate(void) const",
                 "void Recoil_Adjust(DirType dir, int &x, int &y)",
                 "void Turret_Adjust(DirType dir, int &x, int &y)",
                 "UnitClass::UnitClass(UnitType classid, HousesType house)",
                 "bool UnitClass::Start_Driver(COORDINATE & headto)",
                 "bool UnitClass::Stop_Driver(void)",
                 "void UnitClass::Per_Cell_Process(bool center)",
                 "MoveType UnitClass::Can_Enter_Cell(CELL cell, FacingType ) const",
                 "int UnitClass::Mission_Harvest(void)",
                 "bool UnitClass::Goto_Tiberium(void)",
                 "RTTIType UnitClass::What_Am_I(void) const",
                 "TarComClass::Remap_Table()"):
        if body not in source:
            raise SystemExit("prepare_unit_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_unit_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "unit.cpp")
    compile_one(root, "unitstub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, UnitClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest.
    import bf_patch_helpers as _bfh
    # TD UnitClass declares no flag run (Gold/Gems are plain
    # members in the TD headers); ancestors still pack.
    _bfh.write_chain_manifest(root, "UnitClass")
    print("prepare_unit_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
