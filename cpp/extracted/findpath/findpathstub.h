#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `REDALERT/FINDPATH.CPP` needs from the umbrella `function.h`.
//
// Measured (`tools/measure_units.py --defines shipped REDALERT/FINDPATH.CPP`):
// 497 own live lines, class set exactly ['FootClass']. The live bodies reach
// only: the cell/coordinate spellings and inline accessors (DEFINES.H,
// INLINE.H, COORD.CPP, FACE.CPP, CONST.CPP), the facing/move enums and their
// operators (DEFINES.H), PathType (DEFINES.H:3527-3537), a de-virtualised
// FootClass surface (Coord, Team, Risk, Owner, Can_Enter_Cell, the member
// Distance -- FOOT.H, TECHNO.H, ABSTRACT.H), Session.Type/Map.Cell_Threat,
// PathCount, the bench macros and Mem_Copy/min/ABS. Everything else the
// umbrella carries is not reached by a live line.
//
// Spellings pinned at shipped width: CELL is the signed short, COORDINATE
// the shipped Win32 `unsigned long` (32-bit here, not the host's 64-bit),
// FacingType the signed char enum with its wrapping operators
// (DEFINES.H:3049-3082), MoveType the unsigned char enum, DirType the plain
// enum (DEFINES.H:3087-3102). The inline accessors are the shipped bodies
// re-spelled in plain arithmetic over the little-endian layouts
// CELL_COMPOSITE (X:7 low bits, Y:7 next) and COORD_COMPOSITE (X lepton
// byte, X cell byte, Y lepton byte, Y cell byte); the arithmetic is the
// same reading the unions perform on the shipped target.
//
// The harness-driven recorders (CNC_Findpath_*) are the one deliberate
// seam: Can_Enter_Cell, Risk, Owner and Map.Cell_Threat are virtuals /
// map queries in the shipped game, so the stub answers them from
// harness-set tables and values. `cpp/extracted/findpath/findpathstub.cpp`
// defines them for the C++ side; `tools/patch_findpath_output.py` defines
// the identical state for the Rust side.
#ifndef FINDPATHSTUB_H
#define FINDPATHSTUB_H

#include <string.h>

typedef signed short CELL;
typedef unsigned short LEPTON;
typedef unsigned int COORDINATE;	/* shipped Win32 unsigned long */

#define MAP_CELL_W		128
#define MAP_CELL_H		128
#define MAP_CELL_TOTAL	(MAP_CELL_W * MAP_CELL_H)
#define CELL_LEPTON_W	256

typedef enum FacingType : char {
	FACING_NONE = -1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,
	FACING_COUNT,
	FACING_FIRST = 0
} FacingType;

inline FacingType operator + (FacingType f1, FacingType f2)
{
	return (FacingType)(((int)f1 + (int)f2) & 0x07);
}
inline FacingType operator + (FacingType f1, int f2)
{
	return (FacingType)(((int)f1 + (int)f2) & 0x07);
}
inline FacingType operator - (FacingType f1, FacingType f2)
{
	return (FacingType)(((int)f1 - (int)f2) & 0x07);
}
inline FacingType operator - (FacingType f1, int f2)
{
	return (FacingType)(((int)f1 - (int)f2) & 0x07);
}
inline FacingType operator += (FacingType & f1, FacingType f2)
{
	f1 = (FacingType)(((int)f1 + (int)f2) & 0x07);
	return (f1);
}
inline FacingType operator += (FacingType & f1, int f2)
{
	f1 = (FacingType)(((int)f1 + (int)f2) & 0x07);
	return (f1);
}
inline int operator * (FacingType f1, FacingType f2)
{
	return ((int)f1 * (int)f2);
}

typedef enum DirType {
	DIR_MIN = 0,
	DIR_N = 0,
	DIR_NE = 1 << 5,
	DIR_E = 2 << 5,
	DIR_SE = 3 << 5,
	DIR_S = 4 << 5,
	DIR_SW = 5 << 5,
	DIR_W = 6 << 5,
	DIR_NW = 7 << 5,
	DIR_MAX = 255
} DirType;

typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,
	MOVE_COUNT
} MoveType;

typedef enum HousesType : char {
	HOUSE_NONE = -1,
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
	HOUSE_COUNT,
	HOUSE_FIRST = 0
} HousesType;

