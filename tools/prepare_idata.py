#!/usr/bin/env python3
"""Normalise the ``idata`` extraction for cpp2rust and pin its closure.

``REDALERT/IDATA.CPP`` is the Red Alert infantry-type table. Measured: 1046
own live lines, class set ``['CCFileClass', 'CCINIClass', 'HouseClass',
'InfantryClass', 'InfantryTypeClass', 'ObjectClass', 'TechnoTypeClass']``. The
unit includes ``function.h`` and ``type.h``, the umbrella that pulls in the
whole object model, so the extraction routes both at ``idata.h`` and supplies
the reached collaborators in ``idatastub.h`` / ``idatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` / ``TechnoTypeClass`` -- the
  flattened bases (``TYPE.H:44-107`` / ``:180-267`` / ``:318-620``) with the
  shipped constructor bodies (``TECHNO.CPP:6332-6400`` over
  ``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``) in ``idata.h``;
* ``RTTIType`` / ``ArmorType`` / ``RemapType`` / ``MZoneType`` / ``SpeedType``
  / ``MissionType`` / ``DirType`` / ``AnimType`` / ``HousesType`` /
  ``InfantryType`` / ``DoType`` / ``DoInfoStruct`` / ``PipEnum`` -- the shipped
  enumerations;
* ``TFixedIHeapClass<InfantryTypeClass>`` -- the bounded heap ``Init_Heap``
  copies the twenty-four records onto (``HEAP.H:171-193``);
* ``MFCD::Retrieve`` -- flattened to the deterministic name token (FNV-1a,
  forced odd) both halves compute;
* ``InfantryClass`` / ``ObjectClass`` / ``HouseClass`` / ``HouseTypeClass`` --
  the object the creation routines build, recorded in ``idatastub.cpp``;
* ``CCINIClass`` / ``Map`` / ``CellClass`` -- the INI reader and the cell
  lookup ``Read_INI`` and ``Create_And_Place`` use;
* ``Cell_Coord`` / ``_makepath`` / ``stricmp`` -- the shipped helpers.

The extraction compiles with ``-DWIN32`` so ``Dimensions`` takes the shipped
``14`` by ``20`` branch, and ``-DNDEBUG`` so ``One_Time`` takes the shipped
``MFCD::Retrieve`` branch.

What the pre-pass does, idempotently:

1. asserts the routing, the twenty-four live entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the four classes, the heap fill, every table entry,
   ``From_Name``, ``One_Time``'s tokens, ``Dimensions``, ``Full_Name``,
   ``Occupy_List``, the two creation records and the four INI overrides.

Usage: prepare_idata.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "idata")

PROBE = r"""
#include "idata.h"
#include <cstdio>
int main()
{
	std::printf("size %d %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(TechnoTypeClass),
		(int)sizeof(InfantryTypeClass));
	std::printf("enum %d %d %d %d %d %d %d %d\n", (int)INFANTRY_NONE,
		(int)INFANTRY_E1, (int)INFANTRY_DOG, (int)INFANTRY_CHAN,
		(int)INFANTRY_COUNT, (int)RTTI_INFANTRYTYPE, (int)SPEED_FOOT,
		(int)REMAP_NORMAL);
	std::printf("enum2 %d %d %d %d %d %d %d\n", (int)PIP_FULL,
		(int)PIP_ENGINEER, (int)PIP_CIVILIAN, (int)PIP_COMMANDO,
		(int)DO_COUNT, (int)HOUSE_USSR, (int)HOUSE_GOOD);
	InfantryTypeClass::Init_Heap();
	std::printf("heap %d %d\n", InfantryTypes.Count(), INFANTRY_HEAP_CAPACITY);
	for (int i = 0; i < INFANTRY_COUNT; i++) {
		InfantryTypeClass const & u =
			InfantryTypeClass::As_Reference((InfantryType)i);
		std::printf("ref %d type %d name %s full %d rtti %d id %d vert %d prim %d fem %d crawl %d civ %d remapov %d nominal %d theater %d pip %d fire %d prone %d ov %d ctl %d vctl %d | flags crush%d stl%d sel%d leg%d ins%d imm%d sent%d foot%d lead%d scan%d tur%d rep%d crew%d remap%d cloak%d heal%d exp%d\n",
			i, (int)u.Type, u.IniName, u.FullName, (int)u.RTTI, u.ID,
			u.VerticalOffset, u.PrimaryOffset, (int)u.IsFemale,
			(int)u.IsCrawling, (int)u.IsCivilian, (int)u.IsRemapOverride,
			(int)u.IsNominal, (int)u.IsTheater, (int)u.Pip,
			(int)u.FireLaunch, (int)u.ProneLaunch, u.OverrideRemap != 0,
			u.DoControls != 0, u.DoControlsVirtual != 0,
			(int)u.IsCrushable, (int)u.IsStealthy, (int)u.IsSelectable,
			(int)u.IsLegalTarget, (int)u.IsInsignificant, (int)u.IsImmune,
			(int)u.IsSentient, (int)u.IsFootprint, (int)u.IsLeader,
			(int)u.IsScanner, (int)u.IsTurretEquipped, (int)u.IsRepairable,
			(int)u.IsCrew, (int)u.IsRemappable, (int)u.IsCloakable,
			(int)u.IsSelfHealing, (int)u.IsExploding);
	}
	std::printf("fromname %d %d %d %d %d\n",
		(int)InfantryTypeClass::From_Name("e1"),
		(int)InfantryTypeClass::From_Name("DOG"),
		(int)InfantryTypeClass::From_Name("nope"),
		(int)InfantryTypeClass::From_Name("C10"),
		(int)InfantryTypeClass::From_Name(0));
	InfantryTypeClass::One_Time();
	for (int i = 0; i < INFANTRY_COUNT; i++) {
		InfantryTypeClass const & u =
			InfantryTypeClass::As_Reference((InfantryType)i);
		std::printf("token %d %u %u\n", i,
			(unsigned)(size_t)u.ImageData, (unsigned)(size_t)u.CameoData);
	}
	for (int i = 0; i < INFANTRY_COUNT; i++) {
		int w = 0, h = 0;
		InfantryTypeClass const & u =
			InfantryTypeClass::As_Reference((InfantryType)i);
		u.Dimensions(w, h);
		std::printf("dims %d %d %d fullname %d\n", i, w, h, u.Full_Name());
	}
	{
		short const * l =
			InfantryTypeClass::As_Reference(INFANTRY_E1).Occupy_List();
		std::printf("occ %d %d\n", (int)l[0], (int)l[1]);
	}
	HouseTypeClass htc;
	htc.House = HOUSE_USSR;
	HouseClass hc;
	hc.Class = &htc;
	ObjectClass * one =
		InfantryTypeClass::As_Reference(INFANTRY_E1).Create_One_Of(&hc);
	std::printf("one %d %d %d\n", one != 0, IdataCreateType[0],
		IdataCreateHouse[0]);
	bool placed = InfantryTypeClass::As_Reference(INFANTRY_DOG).Create_And_Place((CELL)0x0081, HOUSE_GOOD);
	std::printf("place %d %d %d %d %u %d\n", placed, IdataCreateType[1],
		IdataCreateHouse[1], IdataUnlimboType[0], IdataUnlimboCoord[0],
		IdataUnlimboDir[0]);
	CCINIClass ini;
	IdataIniCalls = 0;
	bool read = InfantryTypeClass::As_Reference(INFANTRY_DOG).Read_INI(ini);
	std::printf("ini %d %d %s %s %d\n", read, IdataIniCalls,
		IdataIniSection[0], IdataIniEntry[0], IdataIniDefault[0]);
	for (int i = 1; i < 4; i++) {
		std::printf("ini%d %s %d\n", i, IdataIniEntry[i], IdataIniDefault[i]);
	}
	return 0;
}
"""

EXPECTED = (
    'size 36 320 432 464',
    'enum -1 0 10 23 24 14 0 1',
    'enum2 1 5 6 7 21 2 8',
    'heap 24 32',
    'ref 0 type 0 name E1 full 72 rtti 14 id 0 vert 53 prim 16 fem 0 crawl 1 civ 0 remapov 0 nominal 0 theater 0 pip 1 fire 2 prone 2 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 1 type 1 name E2 full 73 rtti 14 id 1 vert 53 prim 16 fem 0 crawl 1 civ 0 remapov 0 nominal 0 theater 0 pip 1 fire 14 prone 6 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 2 type 2 name E3 full 74 rtti 14 id 2 vert 53 prim 16 fem 0 crawl 1 civ 0 remapov 0 nominal 0 theater 0 pip 1 fire 3 prone 3 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 3 type 3 name E4 full 75 rtti 14 id 3 vert 53 prim 16 fem 0 crawl 1 civ 0 remapov 0 nominal 0 theater 0 pip 1 fire 2 prone 0 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 4 type 4 name E6 full 288 rtti 14 id 4 vert 53 prim 16 fem 0 crawl 0 civ 0 remapov 0 nominal 0 theater 0 pip 5 fire 3 prone 3 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 5 type 5 name E7 full 407 rtti 14 id 5 vert 53 prim 16 fem 0 crawl 1 civ 0 remapov 0 nominal 0 theater 0 pip 7 fire 2 prone 2 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 6 type 6 name SPY full 289 rtti 14 id 6 vert 53 prim 16 fem 0 crawl 0 civ 0 remapov 0 nominal 0 theater 0 pip 5 fire 3 prone 3 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 7 type 7 name THF full 363 rtti 14 id 7 vert 53 prim 16 fem 0 crawl 0 civ 0 remapov 0 nominal 0 theater 0 pip 5 fire 3 prone 3 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 8 type 8 name MEDI full 404 rtti 14 id 8 vert 53 prim 16 fem 0 crawl 1 civ 0 remapov 0 nominal 0 theater 0 pip 5 fire 25 prone 25 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 9 type 9 name GNRL full 406 rtti 14 id 9 vert 53 prim 16 fem 0 crawl 1 civ 0 remapov 0 nominal 0 theater 0 pip 5 fire 2 prone 2 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 10 type 10 name DOG full 416 rtti 14 id 10 vert 21 prim 16 fem 0 crawl 0 civ 0 remapov 0 nominal 0 theater 0 pip 1 fire 1 prone 1 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 11 type 11 name C1 full 161 rtti 14 id 11 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 0 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 12 type 12 name C2 full 162 rtti 14 id 12 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 13 type 13 name C3 full 163 rtti 14 id 13 vert 53 prim 16 fem 1 crawl 0 civ 1 remapov 0 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 14 type 14 name C4 full 164 rtti 14 id 14 vert 53 prim 16 fem 1 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 15 type 15 name C5 full 165 rtti 14 id 15 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 16 type 16 name C6 full 166 rtti 14 id 16 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 17 type 17 name C7 full 167 rtti 14 id 17 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 18 type 18 name C8 full 168 rtti 14 id 18 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 19 type 19 name C9 full 169 rtti 14 id 19 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 6 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 20 type 20 name C10 full 300 rtti 14 id 20 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 1 nominal 1 theater 0 pip 5 fire 2 prone 0 ov 1 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 21 type 21 name EINSTEIN full 170 rtti 14 id 21 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 0 nominal 1 theater 0 pip 5 fire 0 prone 0 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 22 type 22 name DELPHI full 308 rtti 14 id 22 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 0 nominal 1 theater 0 pip 5 fire 2 prone 0 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'ref 23 type 23 name CHAN full 323 rtti 14 id 23 vert 53 prim 16 fem 0 crawl 0 civ 1 remapov 0 nominal 1 theater 0 pip 5 fire 2 prone 0 ov 0 ctl 1 vctl 1 | flags crush1 stl1 sel1 leg1 ins0 imm0 sent1 foot1 lead0 scan1 tur0 rep0 crew0 remap1 cloak0 heal0 exp0',
    'fromname 0 10 -1 20 -1',
    'token 0 3661716597 416450293',
    'token 1 1441591137 926650037',
    'token 2 3141705899 3778098663',
    'token 3 3550428895 1781664631',
    'token 4 4244359989 4064382393',
    'token 5 1696890303 3091907163',
    'token 6 759067975 2356251443',
    'token 7 2471582495 999200315',
    'token 8 339313163 1875775571',
    'token 9 2404464705 1280678293',
    'token 10 2449402763 1198522695',
    'token 11 3724316059 2821310935',
    'token 12 2316660059 342597219',
    'token 13 2128902757 3302285733',
    'token 14 1160524645 220450409',
    'token 15 2252905967 3086024331',
    'token 16 2693622863 1644251879',
    'token 17 148713033 862780217',
    'token 18 2841660713 1031154413',
    'token 19 4044535539 2392720351',
    'token 20 4205949501 2040749901',
    'token 21 3574438807 698155023',
    'token 22 2560447747 1081467389',
    'token 23 485731659 2946809863',
    'dims 0 14 20 fullname 72',
    'dims 1 14 20 fullname 73',
    'dims 2 14 20 fullname 74',
    'dims 3 14 20 fullname 75',
    'dims 4 14 20 fullname 288',
    'dims 5 14 20 fullname 407',
    'dims 6 14 20 fullname 289',
    'dims 7 14 20 fullname 363',
    'dims 8 14 20 fullname 404',
    'dims 9 14 20 fullname 406',
    'dims 10 14 20 fullname 416',
    'dims 11 14 20 fullname 21',
    'dims 12 14 20 fullname 21',
    'dims 13 14 20 fullname 21',
    'dims 14 14 20 fullname 21',
    'dims 15 14 20 fullname 21',
    'dims 16 14 20 fullname 21',
    'dims 17 14 20 fullname 21',
    'dims 18 14 20 fullname 21',
    'dims 19 14 20 fullname 21',
    'dims 20 14 20 fullname 300',
    'dims 21 14 20 fullname 170',
    'dims 22 14 20 fullname 308',
    'dims 23 14 20 fullname 21',
    'occ 0 32767',
    'one 1 0 2',
    'place 1 10 8 10 25166208 64',
    'ini 1 4 DOG Fraidycat 0',
    'ini1 Infiltrate 0',
    'ini2 C4 0',
    'ini3 IsCanine 0',
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "TechnoTypeClass",
    "InfantryTypeClass", "RTTI", "ID", "IniName", "FullName", "GraphicName",
    "IsCrushable", "IsStealthy", "IsSelectable", "IsLegalTarget",
    "IsInsignificant", "IsImmune", "IsSentient", "IsFootprint", "Armor",
    "MaxStrength", "ImageData", "DimensionData", "RadarIcon", "Remap",
    "IsDoubleOwned", "IsInvisible", "IsLeader", "IsScanner", "IsNominal",
    "IsTheater", "IsTurretEquipped", "IsRepairable", "IsCrew",
    "IsRemappable", "IsCloakable", "IsSelfHealing", "IsExploding", "MZone",
    "ThreatRange", "MaxPassengers", "SightRange", "Cost", "Level",
    "Prerequisite", "Risk", "Reward", "MaxSpeed", "Speed", "MaxAmmo",
    "Ownable", "CameoData", "Rotation", "ROT", "PrimaryWeapon",
    "SecondaryWeapon", "HorizontalOffset", "VerticalOffset", "PrimaryOffset",
    "PrimaryLateral", "SecondaryOffset", "SecondaryLateral", "Points",
    "IsFemale", "IsCrawling", "IsCapture", "IsFraidyCat", "IsCivilian",
    "IsBomber", "IsDog", "IsRemapOverride", "Type", "Pip", "DoControls",
    "DoControlsVirtual", "FireLaunch", "ProneLaunch", "OverrideRemap",
    "RTTIType", "RTTI_INFANTRYTYPE", "ArmorType", "RemapType", "MZoneType",
    "SpeedType", "MissionType", "DirType", "AnimType", "HousesType",
    "InfantryType", "DoType", "DoInfoStruct", "PipEnum", "TFixedIHeapClass",
    "InfantryTypes", "MFCD", "Retrieve", "InfantryClass", "ObjectClass",
    "HouseClass", "HouseTypeClass", "CCINIClass", "MapClass", "CellClass",
    "Cell_Coord", "COORDINATE", "CELL", "LEPTON", "_makepath", "_MAX_FNAME",
    "_MAX_EXT", "_MAX_PATH", "stricmp", "REFRESH_EOL", "MAP_CELL_W",
    "MAKE_LONG", "CCFileClass", "Debug_Map", "Rule", "RemapCiv2",
)

FORBIDDEN = ("function.h", "type.h", "FootClass", "TechnoClass",
             "BuildingClass", "AircraftClass", "VesselClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_idata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "idata.cpp").read_text()
    header = (root / "idata.h").read_text()
    stub = (root / "idatastub.h").read_text()
    stub_cpp = (root / "idatastub.cpp").read_text()

    if cpp.count('#include "idata.h"') != 1:
        fail("idata.cpp does not include the routed idata.h")
    if "function.h" in cpp or '#include\t"type.h"' in cpp or '#include "type.h"' in cpp:
        fail("idata.cpp still includes the umbrella")
    # Twenty-four live entries; `ShockTrooper` and `Mechanic` are behind the
    # shipped `FIXIT_CSII` guard, so the text carries twenty-six.
    if cpp.count("static InfantryTypeClass const ") != 26:
        fail("the shipped table is not the twenty-six written entries")
    if cpp.count("new InfantryTypeClass(") != 26:
        fail("Init_Heap is not the twenty-six written copies")
    if "#ifdef FIXIT_CSII" not in cpp:
        fail("the shipped optional-entry guard is missing")
    if cpp.count("return(*InfantryTypes.Ptr(type));") != 1:
        fail("As_Reference lost the heap lookup")

    guard = "#ifndef IDATA_H\n#define IDATA_H\n\n#include \"idatastub.h\"\n"
    if guard not in header:
        fail("idata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TechnoTypeClass : public ObjectTypeClass",
                   "class InfantryTypeClass : public TechnoTypeClass",
                   "static InfantryTypeClass & As_Reference(InfantryType type)",
                   "static void Init_Heap(void)"):
        if needle not in header:
            fail("idata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef IDATASTUB_H",
                   "INFANTRY_NONE=-1",
                   "class MFCD",
                   "class InfantryClass : public ObjectClass",
                   "class HouseClass",
                   "class CCINIClass",
                   "class TFixedIHeapClass",
                   "inline COORDINATE Cell_Coord(CELL cell)",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U",
                   "extern unsigned char const RemapCiv2[256];"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TFixedIHeapClass InfantryTypes;",
                   "unsigned char const RemapCiv2[256]",
                   "InfantryClass::InfantryClass(InfantryType type, HousesType house)",
                   "bool InfantryClass::Unlimbo(COORDINATE pos, DirType dir)",
                   "bool CCINIClass::Get_Bool(char const * section, char const * entry, bool defvalue)",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("idatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("idata.cpp", "idatastub.cpp"):
        command = list(CLANG) + ["-I" + str(root), "-c", unit,
                                 "-o", str(root / (unit + ".o"))]
        result = subprocess.run(command, cwd=root, capture_output=True,
                                text=True)
        if result.returncode != 0:
            fail("%s does not compile:\n%s" % (unit, result.stderr))
        (root / (unit + ".o")).unlink(missing_ok=True)


def probe(root: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + [
            "-I" + str(root), str(source),
            str(root / "idata.cpp"), str(root / "idatastub.cpp"),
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
    if not (root / "idata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_idata: function.h/type.h routed at idata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
