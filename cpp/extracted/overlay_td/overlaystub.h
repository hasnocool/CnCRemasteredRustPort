#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `overlay.cpp` needs from the object model.
//
// `TIBERIANDAWN/OVERLAY.CPP` is 152 own live lines: `Read_INI`, `Write_INI`,
// `Init`, `Mark`, the two constructors and the pool `new`/`delete`. It
// includes `function.h`, the umbrella that pulls in the whole object model;
// measured, its live lines reach only:
//
//   * `Overlays` -- the shipped `TFixedIHeapClass<OverlayClass>` pool, whose
//     heap is `Overlays.Set_Heap(OVERLAY_MAX)` with `OVERLAY_MAX` 1 (the
//     overlay object is transitory), reached through `Allocate`, `Free`,
//     `Free_All` and `ID`;
//   * `OverlayTypeClass` -- `Type`, `IniName`, `Land`, `IsWall`, `IsCrate`,
//     `As_Reference`, `From_Name` and `Create_And_Place`;
//   * `ObjectClass` -- the constructor, `Set_Active`, `IsActive`, `IsDown`,
//     `IsInLimbo`, `Coord`, `Mark`, `Unlimbo` and `Limbo`;
//   * `CellClass` -- `Overlay`, `OverlayData`, `Owner`, `Smudge`,
//     `SmudgeData`, `Land`, `Is_Generally_Clear`, `Cell_Terrain`, `Land_Type`,
//     `Redraw_Objects`, `Wall_Update`, `Tiberium_Adjust`, `Concrete_Calc`,
//     `Recalc_Attributes`, `Adjacent_Cell` and `Cell_Number`;
//   * `Map` -- `operator[]`, `Flag_To_Redraw`, `Overlap_Up`, `Overlap_Down`,
//     `Remove` and `Submit`;
//   * `Ground[].Build`, `Special.IsGross`, `CrateCount`, `GameToPlay`,
//     `GameActive`, `ScenarioInit`, `ShapeBufferSize`, the shipped
//     `PROFILE.CPP` scanner and `stricmp`.
//
// Declared reductions (both halves of the differential compile this file):
//
//   1. `CellClass::Is_Generally_Clear` keeps the shipped ordering (scenario
//      init, the flag/wall test, the land table's `Build` bit) but drops the
//      occupier/flag and smudge-bib tests, which this closure cannot reach.
//   2. `Recalc_Attributes` keeps the overlay branch (`Land` from the type,
//      `LAND_CLEAR` otherwise); the template and alt-icon tables are not this
//      unit.
//   3. `Wall_Update`, `Concrete_Calc` and `Tiberium_Adjust` keep the reached
//      call order and the tiberium overlay-data step; the wall/concrete icon
//      tables are not this unit.
//   4. `OverlayTypeClass::Create_And_Place` is the shipped
//      `new OverlayClass(Type, cell)`; with `OVERLAY_MAX` 1 it fails while the
//      placing overlay still holds the single pool slot.
#ifndef OVERLAYSTUB_H
#define OVERLAYSTUB_H

#include <assert.h>
#include <ctype.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef unsigned short TARGET;

#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)

#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256

/* `DEFINES.H:421-452`: the two enumerators this unit names, at their shipped
** values. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_OVERLAY=15,
	RTTI_OVERLAYTYPE=16
} RTTIType;

/* `DEFINES.H:2041-2047`, in the shipped order. */
typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

/* `DEFINES.H:1317-1326`. */
typedef enum LayerType : char {
	LAYER_NONE=-1,
	LAYER_GROUND,
	LAYER_AIR,
	LAYER_TOP,
	LAYER_COUNT,
	LAYER_FIRST=0
} LayerType;

/* `DEFINES.H:844-853`. */
typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,
	MOVE_COUNT
} MoveType;

/* `DEFINES.H:2926-2940`, in the shipped order. */
typedef enum LandType : char {
	LAND_CLEAR,
	LAND_ROAD,
	LAND_WATER,
	LAND_ROCK,
	LAND_WALL,
	LAND_TIBERIUM,
	LAND_BEACH,
	LAND_COUNT,
	LAND_NONE=-1,
	LAND_FIRST=0
} LandType;

