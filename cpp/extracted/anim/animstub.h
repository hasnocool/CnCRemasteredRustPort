#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `anim.cpp` needs from the object model.
//
// `REDALERT/ANIM.CPP` is `AnimClass` + `StageClass`: shape-animation
// objects -- pool allocation, stage timing (StageClass/CDTimer over the
// Frame tick), AI frame advance/loop/chain/delete, attach/detach to
// objects, atom damage, LZ-smoke sight reveal, scorcher/crater smudge
// spawning and napalm/fire side-effect anims, Draw_It shape drawing
// (legacy + virtual), Mark/Render gates. It includes `function.h`; the
// shipped body is routed at `anim.h`, which includes this stub.
// Measured (`tools/measure_units.py --defines shipped REDALERT/ANIM.CPP`)
// the unit is 533 own live lines and its own lines spell AnimClass,
// AnimTypeClass, BuildingClass, CellClass, DisplayClass, HouseClass,
// ObjectClass, SmudgeClass, StageClass and TechnoClass.
//
// This stub is the bullet module's closure stub (same narrowed
// ObjectClass/Map/Display/Radar recorders and shipped coord/target/
// object bodies) with the AnimClass pool recorder replaced by the real
// AnimClass (anim.h) over the real Anims pool, the shipped StageClass
// (STAGE.H inline bodies) over a narrowed CDTimerClass<FrameTimerClass>
// carrying FTIMER.H countdown semantics against the Frame tick, the
// AnimTypeClass fixture widened to the shipped field surface, and
// recorder/fixture seams for the foreign collaborators the unit
// reaches: SmudgeClass pool recorder, Sound_Effect, Percent_Chance
// (fixture result), Shake_The_Screen, Wide_Area_Damage,
// GetSystemTimeAsFileTime (fixture FILETIME for KillTime),
// Get_Build_Frame_Count/Height (fixture counts), Options::Normalize_Delay
// (shipped OPTIONS.CPP body over a GameSpeed fixture), HouseClass::
// As_Pointer/Remap_Table fixtures and the ColorRemaps gold table.
//
// Win32 widths pinned to 32 bits: COORDINATE unsigned int, TARGET int32,
// CELL short, Frame int.
#ifndef ANIMSTUB_H
#define ANIMSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <assert.h>
#ifdef assert
#undef assert
#endif
#define assert(expr) ((void)0)

/* `DEFINES.H:421-456`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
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

/* `DEFINES.H` HousesType, verbatim (RA list). */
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

/* `DEFINES.H` BulletType, verbatim. */
typedef enum BulletType : char {
	BULLET_NONE=-1,
	BULLET_INVISIBLE,
	BULLET_CANNON,
	BULLET_ACK,
	BULLET_TORPEDO,
	BULLET_FROG,
	BULLET_HEAT_SEEKER,
	BULLET_LASER_GUIDED,
	BULLET_LOBBED,
	BULLET_BOMBLET,
	BULLET_BALLISTIC,
	BULLET_PARACHUTE,
	BULLET_FIREBALL,
	BULLET_DOG,
	BULLET_CATAPULT,
	BULLET_AAMISSILE,
	BULLET_GPS_SATELLITE,
	BULLET_NUKE_UP,
	BULLET_NUKE_DOWN,
	BULLET_COUNT,
	BULLET_FIRST=0
} BulletType;

/* `DEFINES.H` WarheadType, verbatim (FIXIT_CSII off in shipped). */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,
	WARHEAD_SA,
	WARHEAD_HE,
	WARHEAD_AP,
	WARHEAD_FIRE,
	WARHEAD_HOLLOW_POINT,
	WARHEAD_TESLA,
	WARHEAD_DOG,
	WARHEAD_NUKE,
	WARHEAD_COUNT,
	WARHEAD_FIRST=0
} WarheadType;

/* `DEFINES.H` AnimType, verbatim (FIXIT_ANTS off in shipped). */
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

/* `VOC.H` VocType narrowed to a fixture carrier (Sound_Effect records it). */
typedef enum VocType : int {
	VOC_NONE=0
} VocType;

/* `DEFINES.H` SmudgeType, verbatim. */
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

/* `DEFINES.H` LayerType/LandType/MarkType/MoveType/MPHType/OverlayType/
** ResultType/SpeedType/PCPType, verbatim. */
typedef enum LayerType : char {
	LAYER_NONE=-1,
	LAYER_SURFACE,
	LAYER_GROUND,
	LAYER_AIR,
	LAYER_TOP,
	LAYER_COUNT,
	LAYER_FIRST=0
} LayerType;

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
	LAND_NONE=-1,
	LAND_FIRST=0
} LandType;

typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_CHANGE_REDRAW,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,
	MOVE_COUNT
} MoveType;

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

typedef enum OverlayType : char {
	OVERLAY_NONE=-1,
	OVERLAY_SANDBAG_WALL,
	OVERLAY_CYCLONE_WALL,
	OVERLAY_BRICK_WALL,
	OVERLAY_BARBWIRE_WALL,
	OVERLAY_WOOD_WALL,
	OVERLAY_GOLD1,
	OVERLAY_GOLD2,
	OVERLAY_GOLD3,
	OVERLAY_GEMS1,
	OVERLAY_GEMS2,
	OVERLAY_GEMS3,
	OVERLAY_GEMS4,
	OVERLAY_V12,
	OVERLAY_V13,
	OVERLAY_V14,
	OVERLAY_V15,
	OVERLAY_V16,
	OVERLAY_V17,
	OVERLAY_V18,
	OVERLAY_FLAG_SPOT,
	OVERLAY_WOOD_CRATE,
	OVERLAY_STEEL_CRATE,
	OVERLAY_FENCE,
	OVERLAY_WATER_CRATE,
	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

typedef enum ResultType : unsigned char {
	RESULT_NONE,
	RESULT_LIGHT,
	RESULT_HALF,
	RESULT_MAJOR,
	RESULT_DESTROYED
} ResultType;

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

typedef enum PCPType : unsigned char {
	PCP_START,
	PCP_END,
	PCP_MOVE,
	PCP_SCATTER
} PCPType;

/* `DEFINES.H:2353` DoType, reached value only plus the head. */
typedef enum DoType : char {
	DO_NONE=-1,
	DO_IDLE,
	DO_DOG_MAUL
} DoType;

/* `DISPLAY.H` WindowNumberType, verbatim. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR,
	WINDOW_EDITOR,
	WINDOW_PARTIAL,
	WINDOW_CUSTOM,
	WINDOW_VIRTUAL
} WindowNumberType;

/* `SESSION.H` GameType, verbatim. */
typedef enum GameEnum {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_SKIRMISH,
	GAME_TEN,
	GAME_MPATH,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `DEFINES.H:3033` FacingType, verbatim, with its shipped operators. */
typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,
	FACING_COUNT,
	FACING_FIRST=0
} FacingType;

inline FacingType operator + (FacingType f1, FacingType f2)
{
	return (FacingType)(((int)f1 + (int)f2) & 0x07);
}
inline FacingType operator + (FacingType f1, int f2)
{
	return (FacingType)(((int)f1 + (int)f2) & 0x07);
}

/* `WIN32LIB/SHAPE.H` ShapeFlags_Type values, shipped hex. */
typedef int ShapeFlags_Type;
#define SHAPE_NORMAL 0x0000
#define SHAPE_HORZ_REV 0x0001
#define SHAPE_VERT_REV 0x0002
#define SHAPE_SCALING 0x0004
#define SHAPE_VIEWPORT_REL 0x0010
#define SHAPE_WIN_REL 0x0010
#define SHAPE_CENTER 0x0020
#define SHAPE_BOTTOM 0x0040
#define SHAPE_FADING 0x0100
#define SHAPE_PREDATOR 0x0200
#define SHAPE_COMPACT 0x0400
#define SHAPE_PRIORITY 0x0800
#define SHAPE_GHOST 0x1000
#define SHAPE_SHADOW 0x2000
#define SHAPE_PARTIAL 0x4000
#define SHAPE_COLOR 0x8000

/* `FTIMER.H`'s no-initialisation tag. */
class NoInitClass {
	public:
		void operator () (void) const {};
};
#define NOINITCLASS

/* `DEFINES.H:529,543,557,587,589-602`, little-endian branches verbatim. */
typedef uint16_t LEPTON;
typedef union {
	LEPTON Raw;
	struct {
		unsigned char Lepton;
		unsigned char Cell;
	} Sub;
} LEPTON_COMPOSITE;

typedef uint32_t COORDINATE;
typedef union {
	COORDINATE Coord;
	struct {
		LEPTON_COMPOSITE X;
		LEPTON_COMPOSITE Y;
	} Sub;
} COORD_COMPOSITE;

typedef int16_t CELL;
typedef union {
	CELL Cell;
	struct {
		unsigned X:7;
		unsigned Y:7;
	} Sub;
} CELL_COMPOSITE;

typedef int32_t TARGET;
#define TARGET_NONE ((TARGET)0)
#define TARGET_MANTISSA 24
#define TARGET_EXPONENT 8
typedef union {
	TARGET Target;
	struct {
		unsigned Mantissa:TARGET_MANTISSA;
		unsigned Exponent:TARGET_EXPONENT;
	} Sub;
} TARGET_COMPOSITE;

inline TARGET Build_Target(RTTIType kind, int value)
{
	return((TARGET)(((unsigned int)kind << 24) | ((unsigned int)value & 0x00FFFFFFU)));
}

inline RTTIType Target_Kind(TARGET a)
{
	return(RTTIType(((unsigned int)a >> 24) & 0xFFU));
}

inline unsigned Target_Value(TARGET a)
{
	return((unsigned int)a & 0x00FFFFFFU);
}

inline bool Is_Target_Cell(TARGET a) {return (Target_Kind(a) == RTTI_CELL);}
inline bool Is_Target_Infantry(TARGET a) {return (Target_Kind(a) == RTTI_INFANTRY);}
inline bool Is_Target_Vessel(TARGET a) {return (Target_Kind(a) == RTTI_VESSEL);}
inline bool Is_Target_Building(TARGET a) {return (Target_Kind(a) == RTTI_BUILDING);}
inline bool Is_Target_Aircraft(TARGET a) {return (Target_Kind(a) == RTTI_AIRCRAFT);}
inline bool Is_Target_Animation(TARGET a) {return (Target_Kind(a) == RTTI_ANIM);}
inline bool Is_Target_Object(TARGET a)
{
	return (Target_Kind(a) == RTTI_TERRAIN ||
			Target_Kind(a) == RTTI_UNIT ||
			Target_Kind(a) == RTTI_VESSEL ||
			Target_Kind(a) == RTTI_INFANTRY ||
			Target_Kind(a) == RTTI_BUILDING ||
			Target_Kind(a) == RTTI_AIRCRAFT);
}

/* `DISPLAY.H`/`DEFINES.H` map spellings. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H
#define CELL_LEPTON_W ICON_LEPTON_W
#define CELL_LEPTON_H ICON_LEPTON_H
#define PIXEL_LEPTON_W (ICON_LEPTON_W/ICON_PIXEL_W)
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767
#define HIGH_COORD_MASK 0x80008000U
#define FACING_COUNT 8

/* `FUNCTION.H` DirType: a FacingType-scale byte, compass values k<<5. */
typedef unsigned char DirType;
enum {
	DIR_MIN = 0,
	DIR_N = 0,
	DIR_NE = 32,
	DIR_E = 64,
	DIR_SE = 96,
	DIR_S = 128,
	DIR_SW = 160,
	DIR_W = 192,
	DIR_NW = 224,
	DIR_MAX = 255
};

/* `JSHELL.H` min/max for int, shipped bodies. */
inline int min(int value1, int value2)
{
	if (value1 < value2) {
		return(value1);
	}
	return(value2);
}

inline int max(int value1, int value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}

#define ABS(x) (((x) < 0) ? -(x) : (x))

/* Case-insensitive compare (shipped stricmp), own spelling. */
inline int stricmp(char const * a, char const * b)
{
	if (a == NULL || b == NULL) {
		return(a == b) ? 0 : 1;
	}
	while (*a != '\0' && *b != '\0') {
		char ca = *a;
		char cb = *b;
		if (ca >= 'A' && ca <= 'Z') ca = (char)(ca + 32);
		if (cb >= 'A' && cb <= 'Z') cb = (char)(cb + 32);
		if (ca != cb) return((int)(unsigned char)ca - (int)(unsigned char)cb);
		a++;
		b++;
	}
	return((int)(unsigned char)*a - (int)(unsigned char)*b);
}

/* `FIXED.H`'s fixed-point number, narrowed to the reached spellings: the
** int constructor, the (numerator, denominator) constructor FLY.CPP uses,
** conversion to unsigned, and int*fixed. Bodies shipped. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		fixed(void) : Raw(0) {}
		fixed(int value) : Raw(((unsigned int)(unsigned short)value) << 16) {}
		fixed(int numerator, int denominator) : Raw(0) {
			if (denominator != 0) {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION) / (unsigned int)denominator);
			}
		}

		operator unsigned int (void) const {
			return(unsigned int)(((unsigned long long)Raw + (PRECISION>>1)) / PRECISION);
		}

		fixed & operator *= (fixed const & rvalue) {
			Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw) / PRECISION);
			return(*this);
		}
		fixed & operator += (fixed const & rvalue) {Raw += rvalue.Raw; return(*this);}
		fixed & operator -= (fixed const & rvalue) {Raw -= rvalue.Raw; return(*this);}
		bool operator >= (int rvalue) const {return(Raw >= ((unsigned int)rvalue * PRECISION));}
		bool operator >= (fixed const & rvalue) const {return(Raw >= rvalue.Raw);}

		const fixed operator * (fixed const & rvalue) const {return(fixed(*this) *= rvalue);}
		friend const int operator * (int lvalue, fixed const & rvalue) {return(fixed(lvalue) * rvalue);}

	private:
		unsigned int Raw;
};

/* `CCPTR.H`'s CCPtr, narrowed to the reached surface (unitstub spelling). */
template<class T>
class CCPtr {
	public:
		CCPtr(void) : Ptr(0) {};
		CCPtr(NoInitClass const &) : Ptr(0) {};
		CCPtr(T * ptr) : Ptr(ptr) {};
		operator T * (void) const { return(Ptr); };
		T & operator * (void) const { return(*Ptr); };
		T * operator -> (void) const { return(Ptr); };
		bool Is_Valid(void) const { return(Ptr != 0); };
		bool operator == (T * rvalue) const { return(Ptr == rvalue); };
		bool operator != (T * rvalue) const { return(Ptr != rvalue); };
		CCPtr<T> & operator = (T * ptr) { Ptr = ptr; return(*this); };
		CCPtr<T> & operator = (CCPtr<T> const & rvalue) { Ptr = rvalue.Ptr; return(*this); };
		cnc_long Raw(void) const { return((cnc_long)Ptr); };
		void Set_Raw(cnc_long value) { Ptr = (T *)value; };
		T * Ptr;
};

/* `INLINE.H` accessors, transcribed (shipped bodies). */
inline LEPTON Coord_X(COORDINATE coord)
{
	return ((LEPTON)(coord & 0xFFFFU));
}

inline LEPTON Coord_Y(COORDINATE coord)
{
	return ((LEPTON)(coord >> 16));
}

inline int Cell_X(CELL cell)
{
	return (((unsigned int)(unsigned short)cell) & 0x7FU);
}

inline int Cell_Y(CELL cell)
{
	return ((((unsigned int)(unsigned short)cell) >> 7) & 0x7FU);
}

inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	return(((COORDINATE)x) | (((COORDINATE)y) << 16));
}

