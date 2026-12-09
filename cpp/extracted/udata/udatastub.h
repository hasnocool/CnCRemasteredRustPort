// The closure `REDALERT/UDATA.CPP` needs from the object model.
//
// UDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// REDALERT/UDATA.CPP`: 645 own live lines (885 with the umbrella on) and the
// class set `['CCFileClass', 'CCINIClass', 'HouseClass', 'ObjectClass',
// 'TechnoTypeClass', 'UnitClass', 'UnitTypeClass']`. `UnitTypeClass` is the
// module; the other names are reached collaborators, flattened here to the
// surface the unit actually reads or calls:
//
//   * `AbstractTypeClass` (`TYPE.H:44-107`), `ObjectTypeClass`
//     (`TYPE.H:180-267`) and `TechnoTypeClass` (`TYPE.H:318-620`) are its base
//     classes; their shipped bodies are in `udata.h` (`ABSTRACT.CPP:131-138`,
//     `OBJECT.CPP:2173-2204`, `TECHNO.CPP:6332-6400`).
//   * `RTTIType` (`DEFINES.H:421-456`), `ArmorType` (`:2758-2767`),
//     `RemapType` (`:1250-1254`), `MZoneType` (`:678-686`), `SpeedType`
//     (`:3135-3146`), `MissionType` (`:1010-1039`), `DirType` (`:3085-3098`),
//     `AnimType` (`:2245-...`), `MPHType` (`:611-625`), `UnitType`
//     (`:1612-1650`) and `HousesType` (`:1171-1195`), verbatim.
//   * `TFixedIHeapClass<UnitTypeClass>` (`HEAP.H:171-193`): the surface the
//     unit reaches -- `Alloc`, `Free` and `Ptr`. `Init_Heap` copy-constructs
//     the fourteen shipped records onto it.
//   * `CCINIClass` (`CCINI.H:49`): `Read_INI` reaches `Get_Bool`
//     (`INI.CPP:1075-1097`), carried verbatim over the flat
//     section/entry/value table; the INI file parser is not this unit's body.
//   * `TechnoTypeClass::Read_INI` (`TECHNO.CPP:6733-6802`): the base call
//     `UnitTypeClass::Read_INI` makes. Its body belongs to `TECHNO.CPP`, so
//     the stub records the call and answers the harness-scripted boolean
//     (declared reduction 2), leaving this unit's own two `Get_Bool` reads and
//     `MZone` write fully translated.
//   * `UnitClass` (`UNIT.H`) and `ObjectClass`: the object the two creation
//     routines construct. The shipped constructor and limbo placement are
//     `UNIT.CPP`, not this unit, so the stub records the type, house,
//     coordinate and direction and answers true from `Unlimbo`.
//   * `HouseClass` / `HouseTypeClass` (`TYPE.H:112-179`, `HOUSE.H`):
//     `Create_One_Of` reads `house->Class->House`; only those two members are
//     carried.
//   * `MFCD::Retrieve` (`EXTERNS.H:62`): asset I/O, flattened to a
//     deterministic name token (FNV-1a, forced odd) that both halves compute.
//   * `Get_Build_Frame_Width` / `Get_Build_Frame_Height` (`FUNCTION.H:544`):
//     shape dimensions are asset data, reduced to zero (declared reduction 3).
//   * `Cell_Coord` (`INLINE.H:449-459`), `Random_Pick` (`INLINE.H:952-955`),
//     `Dir_To_32` / `Facing32` (`INLINE.H:691-694`, `CONST.CPP:537-545`),
//     `_makepath` / `_MAX_FNAME` / `_MAX_EXT` / `_MAX_PATH`, `sprintf`,
//     `stricmp` and `max`/`min`: the shipped helpers.
//
// Declared reductions (both halves compile this same file):
//
//   1. `Random_Pick(DirType, DirType)` answers the midpoint of its range
//      instead of `Scen.RandomNumber`, so the coordinate handed to `Unlimbo`
//      is deterministic and identical on both sides.
//   2. `TechnoTypeClass::Read_INI` records the call and answers the scripted
//      boolean; the shipped body is `TECHNO.CPP`, not this unit.
//   3. `Get_Build_Frame_Width`/`Height` answer zero: the shape dimensions are
//      asset data, so `MaxSize` is `max(0, 8) = 8` for every unit.
//   4. `UnitClass::Unlimbo` records its arguments and answers true; the
//      shipped limbo/map placement is `UNIT.CPP`, not this unit.
//   5. `MFCD::Retrieve` returns the FNV-1a name token, not an image.
#ifndef UDATASTUB_H
#define UDATASTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `DEFINES.H:514-518`: the Red Alert map is 128 by 128 cells. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define REFRESH_EOL 32767

