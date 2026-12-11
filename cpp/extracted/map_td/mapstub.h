#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
/* mapstub.h -- closure for TIBERIANDAWN/MAP.CPP (cnc_map_td).
**
** `function.h` pulls in the whole object model; this stub de-virtualises
** the reached surface as recorders with the shipped bodies where the
** shipped header carries them (INLINE.H cell/coordinate helpers,
** COORD.CPP Distance/Coord_Cell, CONQUER.CPP List_Copy). Foreign
** collaborators (CellClass, ObjectClass chain, HouseClass, the type
** tables, Session/Rule/Scen/Special, the Display cell recorders) are
** fixed-answer recorders defined in mapstub.cpp; lib.rs mirrors them.
** Enum values are the shipped DEFINES.H values; TemplateType bridge
** values keep the shipped relative order (the full 200-entry table is
** not reproduced: bridges are consecutive 100..125, COUNT=200).
*/
#ifndef MAPSTUB_H
#define MAPSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include <stdio.h>

#ifndef ARRAY_SIZE
#define ARRAY_SIZE(x) (sizeof(x) / sizeof(x)[0])
#endif
#define ABS(x) ((x) < 0 ? -(x) : (x))
#define max(a, b) ((a) > (b) ? (a) : (b))
#define min(a, b) ((a) < (b) ? (a) : (b))
#ifndef assert
#define assert(x) ((void)(x))
#endif

#define MAP_CELL_W 64
#define MAP_CELL_H 64
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767
#define CELL_LEPTON_W 256
#define ICON_LEPTON_W 256
#define REGION_WIDTH 4
#define REGION_HEIGHT 4
#define MAP_REGION_WIDTH (((MAP_CELL_W + (REGION_WIDTH - 1)) / REGION_WIDTH) + 2)
#define MAP_REGION_HEIGHT (((MAP_CELL_H + (REGION_WIDTH - 1)) / REGION_HEIGHT) + 2)
#define MAP_TOTAL_REGIONS (MAP_REGION_WIDTH * MAP_REGION_HEIGHT)
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)
#define _MAX_PATH 260
#define _MAX_FNAME 13
#define _MAX_EXT 4
#define USE_RA_AI 1

typedef unsigned short LEPTON;
typedef unsigned int COORDINATE;
typedef signed short CELL;
/* TIBERIANDAWN/DEFINES.H:1651 `typedef unsigned short TARGET;` -- pin to
** uint16_t (the RA stub's `long` was wrong for TD: 64 bits on this host). */
typedef uint16_t TARGET;

typedef enum RTTIType : unsigned char {
	RTTI_NONE = 0, RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_ANIM, RTTI_ANIMTYPE,
	RTTI_BUILDING, RTTI_BUILDINGTYPE, RTTI_BULLET, RTTI_BULLETTYPE, RTTI_CELL,
	RTTI_FACTORY, RTTI_HOUSE, RTTI_HOUSETYPE, RTTI_INFANTRY, RTTI_INFANTRYTYPE,
	RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE, RTTI_TERRAIN,
	RTTI_TERRAINTYPE, RTTI_TRIGGER, RTTI_TRIGGERTYPE, RTTI_UNIT, RTTI_UNITTYPE
} RTTIType;

typedef enum ZoneType : char {
	ZONE_CORE = 0, ZONE_NORTH, ZONE_EAST, ZONE_SOUTH, ZONE_WEST,
	ZONE_COUNT, ZONE_FIRST = 0, ZONE_NONE = -1
} ZoneType;

typedef enum MZoneType : unsigned char {
	MZONE_NORMAL = 0, MZONE_CRUSHER, MZONE_DESTROYER, MZONE_WATER,
	MZONE_COUNT, MZONE_FIRST = 0
} MZoneType;
#define MZONEF_NORMAL (1 << MZONE_NORMAL)
#define MZONEF_CRUSHER (1 << MZONE_CRUSHER)
#define MZONEF_DESTROYER (1 << MZONE_DESTROYER)
#define MZONEF_WATER (1 << MZONE_WATER)
#define MZONEF_ALL (MZONEF_NORMAL | MZONEF_CRUSHER | MZONEF_DESTROYER | MZONEF_WATER)