/* `INLINE.H` XYP_COORD, shipped body. */
inline LEPTON Pixel_To_Lepton(int pixel)
{
	return((LEPTON)(pixel * PIXEL_LEPTON_W));
}

inline COORDINATE XYP_COORD(int x, int y)
{
	return(XY_Coord(Pixel_To_Lepton(x), Pixel_To_Lepton(y)));
}


inline CELL XY_Cell(int x, int y)
{
	return((CELL)(((unsigned int)x & 0x7FU) | ((((unsigned int)y & 0x7FU)) << 7)));
}

inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int cx = (unsigned int)Cell_X(cell);
	unsigned int cy = (unsigned int)Cell_Y(cell);
	return(((cx << 8) | (CELL_LEPTON_W / 2)) | ((((cy << 8) | (CELL_LEPTON_W / 2))) << 16));
}

inline int Lepton_To_Pixel(LEPTON lepton)
{
	return (((int)(signed short)lepton * ICON_PIXEL_W) + (ICON_LEPTON_W / 2) - ((lepton < 0) ? (ICON_LEPTON_W - 1) : 0)) / ICON_LEPTON_W;
}

inline COORDINATE Coord_Snap(COORDINATE coord)
{
	return((coord & 0xFF00FF00U) | (((COORDINATE)(CELL_LEPTON_W/2)) | (((COORDINATE)(CELL_LEPTON_W/2)) << 16)));
}

inline COORDINATE Coord_Fraction(COORDINATE coord)
{
	return(coord & 0x00FF00FFU);
}

inline COORDINATE Coord_Add(COORDINATE coord1, COORDINATE coord2)
{
	unsigned int x = (unsigned int)(LEPTON)((int)(short)Coord_X(coord1) + (int)(short)Coord_X(coord2));
	unsigned int y = (unsigned int)(LEPTON)((int)(short)Coord_Y(coord1) + (int)(short)Coord_Y(coord2));
	return((COORDINATE)(x | (y << 16)));
}

inline COORDINATE Coord_Sub(COORDINATE coord1, COORDINATE coord2)
{
	unsigned int x = (unsigned int)(LEPTON)((int)(short)Coord_X(coord1) - (int)(short)Coord_X(coord2));
	unsigned int y = (unsigned int)(LEPTON)((int)(short)Coord_Y(coord1) - (int)(short)Coord_Y(coord2));
	return((COORDINATE)(x | (y << 16)));
}

/* `CONST.CPP` tables, verbatim. */
static CELL const AdjacentCell[FACING_COUNT] = {
	-(MAP_CELL_W),
	-(MAP_CELL_W-1),
	1,
	MAP_CELL_W+1,
	MAP_CELL_W,
	MAP_CELL_W-1,
	-1,
	-(MAP_CELL_W+1)
};

static COORDINATE const AdjacentCoord[FACING_COUNT] = {
	0xFF000000U,
	0xFF000100U,
	0x00000100U,
	0x01000100U,
	0x01000000U,
	0x0100FF00U,
	0x0000FF00U,
	0xFF00FF00U
};

static unsigned char const Facing32Table[256] = {
	0,0,0,0,0,1,1,1,1,1,1,1,1,1,2,2,2,2,2,2,2,2,3,3,3,3,3,3,3,3,3,
	3,4,4,4,4,4,4,5,5,5,5,5,5,5,6,6,6,6,6,6,6,7,7,7,7,7,7,7,8,8,8,8,
	8,8,8,9,9,9,9,9,9,9,10,10,10,10,10,10,10,11,11,11,11,11,11,12,12,12,12,12,12,12,12,
	13,13,13,13,13,13,13,13,14,14,14,14,14,14,14,14,14,15,15,15,15,15,15,15,15,15,16,16,16,16,16,16,
	16,16,16,16,16,17,17,17,17,17,17,17,17,17,18,18,18,18,18,18,18,18,18,19,19,19,19,19,19,19,19,19,
	19,20,20,20,20,20,20,21,21,21,21,21,22,22,22,22,22,22,23,23,23,23,23,23,23,24,24,24,24,
	24,24,24,25,25,25,25,25,25,26,26,26,26,26,26,27,27,27,27,27,27,27,28,28,28,28,28,28,28,28,
	29,29,29,29,29,29,29,29,30,30,30,30,30,30,30,30,30,31,31,31,31,31,31,31,31,31,0,0,0,0,0,0
};

inline int Dir_To_32(DirType facing)
{
	return Facing32Table[facing];
}

inline int Dir_Facing(DirType dir)
{
	return (int)(dir >> 5) & 0x07;
}

/* `FACE.CPP` Desired_Facing8/256, shipped bodies. */
inline DirType Desired_Facing8(int x1, int y1, int x2, int y2)
{
	int index = 0;
	int xdiff = x2-x1;
	if (xdiff < 0) {
		index |= 0x00C0;
		xdiff = -xdiff;
	}
	int ydiff = y1-y2;
	if (ydiff < 0) {
		index ^= 0x0040;
		ydiff = -ydiff;
	}
	unsigned bigger;
	unsigned smaller;
	if (xdiff < ydiff) {
		smaller = xdiff;
		bigger = ydiff;
	} else {
		smaller = ydiff;
		bigger = xdiff;
	}
	if (((bigger+1)/2) <= smaller) {
		index += 0x0020;
		return(DirType(index));
	}
	int adder = (index & 0x0040);
	if (xdiff == bigger) {
		adder ^= 0x0040;
	}
	index += adder;
	return(DirType(index));
}

