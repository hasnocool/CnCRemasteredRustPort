// The closure `REDALERT/ADATA.CPP` needs from the object model.
//
// ADATA.CPP includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: 2287 own live lines and the class set
// `['AnimTypeClass', 'ObjectTypeClass']`. `AnimTypeClass` is the module and
// `ObjectTypeClass` its base; the rest of the umbrella is reached only through
// the unit's own bodies:
//
//   * `AbstractTypeClass` (`TYPE.H:50-110`) and `ObjectTypeClass`
//     (`TYPE.H:180-267`) -- the flattened bases, with the shipped constructor
//     bodies (`ABSTRACT.CPP:131-138` over `OBJECT.CPP:2173-2204`) in
//     `adata.h`.
//   * `AnimTypeClass` (`TYPE.H:1662-1900`) -- the shipped declaration, apart
//     from the dropped virtuals and the `NoInitClass` copy constructors this
//     unit never reaches.
//   * `TFixedIHeapClass<AnimTypeClass>` (`HEAP.H:171-193`) -- the bounded heap
//     `Init_Heap` copies the static records onto (`EXTERNS.H:229`).
//   * `AnimType` (`DEFINES.H:2245-2343`), `VocType` (`:3152-3153`, the one
//     constant the table passes), `ArmorType` (`:2758-2767`), `RTTIType`
//     (`:421-456`), `TheaterType` (`:2946-2954`).
//   * `MFCD::Retrieve` (`EXTERNS.H:62`, `MIXFILE.H:56`) -- asset I/O,
//     flattened to a deterministic name token (FNV-1a, forced odd).
//   * `_makepath` / `_MAX_FNAME` / `_MAX_EXT` / `_MAX_PATH` -- the MSVC CRT
//     path helper; `Theaters` (`CONST.CPP:649-653`) carries the three suffixes
//     `Init` appends.
//   * `fixed` (`FIXED.H:81-97`) -- the damage field; only the integer and
//     numerator/denominator constructors the table passes are carried.
#ifndef ADATASTUB_H
#define ADATASTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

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

/* `DEFINES.H:2245-2343`, verbatim with the `FIXIT_ANTS` entries absent. */
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1,
	ANIM_FBALL_FADE,
	ANIM_FRAG1,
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
	ANIM_CRATE_DEVIATOR,
	ANIM_CRATE_DOLLAR,
	ANIM_CRATE_EARTH,
	ANIM_CRATE_EMPULSE,
	ANIM_CRATE_INVUN,
	ANIM_CRATE_MINE,
	ANIM_CRATE_RAPID,
	ANIM_CRATE_STEALTH,
	ANIM_CRATE_MISSILE,
	ANIM_MOVE_FLASH,
	ANIM_OILFIELD_BURN,
	ANIM_ELECT_DIE,
	ANIM_PARACHUTE,
	ANIM_DOG_ELECT_DIE,
	ANIM_CORPSE1,
	ANIM_CORPSE2,
	ANIM_CORPSE3,
	ANIM_SPUTDOOR,
	ANIM_ATOM_BLAST,
	ANIM_CHRONO_BOX,
	ANIM_GPS_BOX,
	ANIM_INVUL_BOX,
	ANIM_PARA_BOX,
	ANIM_SONAR_BOX,
	ANIM_TWINKLE1,
	ANIM_TWINKLE2,
	ANIM_TWINKLE3,
	ANIM_FLAK,
	ANIM_WATER_EXP1,
	ANIM_WATER_EXP2,
	ANIM_WATER_EXP3,
	ANIM_CRATE_ARMOR,
	ANIM_CRATE_SPEED,
	ANIM_CRATE_FPOWER,
	ANIM_CRATE_TQUAKE,
	ANIM_PARA_BOMB,
	ANIM_MINE_EXP1,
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

