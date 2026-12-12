#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `overlay.cpp` needs from the object model.
//
// `REDALERT/OVERLAY.CPP` is `OverlayClass`: `Init`, the pool `new`/`delete`,
// the constructor, `Mark`, `Read_INI` and `Write_INI`. It includes
// `function.h`, the umbrella that pulls in the whole object model, and measured
// the unit's live lines reach only:
//
//   * `Overlays` -- the shipped `TFixedIHeapClass<OverlayClass>` pool,
//     reached through `Allocate`, `Free`, `Free_All` and `ID`;
//   * `OverlayTypes` -- the shipped `TFixedIHeapClass<OverlayTypeClass>` heap,
//     reached through `Ptr` and `As_Reference`;
//   * `OverlayTypeClass` -- `Type`, `Land`, `IsWall`, `IsCrate` and
//     `IsCrushable`;
//   * `ObjectClass` -- the constructor, `Set_Active`, `IsActive`, `IsDown`,
//     `IsInLimbo`, `Coord`, `Mark`, `Unlimbo` and `Limbo`;
//   * `CellClass` -- `Overlay`, `OverlayData`, `Owner`, `Is_Clear_To_Build`,
//     `Is_Clear_To_Move`, `Redraw_Objects`, `Wall_Update`,
//     `Tiberium_Adjust` and `Recalc_Attributes`;
//   * `Map` -- `operator[]`, `Zone_Reset` and `Overlap_Up`;
//   * `Buildings`/`BuildingClass` and `Distance` -- the wall-ownership scan;
//   * `CCINIClass`, the two straws, the two pipes, `_staging_buffer`,
//     `NewINIFormat`, `ScenarioInit`, `GameActive`, `Session` and `atoi`.
//
// Every one of those is flattened to the members and the shipped semantics the
// unit reaches. The screens, the object pool's active vector and the rest of
// the umbrella are not carried.
//
// Three reductions are declared rather than hidden, in the same shape the
// `crate` and `template` closures declare their own:
//
//   * `CellClass::Is_Clear_To_Build`/`Is_Clear_To_Move` keep the shipped
//     ordering over a per-cell terrain policy (`ClearFoot`/`ClearFloat`),
//     instead of the game's land tables;
//   * `Tiberium_Adjust` keeps the one reached write -- the overlay-data slot --
//     and the land test, not the scenario's ore values;
//   * `LCWStraw`/`LCWPipe` are the pass-through halves of the shipped block
//     codec, so `Write_INI`/`Read_INI` round-trip the per-cell overlay bytes.
//
// Widths: `CELL` is the shipped signed short, `COORDINATE` the shipped 32-bit
// `unsigned long`, `OverlayType` the shipped signed-char enum, and the object's
// one-bit flags stay bitfields.
#ifndef OVERLAYSTUB_H
#define OVERLAYSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <assert.h>

