#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
/* displaystub.h -- closure for REDALERT/DISPLAY.CPP (cnc_display).
**
** `function.h`/`vortex.h` pull in the whole object model; this stub
** de-virtualises the reached surface as recorders (same pattern as
** sidebarstub.h/mapstub.h), translated with the unit in
** displaystub.cpp so both halves of the differential harness run the
** same closure. Enum values are the shipped DEFINES.H values unless
** noted; coord/cell helpers carry the shipped INLINE.H/COORD.CPP
** bodies where the unit reaches them. MapClass (GScreen+Map merged,
** de-virtualised) lives here because DisplayClass inherits it;
** `Map` itself is declared in displaymapstub.h, included at the end
** of display.h once DisplayClass is complete (sidebar pattern).
**
** Measured: tools/measure_units.py --defines shipped REDALERT/DISPLAY.CPP
** = 2314 own live lines, 36 *Class names reached.
*/
#ifndef DISPLAYSTUB_H
#define DISPLAYSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <climits>
#include <limits.h>
#include <new>
#include <stdio.h>
#include <limits.h>

#ifndef WIN32
#define WIN32 1
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef MAX
#define MAX(a,b) (((a)>(b))?(a):(b))
#endif
#ifndef MIN
#define MIN(a,b) (((a)<(b))?(a):(b))
#endif
#define MAGIC_COL_COUNT 12
#define SHADOW_COL_COUNT 4
#define USHADOW_COL_COUNT 1
inline void *Mem_Copy(void *dst, void const *src, cnc_long size) { memcpy(dst, src, (size_t)size); return(dst); }
#endif
#ifndef ENGLISH
#define ENGLISH 1
#endif
/* Shipped defines (DEFINES.H:89 FIXIT_CSII, :126 FIXIT_VERSION_3,
** :222 RESFACTOR 2 under WIN32). */
#define FIXIT_CSII 1
#define FIXIT_VERSION_3 1
#define RESFACTOR 2

#define ARRAY_SIZE(x) (sizeof(x) / sizeof(x)[0])
#define ARRAY_LENGTH(x) (sizeof(x) / sizeof(x)[0])
#define ABS(x) ((x) < 0 ? -(x) : (x))
#ifndef assert
#define assert(x) ((void)(x))
#endif

#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define MAP_CELL_TOTAL (MAP_CELL_W * MAP_CELL_H)
#define REFRESH_EOL 32767
#define REFRESH_SIDEBAR 32766
#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define CELL_PIXEL_W 24
#define CELL_PIXEL_H 24
#define PIXEL_LEPTON_W (ICON_LEPTON_W / ICON_PIXEL_W)
#define PIXEL_LEPTON_H (ICON_LEPTON_H / ICON_PIXEL_H)
#define MAGIC_COL_COUNT 13
#define SHADOW_COL_COUNT 4
#define USHADOW_COL_COUNT 1
#define HIGH_COORD_MASK 0x80008000L
#define TXT_NONE 0

typedef unsigned short LEPTON;
typedef unsigned int COORDINATE;
typedef signed short CELL;
typedef cnc_long TARGET;
typedef int WAYPOINT;

/* WWSTD.H ColorType (WIN32LIB/wwstd.h:321-341); COMPAT.H aliases. */
typedef enum ColorType : unsigned short {
	TBLACK = 0, PURPLE, CYAN, GREEN, LTGREEN, YELLOW, PINK, BROWN, RED,
	LTCYAN, LTBLUE, BLUE, BLACK, GREY, LTGREY, WHITE, COLOR_PADDING = 0x1000
} ColorType;
#define DKGREY GREY
#define DKGRAY GREY
#define LTGRAY LTGREY

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL, RTTI_COUNT
} RTTIType;

typedef enum ZoneType : char {
	ZONE_CORE = 0, ZONE_NORTH, ZONE_EAST, ZONE_SOUTH, ZONE_WEST,
	ZONE_COUNT, ZONE_FIRST = 0, ZONE_NONE = -1
} ZoneType;

typedef enum MZoneType : unsigned char {
	MZONE_NORMAL = 0, MZONE_CRUSHER, MZONE_DESTROYER, MZONE_WATER,
	MZONE_COUNT, MZONE_FIRST = 0
} MZoneType;

typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD=0, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;
inline HousesType operator++(HousesType & ht) { ht = (HousesType)(((int)ht) + 1); return ht; }
inline HousesType operator++(HousesType & ht, int) { HousesType o = ht; ht = (HousesType)(((int)ht) + 1); return o; }

typedef enum LayerType : char {
	LAYER_NONE=-1, LAYER_GROUND=0, LAYER_AIR, LAYER_TOP,
	LAYER_COUNT, LAYER_FIRST=0, LAYER_SURFACE=LAYER_GROUND
} LayerType;
inline LayerType operator++(LayerType & n) { n = (LayerType)(((int)n) + 1); return n; }
inline LayerType operator++(LayerType & n, int) { LayerType o = n; ++n; return o; }
typedef int BOOL;

typedef enum SpecialWeaponType : char {
	SPC_NONE=0, SPC_ION_CANNON, SPC_NUCLEAR_BOMB, SPC_AIR_STRIKE, SPC_COUNT,
	SPC_FIRST=0, SPC_ANY=1
} SpecialWeaponType;
#define SPC_CHRONO2 (SPC_COUNT)

typedef enum TheaterType : char {
	THEATER_NONE=-1, THEATER_DESERT=0, THEATER_JUNGLE, THEATER_TEMPERATE,
	THEATER_WINTER, THEATER_COUNT, THEATER_FIRST=0
} TheaterType;
inline TheaterType operator++(TheaterType & n) { n = (TheaterType)(((int)n) + 1); return n; }
inline TheaterType operator++(TheaterType & n, int) { TheaterType o = n; ++n; return o; }

typedef enum OverlayType : char {
	OVERLAY_NONE = -1, OVERLAY_SANDBAG_WALL = 0, OVERLAY_CYCLONE_WALL,
	OVERLAY_BRICK_WALL, OVERLAY_BARBWIRE_WALL, OVERLAY_WOOD_WALL,
	OVERLAY_GOLD1, OVERLAY_GOLD2, OVERLAY_GOLD3, OVERLAY_GOLD4,
	OVERLAY_GEMS1, OVERLAY_GEMS2, OVERLAY_GEMS3, OVERLAY_GEMS4,
	OVERLAY_V12, OVERLAY_V13, OVERLAY_V14, OVERLAY_V15, OVERLAY_V16,
	OVERLAY_V17, OVERLAY_FLAG_SPOT, OVERLAY_WOOD_CRATE, OVERLAY_STEEL_CRATE,
	OVERLAY_FENCE, OVERLAY_WATER_CRATE, OVERLAY_COUNT, OVERLAY_FIRST = 0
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
	LAND_TIBERIUM, LAND_BEACH, LAND_ROUGH, LAND_RIVER,
	LAND_COUNT, LAND_NONE = -1, LAND_FIRST = 0
} LandType;

typedef enum SpeedType : char {
	SPEED_NONE = -1, SPEED_FOOT = 0, SPEED_TRACK, SPEED_WHEEL, SPEED_WINGED,
	SPEED_FLOAT, SPEED_COUNT, SPEED_FIRST = SPEED_FOOT
} SpeedType;

