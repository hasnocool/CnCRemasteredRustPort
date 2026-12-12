#!/usr/bin/env python3
"""Normalise the ``aadata`` extraction for cpp2rust and pin its closure.

``REDALERT/AADATA.CPP`` is the Red Alert aircraft-type table. Measured: 288
own live lines, class set ``['AircraftClass', 'AircraftTypeClass',
'HouseClass', 'ObjectClass', 'TechnoTypeClass']``. The unit includes
``function.h``, the umbrella that pulls in the whole object model, so the
extraction routes it at ``aadata.h`` and supplies the reached collaborators
in ``aadatasub.h`` / ``aadatasub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened bases
  (``TYPE.H:50-110`` / ``:180-267``) with the shipped constructor bodies
  (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``) in ``aadata.h``;
* ``TechnoTypeClass`` -- the shipped declaration (``TYPE.H:318-560``) with
  the constructor body from ``TECHNO.CPP:6332-6400``;
* ``AircraftTypeClass`` -- the shipped declaration (``TYPE.H:1263-1340``),
  apart from the dropped virtuals;
* ``AircraftType`` / ``MissionType`` / ``StructType`` / ``RemapType`` /
  ``MZoneType`` / ``MPHType`` / ``SpeedType`` / ``ArmorType`` / ``RTTIType``
  / ``HousesType`` -- the shipped enumerations (``DEFINES.H``);
* ``TFixedIHeapClass<AircraftTypeClass>`` -- the bounded heap ``Init_Heap``
  copies the seven records onto (``HEAP.H:171-193``), sized
  ``Set_Heap(AIRCRAFT_COUNT)`` (``INIT.CPP:253``);
* ``MFCD::Retrieve`` -- flattened to the deterministic name token (FNV-1a,
  forced odd) both halves compute;
* ``_makepath`` / ``REFRESH_EOL`` / ``MAP_CELL_W`` -- the CRT path helper and
  the two lists ``Occupy_List``/``Overlap_List`` return;
* ``HouseClass``/``HouseTypeClass``/``AircraftClass`` -- narrowed to the
  ``Class->House`` read and the two-argument construction ``Create_One_Of``
  performs; the construction is recorded.

What the pre-pass does, idempotently:

1. asserts the routing, the seven shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DWIN32`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the four classes, the heap fill, every table field, the
   ``From_Name`` results, the ``One_Time`` tokens and the ``Create_One_Of``
   record.

Usage: prepare_aadata.py [DIR]
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from class_hierarchy import scan_hierarchy

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "aadata")

PROBE = r"""
#include "aadata.h"
#include <cstdio>
#include <cstdint>
extern "C" int CNC_Aircraft_Type_Get(void);
extern "C" int CNC_Aircraft_House_Get(void);

static const int SNAP = 71;

static void snap(AircraftTypeClass const &a, int64_t *o)
{
	int w = -1, h = -1;
	a.Dimensions(w, h);
	short const * occ = a.Occupy_List(false);
	short const * ovl = a.Overlap_List();
	int64_t v[SNAP] = {
		a.RTTI, a.ID, a.FullName,
		a.IsCrushable, a.IsStealthy, a.IsSelectable, a.IsLegalTarget,
		a.IsInsignificant, a.IsImmune, a.IsSentient, a.IsFootprint,
		a.Armor, a.MaxStrength, (a.ImageData != 0), (a.DimensionData != 0), (a.RadarIcon != 0),
		a.Remap, a.IsDoubleOwned, a.IsInvisible, a.IsLeader, a.IsScanner,
		a.IsNominal, a.IsTheater, a.IsTurretEquipped, a.IsRepairable, a.IsCrew,
		a.IsRemappable, a.IsCloakable, a.IsSelfHealing, a.IsExploding,
		a.MZone, a.ThreatRange, a.MaxPassengers, a.SightRange, a.Cost, a.Level,
		a.Prerequisite, a.Risk, a.Reward, a.MaxSpeed, a.Speed, a.MaxAmmo,
		a.Ownable, (a.CameoData != 0), a.Rotation, a.ROT, (a.PrimaryWeapon != 0), (a.SecondaryWeapon != 0),
		a.HorizontalOffset, a.VerticalOffset, a.PrimaryOffset, a.PrimaryLateral,
		a.SecondaryOffset, a.SecondaryLateral, a.Points,
		a.IsFixedWing, a.IsLandable, a.IsRotorEquipped, a.IsRotorCustom,
		a.Type, a.Mission, a.Building, a.LandingSpeed,
		w, h, occ[0], occ[1], ovl[0], ovl[8], a.Max_Pips(),
		a.Create_And_Place(0, HOUSE_NONE)
	};
	for (int i = 0; i < SNAP; i++) o[i] = v[i];
}

