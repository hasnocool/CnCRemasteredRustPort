// The closure `REDALERT/VDATA.CPP` needs from the object model.
//
// VDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// REDALERT/VDATA.CPP`: 230 own live lines and the class set
// `['HouseClass', 'ObjectClass', 'TechnoTypeClass', 'VesselClass',
// 'VesselTypeClass']`. `VesselTypeClass` is the module; the other names are
// reached collaborators, flattened here to the surface the unit actually reads
// or calls:
//
//   * `AbstractTypeClass` (`TYPE.H:44-107`), `ObjectTypeClass`
//     (`TYPE.H:180-267`) and `TechnoTypeClass` (`TYPE.H:318-620`) are its base
//     classes; their shipped bodies are in `vdata.h` (`ABSTRACT.CPP:131-138`,
//     `OBJECT.CPP:2173-2204`, `TECHNO.CPP:6332-6400`).
//   * `RTTIType` (`DEFINES.H:421-456`), `ArmorType` (`:2758-2767`),
//     `RemapType` (`:1250-1254`), `MZoneType` (`:678-686`), `SpeedType`
//     (`:3135-3146`), `MissionType` (`:1010-1039`), `DirType` (`:3085-3098`),
//     `AnimType` (`:2245-...`), `VesselType` (`:1672-1694`) and `HousesType`
//     (`:655-680`), verbatim.
//   * `TFixedIHeapClass<VesselTypeClass>` (`HEAP.H:171-193`): the surface the
//     unit reaches -- `Alloc`, `Free` and `Ptr`. `Init_Heap` copies the five
//     static records onto it.
//   * `MFCD::Retrieve` (`EXTERNS.H:62`, `MIXFILE.H:56`): asset I/O, flattened
//     to a deterministic name token (FNV-1a, forced odd).
//   * `VesselClass` (`VESSEL.H`) and `ObjectClass`: the object `Create_One_Of`
//     and `Create_And_Place` construct. The stub records the type, house,
//     coordinate and direction and returns a stable object.
//   * `HouseClass` / `HouseTypeClass`: `Create_One_Of` reads
//     `house->Class->House`; only those two members are carried.
//   * `Cell_Coord` (`INLINE.H:449-459`), `Random_Pick` (`INLINE.H:952-955`),
//     `Normal_Move_Point` (`COORD.CPP:616-760`) and the
//     `COORDINATE`/`CELL`/`LEPTON` typedefs (`DEFINES.H:529-557`).
//   * `_makepath` / `sprintf` / `stricmp`: the MSVC CRT helpers.
//
// Declared reductions (both halves compile this same file):
//
//   1. `Random_Pick(DirType, DirType)` answers the midpoint of its range
//      instead of `Scen.RandomNumber`, so the coordinate handed to `Unlimbo`
//      is deterministic and identical on both sides.
//   2. `VesselClass::Unlimbo` records its arguments and answers true; the
//      shipped limbo/map placement is `VESSEL.CPP`, not this unit.
#ifndef VDATASTUB_H
#define VDATASTUB_H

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

/* `DEFINES.H:1672-1694`, verbatim with the `FIXIT_*` entries absent. */
typedef enum VesselType : char {
	VESSEL_NONE=-1,

	VESSEL_SS,
	VESSEL_DD,
	VESSEL_CA,
	VESSEL_TRANSPORT,
	VESSEL_PT,

	VESSEL_COUNT,
	VESSEL_FIRST=0
} VesselType;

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

inline VesselType operator++(VesselType &n) { n = (VesselType)(((int)n)+1); return n; }
inline VesselType operator++(VesselType &n, int) { VesselType old = n; n = (VesselType)(((int)n)+1); return old; }

/* `CONQUER.H:395-399`; the table's translated names. */
#define TXT_SS 379
#define TXT_DD 380
#define TXT_CA 381
#define TXT_TRANSPORT 382
#define TXT_PT 383

inline DirType operator+(DirType f1, DirType f2)
{
	return (DirType)((((int)f1) + ((int)f2)) & 0x00FF);
}
inline DirType operator+(DirType f1, int f2)
{
	return (DirType)((((int)f1) + f2) & 0x00FF);
}

/* `DEFINES.H:1482`: the shipped `STRUCTF_NONE`. */
#define STRUCTF_NONE 0L

class Rect;
class WeaponTypeClass;
class HouseTypeClass;

/* `INLINE.H:449-459`: the shipped `Cell_Coord` composition (see `sdata`). */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)cell & 0x7F;
	unsigned int y = ((unsigned int)cell >> 7) & 0x7F;
	return (((y << 8) | 0x80) << 16) | ((x << 8) | 0x80);
}

