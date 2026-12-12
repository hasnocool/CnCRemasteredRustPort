#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `TIBERIANDAWN/BDATA.CPP` needs from the object model.
//
// Measured with `tools/measure_units.py --defines shipped
// TIBERIANDAWN/BDATA.CPP`: 4156 own live lines and the `*Class` set
// `['AircraftTypeClass', 'BuildingClass', 'BuildingTypeClass', 'HouseClass',
// 'MixFileClass', 'ObjectClass', 'SmudgeTypeClass', 'TechnoTypeClass',
// 'UnitTypeClass']`. `BuildingTypeClass` is the module. The other names are
// reached collaborators, flattened here to the surface the unit reads or
// calls:
//
//   * `AbstractTypeClass` (`TYPE.H:232-270`), `ObjectTypeClass`
//     (`TYPE.H:272-365`) and `TechnoTypeClass` (`TYPE.H:395-620`) are its base
//     classes; their shipped bodies are in `bdata.h` (`ABSTRACT.CPP:96-101`,
//     `OBJECT.CPP:113-139`, `TECHNO.CPP:149-230`).
//   * `StructType`, `BSizeType`, `BStateType`, `RTTIType`, `DirType`,
//     `MPHType`, `WeaponType`, `ArmorType`, `HousesType`, `TheaterType`,
//     `SmudgeType`, `AircraftType`, `UnitType`, `MissionType`, verbatim.
//   * `MixFileClass::Retrieve`: asset I/O, flattened to a deterministic name
//     token (FNV-1a, forced odd) that both halves compute.
//   * `UnitTypeClass::As_Reference` / `AircraftTypeClass::As_Reference`: the
//     two costs `Raw_Cost` subtracts, pinned to the shipped harvester (1400)
//     and Orca (1200) rows.
//   * `SmudgeTypeClass::As_Reference` / `Occupy_List`: the bib the placement
//     list copies, pinned to a one-cell list.
//   * `BuildingClass` / `HouseClass` / `Buildings`: the object the creation
//     routines allocate and the heap `Who_Can_Build_Me` scans; the shipped
//     constructors are `BUILDING.CPP`, not this unit, so the stub records the
//     arguments.
//   * `Map` / `CellClass`, `Special`, `Scenario`, `Debug_Map`,
//     `Get_Resolution_Factor`, `Get_Build_Frame_Count`, `Cell_Coord`,
//     `Bound`, `Fixed_To_Cardinal`, `_makepath`, `sprintf`, `stricmp`.
//   * `Theaters` / `LastTheater`: the shipped theater suffix table.
#ifndef BDataSTUB_H
#define BDataSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `DEFINES.H:269-279`: the Tiberian Dawn map is 64 by 64 cells. */
#define MAP_CELL_W 64
#define MAP_CELL_H 64
#define REFRESH_EOL 32767

/* `DISPLAY.H:42-43`. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24

/* `DEFINES.H:323`, `:2146`. */
#define OBELISK_ANIMATION_RATE 15
#define TICKS_PER_SECOND 15

/* `DEFINES.H:543,557`. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* The shipped min/max macros, as the game's `<stdlib.h>` provides them. */
#ifndef max
#define max(a,b) (((a) > (b)) ? (a) : (b))
#endif
#ifndef min
#define min(a,b) (((a) < (b)) ? (a) : (b))
#endif
#ifndef MAX
#define MAX(a,b) (((a) > (b)) ? (a) : (b))
#endif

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

typedef enum BStateType : char {
	BSTATE_NONE=-1,
	BSTATE_CONSTRUCTION,		// Construction animation.
	BSTATE_IDLE,				// Idle animation.
	BSTATE_ACTIVE,				// Animation when building is "doing its thing".
	BSTATE_FULL,				// Special alternate active state.
	BSTATE_AUX1,				// Auxiliary animation.
	BSTATE_AUX2,				// Auxiliary animation.

	BSTATE_COUNT
} BStateType;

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

typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_GOOD,					// Global Defense Initiative
	HOUSE_BAD,					// Brotherhood of Nod
	HOUSE_NEUTRAL,				// Civilians
	HOUSE_JP,					// Disaster Containment Team
	HOUSE_MULTI1,				// Multi-Player house #1
	HOUSE_MULTI2,				// Multi-Player house #2
	HOUSE_MULTI3,				// Multi-Player house #3
	HOUSE_MULTI4,				// Multi-Player house #4
	HOUSE_MULTI5,				// Multi-Player house #5
	HOUSE_MULTI6,				// Multi-Player house #6

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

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
	STRUCT_MISSION,

	/*
	**	All buildings that are never used as a prerequisite
	**	for construction, follow this point. Typically, this is
	**	limited to civilian structures.
	*/
	STRUCT_V01,
	STRUCT_V02,
	STRUCT_V03,
	STRUCT_V04,
	STRUCT_V05,
	STRUCT_V06,
	STRUCT_V07,
	STRUCT_V08,
	STRUCT_V09,
	STRUCT_V10,
	STRUCT_V11,
	STRUCT_V12,
	STRUCT_V13,
	STRUCT_V14,
	STRUCT_V15,
	STRUCT_V16,
	STRUCT_V17,
	STRUCT_V18,
	STRUCT_PUMP,
	STRUCT_V20,
	STRUCT_V21,
	STRUCT_V22,
	STRUCT_V23,
	STRUCT_V24,
	STRUCT_V25,
	STRUCT_V26,
	STRUCT_V27,
	STRUCT_V28,
	STRUCT_V29,
	STRUCT_V30,
	STRUCT_V31,
	STRUCT_V32,
	STRUCT_V33,
	STRUCT_V34,
	STRUCT_V35,
	STRUCT_V36,
	STRUCT_V37,
#ifdef OBSOLETE
	STRUCT_ROAD,
#endif
	STRUCT_SANDBAG_WALL,
	STRUCT_CYCLONE_WALL,
	STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL,
	STRUCT_WOOD_WALL,

	STRUCT_COUNT,
	STRUCT_FIRST=0
} StructType;

typedef enum UnitType : char{
	UNIT_NONE=-1,
	UNIT_HTANK,					// Heavy tank (Mammoth).
	UNIT_MTANK,					// Medium tank (M1).
	UNIT_LTANK,					// Light tank ('Bradly').
	UNIT_STANK,					// Stealth tank (Romulan).
	UNIT_FTANK,					// Flame thrower tank.
	UNIT_VICE,					// Visceroid
	UNIT_APC,					// APC.
	UNIT_MLRS,					// MLRS rocket launcher.
	UNIT_JEEP,					// 4x4 jeep replacement.
	UNIT_BUGGY,					// Rat patrol dune buggy type.
	UNIT_HARVESTER,			// Resource gathering vehicle.
	UNIT_ARTY,					// Artillery unit.
	UNIT_MSAM,					// Anti-Aircraft vehicle.
	UNIT_HOVER,					// Hovercraft.
	UNIT_MHQ,					// Mobile Head Quarters.
	UNIT_GUNBOAT,				// Gunboat
	UNIT_MCV,					// Mobile construction vehicle.
	UNIT_BIKE,					// Nod recon motor-bike.
	UNIT_TRIC,					// Triceratops
	UNIT_TREX,					//	Tyranosaurus Rex
	UNIT_RAPT,					//	Velociraptor
	UNIT_STEG,					//	Stegasaurus

#ifdef PETROGLYPH_EXAMPLE_MOD
	UNIT_NUKE_TANK,			// Mammoth with a nuke
#endif

	UNIT_COUNT,
	UNIT_FIRST=0
} UnitType;

typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT,			// Transport helicopter.
	AIRCRAFT_A10,					// Ground attack plane.
	AIRCRAFT_HELICOPTER,			// Apache gunship.
	AIRCRAFT_CARGO,				// Cargo plane.
	AIRCRAFT_ORCA,					// Nod attack helicopter.

	AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1,
	AIRCRAFT_FIRST=0
} AircraftType;

typedef enum SmudgeType : char {
	SMUDGE_NONE=-1,
	SMUDGE_CRATER1,
	SMUDGE_CRATER2,
	SMUDGE_CRATER3,
	SMUDGE_CRATER4,
	SMUDGE_CRATER5,
	SMUDGE_CRATER6,
	SMUDGE_SCORCH1,
	SMUDGE_SCORCH2,
	SMUDGE_SCORCH3,
	SMUDGE_SCORCH4,
	SMUDGE_SCORCH5,
	SMUDGE_SCORCH6,
	SMUDGE_BIB1,
	SMUDGE_BIB2,
	SMUDGE_BIB3,

	SMUDGE_COUNT,
	SMUDGE_FIRST=0
} SmudgeType;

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

