// The closure `REDALERT/CCINI.CPP` needs from the object model.
//
// `CCINIClass` is the typed INI database: every `Get_*`/`Put_*` converts
// between the INI text and the game's enumerations, and the message digest
// serialises the database through `INIClass::Save`. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **378 own live
// lines** and reaches `CCINIClass`, the `INIClass` base, and eleven
// `*TypeClass` names.
//
// The type classes are not this unit's arithmetic: every reached member is a
// name-table lookup or a `Name()`/`IniName` read. They are de-virtualised to
// the free functions below, which the stub's recorder (`ccinistub.cpp`) and
// the Rust crate implement over the same synthetic tables. That keeps the
// unit's own logic -- the string conversions, the owner bitfield, the digest
// wrapper -- untouched while the game's type database stays outside the
// closure.
//
// The enumerations keep the shipped names, underlying types and the constants
// the unit spells. `long` is pinned to `int32_t` where the shipped Win32 build
// is 32-bit.
#ifndef CCINISTUB_H
#define CCINISTUB_H

#include <stdint.h>
#include <string.h>
#include <strings.h>

class CCINIClass;
class TriggerTypeClass;

/* `DEFINES.H:1370-...`, trimmed to the reached names. */
typedef enum StructType : char {
	STRUCT_NONE = -1,
	STRUCT_GAP,
	STRUCT_WEAP,
	STRUCT_POWER,
	STRUCT_REFINERY,
	STRUCT_BARRACKS,

	STRUCT_COUNT,
	STRUCT_FIRST = 0
} StructType;
inline StructType operator++(StructType & n) { n = (StructType)(((int)n) + 1); return n; }
inline StructType operator++(StructType & n, int) { StructType old = n; n = (StructType)(((int)n) + 1); return old; }

/* `DEFINES.H:1612-...`, trimmed to the reached names. */
typedef enum UnitType : char {
	UNIT_NONE = -1,
	UNIT_HTANK,
	UNIT_MTANK,
	UNIT_JEEP,
	UNIT_MCV,

	UNIT_COUNT,
	UNIT_FIRST = 0
} UnitType;

/* `DEFINES.H:1336-1364`, trimmed to the reached names. */
typedef enum BulletType : char {
	BULLET_NONE = -1,
	BULLET_INVISIBLE,
	BULLET_CANNON,
	BULLET_TORPEDO,
	BULLET_FIREBALL,

	BULLET_COUNT,
	BULLET_FIRST = 0
} BulletType;
inline BulletType operator++(BulletType & n) { n = (BulletType)(((int)n) + 1); return n; }
inline BulletType operator++(BulletType & n, int) { BulletType old = n; n = (BulletType)(((int)n) + 1); return old; }

/* `DEFINES.H:1522-...`, trimmed to the reached names. */
typedef enum OverlayType : char {
	OVERLAY_NONE = -1,
	OVERLAY_SANDBAG_WALL,
	OVERLAY_BRICK_WALL,
	OVERLAY_WOOD_WALL,

	OVERLAY_COUNT,
	OVERLAY_FIRST = 0
} OverlayType;

/* `DEFINES.H:1171-1200`, trimmed to the reached houses. The bit macros are
** the shipped spellings and are read by `Get_Owners`/`Put_Owners`. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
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

	HOUSE_COUNT,
	HOUSE_FIRST = 0
} HousesType;
inline HousesType operator++(HousesType & n) { n = (HousesType)(((int)n) + 1); return n; }
inline HousesType operator++(HousesType & n, int) { HousesType old = n; n = (HousesType)(((int)n) + 1); return old; }

#define HOUSEF_ENGLAND (1L << HOUSE_ENGLAND)
#define HOUSEF_SPAIN   (1L << HOUSE_SPAIN)
#define HOUSEF_GREECE  (1L << HOUSE_GREECE)
#define HOUSEF_USSR    (1L << HOUSE_USSR)
#define HOUSEF_UKRAINE (1L << HOUSE_UKRAINE)
#define HOUSEF_GERMANY (1L << HOUSE_GERMANY)
#define HOUSEF_FRANCE  (1L << HOUSE_FRANCE)
#define HOUSEF_TURKEY  (1L << HOUSE_TURKEY)
#define HOUSEF_GOOD    (1L << HOUSE_GOOD)
#define HOUSEF_BAD     (1L << HOUSE_BAD)
#define HOUSEF_NEUTRAL (1L << HOUSE_NEUTRAL)
#define HOUSEF_ALLIES  (HOUSEF_ENGLAND|HOUSEF_SPAIN|HOUSEF_GREECE|HOUSEF_GERMANY|HOUSEF_FRANCE|HOUSEF_TURKEY|HOUSEF_GOOD)
#define HOUSEF_SOVIET  (HOUSEF_USSR|HOUSEF_UKRAINE|HOUSEF_BAD)

/* `DEFINES.H:2163-...`, trimmed to the reached names. */
typedef enum TerrainType : char {
	TERRAIN_NONE = -1,
	TERRAIN_TREE1,
	TERRAIN_TREE2,
	TERRAIN_CLUMP1,

	TERRAIN_COUNT,
	TERRAIN_FIRST = 0
} TerrainType;

/* `DEFINES.H:2946-2953`. */
typedef enum TheaterType : char {
	THEATER_NONE = -1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,

	THEATER_COUNT,
	THEATER_FIRST = 0
} TheaterType;

/* `DEFINES.H:861-...`, trimmed to the reached names. */
typedef enum ThemeType : char {
	THEME_QUIET = -3,
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_BIGF,
	THEME_CRUS,
	THEME_FAC1,

	THEME_COUNT,
	THEME_FIRST = 0
} ThemeType;

