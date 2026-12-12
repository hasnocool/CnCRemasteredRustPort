#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `smudge.cpp` needs from the object model.
//
// `TIBERIANDAWN/SMUDGE.CPP` includes `function.h`, the umbrella that expands to
// the whole object model. Measured, the unit's 144 own live lines reach only
// the names below, and every one of them is supplied here, flattened to the
// members the unit actually reads or calls:
//
//   * `ObjectClass` / `AbstractClass` -- the constructor, `Set_Active`,
//     `IsActive`, `IsRecentlyCreated`, `IsDown`, `IsInLimbo`, `IsToDisplay`,
//     `Coord`, `Mark`, `Limbo`, `Unlimbo`, `Mark_For_Redraw`,
//     `Unselect_All_Players`, `Detach_All`, `Hidden`, `In_Which_Layer` and
//     `Class_Of`. The bodies are the shipped `OBJECT.CPP` ones reduced to the
//     path a smudge object takes: a smudge is not techno (`RTTI_SMUDGE`), so
//     the threat/owner block in `ObjectClass::Mark` is not reached.
//   * `SmudgeTypeClass` -- `Type`, `Width`, `Height`, `IsCrater`, `IsBib`,
//     `IniName`, `As_Reference` and `From_Name`. The fifteen shipped records
//     are spelled with the values `SDATA.CPP:49-197` constructs them with.
//   * `OverlayTypeClass::As_Reference(...).IsWall`, which `Disown` reads.
//   * `CellClass` -- `Smudge`, `SmudgeData`, `Owner`, `Overlay`,
//     `Is_Generally_Clear`, `Redraw_Objects`, `Spot_Index`.
//   * `MapClass` -- `In_Radar`, `operator[]`, `Overlap_Up`, `Remove`,
//     `Submit`, `In_View`, `Is_Cell_Flagged`, `Flag_Cell`, `Flag_To_Redraw`.
//   * `WWGetPrivateProfileString` / `WWWritePrivateProfileString` -- the shipped
//     `PROFILE.CPP` scanner and writer, copied into `smudgestub.cpp`.
//   * `min`, the coordinate helpers, the shipped enums, `GameActive`, and the
//     `Smudges` pool the unit's own `operator new`/`delete` allocate from.
//
// Declared reductions (both halves of the differential harness compile this
// same file, so they are compared against the same policy, not hidden):
//
//   1. `CellClass::Is_Generally_Clear` keeps the shipped decision order but
//      the closure carries no occupier lists and no `Ground` land tables, so
//      measured for the unit's one call shape it reduces to: a wall overlay or
//      a flag blocks the cell; everything else is clear.
//   2. `Redraw_Objects` keeps the shipped view/flagged/flag-cell order, but the
//      closure carries no object lists, so the occupier re-mark loop is the
//      one part that is not carried.
//   3. `OverlayTypeClass::As_Reference` answers from the type records, which
//      `Disown` reads only for `IsWall`.
#ifndef SMUDGESTUB_H
#define SMUDGESTUB_H

#include <assert.h>
#include <ctype.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* `DEFINES.H:543,557,520`, pinned to the shipped Win32 widths. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;
typedef unsigned short TARGET;

/* `DEFINES.H:514-516`: the map is 128 by 128 cells. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)

/* `DISPLAY.H:44-52`: a cell is one 24-pixel icon, 256 leptons square. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_LEPTON_W ICON_LEPTON_W
#define CELL_LEPTON_H ICON_LEPTON_H

/* `DEFINES.H:193-220`, in the shipped order. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_TERRAIN,
	RTTI_ABSTRACTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H:2041-2050`, in the shipped order. */
typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

/* `DEFINES.H:758-770`. */
typedef enum LayerType : char {
	LAYER_NONE=-1,
	LAYER_GROUND,
	LAYER_AIR,
	LAYER_TOP,
	LAYER_COUNT,
	LAYER_FIRST=0
} LayerType;

