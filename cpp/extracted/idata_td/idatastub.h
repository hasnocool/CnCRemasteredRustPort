// The closure `TIBERIANDAWN/IDATA.CPP` needs from the object model.
//
// IDATA.CPP includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: 1593 own live lines and the class set
// `['BuildingClass', 'CCFileClass', 'HouseClass', 'InfantryClass',
// 'InfantryTypeClass', 'MixFileClass', 'ObjectClass', 'TechnoTypeClass']`.
// `InfantryTypeClass` is the module; the others are the surface the unit's
// own bodies read or call:
//
//   * `AbstractTypeClass` (`TYPE.H:232-270`), `ObjectTypeClass`
//     (`TYPE.H:272-365`) and `TechnoTypeClass` (`TYPE.H:395-620`) -- the
//     flattened bases, with the shipped constructor bodies
//     (`TECHNO.CPP:149-230` over `OBJECT.CPP:113-135` over
//     `ABSTRACT.CPP:97-103`) in `idata.h`.
//   * `InfantryTypeClass` (`TYPE.H:1074-1160`) -- the shipped declaration,
//     apart from the dropped virtuals and the `SCENARIO_EDITOR` methods.
//   * `InfantryType` (`DEFINES.H:973-999`), `WeaponType` (`:1806-1840`),
//     `MPHType` (`:611-625`), `ArmorType` (`:1849-1857`), `StructType`
//     (`:812-845`), `MissionType` (`:485-513`), `DirType` (`:2118-2131`),
//     `HousesType` (`:655-670`) and `TheaterType` (`:1987-1996`).
//   * `DoType` / `DoInfoStruct` (`DEFINES.H:1534-1591`).
//   * `Weapons` (`EXTERNS.H:345`, `CONST.CPP:73-102`) -- the three fields
//     `TechnoTypeClass` reads to compute `Risk`; the shipped values.
//   * `MixFileClass::Retrieve` (`MIXFILE.H:55`) -- asset I/O, flattened to a
//     deterministic name token (FNV-1a, forced odd).
//   * `CCFileClass` (`CCFILE.H:49`) -- the unused local `One_Time` declares.
//   * `InfantryClass` (`INFANTRY.H:49`), `ObjectClass` (`OBJECT.H:58`),
//     `HouseClass` (`HOUSE.H:57`), `BuildingClass` (`BUILDING.H:55`) -- the
//     objects the creation and build-availability routines reach; recorded in
//     `idatastub.cpp`.
//   * `Map` / `CellClass` (`CELL.H:46`, `EXTERNS.H:125`) -- the one
//     `Closest_Free_Spot` call `Create_And_Place` makes.
//   * `_makepath` / `_MAX_FNAME` / `_MAX_EXT` / `_MAX_PATH`, `sprintf`,
//     `stricmp`, `Get_Resolution_Factor`, `Debug_Map`, `Special.IsNamed`,
//     `Theaters` / `LastTheater`.
//
// Declared reductions (both halves compile this same file):
//
//   1. `Get_Resolution_Factor` answers 0, the shipped 320x200 branch, so
//      `One_Time` loads `ICON` cameos and `Init` performs no theatre load.
//   2. `CellClass::Closest_Free_Spot` answers the coordinate it is handed, so
//      the placement coordinate is deterministic and identical on both sides.
//   3. `Buildings.Count()` is 0, so `Who_Can_Build_Me` returns null without
//      fabricating a building; the shipped building search is `BUILDING.CPP`.
#ifndef IDATASTUB_H
#define IDATASTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

#define REFRESH_EOL 32767

/* `DEFINES.H:543,557`: the game's 32-bit coordinate/lepton types. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `DEFINES.H:193-220`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,

	RTTI_TERRAIN,
	RTTI_ABSTRACTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H:1849-1857`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT
} ArmorType;

/* `DEFINES.H:611-625`, verbatim. */
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0,
	MPH_VERY_SLOW=5,
	MPH_KINDA_SLOW=6,
	MPH_SLOW=8,
	MPH_SLOW_ISH=10,
	MPH_MEDIUM_SLOW=12,
	MPH_MEDIUM=18,
	MPH_MEDIUM_FAST=30,
	MPH_MEDIUM_FASTER=35,
	MPH_FAST=40,
	MPH_ROCKET=60,
	MPH_VERY_FAST=100,
	MPH_LIGHT_SPEED=255
} MPHType;