inline DirType Desired_Facing256(int srcx, int srcy, int dstx, int dsty)
{
	int composite=0;
	int xdiff = dstx - srcx;
	if (xdiff < 0) {
		composite |= 0x00C0;
		xdiff = -xdiff;
	}
	int ydiff = srcy - dsty;
	if (ydiff < 0) {
		composite ^= 0x0040;
		ydiff = -ydiff;
	}
	if (xdiff == 0 && ydiff == 0) return(DirType(0xFF));
	unsigned bigger;
	unsigned smaller;
	if (xdiff < ydiff) {
		smaller = xdiff;
		bigger = ydiff;
	} else {
		smaller = ydiff;
		bigger = xdiff;
	}
	int frac = (int)((smaller * 32U) / bigger);
	int adder = (composite & 0x0040);
	if (xdiff > ydiff) {
		adder ^= 0x0040;
	}
	if (adder) {
		frac = (adder - frac)-1;
	}
	composite += frac;
	return(DirType(composite & 0x00FF));
}

inline DirType Direction256(COORDINATE coord1, COORDINATE coord2)
{
	return (Desired_Facing256(Coord_X(coord1), Coord_Y(coord1), Coord_X(coord2), Coord_Y(coord2)));
}

inline DirType Direction(COORDINATE coord1, COORDINATE coord2)
{
	return (Desired_Facing256(Coord_X(coord1), Coord_Y(coord1), Coord_X(coord2), Coord_Y(coord2)));
}

inline DirType Direction(CELL cell1, CELL cell2)
{
	return (Desired_Facing8(Cell_X(cell1), Cell_Y(cell1), Cell_X(cell2), Cell_Y(cell2)));
}

inline COORDINATE Adjacent_Cell(COORDINATE coord, FacingType dir)
{
	return (Coord_Snap(Coord_Add(AdjacentCoord[(int)dir & 0x07], coord)));
}

inline COORDINATE Adjacent_Cell(COORDINATE coord, DirType dir)
{
	return Adjacent_Cell(coord, (FacingType)Dir_Facing(dir));
}

inline CELL Adjacent_Cell(CELL cell, FacingType dir)
{
	return (CELL)(cell + AdjacentCell[dir]);
}

/* `COORD.CPP` Coord_Cell/Distance, shipped bodies. */
inline CELL Coord_Cell(COORDINATE coord)
{
	unsigned int cx = (coord >> 8) & 0xFFU;
	unsigned int cy = (coord >> 24) & 0xFFU;
	return((CELL)((cx & 0x7FU) | ((cy & 0x7FU) << 7)));
}

inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int	diff1, diff2;
	diff1 = Coord_Y(coord1) - Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Coord_X(coord1) - Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return(diff1 + ((unsigned)diff2 / 2));
	}
	return(diff2 + ((unsigned)diff1 / 2));
}

/* Random_Pick recorder: deterministic low bound, counts calls. */
extern int RandomPickCalls;
inline int Random_Pick(int low, int high)
{
	(void)high;
	RandomPickCalls++;
	return(low);
}
inline SmudgeType Random_Pick(SmudgeType low, SmudgeType high)
{
	(void)high;
	RandomPickCalls++;
	return(low);
}
inline int __cdecl calcx(signed short param1, short distance)
{
	// The shipped spelling, statement for statement:
	//
	//	movzx	eax, [param1]	; EAX = zero-extend(param1), so EAX's upper half is 0
	//	mov	bx, [distance]
	//	imul	bx		; DX:AX = AX * BX, 16-bit signed
	//	shl	ax, 1		; AX <<= 1, CF = old bit 15
	//	rcl	dx, 1		; DX = (DX << 1) | CF, 16-bit
	//	mov	al, ah		; AL = AH
	//	mov	ah, dl		; AH = DL
	//	cwd			; DX = sign-extend(AX) -- AX is UNCHANGED
	//
	//
	// `cwd` writes DX only. AX is unchanged, and EAX's upper half is still the
	// zero `movzx` put there and no 32-bit instruction touches it, so what the
	// caller receives is the **zero extended** 16-bit answer, not a sign
	// extended one. Verified against the real instructions over 75,108,864
	// parameter pairs.
	unsigned ax = (unsigned)(unsigned short)param1;
	unsigned prod = (unsigned)(int)(short)param1 * (unsigned)(int)(short)distance;
	unsigned dx = (prod >> 16) & 0xFFFFu;
	unsigned cf = (prod & 0xFFFFu) >> 15;
	ax = ((prod << 1) & 0xFFFFu);
	dx = ((dx << 1) | cf) & 0xFFFFu;
	ax = (((dx & 0xFFu) << 8) | ((ax >> 8) & 0xFFu)) & 0xFFFFu;
	int result = (int)ax;

	return(result);
}


inline int __cdecl calcy(signed short param1, short distance)
{
	// The shipped spelling, statement for statement:
	//
	//	movzx	eax, [param1]	; EAX = zero-extend(param1), so EAX's upper half is 0
	//	mov	bx, [distance]
	//	imul	bx		; DX:AX = AX * BX, 16-bit signed
	//	shl	ax, 1		; AX <<= 1, CF = old bit 15
	//	rcl	dx, 1		; DX = (DX << 1) | CF, 16-bit
	//	mov	al, ah		; AL = AH
	//	mov	ah, dl		; AH = DL
	//	cwd			; DX = sign-extend(AX) -- AX is UNCHANGED
	//	//	neg	eax		; the whole 32-bit register, whose upper half is 0
	//
	// `cwd` writes DX only. AX is unchanged, and EAX's upper half is still the
	// zero `movzx` put there and no 32-bit instruction touches it, so what the
	// caller receives is the **zero extended** 16-bit answer, not a sign
	// extended one. Verified against the real instructions over 75,108,864
	// parameter pairs.
	unsigned ax = (unsigned)(unsigned short)param1;
	unsigned prod = (unsigned)(int)(short)param1 * (unsigned)(int)(short)distance;
	unsigned dx = (prod >> 16) & 0xFFFFu;
	unsigned cf = (prod & 0xFFFFu) >> 15;
	ax = ((prod << 1) & 0xFFFFu);
	dx = ((dx << 1) | cf) & 0xFFFFu;
	ax = (((dx & 0xFFu) << 8) | ((ax >> 8) & 0xFFu)) & 0xFFFFu;
	int result = (int)ax;
	result = -result;
	return(result);
}
inline void Move_Point(short &x, short &y, register DirType dir, unsigned short distance)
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
	distance = distance;		// Keep LINT quiet.

#ifdef OBSOLETE
	/*
	**	Calculate and add in the X component of the move.
	*/
	_AX = CosTable[dir];
	asm imul word ptr distance
	asm shl ax,1
	asm rcl dx,1
	asm mov al,ah
	asm mov ah,dl
	_DX = _AX;
	x += _DX;
#else
	//
	// Have to declare table as unsigned otherwise MSVC complains, but we need to treat the actual values as signed.
	//
	static const char *_cos_table = (char*)&CosTable[0];
	x += calcx(_cos_table[dir], distance);
#endif
//	asm add [word ptr start],ax

#ifdef OBSOLETE
	/*
	**	Calculate and add in the Y component of the move.
	*/
	_AX = SinTable[dir];
	asm imul word ptr distance
	asm shl ax,1
	asm rcl dx,1
	asm mov al,ah
	asm mov ah,dl
	asm neg ax				// Subtraction needed because of inverted sine table.
	_DX = _AX;
	y += _DX;
#else
	//
	// Have to declare table as unsigned otherwise MSVC complains, but we need to treat the actual values as signed.
	//
	static const char *_sin_table = (char*)&SinTable[0];
	y += calcy(_sin_table[dir], distance);
#endif
//	asm add [word ptr start+2],ax

}

/* `COORD.CPP` Coord_Move/Coord_Scatter, shipped bodies. */
inline COORDINATE Coord_Move(COORDINATE start, DirType dir, unsigned short distance)
{
	Move_Point(*(short *)&start, *(((short *)&start)+1), dir, distance);
	return(start);
}

inline COORDINATE Coord_Scatter(COORDINATE coord, unsigned distance, bool lock=false)
{
	COORDINATE	newcoord;
	newcoord = Coord_Move(coord, (DirType)Random_Pick(DIR_N, DIR_MAX), (unsigned short)distance);
	if (newcoord & HIGH_COORD_MASK) newcoord = coord;
	if (lock) {
		newcoord = Coord_Snap(newcoord);
	}
	return(newcoord);
}

inline LEPTON Coord_XLepton(COORDINATE coord)
{
	return ((LEPTON)(coord & 0xFFU));
}

inline LEPTON Coord_YLepton(COORDINATE coord)
{
	return ((LEPTON)((coord >> 16) & 0xFFU));
}

/* `CONST.CPP`'s table, transcribed (coordstub spelling). */
static unsigned char const Pixel2Lepton[24] = {
	0x00,0x0B,0x15,0x20,0x2B,0x35,0x40,0x4B,
	0x55,0x60,0x6B,0x75,0x80,0x8B,0x95,0xA0,
	0xAB,0xB5,0xC0,0xCB,0xD5,0xE0,0xEB,0xF5
};