/* `DEFINES.H:655-670`. */
typedef enum HousesType : char {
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

/* `DEFINES.H:1971-1982`. */
typedef enum LandType : unsigned char {
	LAND_CLEAR,
	LAND_ROAD,
	LAND_WATER,
	LAND_ROCK,
	LAND_WALL,
	LAND_TIBERIUM,
	LAND_BEACH,
	LAND_COUNT
} LandType;

/* `DEFINES.H:929-963`, in the shipped order. */
typedef enum OverlayType : char {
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

/* `DEFINES.H:1385-1403`, in the shipped order. */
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

/* `DEFINES.H:2072-2085`. */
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

/* `DEFINES.H:2118-...`. Only the default argument of `Unlimbo` is named. */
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

/* `DEFINES.H:2677-...`. */
typedef enum GameEnum : unsigned char {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `DEFINES.H:...`; the window selector the empty `Draw_It` declares. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN=0
} WindowNumberType;

/* `DEFINES.H:...`; the armor selector the type record carries. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE=0,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,
	ARMOR_COUNT
} ArmorType;

/* `DEFINES.H:...`; the move result `Unlimbo` compares against. */
typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,
	MOVE_COUNT
} MoveType;

/* `TARGET.H:44-58`; the template's target kind. */
typedef enum KindType : unsigned char {
	KIND_NONE,
	KIND_CELL,
	KIND_UNIT,
	KIND_INFANTRY,
	KIND_BUILDING,
	KIND_TERRAIN,
	KIND_AIRCRAFT,
	KIND_TEMPLATE,
	KIND_BULLET,
	KIND_ANIMATION,
	KIND_TRIGGER,
	KIND_TEAM,
	KIND_TEAMTYPE
} KindType;

/* `TARGET.H:81`. */
#define TARGET_MANTISSA 12
inline TARGET Build_Target(KindType kind, int value)
{
	return (TARGET)((((unsigned)kind) << TARGET_MANTISSA) | (unsigned)value);
}

/* `JSHELL.H`'s `min`, the one instantiation the unit names. */
inline int min(int a, int b) { return (a < b ? a : b); }
#define MIN(a,b) (((a) < (b)) ? (a) : (b))

/* `INLINE.H`'s cell accessors and `COORD.CPP`'s coordinate conversions. */
inline int Cell_X(CELL cell) { return ((int)(((uint16_t)cell) & 0x7FU)); }
inline int Cell_Y(CELL cell) { return ((int)((((uint16_t)cell) >> 7) & 0x7FU)); }
inline CELL XY_Cell(int x, int y)
{
	return ((CELL)((x & 0x7F) | ((y & 0x7F) << 7)));
}
inline LEPTON Coord_X(COORDINATE coord) { return ((LEPTON)(coord & 0xFFFFU)); }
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
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int diff1 = (int)Coord_Y(coord1) - (int)Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	int diff2 = (int)Coord_X(coord1) - (int)Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) return (diff1 + ((unsigned)diff2 / 2));
	return (diff2 + ((unsigned)diff1 / 2));
}

/* The shipped `strtok`/`strcat`/`strcspn` call shapes. `strtok` carries the
** one global cursor; the other two are the bounded helpers the stub uses. */
extern char * SmudgeStrtokState;
inline bool smudge_is_delim(char c, char const *delim)
{
	for (int i = 0; delim[i] != '\0'; i++) {
		if (delim[i] == c) return (true);
	}
	return (false);
}
inline char * smudge_strtok(char *s, char const *delim)
{
	char *p = (s != NULL) ? s : SmudgeStrtokState;
	if (p == NULL) return (NULL);
	while (*p != '\0' && smudge_is_delim(*p, delim)) p++;
	if (*p == '\0') {
		SmudgeStrtokState = NULL;
		return (NULL);
	}
	char *start = p;
	while (*p != '\0' && !smudge_is_delim(*p, delim)) p++;
	if (*p != '\0') {
		*p = '\0';
		SmudgeStrtokState = p + 1;
	} else {
		SmudgeStrtokState = NULL;
	}
	return (start);
}
inline char * smudge_strcat(char *dst, char const *src)
{
	char *p = dst;
	while (*p) p++;
	while ((*p++ = *src++) != '\0') {}
	return (dst);
}
inline int smudge_strcspn(char const *s, char const *reject)
{
	int count = 0;
	for (; s[count] != '\0'; count++) {
		for (int i = 0; reject[i] != '\0'; i++) {
			if (s[count] == reject[i]) return (count);
		}
	}
	return (count);
}
#define strtok smudge_strtok
#define strcat smudge_strcat
#define strcspn smudge_strcspn

/* `FUNCTION.H`'s `WWGetPrivateProfileString` / writer, copied from
** `PROFILE.CPP:210-700` into `smudgestub.cpp`. */
char * WWGetPrivateProfileString(char const *section, char const *entry,
	char const *def, char *retbuffer, int retlen, char *profile);
