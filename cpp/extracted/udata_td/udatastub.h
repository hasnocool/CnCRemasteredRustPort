#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `TIBERIANDAWN/UDATA.CPP` needs from the object model.
//
// UDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// TIBERIANDAWN/UDATA.CPP`: 1456 own live lines and the class set
// `['BuildingClass', 'CCFileClass', 'HouseClass', 'MixFileClass',
// 'ObjectClass', 'TechnoTypeClass', 'UnitClass', 'UnitTypeClass']`.
// `UnitTypeClass` is the module; the other names are reached collaborators,
// flattened here to the surface the unit actually reads or calls:
//
//   * `AbstractTypeClass` (`TYPE.H:232-270`), `ObjectTypeClass`
//     (`TYPE.H:272-365`) and `TechnoTypeClass` (`TYPE.H:395-620`) are its base
//     classes; their shipped bodies are in `udata.h` (`ABSTRACT.CPP:96-101`,
//     `OBJECT.CPP:113-139`, `TECHNO.CPP:149-230`).
//   * `RTTIType` (`DEFINES.H:193-219`), `MissionType` (`:485-517`), `MPHType`
//     (`:611-625`), `HousesType` (`:655-670`), `AnimType` (`:1414-1540`),
//     `WeaponType` (`:1806-1845`), `ArmorType` (`:1849-1858`), `TheaterType`
//     (`:1987-1996`), `DirType` (`:2118-2140`), `SpeedType` (`:2162-2176`),
//     `StructType` (`:899-925`) and `UnitType` (`:1009-1040`), verbatim.
//   * `WeaponTypeClass` (`TYPE.H:50-92`) and the shipped `Weapons` table
//     (`CONST.CPP:73-100`): the `TechnoTypeClass` constructor computes `Risk`
//     from `Attack`, `Range` and `ROF`, so only those three fields and their
//     shipped values are carried.
//   * `MixFileClass::Retrieve` (`MIXFILE.H:56`) and `MFCD`/asset I/O: flattened
//     to a deterministic name token (FNV-1a, forced odd).
//   * `TheaterType` / `TheaterDataType` / `Theaters` / `LastTheater`
//     (`DEFINES.H:1987-2008`, `CONST.CPP:282-287`, `EXTERNS.H:403`): the
//     suffixes `Init` appends.
//   * `UnitClass` (`UNIT.H`) and `ObjectClass`: the object the two creation
//     routines construct. The shipped constructor and limbo placement are
//     `UNIT.CPP`, not this unit, so the stub records the type, house,
//     coordinate and direction and answers true from `Unlimbo`.
//   * `HouseClass` / `HouseTypeClass` and `BuildingClass` / `BuildingTypeClass`:
//     `Who_Can_Build_Me` walks the `Buildings` heap and reads the house, the
//     factory type, the mission, the act-like house and the leader/limbo
//     flags; only those members are carried.
//   * `Get_Resolution_Factor` (`FUNCTION.H:386`), `Get_Build_Frame_Width` /
//     `Get_Build_Frame_Height` (`FUNCTION.H:544-545`): asset/video queries,
//     pinned to the high-resolution branch and a zero frame size.
//   * `Cell_Coord` (`FUNCTION.H:757`), `Random_Pick` (`FUNCTION.H:784-791`),
//     `Fixed_To_Cardinal` (`COORDA.ASM:111`), `_makepath`, `stricmp` and
//     `MAX`: the shipped helpers.
//
// Declared reductions (both halves compile this same file):
//
//   1. `MixFileClass::Retrieve` returns the FNV-1a name token, not an image.
//   2. `Get_Resolution_Factor` answers true, so `One_Time` takes the shipped
//      `ICNH` cameo branch and `Init` takes its theater branch.
//   3. `Get_Build_Frame_Width`/`Height` answer zero: the shape dimensions are
//      asset data, so `MaxSize` is `MAX(0, 8)`, except the shipped 26 for
//      `UNIT_MLRS` and `UNIT_MSAM`.
//   4. `Random_Pick(DirType, DirType)` answers the midpoint of its range
//      instead of `IRandom`, so the direction handed to `Unlimbo` is
//      deterministic and identical on both sides.
//   5. `UnitClass::Unlimbo` records its arguments and answers true; the
//      shipped limbo/map placement is `UNIT.CPP`, not this unit.
//   6. `HouseClass::Can_Build` answers true; the shipped legality table is
//      `HOUSE.CPP`, not this unit.
#ifndef UDATASTUB_TD_H
#define UDATASTUB_TD_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `DEFINES.H:269-279`: the Tiberian Dawn map is 64 by 64 cells, and the
** occupation list ends with `REFRESH_EOL`. */
#define MAP_CELL_W 64
#define MAP_CELL_H 64
#define REFRESH_EOL 32767

