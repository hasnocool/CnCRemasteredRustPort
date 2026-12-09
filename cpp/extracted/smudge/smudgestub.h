// The closure `smudge.cpp` needs from the object model.
//
// `REDALERT/SMUDGE.CPP` includes `function.h`, the umbrella that expands to
// 17,520 lines and pulls in the whole object model. Measured, the unit's 140
// own live lines reach only the names below, and every one of them is supplied
// here, flattened to the members the unit actually reads or calls:
//
//   * `ObjectClass` / `AbstractClass` -- the constructor, `Set_Active`,
//     `IsActive`, `IsRecentlyCreated`, `IsDown`, `IsInLimbo`, `IsToDisplay`,
//     `Coord`, `ID`, `Mark`, `Limbo`, `Unlimbo`, `Mark_For_Redraw` and
//     `Class_Of`. The bodies are the shipped `OBJECT.CPP` ones reduced to the
//     path a smudge object takes: a smudge is not techno (`RTTI_SMUDGE`), so
//     the threat/owner block in `ObjectClass::Mark` is not reached, and its
//     type is not a footprint, so the two overlap marks are no-ops.
//   * `SmudgeTypeClass` -- `Type`, `Width`, `Height`, `IsCrater`, `IsBib`,
//     `IniName`, `As_Reference`, `From_Name` and the `SmudgeTypes` heap its
//     `Ptr` is fetched from. The fifteen shipped type records are spelled with
//     the values `SDATA.CPP` constructs them with.
//   * `CellClass` -- `Smudge`, `SmudgeData`, `Owner`, `Overlay`, `IsFlagged`,
//     `Is_Clear_To_Move`, `Redraw_Objects` and `Spot_Index`.
//   * `MapClass` -- `In_Radar`, `operator[]`, `Overlap_Up`, `Submit`, `Remove`,
//     `In_View`, `Is_Cell_Flagged`, `Flag_Cell` and `Flag_To_Redraw`.
//   * `CCINIClass` -- the six members `Read_INI`/`Write_INI` use.
//   * `OverlayTypeClass::As_Reference(...).IsWall`, which `Disown` and
//     `Is_Clear_To_Move` read.
//   * `min`, the coordinate helpers, the shipped enums, `GameActive`, and the
//     `Smudges` pool the unit's own `operator new`/`delete` allocate from.
//
// Declared reductions (both halves of the differential harness compile this
// same file, so they are compared against the same policy, not hidden):
//
//   1. `Class` is a `SmudgeTypeClass const *` rather than the shipped
//      `CCPtr<SmudgeTypeClass>`; the wrapper's only reachable behaviour is the
//      pointer it converts to.
//   2. `CellClass::Is_Clear_To_Move` keeps the shipped decision order but the
//      closure carries no occupier lists and no `Ground` land tables, so
//      measured for the unit's one call shape (`SPEED_TRACK`, ignore infantry
//      and vehicles) the decision reduces to: a wall overlay blocks the cell;
//      everything else is clear.
//   3. `Redraw_Objects` keeps the shipped view/flagged/flag-cell order, but the
//      closure carries no object lists, so the occupier re-mark loop is the
//      one part that is not carried (the unit's own `Mark` is the observer).
//   4. `OverlayTypeClass::As_Reference` answers from one mutable singleton:
//      every use site reads `IsWall` immediately, before any other reference
//      can be taken, so the singleton is not observable to this unit.
#ifndef SMUDGESTUB_H
#define SMUDGESTUB_H

#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* `DEFINES.H:543,557,520`, pinned to the shipped Win32 widths. `COORDINATE`
** is the shipped `unsigned long` -- four bytes on the game's targets, eight on
** this host unless pinned, and the coordinate union's two 16-bit halves depend
** on it. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `DISPLAY.H:44-52`: a cell is one 24-pixel icon, 256 leptons square. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256

/* `DEFINES.H:514-516`: the map is 128 by 128 cells, and the Mark loop's
** `h*MAP_CELL_W` stride is what these numbers mean. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)

/* `DEFINES.H:421-456`, in the shipped order. The unit names only the two
** smudge entries; the numbering is kept so `RTTI_SMUDGE` is the shipped 17. */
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
	RTTI_VESSELTYPE
} RTTIType;

