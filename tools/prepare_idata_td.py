#!/usr/bin/env python3
"""Normalise the ``idata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/IDATA.CPP`` is the Tiberian Dawn infantry-type table. Measured:
1593 own live lines, class set ``['BuildingClass', 'CCFileClass', 'HouseClass',
'InfantryClass', 'InfantryTypeClass', 'MixFileClass', 'ObjectClass',
'TechnoTypeClass']``. The unit includes ``function.h`` and ``type.h``, so the
extraction routes ``function.h`` at ``idata.h`` and drops the ``type.h``
include (the declarations are in ``idata.h``). The reached collaborators are in
``idatastub.h`` / ``idatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` / ``TechnoTypeClass`` -- the
  flattened bases (``TYPE.H:232-270`` / ``:272-365`` / ``:395-620``) with the
  shipped constructor bodies (``TECHNO.CPP:149-230`` over
  ``OBJECT.CPP:113-135`` over ``ABSTRACT.CPP:97-103``) in ``idata.h``;
* ``InfantryTypeClass`` -- the shipped declaration (``TYPE.H:1074-1160``);
* ``InfantryType`` / ``WeaponType`` / ``MPHType`` / ``ArmorType`` /
  ``StructType`` / ``MissionType`` / ``DirType`` / ``HousesType`` /
  ``TheaterType`` / ``DoType`` -- the shipped enumerations;
* ``Weapons`` -- the shipped ``CONST.CPP:73-102`` values for the three fields
  the constructor reads;
* ``MixFileClass::Retrieve`` -- flattened to the deterministic name token
  (FNV-1a, forced odd) both halves compute;
* ``InfantryClass`` / ``HouseClass`` / ``BuildingClass`` / ``Map`` -- the
  recorder objects the creation and availability routines reach;
* ``_makepath`` / ``sprintf`` / ``stricmp`` / ``Get_Resolution_Factor`` /
  ``Debug_Map`` / ``Special`` / ``Theaters`` / ``LastTheater`` -- the CRT and
  global helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the twenty shipped entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the four classes, every table entry in ``Pointers`` order,
   ``From_Name``, ``Occupy_List``, ``Full_Name``, ``One_Time``'s tokens and the
   two creation records.

Usage: prepare_idata_td.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "idata_td")

PROBE = r"""#include "idata.h"
#include <cstdio>

static void dump(InfantryTypeClass const *u)
{
	std::printf("%d", u->Name);
	for (int i = 0; i < 8; i++) {
		unsigned v = 0;
		switch (i) {
		case 0: v=u->IsCrushable; break; case 1: v=u->IsStealthy; break;
		case 2: v=u->IsSelectable; break; case 3: v=u->IsLegalTarget; break;
		case 4: v=u->IsInsignificant; break; case 5: v=u->IsImmune; break;
		case 6: v=u->IsFlammable; break; case 7: v=u->IsSentient; break;
		}
		std::printf(" %u", v);
	}
	std::printf(" %d %d %d %d", (int)u->Armor, (int)u->MaxStrength,
		u->ImageData != 0, u->RadarIcon != 0);
	for (int i = 0; i < 10; i++) {
		unsigned v = 0;
		switch (i) {
		case 0: v=u->IsLeader; break; case 1: v=u->IsScanner; break;
		case 2: v=u->IsNominal; break; case 3: v=u->IsTheater; break;
		case 4: v=u->IsTurretEquipped; break; case 5: v=u->IsTwoShooter; break;
		case 6: v=u->IsRepairable; break; case 7: v=u->IsBuildable; break;
		case 8: v=u->IsCrew; break; case 9: v=u->IsTransporter; break;
		}
		std::printf(" %u", v);
	}
	std::printf(" %d %d %d %d %ld %d %d %d %d %u %d %d %d",
		u->SightRange, u->Cost, (int)u->Scenario, (int)u->Level,
		(long)u->Pre, u->Risk, u->Reward, (int)u->MaxSpeed, u->MaxAmmo,
		(unsigned)u->Ownable, u->CameoData != 0, (int)u->Primary,
		(int)u->Secondary);
	for (int i = 0; i < 6; i++) {
		unsigned v = 0;
		switch (i) {
		case 0: v=u->IsFemale; break; case 1: v=u->IsCrawling; break;
		case 2: v=u->IsCapture; break; case 3: v=u->IsFraidyCat; break;
		case 4: v=u->IsCivilian; break; case 5: v=u->IsAvoidingTiberium; break;
		}
		std::printf(" %u", v);
	}
	std::printf(" %d %d %d", (int)u->Type, (int)u->FireLaunch, (int)u->ProneLaunch);
	for (int i = 0; i < DO_COUNT; i++) {
		std::printf(" %d %u %u", u->DoControls[i].Frame,
			(unsigned)u->DoControls[i].Count, (unsigned)u->DoControls[i].Jump);
	}
	std::printf("\n");
}