/* `DEFINES.H:928-963`, in the shipped order. */
typedef enum OverlayType : signed char {
	OVERLAY_NONE=-1,
	OVERLAY_CONCRETE,
	OVERLAY_SANDBAG_WALL,
	OVERLAY_CYCLONE_WALL,
	OVERLAY_BRICK_WALL,
	OVERLAY_BARBWIRE_WALL,
	OVERLAY_WOOD_WALL,
	OVERLAY_TIBERIUM1,
	OVERLAY_TIBERIUM2,
	OVERLAY_TIBERIUM3,
	OVERLAY_TIBERIUM4,
	OVERLAY_TIBERIUM5,
	OVERLAY_TIBERIUM6,
	OVERLAY_TIBERIUM7,
	OVERLAY_TIBERIUM8,
	OVERLAY_TIBERIUM9,
	OVERLAY_TIBERIUM10,
	OVERLAY_TIBERIUM11,
	OVERLAY_TIBERIUM12,
	OVERLAY_ROAD,
	OVERLAY_SQUISH,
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

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

/* `DEFINES.H:1171-1190`. */
typedef enum HousesType : signed char {
	HOUSE_NONE=-1,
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
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `DEFINES.H:1076-1087`. */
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

/* `DEFINES.H`'s direction selector, used by the base `Unlimbo`. */
typedef enum DirType : unsigned char {
	DIR_N=0,
	DIR_NE,
	DIR_E,
	DIR_SE,
	DIR_S,
	DIR_SW,
	DIR_W,
	DIR_NW,
	DIR_COUNT
} DirType;

/* `DEFINES.H`'s window selector `Draw_It` declares. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN=0
} WindowNumberType;

/* `DEFINES.H:2500-2510`'s game type; the unit compares the normal one. */
typedef enum GameType : char {
	GAME_NORMAL,
	GAME_GLYPHX_MULTIPLAYER,
	GAME_COUNT
} GameType;

/* `DEFINES.H:1385-1403`: only the sentinel is reached. */
typedef enum SmudgeType : signed char {
	SMUDGE_NONE=-1,
	SMUDGE_COUNT=0
} SmudgeType;

/* `DEFINES.H:1098-1326`: only the sentinel is reached. */
typedef enum TemplateType : unsigned char {
	TEMPLATE_CLEAR1=0,
	TEMPLATE_NONE=255,
	TEMPLATE_FIRST=0
} TemplateType;

inline int Cell_X(CELL cell) { return ((int)(((uint16_t)cell) & 0x7FU)); }
inline int Cell_Y(CELL cell) { return ((int)((((uint16_t)cell) >> 7) & 0x7FU)); }
inline CELL XY_Cell(int x, int y)
{
	return ((CELL)((x & 0x7F) | ((y & 0x7F) << 7)));
}
inline CELL Coord_Cell(COORDINATE coord)
{
	unsigned int xcell = ((unsigned int)coord >> 8) & 0xFFU;
	unsigned int ycell = ((unsigned int)coord >> 24) & 0xFFU;
	return ((CELL)((xcell & 0x7FU) | ((ycell & 0x7FU) << 7)));
}
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)(((uint16_t)cell) & 0x7FU);
	unsigned int y = (unsigned int)((((uint16_t)cell) >> 7) & 0x7FU);
	return ((COORDINATE)((ICON_LEPTON_W / 2) | (x << 8)
	                     | ((ICON_LEPTON_W / 2) << 16) | (y << 24)));
}
inline COORDINATE Coord_Whole(COORDINATE coord)
{
	return ((COORDINATE)(coord & 0xFF00FF00U));
}
/* `CONST.CPP:144-153`: the shipped facing offsets. */
inline CELL Adjacent_Cell(CELL cell, FacingType dir)
{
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
	return ((CELL)(cell + AdjacentCell[dir]));
}

/* `DEFINES.H:2459-2465` and `CONST.CPP:261-276`. */
typedef struct {
	int Color;
	unsigned char Cost[7];
	bool Build;
} GroundType;

/* `DEFINES.H:2041`'s `Build` column of the shipped ground table. */
extern GroundType const Ground[LAND_COUNT];

/* `SPECIAL.H:38-...`, flattened to the reached flag. */
class SpecialClass {
	public:
		SpecialClass() : IsGross(false) {}
		unsigned IsGross:1;
};

