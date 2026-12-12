#!/usr/bin/env python3
"""Normalise the ``bdata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/BDATA.CPP`` is 4156 own live lines: 66 static
``BuildingTypeClass`` entries, the 65-entry ``Pointers`` array, the
forty-eight-argument constructor, ``One_Time``, ``From_Name``,
``Create_And_Place``, ``Create_One_Of``, ``Init_Anim``, ``Legal_Placement``,
``Who_Can_Build_Me``, ``Init``, ``Dimensions``, ``As_Reference``,
``Occupy_List``, ``Overlap_List``, ``Width``/``Height``, ``Repair_Cost``/
``Repair_Step``, ``Bib_And_Offset``, ``Max_Pips``, ``Full_Name``, ``Raw_Cost``
and ``Cost_Of``. It includes ``function.h``, the umbrella that pulls in the
whole object model.

The closure is ``bdatastub.h``: the fifteen enumerations, the shipped text
ids, the theater suffix table, the name-token ``MixFileClass::Retrieve``, the
harvester/Orca costs ``Raw_Cost`` subtracts, the bib smudge, the
``BuildingClass``/``HouseClass``/``Buildings`` surface, ``Map``/``Special``,
``Scenario``/``Debug_Map``, ``Cell_Coord``, ``Bound``, ``Fixed_To_Cardinal``,
``_makepath``, ``sprintf`` and ``stricmp``. The base classes and the full
``BuildingTypeClass`` declaration live in ``bdata.h``.

The pre-pass is idempotent: it routes ``function.h`` at ``bdata.h``, rewrites
the three enum increments clang rejects, asserts the shipped shape, compiles
both translation units to 0 errors and pins a probe over the enumerations, the
class layout, twelve table rows, ``From_Name``, the ``One_Time``/``Init``
tokens, dimensions, repair cost/step, full name, cost, pips, bib, occupy and
overlap lists, legal placement, the factory scan and the two creation records.

Usage: prepare_bdata_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "bdata_td")

PROBE = r"""
#include "bdata.h"
#include <cstdio>