/* `DEFINES.H:973-999`, verbatim. */
typedef enum InfantryType : char {
	INFANTRY_NONE=-1,
	INFANTRY_E1,
	INFANTRY_E2,
	INFANTRY_E3,
	INFANTRY_E4,
	INFANTRY_E5,
	INFANTRY_E7,
	INFANTRY_RAMBO,

	INFANTRY_C1,
	INFANTRY_C2,
	INFANTRY_C3,
	INFANTRY_C4,
	INFANTRY_C5,
	INFANTRY_C6,
	INFANTRY_C7,
	INFANTRY_C8,
	INFANTRY_C9,
	INFANTRY_C10,
	INFANTRY_MOEBIUS,
	INFANTRY_DELPHI,
	INFANTRY_CHAN,

	INFANTRY_COUNT,
	INFANTRY_FIRST=0
} InfantryType;

inline InfantryType operator++(InfantryType &n) { n = (InfantryType)(((int)n)+1); return n; }
inline InfantryType operator++(InfantryType &n, int) { InfantryType old = n; n = (InfantryType)(((int)n)+1); return old; }

/* `DEFINES.H:1806-1840`, verbatim with `PETROGLYPH_EXAMPLE_MOD` absent. */
typedef enum WeaponType : char {
	WEAPON_NONE=-1,

	WEAPON_RIFLE,
	WEAPON_CHAIN_GUN,
	WEAPON_PISTOL,
	WEAPON_M16,
	WEAPON_DRAGON,
	WEAPON_FLAMETHROWER,
	WEAPON_FLAME_TONGUE,
	WEAPON_CHEMSPRAY,
	WEAPON_GRENADE,
	WEAPON_75MM,
	WEAPON_105MM,
	WEAPON_120MM,
	WEAPON_TURRET_GUN,
	WEAPON_MAMMOTH_TUSK,
	WEAPON_MLRS,
	WEAPON_155MM,
	WEAPON_M60MG,
	WEAPON_TOMAHAWK,
	WEAPON_TOW_TWO,
	WEAPON_NAPALM,
	WEAPON_OBELISK_LASER,
	WEAPON_NIKE,
	WEAPON_HONEST_JOHN,
	WEAPON_STEG,
	WEAPON_TREX,

	WEAPON_COUNT
} WeaponType;

/* `DEFINES.H:812-845`, verbatim through `STRUCT_MISSION`. */
typedef enum StructType : char {
	STRUCT_NONE=-1,
	STRUCT_WEAP,
	STRUCT_GTOWER,
	STRUCT_ATOWER,
	STRUCT_OBELISK,
	STRUCT_RADAR,
	STRUCT_TURRET,
	STRUCT_CONST,
	STRUCT_REFINERY,
	STRUCT_STORAGE,
	STRUCT_HELIPAD,
	STRUCT_SAM,
	STRUCT_AIRSTRIP,
	STRUCT_POWER,
	STRUCT_ADVANCED_POWER,
	STRUCT_HOSPITAL,
	STRUCT_BARRACKS,
	STRUCT_TANKER,
	STRUCT_REPAIR,
	STRUCT_BIO_LAB,
	STRUCT_HAND,
	STRUCT_TEMPLE,
	STRUCT_EYE,
	STRUCT_MISSION
} StructType;

/* `DEFINES.H:485-513`, verbatim. */
typedef enum MissionType : char {
	MISSION_NONE=-1,
	MISSION_SLEEP,
	MISSION_ATTACK,
	MISSION_MOVE,
	MISSION_RETREAT,
	MISSION_GUARD,
	MISSION_STICKY,
	MISSION_ENTER,
	MISSION_CAPTURE,
	MISSION_HARVEST,
	MISSION_GUARD_AREA,
	MISSION_RETURN,
	MISSION_STOP,
	MISSION_AMBUSH,
	MISSION_HUNT,
	MISSION_TIMED_HUNT,
	MISSION_UNLOAD,
	MISSION_SABOTAGE,
	MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION,
	MISSION_REPAIR,
	MISSION_RESCUE,
	MISSION_MISSILE,

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

/* `DEFINES.H:2118-2131`, verbatim. */
typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,
	DIR_SW_X2=(5<<5)-16,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=254
} DirType;