bool WWWritePrivateProfileString(char const *section, char const *entry,
	char const *string, char *profile);

/* The type record base (`TYPE.H:272-365`), flattened to the members the unit
** reaches. */
class ObjectTypeClass {
	public:
		ObjectTypeClass()
			: Name(0)
			, IsCrushable(false)
			, IsStealthy(false)
			, IsSelectable(false)
			, IsLegalTarget(false)
			, IsInsignificant(false)
			, IsImmune(false)
			, IsFlammable(false)
			, IsSentient(false)
			, Armor(ARMOR_NONE)
			, MaxStrength(0)
			, ImageData(0)
			, RadarIcon(0)
		{
			IniName[0] = '\0';
		}

		virtual ~ObjectTypeClass(void) {}

		virtual void const * Get_Image_Data(void) const { return ImageData; }
		virtual COORDINATE Coord_Fixup(COORDINATE coord) const { return coord; }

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
		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsFlammable:1;
		unsigned IsSentient:1;
		ArmorType Armor;
		unsigned short MaxStrength;
		void const *ImageData;
		void const *RadarIcon;
};

/* `TYPE.H:1952-2000`, flattened to the members the unit reads. */
#define SMUDGE_TYPE_CAP 16

class SmudgeTypeClass : public ObjectTypeClass {
	public:
		SmudgeTypeClass()
			: ObjectTypeClass()
			, Type(SMUDGE_NONE)
			, FullName(0)
			, Width(0)
			, Height(0)
			, IsCrater(false)
			, IsBib(false)
		{}

		static SmudgeType From_Name(char const *name);
		static SmudgeTypeClass const & As_Reference(SmudgeType type);

		SmudgeType Type;
		int FullName;
		int Width;
		int Height;
		unsigned IsCrater:1;
		unsigned IsBib:1;
};

/* `TYPE.H:1832-1922`, flattened to the members `Disown` reads. */
#define OVERLAY_TYPE_CAP 32

class OverlayTypeClass : public ObjectTypeClass {
	public:
		OverlayTypeClass()
			: ObjectTypeClass()
			, Type(OVERLAY_NONE)
			, FullName(0)
			, Land(LAND_CLEAR)
			, DamageLevels(0)
			, DamagePoints(0)
			, IsTheater(false)
			, IsWall(false)
			, IsHigh(false)
			, IsTiberium(false)
			, IsWooden(false)
			, IsCrate(false)
			, IsRadarVisible(false)
		{}

		static OverlayType From_Name(char const *name);
		static OverlayTypeClass const & As_Reference(OverlayType type);

		OverlayType Type;
		int FullName;
		LandType Land;
		int DamageLevels;
		int DamagePoints;
		unsigned IsTheater:1;
		unsigned IsWall:1;
		unsigned IsHigh:1;
		unsigned IsTiberium:1;
		unsigned IsWooden:1;
		unsigned IsCrate:1;
		unsigned IsRadarVisible:1;
};

/* The type records, filled by `Smudge_Type_Pool_Init` in `smudgestub.cpp`. */
extern SmudgeTypeClass SmudgeTypeRecords[SMUDGE_TYPE_CAP];
extern OverlayTypeClass OverlayTypeRecords[OVERLAY_TYPE_CAP];
void Smudge_Type_Pool_Init(void);

/* `DEFINES.H:...`; the ground table's `Build` flag. */
struct GroundType {
	bool Build;
};
extern GroundType Ground[LAND_COUNT];

/* `EXTERNS.H`'s `Special` struct, flattened to the one flag the unit reads. */
struct SpecialClass {
	bool IsGross;
};
extern SpecialClass Special;

/* `EXTERNS.H`'s globals (defined in `smudgestub.cpp`). */
extern bool GameActive;
extern int ScenarioInit;
extern GameType GameToPlay;
extern int CrateCount;
extern cnc_long ShapeBufferSize;

/* Forward declarations. */
class FileClass;
class AbstractClass;
class ObjectClass;
class MapClass;
class SmudgeClass;
extern MapClass Map;

/* The cell (`CELL.H:46-...`), flattened to the members `SmudgeClass::Mark`
** writes and the methods it calls. */
class CellClass {
	public:
		CellClass()
			: TType(255)
			, TIcon(0)
			, Overlay(OVERLAY_NONE)
			, OverlayData(0)
			, Smudge(SMUDGE_NONE)
			, SmudgeData(0)
			, Owner(HOUSE_NONE)
			, Land(LAND_CLEAR)
			, CellIndex(0)
			, RedrawCount(0)
		{}