/* `DEFINES.H:3000-3007`. */
typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_CHANGE_REDRAW,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

/* `DEFINES.H:3135-3144`. */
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

/* `DEFINES.H:678-686`. */
typedef enum MZoneType : unsigned char {
	MZONE_NORMAL,
	MZONE_CRUSHER,
	MZONE_DESTROYER,
	MZONE_WATER,
	MZONE_COUNT,
	MZONE_FIRST=0
} MZoneType;

/* `DEFINES.H:1171-1195`, in the shipped order. The unit names only
** `HOUSE_NONE`; the rest are carried so a cell's `Owner` is a house, not a
** number. */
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

/* `DEFINES.H:1522-1552`, in the shipped order. `OVERLAY_NONE` is -1, and the
** five wall types plus the fence are the ones `OverlayTypeClass::IsWall`
** marks; that flag is the only overlay fact this closure reads. */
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
	OVERLAY_GOLD4,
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
	OVERLAY_COUNT=25,
	OVERLAY_FIRST=0
} OverlayType;

/* `DEFINES.H:2216-2236`, in the shipped order. `SMUDGE_NONE` is -1; the three
** bib types are the ones `IsBib` marks, and the six craters the ones
** `IsCrater` marks. */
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

/* `DEFINES.H:3013-...`: the window selector `Draw_It` declares. The smudge's
** own `Draw_It` is empty; the enumerator is carried for the signature. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_NONE=0
} WindowNumberType;

/* `EXTERNS.H`'s game-loop flag. Declared here because the flattened base
** bodies below read it. */
extern bool GameActive;

/* `FTIMER.H`'s no-initialise tag. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* Forward declarations, spelled the way the shipped headers spell them. */
class ObjectClass;
class SmudgeClass;
class SmudgeTypeClass;
class SmudgeTypeHeapClass;
class Straw;
class Pipe;

/* -------------------------------------------------------------------------
** Small helpers the stub's own bodies use. The unit's own `Read_INI` uses
** `strtok`, which is stateful; the stub spells it over one global cursor so
** the translation keeps the shipped call shape (three calls and a NULL).
** ------------------------------------------------------------------------- */

inline bool smudge_is_delim(char c, char const * delim)
{
	for (int i = 0; delim[i] != '\0'; i++) {
		if (delim[i] == c) return (true);
	}
	return (false);
}

/* The shipped `strtok` over one global cursor, spelled inline so both halves of
** the differential use the same body. */
extern char * SmudgeStrtokState;

inline char * smudge_strtok(char * s, char const * delim)
{
	char * p = (s != NULL) ? s : SmudgeStrtokState;
	if (p == NULL) return (NULL);
	while (*p != '\0' && smudge_is_delim(*p, delim)) p++;
	if (*p == '\0') {
		SmudgeStrtokState = NULL;
		return (NULL);
	}
	char * start = p;
	while (*p != '\0' && !smudge_is_delim(*p, delim)) p++;
	if (*p != '\0') {
		*p = '\0';
		SmudgeStrtokState = p + 1;
	} else {
		SmudgeStrtokState = NULL;
	}
	return (start);
}

/* The shipped unit calls `strtok`; the stateful C function is spelled as the
** stub's own over a global cursor, so the translation keeps the call shape
** (three calls, the second and third with a null first argument). */
#define strtok smudge_strtok

inline bool smudge_streq(char const * a, char const * b)
{
	if (a == NULL || b == NULL) return (a == b);
	for (int i = 0; ; i++) {
		if (a[i] != b[i]) return (false);
		if (a[i] == '\0') return (true);
	}
}

/* A bounded NUL-terminating copy, the stub's own spelling (`strncpy`'s shape
** without the padding). */
inline void smudge_copy_s(char * dst, char const * src, int size)
{
	int i = 0;
	if (size <= 0) return;
	if (src != NULL) {
		for (; src[i] != '\0' && i < size - 1; i++) {
			dst[i] = src[i];
		}
	}
	dst[i] = '\0';
}