int main()
{
	std::printf("size %d %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(TechnoTypeClass),
		(int)sizeof(InfantryTypeClass));
	std::printf("enum %d %d %d %d %d %d %d\n", (int)INFANTRY_NONE,
		(int)INFANTRY_E1, (int)INFANTRY_CHAN, (int)INFANTRY_COUNT,
		(int)WEAPON_COUNT, (int)DO_COUNT, (int)STRUCT_EYE);
	std::printf("enum2 %d %d %d %d\n", (int)MISSION_DECONSTRUCTION,
		(int)RTTI_INFANTRYTYPE, (int)HOUSE_GOOD, (int)HOUSE_BAD);
	for (int i = 0; i < INFANTRY_COUNT; i++) {
		InfantryTypeClass const & u = InfantryTypeClass::As_Reference((InfantryType)i);
		std::printf("ref %d %s ", i, u.IniName);
		dump(&u);
	}
	std::printf("fromname %d %d %d %d\n",
		(int)InfantryTypeClass::From_Name("e1"),
		(int)InfantryTypeClass::From_Name("E7"),
		(int)InfantryTypeClass::From_Name("c10"),
		(int)InfantryTypeClass::From_Name("nope"));
	{
		short const * list = InfantryTypeClass::As_Reference(INFANTRY_E1).Occupy_List(false);
		std::printf("occupy %d %d\n", (int)list[0], (int)list[1]);
	}
	std::printf("fullname %d %d %d\n",
		InfantryTypeClass::As_Reference(INFANTRY_E1).Full_Name(),
		InfantryTypeClass::As_Reference(INFANTRY_C1).Full_Name(),
		InfantryTypeClass::As_Reference(INFANTRY_C10).Full_Name());
	InfantryTypeClass::One_Time();
	for (int i = 0; i < INFANTRY_COUNT; i++) {
		InfantryTypeClass const & u = InfantryTypeClass::As_Reference((InfantryType)i);
		std::printf("token %d %u %u\n", i, (unsigned)(size_t)u.ImageData,
			(unsigned)(size_t)u.CameoData);
	}
	HouseTypeClass htc; htc.House = HOUSE_BAD;
	HouseClass hc; hc.Class = &htc;
	IdataCreateCalls = 0;
	IdataUnlimboCalls = 0;
	ObjectClass * one = InfantryTypeClass::As_Reference(INFANTRY_E2).Create_One_Of(&hc);
	std::printf("one %d %d %d\n", one != 0, IdataCreateType[0], IdataCreateHouse[0]);
	IdataCreateCalls = 0;
	IdataUnlimboCalls = 0;
	bool placed = InfantryTypeClass::As_Reference(INFANTRY_E3).Create_And_Place((CELL)0x0081, HOUSE_GOOD);
	std::printf("place %d %d %d %d %u %d\n", placed, IdataCreateType[0],
		IdataCreateHouse[0], IdataUnlimboType[0], IdataUnlimboCoord[0],
		IdataUnlimboDir[0]);
	return 0;
}
"""

EXPECTED = (
    # Pinned: TechnoTypeClass/InfantryTypeClass shrink by 8 (cnc_long
    # fields are 4 bytes; pre-pin LP64 `long` gave 104/376).
    'size 16 40 96 368',
    'enum -1 0 19 20 25 34 21',
    'enum2 18 2 0 1',
    'ref 0 E1 101 1 1 1 1 0 0 0 1 0 50 0 0 1 1 0 0 0 0 0 1 0 0 1 100 1 1 0 24 10 8 -1 1019 0 3 -1 0 1 0 0 0 0 0 2 2 0 1 1 8 1 1 192 1 8 16 6 6 64 8 8 128 2 2 144 4 4 176 2 2 192 6 8 256 16 0 272 16 0 288 13 0 292 10 0 301 2 0 303 6 0 309 2 0 311 4 0 315 5 0 319 2 0 321 4 0 325 5 0 330 5 0 382 8 0 398 8 0 398 8 0 406 12 0 418 18 0 436 3 3 460 3 3 484 3 3 508 3 3 0 1 1 0 1 1 0 1 1',
    'ref 1 E2 102 1 1 1 1 0 0 0 1 0 50 0 0 1 1 0 0 0 0 0 1 0 0 1 160 3 1 0 43 10 10 -1 1017 0 8 -1 0 1 0 0 0 0 1 14 6 0 1 1 8 1 1 288 1 12 16 6 6 64 20 20 224 2 2 240 4 4 272 2 2 288 8 12 384 16 0 400 16 0 416 13 0 420 10 0 429 2 0 431 6 0 437 2 0 439 4 0 443 4 0 447 2 0 449 4 0 453 5 0 458 5 0 510 8 0 526 8 0 526 8 0 534 12 0 546 18 0 564 3 3 588 3 3 612 3 3 636 3 3 0 1 1 0 1 1 0 1 1',
    'ref 2 E3 103 1 1 1 1 0 0 0 1 0 25 0 0 1 1 0 0 0 0 0 1 0 0 2 300 3 2 0 32 10 6 -1 1019 0 4 -1 0 1 0 0 0 0 2 3 3 0 1 1 8 1 1 192 1 10 16 6 6 64 8 8 128 2 2 144 4 4 176 2 2 192 10 10 272 16 0 288 16 0 304 13 0 308 10 0 307 2 0 319 6 0 325 2 0 327 4 0 331 4 0 335 2 0 337 4 0 341 5 0 346 5 0 398 8 0 414 8 0 414 8 0 422 12 0 434 18 0 452 3 3 476 3 3 500 3 3 524 3 3 0 1 1 0 1 1 0 1 1',
    'ref 3 E4 104 1 1 1 1 0 0 0 1 0 70 0 0 1 1 0 0 0 0 0 1 0 0 1 200 5 1 0 22 10 10 -1 1018 0 5 -1 0 1 0 0 0 0 3 2 0 0 1 1 8 1 1 256 1 16 16 6 6 64 16 16 192 2 2 208 4 4 240 2 2 256 16 16 384 16 0 400 16 0 416 13 0 420 10 0 429 2 0 431 6 0 437 2 0 439 4 0 443 4 0 447 2 0 449 4 0 453 5 0 458 5 0 510 8 0 526 8 0 526 8 0 534 12 0 546 18 0 564 3 3 588 3 3 612 3 3 636 3 3 0 1 1 0 1 1 0 1 1',
    'ref 4 E5 105 1 1 1 1 0 0 0 1 0 70 0 0 1 1 0 0 0 0 0 1 0 0 1 300 98 7 2097152 36 10 8 -1 1018 0 7 -1 0 1 0 0 0 0 4 2 0 0 1 1 8 1 1 256 1 16 16 6 6 64 16 16 192 2 2 208 4 4 240 2 2 256 16 16 384 16 0 400 16 0 416 13 0 420 10 0 429 2 0 431 6 0 437 2 0 439 4 0 443 4 0 447 2 0 449 4 0 453 5 0 458 5 0 510 8 0 526 8 0 526 8 0 534 12 0 546 18 0 564 3 3 588 3 3 612 3 3 636 3 3 0 1 1 0 1 1 0 1 1',
    'ref 5 E6 599 1 1 1 1 0 0 0 1 0 25 0 0 0 1 0 0 0 0 0 1 0 0 2 500 2 3 0 0 75 8 -1 1019 0 -1 -1 0 0 1 0 0 0 5 3 3 0 1 1 8 1 1 82 1 4 16 6 6 0 0 0 67 2 2 82 4 4 114 2 2 0 0 0 130 16 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 146 8 0 154 8 0 162 8 0 170 12 0 182 18 0 200 3 3 224 3 3 200 3 3 224 3 3 0 1 1 0 1 1 0 1 1',
    'ref 6 RMBO 106 1 1 1 1 0 0 0 1 0 80 0 0 1 1 0 0 0 0 0 1 0 0 5 1000 98 7 2097152 275 75 10 -1 1019 0 0 -1 0 1 0 0 0 0 6 2 2 0 1 1 8 1 1 160 1 4 16 6 6 64 4 4 96 2 2 112 4 4 144 2 2 160 4 4 192 16 0 208 16 0 224 13 0 228 9 0 237 2 0 239 6 0 245 2 0 247 4 0 251 4 0 255 2 0 257 4 0 261 5 0 266 5 0 318 8 0 334 8 0 334 8 0 342 12 0 354 18 0 372 3 3 396 3 3 420 3 3 444 3 3 0 1 1 0 1 1 0 1 1',
    'ref 7 C1 218 1 1 1 1 0 0 0 1 0 25 0 0 1 1 1 0 0 0 0 1 0 0 0 10 99 99 0 4 1 10 10 1023 0 2 -1 0 0 0 1 1 0 7 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 8 C2 219 1 1 1 1 0 0 0 1 0 5 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 0 0 0 1 1 0 8 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 9 C3 220 1 1 1 1 0 0 0 1 0 5 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 1 0 0 1 1 0 9 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 10 C4 221 1 1 1 1 0 0 0 1 0 5 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 1 0 0 1 1 0 10 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 11 C5 222 1 1 1 1 0 0 0 1 0 5 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 0 0 0 1 1 0 11 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 12 C6 223 1 1 1 1 0 0 0 1 0 5 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 0 0 0 1 1 0 12 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 13 C7 224 1 1 1 1 0 0 0 1 0 5 0 0 1 1 1 0 0 0 0 1 0 0 0 10 99 99 0 4 1 10 10 1023 0 2 -1 0 0 0 1 1 0 13 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 14 C8 225 1 1 1 1 0 0 0 1 0 5 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 0 0 0 1 1 0 14 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 15 C9 226 1 1 1 1 0 0 0 1 0 5 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 0 0 0 1 1 0 15 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 16 C10 643 1 1 1 1 0 0 0 1 0 50 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 0 1023 0 -1 -1 0 0 0 1 1 0 16 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 17 MOEBIUS 227 1 1 1 1 0 0 0 1 0 50 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 10 10 0 1023 0 -1 -1 0 0 0 1 1 0 17 0 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 0 0 0 104 16 0 120 20 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 212 8 0 220 8 0 228 12 0 228 12 0 240 18 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 120 31 0 151 14 0',
    'ref 18 DELPHI 655 1 1 1 1 0 0 0 1 0 25 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 4 0 10 10 1021 0 2 -1 0 0 0 1 1 0 18 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 205 4 4 189 10 0 199 6 0 104 3 0 107 7 0 114 2 0 116 6 0 122 2 0 124 4 0 128 4 0 133 2 0 135 4 0 139 5 0 144 3 0 329 8 0 337 8 0 337 8 0 345 12 0 357 18 0 0 0 0 0 0 0 0 0 0 0 0 0 199 6 0 237 40 0 277 6 0',
    'ref 19 CHAN 672 1 1 1 1 0 0 0 1 0 25 0 0 0 1 1 0 0 0 0 1 0 0 0 10 99 99 0 0 1 10 10 1021 0 -1 -1 0 0 0 1 1 0 19 2 0 0 1 1 0 1 1 0 1 1 56 6 6 205 4 4 0 1 1 8 6 6 0 1 1 0 0 0 104 16 0 120 20 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 212 8 0 220 8 0 228 12 0 228 12 0 240 18 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 120 31 0 151 14 0',
    'fromname 0 -1 16 -1',
    'occupy 0 32767',
    'fullname 101 35 643',
    'token 0 3661716597 416450293',
    'token 1 1441591137 926650037',
    'token 2 3141705899 3778098663',
    'token 3 3550428895 1781664631',
    'token 4 2967471641 4015402633',
    'token 5 4244359989 4064382393',
    'token 6 1593731861 1967993749',
    'token 7 3724316059 2821310935',
    'token 8 2316660059 342597219',
    'token 9 2128902757 3302285733',
    'token 10 1160524645 220450409',
    'token 11 2252905967 3086024331',
    'token 12 2693622863 1644251879',
    'token 13 148713033 862780217',
    'token 14 2841660713 1031154413',
    'token 15 4044535539 2392720351',
    'token 16 4205949501 2040749901',
    'token 17 3829021219 774155861',
    'token 18 2560447747 1081467389',
    'token 19 485731659 2946809863',
    'one 1 1 1',
    'place 1 2 0 2 25166208 64',
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "TechnoTypeClass",
    "InfantryTypeClass", "IniName", "Name", "IsCrushable", "IsStealthy",
    "IsSelectable", "IsLegalTarget", "IsInsignificant", "IsImmune",
    "IsFlammable", "IsSentient", "Armor", "MaxStrength", "ImageData",
    "RadarIcon", "IsLeader", "IsScanner", "IsNominal", "IsTheater",
    "IsTurretEquipped", "IsTwoShooter", "IsRepairable", "IsBuildable",
    "IsCrew", "IsTransporter", "SightRange", "Cost", "Scenario", "Level",
    "Pre", "Risk", "Reward", "MaxSpeed", "MaxAmmo", "Ownable", "CameoData",
    "Primary", "Secondary", "IsFemale", "IsCrawling", "IsCapture",
    "IsFraidyCat", "IsCivilian", "IsAvoidingTiberium", "Type", "DoControls",
    "FireLaunch", "ProneLaunch", "InfantryType", "WeaponType", "MPHType",
    "ArmorType", "StructType", "MissionType", "DirType", "HousesType",
    "TheaterType", "DoType", "DoInfoStruct", "Weapons", "InfantryClass",
    "ObjectClass", "HouseClass", "HouseTypeClass", "BuildingClass",
    "BuildingTypeClass", "BuildingList", "Buildings", "CellClass", "MapClass",
    "Map", "CCFileClass", "MixFileClass", "Retrieve", "Get_Resolution_Factor",
    "Debug_Map", "Special", "Theaters", "LastTheater", "_makepath",
    "_MAX_FNAME", "_MAX_EXT", "_MAX_PATH", "stricmp", "Cell_Coord",
    "REFRESH_EOL", "INFANTRY_COUNT", "WEAPON_COUNT", "DO_COUNT",
    "STRUCTF_NONE", "STRUCTF_EYE", "HOUSEF_GOOD",
)

FORBIDDEN = ("function.h", "type.h", "FootClass", "TechnoClass",
             "CCINIClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_idata_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "idata.cpp").read_text()
    header = (root / "idata.h").read_text()
    stub = (root / "idatastub.h").read_text()
    stub_cpp = (root / "idatastub.cpp").read_text()

    if cpp.count('#include "idata.h"') != 1:
        fail("idata.cpp does not include the routed idata.h")
    if "function.h" in cpp or "type.h" in cpp:
        fail("idata.cpp still includes the umbrella")
    if cpp.count("static InfantryTypeClass const ") != 20:
        fail("the shipped table is not the twenty static entries")
    if "InfantryTypeClass const * const InfantryTypeClass::Pointers[INFANTRY_COUNT]" not in cpp:
        fail("the shipped Pointers array is missing")
    if cpp.count("new InfantryClass(") != 2:
        fail("the creation routines lost the shipped construction")
    if cpp.count("MixFileClass::Retrieve(fullname)") != 3:
        fail("the unit lost the shipped mixfile branches")
    if cpp.count('sprintf(buffer, "%.4sICON"') != 1:
        fail("One_Time lost the shipped ICON name")
    if cpp.count('sprintf(buffer, "%.4sICNH"') != 2:
        fail("the unit lost the shipped ICNH names")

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
                   "static InfantryTypeClass const * const Pointers[INFANTRY_COUNT]",
                   "static InfantryTypeClass const & As_Reference(InfantryType type)"):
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
                   "class MixFileClass",
                   "class InfantryClass : public ObjectClass",
                   "class HouseClass",
                   "class BuildingList",
                   "class MapClass",
                   "extern WeaponTypeClass const Weapons[WEAPON_COUNT];",
                   "inline COORDINATE Cell_Coord(CELL cell)",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("WeaponTypeClass const Weapons[WEAPON_COUNT]",
                   "InfantryClass::InfantryClass(InfantryType type, HousesType house)",
                   "bool InfantryClass::Unlimbo(COORDINATE pos, DirType dir)",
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
    # Pinned: Win32 `long` -> cnc_long/cnc_ulong in place (idempotent),
    # so the probe sizes above are the pinned sizes.
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_idata_td: function.h routed at idata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
