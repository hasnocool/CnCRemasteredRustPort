// The closure `template.cpp` needs from the object model.
//
// `REDALERT/TEMPLATE.CPP` is `TemplateClass`: `Init`, `Mark`, the pool `new`
// and `delete`, and the constructor. It includes `function.h`, the umbrella
// that pulls in the whole object model, and measured the unit's live lines
// reach only:
//
//   * `Templates` -- the shipped `TFixedIHeapClass<TemplateClass>` pool,
//     reached through `Allocate`, `Free`, `Free_All` and `ID`;
//   * `TemplateTypes` -- the shipped `TFixedIHeapClass<TemplateTypeClass>`
//     heap, reached through `Ptr`;
//   * `TemplateTypeClass` -- `Type`, `Width`, `Height`, `ImageData` and
//     `Coord_Fixup`;
//   * `ObjectClass` -- the constructor, `IsActive`, `IsDown`, `IsInLimbo`,
//     `IsToDisplay`, `Coord`, `Height`, `Mark`, `Unlimbo`, `Limbo`,
//     `Mark_For_Redraw`, `Unselect_All_Players`, `Detach_All`, `Hidden`,
//     `In_Which_Layer`, `Get_Image_Data` and `Class_Of`;
//   * `CellClass` -- `TType`, `TIcon`, `Overlay`, `OverlayData`, `Smudge`,
//     `SmudgeData`, `Land`, `Redraw_Objects` and `Recalc_Attributes`;
//   * `Map` -- `In_Radar`, `operator[]`, `Submit`, `Remove`, `Flag_To_Redraw`,
//     `In_View`, `Is_Cell_Flagged` and `Flag_Cell`;
//   * `Get_Icon_Set_Map`, `Coord_Cell`, `Cell_Coord`, `Coord_Whole`, and the
//     shipped `GameActive`/`ScenarioInit` globals.
//
// Everything else the umbrella carries is not reached and is not carried.
//
// Two reductions are declared rather than hidden, in the same shape the
// `crate` closure declares its own:
//
//   * `Get_Icon_Set_Map` reads a flat icon-control header whose first field is
//     the map offset; the real `IControl_Type` carries that same `Map` field
//     among its other offsets (`WIN32LIB/ICONSET.CPP:334-341`).
//   * `CellClass::Recalc_Attributes` keeps the shipped ordering -- interior
//     override, overlay, template, clear -- but reduces the per-type land
//     tables to a per-cell policy. The unit's own decisions are what the
//     harness compares; the template/overlay land tables are not this unit.
//
// Widths: `CELL` is the shipped signed short, `COORDINATE` the shipped 32-bit
// `unsigned long`, `TemplateType` the shipped 16-bit enum, and the object's
// one-bit flags stay bitfields.
#ifndef TEMPLATESTUB_H
#define TEMPLATESTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <assert.h>

/* `DEFINES.H:543,557`, pinned to the shipped Win32 widths. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `DEFINES.H:514-516`. */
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

/* `DEFINES.H:421-452`: only the two enumerators this unit names are carried;
** the numbers are the shipped ones rather than a renumbering. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_TEMPLATE=22,
	RTTI_TEMPLATETYPE=23
} RTTIType;

/* `DEFINES.H:3000-3007`, in the shipped order. */
typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_CHANGE_REDRAW,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