/* `stricmp`, the ASCII case-insensitive spelling `SDATA.CPP` uses. */
inline bool smudge_strcaseeq(char const * a, char const * b)
{
	if (a == NULL || b == NULL) return (a == b);
	for (int i = 0; ; i++) {
		char ca = a[i];
		char cb = b[i];
		if (ca >= 'A' && ca <= 'Z') ca = (char)(ca - 'A' + 'a');
		if (cb >= 'A' && cb <= 'Z') cb = (char)(cb - 'A' + 'a');
		if (ca != cb) return (false);
		if (ca == '\0') return (true);
	}
}

/* `JSHELL.H`'s `min`, the one instantiation the unit names. */
inline int min(int a, int b)
{
	return (a < b ? a : b);
}

/* `INLINE.H`'s cell accessors and `COORD.CPP`'s coordinate conversions. */
inline int Cell_X(CELL cell)
{
	return ((int)(((uint16_t)cell) & 0x7FU));
}

inline int Cell_Y(CELL cell)
{
	return ((int)((((uint16_t)cell) >> 7) & 0x7FU));
}

inline CELL XY_Cell(int x, int y)
{
	return ((CELL)((x & 0x7F) | ((y & 0x7F) << 7)));
}

inline LEPTON Coord_X(COORDINATE coord)
{
	return ((LEPTON)(coord & 0xFFFFU));
}

inline LEPTON Coord_Y(COORDINATE coord)
{
	return ((LEPTON)((coord >> 16) & 0xFFFFU));
}

inline CELL Coord_XCell(COORDINATE coord)
{
	return ((CELL)((coord >> 8) & 0xFFU));
}

inline CELL Coord_YCell(COORDINATE coord)
{
	return ((CELL)((coord >> 24) & 0xFFU));
}

/* `COORD.CPP:69-77`: the cell a coordinate falls in. */
inline CELL Coord_Cell(COORDINATE coord)
{
	unsigned int xcell = ((unsigned int)coord >> 8) & 0xFFU;
	unsigned int ycell = ((unsigned int)coord >> 24) & 0xFFU;
	return ((CELL)((xcell & 0x7FU) | ((ycell & 0x7FU) << 7)));
}

/* `INLINE.H:462-...`: a cell's center coordinate. */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)(((uint16_t)cell) & 0x7FU);
	unsigned int y = (unsigned int)((((uint16_t)cell) >> 7) & 0x7FU);
	return ((COORDINATE)((ICON_LEPTON_W / 2) | (x << 8)
	                     | ((ICON_LEPTON_W / 2) << 16) | (y << 24)));
}

/* `INLINE.H:500-505`: discard the cell bytes, keeping the leptons. */
inline COORDINATE Coord_Fraction(COORDINATE coord)
{
	return ((COORDINATE)(coord & 0x00FF00FFU));
}

/* `COORD.CPP:121-133`, the lepton distance, verbatim. */
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int diff1, diff2;

	diff1 = (int)Coord_Y(coord1) - (int)Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	diff2 = (int)Coord_X(coord1) - (int)Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) {
		return (diff1 + ((unsigned)diff2 / 2));
	}
	return (diff2 + ((unsigned)diff1 / 2));
}

/* -------------------------------------------------------------------------
** The type objects, flattened to the members the unit reads.
** ------------------------------------------------------------------------- */

/* `ABSTRACT.H:50-134` + `TYPE.H:180-...`: the base type record. `IniName` is
** read by `Write_INI`, and `Coord_Fixup` is the shipped identity body
** (`ABSTRACT.CPP:157-160`). */
class ObjectTypeClass {
	public:
		ObjectTypeClass()
			: RTTI(RTTI_NONE)
			, ID(0)
			, FullName(0)
			, IsSentient(false)
			, IsFootprint(false)
		{
			IniName[0] = '\0';
		}

		virtual ~ObjectTypeClass(void) {}

		virtual COORDINATE Coord_Fixup(COORDINATE coord) const {return (coord);};

		void Set_Name(char const * buf)
		{
			int i = 0;
			for (; buf != NULL && buf[i] != '\0' && i < (int)sizeof(IniName) - 1; i++) {
				IniName[i] = buf[i];
			}
			IniName[i] = '\0';
		}

		RTTIType RTTI;
		int ID;
		char IniName[24];
		int FullName;
		bool IsSentient;
		bool IsFootprint;
};

/* The base accessor's default: the shipped `ObjectClass::Class_Of` is pure,
** and this closure has one concrete override. Declared reduction. */
extern ObjectTypeClass ObjectTypeRef;

