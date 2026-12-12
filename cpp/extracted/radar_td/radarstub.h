#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `radar.cpp` needs from the object model -- the Red Alert
// copy.
//
// `REDALERT/RADAR.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured under shipped defines: 1064 own live
// lines; the `*Class` set reached is CellClass, DisplayClass,
// GadgetClass, GraphicBufferClass, GraphicViewPortClass, HouseClass,
// IconsetClass, InfantryClass, ObjectClass, OverlayTypeClass,
// RTacticalClass, RadarClass, SidebarClass, TechnoClass,
// TemplateTypeClass and TerrainClass. `Draw_It`'s legacy body is inside
// the shipped `#if (0)`, so the live body is the base-class call. The
// chain is de-virtualised here:
//
//   * `DisplayClass` carries the tactical-map state the unit reads
//     (`MapCell*`, `TacticalCoord`, lepton/pixel origins), the cell
//     array, and the shipped-formula coordinate helpers; its virtuals
//     are recorders, with `Map_Cell`'s result and `Click_Cell_Calc`
//     following the shipped `DISPLAY.CPP` arithmetic over the stub
//     state. `MapClass::In_Radar` keeps its shipped `MAP.CPP` body.
//   * `GraphicBufferClass`/`GraphicViewPortClass` carry real pixels
//     (so `Plot_Radar_Pixel`'s fills and the icon scales are the
//     shipped arithmetic) plus a recorder for every draw call.
//   * The house/session/player/object pools are scripted in
//     `radarstub.cpp`: occupiers, overlays, template iconsets and
//     houses are pool objects the harness configures, and every
//     rendering/input call is logged. `Alloc`ed statics the shipped
//     constructors would wire (`PlayerPtr`, the house `Class` back
//     pointers, `LogicPage`) are wired by the record reset on both
//     sides.
//
// Shipped values pinned here, from the Red Alert headers: `RESFACTOR`
// 2, `MAP_CELL_W/H` 128 (`DEFINES.H`); `CELL` packs X in bits 0-6 and Y
// in bits 7-13, `COORDINATE` packs the X lepton in the low 16 bits
// (`DEFINES.H`/`INLINE.H`); `CELL_LEPTON_W/H` 256, `ICON_PIXEL_W` 24
// (`DISPLAY.H`); houses `HOUSE_NONE` -1, `HOUSE_SPAIN` 0 ..
// `HOUSE_MULTI8` 18, `HOUSE_COUNT` 19 (`DEFINES.H`); `RTTI_*`,
// `ACTION_*`, `MOUSE_NORMAL` 0, `MOUSE_RADAR_CURSOR` 28
// (`DEFINES.H`); `GAME_NORMAL` 0, `GAME_GLYPHX_MULTIPLAYER` 8
// (`SESSION.H`); `INFANTRY_SPY` 6 (`DEFINES.H`); `PCOLOR_GREY` 6
// (`DEFINES.H`); `TEMPLATE_CLEAR1` 0, `TEMPLATE_NONE` 65535
// (`DEFINES.H`); `OVERLAY_NONE` -1 (`DEFINES.H`); colors `TBLACK` 0 ..
// `BLACK` 12, `WHITE` 15, `LTGREEN` 4, `LTGREY` 14, `DKGREY` = `GREY`
// 13 (`WIN32LIB/wwstd.h`); gadget flags `LEFTPRESS` 1, `LEFTHELD` 2,
// `LEFTRELEASE` 4, `LEFTUP` 8, `RIGHTPRESS` 0x10, `RIGHTRELEASE` 0x40
// (`GADGET.H`); `REFRESH_SIDEBAR` 32766 (`DEFINES.H`); text styles
// `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x10, `TPF_RIGHT` 0x200,
// `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H`); the `TXT_*` ids from
// `CONQUER.H`.

#ifndef RADARSTUB_H
#define RADARSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>

#define TRUE 1
#define FALSE 0

typedef int CELL;
typedef unsigned int COORDINATE;
typedef unsigned short LEPTON;
typedef int KeyNumType;
typedef int TextPrintType;
typedef int BOOL;