typedef enum MPHType : unsigned char {
	MPH_IMMOBILE = 0, MPH_VERY_SLOW = 5, MPH_KINDA_SLOW = 6, MPH_SLOW = 8,
	MPH_SLOW_ISH = 10, MPH_MEDIUM_SLOW = 12, MPH_MEDIUM = 18,
	MPH_MEDIUM_FAST = 30, MPH_MEDIUM_FASTER = 35, MPH_FAST = 40,
	MPH_ROCKET = 60, MPH_VERY_FAST = 100, MPH_LIGHT_SPEED = 255
} MPHType;

typedef enum GameType {
	GAME_NORMAL=0, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum TemplateType : unsigned short {
	TEMPLATE_CLEAR1 = 0, TEMPLATE_WATER,
	TEMPLATE_BRIDGE_1A = 100, TEMPLATE_BRIDGE_1B, TEMPLATE_BRIDGE_1C,
	TEMPLATE_BRIDGE_2A, TEMPLATE_BRIDGE_2B, TEMPLATE_BRIDGE_2C,
	TEMPLATE_BRIDGE_3A, TEMPLATE_BRIDGE_3B, TEMPLATE_BRIDGE_3C,
	TEMPLATE_BRIDGE_3D, TEMPLATE_BRIDGE_3E, TEMPLATE_BRIDGE_3F,
	TEMPLATE_BRIDGE1 = 120, TEMPLATE_BRIDGE1D, TEMPLATE_BRIDGE2,
	TEMPLATE_BRIDGE2D, TEMPLATE_BRIDGE1H, TEMPLATE_BRIDGE2H,
	TEMPLATE_COUNT = 200, TEMPLATE_NONE = 65535, TEMPLATE_FIRST = 0
} TemplateType;

typedef enum ActionType {
	ACTION_NONE=0, ACTION_MOVE, ACTION_NOMOVE, ACTION_ENTER, ACTION_SELF,
	ACTION_ATTACK, ACTION_HARVEST, ACTION_SELECT, ACTION_TOGGLE_SELECT,
	ACTION_CAPTURE, ACTION_REPAIR, ACTION_SELL, ACTION_SELL_UNIT,
	ACTION_NO_SELL, ACTION_NO_REPAIR, ACTION_SABOTAGE, ACTION_ION,
	ACTION_NUKE_BOMB, ACTION_AIR_STRIKE, ACTION_GUARD_AREA,
	ACTION_TOGGLE_PRIMARY, ACTION_NO_DEPLOY, ACTION_COUNT
} ActionType;

typedef enum MouseType {
	MOUSE_NORMAL=0, MOUSE_N, MOUSE_NE, MOUSE_E, MOUSE_SE, MOUSE_S, MOUSE_SW,
	MOUSE_W, MOUSE_NW, MOUSE_NO_N, MOUSE_NO_NE, MOUSE_NO_E, MOUSE_NO_SE,
	MOUSE_NO_S, MOUSE_NO_SW, MOUSE_NO_W, MOUSE_NO_NW, MOUSE_NO_MOVE,
	MOUSE_CAN_MOVE, MOUSE_ENTER, MOUSE_DEPLOY, MOUSE_CAN_SELECT,
	MOUSE_CAN_ATTACK, MOUSE_SELL_BACK, MOUSE_SELL_UNIT, MOUSE_REPAIR,
	MOUSE_NO_REPAIR, MOUSE_NO_SELL_BACK, MOUSE_RADAR_CURSOR, MOUSE_ION_CANNON,
	MOUSE_NUCLEAR_BOMB, MOUSE_AIR_STRIKE, MOUSE_DEMOLITIONS, MOUSE_AREA_GUARD,
	MOUSE_COUNT
} MouseType;

typedef enum FacingType : char {
	FACING_NONE = -1, FACING_N = 0, FACING_NE, FACING_E, FACING_SE,
	FACING_S, FACING_SW, FACING_W, FACING_NW, FACING_COUNT, FACING_FIRST = 0
} FacingType;
inline FacingType operator++(FacingType & n) { n = (FacingType)(((int)n) + 1); return n; }
inline FacingType operator++(FacingType & n, int) { FacingType o = n; ++n; return o; }

typedef enum DirType : unsigned char {
	DIR_MIN = 0, DIR_N = 0, DIR_NE = 1 << 5, DIR_E = 2 << 5, DIR_SE = 3 << 5,
	DIR_S = 4 << 5, DIR_SW = 5 << 5, DIR_W = 6 << 5, DIR_NW = 7 << 5, DIR_MAX = 255
} DirType;



typedef enum WindowNumberType {
	WINDOW_MAIN = 0, WINDOW_ERROR, WINDOW_TACTICAL, WINDOW_MENU,
	WINDOW_SIDEBAR, WINDOW_EDITOR, WINDOW_PARTIAL, WINDOW_CUSTOM, WINDOW_VIRTUAL
} WindowNumberType;
#define WINDOW_COUNT 9

typedef enum WindowIndexType {
	WINDOWX = 0, WINDOWY, WINDOWWIDTH, WINDOWHEIGHT,
	WINDOWFCOL, WINDOWBCOL, WINDOWCURSORX, WINDOWCURSORY
} WindowIndexType;
#define WINDOWINDEX_COUNT 9

typedef enum BenchType {
	BENCH_GAME_FRAME = 0, BENCH_FINDPATH, BENCH_GREATEST_THREAT, BENCH_AI,
	BENCH_CELL, BENCH_SIDEBAR, BENCH_RADAR, BENCH_TACTICAL, BENCH_PCP,
	BENCH_EVAL_OBJECT, BENCH_EVAL_CELL, BENCH_EVAL_WALL, BENCH_POWER,
	BENCH_TABS, BENCH_SHROUD, BENCH_ANIMS, BENCH_OBJECTS, BENCH_PALETTE,
	BENCH_GSCREEN_RENDER, BENCH_BLIT_DISPLAY, BENCH_MISSION, BENCH_RULES,
	BENCH_SCENARIO, BENCH_COUNT, BENCH_FIRST = 0
} BenchType;

typedef enum VisualType {
	VISUAL_NORMAL = 0, VISUAL_INDISTINCT, VISUAL_DARKEN, VISUAL_SHADOWY,
	VISUAL_RIPPLE, VISUAL_HIDDEN
} VisualType;

typedef enum MarkType : unsigned char {
	MARK_UP = 0, MARK_DOWN, MARK_CHANGE, MARK_CHANGE_REDRAW,
	MARK_OVERLAP_DOWN, MARK_OVERLAP_UP
} MarkType;

typedef enum KeyNumType {
	KN_NONE = 0, KN_TAB = 9, KN_LSHIFT = 0x10, KN_BUTTON = 0x8000
} KeyNumType;

typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1, PCOLOR_GOLD = 0, PCOLOR_LTBLUE, PCOLOR_RED,
	PCOLOR_GREEN, PCOLOR_ORANGE, PCOLOR_BLUE, PCOLOR_GREY, PCOLOR_BROWN,
	PCOLOR_TYPE, PCOLOR_REALLY_BLUE, PCOLOR_DIALOG_BLUE,
	PCOLOR_COUNT, PCOLOR_FIRST = 0, PCOLOR_LAST = PCOLOR_COUNT - 1
} PlayerColorType;

typedef enum UnitType : char {
	UNIT_NONE = -1, UNIT_HTANK = 0, UNIT_MTANK, UNIT_MTANK2, UNIT_LTANK,
	UNIT_APC, UNIT_MINELAYER, UNIT_JEEP, UNIT_HARVESTER, UNIT_ARTY,
	UNIT_MRJ, UNIT_MGG, UNIT_MCV, UNIT_V2_LAUNCHER, UNIT_TRUCK,
	UNIT_CHRONOTANK, UNIT_TESLATANK, UNIT_MAD, UNIT_DEMOTRUCK, UNIT_COUNT
} UnitType;