/* `TYPE.H:1995-2054`, flattened. Only the seven reached members plus the base
** record are carried; nothing here is a virtual the unit calls. */
class SmudgeTypeClass : public ObjectTypeClass {
	public:
		SmudgeTypeClass()
			: ObjectTypeClass()
			, Type(SMUDGE_NONE)
			, Width(0)
			, Height(0)
			, IsCrater(false)
			, IsBib(false)
		{}

		static SmudgeType From_Name(char const * name);
		static SmudgeTypeClass & As_Reference(SmudgeType type);

		SmudgeType Type;
		int Width;
		int Height;
		bool IsCrater;
		bool IsBib;
};

/* The concrete de-virtualisation of `TFixedIHeapClass<SmudgeTypeClass>`: the
** shipped heap is a pre-sized array and `Ptr` is the only member the unit
** reaches. The type records are filled lazily from the shipped `SDATA.CPP`
** table on the first `Ptr`. */
#define SMUDGE_TYPE_CAP 16
#define SMUDGE_POOL_CAP 256

class SmudgeTypeHeapClass {
	public:
		SmudgeTypeHeapClass(void) : Ready(false) {}

		SmudgeTypeClass * Ptr(int index);

		SmudgeTypeClass Types[SMUDGE_TYPE_CAP];
		bool Ready;
};

extern SmudgeTypeHeapClass SmudgeTypes;

void Smudge_Type_Pool_Init(SmudgeTypeHeapClass & pool);

inline SmudgeTypeClass * SmudgeTypeHeapClass::Ptr(int index)
{
	if (!Ready) {
		Smudge_Type_Pool_Init(*this);
		Ready = true;
	}
	if (index < 0 || index >= SMUDGE_COUNT) {
		return (&Types[0]);
	}
	return (&Types[index]);
}

/* The fifteen shipped records, from `SDATA.CPP:39-170`: six craters and six
** scorches, all 1 by 1 and not bibs, then the three bibs (4x2, 3x2, 2x2). */
inline void Smudge_Type_Pool_Init(SmudgeTypeHeapClass & pool)
{
	for (int i = 0; i < SMUDGE_TYPE_CAP; i++) {
		SmudgeTypeClass & t = pool.Types[i];
		t.RTTI = RTTI_SMUDGETYPE;
		t.ID = i;
		t.FullName = 0;
		t.IsSentient = false;
		t.IsFootprint = false;
		t.Type = (SmudgeType)i;
		t.Width = 1;
		t.Height = 1;
		t.IsCrater = false;
		t.IsBib = false;
		t.IniName[0] = '\0';
	}
	char const * names[15] = {
		"CR1", "CR2", "CR3", "CR4", "CR5", "CR6",
		"SC1", "SC2", "SC3", "SC4", "SC5", "SC6",
		"BIB1", "BIB2", "BIB3",
	};
	bool crater[15] = {
		true, true, true, true, true, true,
		false, false, false, false, false, false,
		false, false, false,
	};
	bool bib[15] = {
		false, false, false, false, false, false,
		false, false, false, false, false, false,
		true, true, true,
	};
	int width[15] = {1,1,1,1,1,1, 1,1,1,1,1,1, 4,3,2};
	int height[15] = {1,1,1,1,1,1, 1,1,1,1,1,1, 2,2,2};
	for (int i = 0; i < 15; i++) {
		SmudgeTypeClass & t = pool.Types[i];
		t.Type = (SmudgeType)i;
		t.Width = width[i];
		t.Height = height[i];
		t.IsCrater = crater[i];
		t.IsBib = bib[i];
		t.Set_Name(names[i]);
	}
}

/* `SDATA.CPP:319-334`: the name lookup, case-insensitive. The shipped loop
** increments the enum directly (an MSVC extension); the stub walks an int and
** converts, which is the same sequence. */
inline SmudgeType SmudgeTypeClass::From_Name(char const * name)
{
	if (name != NULL) {
		for (int index = (int)SMUDGE_FIRST; index < (int)SMUDGE_COUNT; index++) {
			if (smudge_strcaseeq(SmudgeTypes.Ptr(index)->IniName, name)) {
				return ((SmudgeType)index);
			}
		}
	}
	return (SMUDGE_NONE);
}

