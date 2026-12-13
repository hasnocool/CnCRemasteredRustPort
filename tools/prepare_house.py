#!/usr/bin/env python3
"""Normalise the ``house`` extraction for cpp2rust.

`REDALERT/HOUSE.CPP` (8232 lines, 3980 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the whole
object model, plus `vortex.h` and `SidebarGlyphx.h`. `HOUSE.H` includes
`type.h`, `region.h`, `vector.h` and `Credits.h`. This script:

  * routes `function.h` at `house.h` in `house.cpp` and drops the
    `vortex.h` / `SidebarGlyphx.h` includes (the stub carries both: the
    `ChronalVortexClass` recorder and the glyphx functions);
  * prefixes `template<>` to the four `TFixedIHeapClass<BuildChoiceClass>`
    member definitions the shipped unit spells MSVC-style (clang rejects
    the concrete-instantiation definition without it);
  * drops the four shipped includes from `house.h` and inserts
    `housestub.h` after the guard (the stub restores the shipped defines
    `CHEAT_KEYS`, `FIXIT_ANTS`, `FIXIT_CSII`, `FIXIT_CARRIER` and
    de-virtualises the foreign object model as recorders);
  * asserts the extraction is verbatim against the pristine shipped files
    modulo exactly those routing edits, both translation units compile to
    0 errors, the closure names are still reached in the preprocessed
    unit, and the pinned shipped values hold.

Usage: prepare_house.py [extracted-dir]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "house"
PRISTINE = ROOT / "CnC_Remastered_Collection" / "REDALERT"

MEMBERS = (
    "HouseClass::operator HousesType(void) const",
    "HouseClass * HouseClass::As_Pointer(HousesType house)",
    "void HouseClass::One_Time(void)",
    "DiffType HouseClass::Assign_Handicap(DiffType handicap)",
    "HouseClass::HouseClass(HousesType house)",
    "HouseClass::~HouseClass (void)",
    "bool HouseClass::Can_Build(ObjectTypeClass const * type, HousesType house) const",
    "void HouseClass::Init(void)",
    "void HouseClass::AI(void)",
    "cnc_long HouseClass::Available_Money(void) const",
    "void HouseClass::Spend_Money(unsigned money)",
    "int HouseClass::Adjust_Capacity(int adjust, bool inanger)",
    "bool HouseClass::Is_Ally(HousesType house) const",
    "void HouseClass::Make_Ally(HousesType house)",
    "ProdFailType HouseClass::Begin_Production(RTTIType type, int id)",
    "ProdFailType HouseClass::Suspend_Production(RTTIType type)",
    "ProdFailType HouseClass::Abandon_Production(RTTIType type)",
    "bool HouseClass::Place_Object(RTTIType type, CELL cell)",
    "TechnoTypeClass const * HouseClass::Suggest_New_Object(RTTIType objecttype, bool kennel) const",
    "void HouseClass::Init_Data(PlayerColorType color, HousesType house, int credits)",
    "fixed HouseClass::Power_Fraction(void) const",
    "void HouseClass::Init_Unit_Trackers(void)",
    "void HouseClass::Free_Unit_Trackers(void)",
    "void HouseClass::Recalc_Attributes(void)",
    "bool HouseClass::Is_Allowed_To_Ally(HousesType house) const",
    "unsigned HouseClass::Get_Ally_Flags()",
    "TFixedIHeapClass<HouseClass::BuildChoiceClass> HouseClass::BuildChoice;",
)

STUB_NAMES = (
    "class TechnoClass",
    "class BuildingClass",
    "class UnitClass",
    "class InfantryClass",
    "class AircraftClass",
    "class VesselClass",
    "class FootClass",
    "class ObjectClass",
    "class TeamClass",
    "class TeamTypeClass",
    "class FactoryClass",
    "class CellClass",
    "class MapClass",
    "class SidebarClass",
    "class TriggerClass",
    "class AnimClass",
    "class BulletClass",
    "class HouseTypeClass",
    "class BuildingTypeClass",
    "class UnitTypeClass",
    "class InfantryTypeClass",
    "class AircraftTypeClass",
    "class VesselTypeClass",
    "class TechnoTypeClass",
    "class UnitTrackerClass",
    "class SuperClass",
    "class CreditClass",
    "class RegionClass",
    "class FileClass",
    "class CCINIClass",
    "class DynamicVectorClass",
    "class TFixedIHeapClass",
    "class CDTimerClass",
    "class ChronalVortexClass",
    "class fixed",
    "class CCPtr",
    "Sidebar_Glyphx_Add",
    "WWGetPrivateProfileInt",
)

CLOSURE_NAMES = (
    "HouseClass",
    "BuildingClass",
    "TechnoClass",
    "MapClass",
    "SidebarClass",
    "TeamTypeClass",
    "FactoryClass",
    "UnitTrackerClass",
    "SuperClass",
    "Sidebar_Glyphx_Add",
    "PlayerPtr",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route_cpp(text: str) -> str:
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "house.h"\n', text)
    new = re.sub(r'#include\s+"vortex\.h"\s*\n', '', new, flags=re.I)
    new = re.sub(r'#include\s+"SidebarGlyphx\.h"\s*\n', '', new)
    for ret, meth in (("int", "Save(Pipe &) const"), ("int", "Load(Straw &)"),
                      ("void", "Code_Pointers(void)"), ("void", "Decode_Pointers(void)")):
        pat = "%s TFixedIHeapClass<HouseClass::BuildChoiceClass>::%s" % (ret, meth)
        if pat in new and ("template<> " + pat) not in new:
            new = new.replace(pat, "template<> " + pat, 1)
    return new


def route_h(text: str) -> str:
    new = text
    for inc in ("type.h", "region.h", "vector.h", "Credits.h"):
        new = re.sub(r'#include\s+"' + re.escape(inc) + r'"\s*\n', '', new, flags=re.I)
    if '#include "housestub.h"' not in new:
        define = new.index("#define HOUSE_H")
        new = (new[:define] + "#define HOUSE_H\n\n#include \"housestub.h\"\n"
               + new[define + len("#define HOUSE_H"):])
    return new


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub after the guard."""
    changed = False

    source = root / "house.cpp"
    text = source.read_text()
    new = route_cpp(text)
    if '#include "house.h"' not in new:
        raise SystemExit("prepare_house: the module does not include house.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "house.h"
    text = header.read_text()
    new = route_h(text)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def assert_verbatim(root: Path) -> None:
    from cnc_long import pin_long
    pristine_cpp = (PRISTINE / "HOUSE.CPP").read_text()
    pristine_h = (PRISTINE / "HOUSE.H").read_text()
    if pin_long(route_cpp(pristine_cpp)) != (root / "house.cpp").read_text():
        raise SystemExit("prepare_house: house.cpp is not verbatim modulo routing")
    if pin_long(route_h(pristine_h)) != (root / "house.h").read_text():
        raise SystemExit("prepare_house: house.h is not verbatim modulo routing")


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(ROOT / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_house: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "house.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_house: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "house.cpp").read_text()
    header = (root / "house.h").read_text()
    stub_h = (root / "housestub.h").read_text()
    stub_cpp = (root / "housestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_house: the umbrella is still included")
    if "SidebarGlyphx.h" in source or '"vortex.h"' in source:
        raise SystemExit("prepare_house: a shipped include is still present")

    guard = header.index("#ifndef HOUSE_H")
    stub_include = header.index('#include "housestub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_house: housestub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_house: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_house: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_house: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "SidebarGlyphx.h", "vortex.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_house: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H` (FIXIT_* shipped set).
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_SPAIN,", "HOUSE_SPAIN is not 0"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
            ("HOUSE_FIRST=0", "HOUSE_FIRST is not 0"),
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is not 5"),
            ("VESSEL_COUNT,", "VESSEL_COUNT is missing"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define HOUSE_MAX 21", "HOUSE_MAX is not 21"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair"),
            ("#define CHEAT_KEYS", "CHEAT_KEYS is not restored"),
            ("#define FIXIT_CSII", "FIXIT_CSII is not restored")):
        if needle not in stub_code:
            raise SystemExit("prepare_house: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "HouseClass * PlayerPtr = 0;",
                   "int MPlayerTColors[MAX_PLAYERS];",
                   "TeamTypeClass const * TeamTypeClass::Suggested_New_Team"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_house: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("return(Class->House);",
                 "BuildChoice.Set_Heap(STRUCT_COUNT);",
                 "Sidebar_Glyphx_Add(RTTI_SPECIAL, SPC_GPS, this);",
                 "cnc_long HouseClass::Available_Money(void) const",
                 "void HouseClass::Spend_Money(unsigned money)",
                 "int HouseClass::Adjust_Capacity(int adjust, bool inanger)",
                 "bool HouseClass::Is_Ally(HousesType house) const",
                 "ProdFailType HouseClass::Begin_Production(RTTIType type, int id)",
                 "TechnoTypeClass const * HouseClass::Suggest_New_Object(RTTIType objecttype, bool kennel) const",
                 "fixed HouseClass::Power_Fraction(void) const",
                 "void HouseClass::Init_Unit_Trackers(void)",
                 "void HouseClass::Free_Unit_Trackers(void)",
                 "TFixedIHeapClass<HouseClass::BuildChoiceClass> HouseClass::BuildChoice;",
                 "template<> int TFixedIHeapClass<HouseClass::BuildChoiceClass>::Save(Pipe &) const",
                 "return(fixed(Power, Drain));",
                 "fixed frac = Power_Fraction();"):
        if body not in source:
            raise SystemExit("prepare_house: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_house: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    assert_verbatim(root)
    assert_closure(root)
    compile_one(root, "house.cpp")
    compile_one(root, "housestub.cpp")
    # Whole-chain bitfield manifest (shared helper): every ok entry in
    # the module headers, HouseClass keeps `Bits`, other single-run
    # structs get Bits_<FirstField> word names. See
    # tools/bf_patch_helpers.py:write_chain_manifest. HouseClass flag
    # reads also arrive through derived pointers' House field
    # (`(*(*unit).House).IsHuman`): declared as chain_roots data.
    import bf_patch_helpers as _bfh
    _entries = _bfh.write_chain_manifest(
        root, "HouseClass",
        leaf_fields=[(n, 1) for n in (
            "IsActive", "IsHuman", "WasHuman", "IsPlayerControl",
            "IsStarted", "IsAlerted", "IsBaseBuilding", "IsDiscovered",
            "IsMaxedOut", "IsDefeated", "IsToDie", "IsToWin", "IsToLose",
            "IsCivEvacuated", "IsRecalcNeeded", "IsVisionary",
            "IsTiberiumShort", "IsSpied", "IsThieved", "DidRepair",
            "IsGPSActive", "IsBuiltSomething", "IsResigner",
            "IsGiverUpper", "IsParanoid", "IsToLook",
            "IsQueuedMovementToggle")])
    for _ent in _entries:
        if _ent["struct_name"] == "HouseClass":
            _ent["chain_roots"] = [
                {"pattern": r"\(\*\(\*\w+\)\.House\)",
                 "type": "HouseClass"},
                {"pattern": r"\(\*\(\*\w+\)\.House\)\.Ptr\)",
                 "type": "HouseClass"},
            ]
    (root / "bitfields.json").write_text(json.dumps(_entries, indent=2) + "\n")
    print("prepare_house: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
