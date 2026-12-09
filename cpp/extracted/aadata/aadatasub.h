// The closure `REDALERT/AADATA.CPP` needs from the object model.
//
// AADATA.CPP includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: 288 own live lines and the class set
// `['AircraftClass', 'AircraftTypeClass', 'HouseClass', 'ObjectClass',
// 'TechnoTypeClass']`. `AircraftTypeClass` is the module; `TechnoTypeClass`
// and `ObjectTypeClass`/`AbstractTypeClass` are its bases; `AircraftClass`
// is what `Create_One_Of` constructs and `HouseClass` the owner it reads.
//
// The chain is de-virtualised here the way `adatastub.h` does for the
// animation table:
//
//   * `AbstractTypeClass` (`TYPE.H:50-110`) and `ObjectTypeClass`
//     (`TYPE.H:180-267`) -- the flattened bases, with the shipped constructor
//     bodies (`ABSTRACT.CPP:131-138` over `OBJECT.CPP:2173-2204`) in
//     `aadata.h`.
//   * `TechnoTypeClass` (`TYPE.H:318-560`) -- the shipped declaration, with
//     the constructor body from `TECHNO.CPP:6332-6400`.
//   * `AircraftTypeClass` (`TYPE.H:1263-1340`) -- the shipped declaration,
//     apart from the dropped virtuals and the `NoInitClass` copy constructor
//     this unit never reaches.
//   * `TFixedIHeapClass<AircraftTypeClass>` (`HEAP.H:171-193`) -- the bounded
//     heap `Init_Heap` copies the static records onto; `INIT.CPP:253` sizes it
//     with `Set_Heap(AIRCRAFT_COUNT)`.
//   * `AircraftType` (`DEFINES.H:1709-1723`), `MissionType` (`:1010-1036`),
//     `StructType` (`:1370-1477`, the `FIXIT_ANTS` pair absent), `RemapType`
//     (`:1250-1255`), `MZoneType` (`:678-688`), `MPHType` (`:1150-1165`),
//     `SpeedType` (`:3135-3148`), `ArmorType` (`:2758-2767`), `RTTIType`
//     (`:421-456`), `HousesType` (`:1171-1195`).
//   * `MFCD::Retrieve` (`EXTERNS.H:62`, `MIXFILE.H:56`) -- asset I/O,
//     flattened to a deterministic name token (FNV-1a, forced odd).
//   * `_makepath` / `_MAX_FNAME` / `_MAX_EXT` / `_MAX_PATH` -- the MSVC CRT
//     path helper; `REFRESH_EOL` (`DEFINES.H:518`) and `MAP_CELL_W`
//     (`:514`) are the two lists `Occupy_List`/`Overlap_List` return.
//   * `HouseClass`/`HouseTypeClass` (`HOUSE.H`) -- narrowed to the
//     `Class->House` read `Create_One_Of` performs.
//   * `AircraftClass` (`AIRCRAFT.H`) -- narrowed to the two-argument
//     constructor `Create_One_Of` calls; the construction is recorded.
#ifndef AADATASTUB_H
#define AADATASTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `DEFINES.H:514,518`. */
#define MAP_CELL_W 128
#define REFRESH_EOL 32767

/* `WWSTD.H`'s empty initialiser tag (`TYPE.H` uses it). */
class NoInitClass {
};

/* `DEFINES.H:421-456`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_CELL,
	RTTI_FACTORY,
	RTTI_HOUSE,
	RTTI_HOUSETYPE,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_SPECIAL,
	RTTI_TEAM,
	RTTI_TEAMTYPE,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAIN,
	RTTI_TERRAINTYPE,
	RTTI_TRIGGER,
	RTTI_TRIGGERTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_VESSEL,
	RTTI_VESSELTYPE,

	RTTI_COUNT
} RTTIType;

/* `DEFINES.H:2758-2767`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

/* `DEFINES.H:1709-1723`, verbatim. */
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT,
	AIRCRAFT_BADGER,
	AIRCRAFT_U2,
	AIRCRAFT_MIG,
	AIRCRAFT_YAK,
	AIRCRAFT_LONGBOW,
	AIRCRAFT_HIND,

	AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1,
	AIRCRAFT_FIRST=0
} AircraftType;

/* `DEFINES.H:1010-1036`, verbatim. */
typedef enum MissionType : char {
	MISSION_NONE=-1,

	MISSION_SLEEP,
	MISSION_ATTACK,
	MISSION_MOVE,
	MISSION_QMOVE,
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
	MISSION_UNLOAD,
	MISSION_SABOTAGE,
	MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION,
	MISSION_REPAIR,
	MISSION_RESCUE,
	MISSION_MISSILE,
	MISSION_HARMLESS,

	MISSION_COUNT,
	MISSION_FIRST=0
} MissionType;