typedef enum HousesType {
	HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_FIRST = HOUSE_GOOD,
	HOUSE_LAST = HOUSE_MULTI4, HOUSE_COUNT, HOUSE_NONE = HOUSE_COUNT,
	HOUSE_RANDOM
} HousesType;

typedef enum LayerType : char {
	LAYER_NONE = -1, LAYER_SURFACE = 0, LAYER_GROUND, LAYER_AIR, LAYER_TOP,
	LAYER_COUNT, LAYER_FIRST = 0
} LayerType;

typedef enum OverlayType : char {
	OVERLAY_NONE = -1, OVERLAY_CONCRETE = 0, OVERLAY_SANDBAG_WALL,
	OVERLAY_CYCLONE_WALL, OVERLAY_BRICK_WALL, OVERLAY_BARBWIRE_WALL,
	OVERLAY_WOOD_WALL, OVERLAY_TIBERIUM1, OVERLAY_TIBERIUM2,
	OVERLAY_TIBERIUM3, OVERLAY_TIBERIUM4, OVERLAY_TIBERIUM5,
	OVERLAY_TIBERIUM6, OVERLAY_TIBERIUM7, OVERLAY_TIBERIUM8,
	OVERLAY_TIBERIUM9, OVERLAY_TIBERIUM10, OVERLAY_TIBERIUM11,
	OVERLAY_TIBERIUM12, OVERLAY_ROAD, OVERLAY_SQUISH, OVERLAY_V12,
	OVERLAY_V13, OVERLAY_V14, OVERLAY_V15, OVERLAY_V16, OVERLAY_V17,
	OVERLAY_V18, OVERLAY_FLAG_SPOT, OVERLAY_WOOD_CRATE,
	OVERLAY_STEEL_CRATE, OVERLAY_COUNT, OVERLAY_FIRST = 0
} OverlayType;

typedef enum SmudgeType : char {
	SMUDGE_NONE = -1, SMUDGE_CRATER1 = 0, SMUDGE_CRATER2, SMUDGE_CRATER3,
	SMUDGE_CRATER4, SMUDGE_CRATER5, SMUDGE_CRATER6, SMUDGE_SCORCH1,
	SMUDGE_SCORCH2, SMUDGE_SCORCH3, SMUDGE_SCORCH4, SMUDGE_SCORCH5,
	SMUDGE_SCORCH6, SMUDGE_BIB1, SMUDGE_BIB2, SMUDGE_BIB3,
	SMUDGE_COUNT, SMUDGE_FIRST = 0
} SmudgeType;

typedef enum LandType : char {
	LAND_CLEAR = 0, LAND_ROAD, LAND_WATER, LAND_ROCK, LAND_WALL,
	LAND_TIBERIUM, LAND_BEACH, LAND_COUNT, LAND_NONE = -1, LAND_FIRST = 0
} LandType;

typedef enum SpeedType : char {
	SPEED_NONE = -1, SPEED_FOOT = 0, SPEED_TRACK, SPEED_WHEEL, SPEED_WINGED,
	SPEED_FLOAT, SPEED_COUNT, SPEED_FIRST = SPEED_FOOT
} SpeedType;

typedef enum TheaterType : char {
	THEATER_NONE = -1, THEATER_TEMPERATE = 0, THEATER_SNOW, THEATER_INTERIOR,
	THEATER_COUNT, THEATER_FIRST = 0
} TheaterType;

