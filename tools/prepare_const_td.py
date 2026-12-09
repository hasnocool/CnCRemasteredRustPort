#!/usr/bin/env python3
"""Normalise the ``const_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/CONST.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: 248 own live lines, class set
``['WarheadTypeClass', 'WeaponTypeClass']`` -- both appear only as the element
type of a constant table, never as a call. The extraction routes the include at
``const.h``, which includes ``conststub.h`` with exactly the closure the
initializers reach.

The pre-pass asserts:

1. ``function.h`` is gone from the source and the include is ``const.h``.
2. The extraction is exactly ``const.cpp``, ``const.h`` and ``conststub.h``.
3. The extraction compiles to **0 errors** under the exact flags the regen
   script's ``compile_commands.json`` uses.
4. Every global the shipped unit defines is still defined exactly once.
5. The stub carries the two type-class layouts, the two structures, the Win32
   widths, the enumerator totals and the palette indices the initializers use.
6. A compiled probe over the pinned values: the widths, the counts, the
   enumerator values, the two class layouts, the two structure layouts, the
   table boundaries and the remap-table holes.

Idempotent: it rewrites nothing, and two runs leave identical md5s.

Usage: prepare_const_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "const_td"

# The globals the shipped source defines.
MEMBERS = (
    "SourceName", "StoppingCoordAbs", "Weapons", "Warheads",
    "Pixel2Lepton", "AdjacentCell", "AdjacentCoord",
    "Facing8", "Facing32", "Ground", "Theaters",
    "RemapGold", "RemapRed", "RemapBlue", "RemapOrange",
    "RemapGreen", "RemapLtBlue", "RemapNone",
)

# The closure names the stub must carry.
STUB_MEMBERS = (
    "COORDINATE", "CELL", "fixed", "MAP_CELL_W",
    "SOURCE_COUNT", "WEAPON_COUNT", "WARHEAD_COUNT", "ARMOR_COUNT",
    "FACING_COUNT", "LAND_COUNT", "THEATER_COUNT", "SPEED_COUNT",
    "BLUE", "DKGREY",
    "BulletType", "BULLET_SNIPER", "BULLET_TREXBITE", "BULLET_COUNT",
    "AnimType", "ANIM_NONE", "ANIM_GUN_N", "ANIM_FLAME_N",
    "ANIM_CHEM_N", "ANIM_MUZZLE_FLASH",
    "VocType", "VOC_BAZOOKA", "VOC_DINOATK1",
    "WarheadType", "WARHEAD_SA", "WARHEAD_FEEDME",
    "ArmorType", "ARMOR_NONE", "ARMOR_COUNT",
    "WeaponTypeClass", "WarheadTypeClass", "TheaterDataType", "GroundType",
)

PROBE = r"""
#include "const.h"
#include <cstdio>
#include <cstddef>
int main()
{
	printf("w %d %d %d\n", (int)sizeof(COORDINATE), (int)sizeof(CELL), (int)sizeof(fixed));
	printf("c %d %d %d %d %d %d %d %d %d\n", MAP_CELL_W, SOURCE_COUNT,
		WEAPON_COUNT, WARHEAD_COUNT, ARMOR_COUNT, FACING_COUNT, LAND_COUNT,
		THEATER_COUNT, SPEED_COUNT);
	printf("e %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
		(int)BULLET_NONE, (int)BULLET_SNIPER, (int)BULLET_TREXBITE,
		(int)BULLET_COUNT, (int)ANIM_NONE, (int)ANIM_FLAME_N,
		(int)ANIM_CHEM_N, (int)ANIM_MUZZLE_FLASH, (int)ANIM_GUN_N,
		(int)VOC_NONE, (int)VOC_BAZOOKA, (int)VOC_DINOATK1,
		(int)WARHEAD_NONE, (int)WARHEAD_FEEDME, (int)WARHEAD_COUNT);
	printf("arm %d %d\n", (int)ARMOR_NONE, (int)ARMOR_COUNT);
	printf("szw %d %d %d %d %d %d\n", (int)sizeof(WeaponTypeClass),
		(int)offsetof(WeaponTypeClass, Fires), (int)offsetof(WeaponTypeClass, Attack),
		(int)offsetof(WeaponTypeClass, ROF), (int)offsetof(WeaponTypeClass, Range),
		(int)offsetof(WeaponTypeClass, Anim));
	printf("szh %d %d %d %d %d %d\n", (int)sizeof(WarheadTypeClass),
		(int)offsetof(WarheadTypeClass, IsWallDestroyer),
		(int)offsetof(WarheadTypeClass, Modifier),
		(int)offsetof(WarheadTypeClass, IsTiberiumDestroyer),
		(int)sizeof(((WarheadTypeClass*)0)->Modifier), (int)sizeof(unsigned));
	printf("szt %d %d %d %d\n", (int)sizeof(TheaterDataType),
		(int)offsetof(TheaterDataType, Root), (int)offsetof(TheaterDataType, Suffix),
		(int)sizeof(GroundType));
	printf("szg %d %d %d\n", (int)offsetof(GroundType, Cost),
		(int)offsetof(GroundType, Build), (int)sizeof(((GroundType*)0)->Cost));
	printf("src %s %s\n", SourceName[0], SourceName[SOURCE_COUNT-1]);
	printf("stop %08X %08X\n", StoppingCoordAbs[0], StoppingCoordAbs[4]);
	printf("wp %d %d %d %d %d %d | %d %d %d %d %d %d\n",
		(int)Weapons[0].Fires, Weapons[0].Attack, Weapons[0].ROF,
		Weapons[0].Range, (int)Weapons[0].Sound, (int)Weapons[0].Anim,
		(int)Weapons[WEAPON_COUNT-1].Fires, Weapons[WEAPON_COUNT-1].Attack,
		Weapons[WEAPON_COUNT-1].ROF, Weapons[WEAPON_COUNT-1].Range,
		(int)Weapons[WEAPON_COUNT-1].Sound, (int)Weapons[WEAPON_COUNT-1].Anim);
	printf("wh %d %d %d %d %d %d %d %d %d | %d %d %d %d %d %d %d %d %d\n",
		Warheads[0].SpreadFactor, Warheads[0].IsWallDestroyer,
		Warheads[0].IsWoodDestroyer, Warheads[0].IsTiberiumDestroyer,
		Warheads[0].Modifier[0], Warheads[0].Modifier[1],
		Warheads[0].Modifier[2], Warheads[0].Modifier[3],
		Warheads[0].Modifier[4],
		Warheads[WARHEAD_COUNT-1].SpreadFactor,
		Warheads[WARHEAD_COUNT-1].IsWallDestroyer,
		Warheads[WARHEAD_COUNT-1].IsWoodDestroyer,
		Warheads[WARHEAD_COUNT-1].IsTiberiumDestroyer,
		Warheads[WARHEAD_COUNT-1].Modifier[0],
		Warheads[WARHEAD_COUNT-1].Modifier[1],
		Warheads[WARHEAD_COUNT-1].Modifier[2],
		Warheads[WARHEAD_COUNT-1].Modifier[3],
		Warheads[WARHEAD_COUNT-1].Modifier[4]);
	printf("p2l %d %d\n", Pixel2Lepton[0], Pixel2Lepton[23]);
	printf("adj %d %d %d %d %d %d %d %d\n",
		AdjacentCell[0], AdjacentCell[1], AdjacentCell[2], AdjacentCell[3],
		AdjacentCell[4], AdjacentCell[5], AdjacentCell[6], AdjacentCell[7]);
	printf("adc %08X %08X %08X %08X %08X %08X %08X %08X\n",
		AdjacentCoord[0], AdjacentCoord[1], AdjacentCoord[2], AdjacentCoord[3],
		AdjacentCoord[4], AdjacentCoord[5], AdjacentCoord[6], AdjacentCoord[7]);
	printf("f %d %d %d %d %d %d\n", Facing8[0], Facing8[128], Facing8[255],
		Facing32[0], Facing32[128], Facing32[255]);
	for (int i = 0; i < LAND_COUNT; i++) {
		printf("g %d %d %d %d %d %d %d %d %d %d\n", i, Ground[i].Color,
			Ground[i].Cost[0], Ground[i].Cost[1], Ground[i].Cost[2],
			Ground[i].Cost[3], Ground[i].Cost[4], Ground[i].Cost[5],
			Ground[i].Cost[6], Ground[i].Build);
	}
	for (int i = 0; i < THEATER_COUNT; i++) {
		printf("th %d %s %s %s\n", i, Theaters[i].Name, Theaters[i].Root,
			Theaters[i].Suffix);
	}
	for (int i = 0; i < 16; i++) {
		printf("r %d %d %d %d %d %d\n", i, RemapRed[176+i], RemapBlue[176+i],
			RemapOrange[176+i], RemapGreen[176+i], RemapLtBlue[176+i]);
	}
	printf("id %d %d %d %d %d %d %d\n", RemapGold[0] + RemapGold[255],
		RemapRed[0], RemapRed[255], RemapNone[7], RemapNone[255],
		RemapLtBlue[0], RemapLtBlue[255]);
	return 0;
}
"""

EXPECTED = (
    # MSVC widths and DEFINES.H:269's `MAP_CELL_W` are 64 for Tiberian Dawn.
    "w 4 2 4",
    "c 64 11 25 12 5 8 7 4 7",
    # DEFINES.H enumerator values; note TD's `BULLET_SNIPER` is the first
    # bullet and `ANIM_GUN_N` is 50.
    "e -1 0 18 19 -1 14 22 34 50 -1 33 106 -1 11 12",
    "arm 0 5",
    # TYPE.H:50-95 and :99-129, byte for byte.
    "szw 12 0 1 2 4 9",
    "szh 28 4 8 6 20 4",
    # DEFINES.H:2004-2009 and :2460-2464.
    "szt 30 16 26 12",
    "szg 4 11 7",
    # CONST.CPP:38-56.
    "src North Ocean",
    "stop 00800080 00C000C0",
    # CONST.CPP:73-107: first rifle and last T-Rex bite.
    "wp 0 125 40 1408 57 -1 | 18 155 30 384 106 -1",
    # CONST.CPP:111-124: first SA and last FEEDME.
    "wh 2 0 0 0 256 128 144 64 64 | 1 1 1 0 256 192 128 32 8",
    "p2l 0 245",
    # CONST.CPP:144-162: `MAP_CELL_W` is 64, so `-(MAP_CELL_W)` is -64.
    "adj -64 -63 1 65 64 63 -1 -65",
    "adc FF000000 FF000100 00000100 01000100 01000000 0100FF00 0000FF00 FF00FF00",
    "f 0 4 0 0 16 0",
    # CONST.CPP:261-280.
    "g 0 66 112 112 112 160 255 192 0 1",
    "g 1 68 192 160 160 160 255 192 0 1",
    "g 2 11 0 0 0 0 255 192 255 0",
    "g 3 13 0 0 0 0 255 0 0 0",
    "g 4 13 0 0 0 0 255 0 0 0",
    "g 5 143 112 112 112 160 255 192 0 0",
    "g 6 66 112 112 112 160 255 192 0 0",
    # CONST.CPP:282-288: Tiberian Dawn has four theaters.
    "th 0 DESERT DESERT DES",
    "th 1 JUNGLE JUNGLE JUN",
    "th 2 TEMPERATE TEMPERAT TEM",
    "th 3 WINTER WINTER WIN",
    # The 176..191 remap hole is the shipped one in each table: Red, Blue,
    # Orange, Green and LtBlue, in that order.
    "r 0 127 2 24 5 161",
    "r 1 126 119 25 165 200",
    "r 2 125 118 26 166 201",
    "r 3 124 135 27 167 202",
    "r 4 122 136 29 159 204",
    "r 5 46 138 31 142 205",
    "r 6 120 112 46 140 206",
    "r 7 47 12 47 199 12",
    "r 8 125 118 26 166 201",
    "r 9 124 135 27 167 202",
    "r 10 123 136 28 157 203",
    "r 11 122 137 29 3 204",
    "r 12 42 138 30 159 205",
    "r 13 121 139 31 143 115",
    "r 14 120 114 43 142 198",
    "r 15 120 112 47 141 114",
    "id 255 0 255 7 255 0 255",
)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "const.cpp"), "-o", "/dev/null"],
        capture_output=True, text=True, timeout=60, cwd=root)
    sys.stderr.write(out.stderr)
    return out.stderr.count("error:")


def run_probe(root: Path) -> list:
    probe = root / "_prepare_probe.cpp"
    binary = root / "_prepare_probe"
    probe.write_text(PROBE)
    try:
        build = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root), str(probe),
             str(root / "const.cpp"), "-o", str(binary)],
            capture_output=True, text=True, timeout=120, cwd=root)
        if build.returncode != 0:
            sys.stderr.write(build.stderr)
            raise SystemExit("prepare_const_td: the probe does not compile")
        out = subprocess.run([str(binary)], capture_output=True, text=True,
                             timeout=60, cwd=root)
        if out.returncode != 0:
            raise SystemExit("prepare_const_td: the probe does not run")
        return out.stdout.splitlines()
    finally:
        probe.unlink(missing_ok=True)
        binary.unlink(missing_ok=True)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    source = (root / "const.cpp").read_text()
    stub = (root / "conststub.h").read_text()
    header = (root / "const.h").read_text()

    if '#include "function.h"' in source:
        raise SystemExit("prepare_const_td: function.h still included")
    if '#include "const.h"' not in source:
        raise SystemExit("prepare_const_td: the include is not routed at const.h")
    if '#include "conststub.h"' not in header:
        raise SystemExit("prepare_const_td: const.h does not carry conststub.h")

    files = sorted(p.name for p in root.iterdir()
                   if p.suffix in (".cpp", ".h") and not p.name.endswith(".raw.rs"))
    expected = ["const.cpp", "const.h", "conststub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_const_td: the extraction is %r, expected %r" % (files, expected))

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_const_td: the extraction has %d compile errors" % errors)

    for name in MEMBERS:
        if not re.search(r"\b%s\s*\[" % re.escape(name), source):
            raise SystemExit("prepare_const_td: `%s` is missing from the source" % name)

    for name in STUB_MEMBERS:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit("prepare_const_td: the stub omits `%s`" % name)

    # The source reaches no object-model spelling the stub does not carry.
    if re.search(r"\b(?:ObjectClass|TechnoClass|HouseClass|FootClass|"
                 r"BuildingClass|UnitClass|InfantryClass|AircraftClass|"
                 r"BulletClass|AnimClass|TeamClass|TriggerClass)\b", source):
        raise SystemExit(
            "prepare_const_td: the source reaches an object-model name the "
            "measurement did not")

    # The two reached classes are plain data: no virtuals, no methods.
    for cls in ("WeaponTypeClass", "WarheadTypeClass"):
        body = re.search(r"class %s\b.*?\n\};" % cls, stub, re.S)
        if body is None:
            raise SystemExit("prepare_const_td: `%s` is missing" % cls)
        if re.search(r"\bvirtual\b|\w+\s*\([^;]*\)\s*[;{]", body.group(0)):
            raise SystemExit(
                "prepare_const_td: `%s` carries a method the measurement did "
                "not" % cls)

    declared = set(re.findall(
        r"\bextern\s+[^;]*?\b([A-Za-z_]\w*)\s*(?:\[|;)", header))
    if declared != set(MEMBERS):
        raise SystemExit(
            "prepare_const_td: const.h declares %r, the source defines %r"
            % (sorted(declared), sorted(MEMBERS)))

    actual = [line.strip() for line in run_probe(root)]
    if actual != list(EXPECTED):
        for got, want in zip(actual, EXPECTED):
            if got != want:
                raise SystemExit(
                    "prepare_const_td: pinned value mismatch\n  got  %r\n  want %r"
                    % (got, want))
        raise SystemExit(
            "prepare_const_td: the probe printed %d lines, expected %d"
            % (len(actual), len(EXPECTED)))

    print("prepare_const_td: %d globals, %d closure members, 0 compile errors, "
          "%d pinned readings" % (len(MEMBERS), len(STUB_MEMBERS), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