int main()
{
	printf("size %d %d %d %d\n", (int)sizeof(AbstractTypeClass), (int)sizeof(ObjectTypeClass), (int)sizeof(TechnoTypeClass), (int)sizeof(AircraftTypeClass));
	printf("enum %d %d %d %d %d %d %d %d\n", (int)AIRCRAFT_TRANSPORT, (int)AIRCRAFT_BADGER, (int)AIRCRAFT_HIND, (int)AIRCRAFT_COUNT, (int)AIRCRAFT_NONE, (int)MISSION_HUNT, (int)STRUCT_AIRSTRIP, (int)STRUCT_HELIPAD);
	printf("enum2 %d %d %d %d %d %d\n", (int)REMAP_NORMAL, (int)MZONE_NORMAL, (int)MPH_IMMOBILE, (int)SPEED_WINGED, (int)RTTI_AIRCRAFTTYPE, (int)ARMOR_NONE);
	AircraftTypeClass::Init_Heap();
	printf("heap %d %d\n", AircraftTypes.Count(), AIRCRAFT_HEAP_CAPACITY);
	for (int i = 0; i < AIRCRAFT_COUNT; i++) {
		AircraftTypeClass const & a = AircraftTypeClass::As_Reference((AircraftType)i);
		int64_t v[SNAP]; snap(a, v);
		printf("ref %d %s", i, a.IniName);
		for (int j = 0; j < SNAP; j++) printf(" %lld", (long long)v[j]);
		printf("\n");
	}
	for (int i = 0; i < AIRCRAFT_COUNT; i++)
		printf("name %d %d\n", i, (int)AircraftTypeClass::From_Name(AircraftTypeClass::As_Reference((AircraftType)i).IniName));
	printf("namebad %d\n", (int)AircraftTypeClass::From_Name("nope"));
	printf("namenull %d\n", (int)AircraftTypeClass::From_Name(NULL));
	AircraftTypeClass::One_Time();
	for (int i = 0; i < AIRCRAFT_COUNT; i++) {
		AircraftTypeClass const & a = AircraftTypeClass::As_Reference((AircraftType)i);
		printf("token %d %u %u\n", i, (unsigned)(size_t)a.ImageData, (unsigned)(size_t)a.CameoData);
	}
	printf("rotor %u %u\n", (unsigned)(size_t)AircraftTypeClass::LRotorData, (unsigned)(size_t)AircraftTypeClass::RRotorData);
	HouseTypeClass ht; ht.House = HOUSE_USSR;
	HouseClass hc; hc.Class = &ht;
	AircraftTypeClass::As_Reference(AIRCRAFT_MIG).Create_One_Of(&hc);
	printf("created %d %d\n", CNC_Aircraft_Type_Get(), CNC_Aircraft_House_Get());
	return 0;
}
"""

EXPECTED = (
    "size 36 320 432 440",
    "enum 0 1 6 7 -1 14 16 14",
    "enum2 1 0 0 3 2 0",
    "heap 7 7",
    "ref 0 TRAN 2 0 69 0 1 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 3 -1 0 0 32 0 0 0 0 0 0 0 0 0 0 0 1 1 1 0 14 -1 255 21 20 0 32767 -127 32767 0 0",
    "ref 1 BADR 2 1 400 0 1 0 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 3 -1 0 0 16 0 0 0 0 0 0 0 0 0 0 1 0 0 0 1 14 -1 255 56 56 0 32767 -127 32767 0 0",
    "ref 2 U2 2 2 415 0 1 0 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 3 -1 0 0 16 0 0 0 0 0 0 0 0 0 0 1 0 0 0 2 14 -1 255 21 20 0 32767 -127 32767 0 0",
    "ref 3 MIG 2 3 401 0 1 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 3 -1 0 0 16 0 0 0 0 0 32 32 32 32 0 1 0 0 0 3 14 16 192 21 20 0 32767 -127 32767 0 0",
    "ref 4 YAK 2 4 402 0 1 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 3 -1 0 0 16 0 0 0 0 0 32 32 32 32 0 1 0 0 0 4 14 16 255 21 20 0 32767 -127 32767 0 0",
    "ref 5 HELI 2 5 76 0 1 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 3 -1 0 0 32 0 0 0 0 0 64 0 64 0 0 0 0 1 0 5 14 14 255 21 20 0 32767 -127 32767 0 0",
    "ref 6 HIND 2 6 77 0 1 1 1 0 0 1 1 0 0 0 0 0 1 0 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 0 0 4294967295 0 0 0 0 3 -1 0 0 32 0 0 0 0 0 64 0 64 0 0 0 0 1 0 6 14 14 255 21 20 0 32767 -127 32767 0 0",
    "name 0 0",
    "name 1 1",
    "name 2 2",
    "name 3 3",
    "name 4 4",
    "name 5 5",
    "name 6 6",
    "namebad -1",
    "namenull -1",
    "token 0 864090163 2157709867",
    "token 1 3150722025 291793837",
    "token 2 2467649809 1135158757",
    "token 3 3653079887 3150766567",
    "token 4 1031806351 1500945447",
    "token 5 3552154991 861531659",
    "token 6 695166051 3083310875",
    "rotor 2314265039 666798581",
    "created 3 2",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG")

CLOSURE = ("AircraftClass", "AircraftTypeClass", "HouseClass", "ObjectClass",
           "TechnoTypeClass", "AbstractTypeClass", "TFixedIHeapClass",
           "MFCD", "_makepath", "AircraftType", "MissionType", "StructType",
           "RemapType", "MZoneType", "MPHType", "SpeedType", "ArmorType",
           "RTTIType", "HousesType", "WeaponTypeClass")

FORBIDDEN = ("function.h", "BuildingClass", "InfantryClass", "CCINIClass",
             "UnitClass", "VesselClass", "TriggerClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_aadata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "aadata.cpp").read_text()
    header = (root / "aadata.h").read_text()
    stub = (root / "aadatasub.h").read_text()
    stub_cpp = (root / "aadatasub.cpp").read_text()

    if cpp.count('#include "aadata.h"') != 1:
        fail("aadata.cpp does not include the routed aadata.h")
    if "function.h" in cpp:
        fail("aadata.cpp still includes the umbrella")
    if cpp.count("static AircraftTypeClass const ") != 7:
        fail("the shipped table is not the seven written entries")
    if cpp.count("new AircraftTypeClass(") != 7:
        fail("Init_Heap is not the seven written copies")
    if "return(AircraftTypes.Alloc());" not in cpp:
        fail("operator new lost the heap allocation")
    if "AircraftTypes.Free((AircraftTypeClass *)pointer);" not in cpp:
        fail("operator delete lost the heap return")
    if cpp.count("MFCD::Retrieve(") != 4:
        fail("the unit lost the shipped mixfile branches")
    if "return(*AircraftTypes.Ptr(aircraft));" not in cpp:
        fail("As_Reference lost the heap lookup")
    if cpp.count("AircraftTypeClass::AircraftTypeClass(") != 1:
        fail("the shipped constructor is missing")

    guard = "#ifndef AADATA_H\n#define AADATA_H\n\n#include \"aadatasub.h\"\n"
    if guard not in header:
        fail("aadata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TechnoTypeClass : public ObjectTypeClass",
                   "class AircraftTypeClass : public TechnoTypeClass",
                   "static AircraftTypeClass & As_Reference(AircraftType a)",
                   "static void Init_Heap(void)"):
        if needle not in header:
            fail("aadata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef AADATASTUB_H",
                   "AIRCRAFT_NONE=-1",
                   "class MFCD",
                   "class TFixedIHeapClass",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "#define REFRESH_EOL 32767",
                   "#define MAP_CELL_W 128",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TFixedIHeapClass AircraftTypes;",
                   "void CNC_Record_Aircraft(int type, int house)",
                   "CNC_Aircraft_Type_Get",
                   "CNC_Aircraft_House_Get"):
        if needle not in stub_cpp:
            fail("aadatasub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("aadata.cpp", "aadatasub.cpp"):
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
            str(root / "aadata.cpp"), str(root / "aadatasub.cpp"),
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

HOIST_ONLY_PAIRS = [
    ("ObjectTypeClass", "AbstractTypeClass"),
    ("TechnoTypeClass", "ObjectTypeClass"),
    ("AircraftTypeClass", "TechnoTypeClass"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "aadata.h": (root / "aadata.h").read_text(),
        "aadatasub.h": (root / "aadatasub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not (root / "aadata.cpp").is_file():
        fail("%s does not hold the extraction" % root)
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    write_hierarchy(root)
    print("prepare_aadata: function.h routed at aadata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