/* `GLOBALS.CPP`'s reached globals. */
extern bool GameActive;
extern int ScenarioInit;
extern cnc_long ShapeBufferSize;
extern GameType GameToPlay;
extern int CrateCount;
extern SpecialClass Special;

/* `PROFILE.CPP` scanner/writer, copied into `overlaystub.cpp`. */
char * WWGetPrivateProfileString(char const *section, char const *entry,
	char const *def, char *retbuffer, int retlen, char *profile);
bool WWWritePrivateProfileString(char const *section, char const *entry,
	char const *string, char *profile);

extern char * OverlayStrtokState;
inline bool overlay_is_delim(char c, char const *delim)
{
	for (int i = 0; delim[i] != '\0'; i++) {
		if (delim[i] == c) return (true);
	}
	return (false);
}
inline char * overlay_strtok(char *s, char const *delim)
{
	char *p = (s != NULL) ? s : OverlayStrtokState;
	if (p == NULL) return (NULL);
	while (*p != '\0' && overlay_is_delim(*p, delim)) p++;
	if (*p == '\0') {
		OverlayStrtokState = NULL;
		return (NULL);
	}
	char *start = p;
	while (*p != '\0' && !overlay_is_delim(*p, delim)) p++;
	if (*p != '\0') {
		*p = '\0';
		OverlayStrtokState = p + 1;
	} else {
		OverlayStrtokState = NULL;
	}
	return (start);
}
inline char * overlay_strcat(char *dst, char const *src)
{
	char *p = dst;
	while (*p) p++;
	while ((*p++ = *src++) != '\0') {}
	return (dst);
}
inline int overlay_strcspn(char const *s, char const *reject)
{
	int count = 0;
	for (; s[count] != '\0'; count++) {
		for (int i = 0; reject[i] != '\0'; i++) {
			if (s[count] == reject[i]) return (count);
		}
	}
	return (count);
}
#define strtok overlay_strtok
#define strcat overlay_strcat
#define strcspn overlay_strcspn

/* `TYPE.H:180-310`'s object type base, flattened to the reached members. */
class ObjectTypeClass {
	public:
		ObjectTypeClass() : Name(0) {IniName[0] = '\0';}
		virtual ~ObjectTypeClass(void) {}
		virtual COORDINATE Coord_Fixup(COORDINATE coord) const {return (coord);}

		void Set_Name(char const *buf)
		{
			int i = 0;
			for (; buf != NULL && buf[i] != '\0' && i < (int)sizeof(IniName) - 1; i++) {
				IniName[i] = buf[i];
			}
			IniName[i] = '\0';
		}

		char IniName[9];
		int Name;
};

class OverlayClass;

/* `TYPE.H:1832-1970`, flattened to the fields the unit reads. */
class OverlayTypeClass : public ObjectTypeClass {
	public:
		OverlayTypeClass()
			: ObjectTypeClass()
			, Type(OVERLAY_NONE)
			, FullName(0)
			, Land(LAND_CLEAR)
			, IsWall(false)
			, IsCrate(false)
			, IsCrushable(false)
		{}

		OverlayTypeClass(OverlayType type, char const *name, LandType land,
		                 bool iswall, bool iscrate, bool iscrushable)
			: ObjectTypeClass()
			, Type(type)
			, FullName(0)
			, Land(land)
			, IsWall(iswall)
			, IsCrate(iscrate)
			, IsCrushable(iscrushable)
		{
			Set_Name(name);
		}

		/* `TYPE.H:1947`: the shipped cell fixup drops the lepton byte. */
		virtual COORDINATE Coord_Fixup(COORDINATE coord) const
		{
			return (coord & 0xFF00FF00U);
		}

		static OverlayTypeClass const & As_Reference(OverlayType type);
		static OverlayType From_Name(char const *name);
		virtual bool Create_And_Place(CELL cell, HousesType house=HOUSE_NONE) const;

		OverlayType Type;
		int FullName;
		LandType Land;
		bool IsWall;
		bool IsCrate;
		bool IsCrushable;
};

extern OverlayTypeClass OverlayTypeRecords[OVERLAY_COUNT];
void Overlay_Type_Pool_Init(void);

class TerrainClass;
class FileClass;
class AbstractClass {};
class MapClass;
class CellClass;

