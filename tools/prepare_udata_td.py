#!/usr/bin/env python3
"""Normalise the ``udata_td`` extraction for cpp2rust and pin its closure.

``TIBERIANDAWN/UDATA.CPP`` is the Tiberian Dawn unit-type table. Measured: 1456
own live lines, class set ``['BuildingClass', 'CCFileClass', 'HouseClass',
'MixFileClass', 'ObjectClass', 'TechnoTypeClass', 'UnitClass',
'UnitTypeClass']``. The unit includes ``function.h``, the umbrella that pulls in
the whole object model, so the extraction routes it at ``udata.h`` and supplies
the reached collaborators in ``udatastub.h`` / ``udatastub.cpp``:

* ``AbstractTypeClass`` / ``ObjectTypeClass`` / ``TechnoTypeClass`` -- the
  flattened bases (``TYPE.H:232-270`` / ``:272-365`` / ``:395-620``) with the
  shipped constructor bodies (``TECHNO.CPP:149-230`` over
  ``OBJECT.CPP:113-139`` over ``ABSTRACT.CPP:96-101``) in ``udata.h``;
* ``RTTIType`` / ``MissionType`` / ``MPHType`` / ``HousesType`` / ``AnimType`` /
  ``WeaponType`` / ``ArmorType`` / ``TheaterType`` / ``DirType`` / ``SpeedType``
  / ``StructType`` / ``UnitType`` -- the shipped enumerations;
* ``WeaponTypeClass`` and ``Weapons`` (``CONST.CPP:73-100``) -- the attack, ROF
  and range values the ``TechnoTypeClass`` constructor reads;
* ``MixFileClass::Retrieve`` -- flattened to the deterministic name token
  (FNV-1a, forced odd) both halves compute;
* ``Theaters`` / ``LastTheater`` -- the shipped theater suffixes ``Init``
  appends;
* ``UnitClass`` / ``ObjectClass`` / ``HouseClass`` / ``HouseTypeClass`` /
  ``BuildingClass`` / ``BuildingTypeClass`` / ``Buildings`` -- the object the
  creation routines build and the factory heap ``Who_Can_Build_Me`` walks,
  recorded in ``udatastub.cpp``;
* ``Get_Resolution_Factor`` / ``Get_Build_Frame_Width`` / ``Height`` /
  ``Cell_Coord`` / ``Random_Pick`` / ``Fixed_To_Cardinal`` / ``_makepath`` /
  ``stricmp`` / ``MAX`` -- the shipped helpers.

What the pre-pass does, idempotently:

1. asserts the routing, the twenty-two live entries and the closure names;
2. compiles both translation units to **0 errors** under the exact flags
   ``compile_commands.json`` uses (``-DNDEBUG`` included);
3. compiles and runs a probe over the pinned values: the enumerations,
   ``sizeof`` of the four classes, every table entry, a fresh construction,
   ``From_Name``, ``One_Time``'s tokens and ``MaxSize``, ``Init``'s theater
   tokens, ``Occupy_List``, ``Dimensions``, ``Repair_Cost``, ``Repair_Step``,
   ``Max_Pips``, the two creation records and ``Who_Can_Build_Me``.

Usage: prepare_udata_td.py [DIR]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent
           / "cpp" / "extracted" / "udata_td")

PROBE = r"""
#include "udata.h"
#include <cstdio>
int main()
{
	std::printf("size %d %d %d %d\n", (int)sizeof(AbstractTypeClass),
		(int)sizeof(ObjectTypeClass), (int)sizeof(TechnoTypeClass),
		(int)sizeof(UnitTypeClass));
	std::printf("enum %d %d %d %d %d %d %d %d %d\n", (int)UNIT_NONE,
		(int)UNIT_HTANK, (int)UNIT_STEG, (int)UNIT_COUNT, (int)RTTI_UNITTYPE,
		(int)MISSION_GUARD, (int)MISSION_HARVEST, (int)MISSION_HUNT,
		(int)MISSION_DECONSTRUCTION);
	std::printf("enum2 %d %d %d %d %d %d %d\n", (int)SPEED_FLOAT,
		(int)SPEED_TRACK, (int)MPH_MEDIUM, (int)MPH_FAST, (int)DIR_MAX,
		(int)THEATER_WINTER, (int)WEAPON_COUNT);
	for (int i = 0; i < UNIT_COUNT; i++) {
		UnitTypeClass const & u = UnitTypeClass::As_Reference((UnitType)i);
		std::printf("ref %d %d %s name %d level %d pre %d risk %d reward %d cost %d sight %d str %d ammo %d own %u speed %d mph %d rot %d toff %d mission %d exp %d maxsize %d | flags c%d st%d sel%d leg%d ins%d imm%d fla%d sen%d lead%d scan%d nom%d thea%d tur%d two%d rep%d bui%d crew%d trans%d good%d eight%d crush%d harv%d chunky%d radar%d fire%d lock%d track%d gig%d cloak%d anim%d | w %d %d\n",
			i, (int)u.Type, u.IniName, u.Name, (int)u.Level, (int)u.Pre,
			u.Risk, u.Reward, u.Cost, u.SightRange, (int)u.MaxStrength,
			u.MaxAmmo, (unsigned)u.Ownable, (int)u.Speed, (int)u.MaxSpeed,
			(int)u.ROT, (int)u.TurretOffset, (int)u.Mission, (int)u.Explosion,
			u.MaxSize,
			(int)u.IsCrushable, (int)u.IsStealthy, (int)u.IsSelectable,
			(int)u.IsLegalTarget, (int)u.IsInsignificant, (int)u.IsImmune,
			(int)u.IsFlammable, (int)u.IsSentient,
			(int)u.IsLeader, (int)u.IsScanner, (int)u.IsNominal,
			(int)u.IsTheater, (int)u.IsTurretEquipped, (int)u.IsTwoShooter,
			(int)u.IsRepairable, (int)u.IsBuildable, (int)u.IsCrew,
			(int)u.IsTransporter,
			(int)u.IsCrateGoodie, (int)u.IsPieceOfEight, (int)u.IsCrusher,
			(int)u.IsToHarvest, (int)u.IsChunkyShape, (int)u.IsRadarEquipped,
			(int)u.IsFireAnim, (int)u.IsLockTurret, (int)u.IsTracked,
			(int)u.IsGigundo, (int)u.IsCloakable, (int)u.IsAnimating,
			(int)u.Primary, (int)u.Secondary);
	}
	std::printf("fromname %d %d %d %d %d\n",
		(int)UnitTypeClass::From_Name("HTNK"),
		(int)UnitTypeClass::From_Name("mcv"),
		(int)UnitTypeClass::From_Name("nope"),
		(int)UnitTypeClass::From_Name("STEG"),
		(int)UnitTypeClass::From_Name(0));
	UnitTypeClass::One_Time();
	for (int i = 0; i < UNIT_COUNT; i++) {
		UnitTypeClass const & u = UnitTypeClass::As_Reference((UnitType)i);
		std::printf("token %d %u %u %d\n", i,
			(unsigned)(size_t)u.ImageData, (unsigned)(size_t)u.CameoData,
			u.MaxSize);
	}
	for (int i = 0; i < UNIT_COUNT; i++) {
		int w = 0, h = 0;
		UnitTypeClass const & u = UnitTypeClass::As_Reference((UnitType)i);
		u.Dimensions(w, h);
		std::printf("dims %d %d %d %d %d\n", i, w, h, u.Repair_Cost(),
			u.Max_Pips());
	}
	{
		short const * l = UnitTypeClass::As_Reference(UNIT_GUNBOAT).Occupy_List();
		std::printf("occ %d %d %d %d\n", (int)l[0], (int)l[1], (int)l[2],
			(int)l[3]);
	}
	{
		short const * l = UnitTypeClass::As_Reference(UNIT_HTANK).Occupy_List();
		std::printf("occ2 %d %d\n", (int)l[0], (int)l[1]);
	}
	UnitTypeClass::Init(THEATER_DESERT);
	for (int i = 0; i < UNIT_COUNT; i++) {
		UnitTypeClass const & u = UnitTypeClass::As_Reference((UnitType)i);
		std::printf("init %d %u\n", i, (unsigned)(size_t)u.CameoData);
	}
	HouseTypeClass htc;
	htc.House = HOUSE_GOOD;
	HouseClass hc;
	hc.Class = &htc;
	ObjectClass * one = UnitTypeClass::As_Reference(UNIT_HTANK).Create_One_Of(&hc);
	std::printf("one %d %d %d\n", one != 0, UdataCreateType[0],
		UdataCreateHouse[0]);
	bool placed = UnitTypeClass::As_Reference(UNIT_APC).Create_And_Place((CELL)0x0081, HOUSE_BAD);
	std::printf("place %d %d %d %d %u %d\n", placed, UdataCreateType[1],
		UdataCreateHouse[1], UdataUnlimboType[0], UdataUnlimboCoord[0],
		UdataUnlimboDir[0]);
	Buildings.Clear();
	BuildingTypeClass bt;
	bt.ToBuild = RTTI_UNITTYPE;
	BuildingClass * b = Buildings.Add();
	b->IsInLimbo = 0;
	b->IsLeader = 1;
	b->Radio = 0;
	b->ActLike = HOUSE_GOOD;
	b->Mission = MISSION_GUARD;
	b->House = &hc;
	b->Class = &bt;
	BuildingClass * w = UnitTypeClass::As_Reference(UNIT_HTANK).Who_Can_Build_Me(false, false, HOUSE_GOOD);
	std::printf("who %d %d %d\n", w == b, Buildings.Count(), w != 0);
	w = UnitTypeClass::As_Reference(UNIT_HTANK).Who_Can_Build_Me(false, false, HOUSE_BAD);
	std::printf("who2 %d\n", w != 0);
	w = UnitTypeClass::As_Reference(UNIT_HTANK).Who_Can_Build_Me(false, true, HOUSE_GOOD);
	std::printf("who3 %d\n", w != 0);
	b->Mission = MISSION_DECONSTRUCTION;
	w = UnitTypeClass::As_Reference(UNIT_HTANK).Who_Can_Build_Me(false, false, HOUSE_GOOD);
	std::printf("who4 %d\n", w != 0);
	return 0;
}
"""

EXPECTED = (
    'size 16 40 96 104',
    'enum -1 0 21 22 4 4 8 13 18',
    'enum2 6 1 18 40 254 3 25',
    'ref 0 0 HTNK name 88 level 5 pre 131072 risk 38 reward 80 cost 1500 sight 4 str 600 ammo -1 own 1017 speed 1 mph 12 rot 5 toff 0 mission 13 exp 7 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur1 two1 rep1 bui1 crew1 trans0 good1 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track1 gig1 cloak0 anim0 | w 11 13',
    'ref 1 1 MTNK name 87 level 3 pre 0 risk 45 reward 62 cost 800 sight 3 str 400 ammo -1 own 1017 speed 1 mph 18 rot 5 toff 0 mission 13 exp 3 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur1 two0 rep1 bui1 crew1 trans0 good1 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track1 gig1 cloak0 anim0 | w 10 -1',
    'ref 2 2 LTNK name 86 level 3 pre 0 risk 26 reward 56 cost 600 sight 3 str 300 ammo -1 own 1018 speed 1 mph 18 rot 5 toff 0 mission 13 exp 2 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur1 two0 rep1 bui1 crew1 trans0 good1 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track1 gig0 cloak0 anim0 | w 9 -1',
    'ref 3 3 STNK name 85 level 5 pre 16 risk 32 reward 81 cost 900 sight 4 str 110 ammo -1 own 1018 speed 1 mph 30 rot 5 toff 0 mission 13 exp 3 maxsize 0 | flags c0 st1 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur0 two1 rep1 bui1 crew1 trans0 good1 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track1 gig0 cloak1 anim0 | w 4 -1',
    'ref 4 4 FTNK name 84 level 4 pre 16 risk 32 reward 66 cost 800 sight 4 str 300 ammo -1 own 1018 speed 1 mph 18 rot 5 toff 0 mission 13 exp 10 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur0 two1 rep1 bui1 crew1 trans0 good1 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track1 gig0 cloak0 anim0 | w 6 -1',
    'ref 5 5 VICE name 651 level 99 pre 0 risk 36 reward 20 cost 800 sight 4 str 150 ammo -1 own 1023 speed 1 mph 18 rot 5 toff 0 mission 13 exp 9 maxsize 0 | flags c0 st1 sel1 leg1 ins1 imm0 fla0 sen1 lead1 scan0 nom1 thea0 tur0 two0 rep0 bui0 crew0 trans0 good0 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track0 gig0 cloak0 anim1 | w 7 -1',
    'ref 6 6 APC name 110 level 4 pre 32768 risk 32 reward 15 cost 700 sight 4 str 200 ammo -1 own 1019 speed 1 mph 35 rot 5 toff 0 mission 13 exp 3 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur0 two0 rep1 bui1 crew0 trans1 good1 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track1 gig0 cloak0 anim0 | w 16 -1',
    'ref 7 7 MSAM name 92 level 7 pre 2097152 risk 90 reward 72 cost 800 sight 4 str 100 ammo -1 own 1019 speed 1 mph 18 rot 5 toff 0 mission 4 exp 7 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur1 two1 rep1 bui1 crew1 trans0 good1 eight0 crush0 harv0 chunky0 radar0 fire0 lock1 track1 gig0 cloak0 anim0 | w 14 -1',
    'ref 8 8 JEEP name 94 level 2 pre 0 risk 32 reward 41 cost 400 sight 2 str 150 ammo -1 own 1017 speed 3 mph 30 rot 10 toff 0 mission 13 exp 2 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur1 two0 rep1 bui1 crew1 trans0 good1 eight0 crush0 harv0 chunky0 radar0 fire0 lock0 track1 gig0 cloak0 anim0 | w 16 -1',
    'ref 9 9 BGGY name 89 level 4 pre 0 risk 32 reward 42 cost 300 sight 2 str 140 ammo -1 own 1018 speed 3 mph 30 rot 10 toff 0 mission 13 exp 2 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur1 two0 rep1 bui1 crew1 trans0 good1 eight0 crush0 harv0 chunky0 radar0 fire0 lock0 track0 gig0 cloak0 anim0 | w 16 -1',
    'ref 10 10 HARV name 98 level 2 pre 128 risk 0 reward 85 cost 1400 sight 2 str 600 ammo -1 own 1019 speed 3 mph 12 rot 5 toff 0 mission 8 exp 0 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead0 scan0 nom1 thea0 tur0 two0 rep1 bui1 crew1 trans0 good1 eight0 crush1 harv1 chunky0 radar0 fire0 lock0 track1 gig1 cloak0 anim0 | w -1 -1',
    'ref 11 11 ARTY name 99 level 6 pre 0 risk 221 reward 73 cost 450 sight 4 str 75 ammo -1 own 1018 speed 1 mph 12 rot 2 toff 0 mission 13 exp 7 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur0 two0 rep1 bui1 crew1 trans0 good1 eight0 crush0 harv0 chunky0 radar0 fire0 lock0 track1 gig0 cloak0 anim0 | w 15 -1',
    'ref 12 12 MLRS name 100 level 7 pre 4 risk 80 reward 30 cost 750 sight 4 str 120 ammo 2 own 1018 speed 1 mph 18 rot 5 toff 0 mission 13 exp 3 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur1 two0 rep1 bui1 crew1 trans0 good1 eight0 crush0 harv0 chunky0 radar0 fire0 lock1 track1 gig1 cloak0 anim0 | w 22 -1',
    'ref 13 13 LST name 107 level 99 pre 0 risk 0 reward 40 cost 300 sight 3 str 400 ammo -1 own 1019 speed 5 mph 30 rot 127 toff 0 mission 13 exp 0 maxsize 0 | flags c0 st0 sel0 leg0 ins1 imm1 fla0 sen1 lead0 scan0 nom1 thea0 tur0 two0 rep0 bui0 crew0 trans1 good0 eight0 crush0 harv0 chunky1 radar0 fire0 lock0 track0 gig1 cloak0 anim0 | w -1 -1',
    'ref 14 14 MHQ name 93 level 99 pre 0 risk 0 reward 100 cost 600 sight 5 str 110 ammo -1 own 1019 speed 1 mph 18 rot 5 toff 0 mission 13 exp 3 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead0 scan0 nom0 thea0 tur0 two0 rep1 bui1 crew1 trans0 good0 eight0 crush1 harv0 chunky0 radar1 fire0 lock0 track1 gig0 cloak0 anim0 | w -1 -1',
    'ref 15 15 BOAT name 156 level 99 pre 0 risk 205 reward 40 cost 300 sight 5 str 700 ammo -1 own 1019 speed 6 mph 8 rot 1 toff 14 mission 4 exp 0 maxsize 0 | flags c0 st0 sel1 leg1 ins1 imm0 fla0 sen1 lead1 scan0 nom1 thea0 tur1 two1 rep0 bui0 crew1 trans0 good0 eight0 crush0 harv0 chunky1 radar0 fire0 lock0 track0 gig1 cloak0 anim0 | w 17 -1',
    'ref 16 16 MCV name 157 level 7 pre 2097152 risk 0 reward 86 cost 5000 sight 2 str 600 ammo -1 own 1019 speed 3 mph 12 rot 5 toff 0 mission 13 exp 0 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead0 scan0 nom0 thea0 tur0 two0 rep0 bui1 crew1 trans0 good1 eight0 crush1 harv0 chunky0 radar0 fire0 lock0 track1 gig1 cloak0 anim0 | w -1 -1',
    'ref 17 17 BIKE name 158 level 2 pre 0 risk 32 reward 45 cost 500 sight 2 str 160 ammo -1 own 1018 speed 3 mph 40 rot 10 toff 0 mission 13 exp 2 maxsize 0 | flags c0 st0 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom0 thea0 tur0 two0 rep1 bui1 crew1 trans0 good1 eight0 crush0 harv0 chunky0 radar0 fire0 lock0 track0 gig0 cloak0 anim0 | w 4 -1',
    'ref 18 18 TRIC name 235 level 99 pre 0 risk 80 reward 50 cost 0 sight 5 str 700 ammo -1 own 8 speed 1 mph 8 rot 5 toff 0 mission 4 exp 73 maxsize 0 | flags c0 st1 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom1 thea0 tur0 two0 rep0 bui0 crew0 trans0 good0 eight1 crush1 harv0 chunky0 radar0 fire1 lock0 track0 gig1 cloak0 anim0 | w 23 -1',
    'ref 19 19 TREX name 234 level 99 pre 0 risk 124 reward 50 cost 0 sight 5 str 750 ammo -1 own 8 speed 1 mph 18 rot 5 toff 0 mission 4 exp 74 maxsize 0 | flags c0 st1 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom1 thea0 tur0 two0 rep0 bui0 crew0 trans0 good0 eight1 crush1 harv0 chunky0 radar0 fire1 lock0 track0 gig1 cloak0 anim0 | w 24 -1',
    'ref 20 20 RAPT name 236 level 99 pre 0 risk 124 reward 50 cost 0 sight 5 str 180 ammo -1 own 8 speed 1 mph 40 rot 5 toff 0 mission 4 exp 76 maxsize 0 | flags c0 st1 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom1 thea0 tur0 two0 rep0 bui0 crew0 trans0 good0 eight1 crush0 harv0 chunky0 radar0 fire1 lock0 track0 gig1 cloak0 anim0 | w 24 -1',
    'ref 21 21 STEG name 237 level 99 pre 0 risk 80 reward 50 cost 0 sight 5 str 600 ammo -1 own 8 speed 1 mph 8 rot 5 toff 0 mission 4 exp 75 maxsize 0 | flags c0 st1 sel1 leg1 ins0 imm0 fla0 sen1 lead1 scan0 nom1 thea0 tur0 two0 rep0 bui0 crew0 trans0 good0 eight1 crush1 harv0 chunky0 radar0 fire1 lock0 track0 gig1 cloak0 anim0 | w 23 -1',
    'fromname 0 16 -1 21 -1',
    'token 0 1259911373 739646947 8',
    'token 1 1956121081 3933189463 8',
    'token 2 987076609 3614022287 8',
    'token 3 143050567 1635899445 8',
    'token 4 1331213963 1501425817 8',
    'token 5 2131261143 0 8',
    'token 6 1489198047 2847503869 8',
    'token 7 2152910897 983197375 26',
    'token 8 2928691343 1887098989 8',
    'token 9 405043721 4047372039 8',
    'token 10 3936985029 342478699 8',
    'token 11 528601835 376088337 8',
    'token 12 2823028813 2309185091 26',
    'token 13 3882640055 0 8',
    'token 14 3331088069 1092200427 8',
    'token 15 3959069133 0 8',
    'token 16 1679013663 3592110909 8',
    'token 17 2665731811 3029821537 8',
    'token 18 1554850033 0 8',
    'token 19 910551049 0 8',
    'token 20 2158684971 0 8',
    'token 21 1609619793 0 8',
    'dims 0 6 6 4 0',
    'dims 1 6 6 3 0',
    'dims 2 6 6 3 0',
    'dims 3 6 6 13 0',
    'dims 4 6 6 4 0',
    'dims 5 6 6 8 0',
    'dims 6 6 6 6 5',
    'dims 7 20 20 13 0',
    'dims 8 6 6 4 0',
    'dims 9 6 6 3 0',
    'dims 10 6 6 4 7',
    'dims 11 6 6 10 0',
    'dims 12 20 20 10 0',
    'dims 13 6 6 1 5',
    'dims 14 6 6 9 0',
    'dims 15 46 18 0 0',
    'dims 16 6 6 13 0',
    'dims 17 6 6 5 0',
    'dims 18 6 6 0 0',
    'dims 19 6 6 0 0',
    'dims 20 6 6 0 0',
    'dims 21 6 6 0 0',
    'occ 0 -1 1 32767',
    'occ2 0 32767',
    'init 0 1528791361',
    'init 1 2474938107',
    'init 2 1093356637',
    'init 3 3798122953',
    'init 4 1536737111',
    'init 5 0',
    'init 6 1142396001',
    'init 7 2893836595',
    'init 8 365137169',
    'init 9 1935084133',
    'init 10 1951599225',
    'init 11 528036933',
    'init 12 2290584743',
    'init 13 0',
    'init 14 2046766783',
    'init 15 0',
    'init 16 4211067681',
    'init 17 2707799791',
    'init 18 0',
    'init 19 0',
    'init 20 0',
    'init 21 0',
    'one 1 0 0',
    'place 1 6 1 6 41943424 127',
    'who 1 1 1',
    'who2 0',
    'who3 1',
    'who4 0',
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DNDEBUG")

CLOSURE = (
    "AbstractTypeClass", "ObjectTypeClass", "TechnoTypeClass",
    "UnitTypeClass", "IniName", "Name", "IsCrushable", "IsStealthy",
    "IsSelectable", "IsLegalTarget", "IsInsignificant", "IsImmune",
    "IsFlammable", "IsSentient", "Armor", "MaxStrength", "ImageData",
    "RadarIcon", "IsLeader", "IsScanner", "IsNominal", "IsTheater",
    "IsTurretEquipped", "IsTwoShooter", "IsRepairable", "IsBuildable",
    "IsCrew", "IsTransporter", "SightRange", "Cost", "Scenario", "Level",
    "Pre", "Risk", "Reward", "MaxSpeed", "MaxAmmo", "Ownable", "CameoData",
    "Primary", "Secondary", "IsCrateGoodie", "IsPieceOfEight", "IsCrusher",
    "IsToHarvest", "IsChunkyShape", "IsRadarEquipped", "IsFireAnim",
    "IsLockTurret", "IsTracked", "IsGigundo", "IsCloakable", "IsAnimating",
    "Type", "Speed", "ROT", "TurretOffset", "Mission", "Explosion", "MaxSize",
    "RTTIType", "RTTI_UNITTYPE", "MissionType", "MISSION_GUARD",
    "MISSION_HARVEST", "MISSION_HUNT", "MISSION_DECONSTRUCTION", "MPHType",
    "MPH_MEDIUM", "MPH_FAST", "HousesType", "HOUSE_GOOD", "HOUSE_BAD",
    "AnimType", "WeaponType", "WEAPON_NONE", "ArmorType", "TheaterType",
    "TheaterDataType", "DirType", "SpeedType", "StructType", "UnitType",
    "UNIT_NONE", "UNIT_HTANK", "UNIT_COUNT", "WeaponTypeClass", "Weapons",
    "MixFileClass", "Retrieve", "Theaters", "LastTheater", "UnitClass",
    "ObjectClass", "HouseClass", "HouseTypeClass", "BuildingClass",
    "BuildingTypeClass", "Buildings", "Get_Resolution_Factor",
    "Get_Build_Frame_Width", "Get_Build_Frame_Height", "Cell_Coord",
    "Random_Pick", "Fixed_To_Cardinal", "_makepath", "_MAX_FNAME",
    "_MAX_EXT", "_MAX_PATH", "stricmp", "MAX", "REFRESH_EOL", "MAP_CELL_W",
    "MAKE_LONG", "CCFileClass",
)

FORBIDDEN = ("function.h", "FootClass", "TechnoClass",
             "AircraftClass", "InfantryClass", "VesselClass")


def fail(message: str) -> None:
    raise SystemExit("prepare_udata_td: " + message)


def assert_text(root: Path) -> None:
    cpp = (root / "udata.cpp").read_text()
    header = (root / "udata.h").read_text()
    stub = (root / "udatastub.h").read_text()
    stub_cpp = (root / "udatastub.cpp").read_text()

    if cpp.count('#include "udata.h"') != 1:
        fail("udata.cpp does not include the routed udata.h")
    if "function.h" in cpp:
        fail("udata.cpp still includes the umbrella")
    # Twenty-two live entries; `UnitNukeTank` is behind the shipped
    # `PETROGLYPH_EXAMPLE_MOD` guard, so the text carries twenty-three.
    if cpp.count("static UnitTypeClass const ") != 23:
        fail("the shipped table is not the twenty-three written entries")
    if "PETROGLYPH_EXAMPLE_MOD" not in cpp:
        fail("the shipped optional-entry guard is missing")
    if "UnitTypeClass const * const UnitTypeClass::Pointers[UNIT_COUNT]" not in cpp:
        fail("the shipped Pointers array is missing")
    if cpp.count("new UnitClass(") != 2:
        fail("the creation routines lost the shipped construction")
    if cpp.count("MixFileClass::Retrieve(fullname)") != 4:
        fail("the shape branches moved")
    if cpp.count("MixFileClass::Retrieve(\"WAKE.SHP\")") != 1:
        fail("One_Time lost the wake shape")
    if "return(*Pointers[type]);" not in cpp:
        fail("As_Reference lost the shipped lookup")

    guard = "#ifndef UDATA_TD_H\n#define UDATA_TD_H\n\n#include \"udatastub.h\"\n"
    if guard not in header:
        fail("udata.h does not include the stub after its guard")
    code_lines = "\n".join(line for line in header.splitlines()
                           if not line.lstrip().startswith(("//", "/*", "*")))
    if " virtual " in code_lines:
        fail("the derived declaration is not de-virtualised")
    for needle in ("class AbstractTypeClass",
                   "class ObjectTypeClass : public AbstractTypeClass",
                   "class TechnoTypeClass : public ObjectTypeClass",
                   "class UnitTypeClass : public TechnoTypeClass",
                   "static UnitTypeClass const & As_Reference(UnitType type)",
                   "static void One_Time(void)"):
        if needle not in header:
            fail("udata.h is missing %r" % needle)

    for name in CLOSURE:
        if name not in header and name not in stub:
            fail("the closure is missing %s" % name)
    code = "\n".join(line for line in stub.splitlines()
                     if not line.lstrip().startswith(("//", "*", "/*")))
    for name in FORBIDDEN:
        if name in code:
            fail("the stub carries the foreign name %s" % name)

    for needle in ("#ifndef UDATASTUB_TD_H",
                   "UNIT_NONE=-1",
                   "class MixFileClass",
                   "class UnitClass : public ObjectClass",
                   "class HouseClass",
                   "class BuildingClass",
                   "class BuildingHeap",
                   "inline COORDINATE Cell_Coord(CELL cell)",
                   "inline DirType Random_Pick(DirType a, DirType b)",
                   "inline unsigned Fixed_To_Cardinal(",
                   "inline void _makepath(",
                   "#define _MAX_FNAME 256",
                   "#define _MAX_EXT 256",
                   "2166136261U",
                   "16777619U",
                   "class WeaponTypeClass",
                   "extern WeaponTypeClass const Weapons[WEAPON_COUNT];"):
        if needle not in stub:
            fail("the stub is missing %r" % needle)

    for needle in ("WeaponTypeClass const Weapons[WEAPON_COUNT]",
                   "TheaterDataType const Theaters[THEATER_COUNT]",
                   "TheaterType LastTheater",
                   "BuildingHeap Buildings;",
                   "UnitClass::UnitClass(UnitType type, HousesType house)",
                   "bool UnitClass::Unlimbo(COORDINATE pos, DirType dir)",
                   "int stricmp(char const *a, char const *b)"):
        if needle not in stub_cpp:
            fail("udatastub.cpp is missing %r" % needle)


def compile_extraction(root: Path) -> None:
    for unit in ("udata.cpp", "udatastub.cpp"):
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
            str(root / "udata.cpp"), str(root / "udatastub.cpp"),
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
    if not (root / "udata.cpp").is_file():
        fail("%s does not hold the extraction" % root)

    assert_text(root)
    compile_extraction(root)
    probe(root)
    print("prepare_udata_td: function.h routed at udata.h; 0 errors, "
          "%d closure names and %d probe lines verified"
          % (len(CLOSURE), len(EXPECTED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