/* `SDATA.CPP:...`: the type record a cell's `Smudge` byte names. */
inline SmudgeTypeClass & SmudgeTypeClass::As_Reference(SmudgeType type)
{
	return (*SmudgeTypes.Ptr((int)type));
}

/* `TYPE.H:1878-...`, flattened to `IsWall`, the one member this unit reads.
** The singleton is declared reduction 4 in the file preamble. */
class OverlayTypeClass {
	public:
		OverlayTypeClass(void) : Type(OVERLAY_NONE), IsWall(false) {}

		static OverlayTypeClass & As_Reference(OverlayType type);

		OverlayType Type;
		bool IsWall;
};

extern OverlayTypeClass OverlayTypeRef;

inline OverlayTypeClass & OverlayTypeClass::As_Reference(OverlayType type)
{
	OverlayTypeRef.Type = type;
	OverlayTypeRef.IsWall =
		(type >= OVERLAY_SANDBAG_WALL && type <= OVERLAY_WOOD_WALL)
		|| type == OVERLAY_FENCE;
	return (OverlayTypeRef);
}

/* -------------------------------------------------------------------------
** The map and its cells, flattened to the members the unit writes.
** ------------------------------------------------------------------------- */

class MapClass;

class CellClass {
	public:
		CellClass(void)
			: Smudge(SMUDGE_NONE)
			, SmudgeData(0)
			, Owner(HOUSE_NONE)
			, Overlay(OVERLAY_NONE)
			, IsFlagged(false)
			, CellIndex(0)
			, RedrawCount(0)
		{}

		/* The shipped decision order, with the closure's declared policy
		** (reduction 2): no occupier lists and no land-cost tables, so for the
		** unit's call shape only a wall overlay blocks the cell. */
		bool Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry,
		                      bool ignorevehicles) const;

		void Redraw_Objects(void);

		/* `CELL.CPP:1812-1835`, verbatim over the flattened accessors. */
		static int Spot_Index(COORDINATE coord);

		SmudgeType Smudge;
		unsigned char SmudgeData;
		HousesType Owner;
		OverlayType Overlay;
		bool IsFlagged;
		int CellIndex;

		/* The differential harness's observation. */
		int RedrawCount;
};

/* `MAP.H:41-123`, flattened to the reached members. The dimension fields and
** `In_Radar` are `MAP.CPP:655-676`, verbatim. */
class MapClass {
	public:
		MapClass(void)
			: MapCellX(0)
			, MapCellY(0)
			, MapCellWidth(MAP_CELL_W)
			, MapCellHeight(MAP_CELL_H)
			, FlagToRedraw(0)
			, SubmitCount(0)
			, RemoveCount(0)
		{
			for (int i = 0; i < MAP_CELL_TOTAL; i++) {
				Flagged[i] = false;
				Array[i].CellIndex = i;
			}
		}

		bool In_Radar(CELL cell) const
		{
			if ((unsigned)cell > MAP_CELL_TOTAL) return (false);
			if ((unsigned)(Cell_X(cell) - MapCellX) >= (unsigned)MapCellWidth) return (false);
			if ((unsigned)(Cell_Y(cell) - MapCellY) >= (unsigned)MapCellHeight) return (false);
			return (true);
		}

		CellClass & operator [] (COORDINATE coord) {return (Array[Coord_Cell(coord)]);};
		CellClass & operator [] (CELL cell) {return (Array[cell]);};
		CellClass const & operator [] (COORDINATE coord) const {return (Array[Coord_Cell(coord)]);};
		CellClass const & operator [] (CELL cell) const {return (Array[cell]);};

		bool In_View(CELL) const {return (true);};
		bool Is_Cell_Flagged(CELL cell) const {return (Flagged[cell]);};
		void Flag_Cell(CELL cell) {Flagged[cell] = true;};
		void Flag_To_Redraw(bool) {FlagToRedraw++;};

		void Remove(ObjectClass const * object, int layer);
		void Submit(ObjectClass const * object, int layer);
		void Overlap_Up(CELL cell, ObjectClass const * object);

		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;

		/* The differential harness's observations. */
		int FlagToRedraw;
		int SubmitCount;
		int RemoveCount;