/* `COORD.CPP` Coord_Spillage_List(maxsize), shipped body. */
inline short const * Coord_Spillage_List(COORDINATE coord, int maxsize)
{
	static short const _MoveSpillage[(int)FACING_COUNT+1][5] = {
		{0, -MAP_CELL_W, REFRESH_EOL, 0, 0},						// N
		{0, -MAP_CELL_W, 1, -(MAP_CELL_W-1), REFRESH_EOL},		// NE
		{0, 1, REFRESH_EOL, 0, 0},										// E
		{0, 1, MAP_CELL_W, MAP_CELL_W+1, REFRESH_EOL},			// SE
		{0, MAP_CELL_W, REFRESH_EOL, 0, 0},							// S
		{0, -1, MAP_CELL_W, MAP_CELL_W-1, REFRESH_EOL},			// SW
		{0, -1, REFRESH_EOL, 0, 0},									// W
		{0, -1, -MAP_CELL_W, -(MAP_CELL_W+1), REFRESH_EOL},	// NW
		{0, REFRESH_EOL, 0, 0, 0}										// non-moving.
	};
	static short _manual[10];
//;	00 = on axis
//;	01 = below axis
//;	10 = above axis
//;	11 = undefined
	static signed char const _SpillTable[16]	= {8,6,2,-1,0,7,1,-1,4,5,3,-1,-1,-1,-1,-1};
	int	index=0;
	int	x,y;

	/*
	**	For mondo-enourmo-gigundo objects, use a prebuilt mammoth table
	**	that covers a 5x5 square region.
	*/
	if (maxsize > ICON_PIXEL_W * 2) {
		static short const _gigundo[] = {
			-((2*MAP_CELL_W)-2),-((2*MAP_CELL_W)-1),-((2*MAP_CELL_W)),-((2*MAP_CELL_W)+1),-((2*MAP_CELL_W)+2),
			-((1*MAP_CELL_W)-2),-((1*MAP_CELL_W)-1),-((1*MAP_CELL_W)),-((1*MAP_CELL_W)+1),-((1*MAP_CELL_W)+2),
			-((0*MAP_CELL_W)-2),-((0*MAP_CELL_W)-1),-((0*MAP_CELL_W)),-((0*MAP_CELL_W)+1),-((0*MAP_CELL_W)+2),
			((1*MAP_CELL_W)-2),((1*MAP_CELL_W)-1),((1*MAP_CELL_W)),((1*MAP_CELL_W)+1),((1*MAP_CELL_W)+2),
			+((2*MAP_CELL_W)-2),+((2*MAP_CELL_W)-1),+((2*MAP_CELL_W)),+((2*MAP_CELL_W)+1),+((2*MAP_CELL_W)+2),
			REFRESH_EOL
		};
		return(&_gigundo[0]);
	}

	/*
	**	For very large objects, build the overlap list by hand. This is time consuming, but
	**	not nearly as time consuming as drawing even a single cell unnecessarily.
	*/
	if (maxsize > ICON_PIXEL_W) {
		maxsize = min(maxsize, (ICON_PIXEL_W*2))/2;

		x = (ICON_PIXEL_W * Coord_XLepton(coord)) / ICON_LEPTON_W;
		y = (ICON_PIXEL_H * Coord_YLepton(coord)) / ICON_LEPTON_H;
		int left = x-maxsize;
		int right = x+maxsize;
		int top = y-maxsize;
		int bottom = y+maxsize;

		_manual[index++] = 0;
		if (left < 0) _manual[index++] = -1;
		if (right >= ICON_PIXEL_W) _manual[index++] = 1;
		if (top < 0) _manual[index++] = -MAP_CELL_W;
		if (bottom >= ICON_PIXEL_H) _manual[index++] = MAP_CELL_W;
		if (left < 0 && top < 0) _manual[index++] = -(MAP_CELL_W+1);
		if (right >= ICON_PIXEL_W && bottom >= ICON_PIXEL_H) _manual[index++] = MAP_CELL_W+1;
		if (left < 0 && bottom >= ICON_PIXEL_H) _manual[index++] = MAP_CELL_W-1;
		if (right >= ICON_PIXEL_H && top < 0) _manual[index++] = -(MAP_CELL_W-1);
		_manual[index] = REFRESH_EOL;
		return(&_manual[0]);
	}

	/*
	**	Determine the number of leptons "leeway" allowed this unit.
	*/
	int posval = Pixel2Lepton[(ICON_PIXEL_W-maxsize)/2];

	x = Coord_XLepton(coord) - 0x0080;
	y = Coord_YLepton(coord) - 0x0080;
	if (y > posval) index |= 0x08;			// Spilling South.
	if (y < -posval) index |= 0x04;			// Spilling North.
	if (x > posval) index |= 0x02;			// Spilling East.
	if (x < -posval) index |= 0x01;			// Spilling West.

	return(&_MoveSpillage[_SpillTable[index]][0]);
}

/* Process-wide state the unit reads. */
extern int Frame;
extern bool GameActive;
extern int ScenarioInit;
extern int RandomPickCalls;

/* `RULES.H` Rule, narrowed to the reached fields (fixture values). */
struct RulesStub {
	int HomingScatter;
	int BallisticScatter;
	int Gravity;
	int AtomDamage;
	int DropZoneRadius;
	RulesStub(void) : HomingScatter(0), BallisticScatter(0), Gravity(0), AtomDamage(0), DropZoneRadius(0) {}
};
extern RulesStub Rule;

/* `SESSION.H` Session, narrowed to Type. */
struct SessionStub {
	GameType Type;
	SessionStub(void) : Type(GAME_NORMAL) {}
};
extern SessionStub Session;

class HouseClass;
extern HouseClass * PlayerPtr;

/* Forward declarations. */
class AbstractClass;
class AbstractTypeClass;
class ObjectTypeClass;
class ObjectClass;
class TechnoClass;
class InfantryClass;
class UnitClass;
class VesselClass;
class BuildingClass;
class AircraftClass;
class BulletClass;
class AnimClass;
class CellClass;
class BulletTypeClass;
class TechnoTypeClass;
class InfantryTypeClass;
class BuildingTypeClass;
class AnimTypeClass;
class OverlayTypeClass;
class HouseTypeClass;
class Straw;
class Pipe;
class FileClass;

/* Target resolution over the fixture registry (stub cpp). */
void Stub_RegisterObject(ObjectClass * obj);
void Stub_UnregisterObject(ObjectClass * obj);
void Stub_ResetRegistry(void);
ObjectClass * As_Object(TARGET target, bool check_active = true);
AircraftClass * As_Aircraft(TARGET target, bool check_active = true);
VesselClass * As_Vessel(TARGET target, bool check_active = true);
AnimClass * As_Animation(TARGET target, bool check_active = true);
BuildingClass * As_Building(TARGET target, bool check_active = true);
bool Target_Legal(TARGET target);
COORDINATE As_Coord(TARGET target);
TARGET As_Target(CELL cell);
TARGET As_Target(COORDINATE coord);
inline int Distance(TARGET target1, TARGET target2)
{
	return(Distance(As_Coord(target1), As_Coord(target2)));
}
void Shorten_Attached_Anims(ObjectClass * obj);

/* `ABSTRACT.H`'s AbstractTypeClass, narrowed to the ID the target packers use. */
class AbstractTypeClass {
	public:
		int ID;
		RTTIType RTTI;
		AbstractTypeClass(void) : ID(0), RTTI(RTTI_NONE) {}
		AbstractTypeClass(NoInitClass const &) : ID(0), RTTI(RTTI_NONE) {}
};

/* `TYPE.H`'s ObjectTypeClass, narrowed to the reached surface: GraphicName,
** IsFootprint/IsSentient (Object AI/Unlimbo), and the Get_Image_Data /
** Coord_Fixup fixtures. */
class ObjectTypeClass : public AbstractTypeClass {
	public:
		char GraphicName[16];
		unsigned IsFootprint:1;
		unsigned IsSentient:1;
		void const * ImageData;
		COORDINATE FixupCoord;

		ObjectTypeClass(void) : GraphicName(), IsFootprint(0), IsSentient(0), ImageData(0), FixupCoord(0) { GraphicName[0] = '\0'; }
		ObjectTypeClass(NoInitClass const &) : GraphicName(), IsFootprint(0), IsSentient(0), ImageData(0), FixupCoord(0) { GraphicName[0] = '\0'; }
		virtual ~ObjectTypeClass(void) {}
		void const * Get_Image_Data(void) const {return(ImageData);};
		COORDINATE Coord_Fixup(COORDINATE coord) const {return(FixupCoord != 0 ? FixupCoord : coord);};
};

/* `TYPE.H`'s TechnoTypeClass, narrowed. */
class TechnoTypeClass : public ObjectTypeClass {
	public:
		TechnoTypeClass(void) : ObjectTypeClass() {}
		TechnoTypeClass(NoInitClass const & x) : ObjectTypeClass(x) {}
};

/* `TYPE.H`'s InfantryTypeClass, narrowed to IsDog/Speed. */
class InfantryTypeClass : public TechnoTypeClass {
	public:
		unsigned IsDog:1;
		SpeedType Speed;
		InfantryTypeClass(void) : TechnoTypeClass(), IsDog(0), Speed(SPEED_NONE) {}
};

/* `TYPE.H`'s BuildingTypeClass, narrowed to Width/Height (Abstract Distance). */
class BuildingTypeClass : public TechnoTypeClass {
	public:
		int WidthVal;
		int HeightVal;
		BuildingTypeClass(void) : TechnoTypeClass(), WidthVal(0), HeightVal(0) {}
		int Width(void) const {return(WidthVal);};
		int Height(void) const {return(HeightVal);};
};

/* `TYPE.H`'s BulletTypeClass, narrowed to the reached fields. Bitfields are
** the shipped spellings. */
class BulletTypeClass : public ObjectTypeClass {
	public:
		unsigned IsHigh:1;
		unsigned IsShadow:1;
		unsigned IsArcing:1;
		unsigned IsDropping:1;
		unsigned IsInvisible:1;
		unsigned IsProximityArmed:1;
		unsigned IsFlameEquipped:1;
		unsigned IsFueled:1;
		unsigned IsFaceless:1;
		unsigned IsInaccurate:1;
		unsigned IsTranslucent:1;
		unsigned IsAntiAircraft:1;
		unsigned IsAntiGround:1;
		unsigned IsAntiSub:1;
		unsigned IsDegenerate:1;
		unsigned IsSubSurface:1;
		unsigned IsParachuted:1;
		unsigned IsGigundo:1;
		BulletType Type;
		unsigned char ROT;
		int Arming;
		int Tumble;

		BulletTypeClass(void)
			: ObjectTypeClass(), IsHigh(0), IsShadow(0), IsArcing(0), IsDropping(0),
			  IsInvisible(0), IsProximityArmed(0), IsFlameEquipped(0), IsFueled(0),
			  IsFaceless(0), IsInaccurate(0), IsTranslucent(0), IsAntiAircraft(0),
			  IsAntiGround(0), IsAntiSub(0), IsDegenerate(0), IsSubSurface(0),
			  IsParachuted(0), IsGigundo(0), Type(BULLET_NONE), ROT(0), Arming(0), Tumble(0) {}
		BulletTypeClass(NoInitClass const & x)
			: ObjectTypeClass(x), IsHigh(0), IsShadow(0), IsArcing(0), IsDropping(0),
			  IsInvisible(0), IsProximityArmed(0), IsFlameEquipped(0), IsFueled(0),
			  IsFaceless(0), IsInaccurate(0), IsTranslucent(0), IsAntiAircraft(0),
			  IsAntiGround(0), IsAntiSub(0), IsDegenerate(0), IsSubSurface(0),
			  IsParachuted(0), IsGigundo(0), Type(BULLET_NONE), ROT(0), Arming(0), Tumble(0) {}
};

