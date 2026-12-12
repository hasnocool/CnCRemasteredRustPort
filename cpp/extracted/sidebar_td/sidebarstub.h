#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `sidebar.cpp` needs from the object model -- Red Alert copy.
//
// `REDALERT/SIDEBAR.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with `tools/measure_units.py --defines
// shipped`: the unit is 1058 own live lines; the `*Class` names its live
// lines reach are BuildingClass, ControlClass, EventClass, FactoryClass,
// GadgetClass, InitClass, NoInitClass, ObjectTypeClass, PaletteClass,
// PowerClass, SBGadgetClass, SelectClass, ShapeButtonClass, SidebarClass
// (the module), StripClass, TechnoClass and TechnoTypeClass.
//
// Bases supplied here with shipped bodies where the unit reaches them:
// `StageClass` is `STAGE.H:59-79` verbatim; `GadgetClass` ctor/`Draw_Me`
// gate are `GADGET.CPP:101-117`/`:423-430`; `ControlClass` ctor is
// `CONTROL.CPP:70-74`; `ToggleClass` ctor and Turn_On/Turn_Off are
// `TOGGLE.CPP:62-67`/`:86-112`. The one-bit shipped fields are plain
// `unsigned` here and in `sidebar.h` (every use is boolean; the translator
// emits full-width fields anyway). The display/factory/house/event surface
// is recorded by `sidebarstub.cpp`, translated with the unit, so both
// halves of the differential harness run the same closure. `Map`'s own
// type (`DisplayStubClass : SidebarClass`) lives in `sidebarmapstub.h`,
// included at the end of `sidebar.h` once `SidebarClass` is complete.
//
// Pinned shipped values: RTTIType (`DEFINES.H:422-455`), SpecialWeaponType
// (`DEFINES.H:806-818`), TheaterType (`DEFINES.H:2946-2954`), HousesType
// HOUSE_NONE -1, WindowNumberType (`DEFINES.H:3016-3026`: MAIN 0, SIDEBAR
// 4), WindowIndexType (`WIN32LIB/WW_WIN.H:60-69`: X/Y/WIDTH/HEIGHT 0-3,
// WindowList[][9]), ShapeFlags (`WIN32LIB/SHAPE.H:65-78`: NORMAL 0,
// WIN_REL 0x10, CENTER 0x20, FADING 0x100, GHOST 0x1000), GameType
// (`SESSION.H:118-126`: NORMAL 0, GLYPHX_MULTIPLAYER 8), PipEnum
// (`DEFINES.H:2544-2551`: READY 3, HOLDING 4), Gadget FlagEnum
// (`GADGET.H:102-110`), VoxType (`DEFINES.H:3349-3405`), VOC_SCOLD 72,
// RESFACTOR 2 under WIN32 (`DEFINES.H:222`), SIDEBAR_WID 80,
// ICON_PIXEL_W 24 (`DISPLAY.H:42`), REFRESH_SIDEBAR 32766
// (`DEFINES.H:519`), CYCLE_COLOR_START 96 / COUNT 7 (`DEFINES.H:2839-40`),
// TXT_NONE 0 (`CONQUER.H:16`), MOUSE_NORMAL 0 (`DEFINES.H:2592`),
// SpecialWeaponFile (`CONST.CPP:132-141`). GREEN/BLACK and BenchType are
// narrowed (only equality/recorded, never compared across builds).
#ifndef SIDEBARSTUB_H
#define SIDEBARSTUB_H

#include <assert.h>
#include <new>
#include <string.h>
#include <stdio.h>

#ifndef WIN32
#define WIN32 1
#endif
#ifndef ENGLISH
#define ENGLISH 1
#endif
#define RESFACTOR 2
#define SIDEBAR_WID 80
#define ICON_PIXEL_W 24
#define REFRESH_SIDEBAR 32766
#define CYCLE_COLOR_START 32
#define CYCLE_COLOR_COUNT 7
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define TXT_NONE 0
#define TBLACK 0
#define BLACK 12
#define GREEN 3
#define LTGREY 14
#define CC_GREEN GREEN
#define TXT_BUTTON_SELL 5
#define TXT_REPAIR_BUTTON 10
#define TXT_ION_CANNON 231
#define TXT_NUKE_STRIKE 232
#define TXT_AIR_STRIKE 233
#define TXT_MAP 612
const int TPF_6POINT=0x0001;
const int TPF_NOSHADOW=0x0010;
const int UNIT_HARVESTER=10;
const int UNIT_MCV=16;

