// The closure `REDALERT/RULES.CPP` needs from the object model.
//
// `RULES.CPP` includes `function.h` and `vortex.h`, the umbrellas that pull in
// the whole object model. Measured with `tools/measure_units.py --defines
// shipped`, the unit is **615 own live lines** (647 with the umbrella on) and
// reaches six `*Class` names: `CCINIClass`, `DifficultyClass`,
// `HouseTypeClass`, `MissionControlClass`, `RulesClass`, `WarheadTypeClass`,
// `WeaponTypeClass`. Two of them -- `DifficultyClass` and `RulesClass` -- are
// the module's own data classes and live in `rules.h`.
//
// This stub supplies exactly the names the live lines reach:
//
//   * `fixed` -- the shipped `FIXED.H` value, included verbatim; `fixed.cpp` is
//     translated with the unit so the ASCII constructor and the `_1_2`/`_1_4`/
//     `_3_4` constants are the shipped ones.
//   * the game's enumerations (`CrateType`, `UnitType`, `LandType`,
//     `SpeedType`, `ThemeType`, `MissionType`, `HousesType`, `MPHType`,
//     `AnimType`, `DiffType`) with their shipped widths and the constants the
//     unit spells.
//   * `CCINIClass` -- the typed INI getters. The class is declared here and
//     implemented by the closure (`rulesstub.cpp` for the C++ half of the
//     differential harness, `rust/cnc_rules/src/lib.rs` for the Rust half)
//     over the same synthetic INI data, so the unit's own conversion logic is
//     what the harness compares.
//   * the dynamic type heaps (`Warheads`, `Weapons`, `UnitTypes`, ...), the
//     type classes whose `Read_INI` they call, `HouseTypeClass::As_Reference`,
//     the `MissionControl` array, `Theme`, `ChronalVortex`, `Special`, `Rule`,
//     `Ground`, and the crate tables. They are recorders: the unit's own loops
//     and lookups are the code under test.
//   * `Anim_From_Name`, `Owner_From_Name`, `strtrim` -- the free helpers the
//     INI readers call.
//
// `BStart`/`BEnd` are the shipped no-op macros for a build without
// `CHEAT_KEYS` (`DEFINES.H:2819-2824`), so the benchmark calls compile away
// exactly as they do in the game.
#ifndef RULESSTUB_H
#define RULESSTUB_H

#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
/* fixed.h switches its Composite member order on BIG_ENDIAN, which
** glibc leaks in through the system headers above. The shipped layout
** is the little-endian one (Fraction below Whole); undefining the leak
** keeps every translation unit on the shipped layout. */
#ifdef BIG_ENDIAN
#undef BIG_ENDIAN
#endif

#include "fixed.h"

/* `DEFINES.H:2819-2824`, the non-`CHEAT_KEYS` spelling. */
#define BStart(a)
#define BEnd(a)

#define min(a, b) ((a) < (b) ? (a) : (b))
#define max(a, b) ((a) > (b) ? (a) : (b))

/* `DISPLAY.H:44-49`. */
#define CELL_LEPTON_W 256

/* `DEFINES.H:462-470`. */
typedef enum DiffType : unsigned char {
	DIFF_EASY,
	DIFF_NORMAL,
	DIFF_HARD,

	DIFF_COUNT,
	DIFF_FIRST = 0
} DiffType;

/* `DEFINES.H:529`. */
typedef unsigned short LEPTON;

/* `DEFINES.H:775-797`. */
typedef enum CrateType : unsigned char {
	CRATE_MONEY,
	CRATE_UNIT,
	CRATE_PARA_BOMB,
	CRATE_HEAL_BASE,
	CRATE_CLOAK,
	CRATE_EXPLOSION,
	CRATE_NAPALM,
	CRATE_SQUAD,
	CRATE_DARKNESS,
	CRATE_REVEAL,
	CRATE_SONAR,
	CRATE_ARMOR,
	CRATE_SPEED,
	CRATE_FIREPOWER,
	CRATE_ICBM,
	CRATE_TIMEQUAKE,
	CRATE_INVULN,
	CRATE_VORTEX,

	CRATE_COUNT,
	CRATE_FIRST = 0
} CrateType;

/* `DEFINES.H:1612-1653`, trimmed to the reached names. */
typedef enum UnitType : char {
	UNIT_NONE = -1,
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
	UNIT_FIRST = 0
} UnitType;

/* `DEFINES.H:1150-1169`. */
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE = 0,
	MPH_COUNT,
	MPH_FIRST = 0
} MPHType;

/* `DEFINES.H:2926-2941`. */
typedef enum LandType : char {
	LAND_CLEAR,
	LAND_ROAD,
	LAND_WATER,
	LAND_ROCK,
	LAND_WALL,
	LAND_TIBERIUM,
	LAND_BEACH,
	LAND_ROUGH,
	LAND_RIVER,

	LAND_COUNT,
	LAND_NONE = -1,
	LAND_FIRST = 0
} LandType;

/* `DEFINES.H:3135-3147`. */
typedef enum SpeedType : char {
	SPEED_NONE = -1,

	SPEED_FOOT,
	SPEED_TRACK,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_FLOAT,

	SPEED_COUNT,
	SPEED_FIRST = SPEED_FOOT
} SpeedType;