/* `CELL.H:46-...`, flattened to the reached fields and methods. */
class CellClass {
	public:
		CellClass()
			: Overlay(OVERLAY_NONE)
			, OverlayData(0)
			, Owner(HOUSE_NONE)
			, Smudge(SMUDGE_NONE)
			, SmudgeData(0)
			, Land(LAND_CLEAR)
			, CellIndex(0)
			, RedrawCount(0)
			, RecalcCount(0)
			, WallUpdateCount(0)
			, TiberiumAdjustCount(0)
			, ConcreteCalcCount(0)
		{}

		bool Is_Generally_Clear(bool ignore_cloaked = false) const;
		TerrainClass * Cell_Terrain(void) const {return (0);}
		LandType Land_Type(void) const {return (Land);}
		CELL Cell_Number(void) const {return ((CELL)CellIndex);}

		void Redraw_Objects(bool forced=false);
		void Wall_Update(void);
		cnc_long Tiberium_Adjust(bool pregame=false);
		void Concrete_Calc(void);
		void Recalc_Attributes(void);

		CellClass const * Adjacent_Cell(FacingType face) const;
		CellClass * Adjacent_Cell(FacingType face)
		{
			return ((CellClass *)((*((CellClass const *)this)).Adjacent_Cell(face)));
		}

		OverlayType Overlay;
		unsigned char OverlayData;
		HousesType Owner;
		SmudgeType Smudge;
		unsigned char SmudgeData;
		LandType Land;
		int CellIndex;

		int RedrawCount;
		int RecalcCount;
		int WallUpdateCount;
		int TiberiumAdjustCount;
		int ConcreteCalcCount;
};

class ObjectClass;

/* `MAP.H:41-123`, flattened to the reached members. */
class MapClass {
	public:
		MapClass()
			: MapCellX(0)
			, MapCellY(0)
			, MapCellWidth(MAP_CELL_W)
			, MapCellHeight(MAP_CELL_H)
			, FlagToRedraw(0)
			, SubmitCount(0)
			, RemoveCount(0)
			, OverlapUpCount(0)
			, OverlapDownCount(0)
		{
			for (int i = 0; i < MAP_CELL_TOTAL; i++) {
				Array[i].CellIndex = i;
			}
		}

		bool In_Radar(CELL cell) const
		{
			if ((unsigned)cell & 0xF000U) return (false);
			return ((unsigned)(Cell_X(cell) - MapCellX) < (unsigned)MapCellWidth
			        && (unsigned)(Cell_Y(cell) - MapCellY) < (unsigned)MapCellHeight);
		}

		CellClass & operator [] (CELL cell) {return (Array[cell]);}
		CellClass const & operator [] (CELL cell) const {return (Array[cell]);}
		CellClass & operator [] (int cell) {return (Array[cell]);}
		CellClass const & operator [] (int cell) const {return (Array[cell]);}

		void Flag_To_Redraw(bool) {FlagToRedraw++;}
		void Remove(ObjectClass const *, LayerType) {RemoveCount++;}
		void Submit(ObjectClass const *, LayerType) {SubmitCount++;}
		void Overlap_Up(CELL, ObjectClass *) {OverlapUpCount++;}
		void Overlap_Down(CELL, ObjectClass *) {OverlapDownCount++;}

		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		int FlagToRedraw;
		int SubmitCount;
		int RemoveCount;
		int OverlapUpCount;
		int OverlapDownCount;
		CellClass Array[MAP_CELL_TOTAL];
};

extern MapClass Map;

/* `ABSTRACT.H:49-140` and `OBJECT.H:55-...`, flattened to the reached
** members. This closure has exactly one concrete object, `OverlayClass`. */
class ObjectClass {
	public:
		ObjectClass(void);
		virtual ~ObjectClass(void) {}

		void Set_Active(void) {IsActive = true; IsRecentlyCreated = true;}
		virtual bool Mark(MarkType mark=MARK_CHANGE);
		virtual bool Limbo(void);
		virtual bool Unlimbo(COORDINATE coord, DirType facing=DIR_N);
		virtual LayerType In_Which_Layer(void) const;
		virtual ObjectTypeClass const & Class_Of(void) const;
		virtual MoveType Can_Enter_Cell(CELL, FacingType facing=FACING_NONE) const
		{
			(void)facing;
			return (MOVE_OK);
		}