/* TD FacingType is a shipped char enum (DEFINES.H:2072), but TD MAP.CPP
** assigns Random_Pick's int straight into it (MSVC int-to-enum extension
** clang rejects). The stub spells it as int constants; both sides of the
** harness share this header, and the Rust translation sees the alias. */
typedef int FacingType;
static const FacingType FACING_N = 0;
static const FacingType FACING_NE = 1;
static const FacingType FACING_E = 2;
static const FacingType FACING_SE = 3;
static const FacingType FACING_S = 4;
static const FacingType FACING_SW = 5;
static const FacingType FACING_W = 6;
static const FacingType FACING_NW = 7;
static const FacingType FACING_COUNT = 8;
static const FacingType FACING_NONE = -1;
inline int Pixel_To_Lepton(int pixel) { return (pixel * 2); }

typedef enum AnimType : char {
	ANIM_NONE = -1, ANIM_NAPALM3 = 9
} AnimType;

typedef enum WarheadType : char {
	WARHEAD_NONE = -1, WARHEAD_SA = 0, WARHEAD_HE, WARHEAD_AP
} WarheadType;

typedef enum GameType : unsigned char {
	GAME_NORMAL = 0, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum TemplateType : unsigned char {
	TEMPLATE_CLEAR1 = 0, TEMPLATE_BRIDGE1 = 170, TEMPLATE_BRIDGE1D,
	TEMPLATE_BRIDGE2, TEMPLATE_BRIDGE2D, TEMPLATE_BRIDGE3,
	TEMPLATE_BRIDGE3D, TEMPLATE_BRIDGE4, TEMPLATE_BRIDGE4D,
	TEMPLATE_COUNT = 227, TEMPLATE_NONE = 255, TEMPLATE_FIRST = 0
} TemplateType;

/* INLINE.H / COORD.CPP helpers, shipped bodies. */
inline int Cell_X(CELL cell) { return ((int)cell & 0x3F); }
inline int Cell_Y(CELL cell) { return (((int)cell >> 6) & 0x3F); }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0x3F) | ((y & 0x3F) << 6)); }
inline COORDINATE XY_Coord(LEPTON x, LEPTON y) { return (COORDINATE)(((unsigned int)y << 16) | (unsigned int)x); }
inline LEPTON Coord_X(COORDINATE coord) { return (LEPTON)(coord & 0xFFFF); }
inline LEPTON Coord_Y(COORDINATE coord) { return (LEPTON)((coord >> 16) & 0xFFFF); }
inline CELL Coord_Cell(COORDINATE coord) { return XY_Cell((int)((coord >> 8) & 0xFF), (int)((coord >> 24) & 0xFF)); }
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int xraw = (unsigned int)(((unsigned int)Cell_X(cell) << 8) | (CELL_LEPTON_W / 2));
	unsigned int yraw = (unsigned int)(((unsigned int)Cell_Y(cell) << 8) | (CELL_LEPTON_W / 2));
	return (COORDINATE)(xraw | (yraw << 16));
}
inline COORDINATE Coord_Add(COORDINATE c1, COORDINATE c2)
{
	unsigned int xraw = (unsigned int)(unsigned short)((int)(short)Coord_X(c1) + (int)(short)Coord_X(c2));
	unsigned int yraw = (unsigned int)(unsigned short)((int)(short)Coord_Y(c1) + (int)(short)Coord_Y(c2));
	return (COORDINATE)(xraw | (yraw << 16));
}
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int diff1 = (int)Coord_Y(coord1) - (int)Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	int diff2 = (int)Coord_X(coord1) - (int)Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) return (diff1 + ((unsigned int)diff2 / 2));
	return (diff2 + ((unsigned int)diff1 / 2));
}
/* FUNCTION.H:928-941, the shipped cell-distance overload. */
inline int Distance(CELL cell1, CELL cell2)
{
	int diff1 = Cell_Y(cell1) - Cell_Y(cell2);
	if (diff1 < 0) diff1 = -diff1;
	int diff2 = Cell_X(cell1) - Cell_X(cell2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) return (diff1 + (diff2 >> 1));
	return (diff2 + (diff1 >> 1));
}
inline void List_Copy(short const * source, int len, short * dest)
{
	if (dest == NULL) return;
	while (len > 0) {
		*dest = *source;
		if (*dest == REFRESH_EOL) break;
		dest++; source++; len--;
	}
}
inline void Mem_Copy(void * dest, void const * source, size_t size) { memcpy(dest, source, size); }
inline HousesType operator++(HousesType & ht) { ht = (HousesType)(((int)ht) + 1); return ht; }
inline HousesType operator++(HousesType & ht, int) { HousesType old = ht; ht = (HousesType)(((int)ht) + 1); return old; }
inline TemplateType operator++(TemplateType & n) { n = (TemplateType)(((int)n) + 1); return n; }
inline TemplateType operator++(TemplateType & n, int) { TemplateType old = n; n = (TemplateType)(((int)n) + 1); return old; }
inline char * itoa(int value, char * str, int radix)
{
	(void)radix;
	char tmp[32]; int i = 0; int neg = value < 0; unsigned int v = neg ? (unsigned int)(-(value + 1)) + 1u : (unsigned int)value;
	if (v == 0) tmp[i++] = '0';
	while (v > 0) { tmp[i++] = (char)('0' + (v % 10)); v /= 10; }
	int j = 0;
	if (neg) str[j++] = '-';
	while (i > 0) str[j++] = tmp[--i];
	str[j] = 0;
	return str;
}

