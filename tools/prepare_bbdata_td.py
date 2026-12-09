#!/usr/bin/env python3
"""Normalise the ``bbdata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/BBDATA.CPP`` is the Tiberian Dawn bullet-type table. Measured:
495 own live lines, class set ``['BulletTypeClass', 'MixFileClass',
'ObjectTypeClass', 'RawFileClass']``. The unit includes ``function.h``, the
umbrella that pulls in the whole object model, so the extraction routes it at
``bbdata.h`` and supplies the reached collaborators in ``bbdatastub.h`` and
``bbdatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened base
  (``TYPE.H:232-270`` / ``:272-365``) with the shipped constructor bodies
  (``OBJECT.CPP:113-139`` over ``ABSTRACT.CPP:99-104``) and the de-virtualised
  derived declaration in ``bbdata.h``;
* ``BulletType`` / ``WarheadType`` / ``ArmorType`` / ``MPHType`` / ``AnimType``
  -- the shipped enumerations (``DEFINES.H:768-802``, ``:1778-1797``,
  ``:1849-1857``, ``:611-625``, ``:1414``), with ``BULLET_COUNT`` at 19;
* ``RawFileClass`` / ``FileClass`` -- de-virtualised to the two calls
  ``One_Time`` makes (the filename constructor and ``Is_Available``); the stub
  reports the shape absent so the unit takes its shipped
  ``MixFileClass::Retrieve`` branch;
* ``MixFileClass::Retrieve`` (``MIXFILE.H:55``) -- flattened to the
  deterministic name token described in the stub;
* ``Load_Alloc_Data`` (``FUNCTION.H``) -- the shipped whole-file allocator
  body in ``bbdatastub.cpp``;
* ``_makepath`` / ``_MAX_FNAME`` / ``_MAX_EXT`` / ``_MAX_PATH`` -- the MSVC CRT
  path helper.

The one mechanical pre-transform is asserted here: ``#include "function.h"``
becomes ``#include "bbdata.h"`` (the shipped ``#include "bbdata.h"`` is already
in the unit). ``One_Time`` compiles the shipped ``NDEBUG`` branch; the
``PETROGLYPH_EXAMPLE_MOD`` table entry is not part of the shipped build.

What the pre-pass does, idempotently:

1. asserts the routing, the pre-transform and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the five enumerations,
   ``sizeof`` of the three classes, every one of the nineteen table entries in
   shipped order, the constructor's writes, and the ``One_Time`` image tokens.

Usage: prepare_bbdata_td.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "bbdata_td")

PROBE = r"""
#include "bbdata.h"
#include <cstdio>