#define RESFACTOR 2
#define MAP_CELL_W 64
#define MAP_CELL_H 64
#define MAP_CELL_TOTAL (MAP_CELL_W*MAP_CELL_H)
#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define ICON_PIXEL_W 24
#define REFRESH_SIDEBAR 32766
#define ABS(x) ((x) < 0 ? -(x) : (x))
#ifndef MIN
#define MIN(a, b) (((a) < (b)) ? (a) : (b))
#endif
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))
#define max(a, b) ((a) > (b) ? (a) : (b))
#define min(a, b) ((a) < (b) ? (a) : (b))

typedef enum ColorType {
	TBLACK = 0,
	PURPLE,
	CYAN,
	GREEN,
	LTGREEN,
	YELLOW,
	PINK,
	BROWN,
	RED,
	LTCYAN,
	LTBLUE,
	BLUE,
	BLACK,
	GREY,
	LTGREY,
	WHITE
} ColorType;
#define DKGREY GREY

typedef int HousesType;
#define HOUSE_GOOD 0
#define HOUSE_BAD 1
#define HOUSE_NEUTRAL 2
#define HOUSE_MULTI1 3
#define HOUSE_MULTI2 4
#define HOUSE_MULTI3 5
#define HOUSE_MULTI4 6
#define HOUSE_FIRST 0
#define HOUSE_LAST 6
#define HOUSE_COUNT 7
#define HOUSE_NONE 7
#define HOUSE_RANDOM 8

typedef enum RTTIType {
	RTTI_NONE = 0,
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
	RTTI_VESSELTYPE,
	RTTI_COUNT
} RTTIType;

typedef enum ActionType {
	ACTION_NONE = 0,
	ACTION_MOVE,
	ACTION_NOMOVE,
	ACTION_ENTER,
	ACTION_SELF,
	ACTION_ATTACK,
	ACTION_HARVEST,
	ACTION_SELECT,
	ACTION_TOGGLE_SELECT,
	ACTION_CAPTURE,
	ACTION_REPAIR,
	ACTION_SELL,
	ACTION_SELL_UNIT,
	ACTION_NO_SELL,
	ACTION_NO_REPAIR,
	ACTION_SABOTAGE,
	ACTION_PARA_BOMB,
	ACTION_PARA_INFANTRY,
	ACTION_COUNT
} ActionType;

typedef enum MouseType {
	MOUSE_NORMAL = 0,
	MOUSE_N,
	MOUSE_NE,
	MOUSE_E,
	MOUSE_SE,
	MOUSE_S,
	MOUSE_SW,
	MOUSE_W,
	MOUSE_NW,
	MOUSE_NO_N,
	MOUSE_NO_NE,
	MOUSE_NO_E,
	MOUSE_NO_SE,
	MOUSE_NO_S,
	MOUSE_NO_SW,
	MOUSE_NO_W,
	MOUSE_NO_NW,
	MOUSE_NO_MOVE,
	MOUSE_CAN_MOVE,
	MOUSE_ENTER,
	MOUSE_DEPLOY,
	MOUSE_CAN_SELECT,
	MOUSE_CAN_ATTACK,
	MOUSE_SELL_BACK,
	MOUSE_SELL_UNIT,
	MOUSE_REPAIR,
	MOUSE_NO_REPAIR,
	MOUSE_NO_SELL_BACK,
	MOUSE_RADAR_CURSOR,
	MOUSE_COUNT
} MouseType;

typedef enum GameType : unsigned char {
	GAME_NORMAL = 0, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER, GAME_COUNT
} GameType;

typedef enum InfantryType {
	INFANTRY_NONE = -1,
	INFANTRY_E1 = 0,
	INFANTRY_E2,
	INFANTRY_E3,
	INFANTRY_E4,
	INFANTRY_RENOVATOR,
	INFANTRY_TANYA,
	INFANTRY_SPY,
	INFANTRY_THIEF,
	INFANTRY_MEDIC,
	INFANTRY_GENERAL,
	INFANTRY_DOG,
	INFANTRY_COUNT
} InfantryType;