		CellClass Array[MAP_CELL_TOTAL];
		bool Flagged[MAP_CELL_TOTAL];
};

extern MapClass Map;

inline void MapClass::Remove(ObjectClass const *, int)
{
	RemoveCount++;
}

inline void MapClass::Submit(ObjectClass const *, int)
{
	SubmitCount++;
}

/* `MAP.CPP`'s overlap hook. The shipped one runs the objects' `Mark`; the
** closure carries no object lists, so this counts the call and is the same on
** both sides. */
inline void MapClass::Overlap_Up(CELL, ObjectClass const *)
{
	FlagToRedraw++;
}

inline bool CellClass::Is_Clear_To_Move(SpeedType loco, bool, bool) const
{
	/* `SPEED_WINGED` always passes (`CELL.CPP:2889-...`). */
	if (loco == SPEED_WINGED) {
		return (true);
	}

	if (Overlay != OVERLAY_NONE) {
		OverlayTypeClass const & overlay = OverlayTypeClass::As_Reference(Overlay);
		if (overlay.IsWall) {
			return (false);
		}
	}
	return (true);
}

inline void CellClass::Redraw_Objects(void)
{
	RedrawCount++;
	CELL cell = (CELL)CellIndex;
	if (Map.In_View(cell) && !Map.Is_Cell_Flagged(cell)) {
		Map.Flag_Cell(cell);
	}
}

inline int CellClass::Spot_Index(COORDINATE coord)
{
	COORDINATE rel = Coord_Fraction(coord);

	/* Close enough to the cell center answers the center index. */
	if (Distance(rel, (COORDINATE)0x00800080U) < 60) {
		return (0);
	}

	int index = 0;
	if (Coord_X(rel) > 0x80) index |= 0x01;
	if (Coord_Y(rel) > 0x80) index |= 0x02;
	return (index + 1);
}

/* -------------------------------------------------------------------------
** The object base, flattened to the reached state and the four reached bodies.
** ------------------------------------------------------------------------- */

class ObjectClass {
	public:
		ObjectClass(RTTIType rtti, int id);
		ObjectClass(NoInitClass const & x);
		virtual ~ObjectClass(void) {};

		/* `ABSTRACT.H:129`: the base's active flag setter. */
		void Set_Active(void) {IsActive = true; IsRecentlyCreated = true;};

		/* The single-derivative de-virtualisation: this closure has exactly one
		** concrete object (`SmudgeClass`), so the base accessor's default is the
		** same `Class` pointer `SmudgeClass::Class_Of` returns. The generated
		** post-pass routes the base call at the derived class. */
		virtual ObjectTypeClass const & Class_Of(void) const {return (ObjectTypeRef);};

		virtual bool Limbo(void);
		virtual bool Unlimbo(COORDINATE coord);
		virtual bool Mark(MarkType mark=MARK_CHANGE);

		void Mark_For_Redraw(void);

		/* `ABSTRACT.H:58-139` + `OBJECT.H:62-134`, flattened to the reached
		** scalar state. */
		RTTIType RTTI;
		int ID;
		COORDINATE Coord;
		int Height;

		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;

		unsigned IsDown:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
};

/* `OBJECT.CPP:129-144`: the shipped reached state. `IsActive` is deliberately
** not initialised -- the pool's `operator new` sets it before construction,
** the shipped order. */
inline ObjectClass::ObjectClass(RTTIType rtti, int id)
	: RTTI(rtti)
	, ID(id)
	, Coord(0xFFFFFFFFU)
	, Height(0)
	, IsDown(false)
	, IsToDisplay(false)
	, IsInLimbo(true)
{
}

inline ObjectClass::ObjectClass(NoInitClass const & x)
{
	(void)x;
}

inline void ObjectClass::Mark_For_Redraw(void)
{
	if (!IsToDisplay) {
		IsToDisplay = true;
		Map.Flag_To_Redraw(false);
	}
}