typedef enum RTTIType {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL, RTTI_COUNT
} RTTIType;

typedef enum SpecialWeaponType {
	SPC_NONE=0, SPC_ION_CANNON, SPC_NUCLEAR_BOMB, SPC_AIR_STRIKE, SPC_COUNT,
	SPC_FIRST=0, SPC_ANY=1
} SpecialWeaponType;

inline SpecialWeaponType & operator++(SpecialWeaponType & n) { n = (SpecialWeaponType)(((int)n)+1); return n; }
inline SpecialWeaponType operator++(SpecialWeaponType & n, int) { SpecialWeaponType o = n; ++n; return o; }

typedef enum HousesType {
	HOUSE_NONE=-1, HOUSE_GOOD=0, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;

typedef enum TheaterType {
	THEATER_NONE=-1, THEATER_DESERT=0, THEATER_JUNGLE, THEATER_TEMPERATE,
	THEATER_WINTER, THEATER_COUNT, THEATER_FIRST=0
} TheaterType;

typedef enum KeyNumType {
	KN_NONE=0, KN_TAB=9, KN_UP=0x100, KN_DOWN=0x101, KN_BUTTON=0x8000
} KeyNumType;

typedef enum MouseType {
	MOUSE_NORMAL=0, MOUSE_DUMMY=1
} MouseType;

typedef enum WindowNumberType {
	WINDOW_MAIN=0, WINDOW_ERROR, WINDOW_TACTICAL, WINDOW_MENU,
	WINDOW_SIDEBAR, WINDOW_EDITOR, WINDOW_PARTIAL, WINDOW_CUSTOM,
	WINDOW_VIRTUAL
} WindowNumberType;

typedef enum WindowIndexType {
	WINDOWX=0, WINDOWY, WINDOWWIDTH, WINDOWHEIGHT,
	WINDOWFCOL, WINDOWBCOL, WINDOWCURSORX, WINDOWCURSORY
} WindowIndexType;

/* Shipped as an enum (`WIN32LIB/SHAPE.H:63-78`); int typedef here because
** the unit passes `SHAPE_WIN_REL|SHAPE_NORMAL` expressions, which MSVC
** converts to the enum implicitly and clang rejects. Values pinned. */
typedef int ShapeFlags_Type;
const int SHAPE_NORMAL=0x0000;
const int SHAPE_WIN_REL=0x0010;
const int SHAPE_CENTER=0x0020;
const int SHAPE_FADING=0x0100;
const int SHAPE_GHOST=0x1000;
typedef int DirType;
#define DIR_N 0

typedef enum GameType {
	GAME_NORMAL=0, GAME_MODEM, GAME_NULL_MODEM, GAME_IPX, GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

typedef enum BenchType {
	BENCH_NONE=0, BENCH_SIDEBAR=1
} BenchType;

typedef enum PipEnum {
	PIP_EMPTY=0, PIP_FULL, PIP_PRIMARY, PIP_READY, PIP_HOLDING
} PipEnum;

typedef enum VoxType {
	VOX_NONE=-1, VOX_ACCOMPLISHED=0, VOX_FAIL, VOX_NO_FACTORY, VOX_CONSTRUCTION,
	VOX_UNIT_READY, VOX_NEW_CONSTRUCT, VOX_DEPLOY, VOX_DEAD_GDI, VOX_DEAD_NOD,
	VOX_DEAD_CIV, VOX_NO_CASH, VOX_CONTROL_EXIT, VOX_REINFORCEMENTS, VOX_CANCELED,
	VOX_BUILDING, VOX_LOW_POWER, VOX_NO_POWER, VOX_NEED_MO_MONEY, VOX_BASE_UNDER_ATTACK,
	VOX_INCOMING_MISSILE, VOX_ENEMY_PLANES, VOX_INCOMING_NUKE, VOX_UNABLE_TO_BUILD,
	VOX_PRIMARY_SELECTED, VOX_NOD_CAPTURED, VOX_GDI_CAPTURED, VOX_ION_CHARGING,
	VOX_ION_READY, VOX_NUKE_AVAILABLE, VOX_NUKE_LAUNCHED, VOX_UNIT_LOST,
	VOX_STRUCTURE_LOST, VOX_NEED_HARVESTER, VOX_SELECT_TARGET, VOX_AIRSTRIKE_READY,
	VOX_NOT_READY, VOX_TRANSPORT_SIGHTED, VOX_TRANSPORT_LOADED, VOX_PREPARE,
	VOX_NEED_MO_CAPACITY, VOX_SUSPENDED, VOX_REPAIRING, VOX_ENEMY_STRUCTURE,
	VOX_GDI_STRUCTURE, VOX_NOD_STRUCTURE, VOX_ENEMY_UNIT, VOX_COUNT, VOX_FIRST=0
} VoxType;

typedef enum VocType {
	VOC_NONE=-1, VOC_SCOLD=72
} VocType;

/* `FUNCTION.H:240-245`. */
typedef struct TLucentType {
	unsigned char SourceColor;
	unsigned char DestColor;
	unsigned char Fading;
	unsigned char reserved;
} TLucentType;

typedef int CELL;
typedef int COORDINATE;

class HouseClass;

extern bool Debug_Map;
extern bool ScenarioInit;
extern bool RunningAsDLL;
extern int SidebarRedraws;
extern int WindowList[9][9];
extern TheaterType LastTheater;
extern int TacticalCoord;
extern char const * const SpecialWeaponFile[SPC_COUNT];
extern HouseClass *PlayerPtr;
extern int PowWidth;
extern GameType GameToPlay;
extern int PlaybackGame;
extern void const * Font6Ptr;
extern int FontXSpacing;
extern bool IsTheaterShape;
struct TheaterDataType {
	char const * Name;
	char const * Dir;
	char const * Suffix;
};
extern TheaterDataType const Theaters[THEATER_COUNT];
void const * Hires_Retrieve(char const * name);
void * Set_Font(void const * font);
int Get_Resolution_Factor(void);
int Get_Build_Frame_Height(void const * shapefile);
char const * Fading_Table_Name(char const * base, TheaterType theater);
void Fancy_Text_Print(int text, int x, int y, unsigned fore, unsigned back, int flags);
char const * Text_String(int text);
int String_Pixel_Width(char const * text);
#ifndef MAX
#define MAX(a,b) (((a)>(b))?(a):(b))
#endif
class FileClass {
};
class MixFileClass {
	public:
		static void const * Retrieve(char const * name);
};
class CCFileClass {
	public:
		CCFileClass(char const * name);
		bool Write(void const * buf, int len);
		bool Read(void * buf, int len);
};
typedef int StructType;
class BuildingTypeClass {
	public:
		BuildingTypeClass(void) : IsWall(false) {}
		static BuildingTypeClass & As_Reference(StructType type);
		bool IsWall;
};
extern int const SpecialWeaponHelp[SPC_COUNT];
#define TXT_SONAR_PULSE 100
#define TXT_NUCLEAR_BOMB 101
#define TXT_CHRONOSHIFT 102
#define TXT_PARA_BOMB 103
#define TXT_PARA_INFANTRY 104
#define TXT_SPY_MISSION 105
#define TXT_INVUL 106
#define TXT_GPS_SATELLITE 107

struct SessionStub {
	int Type;
	int Play;
};
extern SessionStub Session;

void Speak(VoxType vox);
void Sound_Effect(VocType voc);
void Set_Default_Mouse(MouseType mouse, bool hide);
void Unselect_All(void);
CELL Coord_Cell(int coord);
bool Is_Zoomed(void);
bool Spy_Next_House(void);
bool Spying_On_House(void);
bool Is_Player_Names(void);
void Player_Names(int on);
void Zoom_Mode(CELL cell);
void BStart(BenchType bench);
void BEnd(BenchType bench);
void _makepath(char * fullname, char const * drive, char const * dir, char const * name, char const * ext);

class Straw {
	public:
		int Get(void * buf, int len);
};

class Pipe {
	public:
		void Put(void const * buf, int len);
};

class NoInitClass {
};

/* `STAGE.H:59-79`, body verbatim (Timer narrowed to a plain int counter). */
class StageClass {
	public:
		StageClass(void) : Stage(0), Timer(0), Rate(0) {}
		StageClass(NoInitClass const & x) : Timer(0), Rate(0) { (void)x; }

		int Fetch_Stage(void) const { return(Stage); }
		int Fetch_Rate(void) const { return(Rate); }
		void Set_Stage(int stage) { Stage = stage; }
		void Set_Rate(int rate) { Timer = rate; Rate = rate; }
		bool About_To_Change(void) const { return(Timer == 0 && Rate != 0); }
		bool Graphic_Logic(void) {
			if (About_To_Change()) {
				Stage++;
				Timer = Rate;
				return(true);
			}
			return(false);
		}

		int Stage;
		int Timer;
		int Rate;
};

struct RemapControlType {
	int Color;
};

/* Recorder counters for the gadget chain (stub.cpp definitions). */
extern int Stub_Gadget_Zap_Count;
extern int Stub_Gadget_Flag_Redraw_Count;
extern int Stub_Control_Action_Count;
extern int Stub_Shape_Draw_Count;
extern cnc_ulong Stub_Shape_Last_Data;

/* `GADGET.H:96-110`'s base, narrowed to the closure. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS    = 0x0001,
			LEFTHELD     = 0x0002,
			LEFTRELEASE  = 0x0004,
			LEFTUP       = 0x0008,
			RIGHTPRESS   = 0x0010,
			RIGHTHELD    = 0x0020,
			RIGHTRELEASE = 0x0040,
			RIGHTUP      = 0x0080,
			KEYBOARD     = 0x0100
		} FlagEnum;

		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		GadgetClass(NoInitClass const & x);
		virtual int Draw_Me(int forced=false);
		virtual void Zap(void);
		virtual void Flag_To_Redraw(void);
		static RemapControlType * Get_Color_Scheme(void);

		int X;
		int Y;
		int Width;
		int Height;
		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
};

/* `GADGET.CPP:101-117`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = flags;
	IsToRepaint = false;
	IsSticky = sticky;
	IsDisabled = false;

	if (IsSticky) {
		Flags |= 0x0001 | 0x0004;
	}
}

/* `LINK.H:47-48`/`GADGET.H` NoInit chain, narrowed to zeroed fields. */
inline GadgetClass::GadgetClass(NoInitClass const & x)
{
	(void)x;
	X = Y = Width = Height = 0;
	Flags = 0;
	IsToRepaint = IsSticky = IsDisabled = 0;
}

/* `GADGET.CPP:423-430`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

inline void GadgetClass::Zap(void)
{
	IsToRepaint = false;
	Stub_Gadget_Zap_Count++;
}

inline void GadgetClass::Flag_To_Redraw(void)
{
	Stub_Gadget_Flag_Redraw_Count++;
}

/* `CONTROL.H:55`'s base, narrowed to the closure. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=0x0001|0x0004, int sticky=false);
		ControlClass(NoInitClass const & x);
		virtual int Draw_Me(int forced=false);
		virtual int Action(unsigned flags, KeyNumType & key);

		unsigned ID;
};

/* `CONTROL.CPP:70-74`; `Peer` is null and omitted, as in shapebtnstub.h. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) : GadgetClass(x, y, w, h, flags, sticky)
{
	ID = id;
}

inline ControlClass::ControlClass(NoInitClass const & x) : GadgetClass(x)
{
	ID = 0;
}

/* `CONTROL.CPP:217-223` with a null `Peer`, body verbatim otherwise. */
inline int ControlClass::Draw_Me(int forced)
{
	return(GadgetClass::Draw_Me(forced));
}

inline int ControlClass::Action(unsigned flags, KeyNumType & key)
{
	(void)flags;
	(void)key;
	Stub_Control_Action_Count++;
	return(1);
}

/* `TOGGLE.H:46`'s base, narrowed to the closure. */
class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		void Turn_On(void);
		void Turn_Off(void);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

/* `TOGGLE.CPP:62-67`, body verbatim. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, 0x0001|0x0004, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
}

/* `TOGGLE.CPP:86-91` / `:108-113`, bodies verbatim. */
inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	Flag_To_Redraw();
}

inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	Flag_To_Redraw();
}