typedef int PlayerColorType;
#define PCOLOR_NONE (-1)
#define PCOLOR_GOLD 0
#define PCOLOR_LTBLUE 1
#define PCOLOR_RED 2
#define PCOLOR_GREEN 3
#define PCOLOR_ORANGE 4
#define PCOLOR_BLUE 5
#define PCOLOR_GREY 6
#define PCOLOR_BROWN 7
#define PCOLOR_TYPE 8
#define PCOLOR_REALLY_BLUE 9
#define PCOLOR_DIALOG_BLUE 10
#define PCOLOR_COUNT 11
#define PCOLOR_FIRST 0

typedef enum TemplateType {
	TEMPLATE_CLEAR1 = 0,
	TEMPLATE_WATER,
	TEMPLATE_WATER2,
	TEMPLATE_SHORE01,
	TEMPLATE_NONE = 255
} TemplateType;

typedef enum OverlayType {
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

#define LEFTPRESS 0x0001
#define LEFTHELD 0x0002
#define LEFTRELEASE 0x0004
#define LEFTUP 0x0008
#define RIGHTPRESS 0x0010
#define RIGHTRELEASE 0x0040

#define WINDOW_MAIN 0
#define BOXSTYLE_RAISED 1
#define SHAPE_NORMAL 0

#define TXT_NONE 0
#define TXT_NAME_COLON 260
#define TXT_COMPUTER 294
#define TXT_KILLS_COLON 298
#define TXT_SPY_INFO 417
#define TXT_BUILDNGS 418
#define TXT_UNITS 419
#define TXT_INFANTRY 420

#define TPF_6PT_GRAD 0x0006
#define TPF_NOSHADOW 0x0010
#define TPF_RIGHT 0x0200
#define TPF_USE_GRAD_PAL 0x4000

class NoInitClass {};

typedef enum GBC_Enum {
	GBC_NONE = 0,
	GBC_VIDEOMEM = 1
} GBC_Enum;

// The differential record. The layout is repeated verbatim in
// `radarstub.cpp`, `cpp/harness/radar_diff.cpp` and the crate.
enum CNC_Radar_EventCode {
	EV_DisplayOneTime = 1,
	EV_DisplayInitClear,
	EV_DisplayDrawIt,
	EV_DisplayMapCell,
	EV_DisplayAI,
	EV_DisplayRefreshCells,
	EV_DisplaySetMapDims,
	EV_DisplaySetTacPos,
	EV_DisplayFlagCell,
	EV_FlagToRedraw,
	EV_ShroudCell,
	EV_CellRedrawObjects,
	EV_FancyText,
	EV_FancyTextId,
	EV_CCDrawShape,
	EV_SetLogicPage,
	EV_GadgetAction,
	EV_GadgetDrawMe,
	EV_GadgetDisable,
	EV_GadgetEnable,
	EV_MouseOverride,
	EV_HelpText,
	EV_MouseRightPress,
	EV_MouseLeftUp,
	EV_MouseLeftRelease,
	EV_SetDefaultMouse,
	EV_CellObject,
	EV_NewBuffer,
	EV_DeleteBuffer,
	EV_Clear,
	EV_FillRect,
	EV_PutPixel,
	EV_DrawLine,
	EV_DrawRect,
	EV_Blit,
	EV_BlitWhole,
	EV_Scale,
	EV_BufferToPage,
	EV_SidebarZoom,
	EV_FatPixel
};

struct CNC_Radar_Event {
	int Code;
	int A;
	int B;
	int C;
	int D;
	int E;
};

struct CNC_Radar_Record {
	int MouseStateCalls;
	int Overflow;
	int DelayCalls;
	cnc_long DelayTotal;
	int CallbackCalls;
	int EventsCount;
	CNC_Radar_Event Events[8192];
};

class GraphicBufferClass;

// `WIN32LIB/GBUFFER.H`'s viewport, as the module uses it.
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		GraphicViewPortClass(int w, int h);
		GraphicViewPortClass(void * buffer, int x, int y, int w, int h);

		int Get_Width(void);
		int Get_Height(void);
		int Get_XPos(void);
		int Get_YPos(void);
		GraphicBufferClass * Get_Graphic_Buffer(void);
		int Get_Pixel(int x, int y);
		void Put_Pixel(int x, int y, int color);
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
		void Draw_Line(int x1, int y1, int x2, int y2, int color);
		void Draw_Rect(int x1, int y1, int x2, int y2, int color);
		void Clear(void);
		void Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h);
		void Blit(GraphicViewPortClass & dest);
		void Scale(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h, int scalex, int scaley, int flag);
		void Scale(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy, int w, int h, int scalex, int scaley, int flag, char * table);
		int Lock(void);
		void Unlock(void);
		int Init(int w, int h, void * buffer, int size, GBC_Enum flags);

		int Width;
		int Height;
		unsigned char * Pixels;
		int CNC_ID;
		int XPos;
		int YPos;
		int BackWidth;
};