/* `OBJECT.CPP:1836-1925`, the shipped non-techno path. A smudge's type is not
** a footprint, so the two overlap branches are the no-op the shipped
** `Class_Of().IsFootprint` test makes them. */
inline bool ObjectClass::Mark(MarkType mark)
{
	if (!IsInLimbo && IsActive) {
		if (mark == MARK_CHANGE || mark == MARK_CHANGE_REDRAW) {
			if (IsToDisplay && mark != MARK_CHANGE_REDRAW) return (false);
			if (IsDown) {
				Mark_For_Redraw();
				return (true);
			}
			return (false);
		}

		if (mark == MARK_OVERLAP_UP) {
			if (IsDown) {
				if (Class_Of().IsFootprint) {
					Map.Overlap_Up(Coord_Cell(Coord), this);
				}
				Mark_For_Redraw();
				return (true);
			}
		}
		if (mark == MARK_OVERLAP_DOWN) {
			if (IsDown) {
				if (Class_Of().IsFootprint) {
					Map.Overlap_Up(Coord_Cell(Coord), this);
				}
				Mark_For_Redraw();
				return (true);
			}
		}

		if (mark == MARK_DOWN && !IsDown) {
			IsDown = true;
			Mark_For_Redraw();
			return (true);
		}

		if (mark == MARK_UP && IsDown) {
			if (Class_Of().IsFootprint) {
				Map.Overlap_Up(Coord_Cell(Coord), this);
			}
			IsDown = false;
			return (true);
		}
	}
	return (false);
}

/* `OBJECT.CPP:1456-1488`: the shipped reached sequence. A smudge is not
** sentient, so the logic-list branch is not taken. */
inline bool ObjectClass::Limbo(void)
{
	if (GameActive && !IsInLimbo) {
		Mark(MARK_UP);
		Map.Remove(this, 0);
		IsInLimbo = true;
		IsToDisplay = false;
		return (true);
	}
	return (false);
}

/* `OBJECT.CPP:1510-1545`: the shipped reached sequence. `Class_Of().`
** `Coord_Fixup` is the shipped identity of `ABSTRACT.CPP:157-160`. */
inline bool ObjectClass::Unlimbo(COORDINATE coord)
{
	if (GameActive && IsInLimbo && !IsDown) {
		IsInLimbo = false;
		IsToDisplay = false;
		Coord = coord;

		if (Mark(MARK_DOWN)) {
			if (IsActive) {
				Map.Submit(this, 0);
			}
			return (true);
		}
	}
	return (false);
}

/* -------------------------------------------------------------------------
** The smudge object pool: the concrete `TFixedIHeapClass<SmudgeClass>`.
** `HEAP.CPP:222-267`: allocate the first false flag, zero the slot; free
** clears the flag; `ID` is the slot index.
** ------------------------------------------------------------------------- */

class SmudgeHeapClass {
	public:
		SmudgeHeapClass(void)
			: Buffer(NULL)
			, Size(0)
			, TotalCount(0)
			, ActiveCount(0)
		{
			for (int i = 0; i < SMUDGE_POOL_CAP; i++) {
				FreeFlag[i] = false;
			}
		}

		void Set_Heap(void * buffer, int count, int size)
		{
			Buffer = buffer;
			Size = size;
			TotalCount = (count > SMUDGE_POOL_CAP) ? SMUDGE_POOL_CAP : count;
			ActiveCount = 0;
			for (int i = 0; i < SMUDGE_POOL_CAP; i++) {
				FreeFlag[i] = false;
			}
		}

		void * Allocate(void)
		{
			if (ActiveCount < TotalCount) {
				for (int index = 0; index < TotalCount; index++) {
					if (!FreeFlag[index]) {
						ActiveCount++;
						FreeFlag[index] = true;
						void * ptr = (void *)((char *)Buffer + index * Size);
						memset(ptr, 0, (size_t)Size);
						return (ptr);
					}
				}
			}
			return (NULL);
		}

		int Free(void * pointer)
		{
			if (pointer != NULL && ActiveCount) {
				int index = ID(pointer);
				if (index >= 0 && index < TotalCount) {
					if (FreeFlag[index]) {
						ActiveCount--;
						FreeFlag[index] = false;
						return (true);
					}
				}
			}
			return (false);
		}

		int Free_All(void)
		{
			ActiveCount = 0;
			for (int i = 0; i < SMUDGE_POOL_CAP; i++) {
				FreeFlag[i] = false;
			}
			return (true);
		}