/* `SHAPEBTN.H`'s button, narrowed: painting itself is cnc_shapebtn's unit;
** here Set_Shape stores the pointer and Draw_Me records the call. The
** sidebar's own arithmetic (positions, IDs, toggle state it drives) is
** the module under test and stays in sidebar.cpp. */
class ShapeButtonClass : public ToggleClass {
	public:
		ShapeButtonClass(void);
		ShapeButtonClass(unsigned id, int x, int y);

		void Set_Shape(void const * data);
		virtual int Draw_Me(int forced=false);
		void Enable(void);
		void Disable(void);

		void const * ShapeData;
		unsigned ReflectButtonState;
};

inline ShapeButtonClass::ShapeButtonClass(void) :
	ToggleClass(0, 0, 0, 0, 0),
	ShapeData(0),
	ReflectButtonState(0)
{
}

inline ShapeButtonClass::ShapeButtonClass(unsigned id, int x, int y) :
	ToggleClass(id, x, y, 0, 0),
	ShapeData(0),
	ReflectButtonState(0)
{
}

inline void ShapeButtonClass::Set_Shape(void const * data)
{
	ShapeData = data;
}

inline int ShapeButtonClass::Draw_Me(int forced)
{
	Stub_Shape_Draw_Count++;
	Stub_Shape_Last_Data = (cnc_ulong)ShapeData;
	return(ToggleClass::Draw_Me(forced));
}