/* `INLINE.H:952-955`: reduced to the deterministic midpoint of the range
** (declared reduction 1 in the preamble). */
inline DirType Random_Pick(DirType a, DirType b)
{
	return (DirType)((((int)a) + ((int)b)) / 2);
}

/* `COORD.CPP:616-760`: the shipped cosine/sine tables and the two fixed-point
** helpers, verbatim. `calcx` is the shipped 16.16 multiply shifted to whole
** leptons; `calcy` negates it. */
inline int calcx(signed short param1, short distance)
{
	int32_t value = ((int32_t)(int16_t)param1) * ((int32_t)distance);
	uint32_t shifted = ((uint32_t)value) << 1;
	int16_t chunk = (int16_t)((shifted >> 8) & 0xFFFF);
	return chunk;
}

inline int calcy(signed short param1, short distance)
{
	return -calcx(param1, distance);
}

inline void Normal_Move_Point(short &x, short &y, DirType dir, unsigned short distance)
{
	static unsigned char const CosTable[256] = {
		0x00,0x03,0x06,0x09,0x0c,0x0f,0x12,0x15,
		0x18,0x1b,0x1e,0x21,0x24,0x27,0x2a,0x2d,
		0x30,0x33,0x36,0x39,0x3b,0x3e,0x41,0x43,
		0x46,0x49,0x4b,0x4e,0x50,0x52,0x55,0x57,
		0x59,0x5b,0x5e,0x60,0x62,0x64,0x65,0x67,
		0x69,0x6b,0x6c,0x6e,0x6f,0x71,0x72,0x74,
		0x75,0x76,0x77,0x78,0x79,0x7a,0x7b,0x7b,
		0x7c,0x7d,0x7d,0x7e,0x7e,0x7e,0x7e,0x7e,
		0x7f,0x7e,0x7e,0x7e,0x7e,0x7e,0x7d,0x7d,
		0x7c,0x7b,0x7b,0x7a,0x79,0x78,0x77,0x76,
		0x75,0x74,0x72,0x71,0x70,0x6e,0x6c,0x6b,
		0x69,0x67,0x66,0x64,0x62,0x60,0x5e,0x5b,
		0x59,0x57,0x55,0x52,0x50,0x4e,0x4b,0x49,
		0x46,0x43,0x41,0x3e,0x3b,0x39,0x36,0x33,
		0x30,0x2d,0x2a,0x27,0x24,0x21,0x1e,0x1b,
		0x18,0x15,0x12,0x0f,0x0c,0x09,0x06,0x03,
		0x00,0xfd,0xfa,0xf7,0xf4,0xf1,0xee,0xeb,
		0xe8,0xe5,0xe2,0xdf,0xdc,0xd9,0xd6,0xd3,
		0xd0,0xcd,0xca,0xc7,0xc5,0xc2,0xbf,0xbd,
		0xba,0xb7,0xb5,0xb2,0xb0,0xae,0xab,0xa9,
		0xa7,0xa5,0xa2,0xa0,0x9e,0x9c,0x9a,0x99,
		0x97,0x95,0x94,0x92,0x91,0x8f,0x8e,0x8c,
		0x8b,0x8a,0x89,0x88,0x87,0x86,0x85,0x85,
		0x84,0x83,0x83,0x82,0x82,0x82,0x82,0x82,
		0x82,0x82,0x82,0x82,0x82,0x82,0x83,0x83,
		0x84,0x85,0x85,0x86,0x87,0x88,0x89,0x8a,
		0x8b,0x8c,0x8e,0x8f,0x90,0x92,0x94,0x95,
		0x97,0x99,0x9a,0x9c,0x9e,0xa0,0xa2,0xa5,
		0xa7,0xa9,0xab,0xae,0xb0,0xb2,0xb5,0xb7,
		0xba,0xbd,0xbf,0xc2,0xc5,0xc7,0xca,0xcd,
		0xd0,0xd3,0xd6,0xd9,0xdc,0xdf,0xe2,0xe5,
		0xe8,0xeb,0xee,0xf1,0xf4,0xf7,0xfa,0xfd,
	};

	static unsigned char const SinTable[256] = {
		0x7f,0x7e,0x7e,0x7e,0x7e,0x7e,0x7d,0x7d,
		0x7c,0x7b,0x7b,0x7a,0x79,0x78,0x77,0x76,
		0x75,0x74,0x72,0x71,0x70,0x6e,0x6c,0x6b,
		0x69,0x67,0x66,0x64,0x62,0x60,0x5e,0x5b,
		0x59,0x57,0x55,0x52,0x50,0x4e,0x4b,0x49,
		0x46,0x43,0x41,0x3e,0x3b,0x39,0x36,0x33,
		0x30,0x2d,0x2a,0x27,0x24,0x21,0x1e,0x1b,
		0x18,0x15,0x12,0x0f,0x0c,0x09,0x06,0x03,
		0x00,0xfd,0xfa,0xf7,0xf4,0xf1,0xee,0xeb,
		0xe8,0xe5,0xe2,0xdf,0xdc,0xd9,0xd6,0xd3,
		0xd0,0xcd,0xca,0xc7,0xc5,0xc2,0xbf,0xbd,
		0xba,0xb7,0xb5,0xb2,0xb0,0xae,0xab,0xa9,
		0xa7,0xa5,0xa2,0xa0,0x9e,0x9c,0x9a,0x99,
		0x97,0x95,0x94,0x92,0x91,0x8f,0x8e,0x8c,
		0x8b,0x8a,0x89,0x88,0x87,0x86,0x85,0x85,
		0x84,0x83,0x83,0x82,0x82,0x82,0x82,0x82,
		0x82,0x82,0x82,0x82,0x82,0x82,0x83,0x83,
		0x84,0x85,0x85,0x86,0x87,0x88,0x89,0x8a,
		0x8b,0x8c,0x8e,0x8f,0x90,0x92,0x94,0x95,
		0x97,0x99,0x9a,0x9c,0x9e,0xa0,0xa2,0xa5,
		0xa7,0xa9,0xab,0xae,0xb0,0xb2,0xb5,0xb7,
		0xba,0xbd,0xbf,0xc2,0xc5,0xc7,0xca,0xcd,
		0xd0,0xd3,0xd6,0xd9,0xdc,0xdf,0xe2,0xe5,
		0xe8,0xeb,0xee,0xf1,0xf4,0xf7,0xfa,0xfd,
		0x00,0x03,0x06,0x09,0x0c,0x0f,0x12,0x15,
		0x18,0x1b,0x1e,0x21,0x24,0x27,0x2a,0x2d,
		0x30,0x33,0x36,0x39,0x3b,0x3e,0x41,0x43,
		0x46,0x49,0x4b,0x4e,0x50,0x52,0x55,0x57,
		0x59,0x5b,0x5e,0x60,0x62,0x64,0x65,0x67,
		0x69,0x6b,0x6c,0x6e,0x6f,0x71,0x72,0x74,
		0x75,0x76,0x77,0x78,0x79,0x7a,0x7b,0x7b,
		0x7c,0x7d,0x7d,0x7e,0x7e,0x7e,0x7e,0x7e,
	};

	char const * sin_table = (char const *)&SinTable[0];
	char const * cos_table = (char const *)&CosTable[0];

	x += calcx(cos_table[dir], distance);
	y += calcy(sin_table[dir] / 2, distance);
}