#ifdef PETROGLYPH_EXAMPLE_MOD
	WEAPON_NUKE_LOB,
#endif PETROGLYPH_EXAMPLE_MOD

	WEAPON_COUNT
} WeaponType;

typedef enum ArmorType : unsigned char {
	ARMOR_NONE,			// Vulnerable to SA and HE.
	ARMOR_WOOD,			// Vulnerable to HE and Fire.
	ARMOR_ALUMINUM,	// Vulnerable to AP and SA.
	ARMOR_STEEL,		// Vulnerable to AP.
	ARMOR_CONCRETE,	// Vulnerable to HE and AP.

	ARMOR_COUNT
} ArmorType;

typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

typedef enum BSizeType : char {
	BSIZE_NONE=-1,
	BSIZE_11=0,
	BSIZE_21,
	BSIZE_12,
	BSIZE_22,
	BSIZE_23,
	BSIZE_32,
	BSIZE_33,
	BSIZE_42,
	BSIZE_55,

	BSIZE_COUNT
} BSizeType;

typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,		// Direction of harvester while unloading.
	DIR_SW_X2=(5<<5)-16,		// Direction of harvester while unloading.
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=254
} DirType;

typedef enum MissionType : char {
	MISSION_NONE=-1,

	MISSION_SLEEP,				// Do nothing whatsoever.
	MISSION_ATTACK,			// Attack nearest enemy.
	MISSION_MOVE,				// Guard location or unit.
	MISSION_RETREAT,			// Return home for R & R.
	MISSION_GUARD,				// Stay still.
	MISSION_STICKY,			// Stay still -- never recruit.
	MISSION_ENTER,				// Move into object cooperatively.
	MISSION_CAPTURE,			//	Move into in order to capture.
	MISSION_HARVEST,			// Hunt for and collect nearby Tiberium.
	MISSION_GUARD_AREA,		// Active guard of area.
	MISSION_RETURN,			// Head back to refinery.
	MISSION_STOP,				// Sit still.
	MISSION_AMBUSH,			// Wait until discovered.
	MISSION_HUNT,				// Active search and destroy.
	MISSION_TIMED_HUNT,		// Wait a while, then go into HUNT (multiplayer AI)
	MISSION_UNLOAD,			// Search for and deliver cargo.
	MISSION_SABOTAGE,			//	Move into in order to destroy.
	MISSION_CONSTRUCTION,	// Building buildup operation.
	MISSION_DECONSTRUCTION,	// Building builddown operation.
	MISSION_REPAIR,			// Repair process mission.
	MISSION_RESCUE,
	MISSION_MISSILE,

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

typedef enum LandType : unsigned char {
	LAND_CLEAR,		// "Clear" terrain.
	LAND_ROAD,		// Road terrain.
	LAND_WATER,		// Water.
	LAND_ROCK,		// Impassable rock.
	LAND_WALL,		// Wall (blocks movement).
	LAND_TIBERIUM,	// Tiberium field.
	LAND_BEACH,		//	Beach terrain.

	LAND_COUNT
} LandType;


/* `CONQUER.H`, the text ids the table passes. */
#define TXT_ADVANCED_POWER           160
#define TXT_AGUARD_TOWER             172
#define TXT_AIRSTRIP                 114
#define TXT_BARBWIRE_WALL            169
#define TXT_BARRACKS                 162
#define TXT_BIO_LAB                  174
#define TXT_BRICK_WALL               168
#define TXT_CIV1                     118
#define TXT_CIV10                    127
#define TXT_CIV11                    128
#define TXT_CIV12                    129
#define TXT_CIV13                    130
#define TXT_CIV14                    131
#define TXT_CIV15                    132
#define TXT_CIV16                    133
#define TXT_CIV17                    134
#define TXT_CIV18                    135
#define TXT_CIV2                     119
#define TXT_CIV20                    136
#define TXT_CIV21                    137
#define TXT_CIV22                    138
#define TXT_CIV23                    139
#define TXT_CIV24                    140
#define TXT_CIV25                    141
#define TXT_CIV26                    142
#define TXT_CIV27                    143
#define TXT_CIV28                    144
#define TXT_CIV29                    145
#define TXT_CIV3                     120
#define TXT_CIV30                    146
#define TXT_CIV31                    147
#define TXT_CIV32                    148
#define TXT_CIV33                    149
#define TXT_CIV34                    150
#define TXT_CIV35                    151
#define TXT_CIV36                    152
#define TXT_CIV37                    153
#define TXT_CIV4                     121
#define TXT_CIV5                     122
#define TXT_CIV6                     123
#define TXT_CIV7                     124
#define TXT_CIV8                     125
#define TXT_CIV9                     126
#define TXT_CIVILIAN_BUILDING        649
#define TXT_CIVMISS                  154
#define TXT_COMMAND                  112
#define TXT_CONST_YARD               116
#define TXT_CYCLONE_WALL             167
#define TXT_EYE                      91
#define TXT_FIX_IT                   177
#define TXT_GUARD_TOWER              111
#define TXT_HAND                     175
#define TXT_HELIPAD                  113
#define TXT_HOSPITAL                 161
#define TXT_OBELISK                  173
#define TXT_POWER                    159
#define TXT_PRISON                   698
#define TXT_PUMP                     164
#define TXT_REFINERY                 117
#define TXT_ROAD                     47
#define TXT_SAM                      90
#define TXT_SANDBAG_WALL             166
#define TXT_STORAGE                  115
#define TXT_TANKER                   165
#define TXT_TEMPLE                   176
#define TXT_TURRET                   155
#define TXT_WEAPON_FACTORY           171
#define TXT_WOOD_WALL                170



/* `DISPLAY.H:44-47`. */
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H

/* `FUNCTION.H:738`. */
#define XYP_COORD(x,y) (cnc_ulong)(((x)*ICON_LEPTON_W)/CELL_PIXEL_W + ((((y)*ICON_LEPTON_H)/CELL_PIXEL_H)<<16))

/* `DEFINES.H:2006-2009`. */
typedef struct {
	char		Name[16];
	char		Root[10];
	char		Suffix[4];
} TheaterDataType;

/* `DEFINES.H:895-921`, the shipped prerequisite bit masks. */
#define STRUCTF_NONE 0L
#define STRUCTF_ADVANCED_POWER (1L << STRUCT_ADVANCED_POWER)
#define STRUCTF_REPAIR (1L << STRUCT_REPAIR)
#define STRUCTF_EYE (1L << STRUCT_EYE)
#define STRUCTF_TEMPLE (1L << STRUCT_TEMPLE)
#define STRUCTF_HAND (1L << STRUCT_HAND)
#define STRUCTF_BIO_LAB (1L << STRUCT_BIO_LAB)
#define STRUCTF_OBELISK (1L << STRUCT_OBELISK)
#define STRUCTF_ATOWER (1L << STRUCT_ATOWER)
#define STRUCTF_WEAP (1L << STRUCT_WEAP)
#define STRUCTF_GTOWER (1L << STRUCT_GTOWER)
#define STRUCTF_RADAR (1L << STRUCT_RADAR)
#define STRUCTF_TURRET (1L << STRUCT_TURRET)
#define STRUCTF_CONST (1L << STRUCT_CONST)
#define STRUCTF_REFINERY (1L << STRUCT_REFINERY)
#define STRUCTF_STORAGE (1L << STRUCT_STORAGE)
#define STRUCTF_HELIPAD (1L << STRUCT_HELIPAD)
#define STRUCTF_SAM (1L << STRUCT_SAM)
#define STRUCTF_AIRSTRIP (1L << STRUCT_AIRSTRIP)
#define STRUCTF_POWER (1L << STRUCT_POWER)
#define STRUCTF_HOSPITAL (1L << STRUCT_HOSPITAL)
#define STRUCTF_BARRACKS (1L << STRUCT_BARRACKS)
#define STRUCTF_TANKER (1L << STRUCT_TANKER)
#define STRUCTF_MISSION (1L << STRUCT_MISSION)

/* `DEFINES.H:674-683`. */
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

/* `DEFINES.H:1987-2008`, verbatim. */
/* `EXTERNS.H`; `CONST.CPP:282-287` carries the shipped values. */
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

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

/* `FUNCTION.H:386`, `:541`, `:757`: asset/video queries and the coordinate
** helper. The shape frame count is asset data, reduced to zero. */
inline int Get_Resolution_Factor(void) { return(1); }
inline unsigned short Get_Build_Frame_Count(void const *) { return(0); }
inline COORDINATE Cell_Coord(CELL cell)
{
	return (COORDINATE)((((cell & 0x0FC0) << 2) | 0x80)
		| (((((cell & 0x003F) << 1) + 1) << 7) << 16));
}

/* `JSHELL.H:188`. */
inline int Bound(int original, int minval, int maxval)
{
	if (original < minval) return minval;
	if (original > maxval) return maxval;
	return original;
}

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

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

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

/* `TYPE.H:50-92`, narrowed to the three fields `TechnoTypeClass` reads. The
** shipped constructor's `Weapons` risk arithmetic belongs to `TECHNO.CPP`;
** it is reduced to `Risk = 0` (declared reduction). */
class WeaponTypeClass
{
	public:
		unsigned char Attack;
		unsigned char ROF;
		int Range;
};

/* `TYPE.H:858-1070`'s `UnitTypeClass`, narrowed to the `Cost` field and the
** static `As_Reference` `Raw_Cost` reads. */
class UnitTypeClass
{
	public:
		int Cost;
		static UnitTypeClass const & As_Reference(UnitType type);
};

/* `TYPE.H:1724-1950`'s `AircraftTypeClass`, narrowed the same way. */
class AircraftTypeClass
{
	public:
		int Cost;
		static AircraftTypeClass const & As_Reference(AircraftType type);
};

/* `TYPE.H:1952-2005`'s `SmudgeTypeClass`, narrowed to the bib surface
** `Occupy_List` reads. */
class SmudgeTypeClass
{
	public:
		static SmudgeTypeClass const & As_Reference(SmudgeType type);
		short const * Occupy_List(void) const;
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
		bool Can_Build(StructType building, HousesType house) const;
};

extern HouseClass BdataHouse;
extern HouseTypeClass BdataHouseType;

/* `OBJECT.H`'s concrete object base; the unit returns the created building as
** this base pointer. */
class ObjectClass
{
	public:
		ObjectClass(void) {}
		~ObjectClass(void) {}
};

/* `BUILDING.H`'s object, de-virtualised to the fields and calls
** `Who_Can_Build_Me` reads and the two creation routines make. */
class BuildingClass : public ObjectClass
{
	public:
		unsigned IsInLimbo:1;
		unsigned IsLeader:1;
		unsigned Radio:1;

		HousesType ActLike;
		MissionType Mission;
		HouseClass * House;
		BuildingTypeClass const * Class;

		BuildingClass(void);
		BuildingClass(StructType type, HousesType house);

		bool Unlimbo(COORDINATE pos, DirType dir);
		bool In_Radio_Contact(void) const { return(Radio != 0); };
};

/* The `Buildings` heap, narrowed to `Count` and `Ptr`. */
enum { BUILDINGS_CAPACITY = 16 };

class BuildingHeap
{
	public:
		BuildingHeap(void) : ActiveCount(0) {};

		int Count(void) const { return(ActiveCount); }
		BuildingClass * Ptr(int index) const {
			return((BuildingClass *)&Storage[index]);
		}
		BuildingClass * Add(void);
		void Clear(void) { ActiveCount = 0; }

	private:
		BuildingClass Storage[BUILDINGS_CAPACITY];
		int ActiveCount;
};

extern BuildingHeap Buildings;

/* `SPECIAL.H`'s `SpecialClass`, narrowed to the three flags the unit reads. */
class SpecialClass
{
	public:
		int IsRoad;
		int IsSeparate;
		int IsNamed;
};

extern SpecialClass Special;

/* `SCENARIO.H` / `EXTERNS.H`: the two globals `Full_Name` reads. */
extern int Scenario;
extern bool Debug_Map;

/* `CELL.H` / `MAP.H`, narrowed to the legality query `Legal_Placement`
** makes. The stub reports every cell clear. */
class CellClass
{
	public:
		bool Is_Generally_Clear(void) const { return(true); };
};

class MapClass
{
	public:
		bool In_Radar(CELL) const { return(true); };
		CellClass & operator[](CELL) const;
};

extern MapClass Map;

/* The recorder state the harness reads (`bdatastub.cpp`). */
extern int BdataCreateCalls;
extern int BdataCreateType[32];
extern int BdataCreateHouse[32];
extern int BdataUnlimboCalls;
extern int BdataUnlimboType[32];
extern unsigned int BdataUnlimboCoord[32];
extern int BdataUnlimboDir[32];

#endif