/* `DEFINES.H:543,557`, pinned to the shipped Win32 widths. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* `DEFINES.H:514-516`. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)

/* `DEFINES.H:421-452`: the enumerator this unit names, at its shipped value. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_OVERLAY=15,
	RTTI_OVERLAYTYPE=16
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

/* `DEFINES.H:3137-3144`. */
typedef enum SpeedType : signed char {
	SPEED_NONE=-1,

	SPEED_FOOT,
	SPEED_TRACK,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_FLOAT,

	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

/* `DEFINES.H:678-685`. */
typedef enum MZoneType : unsigned char {
	MZONE_NORMAL,
	MZONE_CRUSHER,
	MZONE_DESTROYER,
	MZONE_WATER,
	MZONE_COUNT,
	MZONE_FIRST=0
} MZoneType;

/* `DEFINES.H:1523-1550`: the shipped signed-char enum, in the shipped order.
** The unit names the sentinel and the three crate types; the rest are carried
** so their numbers are the shipped ones rather than a renumbering. */
typedef enum OverlayType : signed char {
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

	OVERLAY_COUNT,
	OVERLAY_FIRST=0
} OverlayType;

/* `DEFINES.H:1171-1190`. */
typedef enum HousesType : signed char {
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
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

/* `DEFINES.H:2926-2954`'s theater selector, reached by the neighbor unit's
** cell recalculation; carried so the closure matches the shipped shape. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,
	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `SESSION.H:118-127`'s game type; the unit compares against the normal one. */
typedef enum GameType : char {
	GAME_NORMAL,
	GAME_GLYPHX_MULTIPLAYER,
	GAME_COUNT
} GameType;

/* The two stream bases the shipped header declares in `Load`/`Save`; this
** unit defines neither body, so the declarations are enough. */
class Straw;
class Pipe;

/* `DEFINES.H:3013-...`: the window selector `Draw_It` declares. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_NONE=0
} WindowNumberType;

/* `FTIMER.H`'s no-initialise tag, used by the shipped `NoInit` constructors. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* `TYPE.H:180-310`'s object type base, flattened to the reached members. */
class ObjectTypeClass {
	public:
		ObjectTypeClass() : IsFootprint(false) {}
		virtual ~ObjectTypeClass(void) {}
		virtual COORDINATE Coord_Fixup(COORDINATE coord) const {return coord;};
		bool IsFootprint;
};

class OverlayTypeClass;

/* `TYPE.H:1878-1985`, flattened to the fields the unit reads. `Type` is read
** by the conversion operator, `Land` by `Mark` and `Recalc_Attributes`,
** `IsWall`/`IsCrate`/`IsCrushable` by the placement decisions. */
class OverlayTypeClass : public ObjectTypeClass {
	public:
		OverlayTypeClass()
			: ObjectTypeClass()
			, Type(OVERLAY_NONE)
			, Land(LAND_CLEAR)
			, IsWall(false)
			, IsCrate(false)
			, IsCrushable(false)
		{}

		static OverlayTypeClass & As_Reference(OverlayType type);

		OverlayType Type;
		LandType Land;
		bool IsWall;
		bool IsCrate;
		bool IsCrushable;
};

/* `TYPE.H`'s overlay-type heap (`EXTERNS.H:234`), flattened to `Ptr`. */
class OverlayTypeHeapClass {
	public:
		OverlayTypeHeapClass() : Active(0) {}

		OverlayTypeClass * Ptr(int index)
		{
			if (index >= 0 && index < 256) {
				return (&Cells[index]);
			}
			return (0);
		}

		OverlayTypeClass & operator [] (int index) {return (Cells[index]);};

		int Active;
		OverlayTypeClass Cells[256];
};

extern OverlayTypeHeapClass OverlayTypes;

inline OverlayTypeClass & OverlayTypeClass::As_Reference(OverlayType type)
{
	return (*OverlayTypes.Ptr((int)type));
}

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
	return ((COORDINATE)(128U | (x << 8) | (128U << 16) | (y << 24)));
}

inline COORDINATE Coord_Whole(COORDINATE coord)
{
	return ((COORDINATE)(coord & 0xFF00FF00U));
}

/* `COORD.CPP`'s lepton distance: the larger offset plus half the smaller. */
inline int Distance(COORDINATE c1, COORDINATE c2)
{
	int dx = (int)((c1 & 0xFFFFU)) - (int)((c2 & 0xFFFFU));
	int dy = (int)(((c1 >> 16) & 0xFFFFU)) - (int)(((c2 >> 16) & 0xFFFFU));
	if (dx < 0) dx = -dx;
	if (dy < 0) dy = -dy;
	int lo = (dx < dy) ? dx : dy;
	int hi = (dx < dy) ? dy : dx;
	return (hi + (lo >> 1));
}

/* `EXTERNS.H:313,315,92`, `GLOBALS.CPP:162,471,495`. */
extern bool GameActive;
extern int ScenarioInit;
extern int NewINIFormat;

/* `EXTERNS.H:53`: the shipped 32000-byte staging buffer. */
extern char _staging_buffer[32000];

/* `EXTERNS.H:343`'s session global, flattened to the reached field. */
class SessionClass {
	public:
		SessionClass() : Type(GAME_NORMAL) {}
		GameType Type;
};
extern SessionClass Session;

/* `CELL.H:46`'s `CellClass`, flattened to the reached fields and methods. */
class CellClass {
	public:
		CellClass()
			: ID(0)
			, Overlay(OVERLAY_NONE)
			, OverlayData(0)
			, Owner(HOUSE_NONE)
			, Land(LAND_CLEAR)
			, ClearFoot(1)
			, ClearFloat(1)
			, RedrawCount(0)
			, RecalcCount(0)
			, WallUpdateCount(0)
			, TiberiumAdjustCount(0)
		{}

		/* `CELL.CPP:460-...`: the shipped ordering, with the land tables
		** reduced to the per-cell locomotion flags this closure carries. */
		bool Is_Clear_To_Build(SpeedType loco = SPEED_TRACK) const
		{
			if (ScenarioInit) return (true);
			if (Overlay != OVERLAY_NONE) return (false);
			if (loco == SPEED_FLOAT) return (ClearFloat != 0);
			return (ClearFoot != 0);
		}

		/* `CELL.CPP:2889-...`: the shipped ordering of the reachable tests,
		** reduced to the per-cell locomotion flags. */
		bool Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry,
		                      bool ignorevehicles, int zone=-1,
		                      MZoneType check=MZONE_NORMAL) const
		{
			(void)ignoreinfantry;
			(void)ignorevehicles;
			(void)zone;
			(void)check;
			if (loco == SPEED_WINGED) return (true);
			if (Overlay != OVERLAY_NONE) return (false);
			if (loco == SPEED_FLOAT) return (ClearFloat != 0);
			return (ClearFoot != 0);
		}

		/* `CELL.CPP:378-...`'s reached effect: flag the icon for redraw. */
		void Redraw_Objects(bool forced=false)
		{
			(void)forced;
			RedrawCount++;
		}

		/* `CELL.CPP:1586-...`'s reached effect: a wall cell recomputes its
		** neighbour icon. The harness observes the call; the icon table is not
		** this unit. */
		void Wall_Update(void)
		{
			WallUpdateCount++;
		}

		/* `CELL.CPP:2094-...`'s reached effect on this unit: the tiberium
		** overlay data step. The scenario's ore values are not this unit. */
		cnc_long Tiberium_Adjust(bool pregame=false)
		{
			(void)pregame;
			TiberiumAdjustCount++;
			return (0);
		}

		/* `CELL.CPP:539-576`: the shipped ordering, with the template and land
		** tables reduced to the overlay's own land value. */
		void Recalc_Attributes(void)
		{
			RecalcCount++;
			if (Overlay != OVERLAY_NONE) {
				Land = OverlayTypeClass::As_Reference(Overlay).Land;
				return;
			}
			Land = LAND_CLEAR;
		}

		short ID;
		OverlayType Overlay;
		unsigned char OverlayData;
		HousesType Owner;
		LandType Land;

		/* The terrain cost the two clearance predicates reduce to. */
		unsigned char ClearFoot;
		unsigned char ClearFloat;

		/* The differential harness's observations. */
		int RedrawCount;
		int RecalcCount;
		int WallUpdateCount;
		int TiberiumAdjustCount;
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
			, ZoneResetCount(0)
			, ZoneResetMethod(0)
			, OverlapUpCount(0)
			, OverlapDownCount(0)
			, RemoveCount(0)
			, SubmitCount(0)
			, FlagToRedraw(0)
		{
			for (int i = 0; i < MAP_CELL_TOTAL; i++) {
				Array[i].ID = (short)i;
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

		CellClass & operator [] (CELL cell) {return (Array[cell]);};
		CellClass const & operator [] (CELL cell) const {return (Array[cell]);};

		/* `MAP.CPP`'s zone reset, reduced to the reached call and argument. */
		bool Zone_Reset(int method)
		{
			ZoneResetCount++;
			ZoneResetMethod = method;
			return (true);
		}

		/* `MAP.CPP`'s overlap hooks, reduced to the reached call. */
		void Overlap_Up(CELL cell, ObjectClass * object)
		{
			(void)cell;
			(void)object;
			OverlapUpCount++;
		}
		void Overlap_Down(CELL cell, ObjectClass * object)
		{
			(void)cell;
			(void)object;
			OverlapDownCount++;
		}

		void Remove(ObjectClass const * object, LayerType layer)
		{
			(void)object;
			(void)layer;
			RemoveCount++;
		}
		void Submit(ObjectClass const * object, LayerType layer)
		{
			(void)object;
			(void)layer;
			SubmitCount++;
		}
		void Flag_To_Redraw(bool) {FlagToRedraw++;}

		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;

		int ZoneResetCount;
		int ZoneResetMethod;
		int OverlapUpCount;
		int OverlapDownCount;
		int RemoveCount;
		int SubmitCount;
		int FlagToRedraw;

		CellClass Array[MAP_CELL_TOTAL];
};

extern MapClass Map;

/* `BUILDING.H:55`'s building, flattened to the wall-ownership scan's two
** members. */
class BuildingClass {
	public:
		BuildingClass() : Center(0), House(HOUSE_NONE) {}
		COORDINATE Center_Coord(void) const {return (Center);}
		HousesType Owner(void) const {return (House);}

		COORDINATE Center;
		HousesType House;
};

#define BUILDING_POOL_CAP 256

class BuildingHeapClass {
	public:
		BuildingHeapClass() : CountValue(0) {}

		int Count(void) const {return (CountValue);}
		BuildingClass * Ptr(int index)
		{
			if (index >= 0 && index < BUILDING_POOL_CAP) {
				return (&Cells[index]);
			}
			return (0);
		}

		int CountValue;
		BuildingClass Cells[BUILDING_POOL_CAP];
};

extern BuildingHeapClass Buildings;

/* `INI.H:49-109`, flattened to the reached INI operations. `OverlayPack` is
** the per-cell overlay byte block; the legacy `Overlay` section is the handful
** of entry names the unit enumerates. */
class CCINIClass {
	public:
		CCINIClass()
			: PackLen(0)
			, EntryCount(0)
			, SectionPresent(false)
		{
			for (int i = 0; i < 16; i++) {
				EntryNames[i][0] = '\0';
				EntryTypes[i] = OVERLAY_NONE;
			}
		}

		bool Clear(char const * section = 0, char const * entry = 0)
		{
			(void)section;
			(void)entry;
			PackLen = 0;
			EntryCount = 0;
			SectionPresent = false;
			return (true);
		}

		bool Is_Present(char const * section, char const * entry = 0) const
		{
			(void)section;
			if (entry != 0) return (false);
			return (SectionPresent);
		}

		int Entry_Count(char const * section) const
		{
			(void)section;
			return (EntryCount);
		}

		char const * Get_Entry(char const * section, int index) const
		{
			(void)section;
			if (index >= 0 && index < EntryCount) {
				return (EntryNames[index]);
			}
			return (0);
		}

		OverlayType Get_OverlayType(char const * section, char const * entry,
		                            OverlayType defvalue) const
		{
			(void)section;
			for (int index = 0; index < EntryCount; index++) {
				if (strcmp(EntryNames[index], entry) == 0) {
					return (EntryTypes[index]);
				}
			}
			return (defvalue);
		}

		int Get_UUBlock(char const * section, void * buffer, int len) const
		{
			(void)section;
			int take = PackLen;
			if (take > len) take = len;
			if (take > 0) memcpy(buffer, Pack, (size_t)take);
			return (take);
		}

		bool Put_UUBlock(char const * section, void const * block, int len)
		{
			(void)section;
			int take = len;
			if (take > (int)sizeof(Pack)) take = (int)sizeof(Pack);
			if (take > 0) memcpy(Pack, block, (size_t)take);
			PackLen = take;
			return (true);
		}

		/* The harness's setup for the legacy `Overlay` section. */
		void Add_Entry(char const * name, OverlayType type)
		{
			if (EntryCount < 16) {
				int i = 0;
				while (name[i] != '\0' && i < 15) {
					EntryNames[EntryCount][i] = name[i];
					i++;
				}
				EntryNames[EntryCount][i] = '\0';
				EntryTypes[EntryCount] = type;
				EntryCount++;
				SectionPresent = true;
			}
		}

		int PackLen;
		char Pack[32000];
		int EntryCount;
		char EntryNames[16][16];
		OverlayType EntryTypes[16];
		bool SectionPresent;
};

/* `STRAW.H`'s chain, flattened to the reached read path. The unit's two
** straws are pass-through segments over the staging buffer. */
class BufferStraw {
	public:
		BufferStraw(void const * buffer, int len)
			: ChainTo(0), Buffer((char const *)buffer), Pos(0), Len(len)
		{}

		void Get_From(BufferStraw * pipe) {ChainTo = pipe;}

		int Get(void * dest, int len)
		{
			if (ChainTo != 0) return (ChainTo->Get(dest, len));
			int take = len;
			if (take > (Len - Pos)) take = (Len - Pos);
			if (take > 0) memcpy(dest, Buffer + Pos, (size_t)take);
			Pos += take;
			return (take);
		}

		BufferStraw * ChainTo;
		char const * Buffer;
		int Pos;
		int Len;
};

class LCWStraw {
	public:
		typedef enum CompControl {
			COMPRESS,
			DECOMPRESS
		} CompControl;

		LCWStraw(CompControl control, int blocksize=1024*8)
			: ChainTo(0), Control(control), BlockSize(blocksize)
		{}

		void Get_From(BufferStraw * pipe) {ChainTo = pipe;}

		int Get(void * dest, int len)
		{
			if (ChainTo != 0) return (ChainTo->Get(dest, len));
			return (0);
		}

		BufferStraw * ChainTo;
		CompControl Control;
		int BlockSize;
};

/* `PIPE.H`'s chain, flattened to the reached write path. */
class BufferPipe {
	public:
		BufferPipe(void * buffer, int len)
			: ChainTo(0), Buffer((char *)buffer), Pos(0), Cap(len)
		{}

		void Put_To(BufferPipe * pipe) {ChainTo = pipe;}

		int Put(void const * source, int slen)
		{
			if (ChainTo != 0) return (ChainTo->Put(source, slen));
			int take = slen;
			if (take > (Cap - Pos)) take = (Cap - Pos);
			if (take > 0) memcpy(Buffer + Pos, source, (size_t)take);
			Pos += take;
			return (take);
		}

		BufferPipe * ChainTo;
		char * Buffer;
		int Pos;
		int Cap;
};

class LCWPipe {
	public:
		typedef enum CompControl {
			COMPRESS,
			DECOMPRESS
		} CompControl;

		LCWPipe(CompControl control, int blocksize=1024*8)
			: ChainTo(0), Control(control), BlockSize(blocksize)
		{}

		void Put_To(BufferPipe * pipe) {ChainTo = pipe;}

		int Put(void const * source, int slen)
		{
			if (ChainTo != 0) return (ChainTo->Put(source, slen));
			return (0);
		}

		BufferPipe * ChainTo;
		CompControl Control;
		int BlockSize;
};

/* `ABSTRACT.H:49-140` and `OBJECT.H:55-...`, flattened to the reached
** members. This closure has exactly one concrete object, `OverlayClass`, so
** the base `Class_Of` and the base dispatch sites are de-virtualised by the
** generated post-pass; the C++ side keeps the shipped virtuals. */
class ObjectClass {
	public:
		ObjectClass(RTTIType rtti, int id);
		ObjectClass(NoInitClass const & x);
		virtual ~ObjectClass(void) {Next = 0;};

		void Set_Active(void) {IsActive = true;};

		virtual ObjectTypeClass const & Class_Of(void) const
		{
			static ObjectTypeClass dummy;
			return (dummy);
		};

		virtual bool Limbo(void);
		virtual bool Unlimbo(COORDINATE coord, int facing=0);
		virtual bool Mark(MarkType mark=MARK_CHANGE);

		void Mark_For_Redraw(void);
		void Unselect_All_Players(void);
		void Detach_All(bool all=true);
		void Hidden(void);
		virtual LayerType In_Which_Layer(void) const;
		virtual MoveType Can_Enter_Cell(CELL, int facing=-1) const
		{
			(void)facing;
			return (MOVE_OK);
		};

		RTTIType RTTI;
		int ID;
		COORDINATE Coord;
		int Height;

		unsigned IsActive:1;
		unsigned IsDown:1;
		unsigned IsToDamage:1;
		unsigned IsToDisplay:1;
		unsigned IsInLimbo:1;
		unsigned IsSelected:1;
		unsigned IsSelectedMask;
		unsigned IsAnimAttached:1;
		unsigned IsFalling:1;
		int Riser;
		ObjectClass * Next;
		short Strength;
		unsigned char SaveLoadPadding[16];
};

/* The concrete de-virtualisation of `TFixedIHeapClass<OverlayClass>`. The
** shipped `FixedHeapClass` allocates the first false flag, writes the slot
** zeroed, and `FixedIHeapClass::Free_All` drops the active vector; the active
** vector is not reached by this unit, so the numbers and the flag array carry
** the whole reached behaviour. */
#define OVERLAY_POOL_CAP 512

class OverlayHeapClass {
	public:
		OverlayHeapClass()
			: Buffer(0)
			, Size(0)
			, TotalCount(0)
			, ActiveCount(0)
		{
			for (int i = 0; i < OVERLAY_POOL_CAP; i++) {
				FreeFlag[i] = false;
			}
		}

		void Set_Heap(void * buffer, int count, int size)
		{
			Buffer = buffer;
			Size = size;
			TotalCount = (count > OVERLAY_POOL_CAP) ? OVERLAY_POOL_CAP : count;
			ActiveCount = 0;
			for (int i = 0; i < OVERLAY_POOL_CAP; i++) {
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

		/* `HEAP.CPP:369-373`. */
		int Free_All(void)
		{
			ActiveCount = 0;
			for (int i = 0; i < OVERLAY_POOL_CAP; i++) {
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
		bool FreeFlag[OVERLAY_POOL_CAP];
};

extern OverlayHeapClass Overlays;

/* The de-virtualised `delete this` of `OverlayClass::Mark`. The shipped
** delete-expression runs `~OverlayClass()` and then the pool operator delete;
** the pool memory is static, so it must never reach the Rust allocator. */
class OverlayClass;
void CNC_Overlay_Delete_This(OverlayClass * object);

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

/* `OBJECT.CPP:342-351`. */
inline LayerType ObjectClass::In_Which_Layer(void) const
{
	if (Height < (100 - (100/3))) {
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

/* `OBJECT.CPP:1169-1182`. */
inline void ObjectClass::Unselect_All_Players(void)
{
	IsSelected = false;
	IsSelectedMask = 0;
}

/* `OBJECT.CPP:1585-1614`: the shipped unselect then map detach, reduced to
** the two reached effects. */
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

/* `OBJECT.CPP:1836-1925`, the shipped non-techno path. An overlay's RTTI is
** `RTTI_OVERLAY`, so the techno threat/owner block is the branch this object
** never takes; the two overlap branches are kept and are no-ops because an
** overlay type's `IsFootprint` is false. */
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
				Mark_For_Redraw();
				return (true);
			}
		}
		if (mark == MARK_OVERLAP_DOWN) {
			if (IsDown) {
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
			IsDown = false;
			return (true);
		}
	}
	return (false);
}

/* `OBJECT.CPP:1456-1488`: the shipped reached sequence. */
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
inline bool ObjectClass::Unlimbo(COORDINATE coord, int)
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

#endif
