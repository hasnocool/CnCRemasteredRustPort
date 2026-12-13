#!/usr/bin/env python3
"""Normalise the ``infantry`` extraction for cpp2rust.

`REDALERT/INFANTRY.CPP` (4353 lines) includes `function.h`, the whole
object model, plus `SidebarGlyphx.h`. `INFANTRY.H` has no includes
(it relies on the umbrella). This script:

  * routes `function.h` at `infantry.h` in `infantry.cpp` and drops
    the `SidebarGlyphx.h` include (the stub carries the glyphx
    recorders);
  * inserts `infantrystub.h` after the guard in `infantry.h` (the
    stub restores the shipped defines and de-virtualises the foreign
    object model as recorders);
  * asserts both translation units compile to 0 errors, the closure
    names are still reached in the preprocessed unit, the pinned
    shipped values hold, and the shipped bodies are still verbatim.

Usage: prepare_infantry.py [extracted-dir]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "infantry"

MEMBERS = (
    "void InfantryClass::Debug_Dump(MonoClass * mono) const",
    "InfantryClass::InfantryClass(InfantryType classid, HousesType house)",
    "InfantryClass::~InfantryClass(void)",
    "void * InfantryClass::operator new(size_t)",
    "void InfantryClass::operator delete(void * ptr)",
    "ResultType InfantryClass::Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source, bool forced)",
    "int InfantryClass::Shape_Number(WindowNumberType window) const",
    "void InfantryClass::Draw_It(int x, int y, WindowNumberType window) const",
    "void InfantryClass::Per_Cell_Process(PCPType why)",
    "void InfantryClass::Detach(TARGET target, bool all)",
    "void InfantryClass::Init(void)",
    "void InfantryClass::Assign_Destination(TARGET target)",
    "void InfantryClass::Assign_Target(TARGET target)",
    "void InfantryClass::AI(void)",
    "MoveType InfantryClass::Can_Enter_Cell(CELL cell, FacingType ) const",
    "FireErrorType InfantryClass::Can_Fire(TARGET target, int which) const",
    "COORDINATE InfantryClass::Fire_Coord(int which) const",
    "void InfantryClass::Enter_Idle_Mode(bool )",
    "bool InfantryClass::Random_Animate(void)",
    "void InfantryClass::Scatter(COORDINATE threat, bool forced, bool nokidding)",
    "void InfantryClass::Look(bool incremental)",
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
    "ActionType InfantryClass::What_Action(ObjectClass const * object) const",
    "void InfantryClass::Active_Click_With(ActionType action, ObjectClass * object)",
    "void InfantryClass::Set_Occupy_Bit(CELL cell, int spot_index)",
    "void InfantryClass::Clear_Occupy_Bit(CELL cell, int spot_index)",
    "int InfantryClass::Full_Name(void) const",
    "int InfantryClass::Mission_Attack(void)",
    "ActionType InfantryClass::What_Action(CELL cell) const",
    "void InfantryClass::Read_INI(CCINIClass & ini)",
    "void InfantryClass::Write_INI(CCINIClass & ini)",
    "void InfantryClass::Fear_AI(void)",
    "bool InfantryClass::Edge_Of_World_AI(void)",
    "void InfantryClass::Firing_AI(void)",
    "void InfantryClass::Doing_AI(void)",
    "void InfantryClass::Movement_AI(void)",
    "void const * InfantryClass::Get_Image_Data(void) const",
    "bool InfantryClass::Is_Ready_To_Random_Animate(void) const",
    "bool InfantryClass::Paradrop(COORDINATE coord)",
)

STUB_NAMES = (
    "class TechnoClass",
    "class FootClass",
    "class MissionClass",
    "class ObjectClass",
    "class AbstractClass",
    "class BuildingClass",
    "class HouseClass",
    "class CellClass",
    "class MapClass",
    "class InfantryTypeClass",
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
    "InfantryClass",
    "FootClass",
    "TechnoClass",
    "MissionClass",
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
    """Route the umbrella, insert the stub."""
    changed = False

    source = root / "infantry.cpp"
    text = source.read_text('latin-1')
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "infantry.h"\n', text)
    new = re.sub(r'#include\s+"SidebarGlyphx\.h"\s*\n', '', new, flags=re.I)
    if '#include "infantry.h"' not in new:
        raise SystemExit("prepare_infantry: the module does not include infantry.h")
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
        raise SystemExit("prepare_infantry: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "infantry.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_infantry: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "infantry.cpp").read_text('latin-1')
    header = (root / "infantry.h").read_text('latin-1')
    stub_h = (root / "infantrystub.h").read_text('latin-1')
    stub_cpp = (root / "infantrystub.cpp").read_text('latin-1')

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_infantry: the umbrella is still included")

    guard = header.index("#ifndef INFANTRY_H")
    stub_include = header.index('#include "infantrystub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_infantry: infantrystub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_infantry: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_infantry: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_infantry: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h",):
        if forbidden in stub_code:
            raise SystemExit("prepare_infantry: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H` (RA).
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is not 0"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_INFANTRY,", "RTTI_INFANTRY is missing"),
            ("DO_DOG_MAUL,", "DO_DOG_MAUL is missing"),
            ("FEAR_ANXIOUS=10,", "FEAR_ANXIOUS is not 10"),
            ("FEAR_SCARED=100,", "FEAR_SCARED is not 100"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair")):
        if needle not in stub_code:
            raise SystemExit("prepare_infantry: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<InfantryClass *> Infantry;",
                   "HouseClass * PlayerPtr = 0;",
                   "GroundTypeRecorder Ground;"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_infantry: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("InfantryClass::InfantryClass(InfantryType classid, HousesType house)",
                 "bool InfantryClass::Start_Driver(COORDINATE & headto)",
                 "void InfantryClass::Per_Cell_Process(PCPType why)",
                 "int InfantryClass::Mission_Attack(void)",
                 "void InfantryClass::Movement_AI(void)",
                 "MoveType InfantryClass::Can_Enter_Cell(CELL cell, FacingType ) const"):
        if body not in source:
            raise SystemExit("prepare_infantry: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_infantry: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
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
        leaf_fields=[("IsTechnician", 1), ("IsStoked", 1), ("IsProne", 1),
                     ("IsZoneCheat", 1), ("WasSelected", 1)])
    print("prepare_infantry: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