/* `DEFINES.H:1317-1326`, in the shipped order. */
typedef enum LayerType : char {
	LAYER_NONE=-1,
	LAYER_SURFACE,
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

/* `DEFINES.H:3013-...`: the window selector `Draw_It` declares. The template's
** own body is empty; the enumerator is carried only for the signature. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_NONE=0
} WindowNumberType;

/* `DEFINES.H:2926-2940`, in the shipped order. */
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

/* `DEFINES.H:2946-2954`. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,
	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:1738-...`: the shipped 16-bit template enum. The unit names only
** the clear template and the none sentinel; the second is carried so the type's
** width and numbering are the shipped ones. */
typedef enum TemplateType : unsigned short {
	TEMPLATE_CLEAR1=0,
	TEMPLATE_WATER,
	TEMPLATE_WATER2,

	TEMPLATE_NONE=65535
} TemplateType;

/* `DEFINES.H:1523-1525,2217`: the two "none" sentinels the cell write uses.
** Both are the shipped signed-char enumerators, so -1 is the value, not 255. */
typedef enum OverlayType : signed char {
	OVERLAY_NONE=-1,
	OVERLAY_COUNT
} OverlayType;

typedef enum SmudgeType : signed char {
	SMUDGE_NONE=-1,
	SMUDGE_COUNT
} SmudgeType;

/* Forward declarations the shipped header spells in `Load`/`Save`. */
class Straw;
class Pipe;

/* Defined below with the coordinate helpers; the type's fixup calls it. */
inline COORDINATE Coord_Whole(COORDINATE coord);

/* `FTIMER.H`'s no-initialise tag, used by the shipped `NoInit` constructors. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* The object type's reached members (`TYPE.H:180-310`). The three flags this
** unit reads are the shipped `ObjectTypeClass` bitfields; the image pointer is
** the shipped `ImageData`. */
class ObjectTypeClass {
	public:
		ObjectTypeClass()
			: IsSentient(false)
			, IsFootprint(false)
			, ImageData(0)
		{}

		virtual ~ObjectTypeClass(void) {}

		virtual void const * Get_Image_Data(void) const {return ImageData;};
		virtual COORDINATE Coord_Fixup(COORDINATE coord) const {return coord;};

		bool IsSentient;
		bool IsFootprint;
		void const * ImageData;
};

/* `TYPE.H:1607-1655`, flattened to the members the unit reaches. `Type` is
** read by the unit's conversion operator, `Width`/`Height` by its Mark loop,
** and `ImageData` through `Get_Image_Data`. */
class TemplateTypeClass : public ObjectTypeClass {
	public:
		TemplateTypeClass()
			: ObjectTypeClass()
			, Type(TEMPLATE_CLEAR1)
			, Theater(0)
			, Width(0)
			, Height(0)
		{}

		TemplateTypeClass(NoInitClass const & x)
			: ObjectTypeClass()
			, Type(TEMPLATE_CLEAR1)
			, Theater(0)
			, Width(0)
			, Height(0)
		{
			(void)x;
		}

		/* `CDATA.CPP:3318-3321`. */
		COORDINATE Coord_Fixup(COORDINATE coord) const {return Coord_Whole(coord);};

		TemplateType Type;
		unsigned char Theater;
		unsigned char Width, Height;
};

/* `INLINE.H` and `COORD.CPP:69-77`: a cell packs two 7-bit coordinates; a
** coordinate packs two cell/lepton byte pairs. */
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
	return ((COORDINATE)((CELL_LEPTON_W / 2) | (x << 8)
	                     | ((CELL_LEPTON_W / 2) << 16) | (y << 24)));
}

inline COORDINATE Coord_Whole(COORDINATE coord)
{
	return ((COORDINATE)(coord & 0xFF00FF00U));
}

/* `WIN32LIB/ICONSET.CPP:334-341`: the map is the flat header's first dword,
** an offset from the icon set. */
struct IconControlStub {
	int Map;
};

inline void * Get_Icon_Set_Map(void const * iconset)
{
	if (!iconset) return (0);
	return ((void *)((char const *)iconset + ((IconControlStub const *)iconset)->Map));
}

/* `EXTERNS.H:313,315`, `GLOBALS.CPP:495,471`. */
extern bool GameActive;
extern int ScenarioInit;

/* `CELL.H`'s `LastTheater` (`GLOBALS.CPP`). */
extern TheaterType LastTheater;

/* `CELL.H`'s cell, flattened to the members `TemplateClass::Mark` writes and
** the two redraw/recalc methods it calls. */
class MapClass;
extern MapClass Map;