/* `DEFINES.H:861-915`, the shipped order and count. */
typedef enum ThemeType : char {
	THEME_QUIET = -3,
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_BIGF,
	THEME_CRUS,
	THEME_FAC1,
	THEME_FAC2,
	THEME_HELL,
	THEME_RUN1,
	THEME_SMSH,
	THEME_TREN,
	THEME_WORK,
	THEME_AWAIT,
	THEME_DENSE_R,
	THEME_FOGGER1A,
	THEME_MUD1A,
	THEME_RADIO2,
	THEME_ROLLOUT,
	THEME_SNAKE,
	THEME_TERMINAT,
	THEME_TWIN,
	THEME_VECTOR1A,

	THEME_MAP,
	THEME_SCORE,
	THEME_INTRO,
	THEME_CREDITS,

	THEME_2ND_HAND,
	THEME_ARAZOID,
	THEME_BACKSTAB,
	THEME_CHAOS2,
	THEME_SHUT_IT,
	THEME_TWINMIX1,
	THEME_UNDER3,
	THEME_VR2,

	THEME_COUNT,
	THEME_LAST = (int)THEME_COUNT - 1,
	THEME_FIRST = 0
} ThemeType;

/* `DEFINES.H:1010-1036`, the shipped order and count. */
typedef enum MissionType : char {
	MISSION_NONE = -1,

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
	MISSION_FIRST = 0
} MissionType;

/* `DEFINES.H:1171-1192`, the shipped order and count. */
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
	HOUSE_FIRST = 0
} HousesType;

inline HousesType operator++(HousesType & ht)
{
	ht = (HousesType)(((int)ht) + 1);
	return ht;
}
inline HousesType operator++(HousesType & ht, int)
{
	HousesType old = ht;
	ht = (HousesType)(((int)ht) + 1);
	return old;
}
inline CrateType operator++(CrateType & n, int)
{
	CrateType old = n;
	n = (CrateType)(((int)n) + 1);
	return old;
}
inline LandType operator++(LandType & n, int)
{
	LandType old = n;
	n = (LandType)(((int)n) + 1);
	return old;
}
inline ThemeType operator++(ThemeType & n, int)
{
	ThemeType old = n;
	n = (ThemeType)(((int)n) + 1);
	return old;
}
inline MissionType operator++(MissionType & n, int)
{
	MissionType old = n;
	n = (MissionType)(((int)n) + 1);
	return old;
}
inline UnitType operator++(UnitType & n, int)
{
	UnitType old = n;
	n = (UnitType)(((int)n) + 1);
	return old;
}

/* `DEFINES.H:1205-1224`. */
#define HOUSEF_ENGLAND (1L << HOUSE_ENGLAND)
#define HOUSEF_SPAIN (1L << HOUSE_SPAIN)
#define HOUSEF_GREECE (1L << HOUSE_GREECE)
#define HOUSEF_USSR (1L << HOUSE_USSR)
#define HOUSEF_UKRAINE (1L << HOUSE_UKRAINE)
#define HOUSEF_GERMANY (1L << HOUSE_GERMANY)
#define HOUSEF_FRANCE (1L << HOUSE_FRANCE)
#define HOUSEF_TURKEY (1L << HOUSE_TURKEY)
#define HOUSEF_GOOD (1L << HOUSE_GOOD)
#define HOUSEF_BAD (1L << HOUSE_BAD)
#define HOUSEF_NEUTRAL (1L << HOUSE_NEUTRAL)
#define HOUSEF_JP (1L << HOUSE_JP)
#define HOUSEF_MULTI1 (1L << HOUSE_MULTI1)
#define HOUSEF_MULTI2 (1L << HOUSE_MULTI2)
#define HOUSEF_MULTI3 (1L << HOUSE_MULTI3)
#define HOUSEF_MULTI4 (1L << HOUSE_MULTI4)
#define HOUSEF_MULTI5 (1L << HOUSE_MULTI5)
#define HOUSEF_MULTI6 (1L << HOUSE_MULTI6)
#define HOUSEF_MULTI7 (1L << HOUSE_MULTI7)
#define HOUSEF_MULTI8 (1L << HOUSE_MULTI8)

#define HOUSEF_ALLIES (HOUSEF_ENGLAND | HOUSEF_SPAIN | HOUSEF_GREECE | \
                       HOUSEF_GERMANY | HOUSEF_FRANCE | HOUSEF_TURKEY | HOUSEF_GOOD)
#define HOUSEF_SOVIET (HOUSEF_USSR | HOUSEF_UKRAINE | HOUSEF_BAD)
#define HOUSEF_OTHERS (HOUSEF_NEUTRAL | HOUSEF_JP | HOUSEF_MULTI1 | \
                       HOUSEF_MULTI2 | HOUSEF_MULTI3 | HOUSEF_MULTI4 | \
                       HOUSEF_MULTI5 | HOUSEF_MULTI6 | HOUSEF_MULTI7 | HOUSEF_MULTI8)