		void Mark_For_Redraw(void);
		void Unselect_All_Players(void);
		void Detach_All(bool all=true);
		void Hidden(void);

		COORDINATE Coord;
		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;
		unsigned char SaveLoadPadding[8];

		unsigned IsDown:1;
		unsigned IsToDamage:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
		unsigned IsSelected:1;
		unsigned short IsSelectedMask;
		unsigned IsAnimAttached:1;
		ObjectClass * Next;
		void * Trigger;
		short Strength;
		unsigned char ObjectPadding[16];
};

/* `DEFINES.H:1943`: the shipped transitory pool capacity. */
#define OVERLAY_MAX 1

/* The concrete de-virtualisation of `TFixedIHeapClass<OverlayClass>`. */
#define OVERLAY_POOL_CAP 512

class OverlayHeapClass {
	public:
		OverlayHeapClass(void)
			: ActiveCount(0), Buffer(0), Size(0), TotalCount(0)
		{
			for (int i = 0; i < OVERLAY_POOL_CAP; i++) FreeFlag[i] = false;
		}

		void Set_Heap(void *buffer, int count, int size)
		{
			Buffer = buffer;
			Size = size;
			TotalCount = (count > OVERLAY_POOL_CAP) ? OVERLAY_POOL_CAP : count;
			ActiveCount = 0;
			for (int i = 0; i < OVERLAY_POOL_CAP; i++) FreeFlag[i] = false;
		}

		void * Allocate(void)
		{
			if (ActiveCount < TotalCount) {
				for (int index = 0; index < TotalCount; index++) {
					if (!FreeFlag[index]) {
						ActiveCount++;
						FreeFlag[index] = true;
						void *ptr = (void *)((char *)Buffer + index * Size);
						memset(ptr, 0, (size_t)Size);
						return (ptr);
					}
				}
			}
			return (0);
		}

		int Free(void *pointer)
		{
			if (pointer && ActiveCount) {
				int index = ID(pointer);
				if (index >= 0 && index < TotalCount && FreeFlag[index]) {
					ActiveCount--;
					FreeFlag[index] = false;
					return (true);
				}
			}
			return (false);
		}

		int ID(void const *pointer) const
		{
			if (pointer && Size) {
				return ((int)(((char const *)pointer - (char const *)Buffer) / Size));
			}
			return (-1);
		}

		int Free_All(void)
		{
			ActiveCount = 0;
			for (int i = 0; i < OVERLAY_POOL_CAP; i++) FreeFlag[i] = false;
			return (true);
		}

		int ActiveCount;
		void *Buffer;
		int Size;
		int TotalCount;
		bool FreeFlag[OVERLAY_POOL_CAP];
};

extern OverlayHeapClass Overlays;

/* The de-virtualised `delete this` of `OverlayClass::Mark`. The shipped
** delete-expression runs `~OverlayClass()` and then the pool operator delete;
** the pool memory is static, so it must never reach the Rust allocator. */
void CNC_Overlay_Delete_This(OverlayClass * object);

extern "C" void CNC_OverlayCpp_Pool_Init(void);

/* `CELL.CPP:430-470`: the shipped ordering over the reached cell state. */
inline bool CellClass::Is_Generally_Clear(bool ignore_cloaked) const
{
	(void)ignore_cloaked;
	if (ScenarioInit) return (true);
	if (Overlay != OVERLAY_NONE
	    && (Overlay == OVERLAY_FLAG_SPOT
	        || OverlayTypeClass::As_Reference(Overlay).IsWall)) {
		return (false);
	}
	return (Ground[Land_Type()].Build);
}

/* `CELL.CPP:374-...`'s reached effect: flag the icon for redraw. */
inline void CellClass::Redraw_Objects(bool forced)
{
	(void)forced;
	RedrawCount++;
}

/* `CELL.CPP:1381-...`'s reached effect: a wall cell recomputes its neighbour
** icon. The icon table is not this unit. */
inline void CellClass::Wall_Update(void)
{
	WallUpdateCount++;
}