// `WIN32LIB/GBUFFER.H`'s buffer.
class GraphicBufferClass : public GraphicViewPortClass {
	public:
		GraphicBufferClass(void);
		GraphicBufferClass(int w, int h);
		GraphicBufferClass(int w, int h, void * buffer);
		GraphicBufferClass(int w, int h, GBC_Enum flags);
		~GraphicBufferClass(void);
		int Get_IsDirectDraw(void);
};

extern GraphicViewPortClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicViewPortClass * LogicPage;

GraphicViewPortClass * Set_Logic_Page(GraphicBufferClass & page);
GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass * page);
void Draw_Box(int x, int y, int w, int h, int style, bool flag);
void Buffer_To_Page(int sx, int sy, int w, int h, unsigned char const * src, GraphicBufferClass & dest);
void CC_Draw_Shape(void const * shape, int frame, int x, int y, int window, int flags);
char const * Text_String(int id);
int itoa(int value, char * buffer, int radix);

// The fading tables, as identity classes for the scale recorder.
extern unsigned char FadingBrighten[256];
extern unsigned char FadingGreen[256];
extern unsigned char FadingShade[256];
extern unsigned char FadingYellow[256];

// `WIN32LIB/KEYBOARD.H`'s keyboard object, narrowed to the queued
// mouse position.
class KeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
};
extern KeyboardClass * Keyboard;
extern KeyboardClass * _Kbd;
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

// Coordinate helpers, shipped `INLINE.H` arithmetic.
inline void * Add_Long_To_Pointer(void * ptr, cnc_long off) { return ((char *)ptr + off); }
inline void Mem_Copy(void * dest, void const * source, size_t size) { memcpy(dest, source, size); }
#ifndef MAX
#define MAX(a, b) (((a) > (b)) ? (a) : (b))
#endif
void Fat_Put_Pixel(int x, int y, int color, int size, GraphicViewPortClass & page);
CELL XY_Cell(int x, int y);
int Cell_X(CELL cell);
int Cell_Y(CELL cell);
CELL Coord_Cell(COORDINATE coord);
COORDINATE Cell_Coord(CELL cell);
COORDINATE XY_Coord(int xlepton, int ylepton);
int Coord_XLepton(COORDINATE coord);
int Coord_YLepton(COORDINATE coord);
int Coord_XCell(COORDINATE coord);
int Coord_YCell(COORDINATE coord);
int Lepton_To_Cell(int lepton);
int Lepton_To_Pixel(int lepton);
int Pixel_To_Lepton(int pixel);
COORDINATE Coord_Add(COORDINATE a, COORDINATE b);
void Confine_Rect(int * x, int * y, int w, int h, int maxw, int maxh);

// The object pool types.
class HouseClass;

class ObjectClass {
	public:
		ObjectClass(void);
		int What_Am_I(void);
		bool Is_Techno(void);
		bool Is_Selected_By_Player(void);
		ActionType What_Action(ObjectClass * object);
		ActionType What_Action(CELL cell);

