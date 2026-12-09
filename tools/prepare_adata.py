#!/usr/bin/env python3
"""Normalise the ``adata`` extraction for cpp2rust and pin its closure.

``REDALERT/ADATA.CPP`` is the Red Alert animation-type table. Measured: 2287
own live lines, class set ``['AnimTypeClass', 'ObjectTypeClass']``. The unit
includes ``function.h``, the umbrella that pulls in the whole object model, so
the extraction routes it at ``adata.h`` and supplies the reached collaborators
in ``adatastub.h`` / ``adatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened bases
  (``TYPE.H:50-110`` / ``:180-267``) with the shipped constructor bodies
  (``OBJECT.CPP:2173-2204`` over ``ABSTRACT.CPP:131-138``) in ``adata.h``;
* ``AnimTypeClass`` -- the shipped declaration (``TYPE.H:1662-1900``), apart
  from the dropped virtuals;
* ``AnimType`` / ``VocType`` / ``ArmorType`` / ``RTTIType`` / ``TheaterType``
  -- the shipped enumerations (``DEFINES.H:2245-2343``, ``:3152-3258``,
  ``:2758-2767``, ``:421-456``, ``:2946-2954``);
* ``TFixedIHeapClass<AnimTypeClass>`` -- the bounded heap ``Init_Heap``
  copies the 86 records onto (``HEAP.H:171-193``);
* ``MFCD::Retrieve`` -- flattened to the deterministic name token (FNV-1a,
  forced odd) both halves compute;
* ``_makepath`` / ``Theaters`` / ``LastTheater`` -- the CRT path helper and
  the three shipped theatre suffixes (``CONST.CPP:649-653``);
* ``fixed`` -- the damage field, narrowed to the constructors the table
  passes (``FIXED.H:81-97``).

What the pre-pass does, idempotently:

1. asserts the routing, the 86 shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the three classes, the heap fill, every table entry, the
   ``One_Time`` tokens and the ``Init`` theatre tokens.

Usage: prepare_adata.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "adata")

PROBE = r"""
#include "adata.h"
#include <cstdio>
int main()
{
	std::printf("size %d %d %d\n", (int)sizeof(AbstractTypeClass), (int)sizeof(ObjectTypeClass), (int)sizeof(AnimTypeClass));
	std::printf("enum %d %d %d %d %d %d %d\n", (int)ANIM_NONE, (int)ANIM_FBALL1, (int)ANIM_BEACON, (int)ANIM_BEACON_VIRTUAL, (int)ANIM_COUNT, (int)ANIM_FIRST, (int)RTTI_ANIMTYPE);
	std::printf("voc %d %d %d %d\n", (int)VOC_NONE, (int)VOC_MINEBLOW, (int)VOC_KABOOM30, (int)VOC_KABOOM25);
	AnimTypeClass::Init_Heap();
	std::printf("heap %d %d\n", AnimTypes.Count(), ANIM_HEAP_CAPACITY);
	for (int i = 0; i < ANIM_COUNT; i++) {
		AnimTypeClass const & a = AnimTypeClass::As_Reference((AnimType)i);
		std::printf("ref %d %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
			i, a.IniName, (int)a.RTTI, a.ID, a.FullName,
			(int)a.IsCrushable, (int)a.IsStealthy, (int)a.IsSelectable,
			(int)a.IsLegalTarget, (int)a.IsInsignificant, (int)a.IsImmune,
			(int)a.IsSentient, (int)a.IsFootprint, (int)a.Armor,
			(int)a.MaxStrength, (a.ImageData != 0), (a.DimensionData != 0),
			(a.RadarIcon != 0), (int)a.IsNormalized, (int)a.IsGroundLayer,
			(int)a.IsTranslucent, (int)a.IsWhiteTrans, (int)a.IsFlameThrower,
			(int)a.IsScorcher, (int)a.IsCraterForming, (int)a.IsSticky,
			(int)a.IsTheater, (int)a.Type, a.Size, a.Biggest, a.Damage.Raw,
			a.Delay, a.Start, a.LoopStart, a.LoopEnd, a.Stages, a.Loops,
			(int)a.Sound, (int)a.ChainTo, a.VirtualStages, a.VirtualScale,
			(a.VirtualName != 0), (int)a.VirtualAnim);
	}
	AnimTypeClass::One_Time();
	for (int i = 0; i < ANIM_COUNT; i++) {
		AnimTypeClass const & a = AnimTypeClass::As_Reference((AnimType)i);
		std::printf("token %d %u\n", i, (unsigned)(size_t)a.ImageData);
	}
	AnimTypeClass::Init(THEATER_TEMPERATE);
	for (int i = 0; i < ANIM_COUNT; i++) {
		AnimTypeClass const & a = AnimTypeClass::As_Reference((AnimType)i);
		std::printf("theater %d %u\n", i, (unsigned)(size_t)a.ImageData);
	}
	return 0;
}
"""

EXPECTED = (
    'size 36 320 392',
    'enum -1 0 80 85 86 0 4',
    'voc -1 34 76 77',
    'heap 86 128',
    'ref 0 FBALL1 4 0 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 1 0 0 0 67 6 0 1 0 0 -1 -1 1 77 -1 -1 256 0 -1',
    'ref 1 FB2 4 1 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 1 24 1 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 2 FRAG1 4 2 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 0 0 0 1 1 0 2 45 3 0 1 0 0 -1 -1 1 76 -1 29 256 0 -1',
    'ref 3 VEH-HIT1 4 3 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 1 1 0 3 30 4 0 1 0 0 -1 -1 1 77 -1 -1 256 0 -1',
    'ref 4 VEH-HIT2 4 4 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 1 1 0 4 21 1 0 1 0 0 -1 -1 1 50 -1 -1 256 0 -1',
    'ref 5 VEH-HIT3 4 5 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 1 0 5 19 3 0 1 0 0 -1 -1 1 50 -1 -1 256 0 -1',
    'ref 6 ART-EXP1 4 6 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 1 0 0 6 41 1 0 1 0 0 -1 -1 1 53 -1 -1 256 0 -1',
    'ref 7 NAPALM1 4 7 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 7 21 5 0 1 0 0 -1 -1 1 40 -1 -1 256 0 -1',
    'ref 8 NAPALM2 4 8 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 8 41 5 0 1 0 0 -1 -1 1 40 -1 -1 256 0 -1',
    'ref 9 NAPALM3 4 9 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 9 78 5 0 1 0 0 -1 -1 1 39 -1 -1 256 0 -1',
    'ref 10 SMOKEY 4 10 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 1 0 0 0 0 0 0 10 24 2 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 11 PIFF 4 11 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 11 13 1 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 12 PIFFPIFF 4 12 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 12 20 2 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 13 FIRE3 4 13 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 13 23 0 2048 1 0 0 -1 -1 2 -1 -1 -1 256 0 81',
    'ref 14 FIRE2 4 14 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 14 23 0 4096 1 0 0 -1 -1 3 -1 -1 -1 256 0 82',
    'ref 15 FIRE1 4 15 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 15 23 0 4096 1 0 0 -1 -1 3 -1 -1 -1 256 0 83',
    'ref 16 FIRE4 4 16 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 16 7 0 2048 1 0 0 -1 -1 3 -1 -1 -1 256 0 84',
    'ref 17 GUNFIRE 4 17 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 1 0 0 0 0 0 0 17 16 0 0 1 0 0 0 1 1 -1 -1 10 256 0 -1',
    'ref 18 SMOKE_M 4 18 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 18 28 30 0 1 0 67 -1 -1 6 -1 -1 105 256 0 -1',
    'ref 19 BURN-S 4 19 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 19 11 13 2048 2 0 30 62 -1 4 -1 -1 -1 256 0 -1',
    'ref 20 BURN-M 4 20 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 20 14 13 4096 2 0 30 62 -1 4 -1 -1 -1 256 0 -1',
    'ref 21 BURN-L 4 21 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 21 23 13 6553 2 0 30 62 -1 4 -1 -1 -1 256 0 -1',
    'ref 22 BURN-S 4 22 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 22 11 13 2048 2 0 30 62 -1 4 -1 18 -1 256 0 -1',
    'ref 23 BURN-M 4 23 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 23 14 13 4096 2 0 30 62 -1 4 -1 22 -1 256 0 -1',
    'ref 24 BURN-L 4 24 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 24 23 13 6553 2 0 30 62 -1 4 -1 23 -1 256 0 -1',
    'ref 25 SAMFIRE 4 25 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 25 55 4 0 1 0 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 26 SAMFIRE 4 26 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 26 55 130 0 1 126 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 27 SAMFIRE 4 27 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 27 55 112 0 1 108 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 28 SAMFIRE 4 28 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 28 55 94 0 1 90 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 29 SAMFIRE 4 29 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 29 55 76 0 1 72 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 30 SAMFIRE 4 30 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 30 55 58 0 1 54 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 31 SAMFIRE 4 31 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 31 55 40 0 1 36 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 32 SAMFIRE 4 32 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 32 55 22 0 1 18 0 0 18 0 -1 -1 -1 256 0 -1',
    'ref 33 MINIGUN 4 33 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 33 18 0 0 1 0 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 34 MINIGUN 4 34 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 34 18 0 0 1 42 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 35 MINIGUN 4 35 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 35 18 0 0 1 36 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 36 MINIGUN 4 36 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 36 18 0 0 1 30 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 37 MINIGUN 4 37 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 37 18 0 0 1 24 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 38 MINIGUN 4 38 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 38 18 0 0 1 18 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 39 MINIGUN 4 39 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 39 18 0 0 1 12 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 40 MINIGUN 4 40 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 40 18 0 0 1 6 0 0 6 0 -1 -1 -1 256 0 -1',
    'ref 41 SMOKLAND 4 41 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 41 32 72 0 2 0 72 91 -1 127 -1 -1 -1 256 0 -1',
    'ref 42 DEVIATOR 4 42 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 42 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 43 DOLLAR 4 43 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 43 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 44 EARTH 4 44 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 44 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 45 EMPULSE 4 45 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 45 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 46 INVUN 4 46 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 46 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 47 MINE 4 47 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 47 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 48 RAPID 4 48 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 48 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 49 STEALTH2 4 49 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 49 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 50 MISSILE2 4 50 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 50 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 51 MOVEFLSH 4 51 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 1 0 0 0 0 1 51 24 0 0 1 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 52 FLMSPT 4 52 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 52 42 58 0 1 0 33 99 66 127 -1 -1 -1 256 0 -1',
    'ref 53 ELECTRO 4 53 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 1 53 16 0 0 1 0 0 3 -1 5 -1 14 -1 256 0 -1',
    'ref 54 PARACH 4 54 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 54 32 15 0 4 0 7 -1 -1 15 -1 -1 -1 256 0 -1',
    'ref 55 ELECTDOG 4 55 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 55 17 0 0 1 0 0 3 -1 5 -1 14 -1 256 0 -1',
    'ref 56 CORPSE1 4 56 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 1 0 0 0 0 0 1 56 24 1 0 15 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 57 CORPSE2 4 57 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 1 0 0 0 0 0 1 57 24 1 0 15 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 58 CORPSE3 4 58 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 1 0 0 0 0 0 1 58 24 1 0 15 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 59 SPUTDOOR 4 59 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 59 42 1 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 60 ATOMSFX 4 60 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 1 1 0 0 60 72 19 0 1 0 0 0 -1 0 -1 -1 75 768 0 -1',
    'ref 61 CHRONBOX 4 61 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 61 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 62 GPSBOX 4 62 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 62 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 63 INVULBOX 4 63 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 63 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 64 PARABOX 4 64 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 64 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 65 SONARBOX 4 65 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 65 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 66 TWINKLE1 4 66 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 66 8 1 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 67 TWINKLE2 4 67 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 67 8 1 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 68 TWINKLE3 4 68 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 68 8 1 0 1 0 0 -1 -1 1 -1 -1 -1 256 0 -1',
    'ref 69 FLAK 4 69 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 69 8 7 0 1 0 0 -1 -1 1 -1 -1 17 256 0 -1',
    'ref 70 H2O_EXP1 4 70 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 70 64 3 0 1 0 0 -1 -1 1 52 -1 -1 256 0 -1',
    'ref 71 H2O_EXP2 4 71 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 71 40 3 0 1 0 0 -1 -1 1 52 -1 -1 256 0 -1',
    'ref 72 H2O_EXP3 4 72 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 72 32 3 0 1 0 0 -1 -1 1 52 -1 -1 256 0 -1',
    'ref 73 ARMOR 4 73 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 73 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 74 SPEED 4 74 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 74 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 75 FPOWER 4 75 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 75 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 76 TQUAKE 4 76 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 76 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 0 -1',
    'ref 77 PARABOMB 4 77 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 77 32 8 0 4 0 7 -1 -1 15 -1 -1 -1 256 0 -1',
    'ref 78 VEH-HIT2 4 78 0 0 1 0 0 1 1 1 0 0 0 0 0 0 1 0 0 0 0 0 1 0 0 78 21 1 0 1 0 0 -1 -1 1 34 -1 -1 256 0 -1',
    'ref 79 FLAGFLY 4 79 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 79 21 0 0 1 0 0 -1 -1 -1 -1 -1 -1 256 0 -1',
    'ref 80 MOVEFLSH 4 80 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 80 21 0 0 1 0 0 -1 1 -1 -1 -1 -1 256 0 85',
    'ref 81 FIRE3 4 81 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 81 23 0 0 1 0 10 21 29 2 -1 -1 -1 256 0 -1',
    'ref 82 FIRE2 4 82 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 82 23 0 0 1 0 10 21 29 3 -1 -1 -1 256 0 -1',
    'ref 83 FIRE1 4 83 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 1 0 0 0 83 23 0 0 1 0 10 21 29 3 -1 -1 -1 256 0 -1',
    'ref 84 FIRE4 4 84 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 84 7 0 0 1 0 10 21 29 3 -1 -1 -1 256 0 -1',
    'ref 85 BEACON 4 85 0 0 1 0 0 1 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 85 21 0 0 1 0 0 -1 1 -1 -1 -1 -1 256 0 -1',
    'token 0 2104827229',
    'token 1 665004427',
    'token 2 2308675023',
    'token 3 1265242769',
    'token 4 971474605',
    'token 5 3462227031',
    'token 6 2794736205',
    'token 7 978672021',
    'token 8 714589825',
    'token 9 108284363',
    'token 10 2532372727',
    'token 11 508761',
    'token 12 116136323',
    'token 13 4226266697',
    'token 14 763112083',
    'token 15 958177843',
    'token 16 2895298049',
    'token 17 2391907899',
    'token 18 2356092533',
    'token 19 2720786039',
    'token 20 1349452529',
    'token 21 87927611',
    'token 22 2720786039',
    'token 23 1349452529',
    'token 24 87927611',
    'token 25 1891286123',
    'token 26 1891286123',
    'token 27 1891286123',
    'token 28 1891286123',
    'token 29 1891286123',
    'token 30 1891286123',
    'token 31 1891286123',
    'token 32 1891286123',
    'token 33 840418851',
    'token 34 840418851',
    'token 35 840418851',
    'token 36 840418851',
    'token 37 840418851',
    'token 38 840418851',
    'token 39 840418851',
    'token 40 840418851',
    'token 41 3322371693',
    'token 42 1442267121',
    'token 43 1183392041',
    'token 44 3090516385',
    'token 45 1198228635',
    'token 46 2822327821',
    'token 47 992552609',
    'token 48 1024922955',
    'token 49 2315288861',
    'token 50 3083499861',
    'token 51 0',
    'token 52 2699893805',
    'token 53 0',
    'token 54 3494616235',
    'token 55 1767427169',
    'token 56 0',
    'token 57 0',
    'token 58 0',
    'token 59 1257625721',
    'token 60 1392470401',
    'token 61 451784653',
    'token 62 2806724263',
    'token 63 3642903353',
    'token 64 1392654783',
    'token 65 3125614023',
    'token 66 2460128953',
    'token 67 667978509',
    'token 68 4017553443',
    'token 69 2617424773',
    'token 70 458411765',
    'token 71 2533253601',
    'token 72 4233368363',
    'token 73 904977079',
    'token 74 3049118267',
    'token 75 2929526637',
    'token 76 2853136855',
    'token 77 2902956565',
    'token 78 971474605',
    'token 79 3129861263',
    'token 80 0',
    'token 81 4226266697',
    'token 82 763112083',
    'token 83 958177843',
    'token 84 2895298049',
    'token 85 249061307',
    'theater 0 2104827229',
    'theater 1 665004427',
    'theater 2 2308675023',
    'theater 3 1265242769',
    'theater 4 971474605',
    'theater 5 3462227031',
    'theater 6 2794736205',
    'theater 7 978672021',
    'theater 8 714589825',
    'theater 9 108284363',
    'theater 10 2532372727',
    'theater 11 508761',
    'theater 12 116136323',
    'theater 13 4226266697',
    'theater 14 763112083',
    'theater 15 958177843',
    'theater 16 2895298049',
    'theater 17 2391907899',
    'theater 18 2356092533',
    'theater 19 2720786039',
    'theater 20 1349452529',
    'theater 21 87927611',
    'theater 22 2720786039',
    'theater 23 1349452529',
    'theater 24 87927611',
    'theater 25 1891286123',
    'theater 26 1891286123',
    'theater 27 1891286123',
    'theater 28 1891286123',
    'theater 29 1891286123',
    'theater 30 1891286123',
    'theater 31 1891286123',
    'theater 32 1891286123',
    'theater 33 840418851',
    'theater 34 840418851',
    'theater 35 840418851',
    'theater 36 840418851',
    'theater 37 840418851',
    'theater 38 840418851',
    'theater 39 840418851',
    'theater 40 840418851',
    'theater 41 3322371693',
    'theater 42 1442267121',
    'theater 43 1183392041',
    'theater 44 3090516385',
    'theater 45 1198228635',
    'theater 46 2822327821',
    'theater 47 992552609',
    'theater 48 1024922955',
    'theater 49 2315288861',
    'theater 50 3083499861',
    'theater 51 750304165',
    'theater 52 2699893805',
    'theater 53 815413235',
    'theater 54 3494616235',
    'theater 55 1767427169',
    'theater 56 1758688791',
    'theater 57 3884094357',
    'theater 58 2133037201',
    'theater 59 1257625721',
    'theater 60 1392470401',
    'theater 61 451784653',
    'theater 62 2806724263',
    'theater 63 3642903353',
    'theater 64 1392654783',
    'theater 65 3125614023',
    'theater 66 2460128953',
    'theater 67 667978509',
    'theater 68 4017553443',
    'theater 69 2617424773',
    'theater 70 458411765',
    'theater 71 2533253601',
    'theater 72 4233368363',
    'theater 73 904977079',
    'theater 74 3049118267',
    'theater 75 2929526637',
    'theater 76 2853136855',
    'theater 77 2902956565',
    'theater 78 971474605',
    'theater 79 3129861263',
    'theater 80 750304165',
    'theater 81 4226266697',
    'theater 82 763112083',
    'theater 83 958177843',
    'theater 84 2895298049',
    'theater 85 750304165',
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "AnimTypeClass", "IniName",
    "FullName", "GraphicName", "RTTI", "ID", "IsCrushable", "IsStealthy",
    "IsSelectable", "IsLegalTarget", "IsInsignificant", "IsImmune",
    "IsSentient", "IsFootprint", "Armor", "MaxStrength", "ImageData",
    "DimensionData", "RadarIcon", "IsNormalized", "IsGroundLayer",
    "IsTranslucent", "IsWhiteTrans", "IsFlameThrower", "IsScorcher",
    "IsCraterForming", "IsSticky", "IsTheater", "Type", "Size", "Biggest",
    "Damage", "Delay", "Start", "LoopStart", "LoopEnd", "Stages", "Loops",
    "Sound", "ChainTo", "VirtualStages", "VirtualScale", "VirtualName",
    "VirtualAnim", "AnimType", "VocType", "ArmorType", "RTTIType",
    "TheaterType", "ANIM_NONE", "ANIM_COUNT", "TFixedIHeapClass",
    "AnimTypes", "MFCD", "Retrieve", "fixed", "Theaters", "LastTheater",
    "_makepath", "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH", "ANIM_FIRST",
    "ANIM_BEACON", "ANIM_BEACON_VIRTUAL",
)

FORBIDDEN = ("function.h", "FootClass", "BuildingClass", "InfantryClass",
             "CCINIClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_adata: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "adata.cpp").read_text()
    header = (root / "adata.h").read_text()
    stub = (root / "adatastub.h").read_text()
    stub_cpp = (root / "adatastub.cpp").read_text()

    if cpp.count('#include "adata.h"') != 1:
        fail("adata.cpp does not include the routed adata.h")
    if "function.h" in cpp:
        fail("adata.cpp still includes the umbrella")
    if cpp.count("static AnimTypeClass const ") != 89:
        fail("the shipped table is not the 89 written entries")
    if cpp.count("new AnimTypeClass(") != 89:
        fail("Init_Heap is not the 89 written copies")
    if "#ifdef FIXIT_ANTS" not in cpp:
        fail("the shipped optional-entry guard is missing")
    if cpp.count("MFCD::Retrieve(fullname)") != 3:
        fail("the unit lost the shipped mixfile branches")
    if "return(* AnimTypes.Ptr(type));" not in cpp:
        fail("As_Reference lost the heap lookup")
    if cpp.count("AnimTypeClass::AnimTypeClass(") != 1:
        fail("the shipped constructor is missing")

    guard = "#ifndef ADATA_H\n#define ADATA_H\n\n#include \"adatastub.h\"\n"
    if guard not in header:
        fail("adata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class AnimTypeClass : public ObjectTypeClass",
                   "static AnimTypeClass & As_Reference(AnimType type)",
                   "static void Init_Heap(void)"):
        if needle not in header:
            fail("adata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef ADATASTUB_H",
                   "ANIM_NONE=-1",
                   "class MFCD",
                   "class TFixedIHeapClass",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("TFixedIHeapClass AnimTypes;",
                   "TheaterDataType const Theaters[THEATER_COUNT]",
                   "TheaterType LastTheater = THEATER_NONE;"):
        if needle not in stub_cpp:
            fail("adatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("adata.cpp", "adatastub.cpp"):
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
            str(root / "adata.cpp"), str(root / "adatastub.cpp"),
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
    if not (root / "adata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_adata: function.h routed at adata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
