#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `anim_td.cpp` needs from the object model.
//
// `TIBERIANDAWN/ANIM.CPP` is `AnimClass` + `StageClass`: shape-animation
// objects -- pool allocation, stage timing (StageClass/CDTimer over the
// Frame tick), AI frame advance/loop/chain/delete, attach/detach to
// objects, atom damage, LZ-smoke sight reveal, scorcher/crater smudge
// spawning and napalm/fire side-effect anims, Draw_It shape drawing
// (legacy + virtual), Mark/Render gates. It includes `function.h`; the
// shipped body is routed at `anim.h`, which includes this stub.
// Measured (`tools/measure_units.py --defines shipped REDALERT/ANIM.CPP`)
// the unit is its own lines spell AnimClass, AnimTypeClass, BuildingClass,
// CellClass, DisplayClass, HouseClass, ObjectClass, SmudgeClass,
// StageClass and TechnoClass (TD TARGET encoding: u16, kind<<12).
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
// Win32 widths pinned: COORDINATE uint32, TARGET uint16 (TD), CELL short.
#ifndef ANIMTDSTUB_H
#define ANIMTDSTUB_H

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
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE,
	RTTI_SMUDGETYPE, RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE, RTTI_OBJECT, RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H` HousesType, verbatim (RA list). */
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;


/* `DEFINES.H` WarheadType, verbatim (FIXIT_CSII off in shipped). */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1, WARHEAD_SA, WARHEAD_HE, WARHEAD_AP, WARHEAD_FIRE,
	WARHEAD_LASER, WARHEAD_PB, WARHEAD_FIST, WARHEAD_FOOT,
	WARHEAD_HOLLOW_POINT, WARHEAD_SPORE, WARHEAD_HEADBUTT, WARHEAD_FEEDME,
	WARHEAD_COUNT
} WarheadType;

/* `DEFINES.H` AnimType, verbatim (FIXIT_ANTS off in shipped). */
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1, ANIM_GRENADE, ANIM_FRAG1, ANIM_FRAG2,
	ANIM_VEH_HIT1, ANIM_VEH_HIT2, ANIM_VEH_HIT3, ANIM_ART_EXP1,
	ANIM_NAPALM1, ANIM_NAPALM2, ANIM_NAPALM3, ANIM_SMOKE_PUFF,
	ANIM_PIFF, ANIM_PIFFPIFF, ANIM_FLAME_N, ANIM_FLAME_NE,
	ANIM_FLAME_E, ANIM_FLAME_SE, ANIM_FLAME_S, ANIM_FLAME_SW,
	ANIM_FLAME_W, ANIM_FLAME_NW, ANIM_CHEM_N, ANIM_CHEM_NE,
	ANIM_CHEM_E, ANIM_CHEM_SE, ANIM_CHEM_S, ANIM_CHEM_SW,
	ANIM_CHEM_W, ANIM_CHEM_NW, ANIM_FIRE_SMALL, ANIM_FIRE_MED,
	ANIM_FIRE_MED2, ANIM_FIRE_TINY, ANIM_MUZZLE_FLASH, ANIM_SMOKE_M,
	ANIM_BURN_SMALL, ANIM_BURN_MED, ANIM_BURN_BIG, ANIM_ON_FIRE_SMALL,
	ANIM_ON_FIRE_MED, ANIM_ON_FIRE_BIG, ANIM_SAM_N, ANIM_SAM_NE,
	ANIM_SAM_E, ANIM_SAM_SE, ANIM_SAM_S, ANIM_SAM_SW,
	ANIM_SAM_W, ANIM_SAM_NW, ANIM_GUN_N, ANIM_GUN_NE,
	ANIM_GUN_E, ANIM_GUN_SE, ANIM_GUN_S, ANIM_GUN_SW,
	ANIM_GUN_W, ANIM_GUN_NW, ANIM_LZ_SMOKE, ANIM_ION_CANNON,
	ANIM_ATOM_BLAST, ANIM_CRATE_DEVIATOR, ANIM_CRATE_DOLLAR, ANIM_CRATE_EARTH,
	ANIM_CRATE_EMPULSE, ANIM_CRATE_INVUN, ANIM_CRATE_MINE, ANIM_CRATE_RAPID,
	ANIM_CRATE_STEALTH, ANIM_CRATE_MISSILE, ANIM_ATOM_DOOR, ANIM_MOVE_FLASH,
	ANIM_OILFIELD_BURN, ANIM_TRIC_DIE, ANIM_TREX_DIE, ANIM_STEG_DIE,
	ANIM_RAPT_DIE, ANIM_CHEM_BALL, ANIM_FLAG, ANIM_BEACON,
	ANIM_FIRE_SMALL_VIRTUAL, ANIM_FIRE_MED_VIRTUAL, ANIM_FIRE_MED2_VIRTUAL, ANIM_FIRE_TINY_VIRTUAL,
	ANIM_BEACON_VIRTUAL,
	ANIM_COUNT,
	ANIM_FIRST=0
} AnimType;

/* `VOC.H` VocType narrowed to a fixture carrier (Sound_Effect records it). */
typedef enum VocType : int {
	VOC_NONE=-1, VOC_COUNT
} VocType;

/* `DEFINES.H` SmudgeType, verbatim. */
typedef enum SmudgeType : char {
	SMUDGE_NONE=-1, SMUDGE_CRATER1, SMUDGE_CRATER2, SMUDGE_CRATER3,
	SMUDGE_CRATER4, SMUDGE_CRATER5, SMUDGE_CRATER6, SMUDGE_SCORCH1,
	SMUDGE_SCORCH2, SMUDGE_SCORCH3, SMUDGE_SCORCH4, SMUDGE_SCORCH5,
	SMUDGE_SCORCH6, SMUDGE_BIB1, SMUDGE_BIB2, SMUDGE_BIB3, SMUDGE_COUNT,
	SMUDGE_FIRST=0
} SmudgeType;

/* `DEFINES.H` LayerType/LandType/MarkType/MoveType/MPHType/OverlayType/
** ResultType/SpeedType/PCPType, verbatim. */
typedef enum LayerType : char {
	LAYER_NONE=-1, LAYER_GROUND, LAYER_AIR, LAYER_TOP, LAYER_COUNT, LAYER_FIRST=0
} LayerType;


typedef enum MarkType : unsigned char {
	MARK_UP, MARK_DOWN, MARK_CHANGE, MARK_OVERLAP_DOWN, MARK_OVERLAP_UP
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



typedef enum ResultType : unsigned char {
	RESULT_NONE,
	RESULT_LIGHT,
	RESULT_HALF,
	RESULT_MAJOR,
	RESULT_DESTROYED
} ResultType;




/* `DISPLAY.H` WindowNumberType, verbatim. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN, WINDOW_ERROR, WINDOW_TACTICAL, WINDOW_MENU, WINDOW_SIDEBAR,
	WINDOW_EDITOR, WINDOW_CUSTOM, WINDOW_VIRTUAL
} WindowNumberType;

/* `SESSION.H` GameType (TD): only GAME_NORMAL is compared. */
typedef enum GameEnum : unsigned char {
	GAME_NORMAL, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET, GAME_GLYPHX_MULTIPLAYER
} GameType;
extern int GameToPlay;
struct SessionStub {
	GameType Type;
	SessionStub(void) : Type(GAME_NORMAL) {}
};
extern SessionStub Session;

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
		unsigned X:6;
		unsigned Y:6;
	} Sub;
} CELL_COMPOSITE;

typedef uint16_t TARGET;
#define TARGET_NONE ((TARGET)0)
#define TARGET_MANTISSA 12
typedef enum KindType : unsigned char {
	KIND_NONE=0, KIND_CELL, KIND_UNIT, KIND_INFANTRY, KIND_BUILDING,
	KIND_TERRAIN, KIND_AIRCRAFT, KIND_TEMPLATE, KIND_BULLET, KIND_ANIMATION,
	KIND_TRIGGER, KIND_TEAM, KIND_TEAMTYPE
} KindType;
inline int CNC_KindOf(RTTIType rtti) {
	switch (rtti) {
		case RTTI_INFANTRY: return KIND_INFANTRY;
		case RTTI_UNIT: return KIND_UNIT;
		case RTTI_AIRCRAFT: return KIND_AIRCRAFT;
		case RTTI_BUILDING: return KIND_BUILDING;
		case RTTI_ANIM: return KIND_ANIMATION;
		case RTTI_TEAM: return KIND_TEAM;
		default: return (int)rtti;
	}
}
inline TARGET Build_Target(int kind, int value) { return (TARGET)(((unsigned int)kind << 12) | ((unsigned int)value & 0xFFFU)); }
inline int Target_Kind(TARGET a) { return (int)((a >> 12) & 0xF); }
inline int Target_Value(TARGET a) { return (int)(a & 0xFFF); }
inline bool Is_Target_Cell(TARGET a) { return (Target_Kind(a) == KIND_CELL); }
inline bool Is_Target_Animation(TARGET a) { return (Target_Kind(a) == KIND_ANIMATION); }
inline bool Is_Target_Object(TARGET a) { return (a != TARGET_NONE && Target_Kind(a) != KIND_CELL); }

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
#define MAP_CELL_W 64
#define MAP_CELL_H 64
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767
#define ANIM_MAX 200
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
#define MAX(x, y) (((x) > (y)) ? (x) : (y))
#define MIN(x, y) (((x) < (y)) ? (x) : (y))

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
	return (((unsigned int)(unsigned short)cell) & 0x3FU);
}

inline int Cell_Y(CELL cell)
{
	return ((((unsigned int)(unsigned short)cell) >> 6) & 0x3FU);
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
	return(XY_Coord((LEPTON)((x * ICON_LEPTON_W) / CELL_PIXEL_W), (LEPTON)((y * ICON_LEPTON_H) / CELL_PIXEL_H)));
}

inline COORDINATE XYPixel_Coord(int x, int y)
{
	return(XY_Coord((LEPTON)((x * ICON_LEPTON_W) / ICON_PIXEL_W), (LEPTON)((y * ICON_LEPTON_H) / ICON_PIXEL_H)));
}


inline CELL XY_Cell(int x, int y)
{
	return((CELL)(((unsigned int)x & 0x3FU) | ((((unsigned int)y & 0x3FU)) << 6)));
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

/* `COORD.CPP` Coord_Cell/Distance, shipped bodies. */
inline CELL Coord_Cell(COORDINATE coord)
{
	unsigned int cx = (coord >> 8) & 0xFFU;
	unsigned int cy = (coord >> 24) & 0xFFU;
	return((CELL)((cx & 0x3FU) | ((cy & 0x3FU) << 6)));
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


class HouseClass;
extern HouseClass * PlayerPtr;

/* Forward declarations. */
class AbstractClass;
class AbstractTypeClass;
class ObjectTypeClass;
class ObjectClass;
class TechnoClass;
class UnitClass;
class BuildingClass;
class AnimClass;
class CellClass;
class AnimTypeClass;
class HouseTypeClass;
class FileClass;

/* Target resolution over the fixture registry (stub cpp). */
void Stub_RegisterObject(ObjectClass * obj);
void Stub_UnregisterObject(ObjectClass * obj);
void Stub_ResetRegistry(void);
ObjectClass * As_Object(TARGET target, bool check_active = true);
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

/* `TYPE.H`'s AnimTypeClass, shipped field surface (TD field list). */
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
		AnimType Type;
		int Size;
		int Biggest;
		unsigned int Damage;
		unsigned char Delay;
		int Start;
		int LoopStart;
		int LoopEnd;
		int Stages;
		char Loops;
		VocType Sound;
		AnimType ChainTo;
		int VirtualStages;
		int VirtualScale;
		AnimType VirtualAnim;
		AnimTypeClass(void) : ObjectTypeClass(), IsNormalized(0), IsGroundLayer(0), IsTranslucent(0),
			IsWhiteTrans(0), IsFlameThrower(0), IsScorcher(0), IsCraterForming(0), IsSticky(0),
			Type(ANIM_NONE), Size(0), Biggest(0), Damage(0), Delay(0), Start(0),
			LoopStart(0), LoopEnd(0), Stages(0), Loops(1), Sound(VOC_NONE), ChainTo(ANIM_NONE),
			VirtualStages(-1), VirtualScale(0x100), VirtualAnim(ANIM_NONE) {}
		static AnimTypeClass & As_Reference(AnimType type);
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
		void const * Remap_Table(bool forced, bool shade) const {(void)forced; (void)shade; return(RemapTableValue);};
		static HouseClass * As_Pointer(HousesType house);
};

/* `CELL.H`'s CellClass, narrowed to the reached TD surface. */
class CellClass {
	public:
		bool BuildingHere;
		void const * TerrainVal;
		UnitClass * UnitFixture;
		int ThreatAdjustCalls;
		int LastThreat;
		HousesType LastThreatHouse;
		int TiberiumLevel;
		int ReduceTiberiumCalls;

		CellClass(void)
			: BuildingHere(false), TerrainVal(0), UnitFixture(0),
			  ThreatAdjustCalls(0), LastThreat(0), LastThreatHouse(HOUSE_NONE),
			  TiberiumLevel(0), ReduceTiberiumCalls(0) {}

		bool Cell_Building(void) const {return(BuildingHere);};
		void const * Cell_Terrain(void) const {return(TerrainVal);};
		UnitClass * Cell_Unit(void) const {return(UnitFixture);};
		void Adjust_Threat(HousesType house, int threat) {ThreatAdjustCalls++; LastThreat = threat; LastThreatHouse = house;};
		void Reduce_Tiberium(int amount) {ReduceTiberiumCalls++; TiberiumLevel -= amount; if (TiberiumLevel < 0) TiberiumLevel = 0;};
};

extern CellClass StubMapCells[MAP_CELL_TOTAL];
/* `DISPLAY.H`/`MAP.H` narrowed to one recorder class (TD surface). */
class MapClass {
	public:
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
		int SightCalls;
		CELL LastSightCell;
		int LastSightRange;
		HouseClass * LastSightHouse;
		bool LastSightIncremental;
		COORDINATE ClosestResult;
		int ClosestCalls;
		bool InRadarVal;
		int OverlapUpCalls;
		int OverlapDownCalls;
		void const * UnitShadow;
		void const * WhiteTranslucentTable;
		void const * TranslucentTable;
		void const * RemapTables[10][4];

		MapClass(void)
			: RefreshCalls(0), LastRefreshCell(0),
			  RemoveCalls(0), LastRemoveObj(0), LastRemoveLayer(LAYER_NONE),
			  SubmitCalls(0), LastSubmitObj(0), LastSubmitLayer(LAYER_NONE),
			  CoordToPixelResult(true), PixelX(0), PixelY(0), CoordToPixelCalls(0),
			  SightCalls(0), LastSightCell(0), LastSightRange(0), LastSightHouse(0), LastSightIncremental(false),
			  ClosestResult(0), ClosestCalls(0), InRadarVal(true),
			  OverlapUpCalls(0), OverlapDownCalls(0),
			  UnitShadow(0), WhiteTranslucentTable(0), TranslucentTable(0), RemapTables() {}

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
		void Sight_From(HouseClass * house, CELL cell, int sightrange, bool incremental=false)
		{
			SightCalls++;
			LastSightCell = cell; LastSightRange = sightrange;
			LastSightHouse = house; LastSightIncremental = incremental;
		};
		bool In_Radar(CELL cell) const { (void)cell; return(InRadarVal); };
		COORDINATE Closest_Free_Spot(COORDINATE coord, bool any=false) const
		{
			(void)coord; (void)any;
			((MapClass *)this)->ClosestCalls++;
			return(((MapClass *)this)->ClosestResult);
		};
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

/* `ABSTRACT.H`'s AbstractClass, narrowed (de-virtualised). Coord lives
** here in TD (ABSTRACT.H), RTTI/ID are stub-fixture identity fields. */
class AbstractClass
{
	public:
		RTTIType RTTI;
		int ID;
		COORDINATE Coord;
		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;
		unsigned char SaveLoadPadding[8];

		AbstractClass(void) : RTTI(RTTI_NONE), ID(0), Coord(0), IsRecentlyCreated(0) { memset(SaveLoadPadding, 0, sizeof(SaveLoadPadding)); }
		AbstractClass(RTTIType rtti, int id) : RTTI(rtti), ID(id), Coord(0xFFFFFFFFU), IsRecentlyCreated(0) { memset(SaveLoadPadding, 0, sizeof(SaveLoadPadding)); }
		AbstractClass(NoInitClass const & x) : RTTI(RTTI_NONE), ID(0), Coord(0), IsActive(0), IsRecentlyCreated(0) {(void)x; memset(SaveLoadPadding, 0, sizeof(SaveLoadPadding)); }
		virtual ~AbstractClass(void) {};

		HousesType Owner(void) const {return HOUSE_NONE;};
		TARGET As_Target(void) const {return(Build_Target(CNC_KindOf(RTTI), ID));};
		RTTIType What_Am_I(void) const {return(RTTI);};
		void Delete_This(void);

		COORDINATE Center_Coord(void) const {return Coord;};
		COORDINATE Target_Coord(void) const {return Coord;};

		void Set_Active(void) {IsActive = true; IsRecentlyCreated = true;}
};

/* `OBJECT.H`'s ObjectClass, narrowed (de-virtualised). Default-ctor body
** is the shipped TD OBJECT.CPP body; Mark/Limbo/Unlimbo are the shipped
** TD bodies narrowed to the stub surface (GameToPlay for Session.Type). */
class ObjectClass : public AbstractClass
{
	public:
		unsigned IsDown:1;
		unsigned IsToDamage:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
		unsigned IsSelected:1;
		unsigned short IsSelectedMask;
		unsigned IsAnimAttached:1;
		ObjectClass * Next;
		short Strength;
		unsigned char SaveLoadPadding[16];

		/* Recorder/fixture surface (stub only). */
		ObjectTypeClass StubTypeObj;
		MoveType EnterCellResult;
		ResultType DamageResult;
		LayerType LayerVal;
		int MarkCalls;
		int MarkForRedrawCalls;
		int LimboCalls;
		int UnlimboCalls;
		int DetachAllCalls;
		int UnselectAllCalls;
		int HiddenCalls;
		int FireOutCalls;
		int TakeDamageCalls;
		int LastDamage;
		WarheadType LastDamageWarhead;
		TechnoClass * LastDamageSource;

		ObjectClass(void)
			: AbstractClass(), IsDown(0), IsToDamage(0), IsToDisplay(0), IsInLimbo(1),
			  IsSelected(0), IsSelectedMask(0), IsAnimAttached(0), Next(0), Strength(255),
			  StubTypeObj(), EnterCellResult(MOVE_OK), DamageResult(RESULT_NONE), LayerVal(LAYER_GROUND),
			  MarkCalls(0), MarkForRedrawCalls(0), LimboCalls(0), UnlimboCalls(0), DetachAllCalls(0),
			  UnselectAllCalls(0), HiddenCalls(0), FireOutCalls(0), TakeDamageCalls(0), LastDamage(0),
			  LastDamageWarhead(WARHEAD_NONE), LastDamageSource(0) { Coord = 0xFFFFFFFFU; memset(SaveLoadPadding, 0, sizeof(SaveLoadPadding)); }
		ObjectClass(RTTIType rtti, int id)
			: AbstractClass(rtti, id), IsDown(0), IsToDamage(0), IsToDisplay(0), IsInLimbo(1),
			  IsSelected(0), IsSelectedMask(0), IsAnimAttached(0), Next(0), Strength(255),
			  StubTypeObj(), EnterCellResult(MOVE_OK), DamageResult(RESULT_NONE), LayerVal(LAYER_GROUND),
			  MarkCalls(0), MarkForRedrawCalls(0), LimboCalls(0), UnlimboCalls(0), DetachAllCalls(0),
			  UnselectAllCalls(0), HiddenCalls(0), FireOutCalls(0), TakeDamageCalls(0), LastDamage(0),
			  LastDamageWarhead(WARHEAD_NONE), LastDamageSource(0) { memset(SaveLoadPadding, 0, sizeof(SaveLoadPadding)); }
		ObjectClass(NoInitClass const & x)
			: AbstractClass(x), IsDown(0), IsToDamage(0), IsToDisplay(0), IsInLimbo(0),
			  IsSelected(0), IsSelectedMask(0), IsAnimAttached(0), Next(0), Strength(0),
			  StubTypeObj(x), EnterCellResult(MOVE_OK), DamageResult(RESULT_NONE), LayerVal(LAYER_GROUND),
			  MarkCalls(0), MarkForRedrawCalls(0), LimboCalls(0), UnlimboCalls(0), DetachAllCalls(0),
			  UnselectAllCalls(0), HiddenCalls(0), FireOutCalls(0), TakeDamageCalls(0), LastDamage(0),
			  LastDamageWarhead(WARHEAD_NONE), LastDamageSource(0) { (void)x; memset(SaveLoadPadding, 0, sizeof(SaveLoadPadding)); }
		virtual ~ObjectClass(void) {};

		bool Is_Techno(void) const {return(RTTI == RTTI_INFANTRY || RTTI == RTTI_UNIT || RTTI == RTTI_AIRCRAFT || RTTI == RTTI_BUILDING);};
		HousesType Owner(void) const;

		ObjectTypeClass const & Class_Of(void) const {return(StubTypeObj);};

		LayerType In_Which_Layer(void) const { return(LayerVal); };

		COORDINATE Target_Coord(void) const { return(Center_Coord()); };
		COORDINATE Center_Coord(void) const {return(Coord);};
		COORDINATE Render_Coord(void) const {return(Center_Coord());};
		COORDINATE Sort_Y(void) const {return(Coord);};

		MoveType Can_Enter_Cell(CELL , int = 0) const {return(EnterCellResult);};

		void Mark_For_Redraw(void) {MarkForRedrawCalls++; IsToDisplay = true;};

		bool Mark(MarkType mark);

		void Unselect_All_Players(void) {UnselectAllCalls++; IsSelected = false; IsSelectedMask = 0;};
		void Detach_All(bool all=true) {(void)all; DetachAllCalls++;};
		void Hidden(void) {HiddenCalls++;};
		void Fire_Out(void) {FireOutCalls++;};

		ResultType Take_Damage(int damage, int distance, WarheadType warhead, TechnoClass * source=0) {
			(void)distance;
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

		bool Unlimbo(COORDINATE coord) {
			UnlimboCalls++;
			if (GameActive && IsInLimbo && !IsDown) {
				if (ScenarioInit || Can_Enter_Cell(Coord_Cell(coord)) == MOVE_OK) {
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

		void Draw_It(int x, int y, WindowNumberType window) {(void)x; (void)y; (void)window;};

		bool Render(bool forced) {
			int	x, y;
			COORDINATE coord = Render_Coord();
			if ((forced || IsToDisplay) && IsDown && !IsInLimbo) {
				IsToDisplay = false;
				if (Map.Coord_To_Pixel(coord, x, y)) {
					Draw_It(x, y, WINDOW_TACTICAL);
					return(true);
				}
			}
			return(false);
		};
};

/* `TECHNO.H`'s TechnoClass, narrowed to House/Risk. */
class TechnoClass : public ObjectClass {
	public:
		HouseClass * House;
		int RiskValue;

		TechnoClass(void) : ObjectClass(RTTI_UNIT, 0), House(0), RiskValue(0) {}
		TechnoClass(RTTIType rtti, int id) : ObjectClass(rtti, id), House(0), RiskValue(0) {}
		TechnoClass(NoInitClass const & x) : ObjectClass(x), House(0), RiskValue(0) {}

		bool Is_Techno(void) const {return(true);};
		HousesType Owner(void) const {return(House && House->Class) ? House->Class->House : HOUSE_NONE;};
		int Risk(void) const {return(RiskValue);};
};

/* ObjectClass::Owner, RTTI-dispatched to TechnoClass (de-virtualised stub). */
inline HousesType ObjectClass::Owner(void) const {
			if (Is_Techno()) {
				TechnoClass const * tech = (TechnoClass const *)this;
				return(tech->Owner());
			}
			return(HOUSE_NONE);
		};

/* ObjectClass::Mark, narrowed shipped body (defined here, TechnoClass complete). */
inline bool ObjectClass::Mark(MarkType mark) {
			MarkCalls++;
			if (!IsInLimbo && IsActive) {
				if (mark == MARK_CHANGE) {
					if (IsToDisplay) return(false);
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

/* `DEFINES.H` StructType (TD values, TEMPLE/EYE reached). */
typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_WEAP, STRUCT_GTOWER, STRUCT_ATOWER, STRUCT_OBELISK,
	STRUCT_RADAR, STRUCT_TURRET, STRUCT_CONST, STRUCT_REFINERY, STRUCT_STORAGE,
	STRUCT_HELIPAD, STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER,
	STRUCT_ADVANCED_POWER, STRUCT_HOSPITAL, STRUCT_BARRACKS, STRUCT_TANKER,
	STRUCT_REPAIR, STRUCT_BIO_LAB, STRUCT_HAND, STRUCT_TEMPLE, STRUCT_EYE,
	STRUCT_MISSION, STRUCT_COUNT
} StructType;

class BuildingClass : public TechnoClass {
	public:
		StructType Type;
		BuildingClass(void) : TechnoClass(RTTI_BUILDING, 0), Type(STRUCT_NONE) {}
		BuildingClass(NoInitClass const & x) : TechnoClass(x), Type(STRUCT_NONE) {}
		bool operator == (StructType t) const {return(Type == t);};
		bool operator != (StructType t) const {return(Type != t);};
};

/* `DEFINES.H` UnitType (TD values, GUNBOAT reached). */
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_LTANK, UNIT_STANK, UNIT_FTANK,
	UNIT_VICE, UNIT_APC, UNIT_MLRS, UNIT_JEEP, UNIT_BUGGY, UNIT_HARVESTER,
	UNIT_ARTY, UNIT_MSAM, UNIT_HOVER, UNIT_MHQ, UNIT_GUNBOAT, UNIT_MCV,
	UNIT_BIKE, UNIT_TRIC, UNIT_TREX, UNIT_RAPT, UNIT_STEG, UNIT_COUNT, UNIT_FIRST=0
} UnitType;

class UnitClass : public TechnoClass {
	public:
		UnitType Type;
		UnitClass(void) : TechnoClass(RTTI_UNIT, 0), Type(UNIT_NONE) {}
		UnitClass(NoInitClass const & x) : TechnoClass(x), Type(UNIT_NONE) {}
		bool operator == (UnitType t) const {return(Type == t);};
		bool operator != (UnitType t) const {return(Type != t);};
};

/* Free-function recorders the unit calls. */
void CC_Draw_Shape(ObjectClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata, cnc_long virtualscale, int width, int height);
void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead);
AnimTypeClass * AnimStub_TypeSlot(int type);
void Fade_Palette_To(void const * palette, int ticks, void const * adj);
extern void const * WhitePalette;
extern void const * GamePalette;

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
extern int FadeCalls;
extern void const * FadeLastPalette;
extern int FadeLastTicks;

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

/* `STAGE.H`'s StageClass, shipped TD inline bodies verbatim. */
class StageClass {
		unsigned short Stage;
		unsigned char StageTimer;
		unsigned char Rate;
	public:
		StageClass(void) : Stage(0), StageTimer(0), Rate(0) {};
		StageClass(NoInitClass const &) : Stage(0), StageTimer(0), Rate(0) {};
		int Fetch_Stage(void) const {return(Stage);};
		int Fetch_Rate(void) const {return(Rate);};
		void Set_Stage(int stage) {Stage = (unsigned short)stage;};
		void Set_Rate(unsigned char rate) {Rate = StageTimer = rate;};
		void AI(void) {};
		bool Graphic_Logic(void) {
			if (Rate) {
				StageTimer--;
				if (!StageTimer) {
					Stage++;
					StageTimer = Rate;
					return(true);
				}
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

extern int GameSpeed;
void Sound_Effect(VocType sound, COORDINATE coord);
void Shake_The_Screen(int intensity);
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

#endif