/* The CRT's `_makepath` for the one shipped call site. */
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

/* The reached base of `VesselClass`. The unit only returns or deletes the
** pointer it is handed. */
class ObjectClass
{
	public:
		ObjectClass(void) {}
};

/* `VESSEL.H`'s object, de-virtualised to the calls this unit makes. */
class VesselClass : public ObjectClass
{
	public:
		VesselType Type;
		HousesType House;

		VesselClass(VesselType type, HousesType house);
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

class VesselTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<VesselTypeClass>`, spelled
** non-template and narrowed to `Alloc`, `Free` and `Ptr`. */
enum {
	VESSEL_HEAP_CAPACITY = 32,
	VESSEL_HEAP_SLOT = 768
};

union VesselHeapStorage {
	unsigned char Bytes[VESSEL_HEAP_CAPACITY * VESSEL_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < VESSEL_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `vdata.h` after `VesselTypeClass` is complete. */
		VesselTypeClass * Alloc(void);
		int Free(VesselTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		VesselTypeClass * Ptr(int index) const {return((VesselTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		VesselHeapStorage Storage;
		bool FreeFlag[VESSEL_HEAP_CAPACITY];
		VesselTypeClass * ActivePointers[VESSEL_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H` (`VesselTypes`). */
extern TFixedIHeapClass VesselTypes;

/* The recorder state the harness reads (`vdatastub.cpp`). */
extern int VdataCreateCalls;
extern int VdataCreateType[32];
extern int VdataCreateHouse[32];
extern int VdataUnlimboCalls;
extern int VdataUnlimboType[32];
extern unsigned int VdataUnlimboCoord[32];
extern int VdataUnlimboDir[32];
extern int VdataDeleteCalls;

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

#endif
