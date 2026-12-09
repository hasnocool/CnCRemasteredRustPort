#!/usr/bin/env python3
"""Normalise the ``adata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/ADATA.CPP`` is the Tiberian Dawn animation-type table. Measured:
2112 own live lines, class set ``['AnimTypeClass', 'MixFileClass',
'ObjectTypeClass', 'RawFileClass']``. The unit includes ``function.h``, the
umbrella that pulls in the whole object model, so the extraction routes it at
``adata.h`` and supplies the reached collaborators in ``adatastub.h`` and
``adatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` -- the flattened bases
  (``TYPE.H:232-264`` / ``:272-387``) with the shipped constructor bodies
  (``OBJECT.CPP:113-139`` over ``ABSTRACT.CPP:99-104``) in ``adata.h``;
* ``AnimTypeClass`` -- the shipped declaration (``TYPE.H:1528-1684``), apart
  from the dropped virtuals;
* ``AnimType`` / ``VocType`` / ``ArmorType`` / ``RTTIType`` / ``TheaterType``
  -- the shipped enumerations (``DEFINES.H:1414-1523``, ``:2181-2321``,
  ``:1849-1857``, ``:193-217``, ``:1987-1995``);
* ``RawFileClass`` / ``FileClass`` -- de-virtualised to the two calls
  ``One_Time`` makes (the filename constructor and ``Is_Available``); the stub
  reports the shape absent so the unit takes its shipped
  ``MixFileClass::Retrieve`` branch;
* ``MixFileClass::Retrieve`` (``MIXFILE.H:55``) -- flattened to the
  deterministic name token described in the stub;
* ``Load_Alloc_Data`` (``FUNCTION.H``) -- the shipped whole-file allocator
  body in ``adatastub.cpp``;
* ``_makepath`` / ``_MAX_FNAME`` / ``_MAX_EXT`` / ``_MAX_PATH`` -- the MSVC
  CRT path helper.

The one mechanical pre-transform is asserted here: ``#include "function.h"``
becomes ``#include "adata.h"`` and the shipped ``index++`` on the ``AnimType``
loop counter is cast, because clang rejects the enum increment.

What the pre-pass does, idempotently:

1. asserts the routing, the 85 shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the five enumerations,
   ``sizeof`` of the three classes, every one of the 85 live table entries in
   shipped order, a fresh construction, and the ``One_Time`` image tokens.

Usage: prepare_adata_td.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "adata_td")

PROBE = r"""#include "adata.h"
#include <cstdio>
#include <new>
int main()
{
	std::printf("size %d %d %d\n", (int)sizeof(AbstractTypeClass), (int)sizeof(ObjectTypeClass), (int)sizeof(AnimTypeClass));
	std::printf("enum %d %d %d %d %d %d %d\n", (int)ANIM_NONE, (int)ANIM_FBALL1, (int)ANIM_COUNT, (int)ANIM_FIRST, (int)RTTI_ANIMTYPE, (int)THEATER_COUNT, (int)ARMOR_COUNT);
	std::printf("voc %d %d %d %d %d %d %d %d %d\n", (int)VOC_NONE, (int)VOC_FLAMER1, (int)VOC_GUN20, (int)VOC_ION_CANNON, (int)VOC_NUKE_EXPLODE, (int)VOC_XPLOBIG4, (int)VOC_XPLOBIG6, (int)VOC_XPLOS, (int)VOC_XPLOSML2);
	for (int i = 0; i < ANIM_COUNT; i++) {
		AnimTypeClass const & a = AnimTypeClass::As_Reference((AnimType)i);
		std::printf("ref %d %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
			i, a.IniName, a.Name,
			(int)a.IsCrushable, (int)a.IsStealthy, (int)a.IsSelectable, (int)a.IsLegalTarget,
			(int)a.IsInsignificant, (int)a.IsImmune, (int)a.IsFlammable, (int)a.IsSentient,
			(int)a.Armor, (int)a.MaxStrength, (a.ImageData != 0), (a.RadarIcon != 0),
			(int)a.IsNormalized, (int)a.IsGroundLayer, (int)a.IsTranslucent, (int)a.IsWhiteTrans,
			(int)a.IsFlameThrower, (int)a.IsScorcher, (int)a.IsCraterForming, (int)a.IsSticky,
			(int)a.Type, a.Size, a.Biggest, (int)a.Damage, (int)a.Delay, a.Start, a.LoopStart,
			a.LoopEnd, a.Stages, (int)a.Loops, (int)a.Sound, (int)a.ChainTo,
			a.VirtualStages, a.VirtualScale, (int)a.VirtualAnim);
	}
	alignas(AnimTypeClass) unsigned char storage[sizeof(AnimTypeClass)] = {};
	AnimTypeClass &fresh = *new (storage) AnimTypeClass(ANIM_BEACON_VIRTUAL, "ABCDEFGHI", 7, 9, true, false, true, false,
		true, false, true, false, 0x1234, 5, 11, 12, 13, 14, 15, VOC_XPLOS,
		ANIM_FLAG, 33, 0x200, ANIM_BEACON);
	std::printf("fresh %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
		fresh.IniName, fresh.Name,
		(int)fresh.IsCrushable, (int)fresh.IsStealthy, (int)fresh.IsSelectable, (int)fresh.IsLegalTarget,
		(int)fresh.IsInsignificant, (int)fresh.IsImmune, (int)fresh.IsFlammable, (int)fresh.IsSentient,
		(int)fresh.Armor, (int)fresh.MaxStrength, (fresh.ImageData != 0), (fresh.RadarIcon != 0),
		(int)fresh.IsNormalized, (int)fresh.IsGroundLayer, (int)fresh.IsTranslucent, (int)fresh.IsWhiteTrans,
		(int)fresh.IsFlameThrower, (int)fresh.IsScorcher, (int)fresh.IsCraterForming, (int)fresh.IsSticky,
		(int)fresh.Type, fresh.Size, fresh.Biggest, (int)fresh.Damage, (int)fresh.Delay, fresh.Start, fresh.LoopStart,
		fresh.LoopEnd, fresh.Stages, (int)fresh.Loops, (int)fresh.Sound, (int)fresh.ChainTo,
		fresh.VirtualStages, fresh.VirtualScale, (int)fresh.VirtualAnim);
	AnimTypeClass::One_Time();
	for (int i = 0; i < ANIM_COUNT; i++) {
		AnimTypeClass const & a = AnimTypeClass::As_Reference((AnimType)i);
		std::printf("token %d %u\n", i, (unsigned)(size_t)a.ImageData);
	}
	return 0;
}
"""

EXPECTED = (
    'size 16 40 96',
    'enum -1 0 85 0 12 4 5',
    'voc -1 40 43 49 53 77 78 81 82',
    'ref 0 FBALL1 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 1 0 0 67 6 0 1 0 0 -1 -1 1 81 -1 -1 256 -1',
    'ref 1 VEH-HIT2 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 0 0 0 0 1 0 1 21 1 0 1 0 0 -1 -1 1 43 -1 -1 256 -1',
    'ref 2 FRAG1 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 0 0 0 0 1 1 2 45 3 0 1 0 0 -1 -1 1 77 -1 29 256 -1',
    'ref 3 FRAG3 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 0 0 0 0 1 0 3 41 3 0 1 0 0 -1 -1 1 78 -1 29 256 -1',
    'ref 4 VEH-HIT1 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 1 4 30 4 0 1 0 0 -1 -1 1 81 -1 -1 256 -1',
    'ref 5 VEH-HIT2 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 1 5 21 1 0 1 0 0 -1 -1 1 81 -1 -1 256 -1',
    'ref 6 VEH-HIT3 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 1 6 19 3 0 1 0 0 -1 -1 1 81 -1 -1 256 -1',
    'ref 7 ART-EXP1 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 1 0 7 41 1 0 1 0 0 -1 -1 1 82 -1 -1 256 -1',
    'ref 8 NAPALM1 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 1 0 0 8 21 5 0 1 0 0 -1 -1 1 40 -1 -1 256 -1',
    'ref 9 NAPALM2 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 1 0 0 9 41 5 0 1 0 0 -1 -1 1 40 -1 -1 256 -1',
    'ref 10 NAPALM3 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 1 0 0 10 78 5 0 1 0 0 -1 -1 1 40 -1 -1 256 -1',
    'ref 11 SMOKEY 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 1 0 0 0 0 0 11 24 2 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 12 PIFF 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 12 13 1 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 13 PIFFPIFF 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 13 20 2 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 14 FLAME-N 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 14 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 15 FLAME-NE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 15 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 16 FLAME-E 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 16 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 17 FLAME-SE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 17 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 18 FLAME-S 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 18 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 19 FLAME-SW 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 19 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 20 FLAME-W 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 20 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 21 FLAME-NW 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 1 0 0 0 21 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 22 CHEM-N 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 22 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 23 CHEM-NE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 23 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 24 CHEM-E 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 24 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 25 CHEM-SE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 25 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 26 CHEM-S 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 26 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 27 CHEM-SW 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 27 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 28 CHEM-W 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 28 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 29 CHEM-NW 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 29 0 9 0 1 0 0 -1 -1 1 -1 -1 -1 256 -1',
    'ref 30 FIRE3 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 30 23 0 8 1 0 0 -1 -1 2 -1 -1 -1 256 80',
    'ref 31 FIRE2 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 1 0 0 31 23 0 16 1 0 0 -1 -1 3 -1 -1 -1 256 81',
    'ref 32 FIRE1 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 1 0 0 32 23 0 16 1 0 0 -1 -1 3 -1 -1 -1 256 82',
    'ref 33 FIRE4 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 33 7 0 8 1 0 0 -1 -1 3 -1 -1 -1 256 83',
    'ref 34 GUNFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 1 0 0 0 0 0 34 16 0 0 1 0 0 0 1 1 -1 -1 10 256 -1',
    'ref 35 SMOKE_M 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 0 0 0 0 0 0 35 28 30 0 1 0 67 -1 -1 6 -1 -1 105 256 -1',
    'ref 36 BURN-S 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 36 11 13 8 1 0 30 62 -1 4 -1 -1 -1 256 -1',
    'ref 37 BURN-M 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 37 14 13 16 1 0 30 62 -1 4 -1 -1 -1 256 -1',
    'ref 38 BURN-L 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 1 0 0 38 23 13 24 1 0 30 62 -1 4 -1 -1 -1 256 -1',
    'ref 39 BURN-S 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 39 11 13 8 1 0 30 62 -1 4 -1 35 -1 256 -1',
    'ref 40 BURN-M 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 40 14 13 16 1 0 30 62 -1 4 -1 39 -1 256 -1',
    'ref 41 BURN-L 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 1 0 0 41 23 13 24 1 0 30 62 -1 4 -1 40 -1 256 -1',
    'ref 42 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 42 55 4 0 1 0 0 0 18 0 -1 -1 -1 256 -1',
    'ref 43 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 43 55 130 0 1 126 0 0 18 0 -1 -1 -1 256 -1',
    'ref 44 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 44 55 112 0 1 108 0 0 18 0 -1 -1 -1 256 -1',
    'ref 45 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 45 55 94 0 1 90 0 0 18 0 -1 -1 -1 256 -1',
    'ref 46 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 46 55 76 0 1 72 0 0 18 0 -1 -1 -1 256 -1',
    'ref 47 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 47 55 58 0 1 54 0 0 18 0 -1 -1 -1 256 -1',
    'ref 48 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 48 55 40 0 1 36 0 0 18 0 -1 -1 -1 256 -1',
    'ref 49 SAMFIRE 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 49 55 22 0 1 18 0 0 18 0 -1 -1 -1 256 -1',
    'ref 50 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 50 18 0 0 1 0 0 0 6 0 -1 -1 -1 256 -1',
    'ref 51 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 51 18 0 0 1 42 0 0 6 0 -1 -1 -1 256 -1',
    'ref 52 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 52 18 0 0 1 36 0 0 6 0 -1 -1 -1 256 -1',
    'ref 53 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 53 18 0 0 1 30 0 0 6 0 -1 -1 -1 256 -1',
    'ref 54 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 54 18 0 0 1 24 0 0 6 0 -1 -1 -1 256 -1',
    'ref 55 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 55 18 0 0 1 18 0 0 6 0 -1 -1 -1 256 -1',
    'ref 56 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 56 18 0 0 1 12 0 0 6 0 -1 -1 -1 256 -1',
    'ref 57 MINIGUN 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 57 18 0 0 1 6 0 0 6 0 -1 -1 -1 256 -1',
    'ref 58 SMOKLAND 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 0 0 0 0 0 0 58 32 72 0 1 0 72 91 -1 127 -1 -1 -1 256 -1',
    'ref 59 IONSFX 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 1 1 0 59 48 11 0 1 0 0 0 15 0 49 7 32 512 -1',
    'ref 60 ATOMSFX 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 1 1 0 60 72 19 0 1 0 0 0 -1 0 53 -1 75 768 -1',
    'ref 61 DEVIATOR 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 61 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 62 DOLLAR 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 62 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 63 EARTH 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 63 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 64 EMPULSE 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 64 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 65 INVUN 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 65 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 66 MINE 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 66 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 67 RAPID 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 67 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 68 STEALTH2 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 68 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 69 MISSILE2 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 0 0 0 0 0 0 69 48 0 0 2 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 70 ATOMDOOR 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 1 1 1 70 48 19 0 1 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 71 MOVEFLSH 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 0 1 0 0 0 0 71 24 0 0 1 0 0 0 -1 0 -1 -1 -1 256 -1',
    'ref 72 FLMSPT 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 0 0 0 0 0 0 72 42 58 0 1 0 33 99 66 127 -1 -1 -1 256 -1',
    'ref 73 TRIC 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 1 0 0 0 0 0 73 32 4 0 2 176 0 0 20 0 -1 -1 -1 256 -1',
    'ref 74 TREX 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 1 0 0 0 0 0 74 48 4 0 2 144 0 0 40 0 -1 -1 -1 256 -1',
    'ref 75 STEG 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 1 0 0 0 0 0 75 33 4 0 2 176 0 0 22 0 -1 -1 -1 256 -1',
    'ref 76 RAPT 0 0 1 0 0 1 1 0 1 0 0 0 0 1 1 1 0 0 0 0 0 76 24 4 0 2 144 0 0 40 0 -1 -1 -1 256 -1',
    'ref 77 CHEMBALL 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 77 21 5 0 1 0 0 -1 -1 1 40 -1 -1 256 -1',
    'ref 78 FLAGFLY 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 78 21 0 0 1 0 0 -1 -1 -1 -1 -1 -1 256 -1',
    'ref 79 MOVEFLSH 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 79 21 0 0 1 0 0 -1 1 -1 -1 -1 -1 256 84',
    'ref 80 FIRE3 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 80 23 0 0 1 0 10 21 29 2 -1 -1 -1 256 -1',
    'ref 81 FIRE2 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 1 0 0 81 23 0 0 1 0 10 21 29 3 -1 -1 -1 256 -1',
    'ref 82 FIRE1 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 1 0 0 82 23 0 0 1 0 10 21 29 3 -1 -1 -1 256 -1',
    'ref 83 FIRE4 0 0 1 0 0 1 1 0 1 0 0 0 0 0 1 0 0 0 0 0 0 83 7 0 0 1 0 10 21 29 3 -1 -1 30 256 -1',
    'ref 84 BEACON 0 0 1 0 0 1 1 0 1 0 0 0 0 0 0 0 0 0 0 0 0 84 21 0 0 1 0 0 -1 1 -1 -1 -1 -1 256 -1',
    'fresh ABCDEFGH 0 0 1 0 0 1 1 0 1 0 0 0 0 1 0 1 0 0 1 0 1 84 7 9 4660 5 11 12 13 14 15 81 78 33 512 79',
    'token 0 2104827229',
    'token 1 971474605',
    'token 2 2308675023',
    'token 3 775576805',
    'token 4 1265242769',
    'token 5 971474605',
    'token 6 3462227031',
    'token 7 2794736205',
    'token 8 978672021',
    'token 9 714589825',
    'token 10 108284363',
    'token 11 2532372727',
    'token 12 508761',
    'token 13 116136323',
    'token 14 2020676365',
    'token 15 1896933261',
    'token 16 2995470561',
    'token 17 159180125',
    'token 18 2867485359',
    'token 19 3362959299',
    'token 20 534479291',
    'token 21 556406023',
    'token 22 3912512217',
    'token 23 1380230345',
    'token 24 717763853',
    'token 25 694523505',
    'token 26 1869370035',
    'token 27 3669410311',
    'token 28 3672203911',
    'token 29 1045760611',
    'token 30 4226266697',
    'token 31 763112083',
    'token 32 958177843',
    'token 33 2895298049',
    'token 34 2391907899',
    'token 35 2356092533',
    'token 36 2720786039',
    'token 37 1349452529',
    'token 38 87927611',
    'token 39 2720786039',
    'token 40 1349452529',
    'token 41 87927611',
    'token 42 1891286123',
    'token 43 1891286123',
    'token 44 1891286123',
    'token 45 1891286123',
    'token 46 1891286123',
    'token 47 1891286123',
    'token 48 1891286123',
    'token 49 1891286123',
    'token 50 840418851',
    'token 51 840418851',
    'token 52 840418851',
    'token 53 840418851',
    'token 54 840418851',
    'token 55 840418851',
    'token 56 840418851',
    'token 57 840418851',
    'token 58 3322371693',
    'token 59 2616440359',
    'token 60 1392470401',
    'token 61 1442267121',
    'token 62 1183392041',
    'token 63 3090516385',
    'token 64 1198228635',
    'token 65 2822327821',
    'token 66 992552609',
    'token 67 1024922955',
    'token 68 2315288861',
    'token 69 3083499861',
    'token 70 1825222211',
    'token 71 548616039',
    'token 72 2699893805',
    'token 73 1554850033',
    'token 74 910551049',
    'token 75 1609619793',
    'token 76 2158684971',
    'token 77 233925339',
    'token 78 3129861263',
    'token 79 548616039',
    'token 80 4226266697',
    'token 81 763112083',
    'token 82 958177843',
    'token 83 2895298049',
    'token 84 548616039',
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AnimType", "ANIM_NONE", "ANIM_FBALL1", "ANIM_GRENADE", "ANIM_FRAG1",
    "ANIM_FRAG2", "ANIM_VEH_HIT1", "ANIM_VEH_HIT2", "ANIM_VEH_HIT3",
    "ANIM_ART_EXP1", "ANIM_NAPALM1", "ANIM_NAPALM2", "ANIM_NAPALM3",
    "ANIM_SMOKE_PUFF", "ANIM_PIFF", "ANIM_PIFFPIFF", "ANIM_FLAME_N",
    "ANIM_FLAME_NE", "ANIM_FLAME_E", "ANIM_FLAME_SE", "ANIM_FLAME_S",
    "ANIM_FLAME_SW", "ANIM_FLAME_W", "ANIM_FLAME_NW", "ANIM_CHEM_N",
    "ANIM_CHEM_NE", "ANIM_CHEM_E", "ANIM_CHEM_SE", "ANIM_CHEM_S",
    "ANIM_CHEM_SW", "ANIM_CHEM_W", "ANIM_CHEM_NW", "ANIM_FIRE_SMALL",
    "ANIM_FIRE_MED", "ANIM_FIRE_MED2", "ANIM_FIRE_TINY", "ANIM_MUZZLE_FLASH",
    "ANIM_SMOKE_M", "ANIM_BURN_SMALL", "ANIM_BURN_MED", "ANIM_BURN_BIG",
    "ANIM_ON_FIRE_SMALL", "ANIM_ON_FIRE_MED", "ANIM_ON_FIRE_BIG",
    "ANIM_SAM_N", "ANIM_SAM_NE", "ANIM_SAM_E", "ANIM_SAM_SE", "ANIM_SAM_S",
    "ANIM_SAM_SW", "ANIM_SAM_W", "ANIM_SAM_NW", "ANIM_GUN_N", "ANIM_GUN_NE",
    "ANIM_GUN_E", "ANIM_GUN_SE", "ANIM_GUN_S", "ANIM_GUN_SW", "ANIM_GUN_W",
    "ANIM_GUN_NW", "ANIM_LZ_SMOKE", "ANIM_ION_CANNON", "ANIM_ATOM_BLAST",
    "ANIM_CRATE_DEVIATOR", "ANIM_CRATE_DOLLAR", "ANIM_CRATE_EARTH",
    "ANIM_CRATE_EMPULSE", "ANIM_CRATE_INVUN", "ANIM_CRATE_MINE",
    "ANIM_CRATE_RAPID", "ANIM_CRATE_STEALTH", "ANIM_CRATE_MISSILE",
    "ANIM_ATOM_DOOR", "ANIM_MOVE_FLASH", "ANIM_OILFIELD_BURN",
    "ANIM_TRIC_DIE", "ANIM_TREX_DIE", "ANIM_STEG_DIE", "ANIM_RAPT_DIE",
    "ANIM_CHEM_BALL", "ANIM_FLAG", "ANIM_BEACON", "ANIM_FIRE_SMALL_VIRTUAL",
    "ANIM_FIRE_MED_VIRTUAL", "ANIM_FIRE_MED2_VIRTUAL",
    "ANIM_FIRE_TINY_VIRTUAL", "ANIM_BEACON_VIRTUAL", "ANIM_COUNT",
    "ANIM_FIRST",
    "VocType", "VOC_NONE", "VOC_FLAMER1", "VOC_GUN20", "VOC_ION_CANNON",
    "VOC_NUKE_EXPLODE", "VOC_XPLOBIG4", "VOC_XPLOBIG6", "VOC_XPLOS",
    "VOC_XPLOSML2", "VOC_COUNT",
    "ArmorType", "ARMOR_NONE", "ARMOR_WOOD", "ARMOR_ALUMINUM", "ARMOR_STEEL",
    "ARMOR_CONCRETE", "ARMOR_COUNT",
    "RTTIType", "RTTI_NONE", "RTTI_ANIMTYPE", "RTTI_SPECIAL",
    "TheaterType", "THEATER_NONE", "THEATER_DESERT", "THEATER_JUNGLE",
    "THEATER_TEMPERATE", "THEATER_WINTER", "THEATER_COUNT", "THEATER_FIRST",
    "FileClass", "RawFileClass", "MixFileClass", "Retrieve",
    "Load_Alloc_Data", "_makepath", "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH",
    "TXT_NONE", "SEEK_SET", "SEEK_CUR", "SEEK_END",
    "AbstractTypeClass", "ObjectTypeClass", "IniName", "Name",
    "IsCrushable", "IsStealthy", "IsSelectable", "IsLegalTarget",
    "IsInsignificant", "IsImmune", "IsFlammable", "IsSentient", "Armor",
    "MaxStrength", "ImageData", "RadarIcon", "IsNormalized", "IsGroundLayer",
    "IsTranslucent", "IsWhiteTrans", "IsFlameThrower", "IsScorcher",
    "IsCraterForming", "IsSticky", "Type", "Size", "Biggest", "Damage",
    "Delay", "Start", "LoopStart", "LoopEnd", "Stages", "Loops", "Sound",
    "ChainTo", "VirtualStages", "VirtualScale", "VirtualAnim",
    "AnimTypeClass", "As_Reference", "One_Time", "Pointers",
)

FORBIDDEN = ("function.h", "GadgetClass", "ControlClass", "HouseClass",
             "BuildingTypeClass", "WeaponTypeClass", "TFixedIHeapClass",
             "CCINIClass", "CCFileClass", "fixed")


def fail(message: str) -> None:
    raise SystemExit("prepare_adata_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "adata.cpp").read_text()
    header = (root / "adata.h").read_text()
    stub = (root / "adatastub.h").read_text()
    stub_cpp = (root / "adatastub.cpp").read_text()

    if cpp.count('#include\t"adata.h"') + cpp.count('#include "adata.h"') != 1:
        fail("adata.cpp does not include the routed adata.h")
    if "function.h" in cpp:
        fail("adata.cpp still includes function.h")
    if cpp.count("static AnimTypeClass const ") != 101:
        fail("the shipped declarations are not the 101 static records")
    if "\t&E1RotFire," not in cpp:
        fail("the shipped #ifdef NEVER declarations are missing")
    if "AnimTypeClass const * const AnimTypeClass::Pointers[ANIM_COUNT]" not in cpp:
        fail("the shipped Pointers array is missing")
    if cpp.count("As_Reference(index)") != 3:
        fail("One_Time does not use As_Reference as shipped")
    if cpp.count("MixFileClass::Retrieve(fullname)") != 1:
        fail("One_Time lost the shipped mixfile branch")
    if cpp.count("Load_Alloc_Data(file)") != 1:
        fail("One_Time lost the shipped allocator branch")
    if "index = (AnimType)(index + 1)" not in cpp:
        fail("the enum loop increment is not the prepared form")

    guard = "#ifndef ADATA_TD_H\n#define ADATA_TD_H\n\n#include \"adatastub.h\"\n"
    if guard not in header:
        fail("adata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class AnimTypeClass : public ObjectTypeClass",
                   "static AnimTypeClass const & As_Reference(AnimType type)",
                   "static AnimTypeClass const * const Pointers[ANIM_COUNT]"):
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

    for needle in ("#ifndef ADATASTUB_TD_H",
                   "ANIM_COUNT",
                   "ANIM_NONE=-1",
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
        fail("adatastub.cpp does not define the shipped allocator")
    if "new char [size]" not in stub_cpp or "file.Read(ptr, size)" not in stub_cpp:
        fail("the allocator body is not the shipped allocate-and-read")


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
    print("prepare_adata_td: function.h routed at adata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