/* `TYPE.H`'s AnimTypeClass, shipped field surface (DimensionData only
** exists under PARTIAL in the unit, which shipped defines leave off). */
class AnimTypeClass : public ObjectTypeClass {
	public:
		unsigned IsNormalized:1;
		unsigned IsGroundLayer:1;
		unsigned IsTranslucent:1;
		unsigned IsWhiteTrans:1;
		unsigned IsFlameThrower:1;
		unsigned IsScorcher:1;
		unsigned IsCraterForming:1;
		unsigned IsSticky:1;
		unsigned IsTheater:1;
		AnimType Type;
		int Size;
		int Biggest;
		fixed Damage;
		int Delay;
		int Start;
		int LoopStart;
		int LoopEnd;
		int Stages;
		int Loops;
		VocType Sound;
		AnimType ChainTo;
		int VirtualStages;
		int VirtualScale;
		char const * VirtualName;
		AnimType VirtualAnim;
		char const * IniName;
		void const * Get_Image_Data(void) const {return(ImageData);};
		AnimTypeClass(void) : ObjectTypeClass(), IsNormalized(0), IsGroundLayer(0), IsTranslucent(0),
			IsWhiteTrans(0), IsFlameThrower(0), IsScorcher(0), IsCraterForming(0), IsSticky(0),
			IsTheater(0), Type(ANIM_NONE), Size(0), Biggest(0), Damage(0), Delay(0), Start(0),
			LoopStart(0), LoopEnd(0), Stages(0), Loops(1), Sound(VOC_NONE), ChainTo(ANIM_NONE),
			VirtualStages(-1), VirtualScale(0x100), VirtualName(0), VirtualAnim(ANIM_NONE), IniName(0) {}
		static AnimTypeClass & As_Reference(AnimType type);
};

/* `TYPE.H`'s OverlayTypeClass, narrowed to IsHigh. */
class OverlayTypeClass : public ObjectTypeClass {
	public:
		unsigned IsHigh:1;
		OverlayType Type;
		OverlayTypeClass(void) : ObjectTypeClass(), IsHigh(0), Type(OVERLAY_NONE) {}
		static OverlayTypeClass & As_Reference(OverlayType type);
};

/* `HOUSE.H`'s HouseTypeClass/HouseClass, narrowed to the reached surface. */
class HouseTypeClass {
	public:
		HousesType House;
		HouseTypeClass(void) : House(HOUSE_NONE) {}
		HouseTypeClass(HousesType house) : House(house) {}
};

class HouseClass {
	public:
		HouseTypeClass * Class;
		unsigned IsHuman:1;
		unsigned IsGPSActive:1;
		unsigned IsVisionary:1;
		void const * RemapTableValue;
		HouseClass(void) : Class(0), IsHuman(0), IsGPSActive(0), IsVisionary(0), RemapTableValue(0) {}
		void const * Remap_Table(bool forced=false) const {(void)forced; return(RemapTableValue);};
		static HouseClass * As_Pointer(HousesType house);
};

/* `FACING.H`'s FacingClass, shipped bodies. */
class FacingClass
{
	public:
		FacingClass(void) : CurrentFacing(DIR_N), DesiredFacing(DIR_N) {};
		FacingClass(DirType dir) : CurrentFacing(dir), DesiredFacing(dir) {};
		FacingClass(NoInitClass const & ) : CurrentFacing(DIR_N), DesiredFacing(DIR_N) {};

		operator DirType (void) const {return(CurrentFacing);};

		DirType Current(void) const {return(CurrentFacing);};
		DirType Desired(void) const {return(DesiredFacing);};

		int Set_Desired(DirType facing) {
			if (DesiredFacing != facing) {
				DesiredFacing = facing;
				return(true);
			}
			return(false);
		};
		int Set_Current(DirType facing) {
			if (CurrentFacing != facing) {
				CurrentFacing = facing;
				return(true);
			}
			return(false);
		};

		void Set(DirType facing) {
			Set_Current(facing);
			Set_Desired(facing);
		};

		DirType Get(void) const { return CurrentFacing; }

		int Is_Rotating(void) const {return (DesiredFacing != CurrentFacing);};
		int Difference(void) const {return (int)(signed char)((int)DesiredFacing - (int)CurrentFacing);}
		int Difference(DirType facing) const {return (int)(signed char)((int)facing - (int)CurrentFacing);}
		int Rotation_Adjust(int rate) {
			if (Is_Rotating()) {
				rate = min(rate, 127);
				DirType oldfacing = CurrentFacing;
				int diff = Difference();
				if (ABS(diff) < rate) {
					CurrentFacing = DesiredFacing;
				} else {
					if (diff < 0) {
						CurrentFacing = (DirType)(CurrentFacing - (DirType)rate);
					} else {
						CurrentFacing = (DirType)(CurrentFacing + (DirType)rate);
					}
				}
				return(Dir_To_32(CurrentFacing) != Dir_To_32(oldfacing));
			}
			return(false);
		};

	private:
		DirType CurrentFacing;
		DirType DesiredFacing;
};

/* `CELL.H`'s CellClass, narrowed to the reached surface. Land_Type is the
** shipped inline; the rest are fixture fields + recorders. */
class CellClass {
	public:
		OverlayType Overlay;
		unsigned char OverlayData;
		LandType Land;
		LandType OverrideLand;
		bool IsVisible;
		bool BridgeHere;
		bool BuildingHere;
		TechnoClass * TechnoFixture;
		int ThreatAdjustCalls;
		int LastThreat;
		HousesType LastThreatHouse;
		int TiberiumLevel;
		int ReduceTiberiumCalls;

		CellClass(void)
			: Overlay(OVERLAY_NONE), OverlayData(0), Land(LAND_CLEAR), OverrideLand(LAND_NONE),
			  IsVisible(false), BridgeHere(false), BuildingHere(false), TechnoFixture(0),
			  ThreatAdjustCalls(0), LastThreat(0), LastThreatHouse(HOUSE_NONE),
			  TiberiumLevel(0), ReduceTiberiumCalls(0) {}

		LandType Land_Type(void) const {return((OverrideLand != LAND_NONE) ? OverrideLand : Land);};
		TechnoClass * Cell_Techno(int x=0, int y=0) const {(void)x; (void)y; return(TechnoFixture);};
		bool Is_Bridge_Here(void) const {return(BridgeHere);};
		bool Cell_Building(void) const {return(BuildingHere);};
		void Adjust_Threat(HousesType house, int threat) {ThreatAdjustCalls++; LastThreat = threat; LastThreatHouse = house;};
		void Reduce_Tiberium(int amount) {ReduceTiberiumCalls++; TiberiumLevel -= amount; if (TiberiumLevel < 0) TiberiumLevel = 0;};
};

extern CellClass StubMapCells[MAP_CELL_TOTAL];

/* `RADAR.H`/`DISPLAY.H`/`MAP.H` narrowed to one recorder hierarchy:
** RadarClass (Flag_To_Redraw, Radar_Activate/Is_Radar_Active) ->
** DisplayClass (Map_Cell, Refresh_Cells, Remove, Submit, Coord_To_Pixel,
** shadow statics) -> MapClass (Nearby_Location, Sight_From,
** Closest_Free_Spot, Place_Down/Pick_Up/Overlap_*, cell access). */
class RadarClass {
	public:
		bool RadarActive;
		int RadarActivateCalls;
		int FlagToRedrawCalls;
		bool LastFlagComplete;
		RadarClass(void) : RadarActive(false), RadarActivateCalls(0), FlagToRedrawCalls(0), LastFlagComplete(false) {}
		bool Radar_Activate(int control) {RadarActivateCalls++; if (control) RadarActive = true; return(RadarActive);};
		bool Is_Radar_Active(void) {return(RadarActive);};
		void Flag_To_Redraw(bool complete=false) {FlagToRedrawCalls++; LastFlagComplete = complete;};
};

class DisplayClass : public RadarClass {
	public:
		int MapCellCalls;
		CELL LastMapCell;
		int RefreshCalls;
		CELL LastRefreshCell;
		int RemoveCalls;
		ObjectClass const * LastRemoveObj;
		LayerType LastRemoveLayer;
		int SubmitCalls;
		ObjectClass const * LastSubmitObj;
		LayerType LastSubmitLayer;
		bool CoordToPixelResult;
		int PixelX;
		int PixelY;
		int CoordToPixelCalls;

		static unsigned char FadingShade[256];
		static unsigned char UnitShadow[256];
		static unsigned char TranslucentTable[256];
		static unsigned char WhiteTranslucentTable[256];

		DisplayClass(void)
			: RadarClass(), MapCellCalls(0), LastMapCell(0), RefreshCalls(0), LastRefreshCell(0),
			  RemoveCalls(0), LastRemoveObj(0), LastRemoveLayer(LAYER_NONE),
			  SubmitCalls(0), LastSubmitObj(0), LastSubmitLayer(LAYER_NONE),
			  CoordToPixelResult(true), PixelX(0), PixelY(0), CoordToPixelCalls(0) {}

		bool Map_Cell(CELL cell, HouseClass * house, bool check_radar_spied = true, bool and_for_allies = true)
		{
			(void)house; (void)check_radar_spied; (void)and_for_allies;
			MapCellCalls++; LastMapCell = cell; return(true);
		};
		void Refresh_Cells(CELL cell, short const * list)
		{
			(void)list;
			RefreshCalls++; LastRefreshCell = cell;
		};
		void Remove(ObjectClass const * object, LayerType layer)
		{
			RemoveCalls++; LastRemoveObj = object; LastRemoveLayer = layer;
		};
		void Submit(ObjectClass const * object, LayerType layer)
		{
			SubmitCalls++; LastSubmitObj = object; LastSubmitLayer = layer;
		};
		bool Coord_To_Pixel(COORDINATE coord, int & x, int & y)
		{
			(void)coord;
			CoordToPixelCalls++; x = PixelX; y = PixelY; return(CoordToPixelResult);
		};
};

class MapClass : public DisplayClass {
	public:
		CELL NearbyResult;
		int NearbyCalls;
		CELL LastNearbyCell;
		int SightCalls;
		CELL LastSightCell;
		int LastSightRange;
		HouseClass * LastSightHouse;
		bool LastSightIncremental;
		COORDINATE ClosestResult;
		int ClosestCalls;
		int PlaceDownCalls;
		int PickUpCalls;
		int OverlapUpCalls;
		int OverlapDownCalls;

