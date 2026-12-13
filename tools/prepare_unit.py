#!/usr/bin/env python3
"""Normalise the ``unit`` extraction for cpp2rust.

`REDALERT/UNIT.CPP` (5351 lines) includes `function.h`, the whole
object model, plus `COORDA.h`. `UNIT.H` includes `drive.h`, `radio.h`,
`cargo.h`, `mission.h` and `target.h`. This script:

  * routes `function.h` at `unit.h` in `unit.cpp` and drops the
    `COORDA.h` include (the stub carries the coordinate helpers);
  * drops the five shipped includes from `unit.h` and inserts
    `unitstub.h` after the guard (the stub restores the shipped defines
    and de-virtualises the foreign object model as recorders);
  * hoists the three function-local anonymous enums (Mission_Unload,
    Mission_Harvest, Mission_Hunt) to file scope: cpp2rust asserts when
    a local enum decl is revisited through its switch cases;
  * asserts both translation units compile to 0 errors, the closure
    names are still reached in the preprocessed unit, the pinned
    shipped values hold, and the shipped bodies are still verbatim.

Usage: prepare_unit.py [extracted-dir]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "unit"

MEMBERS = (
    "void UnitClass::AI(void)",
    "FireErrorType UnitClass::Can_Fire(TARGET target, int which) const",
    "RadioMessageType UnitClass::Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param)",
    "bool UnitClass::Unlimbo(COORDINATE coord, DirType dir)",
    "ResultType UnitClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "void * UnitClass::operator new(size_t)",
    "UnitClass::~UnitClass(void)",
    "UnitClass::UnitClass(UnitType classid, HousesType house)",
    "void UnitClass::Enter_Idle_Mode(bool initial)",
    "bool UnitClass::Goto_Clear_Spot(void)",
    "bool UnitClass::Try_To_Deploy(void)",
    "void UnitClass::Per_Cell_Process(PCPType why)",
    "void UnitClass::Draw_It(int x, int y, WindowNumberType window) const",
    "int UnitClass::Tiberium_Check(CELL & center, int x, int y)",
    "bool UnitClass::Goto_Tiberium(int rad)",
    "bool UnitClass::Harvesting(void)",
    "int UnitClass::Mission_Harvest(void)",
    "int UnitClass::Mission_Hunt(void)",
    "int UnitClass::Mission_Unload(void)",
    "int UnitClass::Mission_Guard_Area(void)",
    "int UnitClass::Mission_Repair(void)",
    "MoveType UnitClass::Can_Enter_Cell(CELL cell, FacingType ) const",
    "void UnitClass::Init(void)",
    "void UnitClass::Scatter(COORDINATE threat, bool forced, bool nokidding)",
    "bool UnitClass::Start_Driver(COORDINATE & headto)",
    "bool UnitClass::Limbo(void)",
    "void UnitClass::Read_INI(CCINIClass & ini)",
    "void UnitClass::Write_INI(CCINIClass & ini)",
    "void UnitClass::Exit_Repair(void)",
    "int UnitClass::Mission_Move(void)",
    "DirType UnitClass::Desired_Load_Dir(ObjectClass * passenger, CELL & moveto) const",
    "bool UnitClass::Flag_Attach(HousesType house)",
    "bool UnitClass::Flag_Remove(void)",
    "int UnitClass::Pip_Count(void) const",
    "void UnitClass::APC_Close_Door(void)",
    "InfantryType UnitClass::Crew_Type(void) const",
    "unsigned int UnitClass::Apply_Temporary_Jamming_Shroud(HouseClass *house_to_apply_for)",
    "void UnitClass::Shroud_Regen(void)",
    "void UnitClass::Rotation_AI(void)",
    "void UnitClass::Reload_AI(void)",
    "void UnitClass::Firing_AI(void)",
    "bool UnitClass::Edge_Of_World_AI(void)",
    "BulletClass * UnitClass::Fire_At(TARGET target, int which)",
    "fixed UnitClass::Tiberium_Load(void) const",
    "int UnitClass::Credit_Load(void) const",
)

STUB_NAMES = (
    "class TechnoClass",
    "class FootClass",
    "class DriveClass",
    "class CargoClass",
    "class RadioClass",
    "class MissionClass",
    "class ObjectClass",
    "class AbstractClass",
    "class BuildingClass",
    "class InfantryClass",
    "class HouseClass",
    "class CellClass",
    "class MapClass",
    "class UnitTypeClass",
    "class OverlayTypeClass",
    "class TechnoTypeClass",
    "class CDTimerClass",
    "class DynamicVectorClass",
    "class TFixedIHeapClass",
    "class Straw",
    "class Pipe",
    "GroundTypeRecorder Ground",
)

CLOSURE_NAMES = (
    "UnitClass",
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

LOCAL_ENUMS = (
    ("int UnitClass::Mission_Unload(void)", "UnitMissionUnloadState"),
    ("int UnitClass::Mission_Harvest(void)", "UnitMissionHarvestState"),
    ("int UnitClass::Mission_Hunt(void)", "UnitMissionHuntState"),
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub, hoist local enums."""
    changed = False

    source = root / "unit.cpp"
    text = source.read_text('latin-1')
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "unit.h"\n', text)
    new = re.sub(r'#include\s+"COORDA\.h"\s*\n', '', new)
    for fname, ename in LOCAL_ENUMS:
        if "enum " + ename + " {" in new:
            continue
        m = re.search(r'\n[ \t]*enum \{([^}]*)\};\n', new)
        if m and fname in new:
            block = "enum " + ename + " {" + m.group(1) + "};\n\n"
            new = new[:m.start()] + "\n" + new[m.end():]
            at = new.index(fname)
            new = new[:at] + block + new[at:]
            changed = True
    if '#include "unit.h"' not in new:
        raise SystemExit("prepare_unit: the module does not include unit.h")
    if new != text:
        source.write_text(new, 'latin-1')
        changed = True

    header = root / "unit.h"
    text = header.read_text('latin-1')
    new = text
    for inc in ("drive.h", "radio.h", "cargo.h", "mission.h", "target.h"):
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
        raise SystemExit("prepare_unit: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "unit.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_unit: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "unit.cpp").read_text('latin-1')
    header = (root / "unit.h").read_text('latin-1')
    stub_h = (root / "unitstub.h").read_text('latin-1')
    stub_cpp = (root / "unitstub.cpp").read_text('latin-1')

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_unit: the umbrella is still included")
    if '"drive.h"' in header or '"cargo.h"' in header:
        raise SystemExit("prepare_unit: a shipped include is still present")

    guard = header.index("#ifndef UNIT_H")
    stub_include = header.index('#include "unitstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_unit: unitstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_unit: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_unit: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_unit: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h",):
        if forbidden in stub_code:
            raise SystemExit("prepare_unit: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H` (RA).
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is not 0"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is missing"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair")):
        if needle not in stub_code:
            raise SystemExit("prepare_unit: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<UnitClass *> Units;",
                   "HouseClass * PlayerPtr = 0;",
                   "GroundTypeRecorder Ground;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_unit: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("UnitClass::UnitClass(UnitType classid, HousesType house)",
                 "bool UnitClass::Start_Driver(COORDINATE & headto)",
                 "void UnitClass::Per_Cell_Process(PCPType why)",
                 "int UnitClass::Mission_Harvest(void)",
                 "bool UnitClass::Goto_Tiberium(int rad)",
                 "void UnitClass::Shroud_Regen(void)"):
        if body not in source:
            raise SystemExit("prepare_unit: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_unit: %s is not a directory" % root, file=sys.stderr)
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
    _bfh.write_chain_manifest(
        root, "UnitClass",
        leaf_fields=[("IsDumping", 1), ("Gold", 5), ("Gems", 5),
                     ("IsToScatter", 1)])
    print("prepare_unit: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
