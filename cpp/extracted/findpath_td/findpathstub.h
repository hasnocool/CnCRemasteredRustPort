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

#define MAP_CELL_W		64
#define MAP_CELL_H		64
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

typedef enum HousesType {
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_FIRST = HOUSE_GOOD,
	HOUSE_LAST = HOUSE_MULTI4,
	HOUSE_COUNT,
	HOUSE_NONE = HOUSE_COUNT,
	HOUSE_RANDOM
} HousesType;

typedef enum GameType {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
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
extern int CNC_Findpath_SelectedValue;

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
	return ((int)cell & 0x3F);
}
inline int Cell_Y(CELL cell)
{
	return (((int)cell >> 6) & 0x3F);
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
	return ((CELL)(((coord >> 8) & 0xFF) | (((coord >> 24) & 0xFF) << 6)));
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
	/* TD guard: Debug_Draw_Path walks the END (-1) entry; the shipped
	** table read AdjacentCell[-1] (whatever preceded it). The stub
	** defines out-of-range facings as a zero step, identically in the
	** Rust patch (patch_findpath_td_output.py). */
	if ((int)dir < 0 || (int)dir > 7) {
		return (cell);
	}
	return ((CELL)(cell + AdjacentCell[(int)dir]));
}

class SessionClass
{
	public:
		GameType Type;
		SessionClass(void) : Type(GAME_NORMAL) {}
};
extern SessionClass Session;

extern int CNC_Findpath_FlagRedrawCalls;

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
		void Flag_To_Redraw(bool redraw)
		{
			(void)redraw;
			CNC_Findpath_FlagRedrawCalls++;
		}
		int Cell_Distance(CELL cell1, CELL cell2) const
		{
			int dx = Cell_X(cell1) - Cell_X(cell2);
			int dy = Cell_Y(cell1) - Cell_Y(cell2);
			if (dx < 0) dx = -dx;
			if (dy < 0) dy = -dy;
			return (dx + dy);
		}
		bool Coord_To_Pixel(COORDINATE coord, int & x, int & y) const
		{
			x = Coord_X(coord) / 2;
			y = Coord_Y(coord) / 2;
			return (true);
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

/* ---- TD additions: debug-draw closure (Draw_Cell_Point, Debug_Draw_*) ---- */
enum {
	TBLACK = 0, PURPLE = 1, CYAN = 2, GREEN = 3, LTGREEN = 4, YELLOW = 5,
	PINK = 6, BROWN = 7, RED = 8, LTCYAN = 9, LTBLUE = 10, BLUE = 11,
	BLACK = 12, GREY = 13, LTGREY = 14, WHITE = 15
};
#define TPF_8POINT	0x0002
#define TPF_6POINT	0x0001
#ifndef MIN
#define MIN(a, b) (((a) < (b)) ? (a) : (b))
#endif
#define TPF_CENTER	0x0100

class SpecialClass
{
	public:
		bool IsShowPath;
		SpecialClass(void) : IsShowPath(false) {}
};

extern bool Debug_Find_Path;
extern int CNC_Findpath_KeyNumValue;
extern int CNC_Findpath_PutPixelCalls;
extern int CNC_Findpath_LastPutPixelX;
extern int CNC_Findpath_LastPutPixelY;
extern int CNC_Findpath_LastPutPixelColor;
extern int CNC_Findpath_ClearCalls;
extern int CNC_Findpath_FatPutPixelCalls;
extern int CNC_Findpath_LastFatColor;
extern int CNC_Findpath_FancyCalls;
extern int CNC_Findpath_LastFancyFlags;
extern int CNC_Findpath_GetKeyNumCalls;
extern int CNC_Findpath_SetLogicPageCalls;
extern int CNC_Findpath_FlagRedrawCalls;
extern GameType GameToPlay;

class GraphicViewPortClass
{
	public:
		int Width;
		int Height;
		GraphicViewPortClass(void) : Width(320), Height(200) {}
		void Put_Pixel(int x, int y, int color)
		{
			CNC_Findpath_PutPixelCalls++;
			CNC_Findpath_LastPutPixelX = x;
			CNC_Findpath_LastPutPixelY = y;
			CNC_Findpath_LastPutPixelColor = color;
		}
		void Clear(void)
		{
			CNC_Findpath_ClearCalls++;
		}
};
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass VisiblePage;
extern GraphicViewPortClass HidPage;
extern GraphicViewPortClass * LogicPagePtr;

inline GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass * page)
{
	CNC_Findpath_SetLogicPageCalls++;
	GraphicViewPortClass * old = LogicPagePtr;
	LogicPagePtr = page;
	return (old);
}
inline GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass & page)
{
	CNC_Findpath_SetLogicPageCalls++;
	GraphicViewPortClass * old = LogicPagePtr;
	LogicPagePtr = &page;
	return (old);
}
inline void Fat_Put_Pixel(int x, int y, int color, int size, GraphicViewPortClass & page)
{
	(void)page;
	CNC_Findpath_FatPutPixelCalls++;
	CNC_Findpath_LastFatColor = color;
	(void)x; (void)y; (void)size;
}
inline void Fancy_Text_Print(char const * text, int x, int y, int color, int bgcolor, int flags, ...)
{
	(void)text; (void)color; (void)bgcolor;
	CNC_Findpath_FancyCalls++;
	CNC_Findpath_LastFancyFlags = flags;
	(void)x; (void)y;
}
inline int Get_Key_Num(void)
{
	CNC_Findpath_GetKeyNumCalls++;
	return (CNC_Findpath_KeyNumValue);
}
void CNC_Findpath_SetDebugFindPath(bool v);

#endif