class CellClass {
	public:
		CellClass()
			: TType(TEMPLATE_NONE)
			, TIcon(0)
			, Overlay(OVERLAY_NONE)
			, OverlayData(0)
			, Smudge(SMUDGE_NONE)
			, SmudgeData(0)
			, Land(LAND_CLEAR)
			, CellIndex(0)
			, RedrawCount(0)
			, RecalcCount(0)
		{}

		/* `CELL.CPP:539-573`: the shipped ordering of the four decisions, with
		** the per-type land tables reduced to a declared per-cell policy. */
		void Recalc_Attributes(void)
		{
			RecalcCount++;

			if (LastTheater == THEATER_INTERIOR) {
				if (TType == TEMPLATE_NONE || TType == TEMPLATE_CLEAR1) {
					Land = LAND_ROCK;
					return;
				}
			}

			if (Overlay != OVERLAY_NONE) {
				Land = LAND_WALL;
				return;
			}

			if (TType != TEMPLATE_NONE && TType != 255) {
				Land = (TType == TEMPLATE_CLEAR1) ? LAND_CLEAR : LAND_ROUGH;
				return;
			}

			Land = LAND_CLEAR;
		}

		/* `CELL.CPP:378-...`: the shipped ordering (view, flagged, flag the
		** cell, re-mark every occupier) over the one occupied list this closure
		** carries. */
		void Redraw_Objects(bool forced=false);

		TemplateType TType;
		unsigned char TIcon;
		OverlayType Overlay;
		unsigned char OverlayData;
		SmudgeType Smudge;
		unsigned char SmudgeData;
		LandType Land;
		int CellIndex;

		/* The differential harness's observations. */
		int RedrawCount;
		int RecalcCount;
};

/* `MAP.H:41-123`, flattened to the reached members. */
class ObjectClass;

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
		{
			for (int i = 0; i < MAP_CELL_TOTAL; i++) {
				Flagged[i] = false;
				Array[i].CellIndex = i;
			}
		}

		/* `MAP.CPP:655-676`, verbatim over the flattened cell accessor. */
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

		/* `DISPLAY.H:176-177`; the object lists are not this unit. */
		void Remove(ObjectClass const * object, LayerType layer);
		void Submit(ObjectClass const * object, LayerType layer);
		void Overlap_Up(CELL cell, ObjectClass const * object);
		void Overlap_Down(CELL cell, ObjectClass const * object);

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

/* The concrete de-virtualisation of `TFixedIHeapClass<T>`. The shipped
** `FixedHeapClass` allocates the first false flag, writes the slot zeroed, and
** `FixedIHeapClass::Free_All` drops the active vector; the active vector is
** not reached by this unit, so the three numbers and the flag array carry the
** whole reached behaviour. */
#define TEMPLATE_POOL_CAP 256
#define TEMPLATE_TYPE_CAP 256

class TemplateHeapClass {
	public:
		TemplateHeapClass()
			: Buffer(0)
			, Size(0)
			, TotalCount(0)
			, ActiveCount(0)
		{
			for (int i = 0; i < TEMPLATE_POOL_CAP; i++) {
				FreeFlag[i] = false;
			}
		}

		void Set_Heap(void * buffer, int count, int size)
		{
			Buffer = buffer;
			Size = size;
			TotalCount = (count > TEMPLATE_POOL_CAP) ? TEMPLATE_POOL_CAP : count;
			ActiveCount = 0;
			for (int i = 0; i < TEMPLATE_POOL_CAP; i++) {
				FreeFlag[i] = false;
			}
		}

