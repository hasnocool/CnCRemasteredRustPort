#!/usr/bin/env python3
"""Normalise the ``vdata`` extraction for cpp2rust and pin its closure.

``REDALERT/VDATA.CPP`` is the Red Alert vessel-type table. Measured: 230 own
live lines, class set ``['HouseClass', 'ObjectClass', 'TechnoTypeClass',
'VesselClass', 'VesselTypeClass']``. The unit includes ``function.h``, the
umbrella that pulls in the whole object model, so the extraction routes it at
``vdata.h`` and supplies the reached collaborators in ``vdatastub.h`` /
``vdatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` / ``TechnoTypeClass`` -- the
  flattened bases (``TYPE.H:44-107`` / ``:180-267`` / ``:318-620``) with the
  shipped constructor bodies (``TECHNO.CPP:6332-6400`` over
  ``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``) in ``vdata.h``;
* ``RTTIType`` / ``ArmorType`` / ``RemapType`` / ``MZoneType`` / ``SpeedType``
  / ``MissionType`` / ``DirType`` / ``AnimType`` / ``VesselType`` /
  ``HousesType`` -- the shipped enumerations;
* ``TFixedIHeapClass<VesselTypeClass>`` -- the bounded heap ``Init_Heap``
  copies the five records onto (``HEAP.H:171-193``);
* ``MFCD::Retrieve`` -- flattened to the deterministic name token (FNV-1a,
  forced odd) both halves compute;
* ``VesselClass`` / ``ObjectClass`` / ``HouseClass`` / ``HouseTypeClass`` --
  the object the creation routines build, recorded in ``vdatastub.cpp``;
* ``Cell_Coord`` / ``Random_Pick`` / ``Normal_Move_Point`` / ``_makepath`` /
  ``sprintf`` / ``stricmp`` -- the shipped helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the five shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the four classes, the heap fill, every table entry, a fresh
   construction, ``From_Name``, ``One_Time``'s tokens and ``MaxSize``,
   ``Turret_Adjust``, ``Overlap_List``, ``Dimensions``, ``Max_Pips`` and the
   two creation records.

Usage: prepare_vdata.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "vdata")

PROBE = r"""
#include "vdata.h"
#include <cstdio>