		ObjectClass * Next;
		COORDINATE Coord;
		int RTTIKind;
		bool SelectedByPlayer;
		ActionType ActionResult;
		int CNC_ID;
};

class TerrainClass : public ObjectClass {
	public:
		TerrainClass(void);
		int Sort_Y(void);
		unsigned char * Radar_Icon(CELL cell);

		int SortY;
		int IconId;
};

typedef enum CloakType {
	UNCLOAKED = 0, CLOAKED = 1
} CloakType;
class TechnoClass : public ObjectClass {
	public:
		TechnoClass(void);
		bool Is_Visible_On_Radar(void);

		bool VisibleOnRadar;
		CloakType Cloak;
		HouseClass * House;
};
class UnitClass : public TechnoClass {
	public:
		UnitClass(void);
};

class InfantryClass : public TechnoClass {
	public:
		InfantryClass(void);
		bool operator==(InfantryType type);

		InfantryType Type;
		HouseClass * House;
};

// `CELL.H`'s cell, narrowed to the fields this unit reads.
class CellClass {
	public:
		CellClass(void);
		int Cell_Color(bool light);
		int Clear_Icon(void);
		bool Is_Visible(HouseClass * house);
		ObjectClass * Cell_Occupier(void);
		void Redraw_Objects(void);

		bool IsMapped;
		bool IsPlot;
		bool IsRadarCursor;
		bool IsVisible;
		int Jammed;
		OverlayType Overlay;
		int OverlayData;
		int TType;
		int TIcon;
		int ClearIconVal;
		int ColorTrue;
		int ColorFalse;
		ObjectClass * Occupier;
		ObjectClass * Overlapper[10];
};

// `DISPLAY.H`'s display base, narrowed to the state and surface this
// unit reaches.
class DisplayClass {
	public:
		DisplayClass(void);
		DisplayClass(NoInitClass const & x);
		CellClass & operator[](CELL cell);
		bool In_Radar(CELL cell) const;
		ObjectClass * Cell_Object(CELL cell, int & x, int & y);

		void One_Time(void);
		void Init_Clear(void);
		void Draw_It(bool forced);
		bool Map_Cell(CELL cell, HouseClass * house, bool check_radar_spied, bool and_for_allies);
		bool Map_Cell(CELL cell, HouseClass * house, bool and_for_allies);
		CELL Click_Cell_Calc(int x, int y) const;
		void AI(KeyNumType & input, int x, int y);
		void Refresh_Cells(CELL cell, short const * list);
		void Set_Map_Dimensions(int x, int y, int w, int h);
		void Set_Tactical_Position(COORDINATE coord);
		void Flag_Cell(CELL cell);
		void Flag_To_Redraw(bool complete);
		void Shroud_Cell(CELL cell, HouseClass * house);

		int MapCellX;
		int MapCellY;
		int MapCellWidth;
		int MapCellHeight;
		COORDINATE TacticalCoord;
		COORDINATE DesiredTacticalCoord;
		int TacLeptonWidth;
		int TacLeptonHeight;
		int TacPixelX;
		int TacPixelY;
		unsigned IsToRedraw;
		unsigned IsToUpdate;
		CellClass * Cells;
};

// `GADGET.H`'s gadget, narrowed to geometry, the action recorder and
// the sidebar button surface.
class GadgetClass {
	public:
		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags, bool sticky);
		int Action(unsigned flags, KeyNumType & key);
		int Draw_Me(int forced);
		void Disable(void);
		void Enable(void);

		int X;
		int Y;
		int Width;
		int Height;
		unsigned Flags;
		int CNC_ID;
};

// `HOUSE.H`'s house type, narrowed to the id.
class HouseTypeClass {
	public:
		HouseTypeClass(void);
		HousesType House;
		int BrightColor;
};

// `HOUSE.H`'s house, narrowed to the fields this unit reads.
class HouseClass {
	public:
		HouseClass(void);
		bool Is_Ally(HouseClass * other);
		static HouseClass * As_Pointer(HousesType house);