/* `DEFINES.H:?`: the shipped two-argument maximum. */
#define MAX(a,b) (((a) > (b)) ? (a) : (b))

/* `DEFINES.H:543,557`: the shipped `unsigned long` is four bytes on the
** game's 32-bit targets; it is pinned here so the coordinate union's two
** 16-bit halves are the shipped ones. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `WWSTD.H`'s word spelling, verbatim. */
#define MAKE_LONG(a,b) (((cnc_long)(a) << 16) | (cnc_long)((b)&0x0000FFFFL))

/* `FUNCTION.H:757`: the shipped cell-to-coordinate composition. */
inline COORDINATE Cell_Coord(CELL cell)
{
	return (COORDINATE) MAKE_LONG((((cell & 0x0FC0) << 2) | 0x80),
		(((((cell & 0x003F) << 1) + 1)) << 7));
}

/* `DEFINES.H:193-219`, verbatim. */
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

/* `DEFINES.H:485-517`, verbatim. */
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

/* `DEFINES.H:611-625`, verbatim. */
typedef enum MPHType: unsigned char {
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

#define HOUSEF_GOOD (1<<HOUSE_GOOD)
#define HOUSEF_BAD (1<<HOUSE_BAD)
#define HOUSEF_NEUTRAL (1<<HOUSE_NEUTRAL)
#define HOUSEF_JP (1<<HOUSE_JP)
#define HOUSEF_MULTI1 (1<<HOUSE_MULTI1)
#define HOUSEF_MULTI2 (1<<HOUSE_MULTI2)
#define HOUSEF_MULTI3 (1<<HOUSE_MULTI3)
#define HOUSEF_MULTI4 (1<<HOUSE_MULTI4)
#define HOUSEF_MULTI5 (1<<HOUSE_MULTI5)
#define HOUSEF_MULTI6 (1<<HOUSE_MULTI6)

/* `DEFINES.H:1414-1540`, verbatim; the `#ifdef NEVER` block is absent. */
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1=0,
	ANIM_GRENADE,
	ANIM_FRAG1,
	ANIM_FRAG2,
	ANIM_VEH_HIT1,
	ANIM_VEH_HIT2,
	ANIM_VEH_HIT3,
	ANIM_ART_EXP1,
	ANIM_NAPALM1,
	ANIM_NAPALM2,
	ANIM_NAPALM3,
	ANIM_SMOKE_PUFF,
	ANIM_PIFF,
	ANIM_PIFFPIFF,
	ANIM_FLAME_N,
	ANIM_FLAME_NE,
	ANIM_FLAME_E,
	ANIM_FLAME_SE,
	ANIM_FLAME_S,
	ANIM_FLAME_SW,
	ANIM_FLAME_W,
	ANIM_FLAME_NW,
	ANIM_CHEM_N,
	ANIM_CHEM_NE,
	ANIM_CHEM_E,
	ANIM_CHEM_SE,
	ANIM_CHEM_S,
	ANIM_CHEM_SW,
	ANIM_CHEM_W,
	ANIM_CHEM_NW,
	ANIM_FIRE_SMALL,
	ANIM_FIRE_MED,
	ANIM_FIRE_MED2,
	ANIM_FIRE_TINY,
	ANIM_MUZZLE_FLASH,
	ANIM_SMOKE_M,
	ANIM_BURN_SMALL,
	ANIM_BURN_MED,
	ANIM_BURN_BIG,
	ANIM_ON_FIRE_SMALL,
	ANIM_ON_FIRE_MED,
	ANIM_ON_FIRE_BIG,
	ANIM_SAM_N,
	ANIM_SAM_NE,
	ANIM_SAM_E,
	ANIM_SAM_SE,
	ANIM_SAM_S,
	ANIM_SAM_SW,
	ANIM_SAM_W,
	ANIM_SAM_NW,
	ANIM_GUN_N,
	ANIM_GUN_NE,
	ANIM_GUN_E,
	ANIM_GUN_SE,
	ANIM_GUN_S,
	ANIM_GUN_SW,
	ANIM_GUN_W,
	ANIM_GUN_NW,
	ANIM_LZ_SMOKE,
	ANIM_ION_CANNON,
	ANIM_ATOM_BLAST,
	ANIM_CRATE_DEVIATOR,
	ANIM_CRATE_DOLLAR,
	ANIM_CRATE_EARTH,
	ANIM_CRATE_EMPULSE,
	ANIM_CRATE_INVUN,
	ANIM_CRATE_MINE,
	ANIM_CRATE_RAPID,
	ANIM_CRATE_STEALTH,
	ANIM_CRATE_MISSILE,
	ANIM_ATOM_DOOR,
	ANIM_MOVE_FLASH,
	ANIM_OILFIELD_BURN,
	ANIM_TRIC_DIE,
	ANIM_TREX_DIE,
	ANIM_STEG_DIE,
	ANIM_RAPT_DIE,
	ANIM_CHEM_BALL,
	ANIM_FLAG,
	ANIM_BEACON,

	ANIM_FIRE_SMALL_VIRTUAL,
	ANIM_FIRE_MED_VIRTUAL,
	ANIM_FIRE_MED2_VIRTUAL,
	ANIM_FIRE_TINY_VIRTUAL,
	ANIM_BEACON_VIRTUAL,

	ANIM_COUNT,
	ANIM_FIRST=0
} AnimType;