int main()
{
	std::printf("enum %d %d %d %d %d %d %d %d %d %d %d %d\n",
		(int)STRUCT_COUNT, (int)STRUCT_NONE, (int)STRUCT_FIRST,
		(int)BSIZE_COUNT, (int)BSTATE_COUNT, (int)SMUDGE_COUNT,
		(int)AIRCRAFT_COUNT, (int)UNIT_COUNT, (int)MPH_LIGHT_SPEED,
		(int)ARMOR_COUNT, (int)HOUSE_COUNT, (int)THEATER_COUNT);
	std::printf("size %d %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(TechnoTypeClass),
		(int)sizeof(BuildingTypeClass));

	int idx[] = {0, 1, 5, 10, 20, 22, 23, 30, 40, 50, 60, STRUCT_COUNT-1};
	for (unsigned i = 0; i < sizeof(idx)/sizeof(idx[0]); i++) {
		BuildingTypeClass const & b =
			BuildingTypeClass::As_Reference((StructType)idx[i]);
		std::printf("ref %d %d %s %d %d %08x %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
			idx[i], (int)b.Type, b.IniName, b.Name, (int)b.ToBuild,
			(unsigned)b.ExitPoint, (int)b.StartFace, (int)b.Capacity,
			(int)b.Power, (int)b.Drain, (int)b.Size,
			(unsigned long)b.CanEnter, (int)b.IsBibbed, (int)b.IsWall,
			(int)b.IsFactory, (int)b.IsBuildable, (int)b.IsTheater,
			(int)b.IsSturdy, (int)b.IsCaptureable);
	}

	std::printf("from %d %d %d %d\n",
		(int)BuildingTypeClass::From_Name("WEAP"),
		(int)BuildingTypeClass::From_Name("weap"),
		(int)BuildingTypeClass::From_Name("GUN"),
		(int)BuildingTypeClass::From_Name("nope"));

	BuildingTypeClass::One_Time();
	for (unsigned i = 0; i < sizeof(idx)/sizeof(idx[0]); i++) {
		BuildingTypeClass const & b =
			BuildingTypeClass::As_Reference((StructType)idx[i]);
		std::printf("tok %d %u %u %u\n", idx[i],
			(unsigned)(size_t)b.ImageData,
			(unsigned)(size_t)b.Get_Buildup_Data(),
			(unsigned)(size_t)b.Get_Cameo_Data());
	}
	BuildingTypeClass::Init(THEATER_TEMPERATE);
	for (unsigned i = 0; i < sizeof(idx)/sizeof(idx[0]); i++) {
		BuildingTypeClass const & b =
			BuildingTypeClass::As_Reference((StructType)idx[i]);
		std::printf("init %d %u %u\n", idx[i],
			(unsigned)(size_t)b.ImageData,
			(unsigned)(size_t)b.Get_Cameo_Data());
	}

	BuildingTypeClass const & w =
		BuildingTypeClass::As_Reference(STRUCT_WEAP);
	int wd, ht;
	w.Dimensions(wd, ht);
	std::printf("dim %d %d %d %d %d %d\n", wd, ht, w.Width(), w.Height(),
		w.Repair_Cost(), w.Repair_Step());
	std::printf("name %d %d %d\n", w.Full_Name(), w.Raw_Cost(), w.Cost_Of());
	std::printf("pips %d %d\n", w.Max_Pips(),
		BuildingTypeClass::As_Reference(STRUCT_REFINERY).Max_Pips());
	SmudgeType bib = SMUDGE_NONE;
	CELL cell = 0;
	std::printf("bib %d %d %d\n", (int)w.Bib_And_Offset(bib, cell),
		(int)bib, (int)cell);
	short const * occ = w.Occupy_List(false);
	short const * ov = w.Overlap_List();
	std::printf("occ %d %d %d ov %d %d\n", (int)occ[0], (int)occ[1],
		(int)occ[2], (int)ov[0], (int)ov[1]);
	std::printf("legal %d %d\n", w.Legal_Placement(0),
		w.Legal_Placement(-1));
	Buildings.Clear();
	Buildings.Add();
	std::printf("who %d\n", (int)(BuildingTypeClass::As_Reference(STRUCT_WEAP)
		.Who_Can_Build_Me(true, false, HOUSE_GOOD) != 0));
	std::printf("create %d %d %d\n",
		(int)w.Create_And_Place(1234, HOUSE_GOOD),
		(int)(w.Create_One_Of(0) != 0), (int)BdataCreateCalls);
	std::printf("rec %d %d %d %d %d %d\n",
		BdataCreateType[0], BdataCreateHouse[0],
		BdataCreateType[1], BdataCreateHouse[1],
		BdataCreateType[2], BdataCreateHouse[2]);
	std::printf("unlimbo %d %u %d\n", BdataUnlimboType[0],
		BdataUnlimboCoord[0], BdataUnlimboDir[0]);
	return 0;
}
"""

EXPECTED = (
    # `DEFINES.H`: the shipped enumerator bounds.
    "enum 65 -1 0 9 6 15 5 22 255 5 10 4",
    # Native x86-64 layout of `TYPE.H:232-856`.
    "size 16 40 96 232",
    # `BDATA.CPP:169-3854`, the table in `Pointers` order.
    "ref 0 0 WEAP 171 4 01a000ea 0 0 0 30 6 0 1 0 1 1 0 0 1",
    "ref 1 1 GTWR 111 0 00000000 0 0 0 10 0 0 0 0 0 1 0 0 0",
    "ref 5 5 GUN 155 0 00000000 208 0 0 20 0 0 0 0 0 1 0 0 0",
    "ref 10 10 SAM 90 0 00000000 0 0 0 20 1 0 0 0 0 1 0 0 0",
    "ref 20 20 TMPL 176 0 00000000 0 0 0 150 6 0 1 0 0 1 0 0 0",
    "ref 22 22 MISS 154 0 00000000 0 0 0 0 5 0 1 0 0 0 0 0 1",
    "ref 23 23 V01 118 0 00000000 0 0 0 0 3 0 0 0 0 0 1 0 0",
    "ref 30 30 V08 125 0 00000000 0 0 0 0 0 0 0 0 0 0 1 0 0",
    "ref 40 40 V18 135 0 00000000 0 0 0 0 0 0 0 0 0 0 1 0 0",
    "ref 50 50 V28 144 0 00000000 0 0 0 0 0 0 0 0 0 0 1 0 0",
    "ref 60 60 SBAG 166 0 00000000 0 0 0 0 0 0 0 1 0 1 0 1 0",
    "ref 64 64 WOOD 170 0 00000000 0 0 0 0 0 0 0 1 0 1 0 1 0",
    # `From_Name`: the shipped `stricmp` is case-insensitive.
    "from 0 0 5 -1",
    # `One_Time`'s cameo/buildup/image tokens (`_makepath` + name token).
    "tok 0 3652387571 2426257973 1915338609",
    "tok 1 3727082821 2363777731 1871967851",
    "tok 5 2487502831 2262947993 1458513741",
    "tok 10 383706047 598247265 129750517",
    "tok 20 277974257 503500527 1427920447",
    "tok 22 407182203 841828165 0",
    "tok 23 910966665 1151203943 0",
    "tok 30 3982733947 3562950213 0",
    "tok 40 3381145579 4241740077 0",
    "tok 50 2811056461 939205099 0",
    "tok 60 359719455 1794590785 3123149141",
    "tok 64 3144897187 243498981 3456395553",
    # `Init(THEATER_TEMPERATE)` rewrites the theater-specific image/cameo.
    "init 0 3652387571 2421698861",
    "init 1 3727082821 4095058577",
    "init 5 2487502831 3391205759",
    "init 10 383706047 4080628665",
    "init 20 277974257 2761223167",
    "init 22 407182203 3354938651",
    "init 23 651215557 2105648391",
    "init 30 2617825761 1166248475",
    "init 40 2632866131 2466727029",
    "init 50 890052479 843941865",
    "init 60 359719455 972482585",
    "init 64 3144897187 936640349",
    # The shipped `WEAP` geometry and costs.
    "dim 58 58 3 3 5 5",
    "name 171 2000 2000",
    "pips 0 10",
    "bib 1 13 128",
    "occ 64 65 66 ov 0 1",
    "legal 1 0",
    "who 1",
    "create 1 1 2",
    "rec 0 0 0 2 0 0",
    "unlimbo 0 310383488 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "StructType", "STRUCT_NONE", "STRUCT_WEAP", "STRUCT_CONST",
    "STRUCT_REFINERY", "STRUCT_SANDBAG_WALL", "STRUCT_WOOD_WALL",
    "STRUCT_COUNT", "STRUCT_FIRST",
    "BSizeType", "BSIZE_NONE", "BSIZE_11", "BSIZE_32", "BSIZE_55",
    "BSIZE_COUNT", "BStateType", "BSTATE_NONE", "BSTATE_CONSTRUCTION",
    "BSTATE_IDLE", "BSTATE_ACTIVE", "BSTATE_FULL", "BSTATE_AUX1",
    "BSTATE_AUX2", "BSTATE_COUNT", "RTTIType", "RTTI_NONE",
    "RTTI_BUILDINGTYPE", "RTTI_UNITTYPE", "RTTI_AIRCRAFTTYPE",
    "DirType", "DIR_N", "MPHType", "MPH_IMMOBILE", "MPH_FAST",
    "MPH_LIGHT_SPEED", "WeaponType", "WEAPON_NONE", "WEAPON_COUNT",
    "ArmorType", "ARMOR_NONE", "ARMOR_WOOD", "ARMOR_STEEL", "ARMOR_COUNT",
    "HousesType", "HOUSE_NONE", "HOUSE_GOOD", "HOUSE_NEUTRAL",
    "HOUSE_COUNT", "TheaterType", "THEATER_NONE", "THEATER_DESERT",
    "THEATER_TEMPERATE", "THEATER_COUNT", "SmudgeType", "SMUDGE_NONE",
    "SMUDGE_BIB1", "SMUDGE_BIB2", "SMUDGE_BIB3", "SMUDGE_COUNT",
    "AircraftType", "AIRCRAFT_ORCA", "AIRCRAFT_COUNT", "UnitType",
    "UNIT_HARVESTER", "UNIT_COUNT", "MissionType", "MISSION_NONE",
    "MISSION_DECONSTRUCTION",
    "TheaterDataType", "Theaters", "LastTheater",
    "MixFileClass", "Retrieve", "Get_Resolution_Factor",
    "Get_Build_Frame_Count", "Cell_Coord", "Bound", "Fixed_To_Cardinal",
    "_makepath", "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH", "stricmp",
    "WeaponTypeClass", "UnitTypeClass", "AircraftTypeClass",
    "SmudgeTypeClass", "HouseTypeClass", "HouseClass", "BuildingClass",
    "BuildingHeap", "Buildings", "SpecialClass", "Special", "CellClass",
    "MapClass", "Map", "Scenario", "Debug_Map", "ObjectClass",
    "AbstractTypeClass", "ObjectTypeClass", "TechnoTypeClass",
    "BuildingTypeClass", "IniName", "Name", "ImageData", "RadarIcon",
    "As_Reference", "From_Name", "One_Time", "Init", "Occupy_List",
    "Overlap_List", "Create_And_Place", "Create_One_Of", "Who_Can_Build_Me",
    "Legal_Placement", "Bib_And_Offset", "Repair_Cost", "Repair_Step",
    "Max_Pips", "Full_Name", "Raw_Cost", "Cost_Of", "Pointers",
    "MAP_CELL_W", "REFRESH_EOL", "ICON_PIXEL_W", "ICON_PIXEL_H",
)

FORBIDDEN = ("function.h", "TechnoClass", "FootClass", "RadioClass",
             "UnitClass", "AircraftClass", "SmudgeClass", "WindowNumberType",
             "CC_Draw_Shape")


def fail(message: str) -> None:
    raise SystemExit("prepare_bdata_td: " + message)


def route(text: str) -> str:
    return re.sub(r'#include\s+"function\.h"', '#include "bdata.h"', text)


def increments(text: str) -> str:
    text = text.replace(
        "for (StructType sindex = STRUCT_FIRST; sindex < STRUCT_COUNT; "
        "sindex++) {",
        "for (StructType sindex = STRUCT_FIRST; sindex < STRUCT_COUNT; "
        "sindex = (StructType)(sindex + 1)) {")
    return text.replace(
        "for (StructType classid = STRUCT_FIRST; classid < STRUCT_COUNT; "
        "classid++) {",
        "for (StructType classid = STRUCT_FIRST; classid < STRUCT_COUNT; "
        "classid = (StructType)(classid + 1)) {")


def assert_text(root: Path) -> None:
    cpp = (root / "bdata.cpp").read_text()
    header = (root / "bdata.h").read_text()
    stub = (root / "bdatastub.h").read_text()
    stub_cpp = (root / "bdatastub.cpp").read_text()

    if cpp.count('#include "bdata.h"') != 1:
        fail("bdata.cpp does not include the routed bdata.h")
    if "function.h" in cpp:
        fail("bdata.cpp still includes function.h")
    if cpp.count("static BuildingTypeClass const") != 66:
        fail("the shipped table is not 66 static entries")
    if ("BuildingTypeClass const * const BuildingTypeClass::Pointers"
            "[STRUCT_COUNT]") not in cpp:
        fail("the shipped Pointers array is missing")
    for member in ("BuildingTypeClass::BuildingTypeClass",
                   "BuildingTypeClass::One_Time",
                   "BuildingTypeClass::From_Name",
                   "BuildingTypeClass::Create_And_Place",
                   "BuildingTypeClass::Create_One_Of",
                   "BuildingTypeClass::Init_Anim",
                   "BuildingTypeClass::Legal_Placement",
                   "BuildingTypeClass::Who_Can_Build_Me",
                   "BuildingTypeClass::Init",
                   "BuildingTypeClass::Dimensions",
                   "BuildingTypeClass::As_Reference",
                   "BuildingTypeClass::Occupy_List",
                   "BuildingTypeClass::Overlap_List",
                   "BuildingTypeClass::Width",
                   "BuildingTypeClass::Height",
                   "BuildingTypeClass::Repair_Cost",
                   "BuildingTypeClass::Repair_Step",
                   "BuildingTypeClass::Bib_And_Offset",
                   "BuildingTypeClass::Max_Pips",
                   "BuildingTypeClass::Full_Name",
                   "BuildingTypeClass::Raw_Cost",
                   "BuildingTypeClass::Cost_Of"):
        if member not in cpp:
            fail("the unit lost %s" % member)
    if cpp.count("for (StructType sindex = STRUCT_FIRST; sindex < "
                 "STRUCT_COUNT; sindex = (StructType)(sindex + 1)) {") != 2:
        fail("the two One_Time/Init enum loops are not rewritten")
    if cpp.count("for (StructType classid = STRUCT_FIRST; classid < "
                 "STRUCT_COUNT; classid = (StructType)(classid + 1)) {") != 1:
        fail("the From_Name enum loop is not rewritten")

    guard = "#ifndef BDATA_TD_H\n#define BDATA_TD_H\n\n#include \"bdatastub.h\"\n"
    if guard not in header:
        fail("bdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TechnoTypeClass : public ObjectTypeClass",
                   "class BuildingTypeClass : public TechnoTypeClass",
                   "static BuildingTypeClass const * const Pointers[STRUCT_COUNT]"):
        if needle not in header:
            fail("bdata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef BDataSTUB_H",
                   "STRUCT_WEAP",
                   "STRUCT_COUNT",
                   "typedef enum BSizeType",
                   "typedef enum BStateType",
                   "typedef enum MissionType",
                   "class MixFileClass",
                   "Get_Build_Frame_Count",
                   "Cell_Coord",
                   "Fixed_To_Cardinal",
                   "#define _MAX_FNAME 256",
                   "2166136261U",
                   "16777619U",
                   "class BuildingClass",
                   "class ObjectClass",
                   "class HouseClass",
                   "class MapClass"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TheaterDataType const Theaters[THEATER_COUNT]",
                   '{"TEMPERATE","TEMPERAT","TEM"}',
                   "UnitTypeClass const & UnitTypeClass::As_Reference",
                   "AircraftTypeClass const & AircraftTypeClass::As_Reference",
                   "SmudgeTypeClass const & SmudgeTypeClass::As_Reference",
                   "BuildingHeap Buildings",
                   "int BdataCreateCalls",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("bdatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("bdata.cpp", "bdatastub.cpp"):
        command = list(CLANG) + ["-I" + str(root), "-c", unit,
                                 "-o", str(root / (unit + ".o"))]
        result = subprocess.run(command, cwd=root, capture_output=True,
                                text=True)
        if result.returncode != 0:
            fail("%s does not compile:\n%s" % (unit, result.stderr))
        (root / (unit + ".o")).unlink(missing_ok=True)


def probe(root: Path) -> None:
    with __import__("tempfile").TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + [
            "-I" + str(root), str(source),
            str(root / "bdata.cpp"), str(root / "bdatastub.cpp"),
            "-o", str(binary),
        ]
        result = subprocess.run(command, capture_output=True, text=True)
        if result.returncode != 0:
            fail("the probe does not compile:\n" + result.stderr)
        run = subprocess.run([str(binary)], capture_output=True, text=True)
        if run.returncode != 0:
            fail("the probe exited %d" % run.returncode)
        lines = run.stdout.splitlines()
        if tuple(lines) != EXPECTED:
            for got, want in zip(lines, EXPECTED):
                if got != want:
                    fail("the probe line is %r, expected %r" % (got, want))
            fail("the probe emitted %d lines, expected %d"
                 % (len(lines), len(EXPECTED)))


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not (root / "bdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)
    # Pin-aware: regen pins after prepare, so pin here too (idempotent)
    # or the probe sizes above would flip between first/second regen.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    cpp = root / "bdata.cpp"
    text = cpp.read_text()
    cpp.write_text(increments(route(text)))

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_bdata_td: function.h routed at bdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