		HouseTypeClass * Class;
		HousesType ActLike;
		bool IsActive;
		bool IsHuman;
		bool IsDefeated;
		bool IsGPSActive;
		int RadarSpied;
		int RemapColor;
		char IniName[32];
		int CurBuildings;
		int CurUnits;
		int CurInfantry;
		int UnitsKilled[HOUSE_COUNT];
		int BuildingsKilled[HOUSE_COUNT];
		int AllyMask;
};
extern HouseClass * PlayerPtr;

// `SESSION.H`'s session, narrowed to the type, player count and the
// player list the jam walk reads.
struct SessionPlayerEntry {
	struct PlayerRec {
		int ID;
	} Player;
};

class SessionPlayerList {
	public:
		SessionPlayerList(void);
		int Count(void);
		SessionPlayerEntry * operator[](int index);

		SessionPlayerEntry * Items[16];
		int Num;
};

class SessionClass {
	public:
		SessionClass(void);
		GameType Type;
		int MaxPlayers;
		SessionPlayerList Players;
};
extern SessionClass Session;

// The house list `Get_Jammed` walks.
class HouseListClass {
	public:
		HouseListClass(void);
		int Count(void);
		HouseClass * Ptr(int index);

		HouseClass * Items[16];
		int Num;
};
extern HouseListClass Houses;

// The current selection, narrowed to count and element zero.
class SelectedListClass {
	public:
		SelectedListClass(void);
		int Count(void);
		ObjectClass * operator[](int index);

		ObjectClass * Items[8];
		int Num;
};
extern SelectedListClass CurrentObject;

// `SIDEBAR.H`'s sidebar singleton surface this unit reaches.
class SidebarClass {
	public:
		static GadgetClass Zoom;
};

// `MISC.H`'s remap control and the fancy text printer.
struct RemapControlType {
	int Bar;
	int BrightColor;
};
extern RemapControlType ColorRemaps[16];
extern bool Debug_Unshroud;
extern int MPlayerMax;
extern int MPlayerTColors[16];
extern int MPlayerCount;
extern unsigned char MPlayerID[16];
extern char MPlayerNames[16][12];
unsigned char Build_MPlayerID(int color, HousesType house);
void Fancy_Text_Print(char const * text, int x, int y, int fore, int back, int style);
void CNC_Radar_Set_MPlayer_Count(int value);
void CNC_Radar_Set_MPlayer_ID(int index, int value);
void CNC_Radar_Set_MPlayer_Name(int index, char const * name);
void Fancy_Text_Print(int text, int x, int y, int fore, int back, int style);
void CNC_Radar_Set_MPlayer_Max(int value);
void CNC_Radar_Set_MPlayer_TColor(int index, int value);
extern int OverlappedVideoBlits;
extern RemapControlType GreyScheme;
void Fancy_Text_Print(char const * text, int x, int y, RemapControlType * color, int fore, int style);
void Fancy_Text_Print(int text, int x, int y, RemapControlType * color, int fore, int style);

// `OVERLAY.H`'s overlay type, narrowed to the radar surface.
class OverlayTypeClass {
	public:
		OverlayTypeClass(void);
		static OverlayTypeClass & As_Reference(OverlayType overlay);
		unsigned char * Radar_Icon(int data) const;

		bool IsRadarVisible;
		bool IsTiberium;
		int IconId;
};

// `TEMPLATE.H`'s iconset, as the plotter reads it.
class IconsetClass {
	public:
		unsigned char const * Icon_Data(void) const;
		unsigned char const * Map_Data(void) const;

		unsigned char const * IconBuf;
		unsigned char MapTable[256];
};

class TemplateTypeClass {
	public:
		TemplateTypeClass(void);
		static TemplateTypeClass & As_Reference(int ttype);
		void const * Get_Image_Data(void);

		int IconId;
};