		MapClass(void)
			: DisplayClass(), NearbyResult(0), NearbyCalls(0), LastNearbyCell(0),
			  SightCalls(0), LastSightCell(0), LastSightRange(0), LastSightHouse(0), LastSightIncremental(false), ClosestResult(0), ClosestCalls(0),
			  PlaceDownCalls(0), PickUpCalls(0), OverlapUpCalls(0), OverlapDownCalls(0) {}

		CellClass & operator[](COORDINATE coord)
		{
			return(StubMapCells[(unsigned short)Coord_Cell(coord) & 0x3FFF]);
		};
		CellClass const & operator[](COORDINATE coord) const
		{
			return(StubMapCells[(unsigned short)Coord_Cell(coord) & 0x3FFF]);
		};
		CellClass & operator[](CELL cell)
		{
			return(StubMapCells[(unsigned short)cell & 0x3FFF]);
		};
		CellClass const & operator[](CELL cell) const
		{
			return(StubMapCells[(unsigned short)cell & 0x3FFF]);
		};

		CELL Nearby_Location(CELL cell, SpeedType speed, int zone=-1, int check=0, bool checkflagged=false, int locationmod=0) const
		{
			(void)speed; (void)zone; (void)check; (void)checkflagged; (void)locationmod;
			((MapClass *)this)->NearbyCalls++;
			((MapClass *)this)->LastNearbyCell = cell;
			return(((MapClass *)this)->NearbyResult);
		};
		void Sight_From(CELL cell, int sightrange, HouseClass * house, bool incremental=false)
		{
			SightCalls++;
			LastSightCell = cell; LastSightRange = sightrange;
			LastSightHouse = house; LastSightIncremental = incremental;
		};
		COORDINATE Closest_Free_Spot(COORDINATE coord, bool any=false) const
		{
			(void)coord; (void)any;
			((MapClass *)this)->ClosestCalls++;
			return(((MapClass *)this)->ClosestResult);
		};
		void Place_Down(CELL cell, ObjectClass * object) {(void)cell; (void)object; PlaceDownCalls++;};
		void Pick_Up(CELL cell, ObjectClass * object) {(void)cell; (void)object; PickUpCalls++;};
		void Overlap_Down(CELL cell, ObjectClass * object) {(void)cell; (void)object; OverlapDownCalls++;};
		void Overlap_Up(CELL cell, ObjectClass * object) {(void)cell; (void)object; OverlapUpCalls++;};
};

extern MapClass Map;

/* Logic list recorder (`EXTERNS.H` Logic), narrowed to Count/[]/Submit/Delete. */
struct LogicStub {
	ObjectClass * Items[64];
	int CountVal;
	int SubmitCalls;
	int DeleteCalls;
	LogicStub(void) : Items(), CountVal(0), SubmitCalls(0), DeleteCalls(0) {}
	int Count(void) const {return(CountVal);};
	ObjectClass * operator[](int index) const {return(Items[index]);};
	void Submit(ObjectClass * obj) {SubmitCalls++; if (CountVal < 64) Items[CountVal++] = obj;};
	void Delete(ObjectClass * obj) {DeleteCalls++; for (int i = 0; i < CountVal; i++) { if (Items[i] == obj) { for (int j = i+1; j < CountVal; j++) Items[j-1] = Items[j]; CountVal--; break; } }};
};
extern LogicStub Logic;

/* `ABSTRACT.H`'s AbstractClass, narrowed (de-virtualised): the shipped
** inline surface verbatim. Distance(TARGET) is defined after BuildingClass. */
class AbstractClass
{
	public:
		RTTIType RTTI;
		int ID;
		COORDINATE Coord;
		int Height;
		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;

		AbstractClass(RTTIType rtti, int id) : RTTI(rtti), ID(id), Coord(0xFFFFFFFFU), Height(0) {};
		AbstractClass(NoInitClass const & x) : RTTI(RTTI_NONE), ID(0), Coord(0), Height(0), IsActive(0), IsRecentlyCreated(0) {(void)x;};
		virtual ~AbstractClass(void) {};

		char const * Name(void) const {return("");}
		HousesType Owner(void) const {return HOUSE_NONE;};
		TARGET As_Target(void) const {return(Build_Target(RTTI, ID));};
		RTTIType What_Am_I(void) const {return(RTTI);};

		COORDINATE Center_Coord(void) const {return Coord;};
		COORDINATE Target_Coord(void) const {return Coord;};

		DirType Direction(AbstractClass const * object) const {return ::Direction(Center_Coord(), object->Target_Coord());};
		DirType Direction(COORDINATE coord) const {return ::Direction(Center_Coord(), coord);};
		DirType Direction(TARGET target) const {return ::Direction(Center_Coord(), As_Coord(target));};
		DirType Direction(CELL cell) const {return ::Direction(Coord_Cell(Center_Coord()), cell);};
		int Distance(TARGET target) const;
		int Distance(COORDINATE coord) const {return ::Distance(Center_Coord(), coord);};
		int Distance(AbstractClass const * object) const {return ::Distance(Center_Coord(), object->Target_Coord());};

		MoveType Can_Enter_Cell(CELL , FacingType = FACING_NONE) const {return MOVE_OK;};

		void AI(void) {};

		void Set_Active(void) {IsActive = true; IsRecentlyCreated = true;}
};

/* `OBJECT.H`'s ObjectClass, narrowed (de-virtualised). Shipped bodies for
** In_Which_Layer/Target_Coord/Center_Coord/Sort_Y, the falling branch of
** AI, and the Mark/Limbo/Unlimbo state transitions; recorders for the
** selection/hidden/per-cell/damage surface. Next/Trigger dropped. */
class ObjectClass : public AbstractClass
{
	public:
		unsigned IsDown:1;
		unsigned IsToDamage:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
		unsigned IsSelected:1;
		unsigned int IsSelectedMask;
		unsigned IsAnimAttached:1;
		unsigned IsFalling:1;
		int Riser;
		short Strength;

		/* Recorder/fixture surface (stub only). */
		ObjectTypeClass StubTypeObj;
		MoveType EnterCellResult;
		ResultType DamageResult;
		int MarkCalls;
		int MarkForRedrawCalls;
		int LimboCalls;
		int UnlimboCalls;
		int DetachAllCalls;
		int UnselectAllCalls;
		int HiddenCalls;
		int PerCellCalls;
		PCPType LastPerCell;
		int FireOutCalls;
		int SelectCalls;
		int TakeDamageCalls;
		int LastDamage;
		WarheadType LastDamageWarhead;
		TechnoClass * LastDamageSource;

		enum {FLIGHT_LEVEL=256};

		ObjectClass(RTTIType rtti, int id)
			: AbstractClass(rtti, id), IsDown(0), IsToDamage(0), IsToDisplay(0), IsInLimbo(0),
			  IsSelected(0), IsSelectedMask(0), IsAnimAttached(0), IsFalling(0), Riser(0), Strength(0),
			  StubTypeObj(), EnterCellResult(MOVE_OK), DamageResult(RESULT_NONE),
			  MarkCalls(0), MarkForRedrawCalls(0), LimboCalls(0), UnlimboCalls(0), DetachAllCalls(0),
			  UnselectAllCalls(0), HiddenCalls(0), PerCellCalls(0), LastPerCell(PCP_START),
			  FireOutCalls(0), SelectCalls(0), TakeDamageCalls(0), LastDamage(0),
			  LastDamageWarhead(WARHEAD_NONE), LastDamageSource(0) {};
		ObjectClass(NoInitClass const & x)
			: AbstractClass(x), IsDown(0), IsToDamage(0), IsToDisplay(0), IsInLimbo(0),
			  IsSelected(0), IsSelectedMask(0), IsAnimAttached(0), IsFalling(0), Riser(0), Strength(0),
			  StubTypeObj(x), EnterCellResult(MOVE_OK), DamageResult(RESULT_NONE),
			  MarkCalls(0), MarkForRedrawCalls(0), LimboCalls(0), UnlimboCalls(0), DetachAllCalls(0),
			  UnselectAllCalls(0), HiddenCalls(0), PerCellCalls(0), LastPerCell(PCP_START),
			  FireOutCalls(0), SelectCalls(0), TakeDamageCalls(0), LastDamage(0),
			  LastDamageWarhead(WARHEAD_NONE), LastDamageSource(0) {};
		virtual ~ObjectClass(void) {};

		bool Is_Infantry(void) const {return(RTTI == RTTI_INFANTRY);};
		bool Is_Foot(void) const {return(RTTI == RTTI_INFANTRY || RTTI == RTTI_UNIT || RTTI == RTTI_VESSEL || RTTI == RTTI_AIRCRAFT);};
		bool Is_Techno(void) const {return(RTTI == RTTI_BUILDING || RTTI == RTTI_UNIT || RTTI == RTTI_INFANTRY || RTTI == RTTI_VESSEL || RTTI == RTTI_AIRCRAFT);};

		void const * Get_Image_Data(void) const {return(Class_Of().Get_Image_Data());};
		ObjectTypeClass const & Class_Of(void) const {return(StubTypeObj);};

		LayerType In_Which_Layer(void) const {
			if (Height < (FLIGHT_LEVEL - (FLIGHT_LEVEL/3))) {
				return(LAYER_GROUND);
			}
			return(LAYER_TOP);
		};

		COORDINATE Target_Coord(void) const {
			return(Coord_Add(XY_Coord(0, (LEPTON)(short)-Height), Center_Coord()));
		};
		COORDINATE Center_Coord(void) const {return(Coord);};
		COORDINATE Render_Coord(void) const {return(Center_Coord());};
		COORDINATE Sort_Y(void) const {return(Coord);};

		MoveType Can_Enter_Cell(CELL , FacingType = FACING_NONE) const {return(EnterCellResult);};

		void Mark_For_Redraw(void) {MarkForRedrawCalls++; IsToDisplay = true;};

		bool Mark(MarkType mark);

		void Unselect_All_Players(void) {UnselectAllCalls++; IsSelected = false; IsSelectedMask = 0;};
		void Detach_All(bool all=true) {(void)all; DetachAllCalls++;};
		void Hidden(void) {HiddenCalls++;};
		void Per_Cell_Process(PCPType pcp) {PerCellCalls++; LastPerCell = pcp;};
		void Fire_Out(void) {FireOutCalls++;};
		bool Select(bool allow_mixed = false) {(void)allow_mixed; SelectCalls++; return(true);};