int Random_Pick(int low, int high);
TARGET As_Target(CELL cell);
void Detach_This_From_All(TARGET target, bool all);
bool Is_Target_Trigger(TARGET target);
void Shake_The_Screen(int shakes);
void On_Update_Map_Cell(int cell_x, int cell_y, char const * template_type_name);
unsigned char * Get_Icon_Set_Map(void const * image_data);

class NoInitClass {};

class Pipe {
	public:
		Pipe(void);
		int Put(void const * source, int size);
		unsigned char Buffer[65536];
		int Length;
};
class Straw {
	public:
		Straw(void);
		int Get(void * dest, int size);
		unsigned char Buffer[65536];
		int Length;
		int Pos;
};
class LCWPipe {
	public:
		enum { COMPRESS = 0 };
		LCWPipe(int mode);
		void Put_To(Pipe * pipe);
		int Put(void const * source, int size);
		Pipe * Target;
		int Mode;
};
class LCWStraw {
	public:
		enum { DECOMPRESS = 0 };
		LCWStraw(int mode);
		void Get_From(Straw * straw);
		int Get(void * dest, int size);
		Straw * Source;
		int Mode;
};

class TriggerClass {
	public:
		int Id;
		TriggerClass(void) : Id(0) {}
};
TriggerClass * As_Trigger(TARGET target);

class ObjectTypeClass {
	public:
		bool IsFootprint;
		char IniName[32];
		ObjectTypeClass(void) : IsFootprint(false) { memset(IniName, 0, sizeof(IniName)); }
};
class ObjectClass {
	public:
		ObjectClass * Next;
		bool IsInLimbo;
		COORDINATE Coord;
		int Strength;
		int Height;
		int Id;
		bool IsTechnoFlag;
		RTTIType Rtti;
		COORDINATE CenterCoord;
		LayerType Layer;
		TARGET TargetValue;
		bool IsActive;
		int DamageTaken;
		int TakeDamageCount;
		int LookCount;
		ObjectTypeClass TypeObj;
		short OccupyList[32];
		short OverlapList[32];
		bool CloakedFlag;
		ObjectClass(void);
		bool Is_Techno(void) const;
		RTTIType What_Am_I(void) const;
		COORDINATE Center_Coord(void) const;
		ObjectTypeClass const & Class_Of(void) const;
		short const * Occupy_List(void) const;
		short const * Overlap_List(void) const;
		LayerType In_Which_Layer(void) const;
		void Take_Damage(int damage, int distance, WarheadType warhead, void * source, bool force);
		void Look(void);
		TARGET As_Target(void) const;
};
class HouseClass;
class TechnoClass : public ObjectClass {
	public:
		HouseClass * House;
		TechnoClass(void) : House(0) {}
		bool Is_Cloaked(HouseClass * house) const;
};
class AircraftClass : public TechnoClass {
	public:
		int Altitude;
		AircraftClass(void) : Altitude(0) {}
};