/* `DEFINES.H:655-670`, verbatim. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `DEFINES.H:1987-1996`, verbatim. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:1534-1571`, verbatim. */
typedef enum DoType : char {
	DO_NOTHING=-1,
	DO_STAND_READY=0,
	DO_STAND_GUARD,
	DO_PRONE,
	DO_WALK,
	DO_FIRE_WEAPON,
	DO_LIE_DOWN,
	DO_CRAWL,
	DO_GET_UP,
	DO_FIRE_PRONE,
	DO_IDLE1,
	DO_IDLE2,
	DO_ON_GUARD,
	DO_FIGHT_READY,
	DO_PUNCH,
	DO_KICK,
	DO_PUNCH_HIT1,
	DO_PUNCH_HIT2,
	DO_PUNCH_DEATH,
	DO_KICK_HIT1,
	DO_KICK_HIT2,
	DO_KICK_DEATH,
	DO_READY_WEAPON,
	DO_GUN_DEATH,
	DO_EXPLOSION_DEATH,
	DO_EXPLOSION2_DEATH,
	DO_GRENADE_DEATH,
	DO_FIRE_DEATH,
	DO_GESTURE1,
	DO_SALUTE1,
	DO_GESTURE2,
	DO_SALUTE2,
	DO_PULL_GUN,
	DO_PLEAD,
	DO_PLEAD_DEATH,

	DO_COUNT,
	DO_FIRST=0
} DoType;

/* `DEFINES.H:1586-1591`, verbatim. */
typedef struct {
	int				Frame;
	unsigned char	Count;
	unsigned char	Jump;
} DoInfoStruct;

/* `DEFINES.H:674-683`. */
#define HOUSEF_GOOD		(1<<HOUSE_GOOD)
#define HOUSEF_BAD		(1<<HOUSE_BAD)
#define HOUSEF_NEUTRAL	(1<<HOUSE_NEUTRAL)
#define HOUSEF_JP		(1<<HOUSE_JP)
#define HOUSEF_MULTI1	(1<<HOUSE_MULTI1)
#define HOUSEF_MULTI2	(1<<HOUSE_MULTI2)
#define HOUSEF_MULTI3	(1<<HOUSE_MULTI3)
#define HOUSEF_MULTI4	(1<<HOUSE_MULTI4)
#define HOUSEF_MULTI5	(1<<HOUSE_MULTI5)
#define HOUSEF_MULTI6	(1<<HOUSE_MULTI6)

/* `DEFINES.H:895,898`. */
#define STRUCTF_NONE 0L
#define STRUCTF_EYE (1L << STRUCT_EYE)

/* `CONQUER.H:49-51`, `:101-106`, `:117`, `:234-243`, `:599`, `:643`,
** `:655`, `:672`. */
#define TXT_E1 101
#define TXT_E2 102
#define TXT_E3 103
#define TXT_E4 104
#define TXT_E5 105
#define TXT_E7 599
#define TXT_RAMBO 106
#define TXT_C1 218
#define TXT_C2 219
#define TXT_C3 220
#define TXT_C4 221
#define TXT_C5 222
#define TXT_C6 223
#define TXT_C7 224
#define TXT_C8 225
#define TXT_C9 226
#define TXT_C10 643
#define TXT_MOEBIUS 227
#define TXT_DELPHI 655
#define TXT_CHAN 672
#define TXT_CIVILIAN 35

/* `INLINE.H:449-459`: the shipped `Cell_Coord` composition (see `sdata`). */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)cell & 0x7F;
	unsigned int y = ((unsigned int)cell >> 7) & 0x7F;
	return (((y << 8) | 0x80) << 16) | ((x << 8) | 0x80);
}

/* `DEFINES.H:2963-2968` / `CONST.CPP:649-653`. */
typedef struct {
	char		Name[16];
	char		Root[10];
	char		Suffix[4];
} TheaterDataType;

extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

/* `TYPE.H:50-92`'s weapon record, narrowed to the three fields
** `TechnoTypeClass` reads. */
class WeaponTypeClass
{
	public:
		unsigned char Attack;
		unsigned char ROF;
		int Range;
};

/* `EXTERNS.H:345`; the shipped definitions are `CONST.CPP:73-102`. */
extern WeaponTypeClass const Weapons[WEAPON_COUNT];