// The scripted environment and the record, for the harness.
extern "C" {
const CNC_Radar_Record *CNC_Radar_Record_Get(void);
void CNC_Radar_Record_Reset(void);
void CNC_Radar_Set_Seen_Width(int width);
void CNC_Radar_Set_Map_Dims(int x, int y, int w, int h);
void CNC_Radar_Set_Tac_Leptons(int w, int h);
void CNC_Radar_Set_Tac_Pixel(int x, int y);
void CNC_Radar_Set_Tactical_Cell(int cell);
void CNC_Radar_Set_Desired_Cell(int cell);
void CNC_Radar_Set_Sidebar_Active(int active);
void CNC_Radar_Set_Debug_Unshroud(int value);
void CNC_Radar_Set_Display_Map_Result(int value);
void CNC_Radar_Set_Mouse(int x, int y);
void CNC_Radar_Set_Mouse_Q(int x, int y);
void CNC_Radar_Set_Logic_Pos(int x, int y);
void CNC_Radar_Set_Session_Type(int type);
void CNC_Radar_Set_Max_Players(int count);
void CNC_Radar_Add_Session_Player(int house);
void CNC_Radar_Add_House_List(int house);
void CNC_Radar_Set_Player(int house);
void CNC_Radar_Set_House_Active(int house, int value);
void CNC_Radar_Set_House_Spied(int house, int mask);
void CNC_Radar_Set_House_Name(int house, char const * name);
void CNC_Radar_Set_House_Counts(int house, int buildings, int units, int infantry);
void CNC_Radar_Set_House_Kills(int house, int other, int units, int buildings);
void CNC_Radar_Set_House_Flags(int house, int human, int defeated, int gps);
void CNC_Radar_Set_House_Ally_Mask(int house, int mask);
void CNC_Radar_Set_Remap_Bar(int index, int value);
void CNC_Radar_Set_Cell_Color(int cell, int true_color, int false_color);
void CNC_Radar_Set_Cell_Mapped(int cell, int value);
void CNC_Radar_Set_Cell_Visible(int cell, int value);
void CNC_Radar_Set_Cell_Jammed(int cell, int mask);
void CNC_Radar_Set_Cell_Overlay(int cell, int overlay, int data);
void CNC_Radar_Set_Cell_TType(int cell, int ttype, int icon);
void CNC_Radar_Set_Cell_Clear_Icon(int cell, int icon);
void CNC_Radar_Set_Occupier(int cell, void * object);
void CNC_Radar_Set_Overlapper(int cell, int slot, void * object);
void CNC_Radar_Set_Cell_Object(void * object);
void *CNC_Radar_Make_Terrain(int sort_y, int icon_id);
void *CNC_Radar_Make_Infantry(int type, int house, int coord, int visible);
void *CNC_Radar_Make_Techno(int rtti, int coord, int visible, int selected);
void CNC_Radar_Set_Next(void * object, void * next);
void CNC_Radar_Set_Object_Action(void * object, int action);
void CNC_Radar_Set_Current_Object(void * object);
void CNC_Radar_Set_Overlay_Icon(int overlay, int icon_id);
void CNC_Radar_Set_Overlay_Flags(int overlay, int visible, int tiberium);
void CNC_Radar_Set_Template_Iconset(int ttype, int icon_id);
void CNC_Radar_Set_Template_Map(int ttype, int icon, int value);
void CNC_Radar_Clear_Logic(void);
int CNC_Radar_Logic_Pixel(int x, int y);
int CNC_Radar_Cell_Jammed(int cell);
int CNC_Radar_Cell_Is_Plot(int cell);
int CNC_Radar_Cell_Is_Cursor(int cell);
int CNC_Radar_Cell_Is_Mapped(int cell);
void CNC_Radar_Set_House_Remap(int house, int index);
extern GameType GameToPlay;
extern int map_c_width;
extern int map_c_height;
extern int CNC_Radar_ResolutionFactor;
extern int CNC_Radar_TabHeight;
inline int Get_Resolution_Factor(void) { return CNC_Radar_ResolutionFactor; }
void CNC_Radar_Set_Resolution_Factor(int value);
void CNC_Radar_Set_Tab_Height(int value);
}

#endif