		int ID(void const * pointer) const
		{
			if (pointer == NULL || Buffer == NULL || Size == 0) return (-1);
			long long offset = (long long)((char const *)pointer - (char const *)Buffer);
			if (offset < 0 || offset % Size != 0) return (-1);
			return ((int)(offset / Size));
		}

		void * Buffer;
		int Size;
		int TotalCount;
		int ActiveCount;
		bool FreeFlag[SMUDGE_POOL_CAP];
};

extern SmudgeHeapClass Smudges;

/* -------------------------------------------------------------------------
** `CCINIClass`, flattened to the six members the unit's two static bodies use.
** ------------------------------------------------------------------------- */

#define SMUDGE_INI_CAP 64

struct SmudgeIniEntry {
	char Section[16];
	char Name[64];
	char Value[192];
};

class CCINIClass {
	public:
		CCINIClass(void) : Count(0) {}

		int Entry_Count(char const * section) const
		{
			int count = 0;
			for (int i = 0; i < Count; i++) {
				if (smudge_strcaseeq(Entries[i].Section, section)) count++;
			}
			return (count);
		}

		char const * Get_Entry(char const * section, int index) const
		{
			int count = 0;
			for (int i = 0; i < Count; i++) {
				if (smudge_strcaseeq(Entries[i].Section, section)) {
					if (count == index) return (Entries[i].Name);
					count++;
				}
			}
			return (NULL);
		}

		int Get_String(char const * section, char const * entry,
		               char const * defvalue, char * buffer, int size) const
		{
			if (buffer == NULL || size <= 0) return (0);
			for (int i = 0; i < Count; i++) {
				if (smudge_strcaseeq(Entries[i].Section, section)
				    && smudge_strcaseeq(Entries[i].Name, entry)) {
					int n = 0;
					for (; Entries[i].Value[n] != '\0' && n < size - 1; n++) {
						buffer[n] = Entries[i].Value[n];
					}
					buffer[n] = '\0';
					return (n);
				}
			}
			if (defvalue != NULL) {
				int n = 0;
				for (; defvalue[n] != '\0' && n < size - 1; n++) {
					buffer[n] = defvalue[n];
				}
				buffer[n] = '\0';
				return (n);
			}
			buffer[0] = '\0';
			return (0);
		}

		void Put_String(char const * section, char const * entry, char const * value)
		{
			for (int i = 0; i < Count; i++) {
				if (smudge_strcaseeq(Entries[i].Section, section)
				    && smudge_strcaseeq(Entries[i].Name, entry)) {
					smudge_copy_s(Entries[i].Value, value, sizeof(Entries[i].Value));
					return;
				}
			}
			if (Count < SMUDGE_INI_CAP) {
				SmudgeIniEntry & e = Entries[Count];
				smudge_copy_s(e.Section, section, sizeof(e.Section));
				smudge_copy_s(e.Name, entry, sizeof(e.Name));
				smudge_copy_s(e.Value, value, sizeof(e.Value));
				Count++;
			}
		}

		void Clear(char const * section)
		{
			int write = 0;
			for (int i = 0; i < Count; i++) {
				if (!smudge_strcaseeq(Entries[i].Section, section)) {
					if (write != i) {
						smudge_copy_s(Entries[write].Section, Entries[i].Section,
						              sizeof(Entries[write].Section));
						smudge_copy_s(Entries[write].Name, Entries[i].Name,
						              sizeof(Entries[write].Name));
						smudge_copy_s(Entries[write].Value, Entries[i].Value,
						              sizeof(Entries[write].Value));
					}
					write++;
				}
			}
			Count = write;
		}

		void Add_Entry(char const * section, char const * entry, char const * value)
		{
			Put_String(section, entry, value);
		}

		SmudgeIniEntry Entries[SMUDGE_INI_CAP];
		int Count;
};

/* -------------------------------------------------------------------------
** The globals the shipped tree defines in `GLOBALS.CPP` / `EXTERNS.H`.
** ------------------------------------------------------------------------- */

extern char * SmudgeStrtokState;

/* The shipped `delete this`: the virtual destructor's reached body
** (`if (GameActive) Limbo(); Class = 0;`) and then the pool operator delete.
** Spelled as a hook because the pool's memory is static and must never reach
** the Rust allocator. */
void CNC_Smudge_Delete_This(SmudgeClass * object);

#endif