/* `DEFINES.H:1806-1845`, verbatim. */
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

/* `DEFINES.H:1849-1858`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT
} ArmorType;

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

/* `DEFINES.H:2006-2008`. */
typedef struct TheaterDataType {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

/* `DEFINES.H:2118-2140`, verbatim. */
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

inline DirType operator + (DirType f1, DirType f2)
{
	return (DirType)(((int)f1 + (int)f2) & 0x00FF);
}

/* `DEFINES.H:2162-2176`, verbatim. */
typedef enum SpeedType : char {
	SPEED_NONE=-1,

	SPEED_FOOT=0,
	SPEED_TRACK,
	SPEED_HARVESTER,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_HOVER,
	SPEED_FLOAT,

	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

/* `DEFINES.H:899-925`, verbatim through `STRUCT_MISSION`. */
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

#define STRUCTF_NONE 0L
#define STRUCTF_REPAIR (1L << STRUCT_REPAIR)
#define STRUCTF_EYE (1L << STRUCT_EYE)
#define STRUCTF_TEMPLE (1L << STRUCT_TEMPLE)
#define STRUCTF_ATOWER (1L << STRUCT_ATOWER)
#define STRUCTF_RADAR (1L << STRUCT_RADAR)
#define STRUCTF_REFINERY (1L << STRUCT_REFINERY)
#define STRUCTF_BARRACKS (1L << STRUCT_BARRACKS)

/* `DEFINES.H:1009-1040`, verbatim; `PETROGLYPH_EXAMPLE_MOD` is absent. */
typedef enum UnitType : char {
	UNIT_NONE=-1,
	UNIT_HTANK,
	UNIT_MTANK,
	UNIT_LTANK,
	UNIT_STANK,
	UNIT_FTANK,
	UNIT_VICE,
	UNIT_APC,
	UNIT_MLRS,
	UNIT_JEEP,
	UNIT_BUGGY,
	UNIT_HARVESTER,
	UNIT_ARTY,
	UNIT_MSAM,
	UNIT_HOVER,
	UNIT_MHQ,
	UNIT_GUNBOAT,
	UNIT_MCV,
	UNIT_BIKE,
	UNIT_TRIC,
	UNIT_TREX,
	UNIT_RAPT,
	UNIT_STEG,

	UNIT_COUNT,
	UNIT_FIRST=0
} UnitType;

inline UnitType operator++(UnitType &n) { n = (UnitType)(((int)n)+1); return n; }
inline UnitType operator++(UnitType &n, int) { UnitType old = n; n = (UnitType)(((int)n)+1); return old; }

/* `CONQUER.H`, the text ids the table passes. */
#define TXT_FTANK 84
#define TXT_STANK 85
#define TXT_LTANK 86
#define TXT_MTANK 87
#define TXT_HTANK 88
#define TXT_DUNE_BUGGY 89
#define TXT_MLRS 92
#define TXT_MHQ 93
#define TXT_JEEP 94
#define TXT_HARVESTER 98
#define TXT_ARTY 99
#define TXT_MSAM 100
#define TXT_HOVER 107
#define TXT_APC 110
#define TXT_GUNBOAT 156
#define TXT_MCV 157
#define TXT_BIKE 158
#define TXT_TREX 234
#define TXT_TRIC 235
#define TXT_RAPT 236
#define TXT_STEG 237
#define TXT_VISCEROID 651

/* `TYPE.H:50-92`, narrowed to the three fields `TechnoTypeClass` reads. */
class WeaponTypeClass
{
	public:
		unsigned char Attack;
		unsigned char ROF;
		int Range;
};

/* `EXTERNS.H:345`; `CONST.CPP:73-100` carries the shipped values. */
extern WeaponTypeClass const Weapons[WEAPON_COUNT];

/* `MIXFILE.H:56`'s static `Retrieve`, flattened. The returned token is the
** FNV-1a hash of the filename, forced odd so it can never be null; it is not
** a real image and is never dereferenced. */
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

/* `CCFILE.H`'s object; `One_Time` only declares one and never opens it. */
class CCFileClass
{
	public:
		CCFileClass(void) {}
};

/* `EXTERNS.H:387`, `:403`; `CONST.CPP:282-287` carries the shipped values. */
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

/* `FUNCTION.H:386`, `:544-545`: asset/video queries, pinned as declared above. */
inline int Get_Resolution_Factor(void) { return(1); }
inline unsigned short Get_Build_Frame_Width(void const *) { return(0); }
inline unsigned short Get_Build_Frame_Height(void const *) { return(0); }

/* `COORDA.ASM:111`'s `Fixed_To_Cardinal`, statement for statement. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* `FUNCTION.H:784-791`, reduced to the deterministic midpoint of the range
** (declared reduction 4). */
inline DirType Random_Pick(DirType a, DirType b)
{
	return (DirType)((((int)a) + ((int)b)) / 2);
}

/* The reached base of `UnitClass`. The unit only returns or deletes the
** pointer it is handed. */
class ObjectClass
{
	public:
		ObjectClass(void) {}
};

/* `UNIT.H`'s object, de-virtualised to the calls this unit makes. */
class UnitClass : public ObjectClass
{
	public:
		UnitType Type;
		HousesType House;

		UnitClass(UnitType type, HousesType house);
		bool Unlimbo(COORDINATE pos, DirType dir);
};

/* `TYPE.H:112-179`'s `HouseTypeClass`, narrowed to the one field
** `Create_One_Of` reads. */
class HouseTypeClass
{
	public:
		HousesType House;
};

class BuildingTypeClass;

/* `HOUSE.H`'s `HouseClass`, narrowed to the `Class` pointer and the legality
** query `Who_Can_Build_Me` makes. */
class HouseClass
{
	public:
		HouseTypeClass * Class;
		bool Can_Build(UnitType unit, HousesType house) const;
};

/* `TYPE.H:632-700`'s `BuildingTypeClass`, narrowed to the factory type. */
class BuildingTypeClass
{
	public:
		RTTIType ToBuild;
};

/* `BUILDING.H`'s object, de-virtualised to the fields and calls
** `Who_Can_Build_Me` reads. */
class BuildingClass
{
	public:
		unsigned IsInLimbo:1;
		unsigned IsLeader:1;
		unsigned Radio:1;

		HousesType ActLike;
		MissionType Mission;
		HouseClass * House;
		BuildingTypeClass const * Class;

		BuildingClass(void) : IsInLimbo(0), IsLeader(0), Radio(0),
			ActLike(HOUSE_NONE), Mission(MISSION_NONE), House(0), Class(0) {};

		bool In_Radio_Contact(void) const { return(Radio != 0); };
};

/* The `Buildings` heap, narrowed to `Count` and `Ptr`. The harness and the
** probe populate it; `udatastub.cpp` carries the storage. */
enum { BUILDINGS_CAPACITY = 16 };

class BuildingHeap
{
	public:
		BuildingHeap(void) : ActiveCount(0) {};

		int Count(void) const { return(ActiveCount); }
		BuildingClass * Ptr(int index) const {
			return((BuildingClass *)&Storage[index]);
		}
		BuildingClass * Add(void) {
			if (ActiveCount < BUILDINGS_CAPACITY) {
				BuildingClass * building = (BuildingClass *)&Storage[ActiveCount];
				ActiveCount++;
				return(building);
			}
			return(0);
		}
		void Clear(void) { ActiveCount = 0; }

	private:
		BuildingClass Storage[BUILDINGS_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H` (`Buildings`). */
extern BuildingHeap Buildings;

/* The recorder state the harness reads (`udatastub.cpp`). */
extern int UdataCreateCalls;
extern int UdataCreateType[32];
extern int UdataCreateHouse[32];
extern int UdataUnlimboCalls;
extern int UdataUnlimboType[32];
extern unsigned int UdataUnlimboCoord[32];
extern int UdataUnlimboDir[32];
extern int UdataDeleteCalls;

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

/* The CRT's `_makepath` for the one shipped call site (drive and directory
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

#endif