/* `DEFINES.H:3481-3490`. */
typedef enum SourceType : char {
	SOURCE_NONE = -1,
	SOURCE_NORTH,
	SOURCE_EAST,
	SOURCE_SOUTH,
	SOURCE_WEST,
	SOURCE_AIR,

	SOURCE_COUNT,
	SOURCE_FIRST = 0
} SourceType;

/* `DEFINES.H:775-800`, trimmed to the reached names. */
typedef enum CrateType : unsigned char {
	CRATE_MONEY,
	CRATE_UNIT,
	CRATE_CLOAK,
	CRATE_ARMOR,

	CRATE_COUNT,
	CRATE_FIRST = 0
} CrateType;

/* `DEFINES.H:281-...`, trimmed to the reached names. */
typedef enum VQType : char {
	VQ_NONE = -1,
	VQ_AAGUN,
	VQ_MIG,
	VQ_BATTLE,

	VQ_COUNT,
	VQ_FIRST = 0
} VQType;
inline VQType operator++(VQType & n) { n = (VQType)(((int)n) + 1); return n; }
inline VQType operator++(VQType & n, int) { VQType old = n; n = (VQType)(((int)n) + 1); return old; }

/* `DEFINES.H:3152-...`, trimmed to the reached names. */
typedef enum VocType : short {
	VOC_NONE = -1,
	VOC_GIRL_OKAY,
	VOC_GIRL_YEAH,
	VOC_ACKNOWL,
	VOC_AFFIRM,

	VOC_COUNT,
	VOC_FIRST = 0
} VocType;

/* `DEFINES.H:2245-...`, trimmed to the reached names. */
typedef enum AnimType : char {
	ANIM_NONE = -1,
	ANIM_FBALL1,
	ANIM_SMOKE_PUFF,
	ANIM_MOVE_FLASH,

	ANIM_COUNT,
	ANIM_FIRST = 0
} AnimType;

/* `DEFINES.H:2667-2683`. */
typedef enum WarheadType : char {
	WARHEAD_NONE = -1,
	WARHEAD_SA,
	WARHEAD_HE,
	WARHEAD_AP,
	WARHEAD_FIRE,
	WARHEAD_HOLLOW_POINT,
	WARHEAD_TESLA,
	WARHEAD_DOG,
	WARHEAD_NUKE,

	WARHEAD_COUNT,
	WARHEAD_FIRST = 0
} WarheadType;
inline WarheadType operator++(WarheadType & n) { n = (WarheadType)(((int)n) + 1); return n; }
inline WarheadType operator++(WarheadType & n, int) { WarheadType old = n; n = (WarheadType)(((int)n) + 1); return old; }

/* `DEFINES.H:2691-2749`, trimmed to the reached names. */
typedef enum WeaponType : char {
	WEAPON_NONE = -1,
	WEAPON_COLT45,
	WEAPON_VULCAN,
	WEAPON_RIFLE,
	WEAPON_DRAGON,
	WEAPON_SCUD,

	WEAPON_COUNT,
	WEAPON_FIRST = 0
} WeaponType;

/* `DEFINES.H:2758-2767`. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT,
	ARMOR_FIRST = 0
} ArmorType;

/* `DEFINES.H:1150-1164`, the reached values. */
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE = 0,
	MPH_VERY_FAST = 100,
	MPH_LIGHT_SPEED = 255
} MPHType;

/* `DEFINES.H:529`. */
typedef unsigned short LEPTON;

/* `DISPLAY.H:44-48`. */
#define CELL_LEPTON_W 256

#ifndef min
#define min(a, b) (((a) < (b)) ? (a) : (b))
#endif
#ifndef max
#define max(a, b) (((a) > (b)) ? (a) : (b))
#endif

/* The de-virtualised type database. Every function is a name-table lookup or
** a `Name()`/`IniName` read over the same synthetic table on both sides. */
StructType Building_From_Name(char const * name);
char const * Building_IniName(StructType type);
UnitType Unit_From_Name(char const * name);
char const * Unit_Name(UnitType type);
BulletType Bullet_From_Name(char const * name);
char const * Bullet_Name(BulletType type);
OverlayType Overlay_From_Name(char const * name);
char const * Overlay_Name(OverlayType type);
HousesType House_From_Name(char const * name);
char const * House_Name(HousesType house);
TerrainType Terrain_From_Name(char const * name);
char const * Terrain_Name(TerrainType type);
TheaterType Theater_From_Name(char const * name);
char const * Theater_Name(TheaterType type);
ThemeType Theme_From_Name(char const * name);
char const * Theme_Base_Name(ThemeType theme);
SourceType Source_From_Name(char const * name);
char const * Source_Name(SourceType source);
CrateType Crate_From_Name(char const * name);
char const * Crate_Name(CrateType crate);
VQType VQ_From_Name(char const * name);
char const * VQ_Name(VQType vq);
VocType Voc_From_Name(char const * name);
char const * Voc_Name(VocType voc);
AnimType Anim_From_Name(char const * name);
char const * Anim_Name(AnimType anim);
WarheadType Warhead_From_Name(char const * name);
char const * Warhead_Name(WarheadType warhead);
WeaponType Weapon_From_Name(char const * name);
char const * Weapon_Name(WeaponType weapon);
ArmorType Armor_From_Name(char const * name);
char const * Armor_Name(ArmorType armor);
int32_t Owner_From_Name(char const * name);
TriggerTypeClass * Trigger_From_Name(char const * name);
char const * Trigger_Name(TriggerTypeClass const * trigger);

/* The message digest, which the unit computes by serialising the database
** through a SHA pipe. The pipe is the closure's, not this unit's. */
void Calculate_Digest(CCINIClass const * self, unsigned char * out);

/* MSVC's case-insensitive compare, used by the name loops. */
int stricmp(char const * a, char const * b);

#endif