typedef enum GameType {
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

typedef enum BenchType : unsigned char {
	BENCH_GAME_FRAME,
	BENCH_FINDPATH,
	BENCH_COUNT
} BenchType;

/* DEFINES.H:3527-3537, verbatim field order and widths. */
typedef struct {
	CELL			Start;
	int				Cost;
	int				Length;
	FacingType		*Command;
	cnc_ulong	*Overlap;
	CELL			LastOverlap;
	CELL			LastFixup;
} PathType;

extern CELL const AdjacentCell[FACING_COUNT];

/* Harness recorders: see the header note. */
extern int CNC_Findpath_BenchBegins;
extern int CNC_Findpath_BenchEnds;
extern cnc_long PathCount;
extern MoveType CNC_Findpath_CanEnterTable[MAP_CELL_TOTAL];
extern bool CNC_Findpath_UseCanEnterTable;
extern MoveType CNC_Findpath_DefaultMove;
extern int CNC_Findpath_RiskValue;
extern HousesType CNC_Findpath_OwnerValue;
extern int CNC_Findpath_ThreatTable[MAP_CELL_TOTAL];
extern bool CNC_Findpath_UseThreatTable;
extern int CNC_Findpath_DefaultThreat;

inline void BStart(BenchType type)
{
	(void)type;
	CNC_Findpath_BenchBegins++;
}
inline void BEnd(BenchType type)
{
	(void)type;
	CNC_Findpath_BenchEnds++;
}

inline void Mem_Copy(void const *source, void *dest, cnc_ulong bytes)
{
	memcpy(dest, source, bytes);
}

#ifndef ABS
#define ABS(x) (((x) < 0) ? -(x) : (x))
#endif
#ifndef min
#define min(a, b) (((a) < (b)) ? (a) : (b))
#endif

/* INLINE.H accessors, re-spelled over the shipped bit layouts. */
inline int Cell_X(CELL cell)
{
	return ((int)cell & 0x7F);
}
inline int Cell_Y(CELL cell)
{
	return (((int)cell >> 7) & 0x7F);
}
inline COORDINATE Cell_Coord(CELL cell)
{
	COORDINATE coord = (COORDINATE)(CELL_LEPTON_W / 2);
	coord |= (COORDINATE)(Cell_X(cell) & 0xFF) << 8;
	coord |= (COORDINATE)(CELL_LEPTON_W / 2) << 16;
	coord |= (COORDINATE)(Cell_Y(cell) & 0xFF) << 24;
	return (coord);
}
inline CELL Coord_Cell(COORDINATE coord)
{
	return ((CELL)(((coord >> 8) & 0xFF) | (((coord >> 24) & 0xFF) << 7)));
}
inline int Coord_X(COORDINATE coord)
{
	return ((int)(coord & 0xFFFF));
}
inline int Coord_Y(COORDINATE coord)
{
	return ((int)((coord >> 16) & 0xFFFF));
}

/* COORD.CPP:121-134, the shipped Dragon Strike distance. */
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int diff1, diff2;
	diff1 = Coord_Y(coord1) - Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = Coord_X(coord1) - Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return (diff1 + ((unsigned)diff2 / 2));
	}
	return (diff2 + ((unsigned)diff1 / 2));
}

/* FACE.CPP:62-112, the shipped 8-way facing. */
inline DirType Desired_Facing8(int x1, int y1, int x2, int y2)
{
	int index = 0;
	int xdiff = x2 - x1;
	if (xdiff < 0) {
		index |= 0x00C0;
		xdiff = -xdiff;
	}
	int ydiff = y1 - y2;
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
	if (((bigger + 1) / 2) <= smaller) {
		index += 0x0020;
		return ((DirType)index);
	}
	int adder = (index & 0x0040);
	if (xdiff == bigger) {
		adder ^= 0x0040;
	}
	index += adder;
	return ((DirType)index);
}

inline DirType Direction(CELL cell1, CELL cell2)
{
	return (Desired_Facing8(Cell_X(cell1), Cell_Y(cell1), Cell_X(cell2), Cell_Y(cell2)));
}

/* INLINE.H:627-630, verbatim. */
inline FacingType Dir_Facing(DirType facing)
{
	return ((FacingType)(((unsigned char)((int)facing + 0x10) & 0xFF) >> 5));
}

/* INLINE.H:855-858, verbatim. */
inline CELL Adjacent_Cell(CELL cell, FacingType dir)
{
	return ((CELL)(cell + AdjacentCell[(int)dir]));
}

class SessionClass
{
	public:
		GameType Type;
		SessionClass(void) : Type(GAME_NORMAL) {}
};
extern SessionClass Session;

class MapClass
{
	public:
		int Cell_Threat(CELL cell, HousesType owner) const
		{
			(void)owner;
			if (CNC_Findpath_UseThreatTable) {
				unsigned int idx = (unsigned short)cell;
				if (idx < (unsigned int)MAP_CELL_TOTAL) {
					return (CNC_Findpath_ThreatTable[idx]);
				}
			}
			return (CNC_Findpath_DefaultThreat);
		}
};
extern MapClass Map;

class TeamTypeClass
{
	public:
		bool IsRoundAbout;
		TeamTypeClass(void) : IsRoundAbout(false) {}
};

class TeamClass
{
	public:
		TeamTypeClass *Class;
		int Risk;
		TeamClass(void) : Class(0), Risk(0) {}
};

#endif
