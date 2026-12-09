// The closure `TIBERIANDAWN/CONST.CPP` reaches, transcribed from
// `TIBERIANDAWN/DEFINES.H`, `TIBERIANDAWN/COMPAT.H` and
// `TIBERIANDAWN/WIN32LIB/WWSTD.H`.
//
// The unit is data only: no functions, no class methods. Every name below is
// used by the shipped initializers -- the two type-class layouts, the array
// bounds, the enumerator values the tables spell, the Win32 widths, and the
// palette indices.
#ifndef CONSTSTUB_TD_H
#define CONSTSTUB_TD_H

#include <stdint.h>

// DEFINES.H: Win32 widths.
typedef uint32_t COORDINATE;
typedef signed short CELL;
typedef int fixed;

// DEFINES.H:269-275.
#define MAP_CELL_W 64

// The shipped enumerator totals the tables are sized by.
#define SOURCE_COUNT 11
#define WEAPON_COUNT 25
#define FACING_COUNT 8
#define LAND_COUNT 7
#define THEATER_COUNT 4
#define SPEED_COUNT 7

// WIN32LIB/WWSTD.H:203-220's ColorType, and COMPAT.H:141's DKGREY alias.
#define BLUE 11
#define DKGREY 13

// DEFINES.H:768-802. `PETROGLYPH_EXAMPLE_MOD` is not defined in the shipped
// build, so `BULLET_NUKE_LOB` is absent and `BULLET_COUNT` is 19.
typedef enum BulletType : signed char {
	BULLET_NONE = -1,
	BULLET_SNIPER,
	BULLET_BULLET,
	BULLET_APDS,
	BULLET_HE,
	BULLET_SSM,
	BULLET_SSM2,
	BULLET_SAM,
	BULLET_TOW,
	BULLET_FLAME,
	BULLET_CHEMSPRAY,
	BULLET_NAPALM,
	BULLET_GRENADE,
	BULLET_LASER,
	BULLET_NUKE_UP,
	BULLET_NUKE_DOWN,
	BULLET_HONEST_JOHN,
	BULLET_SPREADFIRE,
	BULLET_HEADBUTT,
	BULLET_TREXBITE,

	BULLET_COUNT,
	BULLET_FIRST = 0
} BulletType;

// DEFINES.H:1414: the enumerators the constant tables spell, with the shipped
// values (the intervening entries are not reached by this unit).
typedef enum AnimType : signed char {
	ANIM_NONE = -1,
	ANIM_FLAME_N = 14,
	ANIM_CHEM_N = 22,
	ANIM_MUZZLE_FLASH = 34,
	ANIM_GUN_N = 50
} AnimType;

// DEFINES.H:2181: the digitized-sound ids the weapon table stores.
typedef enum VocType : signed char {
	VOC_NONE = -1,
	VOC_BAZOOKA = 33,
	VOC_FLAMER1 = 40,
	VOC_RIFLE = 41,
	VOC_MINI = 45,
	VOC_MGUN11 = 50,
	VOC_MGUN2 = 51,
	VOC_LASER = 54,
	VOC_SNIPER = 57,
	VOC_ROCKET1 = 58,
	VOC_ROCKET2 = 59,
	VOC_TANK1 = 65,
	VOC_TANK2 = 66,
	VOC_TANK3 = 67,
	VOC_TANK4 = 68,
	VOC_TOSS = 73,
	VOC_DINOATK1 = 106
} VocType;

// DEFINES.H:1778-1797, verbatim.
typedef enum WarheadType : signed char {
	WARHEAD_NONE = -1,
	WARHEAD_SA,
	WARHEAD_HE,
	WARHEAD_AP,
	WARHEAD_FIRE,
	WARHEAD_LASER,
	WARHEAD_PB,
	WARHEAD_FIST,
	WARHEAD_FOOT,
	WARHEAD_HOLLOW_POINT,
	WARHEAD_SPORE,
	WARHEAD_HEADBUTT,
	WARHEAD_FEEDME,

	WARHEAD_COUNT
} WarheadType;

// DEFINES.H:1849-1857, verbatim.
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT
} ArmorType;

// TYPE.H:50-95, verbatim (plain data, no virtual methods).
class WeaponTypeClass
{
	public:
		BulletType Fires;
		unsigned char Attack;
		unsigned char ROF;
		int Range;
		VocType Sound;
		AnimType Anim;
};

// TYPE.H:99-129, verbatim.
class WarheadTypeClass
{
	public:
		int SpreadFactor;
		bool IsWallDestroyer;
		bool IsWoodDestroyer;
		bool IsTiberiumDestroyer;
		unsigned Modifier[ARMOR_COUNT];
};

// DEFINES.H:2004-2009.
typedef struct {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

// DEFINES.H:2460-2464.
typedef struct {
	int Color;
	unsigned char Cost[SPEED_COUNT];
	bool Build;
} GroundType;

#endif