/* Gadget.H FlagEnum values. */
const int LEFTPRESS = 0x0001;
const int LEFTHELD = 0x0002;
const int LEFTRELEASE = 0x0004;
const int LEFTUP = 0x0008;
const int RIGHTPRESS = 0x0010;
const int RIGHTHELD = 0x0020;
const int RIGHTRELEASE = 0x0040;
const int RIGHTUP = 0x0080;
const int KEYBOARD_INPUT = 0x0100;

/* SHAPE.H ShapeFlags (sidebarstub.h pinned values). */
typedef int ShapeFlags_Type;
const int SHAPE_NORMAL = 0x0000;
const int SHAPE_WIN_REL = 0x0010;
const int SHAPE_CENTER = 0x0020;
const int SHAPE_FADING = 0x0100;
const int SHAPE_GHOST = 0x1000;

typedef int VocType;
const int VOX_DEPLOY = 6;

/* Waypoints (TIBERIANDAWN/DEFINES.H WaypointEnum). */
const int WAYPT_HOME = 26;
const int WAYPT_REINF = 27;
const int WAYPT_SPECIAL = 100;
const int WAYPT_COUNT = 28;

template<class T> inline T Bound(T value, T low, T high)
{
	if (value < low) return low;
	if (value > high) return high;
	return value;
}
#define max(a, b) ((a) > (b) ? (a) : (b))
#define min(a, b) ((a) < (b) ? (a) : (b))

