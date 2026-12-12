#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `REDALERT/IDATA.CPP` needs from the object model.
//
// IDATA.CPP includes `function.h` and `type.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines shipped
// REDALERT/IDATA.CPP`: 1046 own live lines and the class set
// `['CCFileClass', 'CCINIClass', 'HouseClass', 'InfantryClass',
// 'InfantryTypeClass', 'ObjectClass', 'TechnoTypeClass']`.
// `InfantryTypeClass` is the module; the other names are reached
// collaborators, flattened here to the surface the unit actually reads or
// calls:
//
//   * `AbstractTypeClass` (`TYPE.H:44-107`), `ObjectTypeClass`
//     (`TYPE.H:180-267`) and `TechnoTypeClass` (`TYPE.H:318-620`) are its base
//     classes; their shipped bodies are in `idata.h` (`ABSTRACT.CPP:131-138`,
//     `OBJECT.CPP:2173-2204`, `TECHNO.CPP:6332-6400`).
//   * `RTTIType` (`DEFINES.H:421-456`), `ArmorType` (`:2758-2767`),
//     `RemapType` (`:1250-1254`), `MZoneType` (`:678-686`), `SpeedType`
//     (`:3135-3146`), `MissionType` (`:1010-1039`), `DirType` (`:3085-3098`),
//     `AnimType` (`:2245-...`), `HousesType` (`:655-680`), `InfantryType`
//     (`:1561-1601`), `DoType` (`:2350-2380`), `DoInfoStruct` (`:2390-2395`)
//     and `PipEnum` (`:2545-2568`), verbatim.
//   * `TFixedIHeapClass<InfantryTypeClass>` (`HEAP.H:171-193`): the surface the
//     unit reaches -- `Alloc`, `Free` and `Ptr`. `Init_Heap` copies the
//     twenty-four static records onto it.
//   * `MFCD::Retrieve` (`EXTERNS.H:62`, `MIXFILE.H:56`): asset I/O, flattened
//     to a deterministic name token (FNV-1a, forced odd).
//   * `InfantryClass` (`INFANTRY.H`) and `ObjectClass`: the object the two
//     creation routines construct. The stub records the type, house,
//     coordinate and direction and answers true from `Unlimbo`.
//   * `HouseClass` / `HouseTypeClass`: `Create_One_Of` reads
//     `house->Class->House`; only those two members are carried.
//   * `CCINIClass` (`CCINI.H`): `Read_INI` reads four boolean overrides; the
//     stub records the section/entry and returns the shipped default.
//   * `Debug_Map` / `Rule.IsNamed` (`EXTERNS.H` / `GLOBALS.CPP`): the two
//     globals `Full_Name` tests, pinned false.
//   * `Map[cell].Closest_Free_Spot` (`MAP.H:120-121`, `CELL.H:232`): the map
//     lookup `Create_And_Place` makes; the stub returns the cell's centre.
//   * `Cell_Coord` (`INLINE.H:449-459`), `_makepath` / `_MAX_FNAME` /
//     `_MAX_EXT` / `_MAX_PATH` and `stricmp`: the shipped helpers.
//
// Declared reductions (both halves compile this same file):
//
//   1. `MFCD::Retrieve` returns the FNV-1a name token, not an image.
//   2. `Map[cell].Closest_Free_Spot` returns the cell's centre coordinate.
//   3. `InfantryClass::Unlimbo` records its arguments and answers true; the
//      shipped limbo/map placement is `INFANTRY.CPP`, not this unit.
//   4. `TechnoTypeClass::Read_INI` answers true; the shipped INI table is
//      `TECHNO.CPP`, not this unit.
//   5. `CCINIClass::Get_Bool` records the query and returns its default; the
//      shipped INI database is `CCINI.CPP`, not this unit.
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

/* `DEFINES.H:514-518`: the Red Alert map is 128 by 128 cells. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define REFRESH_EOL 32767

/* `DEFINES.H:543,557`: the shipped `unsigned long` is four bytes on the
** game's 32-bit targets; it is pinned here so the coordinate union's two
** 16-bit halves are the shipped ones. */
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