/* `CELL.CPP:1885-...`'s reached effect: the tiberium overlay-data step. */
inline cnc_long CellClass::Tiberium_Adjust(bool pregame)
{
	(void)pregame;
	TiberiumAdjustCount++;
	if (Overlay != OVERLAY_NONE) {
		if (OverlayTypeClass::As_Reference(Overlay).Land == LAND_TIBERIUM) {
			static int const _adj[9] = {0,1,3,4,6,7,8,10,11};
			int count = 0;
			for (int f = 0; f < FACING_COUNT; f++) {
				CellClass * adj = Adjacent_Cell((FacingType)f);
				if (adj && adj->Overlay != OVERLAY_NONE
				    && OverlayTypeClass::As_Reference(adj->Overlay).Land == LAND_TIBERIUM) {
					count++;
				}
			}
			OverlayData = (unsigned char)_adj[count];
			return ((cnc_long)((OverlayData + 1) * 25));
		}
	}
	return (0);
}

/* `CELL.CPP:1158-...`'s reached effect: the concrete icon table is not this
** unit, so the call is recorded and the icon keeps its placed value. */
inline void CellClass::Concrete_Calc(void)
{
	ConcreteCalcCount++;
}

/* `CELL.CPP:488-...`: the shipped overlay branch, then the clear fallback. */
inline void CellClass::Recalc_Attributes(void)
{
	RecalcCount++;
	if (Overlay != OVERLAY_NONE) {
		Land = OverlayTypeClass::As_Reference(Overlay).Land;
		return;
	}
	Land = LAND_CLEAR;
}

/* `CELL.CPP:1815-1835`: the shipped adjacent-cell walk. */
inline CellClass const * CellClass::Adjacent_Cell(FacingType face) const
{
	if (face == FACING_NONE) return (this);
	if ((unsigned)face >= FACING_COUNT) return (0);
	CELL newcell = ::Adjacent_Cell(Cell_Number(), face);
	if ((unsigned)newcell >= MAP_CELL_TOTAL) return (0);
	return (&Map[newcell]);
}

inline ObjectClass::ObjectClass(void)
	: Coord(0xFFFFFFFFU)
	, IsDown(0)
	, IsToDamage(0)
	, IsToDisplay(0)
	, IsInLimbo(1)
	, IsSelected(0)
	, IsSelectedMask(0)
	, IsAnimAttached(0)
	, Next(0)
	, Trigger(0)
	, Strength(255)
{
}

inline bool ObjectClass::Mark(MarkType mark)
{
	if (!IsInLimbo && IsActive) {
		if (mark == MARK_CHANGE) {
			if (IsToDisplay) return (false);
			if (IsDown) {
				Mark_For_Redraw();
				return (true);
			}
			return (false);
		}
		if (mark == MARK_OVERLAP_UP) {
			if (IsDown) {
				Map.Overlap_Up(Coord_Cell(Coord), this);
				Mark_For_Redraw();
				return (true);
			}
		}
		if (mark == MARK_OVERLAP_DOWN) {
			if (IsDown) {
				Map.Overlap_Down(Coord_Cell(Coord), this);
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
			Map.Overlap_Up(Coord_Cell(Coord), this);
			IsDown = false;
			return (true);
		}
	}
	return (false);
}

inline bool ObjectClass::Limbo(void)
{
	if (GameActive && !IsInLimbo) {
		Unselect_All_Players();
		Detach_All();
		Mark(MARK_UP);
		Map.Remove(this, In_Which_Layer());
		Hidden();
		IsInLimbo = true;
		IsToDisplay = false;
		return (true);
	}
	return (false);
}

inline bool ObjectClass::Unlimbo(COORDINATE coord, DirType)
{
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
				}
				return (true);
			}
		}
	}
	return (false);
}

inline LayerType ObjectClass::In_Which_Layer(void) const { return (LAYER_GROUND); }

inline ObjectTypeClass const & ObjectClass::Class_Of(void) const
{
	static ObjectTypeClass dummy;
	return (dummy);
}

inline void ObjectClass::Mark_For_Redraw(void)
{
	if (!IsToDisplay) {
		IsToDisplay = true;
		Map.Flag_To_Redraw(false);
	}
}

inline void ObjectClass::Unselect_All_Players(void)
{
	IsSelected = false;
	IsSelectedMask = 0;
}

inline void ObjectClass::Detach_All(bool)
{
	Map.Remove(this, In_Which_Layer());
}

inline void ObjectClass::Hidden(void) {}

#endif