		ResultType Take_Damage(int & damage, int distance, WarheadType warhead, TechnoClass * source=0, bool forced=false) {
			(void)distance; (void)forced;
			TakeDamageCalls++; LastDamage = damage; LastDamageWarhead = warhead; LastDamageSource = source;
			Strength = (short)(Strength - damage);
			return(DamageResult);
		};

		bool Limbo(void) {
			LimboCalls++;
			if (GameActive && !IsInLimbo) {
				Unselect_All_Players();
				Detach_All();
				Mark(MARK_UP);
				Map.Remove(this, In_Which_Layer());
				if (Class_Of().IsSentient) {
					Logic.Delete(this);
				}
				Hidden();
				IsInLimbo = true;
				IsToDisplay = false;
				return(true);
			}
			return(false);
		};

		bool Unlimbo(COORDINATE coord, DirType facing = DIR_N) {
			(void)facing;
			UnlimboCalls++;
			if (GameActive && IsInLimbo && !IsDown) {
				if (ScenarioInit || Can_Enter_Cell(Coord_Cell(coord), FACING_NONE) == MOVE_OK) {
					IsInLimbo = false;
					IsToDisplay = false;
					Coord = Class_Of().Coord_Fixup(coord);
					if (Mark(MARK_DOWN)) {
						if (IsActive) {
							if (In_Which_Layer() != LAYER_NONE) {
								Map.Submit(this, In_Which_Layer());
							}
							if (Class_Of().IsSentient) {
								Logic.Submit(this);
							}
						}
						return(true);
					}
				}
			}
			return(false);
		};

		void Detach(TARGET target, bool all=true) {(void)target; (void)all;};

		void Draw_It(int x, int y, WindowNumberType window) const {(void)x; (void)y; (void)window;};

		bool Render(bool forced) const {
			int	x, y;
			COORDINATE coord = Render_Coord();
			if ((forced || IsToDisplay) && IsDown && !IsInLimbo) {
				const_cast<ObjectClass*>(this)->IsToDisplay = false;
				if (Map.Coord_To_Pixel(coord, x, y)) {
					Draw_It(x, y, WINDOW_TACTICAL);
					return(true);
				}
			}
			return(false);
		};

		void AI(void) {
			if (IsFalling) {
				LayerType layer = In_Which_Layer();
				Height += Riser;
				if (Height <= 0) {
					Height = 0;
					IsFalling = false;
					Per_Cell_Process(PCP_END);
					Shorten_Attached_Anims(this);
				}
				if (IsAnimAttached) {
					Riser -= 1;
					Riser = max(Riser, -3);
				} else {
					Riser -= Rule.Gravity;
					Riser = max(Riser, -100);
				}
				if (layer != In_Which_Layer()) {
					Map.Remove(this, layer);
					Map.Submit(this, In_Which_Layer());
					if (Class_Of().IsFootprint) {
						if (In_Which_Layer() == LAYER_GROUND) {
							Map.Place_Down(Coord_Cell(Center_Coord()), this);
						} else {
							Map.Pick_Up(Coord_Cell(Center_Coord()), this);
						}
					}
				}
			}
		};
};

/* `TECHNO.H`'s TechnoClass, narrowed to House/Type/Risk/Owner. */
class TechnoClass : public ObjectClass {
	public:
		HouseClass * House;
		TechnoTypeClass * Type;
		int RiskValue;

		TechnoClass(void) : ObjectClass(RTTI_UNIT, 0), House(0), Type(0), RiskValue(0) {}
		TechnoClass(RTTIType rtti, int id) : ObjectClass(rtti, id), House(0), Type(0), RiskValue(0) {}
		TechnoClass(NoInitClass const & x) : ObjectClass(x), House(0), Type(0), RiskValue(0) {}

		TechnoTypeClass const & Class_Of(void) const {return(*Type);};
		HousesType Owner(void) const {return(House && House->Class) ? House->Class->House : HOUSE_NONE;};
		int Risk(void) const {return(RiskValue);};
};


/* ObjectClass::Mark, narrowed shipped body (defined here, TechnoClass complete). */
inline bool ObjectClass::Mark(MarkType mark) {
			MarkCalls++;
			if (!IsInLimbo && IsActive) {
				if (mark == MARK_CHANGE || mark == MARK_CHANGE_REDRAW) {
					if (IsToDisplay && mark != MARK_CHANGE_REDRAW) return(false);
					if (IsDown) {
						Mark_For_Redraw();
						return(true);
					}
					return(false);
				}
				if (mark == MARK_OVERLAP_UP) {
					if (IsDown == true) {
						if (Class_Of().IsFootprint) {
							Map.Overlap_Up(Coord_Cell(Coord), this);
						}
						Mark_For_Redraw();
						return(true);
					}
					return(false);
				}
				if (mark == MARK_OVERLAP_DOWN) {
					if (IsDown == true) {
						if (Class_Of().IsFootprint) {
							Map.Overlap_Down(Coord_Cell(Coord), this);
						}
						Mark_For_Redraw();
						return(true);
					}
					return(false);
				}
				int threat = 0;
				HousesType house = HOUSE_NONE;
				CELL cell = 0;
				TechnoClass * tech;
				if (Is_Techno()) {
					tech = (TechnoClass *)this;
					threat = tech->Risk();
					house = tech->Owner();
					cell = Coord_Cell(Coord);
				} else {
					tech = NULL;
				}
				if (mark == MARK_DOWN && !IsDown) {
					if (tech && Session.Type == GAME_NORMAL && In_Which_Layer() == LAYER_GROUND) {
						Map[cell].Adjust_Threat(house, threat);
					}
					IsDown = true;
					Mark_For_Redraw();
					return(true);
				}
				if (mark == MARK_UP && IsDown) {
					if (tech && Session.Type == GAME_NORMAL && In_Which_Layer() == LAYER_GROUND) {
						Map[cell].Adjust_Threat(house, -threat);
					}
					if (Class_Of().IsFootprint) {
						Map.Overlap_Up(Coord_Cell(Coord), this);
					}
					IsDown = false;
					return(true);
				}
			}
			return(false);
		};

/* `INFANTRY.H`'s InfantryClass, narrowed to the dog-payback surface. */
class InfantryClass : public TechnoClass {
	public:
		InfantryTypeClass * Class;
		FacingClass PrimaryFacing;
		unsigned WasSelected:1;
		bool StubUnlimboResult;
		bool MarkResult;
		int DogUnlimboCalls;
		COORDINATE LastUnlimboCoord;
		DirType LastUnlimboDir;
		int DogDoActionCalls;
		DoType LastDoAction;
		int DogSelectCalls;
		int DogMarkCalls;
		int DeletedCount;

		static void operator delete(void * ptr) { if (ptr) { ((InfantryClass *)ptr)->DeletedCount++; } }

		InfantryClass(void)
			: TechnoClass(RTTI_INFANTRY, 0), Class(0), PrimaryFacing(), WasSelected(0),
			  StubUnlimboResult(true), MarkResult(true), DogUnlimboCalls(0), LastUnlimboCoord(0),
			  LastUnlimboDir(DIR_N), DogDoActionCalls(0), LastDoAction(DO_NONE), DogSelectCalls(0), DogMarkCalls(0), DeletedCount(0) {}
		InfantryClass(NoInitClass const & x)
			: TechnoClass(x), Class(0), PrimaryFacing(x), WasSelected(0),
			  StubUnlimboResult(true), MarkResult(true), DogUnlimboCalls(0), LastUnlimboCoord(0),
			  LastUnlimboDir(DIR_N), DogDoActionCalls(0), LastDoAction(DO_NONE), DogSelectCalls(0), DogMarkCalls(0), DeletedCount(0) {}

		bool Unlimbo(COORDINATE coord, DirType dir = DIR_N) {
			DogUnlimboCalls++; LastUnlimboCoord = coord; LastUnlimboDir = dir;
			return(StubUnlimboResult);
		};
		bool Do_Action(DoType todo, bool force=false) {(void)force; DogDoActionCalls++; LastDoAction = todo; return(true);};
		bool Select(bool allow_mixed = false) {(void)allow_mixed; DogSelectCalls++; return(true);};
		bool Mark(MarkType mark) {(void)mark; DogMarkCalls++; return(MarkResult);};
};

/* `AIRCRAFT.H`/`VESSEL.H`/`BUILDING.H` narrowed fixtures. */
class AircraftClass : public TechnoClass {
	public:
		LayerType LayerResult;
		AircraftClass(void) : TechnoClass(RTTI_AIRCRAFT, 0), LayerResult(LAYER_TOP) {}
		AircraftClass(NoInitClass const & x) : TechnoClass(x), LayerResult(LAYER_TOP) {}
		LayerType In_Which_Layer(void) const {return(LayerResult);};
};

class VesselClass : public TechnoClass {
	public:
		VesselClass(void) : TechnoClass(RTTI_VESSEL, 0) {}
		VesselClass(NoInitClass const & x) : TechnoClass(x) {}
};

/* `DEFINES.H` BuildingType narrowed to the one value ANIM.CPP compares. */
enum BuildingType {
	STRUCT_MSLO=42
};

class BuildingClass : public TechnoClass {
	public:
		BuildingTypeClass * Class;
		int StructId;
		BuildingClass(void) : TechnoClass(RTTI_BUILDING, 0), Class(0), StructId(-1) {}
		BuildingClass(NoInitClass const & x) : TechnoClass(x), Class(0), StructId(-1) {}
		bool operator == (int rvalue) const {return(StructId == rvalue);};
};

/* `UNIT.H`'s UnitClass narrowed to the BodyShape table Bullet Shape_Number reads. */
class UnitClass : public TechnoClass {
	public:
		static short BodyShape[32];
		UnitClass(void) : TechnoClass(RTTI_UNIT, 0) {}
};

/* `ABSTRACT.CPP` Distance(TARGET), shipped body. */
inline int AbstractClass::Distance(TARGET target) const
{
	BuildingClass * obj = As_Building(target);
	int dist = Distance(As_Coord(target));
	if (obj && obj->IsActive) {
		dist -= ((obj->Class->Width() + obj->Class->Height()) * (0x100 / 4));
		if (dist < 0) dist = 0;
	}
	return(dist);
}

/* `FLY.H` ImpactType, verbatim. */
typedef enum ImpactType : unsigned char {
	IMPACT_NONE,
	IMPACT_NORMAL,
	IMPACT_EDGE
} ImpactType;