inline void ShapeButtonClass::Enable(void)
{
	IsDisabled = false;
}

inline void ShapeButtonClass::Disable(void)
{
	IsDisabled = true;
}

class BuildingClass {
};

class TechnoClass {
	public:
		TechnoClass(void) : Type(RTTI_NONE) {}
		RTTIType What_Am_I(void) const { return(Type); }
		bool Is_Techno(void) const { return(true); }
		BuildingClass * Who_Can_Build_Me(bool a, bool b);

		RTTIType Type;
};

class FactoryClass {
	public:
		FactoryClass(void) : Changed(false), Blocked(false), Completed(false), Building(false), ObjectRTTI(-1), SpecialItem(false), AbandonCount(0), Stage(0) {}
		bool Has_Changed(void) const { return(Changed); }
		bool Is_Blocked(void) const { return(Blocked); }
		bool Has_Completed(void) const { return(Completed); }
		bool Is_Building(void) const { return(Building); }
		int Completion(void) const { return(Stage); }
		TechnoClass * Get_Object(void);
		bool Get_Special_Item(void) const { return(SpecialItem); }
		void Abandon(void);

		bool Changed;
		bool Blocked;
		bool Completed;
		bool Building;
		int ObjectRTTI;
		bool SpecialItem;
		int AbandonCount;
		int Stage;
		TechnoClass Obj;
};