/* INLINE.H shipped bodies (cell/coordinate extraction). */
inline int Cell_X(CELL cell) { return ((int)cell & 0x7F); }
inline int Cell_Y(CELL cell) { return (((int)cell >> 7) & 0x7F); }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0x7F) | ((y & 0x7F) << 7)); }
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
inline COORDINATE Coord_Whole(COORDINATE coord) { return (COORDINATE)(coord & 0xFF00FF00u); }
inline COORDINATE Coord_Fraction(COORDINATE coord) { return (COORDINATE)(coord & 0x00FF00FFu); }
inline int Coord_XCell(COORDINATE coord) { return (int)((coord >> 8) & 0xFF); }
inline int Coord_YCell(COORDINATE coord) { return (int)((coord >> 24) & 0xFF); }
inline int Coord_XLepton(COORDINATE coord) { return (int)(coord & 0xFF); }
inline int Coord_YLepton(COORDINATE coord) { return (int)((coord >> 16) & 0xFF); }
inline LEPTON Cell_To_Lepton(int cell_distance)
{
	return (LEPTON)(((unsigned int)(unsigned char)cell_distance << 8));
}
inline int Lepton_To_Cell(LEPTON lepton_distance)
{
	int cell = (int)(((unsigned int)lepton_distance >> 8) & 0xFF);
	if ((int)(lepton_distance & 0xFF) >= (CELL_LEPTON_W / 2)) cell += 1;
	return cell;
}
inline int Lepton_To_Pixel(LEPTON lepton)
{
	return (int)((((int)(short)lepton * ICON_PIXEL_W) + (ICON_LEPTON_W / 2) - ((lepton < 0) ? (ICON_LEPTON_W - 1) : 0)) / ICON_LEPTON_W);
}
inline LEPTON Pixel_To_Lepton(int pixel)
{
	return (LEPTON)(((pixel * ICON_LEPTON_W) + (ICON_PIXEL_W / 2) - ((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_PIXEL_W);
}
inline COORDINATE XYP_Coord(int x, int y) { return XY_Coord(Pixel_To_Lepton(x), Pixel_To_Lepton(y)); }
inline FacingType Dir_Facing(DirType facing) { return (FacingType)(((unsigned char)((int)facing + 0x10) & 0xFF) >> 5); }
inline DirType Facing_Dir(FacingType facing) { return (DirType)((int)facing << 5); }
inline CELL Adjacent_Cell(CELL cell, FacingType dir)
{
	static const short AdjacentCell[8] = { -MAP_CELL_W, -MAP_CELL_W + 1, 1, MAP_CELL_W + 1, MAP_CELL_W, MAP_CELL_W - 1, -1, -MAP_CELL_W - 1 };
	return (CELL)(cell + AdjacentCell[((int)dir) & 7]);
}
inline CELL Adjacent_Cell(CELL cell, DirType dir) { return Adjacent_Cell(cell, Dir_Facing(dir)); }
inline int Distance(COORDINATE coord1, COORDINATE coord2)
{
	int diff1 = (int)Coord_Y(coord1) - (int)Coord_Y(coord2);
	if (diff1 < 0) diff1 = -diff1;
	int diff2 = (int)Coord_X(coord1) - (int)Coord_X(coord2);
	if (diff2 < 0) diff2 = -diff2;
	if (diff1 > diff2) return (diff1 + ((unsigned int)diff2 / 2));
	return (diff2 + ((unsigned int)diff1 / 2));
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

int Random_Pick(int low, int high);
int Confine_Rect(int * x, int * y, int w, int h, int width, int height);
int Clip_Rect(int * x, int * y, int * w, int * h, int width, int height);
void Move_Point(short & x, short & y, DirType dir, unsigned short distance);
COORDINATE Coord_Move(COORDINATE start, DirType dir, unsigned short distance);
int String_Pixel_Width(char const * text);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
void Hide_Mouse(void);
void Show_Mouse(void);
void BStart(BenchType bench);
void BEnd(BenchType bench);
void Speak(VocType voc);
void GlyphX_Debug_Print(char const * text);
bool DLL_Export_Get_Input_Key_State(KeyNumType key);
TARGET As_Target(CELL cell);
bool Target_Legal(TARGET target);
const cnc_long TARGET_NONE = 0;
void CC_Draw_Shape(void const * shapes, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fading = 0, void const * ghost = 0);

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
class BufferPipe : public Pipe {
	public:
		BufferPipe(void * buffer, int size);
		void * Data;
		int Size;
};
class BufferStraw : public Straw {
	public:
		BufferStraw(void * buffer, int size);
		void * Data;
		int Size;
};

/* VECTOR.H narrowed: VectorClass<T> (malloc-backed, mapstub pattern). */
template<class T> class VectorClass {
	public:
		VectorClass(void) : Data(0), Count_(0), Capacity_(0) {}
		VectorClass(NoInitClass const & x) : Data(0), Count_(0), Capacity_(0) { (void)x; }
		void Resize(int count) {
			if (Data) free(Data);
			Data = (T *)malloc(sizeof(T) * (count > 0 ? count : 1));
			Count_ = count;
			Capacity_ = count;
			for (int i = 0; i < count; i++) new (&Data[i]) T();
		}
		void Clear(void) { free(Data); Data = 0; Count_ = 0; Capacity_ = 0; }
		int Count(void) const { return Count_; }
		T & operator[](int index) { return Data[index]; }
		T const & operator[](int index) const { return Data[index]; }
		int ID(T const * ptr) const { if (!Data) return -1; return (int)(ptr - Data); }
		int ID(T const & ref) const { return ID(&ref); }
		T * Raw(void) const { return Data; }
		int Is_Allocated(void) const { return Data != 0; }
	private:
		T * Data;
		int Count_;
		int Capacity_;
};

/* VECTOR.H DynamicVectorClass<T> narrowed (grow-by-doubling recorder). */
template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : Data(0), ActiveCount(0), Capacity_(0), GrowthStep(16) {}
		DynamicVectorClass(unsigned size, T const * array) : Data(0), ActiveCount(0), Capacity_(0), GrowthStep(16) {
			(void)size; (void)array;
			if (size > 0 && array) { Resize((int)size); for (unsigned i = 0; i < size; i++) Data[i] = array[i]; ActiveCount = (int)size; }
		}
		int Resize(unsigned newsize, T const * array = 0) {
			(void)array;
			T * nd = (T *)malloc(sizeof(T) * (newsize > 0 ? newsize : 1));
			for (unsigned i = 0; i < newsize; i++) new (&nd[i]) T();
			if (Data) {
				unsigned n = ActiveCount < (int)newsize ? (unsigned)ActiveCount : newsize;
				for (unsigned i = 0; i < n; i++) nd[i] = Data[i];
				free(Data);
			}
			Data = nd; Capacity_ = (int)newsize;
			if (ActiveCount > Capacity_) ActiveCount = Capacity_;
			return Capacity_;
		}
		void Clear(void) { free(Data); Data = 0; ActiveCount = 0; Capacity_ = 0; }
		int Count(void) const { return ActiveCount; }
		int Add(T const & object) {
			if (ActiveCount >= Capacity_) {
				int nc = Capacity_ > 0 ? Capacity_ * 2 : GrowthStep;
				if (nc < 1) nc = 1;
				T * nd = (T *)malloc(sizeof(T) * nc);
				for (int i = 0; i < ActiveCount; i++) nd[i] = Data[i];
				for (int i = ActiveCount; i < nc; i++) new (&nd[i]) T();
				free(Data); Data = nd; Capacity_ = nc;
			}
			Data[ActiveCount] = object;
			return ActiveCount++;
		}
		int Add_Head(T const & object) {
			Add(object);
			for (int i = ActiveCount - 1; i > 0; i--) Data[i] = Data[i - 1];
			Data[0] = object;
			return 0;
		}
		int Delete(T const & object) {
			for (int i = 0; i < ActiveCount; i++) {
				if (Data[i] == object) {
					for (int j = i; j + 1 < ActiveCount; j++) Data[j] = Data[j + 1];
					ActiveCount--;
					return 1;
				}
			}
			return 0;
		}
		int Delete(int index) {
			if (index < 0 || index >= ActiveCount) return 0;
			for (int j = index; j + 1 < ActiveCount; j++) Data[j] = Data[j + 1];
			ActiveCount--;
			return 1;
		}
		void Delete_All(void) { ActiveCount = 0; }
		int Set_Growth_Step(int step) { return (GrowthStep = step); }
		int Growth_Step(void) const { return GrowthStep; }
		T & operator[](int index) { return Data[index]; }
		T const & operator[](int index) const { return Data[index]; }
		T * Raw(void) const { return Data; }
		int ID(T const * ptr) const { if (!Data) return -1; return (int)(ptr - Data); }
	protected:
		T * Data;
		int ActiveCount;
		int Capacity_;
		int GrowthStep;
};

/* VECTOR.H DynamicVectorArrayClass<T,COUNT,FIRST> narrowed. */
template<class T, int COUNT, int FIRST = 0>
class DynamicVectorArrayClass {
	public:
		DynamicVectorArrayClass(void) : Active(FIRST) {}
		void Set_Active_Context(int active) { Active = active; }
		int Count(void) const { return Collection[Active].Count(); }
		int Count(int context) const { return Collection[context].Count(); }
		T & operator[](unsigned index) { return Collection[Active][(int)index]; }
		T const & operator[](unsigned index) const { return Collection[Active][(int)index]; }
		int Add(T const & object) { return Collection[Active].Add(object); }
		int Add(int context, T const & object) { return Collection[context].Add(object); }
		int Delete(T const & object) { return Collection[Active].Delete(object); }
		int Delete(int index) { return Collection[Active].Delete(index); }
		int Delete(int context, T const & object) { return Collection[context].Delete(object); }
		int Delete(int context, int index) { return Collection[context].Delete(index); }
		void Clear(void) { Collection[Active].Clear(); }
		void Clear(int context) { Collection[context].Clear(); }
		DynamicVectorClass<T> & Raw(void) { return Collection[Active]; }
		DynamicVectorClass<T> & Raw(int context) { return Collection[context]; }
		DynamicVectorClass<T> const & Raw(void) const { return Collection[Active]; }
	private:
		DynamicVectorClass<T> Collection[COUNT];
		int Active;
};

/* VECTOR.H BooleanVectorClass narrowed to a bool array (observable
** behaviour identical; shipped packs bits with a copy-reference hack). */
class BooleanVectorClass {
	public:
		BooleanVectorClass(void) : Bits(0), BitCount(0) {}
		int Resize(unsigned size) {
			free(Bits);
			Bits = (bool *)malloc(sizeof(bool) * (size > 0 ? size : 1));
			BitCount = (int)size;
			for (unsigned i = 0; i < size; i++) Bits[i] = false;
			return BitCount;
		}
		int Length(void) const { return BitCount; }
		void Reset(void) { for (int i = 0; i < BitCount; i++) Bits[i] = false; }
		void Set(void) { for (int i = 0; i < BitCount; i++) Bits[i] = true; }
		void Clear(void) { free(Bits); Bits = 0; BitCount = 0; }
		bool Is_True(int index) const { if (index < 0 || index >= BitCount || !Bits) return false; return Bits[index]; }
		bool & operator[](int index) { return Bits[index]; }
		bool const & operator[](int index) const { return Bits[index]; }
	private:
		bool * Bits;
		int BitCount;
};

/* Object model (de-virtualised recorders; answers are fields the
** harness sets, counters record calls). */
class ObjectTypeClass {
	public:
		bool IsSelectable;
		bool IsFootprint;
		RTTIType TypeRtti;
		ObjectTypeClass(void) : IsSelectable(false), IsFootprint(false), TypeRtti(RTTI_NONE) {}
		RTTIType What_Am_I(void) const { return TypeRtti; }
		COORDINATE Coord_Fixup(COORDINATE coord) const { return coord; }
};
class TechnoTypeClass : public ObjectTypeClass {
	public:
		MPHType MaxSpeed;
		SpeedType Speed;
		int SightRange;
		/* Building-type recorder fields live here (not on
		** BuildingTypeClass) so the flattened Rust prefix has no
		** duplicate `Class` field name; DisplayClass reads them
		** through BuildingTypeClass pointers either way. */
		int Adjacent;
		bool IsWall;
		bool IsBase;
		int WidthValue;
		int HeightValue;
		bool IsToHarvest;
		TechnoTypeClass(void) : MaxSpeed(MPH_IMMOBILE), Speed(SPEED_FOOT), SightRange(0), Adjacent(0), IsWall(false), IsBase(false), WidthValue(0), HeightValue(0), IsToHarvest(false) {}
		int Width(void) const { return WidthValue; }
		int Height(void) const { return HeightValue; }
};
class BuildingTypeClass : public TechnoTypeClass { public: static void Init(TheaterType theater); };
class UnitTypeClass : public TechnoTypeClass {
	public:
		bool IsToHarvest;
		UnitTypeClass(void) : IsToHarvest(false) {}
		static void Init(TheaterType theater);
};
class InfantryTypeClass : public TechnoTypeClass { public: static void Init(TheaterType theater); };
class AircraftTypeClass : public TechnoTypeClass { public: static void Init(TheaterType theater); };
class VesselTypeClass : public TechnoTypeClass { public: static void Init(TheaterType theater); };
class TerrainTypeClass : public ObjectTypeClass { public: static void Init(TheaterType theater); };
class BulletTypeClass : public ObjectTypeClass { public: static void Init(TheaterType theater); };
class AnimTypeClass : public ObjectTypeClass { public: static void Init(TheaterType theater); };
class TemplateTypeClass {
	public:
		int Width;
		int Height;
		bool IsCrate;
		TemplateTypeClass(void) : Width(0), Height(0), IsCrate(false) {}
		static TemplateTypeClass const & As_Reference(TemplateType type);
		static void Init(TheaterType theater);
};
class OverlayTypeClass {
	public:
		bool IsCrate;
		bool IsWall;
		OverlayTypeClass(void) : IsCrate(false), IsWall(false) {}
		static OverlayTypeClass const & As_Reference(OverlayType type);
		static void Init(TheaterType theater);
};
class SmudgeTypeClass {
	public:
		bool IsBib;
		SmudgeTypeClass(void) : IsBib(false) {}
		static SmudgeTypeClass const & As_Reference(SmudgeType type);
		static void Init(TheaterType theater);
};
class TriggerTypeClass {
	public:
		int Id;
		TriggerTypeClass(void) : Id(0) {}
};
class HouseTypeClass {
	public:
		HousesType House;
		HouseTypeClass(void) : House(HOUSE_NONE) {}
		HouseTypeClass(HousesType house) : House(house) {}
};
extern HouseTypeClass HouseTypeTable[32];

class HouseClass {
	public:
		HouseTypeClass * Class;
		bool IsPlayerControl;
		bool IsActive;
		bool IsDefeated;
		bool IsHuman;
		int Id;
		unsigned int RadarSpied;
		unsigned int AllyMask;
		bool BScan;
		bool IsGPSActive;
		TARGET UnitToTeleport;
		HouseClass(void);
		static HouseClass * As_Pointer(HousesType house);
		static HouseClass * Stub_Make_House(HousesType house);
		void Stub_Set_House(HousesType house);
		bool Is_Ally(HouseClass * house) const;
		bool Is_Ally(HousesType house) const;
};
extern HouseClass * PlayerPtr;

class ObjectClass {
	public:
		COORDINATE Coord;
		bool IsActive;
		bool IsInLimbo;
		int Strength;
		int Height;
		int Id;
		RTTIType RttiKind;
		LayerType Layer;
		bool TechnoFlag;
		bool FootFlag;
		bool SelectedByPlayer;
		bool OwnedByPlayer;
		bool PlayersArmy;
		bool CanRepairFlag;
		bool CanDemolishFlag;
		bool SelectResult;
		int SelectCount;
		int UnselectCount;
		int LookCount;
		int MarkCount;
		int LastMark;
		int RenderCount;
		int ClickCount;
		int LastClickAction;
		COORDINATE CenterCoordValue;
		HousesType OwnerValue;
		TARGET TargetValue;
		ActionType ActionVsObject;
		ActionType ActionVsCell;
		ObjectTypeClass const * TypePtr;
		short OccupyListArr[32];
		short OverlapListArr[32];
		ObjectClass(void);
		RTTIType What_Am_I(void) const { return RttiKind; }
		bool Is_Techno(void) const { return TechnoFlag; }
		bool Is_Foot(void) const { return FootFlag; }
		COORDINATE Center_Coord(void) const { return CenterCoordValue; }
		HousesType Owner(void) const { return OwnerValue; }
		ObjectTypeClass const & Class_Of(void) const;
		short const * Occupy_List(void) const { return OccupyListArr; }
		short const * Overlap_List(void) const { return OverlapListArr; }
		LayerType In_Which_Layer(void) const { return Layer; }
		TARGET As_Target(void) const { return TargetValue; }
		bool Is_Selected_By_Player(void) const { return SelectedByPlayer; }
		bool Is_Owned_By_Player(void) const { return OwnedByPlayer; }
		bool Is_Players_Army(void) const { return PlayersArmy; }
		bool Can_Repair(void) const { return CanRepairFlag; }
		bool Can_Demolish(void) const { return CanDemolishFlag; }
		bool Select(bool allowvoice = true);
		void Unselect(void);
		void Look(void);
		bool Mark(MarkType mark);
		void Render(bool forced = false);
		void Active_Click_With(ActionType action, ObjectClass const * object);
		void Active_Click_With(ActionType action, CELL cell);
		ActionType What_Action(ObjectClass const * object) const;
		ActionType What_Action(CELL cell) const;
		int Full_Name(void) const { return 0; }
};
class TechnoClass : public ObjectClass {
	public:
		HouseClass * House;
		TechnoTypeClass const * Class;
		bool CloakedFlag;
		bool CloakedFlag2;
		bool DiscoveredFlag;
		bool IsDiscoveredByPlayer;
		bool CanTeleportFlag;
		bool InRangeFlag;
		int RevealedCount;
		TechnoClass(void) : House(0), Class(0), CloakedFlag(false), CloakedFlag2(false), DiscoveredFlag(false), IsDiscoveredByPlayer(false), CanTeleportFlag(false), InRangeFlag(false), RevealedCount(0) {}
		bool Is_Cloaked(HouseClass * house) const;
		bool Is_Cloaked(HouseClass * house, bool always) const;
		bool Is_Discovered_By_Player(HouseClass * house = NULL) const;
		void Revealed(HouseClass * house);
		bool Can_Teleport_Here(CELL cell) const;
		bool In_Range(TARGET target, int distance) const;
		TechnoTypeClass const * Techno_Type_Class(void) const { return Class; }
		VisualType Visual_Character(void) const { return VISUAL_NORMAL; }
};
class FootClass : public TechnoClass {
	public:
		int Group;
		int XFormOffset;
		bool IsFormationMove;
		CELL AdjustDestValue;
		bool HasAdjustDest;
		FootClass(void) : Group(0), XFormOffset(0), IsFormationMove(false), AdjustDestValue(-1), HasAdjustDest(false) {}
		CELL Adjust_Dest(CELL cell) const { return HasAdjustDest ? AdjustDestValue : cell; }
};
class UnitClass : public FootClass {
	public:
		int TypeId;
		bool IsToHarvestFlag;
		UnitClass(void) : TypeId(UNIT_NONE), IsToHarvestFlag(false) {}
		bool operator==(UnitType type) const { return TypeId == (int)type; }
		bool operator!=(UnitType type) const { return TypeId != (int)type; }
};
class InfantryClass : public FootClass {};
class BuildingClass : public TechnoClass {};
class AircraftClass : public TechnoClass {
	public:
		int Altitude;
		AircraftClass(void) : Altitude(0) {}
};
class VesselClass : public TechnoClass {};
class TerrainClass : public ObjectClass {};
class AnimClass : public ObjectClass {
	public:
		AnimClass(void) {}
		AnimClass(int type, COORDINATE coord);
};

ObjectClass * As_Object(TARGET target);
TARGET TargetClass(ObjectClass const * object);
bool Target_Legal_Object(ObjectClass const * object);

/* Lists (typed recorder lists with Count/Ptr). */
template<class T> class TypedPtrList {
	public:
		T * Items[64];
		int ActiveCount;
		TypedPtrList(void) : ActiveCount(0) {}
		int Count(void) const { return ActiveCount; }
		T * Ptr(int index) const { return Items[index]; }
		T * operator[](int index) const { return Items[index]; }
		int Add(T * item) { if (ActiveCount >= 64) return -1; Items[ActiveCount] = item; return ActiveCount++; }
		int Delete(T * item) { for (int i = 0; i < ActiveCount; i++) if (Items[i] == item) { for (int j = i; j + 1 < ActiveCount; j++) Items[j] = Items[j + 1]; ActiveCount--; return 1; } return 0; }
		void Clear(void) { ActiveCount = 0; }
};
typedef TypedPtrList<InfantryClass> InfantryList;
typedef TypedPtrList<UnitClass> UnitList;
typedef TypedPtrList<BuildingClass> BuildingList;
typedef TypedPtrList<VesselClass> VesselList;
typedef TypedPtrList<AircraftClass> AircraftList;
extern InfantryList Infantry;
extern UnitList Units;
extern BuildingList Buildings;
extern VesselList Vessels;
extern AircraftList Aircraft;

class LayerClass {
	public:
		ObjectClass * Items[64];
		int ActiveCount;
		int OneTimeCount;
		int InitCount;
		int SubmitCount;
		int SortedAddCount;
		LayerClass(void) : ActiveCount(0), OneTimeCount(0), InitCount(0), SubmitCount(0), SortedAddCount(0) {}
		int Count(void) const { return ActiveCount; }
		ObjectClass * operator[](int index) const { return Items[index]; }
		int Add(ObjectClass * object) { if (ActiveCount >= 64) return -1; Items[ActiveCount] = object; return ActiveCount++; }
		int Delete(ObjectClass * object) {
			for (int i = 0; i < ActiveCount; i++) if (Items[i] == object) { for (int j = i; j + 1 < ActiveCount; j++) Items[j] = Items[j + 1]; ActiveCount--; return 1; }
			return 0;
		}
		void Clear(void) { ActiveCount = 0; }
		void Init(void) { InitCount++; Clear(); }
		void One_Time(void) { OneTimeCount++; }
		bool Submit(ObjectClass const * object, bool sort = false);
		int Sorted_Add(ObjectClass const * object);
		void Sort(void);
		void Code_Pointers(void) {}
		void Decode_Pointers(void) {}
};
class LogicClass : public LayerClass {};
extern LogicClass Logic;
typedef DynamicVectorArrayClass<ObjectClass *, HOUSE_COUNT, HOUSE_FIRST> SelectedObjectsType;
extern SelectedObjectsType CurrentObject;
extern bool AllowVoice;
extern bool FormMove;
extern SpeedType FormSpeed;
extern MPHType FormMaxSpeed;
bool Unselect_All(void);
bool Unselect_All_Except(ObjectClass * except);

class TriggerClass {
	public:
		int Id;
		char const * Get_Name(void) const;
		static TriggerClass * As_Pointer(char const * name);
		int AttachCount;
		CELL Cell;
		TriggerTypeClass * Class;
		TriggerClass(void) : Id(0), AttachCount(0), Cell(-1), Class(0) {}
};
TriggerClass * Find_Or_Make(TriggerTypeClass * type);
class TriggerPtr {
	public:
		TriggerClass * Ptr;
		TriggerPtr(void) : Ptr(0) {}
		bool Is_Valid(void) const { return Ptr != 0; }
		operator TriggerClass * (void) const { return Ptr; }
		TriggerPtr & operator=(TriggerClass * trigger) { Ptr = trigger; return *this; }
};

class CellClass {
	public:
		short ID;
		bool IsPlot;
		bool IsCursorHere;
		bool IsMapped;
		bool IsVisible;
		bool IsWaypoint;
		bool IsRadarCursor;
		bool IsFlagged;
		bool IsToShroud;
		bool IsTrigger;
		bool GenerallyClear;
		int CellTerrainVal;
		unsigned char Zones[MZONE_COUNT];
		unsigned short Jammed;
		TriggerPtr Trigger;
		TemplateType TType;
		unsigned char TIcon;
		OverlayType Overlay;
		unsigned char OverlayData;
		SmudgeType Smudge;
		unsigned char SmudgeData;
		HousesType Owner;
		HousesType InfType;
		unsigned int MappedMask;
		unsigned int VisibleMask;
		LandType Land;
		LandType OverrideLand;
		bool ClearToMoveResult;
		bool JammingFlag;
		bool SpotFree[5];
		COORDINATE ClosestFreeValue;
		bool HasClosestFree;
		TechnoClass * TechnoPtr;
		BuildingClass * BuildingPtr;
		ObjectClass * ObjectPtr;
		int RedrawCount;
		int LastRedrawArg;
		int DrawCount;
		int LastDrawX;
		int LastDrawY;
		int LastDrawFlag;
		CellClass(void);
		bool Is_Mapped(HouseClass * house) const;
		bool Is_Visible(HouseClass * house) const;
		void Set_Mapped(HouseClass * house, bool set = true);
		void Set_Visible(HouseClass * house, bool set = true);
		bool Is_Clear_To_Move(SpeedType loco, bool ignoreinfantry = false, bool ignorevehicles = false, int zone = -1, MZoneType check = MZONE_NORMAL) const;
		LandType Land_Type(void) const { return Land; }
		TechnoClass * Cell_Techno(void) const { return TechnoPtr; }
		BuildingClass * Cell_Building(void) const { return BuildingPtr; }
		ObjectClass * Cell_Object(int x, int y) const { return ObjectPtr; }
		bool Is_Spot_Free(int spot) const;
		bool Is_Generally_Clear(void) const { return GenerallyClear; }
		int Cell_Terrain(void) const { return CellTerrainVal; }
		COORDINATE Closest_Free_Spot(COORDINATE coord, bool any) const;
		static int Spot_Index(COORDINATE coord);
		bool Is_Jamming(HouseClass * house) const { (void)house; return JammingFlag; }
		void Redraw_Objects(bool forced = false);
		void Draw_It(int x, int y);
		void Draw_It(int x, int y, bool flag);
};

class GadgetClass {
	public:
		int X;
		int Y;
		int Width;
		int Height;
		unsigned Flags;
		bool IsSticky;
		int ZapCount;
		int ActionCount;
		int LastActionFlags;
		GadgetClass(void) : X(0), Y(0), Width(0), Height(0), Flags(0), IsSticky(false), ZapCount(0), ActionCount(0), LastActionFlags(0) {}
		GadgetClass(int x, int y, int w, int h, unsigned flags, bool sticky = false) : X(x), Y(y), Width(w), Height(h), Flags(flags), IsSticky(sticky), ZapCount(0), ActionCount(0), LastActionFlags(0) {}
		GadgetClass(NoInitClass const & x) : X(0), Y(0), Width(0), Height(0), Flags(0), IsSticky(false), ZapCount(0), ActionCount(0), LastActionFlags(0) { (void)x; }
		void Zap(void) { ZapCount++; }
		int Action(unsigned flags, KeyNumType & key) { (void)key; ActionCount++; LastActionFlags = (int)flags; return 0; }
		void Set_Position(int x, int y) { X = x; Y = y; }
};

class GraphicBufferClass {
	public:
		int W;
		int H;
		bool DirectDraw;
		int LockCount;
		int UnlockCount;
		int BlitCount;
		int LastBlit[6];
		int DrawRectCount;
		int FillRectCount;
		int LastRect[5];
		GraphicBufferClass(void) : W(320), H(200), DirectDraw(false), LockCount(0), UnlockCount(0), BlitCount(0), DrawRectCount(0), FillRectCount(0) { for (int i = 0; i < 6; i++) LastBlit[i] = 0; for (int i = 0; i < 5; i++) LastRect[i] = 0; }
		int Get_Width(void) const { return W; }
		int Get_Height(void) const { return H; }
		bool Get_IsDirectDraw(void) const { return DirectDraw; }
		bool Lock(void) { LockCount++; return true; }
		void Unlock(void) { UnlockCount++; }
		void Blit(GraphicBufferClass & source, int sx, int sy, int dx, int dy, int w, int h);
		void Blit(GraphicBufferClass & source, int sx, int sy, int dx, int dy, int w, int h, bool flag);
		void Draw_Rect(int x1, int y1, int x2, int y2, int color);
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
};
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass SeenPage;
extern GraphicBufferClass * LogicPage;

class PaletteClass {
	public:
		unsigned char Data[768];
		PaletteClass(void) { for (int i = 0; i < 768; i++) Data[i] = (unsigned char)i; }
		operator unsigned char * (void) { return Data; }
		operator unsigned char const * (void) const { return Data; }
		unsigned char * Get_Data(void) { return Data; }
		unsigned char const * Get_Data(void) const { return Data; }
};
extern PaletteClass GamePalette;
extern PaletteClass OriginalPalette;
class RemapControlType {
	public:
		unsigned char RemapTable[256];
		RemapControlType(void) { for (int i = 0; i < 256; i++) RemapTable[i] = (unsigned char)i; }
};
extern RemapControlType ColorRemaps[PCOLOR_COUNT];

struct TLucentType {
	int Source;
	int Dest;
	int Translucency;
	int Padding;
};
void Build_Fading_Table(unsigned char const * palette, unsigned char * table, int color, int amount);
void Build_Translucent_Table(PaletteClass const & palette, TLucentType const * cols, int count, unsigned char * table);
void Conquer_Build_Translucent_Table(PaletteClass const & palette, TLucentType const * cols, int count, unsigned char * table);
void Conquer_Build_Fading_Table(PaletteClass const & palette, unsigned char * table, int color, int amount);
void Make_Fading_Table(PaletteClass const & palette, unsigned char * table, int color, int amount);

typedef struct TheaterDataType {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;
extern TheaterDataType const Theaters[THEATER_COUNT];
class Buffer {
	public:
		unsigned char Data[64];
		Buffer(void) { Data[0] = 0; }
};
extern Buffer * TheaterBuffer;
typedef void * PKey;
extern PKey FastKey;
extern TheaterType LastTheater;

class MFCD {
	public:
		char Name[64];
		int CacheCount;
		int CacheResult;
		MFCD(void) : CacheCount(0), CacheResult(1) { Name[0] = 0; }
		MFCD(char const * name, void * key);
		bool Cache(void * buffer);
		bool Cache(void);
		static void const * Retrieve(char const * name);
};
extern MFCD * TheaterData;

class RawFileClass {
	public:
		char Name[64];
		bool Available;
		RawFileClass(char const * name);
		bool Is_Available(void) const { return Available; }
};
void const * Load_Alloc_Data(RawFileClass & file);

class CCINIClass {
	public:
		int Get_Int(char const * section, char const * entry, int defvalue) const;
		void Put_Int(char const * section, char const * entry, int value);
		TheaterType Get_TheaterType(char const * section, char const * entry, TheaterType defvalue) const;
		void Put_TheaterType(char const * section, char const * entry, TheaterType value);
		TriggerTypeClass * Get_TriggerType(char const * section, char const * entry) const;
		void Put_TriggerType(char const * section, char const * entry, TriggerTypeClass * value);
		int Entry_Count(char const * section) const;
		char const * Get_Entry(char const * section, int index) const;
		int Get_UUBlock(char const * section, void * buffer, int size) const;
		void Put_UUBlock(char const * section, void const * buffer, int len);
		void Clear(char const * section);
		void Stub_Set_Int(char const * section, char const * entry, int value);
		void Stub_Set_Entry(char const * section, char const * entry, TriggerTypeClass * trigger);
		void Stub_Set_UUBlock(char const * section, unsigned char const * data, int len);
		int Stub_Count(void) const;
		int Stub_Int_At(int index) const;
		int Stub_Get_Int(char const * section, char const * entry, int defvalue) const;
};
extern char _staging_buffer[32000];

class ScenarioClass {
	public:
		TheaterType Theater;
		CELL Waypoint[128];
		CELL Views[4];
		ScenarioClass(void) : Theater(THEATER_NONE) { for (int i = 0; i < 128; i++) Waypoint[i] = -1; for (int i = 0; i < 4; i++) Views[i] = -1; }
};
extern ScenarioClass Scen;
extern bool Debug_Map;
extern bool Debug_Unshroud;
extern bool PassedProximity;
extern int ScenarioInit;
extern bool ShareAllyVisibility;
extern int GlyphXClientSidebarWidthInLeptons;
extern int WindowList[WINDOW_COUNT][WINDOWINDEX_COUNT];
extern WindowNumberType Window;
void Change_Window(int window);
void Reset_Theater_Shapes(void);

struct NodePlayerRec { HousesType ID; };
struct NodeNameType { NodePlayerRec Player; };
class PlayerList {
	public:
		NodeNameType * Items[16];
		NodeNameType Storage[16];
		int ActiveCount;
		PlayerList(void) : ActiveCount(0) { for (int i = 0; i < 16; i++) { Items[i] = &Storage[i]; Storage[i].Player.ID = HOUSE_NONE; } }
		int Count(void) const { return ActiveCount; }
		NodeNameType * operator[](int index) const { return Items[index]; }
		NodeNameType * Ptr(int index) const { return Items[index]; }
};
class MessageListClass {
	public:
		int NumMessagesValue;
		MessageListClass(void) : NumMessagesValue(0) {}
		int Num_Messages(void) const { return NumMessagesValue; }
};
class SessionClass {
	public:
		GameType Type;
		PlayerList Players;
		MessageListClass Messages;
		SessionClass(void) : Type(GAME_NORMAL) {}
};
extern SessionClass Session;

class RulesClass {
	public:
		bool IsAllyReveal;
		RulesClass(void) : IsAllyReveal(false) {}
};
extern RulesClass Rule;

class OptionsClass {
	public:
		int FixupCount;
		OptionsClass(void) : FixupCount(0) {}
		void Fixup_Palette(void) { FixupCount++; }
};
extern OptionsClass Options;

class EventClass {
	public:
		typedef enum EventType {
			PLACE = 0, REPAIR, SELL, SELLCELL, SPECIAL_PLACE, OTHER
		} EventType;
		int Type;
		cnc_long Param1;
		cnc_long Param2;
		EventClass(void) : Type(OTHER), Param1(0), Param2(0) {}
		EventClass(EventType type, RTTIType id, CELL cell) : Type(type), Param1((cnc_long)id), Param2((cnc_long)cell) {}
		EventClass(EventType type, TARGET target) : Type(type), Param1((cnc_long)target), Param2(0) {}
		EventClass(EventType type, CELL cell) : Type(type), Param1((cnc_long)cell), Param2(0) {}
		EventClass(EventType type, SpecialWeaponType special, CELL cell) : Type(type), Param1((cnc_long)special), Param2((cnc_long)cell) {}
};
class EventListClass {
	public:
		int AddCount;
		EventClass Last;
		EventListClass(void) : AddCount(0) {}
		void Add(EventClass const & ev) { AddCount++; Last = ev; }
		void Stub_Reset(void) { AddCount = 0; Last.Type = EventClass::OTHER; Last.Param1 = 0; Last.Param2 = 0; }
};
extern EventListClass OutList;

class ChronalVortexClass {
	public:
		int SetRedrawCount;
		int RenderCount;
		ChronalVortexClass(void) : SetRedrawCount(0), RenderCount(0) {}
		void Set_Redraw(void) { SetRedrawCount++; }
		void Render(void) { RenderCount++; }
};
extern ChronalVortexClass ChronalVortex;

class KeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
		KeyboardClass(void) : MouseQX(0), MouseQY(0) {}
};
extern KeyboardClass * Keyboard;

class MapClass {
	public:
		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		cnc_long TotalValue;
		bool IsSmall;
		VectorClass<CellClass> Array;
		int XSize;
		int YSize;
		int Size;
		bool GIsToRedraw;
		bool GIsToUpdate;
		int OneTimeCount;
		int InitClearCount;
		int InitIOCount;
		int InitTheaterCount;
		int LastTheaterArg;
		int AICount;
		int DrawItCount;
		int FlagRedrawCount;
		int FlagRedrawLast;
		int AddButtonCount;
		int SetDefaultMouseCount;
		int LastMouseShape;
		int LastMouseSmall;
		int RevertMouseCount;
		int InitCount;
		int LastInitTheater;
		int CloseObjectCount;
		ObjectClass * CloseObjectValue;
		int ReadBinaryCount;
		int WriteBinaryCount;
		int WriteBinaryValue;
		int SetMapDimsCount;
		static GadgetClass * Buttons;
		MapClass(void);
		MapClass(NoInitClass const & x);
		void One_Time(void);
		void Init_Clear(void);
		void Init_IO(void);
		void Init_Theater(TheaterType theater);
		void Init(TheaterType theater = THEATER_NONE);
		void AI(KeyNumType & input, int x, int y);
		void Draw_It(bool complete = false);
		void Flag_To_Redraw(bool complete = false);
		void Add_A_Button(GadgetClass & gadget);
		void Remove_A_Button(GadgetClass & gadget);
		void Set_Default_Mouse(MouseType mouse, bool wsmall);
		bool Override_Mouse_Shape(MouseType mouse, bool wsmall);
		void Revert_Mouse_Shape(void);
		void Mouse_Small(bool wsmall);
		MouseType Get_Mouse_Shape(void) const { return MOUSE_NORMAL; }
		bool In_Radar(CELL cell) const;
		ObjectClass * Close_Object(COORDINATE coord) const;
		void Set_Map_Dimensions(int x, int y, int w, int h);
		bool Read_Binary(BufferStraw & straw);
		int Write_Binary(BufferPipe & pipe);
		void Code_Pointers(void) {}
		void Decode_Pointers(void) {}
		int TabHeight;
		int Get_Tab_Height(void) const { return(TabHeight); }
		CellClass & operator[](CELL cell) { return Array[cell]; }
		CellClass const & operator[](CELL cell) const { return Array[cell]; }
		int ID(CellClass const * ptr) { return Array.ID(ptr); }
		int ID(CellClass const & ptr) { return Array.ID(ptr); }
};

/* Free functions defined by DISPLAY.CPP itself (declared here so the
** TacticalClass methods above display.h can call the CELL overload). */
ActionType Best_Object_Action(ObjectClass const * object);
ActionType Best_Object_Action(CELL cell);
ObjectClass * Best_Object_With_Action(ObjectClass const * object);
ObjectClass * Best_Object_With_Action(CELL cell);
ActionType Best_Object_Action(DynamicVectorClass<ObjectClass *> & objects, ObjectClass const * object);
ActionType Best_Object_Action(DynamicVectorClass<ObjectClass *> & objects, CELL cell);
ObjectClass * Best_Object_With_Action(DynamicVectorClass<ObjectClass *> & objects, ObjectClass const * object);
ObjectClass * Best_Object_With_Action(DynamicVectorClass<ObjectClass *> & objects, CELL cell);

void Stub_Set_Smudge_Bib(int type, int bib);
void Stub_Set_Overlay_Wall(int type, int wall);
extern int Stub_MouseX;
extern int Stub_MouseY;
extern int Stub_ShiftDown;
extern int Stub_TargetLegalFlag;
extern ObjectClass * Stub_AsObjectPtr;
extern int Stub_TypeInitCount;
void Stub_Reset_Recorders(void);
int Stub_Recorder_Snapshot(long long * out, int len);
int Stub_INI_Snapshot(long long * out, int len);


/* ---- TD (TIBERIANDAWN) additions ---- */
typedef enum SourceType : char {
	SOURCE_NONE=-1, SOURCE_FIRST=0, SOURCE_NORTH=SOURCE_FIRST, SOURCE_EAST,
	SOURCE_SOUTH, SOURCE_WEST, SOURCE_SHIPPING, SOURCE_BEACH, SOURCE_AIR,
	SOURCE_VISIBLE, SOURCE_ENEMYBASE, SOURCE_HOMEBASE, SOURCE_OCEAN, SOURCE_COUNT
} SourceType;

#ifndef READ
#define READ 1
#endif
#ifndef WRITE
#define WRITE 2
#endif
class CCFileClass {
	public:
		unsigned char Data[8192];
		cnc_long DataLen;
		cnc_long Pos;
		char NameBuf[260];
		CCFileClass(char const * filename) : DataLen(0), Pos(0) {
			memset(Data, 0, sizeof(Data));
			if (filename) strncpy(NameBuf, filename, sizeof(NameBuf) - 1), NameBuf[sizeof(NameBuf) - 1] = 0;
			else NameBuf[0] = 0;
		}
		CCFileClass(void) : DataLen(0), Pos(0) { memset(Data, 0, sizeof(Data)); NameBuf[0] = 0; }
		int Is_Available(void) { return(1); }
		int Open(int rights = READ) { (void)rights; Pos = 0; return(1); }
		void Close(void) {}
		cnc_long Read(void * buffer, cnc_long size) {
			cnc_long n = size;
			if (Pos + n > DataLen) n = DataLen - Pos;
			if (n < 0) n = 0;
			memcpy(buffer, Data + Pos, (size_t)n);
			Pos += n;
			return(n);
		}
		cnc_long Write(void const * buffer, cnc_long size) {
			cnc_long n = size;
			if (Pos + n > (cnc_long)sizeof(Data)) n = (cnc_long)sizeof(Data) - Pos;
			if (n < 0) n = 0;
			memcpy(Data + Pos, buffer, (size_t)n);
			Pos += n;
			if (Pos > DataLen) DataLen = Pos;
			return(n);
		}
		cnc_long Size(void) { return(DataLen); }
};
class MixFileClass : public MFCD {
	public:
		MixFileClass(char const * name);
		static void const * Retrieve(char const * name);
		static void Cache(char const * name);
		void Cache(void);
		static void Free_All(void);
};
extern KeyboardClass * _Kbd;
extern CELL Waypoint[28];
extern CELL Views[4];
extern DynamicVectorClass<TriggerClass *> CellTriggers;
extern MessageListClass Messages;
extern GameType GameToPlay;
extern int FontHeight;
extern int ShapeBufferSize;
extern int CachedIconsDrawn;
extern int UnCachedIconsDrawn;
extern int OverlappedVideoBlits;
char const * Fading_Table_Name(char const * base, TheaterType theater);
TheaterType Theater_From_Name(char const * name);
COORDINATE XYPixel_Coord(int x, int y);
COORDINATE Coord_Scatter(COORDINATE coord, int radius, bool use_max);
int WWGetPrivateProfileInt(char const * section, char const * entry, int def, char const * file);
unsigned int WWGetPrivateProfileString(char const * section, char const * entry, char const * def, char * buffer, unsigned int size, char const * file);
int WWWritePrivateProfileInt(char const * section, char const * entry, int value, char const * file);
int WWWritePrivateProfileString(char const * section, char const * entry, char const * value, char const * file);

#endif