/* `DEFINES.H:2245-2247`, trimmed to the reached names. */
typedef enum AnimType : char {
	ANIM_NONE = -1,
	ANIM_FBALL1,
	ANIM_FBALL_FADE,
	ANIM_FRAG1,
	ANIM_VEH_HIT1,
	ANIM_VEH_HIT2,
	ANIM_VEH_HIT3,
	ANIM_ART_EXP1,

	ANIM_COUNT,
	ANIM_FIRST = 0
} AnimType;

/* `DEFINES.H:3516-3523`. */
struct GroundType {
	fixed Cost[SPEED_COUNT];
	bool Build;
};

// ---------------------------------------------------------------------------
// The typed INI database.
// ---------------------------------------------------------------------------

class CCINIClass {
	public:
		bool Is_Present(char const * section) const;
		bool Is_Present(char const * section, char const * entry) const;

		int Get_Int(char const * section, char const * entry, int defvalue) const;
		bool Get_Bool(char const * section, char const * entry, bool defvalue) const;
		fixed Get_Fixed(char const * section, char const * entry, fixed defvalue) const;
		fixed Get_Fixed(char const * section, char const * entry, int defvalue) const;
		fixed Get_Fixed(char const * section, char const * entry, char const * defvalue) const;
		LEPTON Get_Lepton(char const * section, char const * entry, LEPTON defvalue) const;
		MPHType Get_MPHType(char const * section, char const * entry, MPHType defvalue) const;
		UnitType Get_UnitType(char const * section, char const * entry, UnitType defvalue) const;
		CrateType Get_CrateType(char const * section, char const * entry, CrateType defvalue) const;
		int Get_String(char const * section, char const * entry, char const * defvalue,
		               char * buffer, int size) const;
};

// ---------------------------------------------------------------------------
// The type heaps.
// ---------------------------------------------------------------------------

class WarheadTypeClass {
	public:
		WarheadTypeClass() {}
		WarheadTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

class WeaponTypeClass {
	public:
		WeaponTypeClass() {}
		WeaponTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

class BulletTypeClass {
	public:
		BulletTypeClass() {}
		BulletTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

class UnitTypeClass {
	public:
		UnitTypeClass() {}
		UnitTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

class InfantryTypeClass {
	public:
		InfantryTypeClass() {}
		InfantryTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

class VesselTypeClass {
	public:
		VesselTypeClass() {}
		VesselTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

class AircraftTypeClass {
	public:
		AircraftTypeClass() {}
		AircraftTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

class BuildingTypeClass {
	public:
		BuildingTypeClass() {}
		BuildingTypeClass(char const * name);
		void Read_INI(CCINIClass & ini);
};

#define DECLARE_TYPE_HEAP(name, type)                     \
	class name##_Heap {                                   \
		public:                                           \
			int Count(void) const;                        \
			type * Ptr(int index) const;                  \
			void Set_Heap(int count);                     \
	};                                                    \
	extern name##_Heap name;

DECLARE_TYPE_HEAP(Warheads, WarheadTypeClass)
DECLARE_TYPE_HEAP(Weapons, WeaponTypeClass)
DECLARE_TYPE_HEAP(BulletTypes, BulletTypeClass)
DECLARE_TYPE_HEAP(UnitTypes, UnitTypeClass)
DECLARE_TYPE_HEAP(InfantryTypes, InfantryTypeClass)
DECLARE_TYPE_HEAP(VesselTypes, VesselTypeClass)
DECLARE_TYPE_HEAP(AircraftTypes, AircraftTypeClass)
DECLARE_TYPE_HEAP(BuildingTypes, BuildingTypeClass)

#undef DECLARE_TYPE_HEAP

class HouseTypeClass {
	public:
		HouseTypeClass() {}
		static HouseTypeClass & As_Reference(HousesType house);
		void Read_INI(CCINIClass & ini);
};

class MissionControlClass {
	public:
		MissionType Mission;
		void Read_INI(CCINIClass & ini);
};

class ThemeClass {
	public:
		char const * Base_Name(ThemeType theme) const;
		void Set_Theme_Data(ThemeType theme, int scenario, int owners);
};

class ChronalVortexClass {
	public:
		void Set_Range(int range);
		void Set_Speed(MPHType speed);
		void Set_Damage(int damage);
};

class SpecialClass {
	public:
		bool UseMCVDeploy;
		bool IsMCVDeploy;
};

// ---------------------------------------------------------------------------
// The globals and free helpers.
// ---------------------------------------------------------------------------

class RulesClass;
extern RulesClass Rule;

extern GroundType Ground[LAND_COUNT];
extern MissionControlClass MissionControl[MISSION_COUNT];
extern ThemeClass Theme;
extern ChronalVortexClass ChronalVortex;
extern SpecialClass Special;

extern int CrateData[CRATE_COUNT];
extern char const * const CrateNames[CRATE_COUNT];
extern int CrateShares[CRATE_COUNT];
extern AnimType CrateAnims[CRATE_COUNT];

AnimType Anim_From_Name(char const * name);
int Owner_From_Name(char const * text);
void strtrim(char * buffer);

#endif