class TemplateTypeClass {
	public:
		int Width;
		int Height;
		bool IsCrate;
		void const * Get_Image_Data(void) const;
		TemplateTypeClass(void) : Width(0), Height(0), IsCrate(false) {}
		static TemplateTypeClass const & As_Reference(TemplateType type);
};
class OverlayTypeClass {
	public:
		bool IsCrate;
		OverlayTypeClass(void) : IsCrate(false) {}
		static OverlayTypeClass const & As_Reference(OverlayType type);
};
extern TemplateTypeClass TemplateTable[512];
extern OverlayTypeClass OverlayTable[64];

class TemplateTypeList {
	public:
		TemplateTypeClass * Ptr(int index) const;
};
extern TemplateTypeList TemplateTypes;

class AnimClass {
	public:
		AnimClass(AnimType type, COORDINATE coord);
};
class TemplateClass {
	public:
		TemplateClass(TemplateType type, CELL cell);
};

struct HouseRegion {
	int Threat;
	int Threat_Value(void) const;
};
class HouseClass {
	public:
		bool IsPlayerControl;
		bool IsActive;
		bool IsDefeated;
		COORDINATE Center;
		int Id;
		bool IsHuman;
		ZoneType ZoneResult;
		HouseRegion Regions[MAP_TOTAL_REGIONS];
		HouseClass(void);
		static HouseClass * As_Pointer(HousesType house);
		ZoneType Which_Zone(CELL cell) const;
};
extern HouseClass * PlayerPtr;

struct NodePlayerRec { HousesType ID; };
struct NodeNameType { NodePlayerRec Player; };
class PlayerList {
	public:
		NodeNameType * Items[16];
		int ActiveCount;
		PlayerList(void) : ActiveCount(0) {}
		int Count(void) const { return ActiveCount; }
		NodeNameType * operator[](int index) const { return Items[index]; }
		NodeNameType * Ptr(int index) const { return Items[index]; }
};
struct GameOptionsType {
	int Tiberium;
	int Goodies;
	GameOptionsType(void) : Tiberium(0), Goodies(0) {}
};
class SessionClass {
	public:
		GameType Type;
		GameOptionsType Options;
		PlayerList Players;
		SessionClass(void) : Type(GAME_NORMAL) {}
};
class RulesClass {
	public:
		int GapShroudRadius;
		bool IsTGrowth;
		bool IsTSpread;
		int GrowthRate;
		RulesClass(void) : GapShroudRadius(0), IsTGrowth(false), IsTSpread(false), GrowthRate(1) {}
};
class ScenarioClass {
	public:
		TheaterType Theater;
		int BridgeCount;
		bool IsBridgeChanged;
		ScenarioClass(void) : Theater(THEATER_NONE), BridgeCount(0), IsBridgeChanged(false) {}
};
class SpecialClass {
	public:
		bool IsCaptureTheFlag;
		bool IsTGrowth;
		bool IsTSpread;
		bool IsTFast;
		SpecialClass(void) : IsCaptureTheFlag(false), IsTGrowth(false), IsTSpread(false), IsTFast(false) {}
};
extern SessionClass Session;
extern RulesClass Rule;
extern ScenarioClass Scen;
extern SpecialClass Special;
extern cnc_long Frame;
extern int NewINIFormat;
extern bool Debug_Force_Crash;
extern bool ShareAllyVisibility;
extern int MPlayerTiberium;
extern int ScenarioInit;
extern GameType GameToPlay;

class CrateClass {
	public:
		CELL Cell;
		bool ExpiredFlag;
		bool CreateResult;
		bool RemoveResult;
		int InitCount;
		int CreateCount;
		int RemoveCount;
		int LastCreateCell;
		CrateClass(void) : Cell(-1), ExpiredFlag(false), CreateResult(false), RemoveResult(true), InitCount(0), CreateCount(0), RemoveCount(0), LastCreateCell(-1) {}
		void Init(void);
		bool Create_Crate(CELL cell);
		bool Is_Here(CELL cell) const;
		bool Remove_It(void);
		bool Is_Expired(void) const;
		bool Is_Valid(void) const;
};