/* `DEFINES.H:3152-3258`, verbatim through the last sound constant the table
** passes (`VOC_KABOOM25`). */
typedef enum VocType : short {
	VOC_NONE=-1,
	VOC_GIRL_OKAY,
	VOC_GIRL_YEAH,
	VOC_GUY_OKAY,
	VOC_GUY_YEAH,
	VOC_MINELAY1,
	VOC_ACKNOWL,
	VOC_AFFIRM,
	VOC_AWAIT,
	VOC_ENG_AFFIRM,
	VOC_ENG_ENG,
	VOC_NO_PROB,
	VOC_READY,
	VOC_REPORT,
	VOC_RIGHT_AWAY,
	VOC_ROGER,
	VOC_UGOTIT,
	VOC_VEHIC,
	VOC_YESSIR,
	VOC_SCREAM1,
	VOC_SCREAM3,
	VOC_SCREAM4,
	VOC_SCREAM5,
	VOC_SCREAM6,
	VOC_SCREAM7,
	VOC_SCREAM10,
	VOC_SCREAM11,
	VOC_YELL1,
	VOC_CHRONO,
	VOC_CANNON1,
	VOC_CANNON2,
	VOC_IRON1,
	VOC_ENG_MOVEOUT,
	VOC_SONAR,
	VOC_SANDBAG,
	VOC_MINEBLOW,
	VOC_CHUTE1,
	VOC_DOG_BARK,
	VOC_DOG_WHINE,
	VOC_DOG_GROWL2,
	VOC_FIRE_LAUNCH,
	VOC_FIRE_EXPLODE,
	VOC_GRENADE_TOSS,
	VOC_GUN_5,
	VOC_GUN_7,
	VOC_ENG_YES,
	VOC_GUN_RIFLE,
	VOC_HEAL,
	VOC_DOOR,
	VOC_INVULNERABLE,
	VOC_KABOOM1,
	VOC_KABOOM12,
	VOC_KABOOM15,
	VOC_SPLASH,
	VOC_KABOOM22,
	VOC_AACANON3,
	VOC_TANYA_DIE,
	VOC_GUN_5F,
	VOC_MISSILE_1,
	VOC_MISSILE_2,
	VOC_MISSILE_3,
	VOC_x6,
	VOC_GUN_5R,
	VOC_BEEP,
	VOC_CLICK,
	VOC_SILENCER,
	VOC_CANNON6,
	VOC_CANNON7,
	VOC_TORPEDO,
	VOC_CANNON8,
	VOC_TESLA_POWER_UP,
	VOC_TESLA_ZAP,
	VOC_SQUISH,
	VOC_SCOLD,
	VOC_RADAR_ON,
	VOC_RADAR_OFF,
	VOC_PLACE_BUILDING_DOWN,
	VOC_KABOOM30,
	VOC_KABOOM25,

	VOC_COUNT,
	VOC_FIRST=0
} VocType;

/* `DEFINES.H:2946-2954`, verbatim. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:2963-2968`. */
typedef struct {
	char		Name[16];
	char		Root[10];
	char		Suffix[4];
} TheaterDataType;

/* `CONST.CPP:649-653`. */
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `DEFINES.H:543,557`: the game's 32-bit coordinate/lepton types. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `DEFINES.H:655-680`'s house enum, narrowed to the one default the
** `Create_And_Place` declaration spells. */
typedef enum HousesType : char {
	HOUSE_NONE=-1
} HousesType;

class Rect;
class ObjectClass;
class HouseClass;

/* `FIXED.H:81-97`'s fixed point, narrowed to the constructors the table
** passes (`fixed(1, 10)`, `fixed(1, 16)`, `fixed(1, 32)`) and the copy the
** static records and `Init_Heap`'s copies make. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		unsigned int Raw;

		fixed(void) {}
		fixed(int value) {Raw = (unsigned int)value << 16;}
		fixed(unsigned int value) {Raw = value << 16;}
		fixed(int numerator, int denominator) {
			if (denominator == 0) {
				Raw = 0U;
			} else {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION)
					/ denominator);
			}
		}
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

class AnimTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<AnimTypeClass>`, spelled non-template
** and narrowed to `Alloc`, `Free` and `Ptr`. */
enum {
	ANIM_HEAP_CAPACITY = 128,
	ANIM_HEAP_SLOT = 1024
};

union AnimHeapStorage {
	unsigned char Bytes[ANIM_HEAP_CAPACITY * ANIM_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < ANIM_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `adata.h` after `AnimTypeClass` is complete. */
		AnimTypeClass * Alloc(void);
		int Free(AnimTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		AnimTypeClass * Ptr(int index) const {return((AnimTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		AnimHeapStorage Storage;
		bool FreeFlag[ANIM_HEAP_CAPACITY];
		AnimTypeClass * ActivePointers[ANIM_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H:229`. */
extern TFixedIHeapClass AnimTypes;

#endif