/* `CONQUER.H`: the table's translated names. */
#define TXT_NONE 0
#define TXT_LTANK 63
#define TXT_MTANK 64
#define TXT_MTANK2 65
#define TXT_HTANK 66
#define TXT_JEEP 68
#define TXT_HARVESTER 70
#define TXT_ARTY 71
#define TXT_APC 78
#define TXT_MCV 125
#define TXT_MRJ 364
#define TXT_MGG 395
#define TXT_TRUCK 422
#define TXT_V2_LAUNCHER 426
#define TXT_MINE_LAYER 429
#define TXT_CHRONOTANK 541
#define TXT_TESLATANK 542
#define TXT_MAD 543
#define TXT_DEMOTRUCK 544
#define TXT_PHASETRANSPORT 545

/* `DEFINES.H:269-279`-style min/max macros, as the shipped `<stdlib.h>`
** provides them on the game's targets. */
#ifndef max
#define max(a,b) (((a) > (b)) ? (a) : (b))
#endif
#ifndef min
#define min(a,b) (((a) < (b)) ? (a) : (b))
#endif

/* `CCFILE.H`'s object: `One_Time` declares one but the shipped `NDEBUG`
** branch never uses it. */
class CCFileClass
{
	public:
		CCFileClass(void) {}
};

/* `DEFINES.H:543,557`. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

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

/* `DEFINES.H:1250-1254`, verbatim. */
typedef enum RemapType : unsigned char {
	REMAP_NONE,
	REMAP_NORMAL,
	REMAP_ALTERNATE
} RemapType;

/* `DEFINES.H:678-686`, verbatim. */
typedef enum MZoneType : unsigned char {
	MZONE_NORMAL,
	MZONE_CRUSHER,
	MZONE_DESTROYER,
	MZONE_WATER,

	MZONE_COUNT,
	MZONE_FIRST=0
} MZoneType;

/* `DEFINES.H:3135-3146`, verbatim. */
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

/* `DEFINES.H:1010-1039`, verbatim. */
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

/* `DEFINES.H:3085-3098`, verbatim. */
typedef enum DirType {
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
	DIR_MAX=255
} DirType;

/* `DEFINES.H:2245-...`, up to the one constant the table passes. */
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1,
	ANIM_FBALL_FADE,
	ANIM_FRAG1,
	ANIM_VEH_HIT1,
	ANIM_VEH_HIT2,
	ANIM_VEH_HIT3,
	ANIM_ART_EXP1
} AnimType;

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

/* `DEFINES.H:1612-1650`, verbatim with the `FIXIT_*` entries absent. */
typedef enum UnitType : char {
	UNIT_NONE=-1,

	UNIT_HTANK,
	UNIT_MTANK,
	UNIT_MTANK2,
	UNIT_LTANK,
	UNIT_APC,
	UNIT_MINELAYER,
	UNIT_JEEP,
	UNIT_HARVESTER,
	UNIT_ARTY,
	UNIT_MRJ,
	UNIT_MGG,
	UNIT_MCV,
	UNIT_V2_LAUNCHER,
	UNIT_TRUCK,

	UNIT_COUNT,
	UNIT_FIRST=0
} UnitType;

inline UnitType operator++(UnitType &n) { n = (UnitType)(((int)n)+1); return n; }
inline UnitType operator++(UnitType &n, int) { UnitType old = n; n = (UnitType)(((int)n)+1); return old; }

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

/* `DEFINES.H:899-925`: the one prerequisite bit the constructor writes. */
enum {
	STRUCTF_NONE = 0L
};

/* `TYPE.H:50-92`: the type `TechnoTypeClass` holds two pointers to; the unit
** never dereferences them (`Read_INI` is the recorder). */
class WeaponTypeClass;

/* `TYPE.H:112-179`'s `HouseTypeClass`, narrowed to the one field
** `Create_One_Of` reads. */
class HouseTypeClass
{
	public:
		HousesType House;
};

/* `HOUSE.H`'s `HouseClass`, narrowed to the `Class` pointer
** `Create_One_Of` follows. */
class HouseClass
{
	public:
		HouseTypeClass * Class;
};

/* `INLINE.H:449-459`: the shipped `Cell_Coord` composition. */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)cell & 0x7F;
	unsigned int y = ((unsigned int)cell >> 7) & 0x7F;
	return (((y << 8) | 0x80) << 16) | ((x << 8) | 0x80);
}

/* `INLINE.H:952-955`: reduced to the deterministic midpoint of the range
** (declared reduction 1). */
inline DirType Random_Pick(DirType a, DirType b)
{
	return (DirType)((((int)a) + ((int)b)) / 2);
}