/* `FLY.H`'s FlyClass, shipped bodies (div() respelled as / and %, identical
** truncating semantics). */
class FlyClass {
	public:
		FlyClass(void) : SpeedAccum(0), SpeedAdd(MPH_IMMOBILE) {};
		FlyClass(NoInitClass const &) {};
		~FlyClass(void) {};

		void Fly_Speed(int speed, MPHType maximum) {
			SpeedAdd = (MPHType)( maximum * fixed(speed, 256));
		};
		ImpactType Physics(COORDINATE &coord, DirType facing) {
			if (SpeedAdd != MPH_IMMOBILE) {
				int actual = (int)SpeedAdd + (int)SpeedAccum;
				int quot = actual / PIXEL_LEPTON_W;
				int rem = actual % PIXEL_LEPTON_W;
				SpeedAccum = (unsigned)rem;
				actual -= rem;
				COORDINATE old = coord;
				if (quot) {
					COORDINATE		newcoord;
					newcoord = Coord_Move(coord, facing, (unsigned short)actual);
					if (newcoord == coord) {
						return(IMPACT_NONE);
					}
					coord = newcoord;
					if (newcoord & HIGH_COORD_MASK) {
						coord = old;
						return(IMPACT_EDGE);
					}
					return(IMPACT_NORMAL);
				}
			}
			return(IMPACT_NONE);
		};
		MPHType Get_Speed(void) const {return(SpeedAdd);};

	private:
		unsigned SpeedAccum;
		MPHType SpeedAdd;
};


/* `FUSE.H`'s FuseClass, shipped bodies. */
class FuseClass {
	public:
		FuseClass(void) : Timer(0), Arming(0), HeadTo(0), Proximity(0) {};
		FuseClass(NoInitClass const &) {};
		~FuseClass(void) {};

		void Arm_Fuse(COORDINATE location, COORDINATE target, int timeto=0xFF, int arming=0) {
			timeto = max(timeto, arming);
			Timer = (unsigned char)min(timeto, 0xFF);
			Arming = (unsigned char)min(arming, 0xFF);
			HeadTo = target;
			Proximity = (short)Distance(location, target);
		};
		bool Fuse_Checkup(COORDINATE newlocation) {
			int	proximity;
			if (Timer) Timer--;
			if (Arming) {
				Arming--;
			} else {
				if (!Timer) return(true);
				proximity = Distance(newlocation, HeadTo);
				if (proximity < 0x0010) return(true);
				if (proximity < ICON_LEPTON_W && proximity > Proximity) {
					return(true);
				}
				Proximity = (short)proximity;
			}
			return(false);
		};
		COORDINATE Fuse_Target(void) {return(HeadTo);};

		unsigned char Timer;
		unsigned char Arming;
		COORDINATE HeadTo;
		short Proximity;
};

/* Free-function recorders the unit calls. */
void CC_Draw_Shape(ObjectClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata = 0, void const * ghostdata = 0, DirType rotation = DIR_N, cnc_long virtualscale = 0x0100, int width = 0, int height = 0);
void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead);
AnimType Combat_Anim(int damage, WarheadType warhead, LandType land);
void GlyphX_Debug_Print(char const * message);
void BulletStub_SetExplosionVictim(void * victim);
AnimTypeClass * AnimStub_TypeSlot(int type);
OverlayTypeClass * BulletStub_OverlaySlot(int type);
void BulletStub_SetCombatAnim(int anim);

/* CC_Draw_Shape recorder state (stub cpp). */
extern int DrawShapeCalls;
extern int DrawShapeLastX;
extern int DrawShapeLastY;
extern int DrawShapeLastNum;
extern int DrawShapeLastWindow;
extern int DrawShapeLastFlags;
extern void const * DrawShapeLastShape;
extern void const * DrawShapeLastFading;
extern void const * DrawShapeLastGhost;
extern ObjectClass const * DrawShapeLastObj;

/* Explosion_Damage recorder state (stub cpp). */
extern int ExplosionCalls;
extern COORDINATE ExplosionLastCoord;
extern int ExplosionLastStrength;
extern WarheadType ExplosionLastWarhead;
extern TechnoClass * ExplosionLastSource;
extern int GlyphXPrintCalls;

/* `ANIM.H`'s AnimClass, pool recorder (real class is the anim module). */
class AnimPoolClass {
	public:
		AnimPoolClass(void) : AllocateCalls(0), FreeCalls(0), FreeAllCalls(0) {}
		int ID(AnimClass const * ptr) const;
		void * Allocate(void);
		int Free_All(void);
		void Free(AnimClass * ptr);
		int Count(void) const;
		AnimClass * Ptr(int index) const;

		int AllocateCalls;
		int FreeCalls;
		int FreeAllCalls;
};
extern AnimPoolClass Anims;

/* `FTIMER.H` FrameTimerClass narrowed: ticks at the Frame rate. */
class FrameTimerClass {
	public:
		cnc_ulong operator()(void) const {return((cnc_ulong)Frame);};
};

/* `FTIMER.H`'s CDTimerClass<FrameTimerClass>, narrowed to the shipped
** countdown semantics StageClass reaches: construction starts counting
** at the current Frame, conversion yields ticks remaining (0 once
** expired), assignment of an int restarts via the converting ctor
** (shipped has no operator=; the implicit copy-assign carries it). */
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0) : TimerObj(), DelayTime(set), Started(TimerObj() - 0), WasStarted(false) {}
		CDTimerClass(NoInitClass const &) : TimerObj(), DelayTime(0), Started(0), WasStarted(false) {}
		cnc_ulong Value(void) const {
			cnc_ulong remain = DelayTime;
			if (Started != 0xFFFFFFFFUL) {
				cnc_ulong value = TimerObj() - Started;
				if (value < remain) return(remain - value);
				return(0);
			}
			return(remain);
		};
		operator cnc_ulong(void) const {return(Value());};
		cnc_ulong operator()(void) const {return(Value());};
		void Stop(void) { if (Started != 0xFFFFFFFFUL) { DelayTime = Value(); Started = 0xFFFFFFFFUL; } };
		void Start(void) { WasStarted = true; if (Started == 0xFFFFFFFFUL) Started = TimerObj(); };
		bool Is_Active(void) const {return(Started != 0xFFFFFFFFUL);};
		bool Was_Started(void) const {return(WasStarted);};
	private:
		T TimerObj;
		cnc_ulong DelayTime;
		cnc_ulong Started;
		bool WasStarted;
};

/* `STAGE.H`'s StageClass, shipped inline bodies verbatim (NoInit ctor
** zero-fills Stage/Rate where shipped leaves them untouched). */
class StageClass {
		unsigned Stage;
		CDTimerClass<FrameTimerClass> Timer;
		int Rate;
	public:
		StageClass(void) : Stage(0), Timer(0), Rate(0) {};
		StageClass(NoInitClass const & x) : Stage(0), Timer(x), Rate(0) {(void)x;};
		int Fetch_Stage(void) const {return(Stage);};
		cnc_ulong Fetch_Timer(void) const {return(Timer.Value());};
		int Fetch_Rate(void) const {return(Rate);};
		void Set_Stage(int stage) {Stage = stage;};
		void Set_Rate(int rate) {Timer = rate; Rate = rate;};
		void AI(void) {};
		bool About_To_Change(void) const {return(Timer == 0 && Rate != 0);};
		bool Graphic_Logic(void) {
			if (About_To_Change()) {
				Stage++;
				Timer = Rate;
				return(true);
			}
			return(false);
		};
};

/* `SMUDGE.H`'s SmudgeClass, pool recorder (stub cpp storage): the unit
** only constructs smudges; construction records type+coord. */
class SmudgeClass {
	public:
		SmudgeType Type;
		COORDINATE Coord;
		SmudgeClass(SmudgeType type, COORDINATE coord);
		SmudgeClass(NoInitClass const &) : Type(SMUDGE_NONE), Coord(0) {}
		static void * operator new(size_t size);
		static void operator delete(void * ptr);
		static void Reset(void);
		static int AllocateCalls;
		static int FreeCalls;
		static int CtorCalls;
		static SmudgeType LastType;
		static COORDINATE LastCoord;
		static int LiveCount(void);
};

/* Recorder/fixture seams the unit reaches (stub cpp). */
extern bool IsTheaterShape;
extern int GameSpeed;
typedef enum BenchType : int {
	BENCH_ANIMS=0
} BenchType;
inline void BStart(BenchType bench) {(void)bench;};
inline void BEnd(BenchType bench) {(void)bench;};
void Sound_Effect(VocType sound, COORDINATE coord);
bool Percent_Chance(int percent);
void Shake_The_Screen(int intensity);
void Wide_Area_Damage(COORDINATE coord, int radius, int damage, TechnoClass * source, WarheadType warhead);
int Get_Build_Frame_Count(void const * shape);
int Get_Build_Frame_Height(void const * shape);
struct FILETIME {
	cnc_ulong dwLowDateTime;
	cnc_ulong dwHighDateTime;
};
void GetSystemTimeAsFileTime(FILETIME * ft);
/* `OPTIONS.H` OptionsClass narrowed to Normalize_Delay (shipped body). */
class OptionsClass {
	public:
		int Normalize_Delay_Calls;
		OptionsClass(void) : Normalize_Delay_Calls(0) {}
		int Normalize_Delay(int delay) const {
			static int _adjust[][8] = {
				{2,2,1,1,1,1,1,1},
				{3,3,3,2,2,2,1,1},
				{5,4,4,3,3,2,2,1},
				{7,6,5,4,4,4,3,2}
			};
			((OptionsClass *)this)->Normalize_Delay_Calls++;
			if (delay) {
				if (delay < 5) {
					delay = _adjust[delay-1][GameSpeed];
				} else {
					delay = ((delay * 8) / (GameSpeed+1));
				}
			}
			return(delay);
		};
};
extern OptionsClass Options;
/* `COLOR.H` ColorRemaps narrowed: gold entry's RemapTable fixture. */
struct ColorRemapClass {
	void const * RemapTable;
	ColorRemapClass(void) : RemapTable(0) {}
};
extern ColorRemapClass ColorRemaps[16];
enum PlayerColorType {
	PCOLOR_GOLD=0
};

/* `EXTERNS.H` AnimTypes heap recorder (storage in stub cpp). */
class AnimTypeHeap {
	public:
		CCPtr<AnimTypeClass> Ptr(int id) const;
};
extern AnimTypeHeap AnimTypes;

#endif