class FactoryListClass {
	public:
		FactoryClass * Raw_Ptr(int id);
};

extern FactoryListClass Factories;

class ObjectTypeClass {
	public:
		ObjectTypeClass(void) : CameoData(0), Cost(100) {}
		void const * Get_Cameo_Data(void) const { return(CameoData); }
		char const * Full_Name(void) const { return("StubType"); }
		int Cost_Of(void) const { return(Cost); }

		void const * CameoData;
		int Cost;
		static void const * PipShapes;
};

class TechnoTypeClass : public ObjectTypeClass {
	public:
		TechnoTypeClass(void) : Remap(0) {}
		void * Who_Can_Build_Me(bool a, bool b, HousesType house) const;

		int Remap;
};

TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);

class SuperWeaponStubClass {
	public:
		SuperWeaponStubClass(void) : Present(false), Ready(false), Stage(0), ImpatientCount(0) {}
		bool Is_Present(void) const { return(Present); }
		bool Is_Ready(void) const { return(Ready); }
		int Anim_Stage(void) const { return(Stage); }
		void Impatient_Click(void) { ImpatientCount++; }

		bool Present;
		bool Ready;
		int Stage;
		int ImpatientCount;
};

struct HouseTypeStub {
	HousesType House;
};

class HouseClass {
	public:
		HouseClass(void) : Class(0), ActLike(0), BScan(false), CostBias(1), InfantryFactory(-1), UnitFactory(-1), BuildingFactory(-1), AircraftFactory(-1) {}
		static HouseClass * As_Pointer(HousesType house);
		void * Remap_Table(bool a, int remap);
		FactoryClass * Fetch_Factory(RTTIType type);
		bool Is_Hack_Prevented(RTTIType type, int id);
		void Manual_Place(BuildingClass * builder, BuildingClass * pending);