/* `CONST.CPP:537-545`, verbatim. */
extern unsigned char const Facing32[256];

/* `INLINE.H:691-694`. */
inline int Dir_To_32(DirType facing)
{
	return Facing32[facing];
}

/* `FUNCTION.H:544`: the shape dimensions are asset data, reduced to zero
** (declared reduction 3). */
inline int Get_Build_Frame_Width(void const *)
{
	return(0);
}

inline int Get_Build_Frame_Height(void const *)
{
	return(0);
}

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

/* `EXTERNS.H:62`'s `MixFileClass<CCFileClass>`, narrowed to the static
** lookup; the token is the FNV-1a hash of the filename, forced odd. */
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

/* `CCINI.H:49`'s `CCINIClass`, flattened to the readers `Read_INI` reaches.
** The database is a flat section/entry/value table; the shipped `INIClass`
** file parser is not this unit's body. */
class CCINIClass
{
	public:
		enum {MAX_UNIT_INI_ENTRIES = 32};

		struct UnitIniEntry {
			char const * Section;
			char const * Name;
			char const * Value;
		};

		UnitIniEntry Entries[MAX_UNIT_INI_ENTRIES];
		int Count;

		CCINIClass(void) : Count(0) {}

		/* Harness setup: replaces a matching entry and appends otherwise. */
		bool Put_String(char const * section, char const * entry, char const * value) {
			for (int index = 0; index < Count; index++) {
				if (strcmp(Entries[index].Section, section) == 0
					&& strcmp(Entries[index].Name, entry) == 0) {
					Entries[index].Value = value;
					return true;
				}
			}
			if (Count >= MAX_UNIT_INI_ENTRIES) return false;
			Entries[Count].Section = section;
			Entries[Count].Name = entry;
			Entries[Count].Value = value;
			Count++;
			return true;
		}

		UnitIniEntry const * Find_Entry(char const * section, char const * entry) const {
			for (int index = 0; index < Count; index++) {
				if (strcmp(Entries[index].Section, section) == 0) {
					if (entry == NULL || strcmp(Entries[index].Name, entry) == 0) {
						return &Entries[index];
					}
				}
			}
			return NULL;
		}

		/* `INI.H:73`, body verbatim. */
		bool Is_Present(char const * section, char const * entry = 0) const {
			if (entry == 0) return(Find_Entry(section, 0) != 0);
			return(Find_Entry(section, entry) != 0);
		}

		/* `INI.CPP:1075-1097`, body verbatim. */
		bool Get_Bool(char const * section, char const * entry, bool defvalue=false) const {
			if (section == NULL || entry == NULL) return(defvalue);
			UnitIniEntry const * entryptr = Find_Entry(section, entry);
			if (entryptr && entryptr->Value != NULL) {
				switch (*entryptr->Value) {
					case 'Y': case 'y':
					case 'T': case 't':
					case '1':
						return(true);

					case 'N': case 'n':
					case 'F': case 'f':
					case '0':
						return(false);
				}
			}
			return(defvalue);
		}
};

/* `UNIT.H`'s transitory object, de-virtualised to the calls this unit makes.
** `udatastub.cpp` carries the recorder bodies. */
class ObjectClass
{
	public:
		ObjectClass(void) {}
};

class UnitClass : public ObjectClass
{
	public:
		UnitType Type;
		HousesType House;

		UnitClass(UnitType type, HousesType house);
		bool Unlimbo(COORDINATE pos, DirType dir);
};

class UnitTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<UnitTypeClass>`, spelled non-template
** and narrowed to `Alloc`, `Free` and `Ptr`. */
enum {
	UNIT_HEAP_CAPACITY = 32,
	UNIT_HEAP_SLOT = 1024
};

union UnitHeapStorage {
	unsigned char Bytes[UNIT_HEAP_CAPACITY * UNIT_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < UNIT_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `udata.h` after `UnitTypeClass` is complete. */
		UnitTypeClass * Alloc(void);
		int Free(UnitTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		UnitTypeClass * Ptr(int index) const {return((UnitTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		UnitHeapStorage Storage;
		bool FreeFlag[UNIT_HEAP_CAPACITY];
		UnitTypeClass * ActivePointers[UNIT_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H` (`UnitTypes`). */
extern TFixedIHeapClass UnitTypes;

/* The recorder state the harness reads (`udatastub.cpp`). */
extern int TechnoReadIniCalls;
extern bool TechnoReadIniAnswer;
extern int UdataCreateCalls;
extern int UdataCreateType[32];
extern int UdataCreateHouse[32];
extern int UdataUnlimboCalls;
extern int UdataUnlimboType[32];
extern unsigned int UdataUnlimboCoord[32];
extern int UdataUnlimboDir[32];

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

#endif
