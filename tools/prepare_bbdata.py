#!/usr/bin/env python3
"""Normalise the ``bbdata`` extraction for cpp2rust and pin its closure.

``REDALERT/BBDATA.CPP`` is the Red Alert bullet-type table. Measured: 110 own
live lines, class set ``['BulletTypeClass', 'CCINIClass', 'ObjectTypeClass']``.
The unit includes ``function.h``, the umbrella that pulls in the whole object
model, so the extraction routes it at ``bbdata.h`` and supplies the reached
collaborators in ``bbdatastub.h``:

* ``ObjectTypeClass`` -- the flattened base: the shipped constructor
  (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``), the reached fields
  of ``TYPE.H:50-260`` in declaration order, and ``Name()`` (``TYPE.H:72``);
* ``RTTIType`` / ``BulletType`` / ``ArmorType`` -- the shipped enumerations
  (``DEFINES.H:420-445``, ``:1334-1360``, ``:2758-2767``), with
  ``RTTI_BULLETTYPE`` pinned at 8;
* ``TFixedIHeapClass<BulletTypeClass>`` -- the bounded, de-virtualised heap
  (``HEAP.H:171-193``, ``HEAP.CPP:222-293``, ``:446-478``), sized at the
  shipped ``BULLET_COUNT`` (``18``, ``INIT.CPP:255``);
* ``CCINIClass`` -- the four ``INIClass`` readers ``Read_INI`` reaches
  (``INI.H:73``, ``INI.CPP:808-829``, ``:981-1021``, ``:1075-1097``);
* ``MFCD::Retrieve`` (``EXTERNS.H:62``, ``MIXFILE.H:56``) -- flattened to the
  deterministic name token described in the stub.

The two mechanical pre-transforms are asserted here:

1. ``#include "function.h"`` becomes ``#include "bbdata.h"`` and the unit
   gains the narrowed global ``TFixedIHeapClass BulletTypes;`` (shipped:
   ``GLOBALS.CPP:84`` plus ``Set_Heap(BULLET_COUNT)`` at ``INIT.CPP:255``);
2. ``BulletTypeClass::Read_INI``'s shipped ``virtual`` is dropped: the base
   stub has no virtual and the closure is de-virtualised.

``One_Time`` compiles the shipped ``NDEBUG`` branch (the ``SHIPPED_DEFINES``
set in ``tools/measure_units.py`` carries ``NDEBUG``); the debug
``RawFileClass`` branch is not part of the release build.

What the pre-pass does, idempotently:

1. asserts the routing, the pre-transforms and the closure names;
2. compiles the extraction to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the three enumerations,
   ``sizeof`` of the flattened base and of ``BulletTypeClass``, the heap
   boundary and its shipped ``Free`` quirk, the substitution token, the
   constructor's writes and one ``Read_INI`` pass.

Usage: prepare_bbdata.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "bbdata"

PROBE = r"""
#include "bbdata.h"
#include <cstdio>

extern TFixedIHeapClass BulletTypes;