int main()
{
	std::printf("enum %d %d %d %d %d %d %d\n", (int)BULLET_NONE,
		(int)BULLET_SNIPER, (int)BULLET_TREXBITE, (int)BULLET_COUNT,
		(int)BULLET_FIRST, (int)WARHEAD_FEEDME, (int)ARMOR_CONCRETE);
	std::printf("enum2 %d %d %d %d\n", (int)MPH_LIGHT_SPEED,
		(int)ANIM_ATOM_BLAST, (int)ANIM_NONE, (int)WARHEAD_COUNT);
	std::printf("size %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(BulletTypeClass));

	for (int i = 0; i < BULLET_COUNT; i++) {
		BulletTypeClass const & b = BulletTypeClass::As_Reference((BulletType)i);
		std::printf("ref %d %d %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
			i, (int)b.Type, b.IniName,
			b.IsHigh, b.IsHoming, b.IsArcing, b.IsDropping, b.IsInvisible,
			b.IsProximityArmed, b.IsFlameEquipped, b.IsFueled, b.IsFaceless,
			b.IsInaccurate, b.IsTranslucent, b.IsAntiAircraft,
			b.Arming, b.Range, (int)b.MaxSpeed, b.ROT, (int)b.Warhead,
			(int)b.Explosion, (int)b.Armor, (int)b.MaxStrength);
	}

	BulletTypeClass::One_Time();
	for (int i = 0; i < BULLET_COUNT; i++) {
		BulletTypeClass const & b = BulletTypeClass::As_Reference((BulletType)i);
		std::printf("token %d %u\n", i, (unsigned)(size_t)b.ImageData);
	}

	BulletTypeClass fresh(BULLET_HE, "ABCDEFGHI", true, false, true, false,
		true, false, true, false, true, false, true, false,
		7, 9, MPH_FAST, 5, WARHEAD_FIRE, ANIM_FRAG1);
	std::printf("fresh %d %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
		(int)fresh.Type, fresh.IniName, fresh.Name,
		fresh.IsHigh, fresh.IsHoming, fresh.IsArcing, fresh.IsDropping,
		fresh.IsInvisible, fresh.IsProximityArmed, fresh.IsFlameEquipped,
		fresh.IsFueled, fresh.IsFaceless, fresh.IsInaccurate,
		fresh.IsTranslucent, fresh.IsAntiAircraft, fresh.Arming, fresh.Range,
		(int)fresh.MaxSpeed, fresh.ROT, (int)fresh.Warhead,
		(int)fresh.Explosion, (int)fresh.Armor, (int)fresh.MaxStrength);
	return 0;
}
"""

EXPECTED = (
    # `DEFINES.H:768-802`, `:1778-1797`, `:1849-1857`.
    "enum -1 0 18 19 0 11 4",
    # `MPH_LIGHT_SPEED` 255, `ANIM_ATOM_BLAST` 60, `ANIM_NONE` -1,
    # `WARHEAD_COUNT` 12.
    "enum2 255 60 -1 12",
    # Native x86-64 layout of the shipped declarations (`TYPE.H:232-365`,
    # `:1195-1310`); the bitfields pack into one 32-bit word.
    "size 16 40 56",
    # `BBDATA.CPP:45-300`, the nineteen table entries in `Pointers` order.
    # Entry 0 is `ClassSniper`, spelled `BULLET_BULLET` in the shipped source.
    "ref 0 1 50cal 0 0 0 0 1 0 0 0 1 0 0 0 0 0 255 0 8 12 0 0",
    "ref 1 1 50cal 0 0 0 0 1 0 0 0 1 0 0 0 0 0 255 0 0 12 0 0",
    "ref 2 2 120mm 0 0 0 0 0 0 0 0 1 0 0 0 0 0 100 0 2 6 0 0",
    "ref 3 3 120mm 1 0 1 0 0 0 0 0 1 1 0 0 0 0 30 0 1 7 0 0",
    "ref 4 4 DRAGON 1 1 0 0 0 1 1 1 0 1 1 1 7 0 60 5 1 2 0 0",
    "ref 5 5 DRAGON 1 1 0 0 0 1 1 1 0 1 1 1 9 0 60 7 1 2 0 0",
    "ref 6 6 MISSILE 1 1 0 0 0 1 1 1 0 0 0 1 0 0 100 10 2 4 0 0",
    "ref 7 7 DRAGON 1 1 0 0 0 1 1 1 0 0 1 1 3 0 60 5 2 5 0 0",
    "ref 8 8 FLAME 0 0 0 0 1 0 0 1 0 0 0 0 12 12 40 0 3 -1 0 0",
    "ref 9 9 FLAME 0 0 0 0 1 0 0 1 0 0 0 0 12 12 40 0 1 -1 0 0",
    "ref 10 10 BOMBLET 1 0 0 1 0 0 0 0 1 0 1 0 24 24 12 0 3 9 0 0",
    "ref 11 11 BOMB 1 0 1 0 0 0 0 0 1 1 1 0 0 0 12 0 1 5 0 0",
    "ref 12 12 Laser 1 0 0 0 1 0 0 0 1 0 0 0 0 0 255 0 4 -1 0 0",
    "ref 13 13 ATOMICUP 1 0 0 0 0 1 0 0 1 0 0 0 0 0 100 0 1 2 0 0",
    "ref 14 14 ATOMICDN 1 0 0 0 0 1 0 0 1 0 0 0 0 0 100 0 1 60 0 0",
    "ref 15 15 MISSILE 1 0 0 0 0 1 1 1 0 0 0 0 10 0 40 10 3 10 0 0",
    "ref 16 16 50cal 1 0 0 0 1 0 0 0 1 0 0 0 0 0 255 0 1 13 0 0",
    "ref 17 17 GORE 0 0 0 0 1 0 0 0 1 0 0 0 0 0 255 0 10 -1 0 0",
    "ref 18 18 CHEW 0 0 0 0 1 0 0 0 1 0 0 0 0 0 255 0 11 -1 0 0",
    # `One_Time`: the ten visible types get the FNV-1a token of
    # `<IniName>.SHP`; the nine invisible ones keep their null `ImageData`.
    "token 0 0",
    "token 1 0",
    "token 2 1769255359",
    "token 3 1769255359",
    "token 4 2023107465",
    "token 5 2023107465",
    "token 6 2781207669",
    "token 7 2023107465",
    "token 8 0",
    "token 9 0",
    "token 10 120675521",
    "token 11 1807674547",
    "token 12 0",
    "token 13 389130839",
    "token 14 4024279377",
    "token 15 2781207669",
    "token 16 0",
    "token 17 0",
    "token 18 0",
    # The shipped constructor writes every argument; `IniName` truncates to
    # its shipped eight characters plus the forced NUL (`TYPE.H:232-270`).
    "fresh 3 ABCDEFGH 0 1 0 1 0 1 0 1 0 1 0 1 0 7 9 40 5 3 2 0 0",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "BulletType", "BULLET_NONE", "BULLET_SNIPER", "BULLET_BULLET",
    "BULLET_APDS", "BULLET_HE", "BULLET_SSM", "BULLET_SSM2", "BULLET_SAM",
    "BULLET_TOW", "BULLET_FLAME", "BULLET_CHEMSPRAY", "BULLET_NAPALM",
    "BULLET_GRENADE", "BULLET_LASER", "BULLET_NUKE_UP", "BULLET_NUKE_DOWN",
    "BULLET_HONEST_JOHN", "BULLET_SPREADFIRE", "BULLET_HEADBUTT",
    "BULLET_TREXBITE", "BULLET_COUNT", "BULLET_FIRST",
    "WarheadType", "WARHEAD_NONE", "WARHEAD_SA", "WARHEAD_HE", "WARHEAD_AP",
    "WARHEAD_FIRE", "WARHEAD_LASER", "WARHEAD_PB", "WARHEAD_FIST",
    "WARHEAD_FOOT", "WARHEAD_HOLLOW_POINT", "WARHEAD_SPORE",
    "WARHEAD_HEADBUTT", "WARHEAD_FEEDME", "WARHEAD_COUNT",
    "ArmorType", "ARMOR_NONE", "ARMOR_WOOD", "ARMOR_ALUMINUM", "ARMOR_STEEL",
    "ARMOR_CONCRETE", "ARMOR_COUNT",
    "MPHType", "MPH_IMMOBILE", "MPH_VERY_SLOW", "MPH_KINDA_SLOW",
    "MPH_SLOW", "MPH_SLOW_ISH", "MPH_MEDIUM_SLOW", "MPH_MEDIUM",
    "MPH_MEDIUM_FAST", "MPH_MEDIUM_FASTER", "MPH_FAST", "MPH_ROCKET",
    "MPH_VERY_FAST", "MPH_LIGHT_SPEED",
    "AnimType", "ANIM_NONE", "ANIM_FRAG1", "ANIM_VEH_HIT1", "ANIM_VEH_HIT2",
    "ANIM_VEH_HIT3", "ANIM_ART_EXP1", "ANIM_NAPALM2", "ANIM_NAPALM3",
    "ANIM_PIFF", "ANIM_PIFFPIFF", "ANIM_ATOM_BLAST",
    "FileClass", "RawFileClass", "MixFileClass", "Retrieve",
    "Load_Alloc_Data", "_makepath", "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH",
    "TXT_NONE", "SEEK_SET", "SEEK_CUR", "SEEK_END",
    "AbstractTypeClass", "ObjectTypeClass", "IniName", "Name",
    "IsCrushable", "IsStealthy", "IsSelectable", "IsLegalTarget",
    "IsInsignificant", "IsImmune", "IsFlammable", "IsSentient", "Armor",
    "MaxStrength", "ImageData", "RadarIcon",
    "BulletTypeClass", "As_Reference", "One_Time", "Pointers",
)

FORBIDDEN = ("function.h", "GadgetClass", "ControlClass", "HouseClass",
             "BuildingTypeClass", "WeaponTypeClass", "TFixedIHeapClass",
             "CCINIClass", "CCFileClass", "RTTIType", "RTTI_BULLETTYPE")


def fail(message: str) -> None:
    raise SystemExit("prepare_bbdata_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "bbdata.cpp").read_text()
    header = (root / "bbdata.h").read_text()
    stub = (root / "bbdatastub.h").read_text()
    stub_cpp = (root / "bbdatastub.cpp").read_text()

    if cpp.count('#include\t"bbdata.h"') + cpp.count('#include "bbdata.h"') != 1:
        fail("bbdata.cpp does not include the routed bbdata.h")
    if "function.h" in cpp:
        fail("bbdata.cpp still includes function.h")
    if cpp.count("static BulletTypeClass const Class") != 19:
        fail("the shipped table is not nineteen static entries")
    if "PETROGLYPH_EXAMPLE_MOD" not in cpp:
        fail("the shipped optional-entry guard is missing")
    if "BulletTypeClass const * const BulletTypeClass::Pointers[BULLET_COUNT]" not in cpp:
        fail("the shipped Pointers array is missing")
    if cpp.count("As_Reference(index)") != 1:
        fail("One_Time does not use As_Reference")
    if cpp.count("MixFileClass::Retrieve(fullname)") != 1:
        fail("One_Time lost the shipped mixfile branch")
    if cpp.count("Load_Alloc_Data(file)") != 1:
        fail("One_Time lost the shipped allocator branch")

    guard = "#ifndef BBDATA_TD_H\n#define BBDATA_TD_H\n\n#include \"bbdatastub.h\"\n"
    if guard not in header:
        fail("bbdata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class BulletTypeClass : public ObjectTypeClass",
                   "static BulletTypeClass const & As_Reference(BulletType type)",
                   "static BulletTypeClass const * const Pointers[BULLET_COUNT]"):
        if needle not in header:
            fail("bbdata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef BBDATASTUB_TD_H",
                   "BULLET_COUNT",
                   "BULLET_NONE=-1",
                   "class FileClass",
                   "class RawFileClass : public FileClass",
                   "class MixFileClass",
                   "void * Load_Alloc_Data(FileClass & file);",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    if stub_cpp.count("void * Load_Alloc_Data(FileClass & file)") != 1:
        fail("bbdatastub.cpp does not define the shipped allocator")
    if "new char [size]" not in stub_cpp or "file.Read(ptr, size)" not in stub_cpp:
        fail("the allocator body is not the shipped allocate-and-read")


def compile_extraction(root: Path) -> None:
    for unit in ("bbdata.cpp", "bbdatastub.cpp"):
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
            str(root / "bbdata.cpp"), str(root / "bbdatastub.cpp"),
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
    if not (root / "bbdata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_bbdata_td: function.h routed at bbdata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