		HouseTypeStub * Class;
		SuperWeaponStubClass SuperWeapon[SPC_COUNT];
		SuperWeaponStubClass IonCannon;
		SuperWeaponStubClass NukeStrike;
		SuperWeaponStubClass AirStrike;
		int InfantryFactory;
		int UnitFactory;
		int BuildingFactory;
		int AircraftFactory;
		int ActLike;
		bool BScan;
		int CostBias;
};

class EventClass {
	public:
		enum EventEnum {
			PLACE=10, PRODUCE=11, SUSPEND=12, ABANDON=13, SPECIAL_PLACE=14
		};
		EventClass(void) : Type(0), ID(0), Param(0) {}
		EventClass(int type, int id, int param) : Type(type), ID(id), Param(param) {}

		int Type;
		int ID;
		int Param;
};

class EventListClass {
	public:
		EventListClass(void) : Count(0) {}
		void Add(EventClass const & ev);

		int Count;
		EventClass Last;
};

extern EventListClass OutList;

/* `WIN32LIB/GBUFFER.H`'s display surface, narrowed to Lock/Unlock. */
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void) : Width(320), Height(200) {}
		bool Lock(void);
		void Unlock(void);
		int Get_Width(void) const { return(Width); }
		int Get_Height(void) const { return(Height); }
		void Draw_Line(int x1, int y1, int x2, int y2, int color);
		int Width;
		int Height;
};

extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `FUNCTION.H:697-704` narrowed to recorders (stub.cpp). */
class PaletteClass {
	public:
		PaletteClass(void) { memset(data, 0, sizeof(data)); }
		unsigned char & operator[](int i) { return(data[i]); }
		unsigned char const & operator[](int i) const { return(data[i]); }

		unsigned char data[768];
};

extern PaletteClass OriginalPalette;
extern PaletteClass GamePalette;

void * Build_Translucent_Table(PaletteClass const & palette, TLucentType const * control, int count, void * buffer);
void * Conquer_Build_Fading_Table(PaletteClass const & palette, void * dest, int color, int frac);

class MFCD {
	public:
		static void const * Retrieve(char const * name);
};

/* `FUNCTION.H:547`'s draw surface, narrowed to a recorder in stub.cpp
** (rotation parameter kept for signature fidelity, recorded as unused). */
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata=0, void const * ghostdata=0, DirType rotation=DIR_N);

/* `POWER.H:40`'s base, narrowed to the closure the sidebar reaches:
** the virtuals it overrides, the GScreen button/redraw/view/help surface
** (`GSCREEN.H:62-68`, `DISPLAY.H:152-156`), the mode controls, and the
** player/radar state. Bodies are recorders in stub.cpp. */
class PowerClass {
	public:
		PowerClass(void);
		PowerClass(NoInitClass const & x);
		virtual void One_Time(void);
		virtual void Init_Clear(void);
		virtual void Init_IO(void);
		virtual void Init_Theater(TheaterType theater);
		virtual void Draw_It(bool complete=false);
		virtual void AI(KeyNumType & input, int x, int y);
		virtual void Refresh_Cells(CELL cell, short const * list);

		virtual void Flag_To_Redraw(bool complete=false);
		virtual void Add_A_Button(GadgetClass & gadget);
		virtual void Remove_A_Button(GadgetClass & gadget);
		virtual void Set_View_Dimensions(int x, int y, int width=-1, int height=-1);
		virtual void Help_Text(int text, int x=-1, int y=-1, int color=0, bool try_you=false);
		virtual void Help_Text(char const * text, int x=-1, int y=-1, int color=0, bool try_you=false);
		virtual void Help_Text(char const * text, int x, int y, int color, bool try_you, int cost);

		void Repair_Mode_Control(int control);
		void Sell_Mode_Control(int control);
		bool Is_Zoomable(void);

		bool IsRadarActive;
		bool IsRepairMode;
		bool IsSellMode;
};