int main()
{
	std::printf("bullet %d %d %d %d %d %d %d\n",
		(int)BULLET_NONE, (int)BULLET_FIRST, (int)BULLET_INVISIBLE,
		(int)BULLET_CANNON, (int)BULLET_DOG, (int)BULLET_NUKE_DOWN,
		(int)BULLET_COUNT);
	std::printf("rtti %d armor %d %d\n", (int)RTTI_BULLETTYPE,
		(int)ARMOR_NONE, (int)ARMOR_COUNT);
	std::printf("size %d %d\n", (int)sizeof(ObjectTypeClass),
		(int)sizeof(BulletTypeClass));
	std::printf("heap %d %d\n", (int)BULLET_HEAP_CAPACITY,
		(int)BULLET_HEAP_SLOT);
	std::printf("token %u %u %u\n",
		(unsigned)(size_t)MFCD::Retrieve("Cannon.SHP"),
		(unsigned)(size_t)MFCD::Retrieve("Invisible.SHP"),
		(unsigned)(size_t)MFCD::Retrieve(".SHP"));

	BulletTypeClass *first = new BulletTypeClass("Cannon");
	BulletTypeClass *second = new BulletTypeClass("Ack");
	std::printf("alloc %d %d %d\n", first ? 1 : 0, BulletTypes.ID(first),
		BulletTypes.ID(second));
	std::printf("fresh %d %d %d %d %d %d %d %d\n",
		(int)first->Type, first->ROT, first->Arming, first->Tumble,
		(int)first->IsHigh, (int)first->IsShadow, (int)first->IsFaceless,
		(int)first->IsAntiGround);
	std::printf("base %d %d %d %d %d\n", (int)first->RTTI,
		(int)first->Armor, (int)first->MaxStrength,
		first->ImageData ? 1 : 0, (int)first->IsSentient);
	std::printf("name %s %s %d\n", first->Name(), second->Name(),
		(int)(first->GraphicName[0] == '\0'));

	CCINIClass ini;
	ini.Put_String("Cannon", "Arm", "7");
	ini.Put_String("Cannon", "High", "yes");
	ini.Put_String("Cannon", "Rotates", "no");
	ini.Put_String("Cannon", "Image", "  CANNONX  ");
	int read = first->Read_INI(ini);
	std::printf("ini %d %d %d %d %s\n", read, first->Arming,
		(int)first->IsHigh, (int)first->IsFaceless, first->GraphicName);

	std::printf("ptr %d %d\n", BulletTypes.Ptr(0) == first,
		BulletTypes.Ptr(1) == second);
	delete first;
	std::printf("free %d %d\n", BulletTypes.Count(),
		BulletTypes.Ptr(0) == second);
	BulletTypeClass *third = new BulletTypeClass("Torpedo");
	std::printf("reuse %d %d %d\n", BulletTypes.ID(third),
		BulletTypes.Count(), BulletTypes.Ptr(1) == third);
	delete second;
	delete third;
	std::printf("drained %d\n", BulletTypes.Count());
	return 0;
}
"""

EXPECTED = (
    # `DEFINES.H:1334-1360`, verbatim.
    "bullet -1 0 0 1 12 17 18",
    # `RTTI_BULLETTYPE` is the ninth `DEFINES.H:420-445` enumerator.
    "rtti 8 armor 0 5",
    # Native x86-64 layout (shipped Win32: 308/324 -- pointers are 8 bytes
    # here). The bitfields keep the shipped declaration order.
    "size 320 336",
    "heap 18 512",
    # FNV-1a tokens of "Cannon.SHP", "Invisible.SHP", ".SHP".
    "token 97220223 161793227 1235754863",
    # Constructor: `BulletTypes.ID(this)` gives 0 then 1.
    "alloc 1 0 1",
    # `TYPE.H:1366-1528`: the shipped fresh initialisers.
    "fresh 0 0 0 0 0 1 1 1",
    # RTTI_BULLETTYPE 8, ARMOR_NONE 0, MaxStrength 0, no image yet, is_sentient.
    "base 8 0 0 0 1",
    # `ABSTRACT.CPP:131-138` copies the name into IniName.
    "name Cannon Ack 1",
    # `Read_INI`: Arm 7, High yes, Rotates no -> IsFaceless true, trimmed Image.
    "ini 1 7 1 1 CANNONX",
    "ptr 1 1",
    # `FixedIHeapClass::Free` returns false even after a successful free, and
    # `DynamicVectorClass::Delete` shifts the tail down.
    "free 1 1",
    # The freed lowest slot is reused; the pointer is appended.
    "reuse 0 2 1",
    "drained 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "RTTIType", "RTTI_NONE", "RTTI_BULLET", "RTTI_BULLETTYPE",
    "ArmorType", "ARMOR_NONE", "ARMOR_CONCRETE", "ARMOR_COUNT",
    "BulletType", "BULLET_NONE", "BULLET_INVISIBLE", "BULLET_CANNON",
    "BULLET_ACK", "BULLET_TORPEDO", "BULLET_FROG", "BULLET_HEAT_SEEKER",
    "BULLET_LASER_GUIDED", "BULLET_LOBBED", "BULLET_BOMBLET",
    "BULLET_BALLISTIC", "BULLET_PARACHUTE", "BULLET_FIREBALL", "BULLET_DOG",
    "BULLET_CATAPULT", "BULLET_AAMISSILE", "BULLET_GPS_SATELLITE",
    "BULLET_NUKE_UP", "BULLET_NUKE_DOWN", "BULLET_COUNT", "BULLET_FIRST",
    "BULLET_HEAP_CAPACITY", "BULLET_HEAP_SLOT", "BulletHeapStorage",
    "ObjectTypeClass", "RTTI", "IniName", "FullName", "GraphicName",
    "ImageData", "DimensionData", "RadarIcon", "Armor", "MaxStrength",
    "Name",
    "TFixedIHeapClass", "Alloc", "Free", "Ptr", "ID", "Count", "Capacity",
    "CCINIClass", "Is_Present", "Get_Int", "Get_Bool", "Get_String",
    "MFCD", "Retrieve", "_makepath", "_MAX_FNAME", "_MAX_EXT",
    "TXT_NONE", "NoInitClass",
)

FORBIDDEN = ("function.h", "GadgetClass", "ControlClass", "HouseClass",
             "BuildingTypeClass", "WeaponTypeClass", "RawFileClass",
             "Load_Alloc_Data", "Set_Heap")


def fail(message: str) -> None:
    raise SystemExit("prepare_bbdata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "bbdata.cpp").read_text()
    header = (root / "bbdata.h").read_text()
    stub = (root / "bbdatastub.h").read_text()

    if cpp.count('#include "bbdata.h"') != 1:
        fail("bbdata.cpp does not route function.h at bbdata.h")
    if "function.h" in cpp:
        fail("bbdata.cpp still includes function.h")
    if cpp.count("TFixedIHeapClass BulletTypes;") != 1:
        fail("the BulletTypes global was not narrowed to the stub instantiation")
    if "((void const *&)bullet.ImageData)" not in cpp:
        fail("One_Time does not carry the shipped NDEBUG assignment")
    if "#ifdef NDEBUG" not in cpp:
        fail("One_Time lost its shipped NDEBUG branch")
    if "operator new(size_t)" not in cpp or cpp.count("BulletTypes.Alloc()") != 1:
        fail("the heap operator is not the shipped pair")
    if cpp.count("BulletTypes.Free(") != 1:
        fail("operator delete is not the shipped heap free")

    guard = "#ifndef BBDATA_H\n#define BBDATA_H\n\n#include \"bbdatastub.h\"\n"
    if guard not in header:
        fail("bbdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("Read_INI is not de-virtualised")
    if "class BulletTypeClass : public ObjectTypeClass" not in header:
        fail("BulletTypeClass does not derive from the flattened base")

    for name in CLOSURE:
        if name not in stub:
            fail("the stub is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef BBDATASTUB_H",
                   "BULLET_HEAP_CAPACITY = 18",
                   "BULLET_HEAP_SLOT = 512",
                   "class CCINIClass",
                   "class MFCD",
                   "typedef enum RTTIType : unsigned char",
                   "typedef enum ArmorType : unsigned char",
                   "typedef enum BulletType : char",
                   "class ObjectTypeClass",
                   "class BulletTypeClass;",
                   "#define _MAX_FNAME 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    command = list(CLANG) + ["-I" + str(root), "-c", "bbdata.cpp",
                             "-o", str(root / "bbdata.o")]
    result = subprocess.run(command, cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        fail("the extraction does not compile:\n" + result.stderr)
    (root / "bbdata.o").unlink(missing_ok=True)


def probe(root: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + ["-I" + str(root), str(source),
                                 str(root / "bbdata.cpp"), "-o", str(binary)]
        result = subprocess.run(command, capture_output=True, text=True)
        if result.returncode != 0:
            fail("the probe does not compile:\n" + result.stderr)
        run = subprocess.run([str(binary)], capture_output=True, text=True)
        if run.returncode != 0:
            fail("the probe exited %d" % run.returncode)
        lines = run.stdout.splitlines()
        if tuple(lines) != EXPECTED:
            fail("the probe values are %r, expected %r" % (lines, EXPECTED))


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not (root / "bbdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_bbdata: function.h routed at bbdatastub.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