/* `DEFINES.H:1370-1477`, verbatim with the `FIXIT_ANTS` entries absent. */
typedef enum StructType : char {
	STRUCT_NONE=-1,
	STRUCT_ADVANCED_TECH,
	STRUCT_IRON_CURTAIN,
	STRUCT_WEAP,
	STRUCT_CHRONOSPHERE,
	STRUCT_PILLBOX,
	STRUCT_CAMOPILLBOX,
	STRUCT_RADAR,
	STRUCT_GAP,
	STRUCT_TURRET,
	STRUCT_AAGUN,
	STRUCT_FLAME_TURRET,
	STRUCT_CONST,
	STRUCT_REFINERY,
	STRUCT_STORAGE,
	STRUCT_HELIPAD,
	STRUCT_SAM,
	STRUCT_AIRSTRIP,
	STRUCT_POWER,
	STRUCT_ADVANCED_POWER,
	STRUCT_SOVIET_TECH,
	STRUCT_HOSPITAL,
	STRUCT_BARRACKS,
	STRUCT_TENT,
	STRUCT_KENNEL,
	STRUCT_REPAIR,
	STRUCT_BIO_LAB,
	STRUCT_MISSION,
	STRUCT_SHIP_YARD,
	STRUCT_SUB_PEN,
	STRUCT_MSLO,
	STRUCT_FORWARD_COM,
	STRUCT_TESLA,
	STRUCT_FAKEWEAP,
	STRUCT_FAKECONST,
	STRUCT_FAKE_YARD,
	STRUCT_FAKE_PEN,
	STRUCT_FAKE_RADAR,
	STRUCT_SANDBAG_WALL,
	STRUCT_CYCLONE_WALL,
	STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL,
	STRUCT_WOOD_WALL,
	STRUCT_FENCE,
	STRUCT_AVMINE,
	STRUCT_APMINE,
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
	STRUCT_BARREL,
	STRUCT_BARREL3,

	STRUCT_COUNT,
	STRUCT_FIRST=0
} StructType;

#define	STRUCTF_NONE				0L

/* `DEFINES.H:1250-1255`, verbatim. */
typedef enum RemapType : unsigned char {
	REMAP_NONE,
	REMAP_NORMAL,
	REMAP_ALTERNATE
} RemapType;

/* `DEFINES.H:678-688`, verbatim. */
typedef enum MZoneType : unsigned char {
	MZONE_NORMAL,
	MZONE_CRUSHER,
	MZONE_DESTROYER,
	MZONE_WATER,

	MZONE_COUNT,
	MZONE_FIRST=0
} MZoneType;

/* `DEFINES.H:1150-1165`, verbatim. */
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

/* `DEFINES.H:3135-3148`, verbatim. */
typedef enum SpeedType : char {
	SPEED_NONE=-1,

	SPEED_FOOT,
	SPEED_TRACK,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_FLOAT,

	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

/* `DEFINES.H:1171-1195`, verbatim. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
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
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

/* `DEFINES.H:2946-2954`, verbatim. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:543,557`. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `CONQUER.H`'s aircraft name tokens. */
#define TXT_NONE 0
#define TXT_BADGER 400
#define TXT_U2 415
#define TXT_MIG 401
#define TXT_YAK 402
#define TXT_TRANS 69
#define TXT_HELI 76
#define TXT_ORCA 77

class Rect;

/* The CRT's case-insensitive compare (`From_Name`). */
inline int stricmp(char const * a, char const * b)
{
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return(ca - cb);
		a++;
		b++;
	}
	return(tolower((unsigned char)*a) - tolower((unsigned char)*b));
}

/* The differential recorder, defined in `aadatasub.cpp`. */
void CNC_Record_Aircraft(int type, int house);

/* The game object base `Create_One_Of` returns; no member is read. */
class ObjectClass {
};

/* `HOUSE.H`, narrowed to the `Class->House` read `Create_One_Of` performs. */
class HouseTypeClass {
	public:
		HousesType House;
};

class HouseClass {
	public:
		HouseTypeClass * Class;
};

/* `AIRCRAFT.H`, narrowed to the two-argument constructor `Create_One_Of`
** calls. The construction is recorded so the differential harness sees it. */
class AircraftClass : public ObjectClass {
	public:
		AircraftClass(AircraftType type, HousesType house);
};

inline AircraftClass::AircraftClass(AircraftType type, HousesType house)
{
	CNC_Record_Aircraft((int)type, (int)house);
}

/* `TYPE.H`'s weapon pointer, narrowed to the `IsCamera` bit `Max_Pips` reads. */
class WeaponTypeClass {
	public:
		unsigned IsCamera:1;
};

/* The CRT's `_makepath` for the two shipped call sites (drive and directory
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

/* `EXTERNS.H:62`'s `MFCD`, narrowed to the static lookup. The returned token
** is the FNV-1a hash of the filename, forced odd so it can never be null; it
** is not a real image and is never dereferenced. */
class MFCD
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

class AircraftTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<AircraftTypeClass>`, spelled
** non-template and narrowed to `Alloc`, `Free`, `Ptr` and `Count`. The
** shipped heap is sized `AIRCRAFT_COUNT` (`INIT.CPP:253`). */
enum {
	AIRCRAFT_HEAP_CAPACITY = 7,
	AIRCRAFT_HEAP_SLOT = 1024
};

union AircraftHeapStorage {
	unsigned char Bytes[AIRCRAFT_HEAP_CAPACITY * AIRCRAFT_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < AIRCRAFT_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `aadata.h` after `AircraftTypeClass` is complete. */
		AircraftTypeClass * Alloc(void);
		int Free(AircraftTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		AircraftTypeClass * Ptr(int index) const {return((AircraftTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		AircraftHeapStorage Storage;
		bool FreeFlag[AIRCRAFT_HEAP_CAPACITY];
		AircraftTypeClass * ActivePointers[AIRCRAFT_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H:226`. */
extern TFixedIHeapClass AircraftTypes;


#endif