		bool Is_Generally_Clear(bool ignore_cloaked=false) const;
		static int Spot_Index(COORDINATE coord);
		void Redraw_Objects(bool forced=false);
		CellClass * Adjacent_Cell(FacingType face);
		CELL Cell_Number(void) const { return (CELL)CellIndex; }
		LandType Land_Type(void) const { return Land; }

		unsigned char TType;
		unsigned char TIcon;
		OverlayType Overlay;
		unsigned char OverlayData;
		SmudgeType Smudge;
		unsigned char SmudgeData;
		HousesType Owner;
		LandType Land;
		int CellIndex;
		int RedrawCount;
};

/* `OBJECT.H:55-...` and `ABSTRACT.H:49-140`, flattened to the reached
** members. A smudge is never techno, so `Mark` keeps the shipped non-techno
** path. */
class AbstractClass {
};

class ObjectClass : public AbstractClass {
	public:
		ObjectClass(void);
		virtual ~ObjectClass(void) {}

		void Set_Active(void) { IsActive = true; IsRecentlyCreated = true; }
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

		/* `ABSTRACT.H:58-134`. */
		COORDINATE Coord;
		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;
		unsigned char SaveLoadPadding[8];

		/* `OBJECT.H:62-134`. */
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

/* `MAP.H:43-...`, flattened to the reached members. */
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

		/* `MAP.CPP:428-432`, verbatim over the flattened cell accessor. */
		bool In_Radar(CELL cell) const
		{
			if ((unsigned)cell & 0xF000U) return (false);
			return ((unsigned)(Cell_X(cell) - MapCellX) < (unsigned)MapCellWidth
			        && (unsigned)(Cell_Y(cell) - MapCellY) < (unsigned)MapCellHeight);
		}

		CellClass & operator [] (CELL cell) { return (Array[cell]); }
		CellClass const & operator [] (CELL cell) const { return (Array[cell]); }
		CellClass & operator [] (int cell) { return (Array[cell]); }
		CellClass const & operator [] (int cell) const { return (Array[cell]); }
		CellClass & operator [] (COORDINATE coord) { return (Array[Coord_Cell(coord)]); }
		CellClass const & operator [] (COORDINATE coord) const
		{
			return (Array[Coord_Cell(coord)]);
		}

		bool In_View(CELL) const { return (true); }
		bool Is_Cell_Flagged(CELL cell) const { return (Flagged[cell]); }
		void Flag_Cell(CELL cell) { Flagged[cell] = true; }
		void Flag_To_Redraw(bool) { FlagToRedraw++; }

		void Remove(ObjectClass const *, LayerType) { RemoveCount++; }
		void Submit(ObjectClass const *, LayerType) { SubmitCount++; }
		void Overlap_Up(CELL, ObjectClass const *) {}
		void Overlap_Down(CELL, ObjectClass const *) {}
		void Detach(ObjectClass *) {}

		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		int FlagToRedraw;
		int SubmitCount;
		int RemoveCount;
		CellClass Array[MAP_CELL_TOTAL];
		bool Flagged[MAP_CELL_TOTAL];
};

/* `OBJECT.CPP:292-307`: the shipped constructor's reached state. */
inline ObjectClass::ObjectClass(void)
	: Coord(0xFFFFFFFFU)
	, IsDown(false)
	, IsToDamage(false)
	, IsToDisplay(false)
	, IsInLimbo(true)
	, IsSelected(false)
	, IsSelectedMask(0)
	, IsAnimAttached(false)
	, Next(0)
	, Trigger(0)
	, Strength(255)
{
}

/* `OBJECT.CPP:1491-1567`, the non-techno path. */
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

/* `OBJECT.CPP:1142-1185`. */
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

/* `OBJECT.CPP:1193-1236`. */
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

/* `OBJECT.CPP:394-397`. */
inline LayerType ObjectClass::In_Which_Layer(void) const
{
	return (LAYER_GROUND);
}

/* The shipped base is pure; this closure has exactly one concrete object, so
** the default is a declared reduction the generated post-pass routes at
** `SmudgeClass`. */
inline ObjectTypeClass const & ObjectClass::Class_Of(void) const
{
	static ObjectTypeClass dummy;
	return (dummy);
}

/* `OBJECT.CPP:1111-1139`. */
inline void ObjectClass::Mark_For_Redraw(void)
{
	if (!IsToDisplay) {
		IsToDisplay = true;
		Map.Flag_To_Redraw(false);
	}
}