/* Recorder controls/getters for the differential harness (stub.cpp). */
void Stub_Set_Seen_Size(int w, int h);
void Stub_Set_Resolution_Factor(int v);
void Stub_Set_PowWidth(int v);
void Stub_Set_GameToPlay(int v);
void Stub_Set_PlaybackGame(int v);
void Stub_Set_Building_IsWall(int v);
void Stub_Reset_Recorders(void);
void Stub_Set_Tech_Present(int present);
void Stub_Set_Tech_Can_Build(int can);
void Stub_Set_Tech_Remap(int remap);
void Stub_Set_Tech_Cost(int cost);
void Stub_Set_Tech_Cameo(void const * cameo);
void Stub_Set_Factory_Present(int present);
void Stub_Set_Hack_Prevented(int prevented);
void Stub_Set_Builder_Present(int present);
void Stub_Set_Lock_Result(int result);
void Stub_Set_Is_Zoomable(int v);
void Stub_Set_Zoom_Flags(int zoomed, int spy_next, int spying, int player_names);
int Stub_Speak_Count(void);
int Stub_Speak_Last(void);
int Stub_Sound_Count(void);
int Stub_Sound_Last(void);
int Stub_Event_Count(void);
int Stub_Event_Last_Type(void);
int Stub_Event_Last_ID(void);
int Stub_Event_Last_Param(void);
int Stub_Manual_Place_Count(void);
int Stub_Power_One_Time_Count(void);
int Stub_Power_Init_Clear_Count(void);
int Stub_Power_Init_IO_Count(void);
int Stub_Power_Init_Theater_Count(void);
int Stub_Power_Init_Theater_Last(void);
int Stub_Power_Draw_It_Count(void);
int Stub_Power_Draw_It_Last(void);
int Stub_Power_AI_Count(void);
int Stub_Power_Refresh_Count(void);
int Stub_Flag_Redraw_Count(void);
int Stub_Flag_Redraw_Last(void);
int Stub_Add_Button_Count(void);
cnc_ulong Stub_Add_Button_Last(void);
int Stub_Remove_Button_Count(void);
cnc_ulong Stub_Remove_Button_Last(void);
int Stub_View_Dims_Count(void);
int Stub_View_Dims_Last_X(void);
int Stub_View_Dims_Last_Y(void);
int Stub_View_Dims_Last_W(void);
int Stub_View_Dims_Last_H(void);
int Stub_Help_Text_Count(void);
int Stub_Help_Text_Last_Text(void);
int Stub_Help_Text_Last_X(void);
int Stub_Help_Text_Last_Y(void);
int Stub_Help_Text_Last_Color(void);
int Stub_Help_Text_Last_Try(void);
int Stub_Help_Text_Last_Str_Sum(void);
int Stub_Help_Text_Last_Str_Len(void);
int Stub_Repair_Mode_Count(void);
int Stub_Repair_Mode_Last(void);
int Stub_Sell_Mode_Count(void);
int Stub_Sell_Mode_Last(void);
int Stub_Set_Default_Mouse_Count(void);
int Stub_Set_Default_Mouse_Last(void);
int Stub_Set_Default_Mouse_Last_Hide(void);
int Stub_Unselect_All_Count(void);
int Stub_Coord_Cell_Count(void);
int Stub_Coord_Cell_Last(void);
int Stub_Player_Names_Count(void);
int Stub_Player_Names_Last(void);
int Stub_Zoom_Mode_Count(void);
int Stub_Zoom_Mode_Last(void);
int Stub_BStart_Count(void);
int Stub_BEnd_Count(void);
int Stub_Bench_Last(void);
int Stub_Draw_Count(void);
cnc_ulong Stub_Draw_Last_Shape(void);
int Stub_Draw_Last_Num(void);
int Stub_Draw_Last_X(void);
int Stub_Draw_Last_Y(void);
int Stub_Draw_Last_Window(void);
int Stub_Draw_Last_Flags(void);
int Stub_Draw_Last_Has_Remap(void);
int Stub_Draw_Last_Has_Trans(void);
int Stub_MFCD_Count(void);
int Stub_MFCD_Last_Len(void);
int Stub_MFCD_Last_Checksum(void);
int Stub_Translucent_Count(void);
int Stub_Translucent_Last_Count(void);
int Stub_Translucent_Last_Dest_Nonnull(void);
int Stub_Translucent_Last_Cycle_Sum(void);
int Stub_Fading_Count(void);
int Stub_Fading_Last_Color(void);
int Stub_Fading_Last_Frac(void);
int Stub_Lock_Count(void);
int Stub_Unlock_Count(void);
int Stub_Override_Mouse_Count(void);
int Stub_Override_Mouse_Last(void);
int Stub_Override_Mouse_Last_Hide(void);
int Stub_Set_Cost_Count(void);
int Stub_Set_Cost_Last(void);
int Stub_Set_Cursor_Count(void);
int Stub_Set_Cursor_Last(void);

#endif
