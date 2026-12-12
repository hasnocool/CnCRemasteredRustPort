#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `template.cpp` needs from the object model.
//
// `TIBERIANDAWN/TEMPLATE.CPP` is 127 own live lines: `Read_INI`, `Write_INI`,
// the two constructors, `As_Target`, `Init`, `Mark` and the pool operators.
// It includes `function.h`, so the extraction routes it at this stub and
// supplies the flattened `ObjectClass` base, the `TemplateTypeClass` records,
// the `CellClass`/`MapClass` surface, the icon-set map header, the shipped
// `PROFILE.CPP` INI scanner and the `Templates` pool.
//
// Declared reductions (both halves of the differential compile this same
// file):
//
//   1. `CellClass::Recalc_Attributes` keeps the shipped ordering (overlay,
//      template, clear) but reduces the per-type land tables to a per-cell
//      policy.
//   2. `Redraw_Objects` keeps the shipped view/flag gate; the occupier list is
//      not this unit.
//   3. `Get_Icon_Set_Map` reads the flat icon-control header's first dword,
//      which is the shipped `IControl_Type::Map` offset.
#ifndef TEMPLATESTUB_H
#define TEMPLATESTUB_H

#include <assert.h>
#include <ctype.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;
typedef unsigned short TARGET;

#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)

#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_LEPTON_W ICON_LEPTON_W
#define CELL_LEPTON_H ICON_LEPTON_H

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

typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

typedef enum LayerType : char {
	LAYER_NONE=-1,
	LAYER_GROUND,
	LAYER_AIR,
	LAYER_TOP,
	LAYER_COUNT,
	LAYER_FIRST=0
} LayerType;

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

typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,
	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:1098-1326`: the unit names only `TEMPLATE_CLEAR1` and
** `TEMPLATE_NONE`; the records carry the full 8-bit width. */
typedef enum TemplateType : unsigned char {
	TEMPLATE_CLEAR1=0,
	TEMPLATE_WATER,
	TEMPLATE_WATER2,
	TEMPLATE_NONE=255,
	TEMPLATE_FIRST=0
} TemplateType;

typedef enum OverlayType : signed char {
	OVERLAY_NONE=-1,
	OVERLAY_COUNT
} OverlayType;

typedef enum SmudgeType : signed char {
	SMUDGE_NONE=-1,
	SMUDGE_COUNT
} SmudgeType;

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

typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN=0
} WindowNumberType;

typedef enum ArmorType : unsigned char {
	ARMOR_NONE=0,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,
	ARMOR_COUNT
} ArmorType;

typedef enum MoveType : unsigned char {
	MOVE_OK,
	MOVE_CLOAK,
	MOVE_MOVING_BLOCK,
	MOVE_DESTROYABLE,
	MOVE_TEMP,
	MOVE_NO,
	MOVE_COUNT
} MoveType;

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

#define TARGET_MANTISSA 12
inline TARGET Build_Target(KindType kind, int value)
{
	return (TARGET)((((unsigned)kind) << TARGET_MANTISSA) | (unsigned)value);
}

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

/* `PROFILE.CPP` scanner/writer, copied into `templatestub.cpp`. */
char * WWGetPrivateProfileString(char const *section, char const *entry,
	char const *def, char *retbuffer, int retlen, char *profile);
bool WWWritePrivateProfileString(char const *section, char const *entry,
	char const *string, char *profile);

extern char * TemplateStrtokState;
inline bool template_is_delim(char c, char const *delim)
{
	for (int i = 0; delim[i] != '\0'; i++) {
		if (delim[i] == c) return (true);
	}
	return (false);
}
inline char * template_strtok(char *s, char const *delim)
{
	char *p = (s != NULL) ? s : TemplateStrtokState;
	if (p == NULL) return (NULL);
	while (*p != '\0' && template_is_delim(*p, delim)) p++;
	if (*p == '\0') {
		TemplateStrtokState = NULL;
		return (NULL);
	}
	char *start = p;
	while (*p != '\0' && !template_is_delim(*p, delim)) p++;
	if (*p != '\0') {
		*p = '\0';
		TemplateStrtokState = p + 1;
	} else {
		TemplateStrtokState = NULL;
	}
	return (start);
}
inline char * template_strcat(char *dst, char const *src)
{
	char *p = dst;
	while (*p) p++;
	while ((*p++ = *src++) != '\0') {}
	return (dst);
}
inline int template_strcspn(char const *s, char const *reject)
{
	int count = 0;
	for (; s[count] != '\0'; count++) {
		for (int i = 0; reject[i] != '\0'; i++) {
			if (s[count] == reject[i]) return (count);
		}
	}
	return (count);
}
#define strtok template_strtok
#define strcat template_strcat
#define strcspn template_strcspn

/* The flat icon-control header (`WIN32LIB/ICONSET.CPP:334-341`). */
struct IconSetStub {
	int Map;
	unsigned char Bytes[256];
};
extern IconSetStub TemplateIconSetData;

inline void * Get_Icon_Set_Map(void const *iconset)
{
	if (!iconset) return (0);
	return ((void *)((char const *)iconset + ((IconSetStub const *)iconset)->Map));
}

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

#define TEMPLATE_TYPE_CAP 32

class TemplateTypeClass : public ObjectTypeClass {
	public:
		TemplateTypeClass()
			: ObjectTypeClass()
			, Type(TEMPLATE_NONE)
			, Theater(0)
			, Land(LAND_CLEAR)
			, FullName(0)
			, Width(0)
			, Height(0)
			, AltLand(LAND_CLEAR)
			, AltIcons(0)
		{}

		static TemplateType From_Name(char const *name);
		static TemplateTypeClass const & As_Reference(TemplateType type);

		TemplateType Type;
		unsigned char Theater;
		LandType Land;
		int FullName;
		unsigned char Width, Height;
		LandType AltLand;
		char const *AltIcons;
};

extern TemplateTypeClass TemplateTypeRecords[TEMPLATE_TYPE_CAP];
void Template_Type_Pool_Init(void);

extern bool GameActive;
extern int ScenarioInit;
extern cnc_long ShapeBufferSize;

class FileClass;
class AbstractClass {};
class ObjectClass;
class MapClass;
class TemplateClass;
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

		void Redraw_Objects(bool forced=false);
		void Recalc_Attributes(void);
		CELL Cell_Number(void) const { return (CELL)CellIndex; }

		TemplateType TType;
		unsigned char TIcon;
		OverlayType Overlay;
		unsigned char OverlayData;
		SmudgeType Smudge;
		unsigned char SmudgeData;
		LandType Land;
		int CellIndex;
		int RedrawCount;
		int RecalcCount;
};

class ObjectClass {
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
			if ((unsigned)cell & 0xF000U) return (false);
			return ((unsigned)(Cell_X(cell) - MapCellX) < (unsigned)MapCellWidth
			        && (unsigned)(Cell_Y(cell) - MapCellY) < (unsigned)MapCellHeight);
		}

		CellClass & operator [] (CELL cell) { return (Array[cell]); }
		CellClass const & operator [] (CELL cell) const { return (Array[cell]); }
		CellClass & operator [] (int cell) { return (Array[cell]); }
		CellClass const & operator [] (int cell) const { return (Array[cell]); }
		CellClass & operator [] (COORDINATE coord) { return (Array[Coord_Cell(coord)]); }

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
	if (In_Which_Layer() == LAYER_GROUND) Mark(MARK_OVERLAP_UP);
	IsSelected = false;
	IsSelectedMask = 0;
	if (In_Which_Layer() == LAYER_GROUND) Mark(MARK_OVERLAP_DOWN);
}

inline void ObjectClass::Detach_All(bool)
{
	if (In_Which_Layer() == LAYER_GROUND) Mark(MARK_OVERLAP_UP);
	Map.Detach(this);
}

inline void ObjectClass::Hidden(void) {}

inline void CellClass::Redraw_Objects(bool forced)
{
	RedrawCount++;
	if (Map.In_View(Cell_Number())
	    && (forced || !Map.Is_Cell_Flagged(Cell_Number()))) {
		Map.Flag_Cell(Cell_Number());
	}
}

inline void CellClass::Recalc_Attributes(void)
{
	RecalcCount++;
	if (Overlay != OVERLAY_NONE) {
		Land = LAND_WALL;
		return;
	}
	if (TType != TEMPLATE_NONE && TType != TEMPLATE_CLEAR1) {
		Land = LAND_ROCK;
		return;
	}
	Land = LAND_CLEAR;
}

#define TEMPLATE_POOL_CAP 256

class TemplateHeapClass {
	public:
		TemplateHeapClass(void)
			: Buffer(0), Size(0), TotalCount(0), ActiveCount(0)
		{
			for (int i = 0; i < TEMPLATE_POOL_CAP; i++) FreeFlag[i] = false;
		}

		void Set_Heap(void *buffer, int count, int size)
		{
			Buffer = buffer;
			Size = size;
			TotalCount = (count > TEMPLATE_POOL_CAP) ? TEMPLATE_POOL_CAP : count;
			ActiveCount = 0;
			for (int i = 0; i < TEMPLATE_POOL_CAP; i++) FreeFlag[i] = false;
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
			for (int i = 0; i < TEMPLATE_POOL_CAP; i++) FreeFlag[i] = false;
			return (true);
		}

		int ActiveCount;
		void *Buffer;
		int Size;
		int TotalCount;
		bool FreeFlag[TEMPLATE_POOL_CAP];
};

extern TemplateHeapClass Templates;

void CNC_Template_Delete_This(TemplateClass *object);

extern "C" void CNC_TemplateCpp_Pool_Init(void);

#endif