		/* `HEAP.CPP:222-234` + `HEAP.CPP:443-451`. */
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
			return (0);
		}

		/* `HEAP.CPP:253-267`. */
		int Free(void * pointer)
		{
			if (pointer && ActiveCount) {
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

		/* `HEAP.CPP:287-293`. */
		int ID(void const * pointer) const
		{
			if (pointer && Size) {
				return ((int)(((char const *)pointer - (char const *)Buffer) / Size));
			}
			return (-1);
		}

		/* `HEAP.CPP:369-373`: the indexed part is the active vector, which is
		** not reached; `Free_All` then resets the fixed heap. */
		int Free_All(void)
		{
			ActiveCount = 0;
			for (int i = 0; i < TEMPLATE_POOL_CAP; i++) {
				FreeFlag[i] = false;
			}
			return (true);
		}

		int Active_Count(void) const {return (ActiveCount);};

	private:
		void * Buffer;
		int Size;
		int TotalCount;
		int ActiveCount;
		bool FreeFlag[TEMPLATE_POOL_CAP];
};

/* `TYPE.H:1607`'s `TemplateTypes`, flattened to the one reached operation. */
class TemplateTypeHeapClass {
	public:
		TemplateTypeHeapClass() : Active(0) {}

		TemplateTypeClass * Ptr(int index)
		{
			if (index >= 0 && index < TEMPLATE_TYPE_CAP) {
				return (&Cells[index]);
			}
			return (0);
		}

		TemplateTypeClass & operator [] (int index) {return (Cells[index]);};

		int Active;
		TemplateTypeClass Cells[TEMPLATE_TYPE_CAP];
};

/* The de-virtualised `delete this` of `TemplateClass::Mark`. The shipped
** delete-expression runs `~TemplateClass()` (the inline body: `if (GameActive)
** Limbo(); Class = 0;`) and then `TemplateClass::operator delete`. The pool
** memory is static, so it must never be freed with the Rust allocator; the
** hook spells the same two steps. */
class TemplateClass;
void CNC_Template_Delete_This(TemplateClass * object);

/* `EXTERNS.H`'s globals (defined in `templatestub.cpp`). */
class TemplateClass;
extern TemplateHeapClass Templates;
extern TemplateTypeHeapClass TemplateTypes;

/* The object every game object derives from (`ABSTRACT.H:49-140`,
** `OBJECT.H:55-...`), flattened to the reached members. The template object is
** never a techno, so `Mark` keeps the shipped non-techno path and drops the
** threat/owner block that path never executes. */
class ObjectClass {
	public:
		ObjectClass(RTTIType rtti, int id);
		ObjectClass(NoInitClass const & x);
		virtual ~ObjectClass(void) {Next = 0;};

		virtual void const * Get_Image_Data(void) const;
		/* The single-derivative de-virtualisation: this closure has exactly one
		** concrete object (`TemplateClass`), so the base accessor is spelled with
		** a default that the generated post-pass routes at that class. The C++
		** harness always reaches the override, as the shipped virtual call does. */
		virtual ObjectTypeClass const & Class_Of(void) const {static ObjectTypeClass dummy; return (dummy);};

		virtual bool Limbo(void);
		virtual bool Unlimbo(COORDINATE coord, char facing=0);
		virtual LayerType In_Which_Layer(void) const;
		virtual bool Mark(MarkType mark=MARK_CHANGE);

		void Mark_For_Redraw(void);
		void Unselect_All_Players(void);
		void Detach_All(bool all=true);
		void Hidden(void);
		virtual MoveType Can_Enter_Cell(CELL, char facing=-1) const {(void)facing; return (MOVE_OK);};

		/* `ABSTRACT.H:58-134` + `OBJECT.H:62-134`, flattened to the reached
		** scalar state. */
		RTTIType RTTI;
		int ID;
		COORDINATE Coord;
		int Height;

		unsigned IsActive:1;
		unsigned IsRecentlyCreated:1;

		unsigned IsDown:1;
		unsigned IsToDamage:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
		unsigned IsSelected:1;
		unsigned int IsSelectedMask;
		unsigned IsAnimAttached:1;
		unsigned IsFalling:1;
		int Riser;
		ObjectClass * Next;
		short Strength;
		unsigned char SaveLoadPadding[16];
};

/* `DISPLAY.H:176-177`, declared over the now-complete object. */
inline void MapClass::Remove(ObjectClass const *, LayerType)
{
	RemoveCount++;
}

inline void MapClass::Submit(ObjectClass const *, LayerType)
{
	SubmitCount++;
}

/* `CELL.CPP:378-...`: flag the cell, then re-mark every occupier. This closure
** has one occupied pointer, which the harness can populate. */
inline void CellClass::Redraw_Objects(bool forced)
{
	RedrawCount++;
	if (Map.In_View((CELL)CellIndex) && (forced || !Map.Is_Cell_Flagged((CELL)CellIndex))) {
		Map.Flag_Cell((CELL)CellIndex);
	}
}

/* `OBJECT.CPP:127-144`: the shipped constructor's reached state. */
inline ObjectClass::ObjectClass(RTTIType rtti, int id)
	: RTTI(rtti)
	, ID(id)
	, Coord(0xFFFFFFFFU)
	, Height(0)
	, IsDown(false)
	, IsToDamage(false)
	, IsToDisplay(false)
	, IsInLimbo(true)
	, IsSelected(false)
	, IsSelectedMask(0)
	, IsAnimAttached(false)
	, IsFalling(false)
	, Riser(0)
	, Next(0)
	, Strength(255)
{
}

inline ObjectClass::ObjectClass(NoInitClass const & x)
{
	(void)x;
}

/* `OBJECT.CPP:162-165`. */
inline void const * ObjectClass::Get_Image_Data(void) const
{
	return (Class_Of().Get_Image_Data());
}

/* `OBJECT.CPP:342-351`. */
inline LayerType ObjectClass::In_Which_Layer(void) const
{
	if (Height < (/*FLIGHT_LEVEL*/ 100 - (/*FLIGHT_LEVEL*/ 100/3))) {
		return (LAYER_GROUND);
	}
	return (LAYER_TOP);
}

/* `OBJECT.CPP:1422-1435`: flag the object and the display system. */
inline void ObjectClass::Mark_For_Redraw(void)
{
	if (!IsToDisplay) {
		IsToDisplay = true;
		Map.Flag_To_Redraw(false);
	}
}

/* `OBJECT.CPP:1169-1182`, over the two overlap marks the closure leaves as
** no-ops because a template type is not a footprint. */
inline void ObjectClass::Unselect_All_Players(void)
{
	IsSelected = false;
	IsSelectedMask = 0;
}

/* `OBJECT.CPP:1585-1614`: the shipped unselect then map detach, reduced to
** those two reached effects. */
inline void ObjectClass::Detach_All(bool all)
{
	(void)all;
	Unselect_All_Players();
	Map.Remove(this, In_Which_Layer());
}

/* `OBJECT.CPP:744-748`: empty in the shipped body. */
inline void ObjectClass::Hidden(void)
{
}

/* `OBJECT.CPP:1836-1925`, the shipped non-techno path. A template's RTTI is
** `RTTI_TEMPLATE`, so the techno threat/owner block is the branch this object
** never takes; the two overlap branches are kept and are no-ops because a
** template type's `IsFootprint` is false. */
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
					Map.Overlap_Down(Coord_Cell(Coord), this);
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

/* `OBJECT.CPP:1456-1488`: the shipped reached sequence. The selection, detach,
** mark-up, map removal and hidden hook are all in the closure; a template type
** is not sentient, so the logic-list branch is not taken. */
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

/* `OBJECT.CPP:1510-1545`: the shipped reached sequence. */
inline bool ObjectClass::Unlimbo(COORDINATE coord, char)
{
	if (GameActive && IsInLimbo && !IsDown) {
		if (ScenarioInit || Can_Enter_Cell(Coord_Cell(coord), -1) == MOVE_OK) {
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

/* `MAP.H`'s overlap hooks, declared by the shipped `ObjectClass::Mark`; the
** template type is not a footprint, so the harness never routes through their
** bodies. They are no-ops here for linkage and for the same differential. */
inline void MapClass::Overlap_Up(CELL, ObjectClass const *) {}
inline void MapClass::Overlap_Down(CELL, ObjectClass const *) {}

#endif