/* `OBJECT.CPP:781-800`. */
inline void ObjectClass::Unselect_All_Players(void)
{
	if (In_Which_Layer() == LAYER_GROUND) Mark(MARK_OVERLAP_UP);
	IsSelected = false;
	IsSelectedMask = 0;
	if (In_Which_Layer() == LAYER_GROUND) Mark(MARK_OVERLAP_DOWN);
}

/* `OBJECT.CPP:1242-...`. */
inline void ObjectClass::Detach_All(bool)
{
	if (In_Which_Layer() == LAYER_GROUND) Mark(MARK_OVERLAP_UP);
	Map.Detach(this);
}

/* `OBJECT.CPP:572`. */
inline void ObjectClass::Hidden(void) {}

/* `CELL.CPP:430-470`, with the occupier lists and land tables reduced to the
** declared policy. */
inline bool CellClass::Is_Generally_Clear(bool) const
{
	if (ScenarioInit) return (true);
	if (Smudge != SMUDGE_NONE && SmudgeTypeClass::As_Reference(Smudge).IsBib
	    && Owner != HOUSE_NONE) {
		return (false);
	}
	if (Overlay != OVERLAY_NONE
	    && (Overlay == OVERLAY_FLAG_SPOT
	        || OverlayTypeClass::As_Reference(Overlay).IsWall)) {
		return (false);
	}
	return (Ground[Land].Build);
}

/* `CELL.CPP:1606-1628`, verbatim. */
inline int CellClass::Spot_Index(COORDINATE coord)
{
	COORDINATE rel = coord & 0x00FF00FFU;
	if (Distance(rel, 0x00800080U) < 60) return (0);
	int index = 0;
	if (Coord_X(rel) > 0x80) index |= 0x01;
	if (Coord_Y(rel) > 0x80) index |= 0x02;
	return (index + 1);
}

/* `CELL.CPP:374-415`: the shipped view/flag gate, with the occupier re-mark
** loop omitted (declared reduction). */
inline void CellClass::Redraw_Objects(bool forced)
{
	RedrawCount++;
	if (Map.In_View(Cell_Number())
	    && (forced || !Map.Is_Cell_Flagged(Cell_Number()))) {
		Map.Flag_Cell(Cell_Number());
	}
}

/* `CELL.CPP`'s `Adjacent_Cell`, over the map array. */
inline CellClass * CellClass::Adjacent_Cell(FacingType face)
{
	static int const offsets[FACING_COUNT] = {
		-MAP_CELL_W, -MAP_CELL_W + 1, 1, MAP_CELL_W + 1,
		MAP_CELL_W, MAP_CELL_W - 1, -1, -MAP_CELL_W - 1
	};
	if ((int)face < 0 || (int)face >= FACING_COUNT) return (0);
	int cell = CellIndex + offsets[(int)face];
	if (cell < 0 || cell >= MAP_CELL_TOTAL) return (0);
	if ((unsigned)cell & 0xF000U) return (0);
	return (&Map.Array[cell]);
}

/* The concrete `TFixedIHeapClass<SmudgeClass>` surface the unit reaches. */
#define SMUDGE_POOL_CAP 256

class SmudgeHeapClass {
	public:
		SmudgeHeapClass(void)
			: Buffer(0), Size(0), TotalCount(0), ActiveCount(0)
		{
			for (int i = 0; i < SMUDGE_POOL_CAP; i++) FreeFlag[i] = false;
		}

		void Set_Heap(void *buffer, int count, int size)
		{
			Buffer = buffer;
			Size = size;
			TotalCount = (count > SMUDGE_POOL_CAP) ? SMUDGE_POOL_CAP : count;
			ActiveCount = 0;
			for (int i = 0; i < SMUDGE_POOL_CAP; i++) FreeFlag[i] = false;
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
			for (int i = 0; i < SMUDGE_POOL_CAP; i++) FreeFlag[i] = false;
			return (true);
		}

		int ActiveCount;
		void *Buffer;
		int Size;
		int TotalCount;
		bool FreeFlag[SMUDGE_POOL_CAP];
};

extern SmudgeHeapClass Smudges;

/* The de-virtualised `Delete_This` the unit's two call sites use. */
void CNC_Smudge_Delete_This(SmudgeClass *object);

/* The harness's pool init. */
extern "C" void CNC_SmudgeCpp_Pool_Init(void);

#endif