inline DirType operator+(DirType f1, DirType f2)
{
	return (DirType)((((int)f1) + ((int)f2)) & 0x00FF);
}
inline DirType operator+(DirType f1, int f2)
{
	return (DirType)((((int)f1) + f2) & 0x00FF);
}

/* `DEFINES.H:2946-2954`, verbatim. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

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

/* `DEFINES.H:655-680`, verbatim. */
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

/* `DEFINES.H:1561-1601`, verbatim; `FIXIT_CSII` is absent. */
typedef enum InfantryType : char {
	INFANTRY_NONE=-1,
	INFANTRY_E1,
	INFANTRY_E2,
	INFANTRY_E3,
	INFANTRY_E4,
	INFANTRY_RENOVATOR,
	INFANTRY_TANYA,
	INFANTRY_SPY,
	INFANTRY_THIEF,
	INFANTRY_MEDIC,
	INFANTRY_GENERAL,
	INFANTRY_DOG,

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
	INFANTRY_EINSTEIN,
	INFANTRY_DELPHI,
	INFANTRY_CHAN,

	INFANTRY_COUNT,
	INFANTRY_FIRST=0
} InfantryType;

inline InfantryType operator++(InfantryType &n) { n = (InfantryType)(((int)n)+1); return n; }
inline InfantryType operator++(InfantryType &n, int) { InfantryType old = n; n = (InfantryType)(((int)n)+1); return old; }

/* `DEFINES.H:2350-2380`, verbatim. */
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
	DO_GUN_DEATH,
	DO_EXPLOSION_DEATH,
	DO_EXPLOSION2_DEATH,
	DO_GRENADE_DEATH,
	DO_FIRE_DEATH,
	DO_GESTURE1,
	DO_SALUTE1,
	DO_GESTURE2,
	DO_SALUTE2,
	DO_DOG_MAUL,

	DO_COUNT,
	DO_FIRST=0
} DoType;

/* `DEFINES.H:2390-2395`. */
typedef struct {
	int Frame;
	unsigned char Count;
	unsigned char Jump;
} DoInfoStruct;

/* `DEFINES.H:2545-2568`, verbatim. */
typedef enum PipEnum : unsigned char {
	PIP_EMPTY,
	PIP_FULL,
	PIP_PRIMARY,
	PIP_READY,
	PIP_HOLDING,
	PIP_ENGINEER,
	PIP_CIVILIAN,
	PIP_COMMANDO,
	PIP_NUMBERS,
	PIP_NUMBER1,
	PIP_NUMBER2,
	PIP_NUMBER3,
	PIP_NUMBER4,
	PIP_NUMBER5,
	PIP_NUMBER6,
	PIP_NUMBER7,
	PIP_NUMBER8,
	PIP_NUMBER9,
	PIP_DECOY,
	PIP_LETTERF,
	PIP_MEDIC,
	PIP_PRI
} PipEnum;

/* `CONQUER.H`, the text ids the table passes. */
#define TXT_CIVILIAN 21
#define TXT_E1 72
#define TXT_E2 73
#define TXT_E3 74
#define TXT_E4 75
#define TXT_C1 161
#define TXT_C2 162
#define TXT_C3 163
#define TXT_C4 164
#define TXT_C5 165
#define TXT_C6 166
#define TXT_C7 167
#define TXT_C8 168
#define TXT_C9 169
#define TXT_EINSTEIN 170
#define TXT_E6 288
#define TXT_E8 289
#define TXT_C10 300
#define TXT_DELPHI 308
#define TXT_CHAN 323
#define TXT_THIEF 363
#define TXT_MEDIC 404
#define TXT_GENERAL 406
#define TXT_E7 407
#define TXT_GUARD_DOG 416
#define TXT_SHOCKTROOPER 539
#define TXT_MECHANIC 540

/* `DEFINES.H:1482`: the shipped `STRUCTF_NONE`. */
#define STRUCTF_NONE 0L

/* `WWSTD.H`'s word spelling, verbatim. */
#define MAKE_LONG(a,b) (((cnc_long)(a) << 16) | (cnc_long)((b)&0x0000FFFFL))

