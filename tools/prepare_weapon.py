#!/usr/bin/env python3
"""Normalise the ``weapon`` extraction for cpp2rust and pin its closure.

``REDALERT/WEAPON.CPP`` is the Red Alert weapon-type table. Measured: 109 own
live lines, class set ``['BulletTypeClass', 'CCINIClass',
'TFixedIHeapClass', 'WarheadTypeClass', 'WeaponTypeClass']``. The unit includes
``function.h``, the umbrella that pulls in the whole object model, so the
extraction routes it at ``weapon.h`` and supplies the reached collaborators in
``weaponstub.h``:

* ``WeaponType`` / ``ArmorType`` / ``WarheadType`` / ``BulletType`` / ``MPHType``
  / ``ThreatType`` / ``VocType`` / ``AnimType`` -- the shipped enumerators
  (``DEFINES.H:2691-2749``, ``:2758-2767``, ``:2667-2683``, ``:1336-1364``,
  ``:1150-1164``, ``:922-937``, ``:3152-...``, ``:2245-2343``);
* ``fixed`` -- the 32-bit value, integer and numerator/denominator
  constructors, ASCII constructor and integer multiply/conversion
  (``FIXED.H:81-206``, ``FIXED.CPP:56-148``);
* ``TFixedIHeapClass<WeaponTypeClass>`` -- the bounded, de-virtualised heap
  (``HEAP.H:171-193``, ``HEAP.CPP:222-293``, ``:446-478``);
* ``WarheadTypeClass`` / ``BulletTypeClass`` -- the reached pointer members and
  the two static lookup bodies (``WARHEAD.H:43-114``, ``WARHEAD.CPP:140-146``,
  ``TYPE.H:1366-1524``, ``BBDATA.CPP:248-251``);
* ``CCINIClass`` -- ``Is_Present``, ``Get_Int``, ``Get_Bool``, ``Get_String``,
  ``Get_Fixed`` and the six typed readers ``Read_INI`` reaches
  (``INI.H:73``, ``INI.CPP:808-829``, ``:981-1021``, ``:1075-1097``,
  ``:1225-1234``, ``CCINI.CPP:248-255``, ``:279-283``, ``:331-335``,
  ``:531-536``, ``:588-593``, ``:725-737``, ``:842-854``);
* ``stricmp`` -- the C-library case-insensitive compare the two name lookups
  reach; ``libcshim`` has no entry for it.

One mechanical pre-transform is asserted here: ``for (ArmorType index = ...;
index++)`` becomes the explicit ``index = (ArmorType)(index + 1)`` -- clang
rejects enum increment, MSVC accepts it.

What the pre-pass does, idempotently:

1. asserts the routing, the pre-transform and the closure names;
2. compiles the extraction to **0 errors** under the exact flags
   ``compile_commands.json`` uses;
3. compiles and runs a probe over the stub's pinned values: every enumerator
   prefix, the heap boundary, ``sizeof(WeaponTypeClass)``, the four ``fixed``
   spellings the harness pins, the heap's allocation/free order, and the six
   typed INI readers over a populated table.

Usage: prepare_weapon.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "weapon"

# The pinned closure values, printed by the probe and compared verbatim.
PROBE = r"""
#include "weapon.h"
#include <cstdio>
int main()
{
	std::printf("weapon %d %d %d %d %d\n",
		(int)WEAPON_NONE, (int)WEAPON_COLT45, (int)WEAPON_REDEYE,
		(int)WEAPON_COUNT, (int)WEAPON_FIRST);
	std::printf("bullet %d %d %d %d %d\n",
		(int)BULLET_NONE, (int)BULLET_INVISIBLE, (int)BULLET_NUKE_DOWN,
		(int)BULLET_COUNT, (int)BULLET_FIRST);
	std::printf("armor %d %d %d\n",
		(int)ARMOR_NONE, (int)ARMOR_CONCRETE, (int)ARMOR_COUNT);
	std::printf("warhead %d %d %d\n",
		(int)WARHEAD_NONE, (int)WARHEAD_NUKE, (int)WARHEAD_COUNT);
	std::printf("mph %d %d %d %d\n",
		(int)MPH_IMMOBILE, (int)MPH_MEDIUM, (int)MPH_LIGHT_SPEED,
		(int)MPH_FAST);
	std::printf("threat %d %d %d %d\n",
		(int)THREAT_NORMAL, (int)THREAT_AIR, (int)THREAT_INFANTRY,
		(int)THREAT_BOATS);
	std::printf("voc %d %d %d\n",
		(int)VOC_NONE, (int)VOC_MINELAY1, (int)VOC_ACKNOWL);
	std::printf("anim %d\n", (int)ANIM_NONE);
	std::printf("heap %d %d\n",
		(int)WEAPON_HEAP_CAPACITY, (int)WEAPON_HEAP_SLOT);
	std::printf("size %d fixed %d\n",
		(int)sizeof(WeaponTypeClass), (int)sizeof(fixed));

	fixed one(1), step(1, 256), half("50%"), decimal("25.5"), nullascii;
	std::printf("fixed %u %u %u %u %u\n",
		one.Raw_Bits(), step.Raw_Bits(), half.Raw_Bits(),
		decimal.Raw_Bits(), nullascii.Raw_Bits());

	WeaponHeap heap;
	std::printf("fresh %d %d\n", heap.Count(), heap.Capacity());
	WeaponTypeClass * first = heap.Alloc();
	WeaponTypeClass * second = heap.Alloc();
	std::printf("alloc %d %d %d %d\n", first ? 1 : 0, heap.ID(first),
		heap.ID(second), heap.Count());
	std::printf("ptr %d %d\n", heap.Ptr(0) == first, heap.Ptr(1) == second);
	heap.Free(first);
	std::printf("free %d %d %d\n", heap.Count(), heap.Ptr(0) == second,
		heap.Free(first));

	static char const * const warheads[WARHEAD_COUNT] = {
		"SA", "HE", "AP", "FIRE", "HP", "TESLA", "DOG", "NUKE"
	};
	static char const * const bullets[BULLET_COUNT] = {
		"INVISIBLE", "CANNON", "ACK", "TORPEDO", "FROG", "HEAT",
		"LASER", "LOBBED", "BOMBLET", "BALLISTIC", "PARACHUTE",
		"FIREBALL", "DOG", "CATAPULT", "AAMISSILE", "GPS", "NUKEUP",
		"NUKEDOWN"
	};
	for (int index = 0; index < WARHEAD_COUNT; index++) {
		WarheadTypeClass * ptr = WarheadTable().Alloc();
		ptr->ID = index;
		ptr->IniName = warheads[index];
	}
	for (int index = 0; index < BULLET_COUNT; index++) {
		BulletTypeClass * ptr = BulletTable().Alloc();
		ptr->ID = index;
		ptr->IniName = bullets[index];
	}

	CCINIClass ini;
	ini.Put_String("SA", "Speed", "50");
	ini.Put_String("SA", "Range", "1.5");
	ini.Put_String("SA", "Report", "ACKNO");
	ini.Put_String("SA", "Warhead", "HE");
	ini.Put_String("SA", "Projectile", "CANNON");
	std::printf("ini %d %d %d %d %d %d %d\n",
		ini.Is_Present("SA"),
		(int)ini.Get_MPHType("SA", "Speed", MPH_IMMOBILE),
		(int)ini.Get_Lepton("SA", "Range", 0),
		(int)ini.Get_VocType("SA", "Report", VOC_NONE),
		(int)ini.Get_WarheadType("SA", "Warhead", WARHEAD_NONE),
		(int)ini.Get_BulletType("SA", "Projectile", BULLET_NONE),
		(int)ini.Get_MPHType("SA", "Speed", MPH_MEDIUM));
	std::printf("absent %d %d %d %d %d\n",
		(int)ini.Get_MPHType("SA", "Absent", MPH_MEDIUM),
		(int)ini.Get_MPHType("SA", "Absent", MPH_IMMOBILE),
		(int)ini.Get_Lepton("SA", "Absent", 0),
		(int)ini.Get_VocType("SA", "Absent", VOC_NONE),
		(int)ini.Get_AnimType("SA", "Absent", ANIM_NONE));
	return 0;
}
"""

EXPECTED = (
    "weapon -1 0 34 35 0",
    "bullet -1 0 17 18 0",
    "armor 0 4 5",
    "warhead -1 7 8",
    "mph 0 18 255 40",
    "threat 0 4 8 128",
    "voc -1 4 5",
    "anim -1",
    "heap 64 128",
    # `WeaponTypeClass` is 64 bytes on this host and the heap slot is 128.
    "size 64 fixed 4",
    # 1, 1/256, 50%, 25.5, default
    "fixed 65536 256 32768 1671168 0",
    "fresh 0 64",
    "alloc 1 0 1 2",
    "ptr 1 1",
    # `FixedIHeapClass::Free` returns false even after a successful free.
    "free 1 1 0",
    # Speed 50 -> 128, Range 1.5 -> 384, ACKNO -> 5, HE -> 1, CANNON -> 1.
    "ini 1 128 384 5 1 1 128",
    # Absent typed keys: the default speed 18 -> 17, then 0, 0, VOC_NONE,
    # ANIM_NONE.
    "absent 17 0 0 -1 -1",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

# Names the closure must carry, and names it must not.
CLOSURE = (
    "WEAPON_NONE", "WEAPON_COLT45", "WEAPON_REDEYE", "WEAPON_COUNT",
    "WEAPON_FIRST",
    "ARMOR_NONE", "ARMOR_CONCRETE", "ARMOR_COUNT", "ARMOR_FIRST",
    "WARHEAD_NONE", "WARHEAD_NUKE", "WARHEAD_COUNT", "WARHEAD_FIRST",
    "BULLET_NONE", "BULLET_NUKE_DOWN", "BULLET_COUNT", "BULLET_FIRST",
    "MPH_IMMOBILE", "MPH_MEDIUM", "MPH_LIGHT_SPEED",
    "THREAT_NORMAL", "THREAT_AIR", "THREAT_INFANTRY", "THREAT_BOATS",
    "VOC_NONE", "VOC_MINELAY1", "VOC_ACKNOWL", "ANIM_NONE", "LEPTON",
    "WEAPON_HEAP_CAPACITY", "WEAPON_HEAP_SLOT", "WeaponHeapStorage",
    "WeaponHeap", "Alloc", "Free", "Ptr", "ID", "Count", "Capacity",
    "WarheadTypeClass", "As_Pointer", "IsWallDestroyer",
    "BulletTypeClass", "As_Reference", "IsAntiAircraft", "IsAntiGround",
    "WarheadTable", "BulletTable", "ArmorName",
    "fixed", "PRECISION", "Raw_Bits",
    "CCINIClass", "Is_Present", "Get_Int", "Get_Bool", "Get_String",
    "Get_Fixed", "Get_MPHType", "Get_Lepton", "Get_VocType",
    "Get_AnimType", "Get_WarheadType", "Get_BulletType",
    "Voc_From_Name", "Voc_Name", "Anim_From_Name", "Anim_Name",
    "stricmp", "NoInitClass",
)

FORBIDDEN = ("function.h", "GadgetClass", "ControlClass", "ObjectClass",
             "ObjectTypeClass", "HouseClass", "BuildingTypeClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_weapon: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "weapon.cpp").read_text()
    header = (root / "weapon.h").read_text()
    stub = (root / "weaponstub.h").read_text()

    if cpp.count('#include "weapon.h"') != 1:
        fail("weapon.cpp does not route function.h at weapon.h")
    if "function.h" in cpp:
        fail("weapon.cpp still includes function.h")
    if cpp.count("WeaponHeap Weapons;") != 1:
        fail("the Weapons global was not narrowed to the stub instantiation")
    if cpp.count("index = (ArmorType)(index + 1)") != 1:
        fail("the enum-increment loop was not rewritten")
    if "ArmorType index = ARMOR_FIRST; index < ARMOR_COUNT; index++)" in cpp:
        fail("an enum increment survived")

    guard = "#ifndef WEAPON_H\n#define WEAPON_H\n\n#include \"weaponstub.h\"\n"
    if guard not in header:
        fail("weapon.h does not include the stub after its guard")

    for name in CLOSURE:
        if name not in stub:
            fail("the stub is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef WEAPONSTUB_H",
                   "WEAPON_HEAP_CAPACITY = 64",
                   "WEAPON_HEAP_SLOT = 128",
                   "class CCINIClass",
                   "inline int stricmp",
                   "typedef enum WeaponType : char",
                   "typedef enum ArmorType : unsigned char",
                   "typedef enum WarheadType : char",
                   "typedef enum BulletType : char",
                   "inline WarheadHeap & WarheadTable(void)",
                   "inline BulletHeap & BulletTable(void)",
                   "class WeaponTypeClass;"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    command = list(CLANG) + ["-I" + str(root), "-c", "weapon.cpp",
                             "-o", str(root / "weapon.o")]
    result = subprocess.run(command, cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        fail("the extraction does not compile:\n" + result.stderr)
    (root / "weapon.o").unlink(missing_ok=True)


def probe(root: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "probe.cpp"
        binary = Path(tmp) / "probe"
        source.write_text(PROBE)
        command = list(CLANG) + ["-I" + str(root), str(source), "-o", str(binary)]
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
    if not (root / "weapon.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_weapon: function.h routed at weaponstub.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