int main()
{
	std::printf("size %d %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(TechnoTypeClass),
		(int)sizeof(VesselTypeClass));
	std::printf("enum %d %d %d %d %d %d %d\n", (int)VESSEL_NONE,
		(int)VESSEL_SS, (int)VESSEL_PT, (int)VESSEL_COUNT,
		(int)RTTI_VESSELTYPE, (int)MISSION_GUARD, (int)SPEED_FLOAT);
	std::printf("const %d %d %d %d\n", (int)DIR_N, (int)DIR_S, (int)DIR_MAX,
		(int)ANIM_FBALL1);
	VesselTypeClass::Init_Heap();
	std::printf("heap %d %d\n", VesselTypes.Count(), VESSEL_HEAP_CAPACITY);
	for (int i = 0; i < VESSEL_COUNT; i++) {
		VesselTypeClass const & v = VesselTypeClass::As_Reference((VesselType)i);
		std::printf("ref %d type %d name %s full %d rtti %d id %d level %d"
			" remap %d maxspeed %d speed %d nominal %d turret %d remappable %d"
			" footprint %d sentient %d stealthy %d selectable %d legal %d"
			" insignif %d immune %d theater %d eight %d toffset %d mission %d"
			" explosion %d maxsize %d rotation %d points %d maxammo %d"
			" ownable %d cost %d threat %d mzone %d\n",
			i, (int)v.Type, v.IniName, v.FullName, (int)v.RTTI, v.ID,
			(int)v.Level, (int)v.Remap, (int)v.MaxSpeed, (int)v.Speed,
			(int)v.IsNominal, (int)v.IsTurretEquipped, (int)v.IsRemappable,
			(int)v.IsFootprint, (int)v.IsSentient, (int)v.IsStealthy,
			(int)v.IsSelectable, (int)v.IsLegalTarget, (int)v.IsInsignificant,
			(int)v.IsImmune, (int)v.IsTheater, (int)v.IsPieceOfEight,
			(int)v.TurretOffset, (int)v.Mission, (int)v.Explosion, v.MaxSize,
			v.Rotation, v.Points, v.MaxAmmo, (int)v.Ownable, v.Cost,
			(int)v.ThreatRange, (int)v.MZone);
	}
	std::printf("fromname %d %d %d %d\n",
		(int)VesselTypeClass::From_Name("ss"),
		(int)VesselTypeClass::From_Name("CA"),
		(int)VesselTypeClass::From_Name("nope"),
		(int)VesselTypeClass::From_Name("LST"));
	VesselTypeClass::One_Time();
	for (int i = 0; i < VESSEL_COUNT; i++) {
		VesselTypeClass const & v = VesselTypeClass::As_Reference((VesselType)i);
		std::printf("token %d %u %d\n", i, (unsigned)(size_t)v.ImageData, v.MaxSize);
	}
	for (int i = 0; i < VESSEL_COUNT; i++) {
		int x = 100, y = 100;
		VesselTypeClass::As_Reference((VesselType)i).Turret_Adjust(DIR_N, x, y);
		std::printf("turret %d %d %d\n", i, x, y);
	}
	{
		short const * list = VesselTypeClass::As_Reference(VESSEL_SS).Overlap_List();
		std::printf("overlap");
		for (int i = 0; i < 17; i++) std::printf(" %d", (int)list[i]);
		std::printf("\n");
	}
	for (int i = 0; i < VESSEL_COUNT; i++) {
		int w = 0, h = 0;
		VesselTypeClass::As_Reference((VesselType)i).Dimensions(w, h);
		std::printf("dims %d %d %d %d\n", i, w, h,
			VesselTypeClass::As_Reference((VesselType)i).Max_Pips());
	}
	HouseTypeClass htc;
	htc.House = HOUSE_GOOD;
	HouseClass hc;
	hc.Class = &htc;
	ObjectClass * one = VesselTypeClass::As_Reference(VESSEL_DD).Create_One_Of(&hc);
	std::printf("one %d %d %d\n", one != 0, VdataCreateType[0], VdataCreateHouse[0]);
	bool placed = VesselTypeClass::As_Reference(VESSEL_CA).Create_And_Place((CELL)0x0081, HOUSE_BAD);
	std::printf("place %d %d %d %d %u %d\n", placed, VdataCreateType[1],
		VdataCreateHouse[1], VdataUnlimboType[0], VdataUnlimboCoord[0],
		VdataUnlimboDir[0]);
	return 0;
}
"""

EXPECTED = (
    # Native x86-64 layout of the shipped declarations (`TYPE.H:44-620`,
    # `:1024-1091`).
    "size 36 320 432 440",
    # `DEFINES.H:1672-1694`, `:421-456`, `:1010-1039`, `:3135-3146`.
    "enum -1 0 4 5 31 5 4",
    # `DIR_N` 0, `DIR_S` 128, `DIR_MAX` 255, `ANIM_FBALL1` 0.
    "const 0 128 255 0",
    # `VDATA.CPP:312-330`: five records copied onto the bounded heap.
    "heap 5 32",
    # `VDATA.CPP:47-180`, the five entries in `Init_Heap` order.
    "ref 0 type 0 name SS full 379 rtti 31 id 0 level -1 remap 1 maxspeed 0 speed 4 nominal 1 turret 0 remappable 1 footprint 1 sentient 1 stealthy 0 selectable 1 legal 1 insignif 0 immune 0 theater 0 eight 0 toffset 14 mission 5 explosion 0 maxsize 0 rotation 8 points 0 maxammo -1 ownable 0 cost 0 threat 0 mzone 0",
    "ref 1 type 1 name DD full 380 rtti 31 id 1 level -1 remap 1 maxspeed 0 speed 4 nominal 1 turret 1 remappable 1 footprint 1 sentient 1 stealthy 0 selectable 1 legal 1 insignif 0 immune 0 theater 0 eight 0 toffset 14 mission 5 explosion 0 maxsize 0 rotation 8 points 0 maxammo -1 ownable 0 cost 0 threat 0 mzone 0",
    "ref 2 type 2 name CA full 381 rtti 31 id 2 level -1 remap 1 maxspeed 0 speed 4 nominal 1 turret 1 remappable 1 footprint 1 sentient 1 stealthy 0 selectable 1 legal 1 insignif 0 immune 0 theater 0 eight 0 toffset 14 mission 5 explosion 0 maxsize 0 rotation 8 points 0 maxammo -1 ownable 0 cost 0 threat 0 mzone 0",
    "ref 3 type 3 name LST full 382 rtti 31 id 3 level -1 remap 1 maxspeed 0 speed 4 nominal 1 turret 0 remappable 1 footprint 1 sentient 1 stealthy 0 selectable 1 legal 1 insignif 0 immune 0 theater 0 eight 0 toffset 0 mission 5 explosion 0 maxsize 0 rotation 0 points 0 maxammo -1 ownable 0 cost 0 threat 0 mzone 0",
    "ref 4 type 4 name PT full 383 rtti 31 id 4 level -1 remap 1 maxspeed 0 speed 4 nominal 1 turret 1 remappable 1 footprint 1 sentient 1 stealthy 0 selectable 1 legal 1 insignif 0 immune 0 theater 0 eight 0 toffset 14 mission 5 explosion 0 maxsize 0 rotation 8 points 0 maxammo -1 ownable 0 cost 0 threat 0 mzone 0",
    # `stricmp` is case-insensitive; `LST` is the transport.
    "fromname 0 2 -1 3",
    # `VDATA.CPP:555-590`: `<IniName>.SHP` token and `MaxSize` 26.
    "token 0 3277606709 26",
    "token 1 1806494559 26",
    "token 2 784890795 26",
    "token 3 3882640055 26",
    "token 4 3148380323 26",
    # `VDATA.CPP:606-638`: only `CA`, `PT` and `DD` adjust the point.
    "turret 0 100 100",
    "turret 1 100 100",
    "turret 2 100 86",
    "turret 3 100 100",
    "turret 4 100 95",
    # `VDATA.CPP:648-666`.
    "overlap -3 -2 -1 1 2 3 -128 -129 -127 -130 -126 128 129 127 130 126 32767",
    # `VDATA.CPP:533-537`, `:706-709`.
    "dims 0 48 48 0",
    "dims 1 48 48 0",
    "dims 2 48 48 0",
    "dims 3 48 48 0",
    "dims 4 48 48 0",
    # `VDATA.CPP:482-485`: `new VesselClass(Type, house->Class->House)`.
    "one 1 1 8",
    # `VDATA.CPP:505-516`: cell `0x0081` becomes `0x01800180`; the reduced
    # `Random_Pick` midpoint is 127.
    "place 1 2 9 2 25166208 127",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "TechnoTypeClass",
    "VesselTypeClass", "IniName", "FullName", "GraphicName", "IsCrushable",
    "IsStealthy", "IsSelectable", "IsLegalTarget", "IsInsignificant",
    "IsImmune", "IsSentient", "IsFootprint", "Armor", "MaxStrength",
    "ImageData", "DimensionData", "RadarIcon", "Remap", "IsDoubleOwned",
    "IsInvisible", "IsLeader", "IsScanner", "IsNominal", "IsTheater",
    "IsTurretEquipped", "IsRepairable", "IsCrew", "IsRemappable",
    "IsCloakable", "IsSelfHealing", "IsExploding", "MZone", "ThreatRange",
    "MaxPassengers", "SightRange", "Cost", "Level", "Prerequisite", "Risk",
    "Reward", "MaxSpeed", "Speed", "MaxAmmo", "Ownable", "CameoData",
    "Rotation", "ROT", "PrimaryWeapon", "SecondaryWeapon",
    "HorizontalOffset", "VerticalOffset", "PrimaryOffset", "PrimaryLateral",
    "SecondaryOffset", "SecondaryLateral", "Points", "RTTIType",
    "RTTI_VESSELTYPE", "ArmorType", "RemapType", "MZoneType", "SpeedType",
    "MissionType", "DirType", "AnimType", "VesselType", "HousesType",
    "VESSEL_NONE", "VESSEL_COUNT", "TFixedIHeapClass", "VesselTypes",
    "MFCD", "Retrieve", "VesselClass", "ObjectClass", "HouseClass",
    "HouseTypeClass", "Cell_Coord", "Random_Pick", "Normal_Move_Point",
    "COORDINATE", "CELL", "LEPTON", "_makepath", "_MAX_FNAME", "_MAX_EXT",
    "_MAX_PATH", "sprintf", "stricmp", "REFRESH_EOL", "MAP_CELL_W",
)

FORBIDDEN = ("function.h", "FootClass", "BuildingClass", "CCINIClass",
             "AircraftClass", "UnitClass", "InfantryClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_vdata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "vdata.cpp").read_text()
    header = (root / "vdata.h").read_text()
    stub = (root / "vdatastub.h").read_text()
    stub_cpp = (root / "vdatastub.cpp").read_text()

    if cpp.count('#include "vdata.h"') != 1:
        fail("vdata.cpp does not include the routed vdata.h")
    if "function.h" in cpp:
        fail("vdata.cpp still includes the umbrella")
    # Two entries are behind `FIXIT_CSII` / `FIXIT_CARRIER`, which the
    # shipped build does not define; the text still carries all seven.
    if cpp.count("static VesselTypeClass const ") != 7:
        fail("the shipped table is not the seven written entries")
    if cpp.count("new VesselTypeClass(") != 7:
        fail("Init_Heap is not the seven written copies")
    if cpp.count("#ifdef FIXIT_CSII") < 2 or "#ifdef FIXIT_CARRIER" not in cpp:
        fail("the shipped optional-entry guards are missing")
    if cpp.count("new VesselClass(Type, house->Class->House)") != 1:
        fail("Create_One_Of lost the shipped construction")
    if cpp.count("new VesselClass(Type, house)") != 1:
        fail("Create_And_Place lost the shipped construction")
    if cpp.count("MFCD::Retrieve(fullname)") != 2:
        fail("One_Time lost the shipped mixfile branches")
    if "return(*VesselTypes.Ptr(type));" not in cpp:
        fail("As_Reference lost the heap lookup")

    guard = "#ifndef VDATA_H\n#define VDATA_H\n\n#include \"vdatastub.h\"\n"
    if guard not in header:
        fail("vdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TechnoTypeClass : public ObjectTypeClass",
                   "class VesselTypeClass : public TechnoTypeClass",
                   "static VesselTypeClass & As_Reference(VesselType type)",
                   "static void Init_Heap(void)"):
        if needle not in header:
            fail("vdata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef VDATASTUB_H",
                   "VESSEL_NONE=-1",
                   "class MFCD",
                   "class VesselClass : public ObjectClass",
                   "class HouseClass",
                   "class TFixedIHeapClass",
                   "inline COORDINATE Cell_Coord(CELL cell)",
                   "inline DirType Random_Pick(DirType a, DirType b)",
                   "inline void Normal_Move_Point(",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TFixedIHeapClass VesselTypes;",
                   "VesselClass::VesselClass(VesselType type, HousesType house)",
                   "bool VesselClass::Unlimbo(COORDINATE pos, DirType dir)",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("vdatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("vdata.cpp", "vdatastub.cpp"):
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
            str(root / "vdata.cpp"), str(root / "vdatastub.cpp"),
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
    if not (root / "vdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_vdata: function.h routed at vdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