/* The reached bases of the object model. */
class ObjectClass
{
	public:
		ObjectClass(void) {}
};

/* `INFANTRY.H`'s object, de-virtualised to the calls this unit makes. */
class InfantryClass : public ObjectClass
{
	public:
		InfantryType Type;
		HousesType House;

		InfantryClass(InfantryType type, HousesType house);
		bool Unlimbo(COORDINATE pos, DirType dir);
};

/* `TYPE.H:112-179`'s `HouseTypeClass`, narrowed to the one field
** `Create_One_Of` reads. */
class HouseTypeClass
{
	public:
		HousesType House;
};

/* `HOUSE.H`'s `HouseClass`, narrowed to the `Class` pointer and the one
** availability call `Who_Can_Build_Me` makes. */
class HouseClass
{
	public:
		HouseTypeClass * Class;
		bool Can_Build(InfantryType type, StructType actlike) const {
			(void)type;
			(void)actlike;
			return false;
		}
};

/* `TYPE.H`'s building type, narrowed to the one field the availability test
** reads. */
class BuildingTypeClass
{
	public:
		RTTIType ToBuild;
};

/* `BUILDING.H:55`'s object, narrowed to the fields `Who_Can_Build_Me`
** reads. `Buildings.Count()` is 0, so the body never runs. */
class BuildingClass
{
	public:
		bool IsInLimbo;
		HouseClass * House;
		MissionType Mission;
		BuildingTypeClass * Class;
		StructType ActLike;
		bool IsLeader;

		bool In_Radio_Contact(void) const {return false;}
};

/* `HEAP.H`'s iterable heap, narrowed to `Count` and `Ptr`. */
class BuildingList
{
	public:
		int Count(void) const {return 0;}
		BuildingClass * Ptr(int) const {return 0;}
};

extern BuildingList Buildings;

/* `CELL.H:46`'s cell, narrowed to `Closest_Free_Spot` (declared reduction
** 2). */
class CellClass
{
	public:
		COORDINATE Closest_Free_Spot(COORDINATE coord, bool any=false) const {
			(void)any;
			return coord;
		}
};

/* `EXTERNS.H:125`'s `Map` (the shipped `MouseClass`), narrowed to the one
** subscript. */
class MapClass
{
	public:
		CellClass & operator[](CELL) const;
};

extern MapClass Map;

/* `EXTERNS.H:61` and `SPECIAL.H`'s `Special`, narrowed to the one flag
** `InfantryTypeClass::Full_Name` reads. */
extern bool Debug_Map;

class SpecialClass
{
	public:
		unsigned IsNamed:1;
};

extern SpecialClass Special;

/* `FUNCTION.H:386`: the shipped 320x200 branch (declared reduction 1). */
inline int Get_Resolution_Factor(void) {return 0;}

/* `CCFILE.H:49`'s file, narrowed to the unused local `One_Time` declares. */
class CCFileClass
{
	public:
		CCFileClass(void) {}
		~CCFileClass(void) {}
};

/* `MIXFILE.H:41`'s lookup, flattened to the deterministic name token. */
class MixFileClass
{
	public:
		static void const * Retrieve(char const * filename) {
			unsigned int hash = 2166136261U;
			while (*filename) {
				hash ^= (unsigned char)*filename;
				hash *= 16777619U;
				filename++;
			}
			return (void const *)(size_t)(hash | 1U);
		};
};

/* The CRT's `_makepath` for the shipped call sites (drive and directory
** NULL): join the name and extension into the caller's buffer. */
inline void _makepath(char * path, char const *, char const *,
		char const * name, char const * ext)
{
	path[0] = '\0';
	strncat(path, name, _MAX_PATH - 1);
	if (ext && ext[0]) {
		strncat(path, ext, _MAX_PATH - strlen(path) - 1);
	}
}

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

/* The recorder state the harness reads (`idatastub.cpp`). */
extern int IdataCreateCalls;
extern int IdataCreateType[32];
extern int IdataCreateHouse[32];
extern int IdataUnlimboCalls;
extern int IdataUnlimboType[32];
extern unsigned int IdataUnlimboCoord[32];
extern int IdataUnlimboDir[32];
extern int IdataDeleteCalls;

#endif