class TerrainTypeClass {
	public:
		bool IsTiberiumSpawn;
		TerrainTypeClass(void) : IsTiberiumSpawn(false) {}
};
class TerrainClass {
	public:
		TerrainTypeClass * Class;
		TerrainClass(void) : Class(0) {}
};
class OverlayClass {
	public:
		OverlayClass(int type, CELL cell);
};
class AbstractClass {
	public:
		/* Clean() reads the first word as a vtable identity; the stub
		** object is not polymorphic, so the word is defined (zeroed)
		** to keep both sides deterministic. */
		cnc_ulong VtableWord;
		AbstractClass(void) : VtableWord(0) {}
};
void GlyphX_Debug_Print(char const * text);
int sprintf_s(char * dest, size_t size, char const * fmt, ...);

class AnimClass;
class CellClass {
	public:
		short ID;
		unsigned char Zones[MZONE_COUNT];
		unsigned short Jammed;
		TriggerClass * Trigger;
		TemplateType TType;
		unsigned char TIcon;
		OverlayType Overlay;
		unsigned char OverlayData;
		SmudgeType Smudge;
		unsigned char SmudgeData;
		HousesType Owner;
		HousesType InfType;
		ObjectClass * OccupierPtr;
		ObjectClass * Overlapper[6];
		unsigned int IsMappedByPlayerMask;
		unsigned int IsVisibleByPlayerMask;
		LandType Land;
		LandType OverrideLand;
		AnimClass * CTFFlag;
		bool IsFlagged;
		int ClearToMove;
		int CanGrowFlag;
		int CanSpreadFlag;
		int TiberiumValue;
		int RecalcCount;
		int RedrawCount;
		int GrowCount;
		int SpreadCount;
		int OccupyDownCount;
		int OccupyUpCount;
		int OverlapDownCount;
		int OverlapUpCount;
		char TemplateName[64];
		int TemplateNameSet;
		void * TemplateImageData;
		bool HasTerrain;
		TerrainClass TerrainObj;
		CellClass(void);
		bool Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry, bool ignorevehicles, int zone, MZoneType check) const;
		LandType Land_Type(void) const;
		ObjectClass * Cell_Occupier(void) const;
		CELL Cell_Number(void) const;
		void Occupy_Down(ObjectClass * object);
		void Occupy_Up(ObjectClass * object);
		void Overlap_Down(ObjectClass * object);
		void Overlap_Up(ObjectClass * object);
		void Recalc_Attributes(void);
		void Redraw_Objects(void);
		cnc_long Tiberium_Adjust(bool pregame);
		bool Can_Tiberium_Grow(void) const;
		bool Can_Tiberium_Spread(void) const;
		bool Grow_Tiberium(void);
		bool Spread_Tiberium(bool forced = false);
		bool Is_Mapped(HouseClass * house) const;
		bool Is_Mapped(HousesType house) const;
		bool Is_Visible(HouseClass * house) const;
		bool Is_Visible(HousesType house) const;
		void Set_Mapped(HouseClass * house, bool set);
		void Set_Mapped(HousesType house, bool set);
		void Set_Visible(HouseClass * house, bool set);
		void Set_Visible(HousesType house, bool set);
		bool Get_Template_Info(char * template_name, int & icon, void * & image_data);
		bool Is_Clear_To_Move(bool ignoreinfantry, bool ignorevehicles) const;
		bool Is_Generally_Clear(void) const;
		TerrainClass * Cell_Terrain(void) const;
		ObjectClass * Cell_Object(void) const;
		CellClass * Adjacent_Cell(FacingType dir) const;
};