/* `INLINE.H:449-459`: the shipped cell-to-coordinate composition. */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)cell & 0x7F;
	unsigned int y = ((unsigned int)cell >> 7) & 0x7F;
	return (((y << 8) | 0x80) << 16) | ((x << 8) | 0x80);
}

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

class Rect;
class WeaponTypeClass;
class HouseTypeClass;

/* The reached base of `InfantryClass`. The unit only returns or deletes the
** pointer it is handed. */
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

/* `HOUSE.H`'s `HouseClass`, narrowed to the `Class` pointer
** `Create_One_Of` follows. */
class HouseClass
{
	public:
		HouseTypeClass * Class;
};

/* `CCFILE.H`'s object; `One_Time` only declares one and never opens it. */
class CCFileClass
{
	public:
		CCFileClass(void) {}
};

/* `EXTERNS.H:396-397`: the civilian override remap tables. The unit only
** stores their distinct addresses, so the stub carries eight distinct
** zero-filled tables (declared reduction 6). */
extern unsigned char const RemapCiv2[256];
extern unsigned char const RemapCiv4[256];
extern unsigned char const RemapCiv5[256];
extern unsigned char const RemapCiv6[256];
extern unsigned char const RemapCiv7[256];
extern unsigned char const RemapCiv8[256];
extern unsigned char const RemapCiv9[256];
extern unsigned char const RemapCiv10[256];

/* `CCINI.H`'s reader, narrowed to the boolean override `Read_INI` reads. */
class CCINIClass
{
	public:
		bool Get_Bool(char const * section, char const * entry, bool defvalue);
};

/* `CELL.H:232`'s `Closest_Free_Spot`, reduced to the cell's centre. */
class CellClass
{
	public:
		COORDINATE Closest_Free_Spot(COORDINATE coord, bool any=false) const {
			(void)any;
			return(coord);
		}
};

/* `MAP.H:120-121`'s cell array, narrowed to `operator[]`. */
class MapClass
{
	public:
		CellClass Cells[MAP_CELL_W * MAP_CELL_H];

		CellClass & operator[](CELL cell) {
			return(Cells[((unsigned short)cell) % (MAP_CELL_W * MAP_CELL_H)]);
		}
};

/* `EXTERNS.H:188-190` (`Map`). */
extern MapClass Map;

/* `EXTERNS.H:73` (`Debug_Map`) and the one `RulesClass` field `Full_Name`
** reads. */
extern bool Debug_Map;
struct RulesClassStub {
	bool IsNamed;
};
extern RulesClassStub Rule;

class InfantryTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<InfantryTypeClass>`, spelled
** non-template and narrowed to `Alloc`, `Free` and `Ptr`. */
enum {
	INFANTRY_HEAP_CAPACITY = 32,
	INFANTRY_HEAP_SLOT = 1024
};

union InfantryHeapStorage {
	unsigned char Bytes[INFANTRY_HEAP_CAPACITY * INFANTRY_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < INFANTRY_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `idata.h` after `InfantryTypeClass` is complete. */
		InfantryTypeClass * Alloc(void);
		int Free(InfantryTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		InfantryTypeClass * Ptr(int index) const {return((InfantryTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		InfantryHeapStorage Storage;
		bool FreeFlag[INFANTRY_HEAP_CAPACITY];
		InfantryTypeClass * ActivePointers[INFANTRY_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H` (`InfantryTypes`). */
extern TFixedIHeapClass InfantryTypes;

/* The recorder state the harness reads (`idatastub.cpp`). */
extern int IdataCreateCalls;
extern int IdataCreateType[32];
extern int IdataCreateHouse[32];
extern int IdataUnlimboCalls;
extern int IdataUnlimboType[32];
extern unsigned int IdataUnlimboCoord[32];
extern int IdataUnlimboDir[32];
extern int IdataDeleteCalls;
extern int IdataIniCalls;
extern char IdataIniSection[8][32];
extern char IdataIniEntry[8][32];
extern int IdataIniDefault[8];

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

#endif