/* VECTOR.H VectorClass<T>, narrowed to the reached surface (TD field
** names: Vector/VectorMax/IsAllocated). */
template<class T> class VectorClass {
	public:
		T * Vector;
		int VectorMax;
		int IsAllocated;
		VectorClass(void) : Vector(0), VectorMax(0), IsAllocated(0) {}
		VectorClass(NoInitClass const & x) : Vector(0), VectorMax(0), IsAllocated(0) { (void)x; }
		void Resize(int count) {
			if (Vector) free(Vector);
			Vector = (T *)malloc(sizeof(T) * (count > 0 ? count : 1));
			VectorMax = count;
			IsAllocated = 1;
			for (int i = 0; i < count; i++) new (&Vector[i]) T();
		}
		void Clear(void) { free(Vector); Vector = 0; VectorMax = 0; IsAllocated = 0; }
		int Count(void) const { return VectorMax; }
		T & operator[](int index) { return Vector[index]; }
		T const & operator[](int index) const { return Vector[index]; }
		int ID(T const * ptr) const { if (!Vector) return -1; return (int)(ptr - Vector); }
		int ID(T const & ref) const { return ID(&ref); }
		T * Raw(void) const { return Vector; }
};

class TriggerList {
	public:
		TriggerClass * Items[64];
		int ActiveCount;
		TriggerList(void) : ActiveCount(0) {}
		int Count(void) const { return ActiveCount; }
		TriggerClass * operator[](int index) const { return Items[index]; }
		void Delete(int index) {
			for (int i = index; i + 1 < ActiveCount; i++) Items[i] = Items[i + 1];
			if (ActiveCount > 0) ActiveCount--;
		}
		int Add(TriggerClass * trigger) {
			if (ActiveCount >= 64) return -1;
			Items[ActiveCount] = trigger;
			return ActiveCount++;
		}
};
extern TriggerList MapTriggers;

class AircraftList {
	public:
		AircraftClass * Items[64];
		int ActiveCount;
		AircraftList(void) : ActiveCount(0) {}
		int Count(void) const { return ActiveCount; }
		AircraftClass * Ptr(int index) const { return Items[index]; }
		int Add(AircraftClass * aircraft) {
			if (ActiveCount >= 64) return -1;
			Items[ActiveCount] = aircraft;
			return ActiveCount++;
		}
};
extern AircraftList Aircraft;

class LayerClass {
	public:
		ObjectClass * Items[64];
		int ActiveCount;
		LayerClass(void) : ActiveCount(0) {}
		int Count(void) const { return ActiveCount; }
		ObjectClass * operator[](int index) const { return Items[index]; }
		int Add(ObjectClass * object) {
			if (ActiveCount >= 64) return -1;
			Items[ActiveCount] = object;
			return ActiveCount++;
		}
		void Clear(void) { ActiveCount = 0; }
};

class GScreenClass : public VectorClass<CellClass> {
	public:
		GScreenClass(void) {}
		GScreenClass(NoInitClass const & x) : VectorClass<CellClass>(x) { (void)x; }
		void One_Time(void);
		void Init_Clear(void);
		void Flag_To_Redraw(bool complete);
};

/* ---- TD additions: binary file IO closure (Read_Binary/Write_Binary) ---- */
typedef enum FileMode {
	READ = 0, WRITE = 1, APPEND = 2
} FileMode;
class CCFileClass {
	public:
		CCFileClass(void);
		CCFileClass(char const * name);
		void Set_Name(char const * name);
		bool Is_Available(void);
		int Open(FileMode mode);
		int Read(void * buffer, int size);
		int Write(void const * buffer, int size);
		void Close(void);
		char Name[64];
		cnc_long Pos;
		int Mode;
};
void Add_CRC(cnc_ulong * crc, cnc_ulong value);
extern VectorClass<TriggerClass *> CellTriggers;
void CNC_Map_FilePut(char const * name, unsigned char const * data, int len);
int CNC_Map_FileGet(char const * name, unsigned char * buf, int cap);
void CNC_Map_FileClearAll(void);
int CNC_Map_FileExists(char const * name);

#endif
