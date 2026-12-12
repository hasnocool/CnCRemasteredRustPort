#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/MAPEDIT.CPP (cnc_mapedit): the
// reached slice of the map-editor placement model -- the
// MapEditClass placement state (Objects/ObjCount/NumType/
// TypeOffset, PendingObject*, BaseBuilding), scripted
// ObjectTypeClass tables fed by Prep_For_Add, pooled created
// objects with scripted Unlimbo/Mark/Can_Enter_Cell, the cell
// grid with occupiers, the AI base node list, scripted dialog
// controls (ControlClass/TextButtonClass/ListClass) with a
// scripted input queue, and the drawing/mouse recorders. The
// unit body sits under #ifdef SCENARIO_EDITOR, which the shipped
// build never defines; this stub defines it (the cnc_mapedsel
// precedent) so the shipped body translates. mapeditstub.cpp
// is translated with the unit; lib.rs mirrors the record
// accessors.
#ifndef MAPEDITSTUB_H
#define MAPEDITSTUB_H

#define SCENARIO_EDITOR 1

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <ctype.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef cnc_long COORDINATE;
typedef signed short LEPTON;
typedef int CELL;
typedef int KeyNumType;
typedef int TemplateType;
typedef int TARGET;

#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define NUM_EDIT_CLASSES 9
#define MAX_EDIT_OBJECTS 64
#define MAP_CELL_W 64
#define REFRESH_EOL (-1)
#define MOVE_OK 0
#define MOVE_BLOCKED 1
#define MARK_UP 1
#define MARK_DOWN 2
#define MOUSE_NORMAL 0
#define MOUSE_CAN_MOVE 1
#define OVERLAY_NONE 0
#define SMUDGE_NONE 0
#define BLACK 0
#define TBLACK 0

#define KN_BUTTON 0x1000
#define KN_RETURN 0x0101
#define KN_ESC 0x0102
#define KN_LEFT 0x0103
#define KN_RIGHT 0x0104
#define KN_PGUP 0x0105
#define KN_PGDN 0x0106
#define KN_HOME 0x0107
#define KN_NONE 0
#define KN_LMOUSE 0x2000
#define KN_RMOUSE 0x2001
#define KN_ALT_BIT 0x4000
#define KN_SHIFT_BIT 0x8000
#define KN_CTRL_BIT 0x10000
#define KN_F2 0x0108
#define KN_DELETE 0x0109
#define KN_INSERT 0x010A
#define KN_F6 0x010B
#define KN_A 0x41
#define KN_H 0x48
#define KN_R 0x52
#define KN_PERIOD 0x2E
#define KN_B 0x42
#define KN_C 0x43
#define KN_D 0x44
#define KN_E 0x45
#define KN_F 0x46
#define KN_G 0x47
#define KN_I 0x49
#define KN_J 0x4A
#define KN_K 0x4B
#define KN_L 0x4C
#define KN_M 0x4D
#define KN_N 0x4E
#define KN_O 0x4F
#define KN_P 0x50
#define KN_Q 0x51
#define KN_S 0x53
#define KN_T 0x54
#define KN_U 0x55
#define KN_V 0x56
#define KN_W 0x57
#define KN_X 0x58
#define KN_Y 0x59
#define KN_Z 0x5A
#define KN_UP 0x0110
#define KN_DOWN 0x0111
#define KN_TAB 0x0112
#define KN_SPACE 0x20
#define MAX_PLAYERS 8
#define WAYPT_HOME 0
#define WAYPT_REINF 1
#define WAYPT_COUNT 10
#define GAME_NORMAL 0
#define TXT_YES 910
#define TXT_NO 911
#define TXT_CANCEL 912
#define TXT_OK 913
#define TXT_SELLABLE 914
#define TXT_REBUILD 915
#define POPUP_HOUSELIST 509
#define POPUP_SELLABLE 510
#define POPUP_REBUILDABLE 511
#define POPUP_MISSIONLIST 512
#define POPUP_HEALTHGAUGE 513
#define POPUP_FACINGDIAL 514
#define POPUP_BASEPERCENT 515
#define MAP_AREA 516
#define POPUP_HOUSE_X 10
#define POPUP_HOUSE_Y 100
#define POPUP_HOUSE_W 60
#define POPUP_HOUSE_H 90
#define POPUP_MISSION_W 80
#define POPUP_MISSION_H 40
#define POPUP_MISSION_X 70
#define POPUP_MISSION_Y 150
#define POPUP_FACEBOX_W 30
#define POPUP_FACEBOX_H 30
#define POPUP_FACEBOX_X 160
#define POPUP_FACEBOX_Y 160
#define POPUP_HEALTH_W 50
#define POPUP_HEALTH_H 10
#define POPUP_HEALTH_X 200
#define POPUP_HEALTH_Y 170
#define POPUP_BASE_W 50
#define POPUP_BASE_H 8
#define POPUP_BASE_X 250
#define POPUP_BASE_Y 0
#define MAX_MAIN_MENU_NUM 8
#define MAX_AI_MENU_NUM 6
#define MARK_CHANGE 3
typedef int DirType;
typedef enum MissionType : char {
	MISSION_NONE = -1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_QMOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE,
	MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH,
	MISSION_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_HARMLESS, MISSION_COUNT, MISSION_FIRST = 0
} MissionType;
typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1, PCOLOR_GOLD, PCOLOR_LTBLUE, PCOLOR_RED, PCOLOR_GREEN,
	PCOLOR_ORANGE, PCOLOR_BLUE, PCOLOR_GREY, PCOLOR_BROWN, PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE, PCOLOR_DIALOG_BLUE, PCOLOR_COUNT, PCOLOR_FIRST = 0
} PlayerColorType;
inline int Lepton_To_Pixel(LEPTON lepton) { return ((int)lepton >> 8); }

inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	return (COORDINATE)(((cnc_long)(unsigned short)y << 16) | (unsigned short)x);
}
inline LEPTON Coord_X(COORDINATE coord) { return (LEPTON)(short)(coord & 0xFFFF); }
inline LEPTON Coord_Y(COORDINATE coord) { return (LEPTON)(short)((coord >> 16) & 0xFFFF); }
inline CELL XY_Cell(int x, int y) { return (CELL)((x & 0xFF) | ((y & 0xFF) << 8)); }
inline int Cell_X(CELL cell) { return cell & 0xFF; }
inline int Cell_Y(CELL cell) { return (cell >> 8) & 0xFF; }
inline LEPTON Cell_To_Lepton(int cell_distance)
{
	return (LEPTON)(((cell_distance & 0xFF) << 8));
}
inline int Lepton_To_Cell(LEPTON lepton_distance)
{
	int cell = ((lepton_distance >> 8) & 0xFF);
	if ((lepton_distance & 0xFF) >= (CELL_LEPTON_W / 2)) cell++;
	return cell;
}
inline int Coord_XCell(COORDINATE coord) { return (int)(unsigned char)(Coord_X(coord) >> 8); }
inline int Coord_YCell(COORDINATE coord) { return (int)(unsigned char)(Coord_Y(coord) >> 8); }
inline CELL Coord_Cell(COORDINATE coord)
{
	return XY_Cell(Coord_XCell(coord), Coord_YCell(coord));
}
inline COORDINATE Coord_Whole(COORDINATE coord) { return coord & 0xFF00FF00L; }
inline COORDINATE Cell_Coord(CELL cell)
{
	return XY_Coord((LEPTON)((Cell_X(cell) << 8) + (CELL_LEPTON_W / 2)),
		(LEPTON)((Cell_Y(cell) << 8) + (CELL_LEPTON_W / 2)));
}

typedef enum HousesType : char {
	HOUSE_NONE = -1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST = HOUSE_SPAIN
} HousesType;
inline HousesType &operator++(HousesType &h) { return (h = (HousesType)((int)h + 1)); }
inline HousesType operator++(HousesType &h, int) { HousesType o = h; ++h; return (o); }

typedef enum TextPrintType : unsigned short {
	TPF_CENTER_T = 0x8000, TPF_EFNT = 0x0009, TPF_NOSHADOW = 0x0010,
	TPF_MEDIUM_COLOR = 0x1000, TPF_BRIGHT_COLOR = 0x2000, TPF_RIGHT_T = 0x0040, TPF_FULLSHADOW_T = 0x0020
} TextPrintType;
inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{
	return ((TextPrintType)((unsigned short)a | (unsigned short)b));
}
#define TPF_CENTER ((TextPrintType)TPF_CENTER_T)
#define TPF_RIGHT ((TextPrintType)TPF_RIGHT_T)
#define TPF_FULLSHADOW ((TextPrintType)TPF_FULLSHADOW_T)
#define TPF_EBUTTON ((TextPrintType)(TPF_CENTER_T | 0x0009 | 0x0010))

// Stub-local RTTI ids (distinct values; both sides share this header).
enum {
	RTTI_NONE_STUB = -1,
	RTTI_TEMPLATETYPE = 11, RTTI_OVERLAYTYPE = 21, RTTI_SMUDGETYPE = 31,
	RTTI_TERRAINTYPE = 41, RTTI_UNITTYPE = 51, RTTI_INFANTRYTYPE = 61,
	RTTI_VESSELTYPE = 71, RTTI_BUILDINGTYPE = 81, RTTI_AIRCRAFTTYPE = 91,
	RTTI_BUILDING = 50, RTTI_INFANTRY = 20, RTTI_UNIT = 10, RTTI_TERRAIN = 60
};

#define TXT_PLACE_OBJECT 900
#define TXT_RIGHT 901
#define TXT_LEFT 902
#define WINDOW_EDITOR 0
#define WINDOWX 0
#define WINDOWY 1
#define WINDOWWIDTH 2
#define WINDOWHEIGHT 3
#define BOXSTYLE_DOWN 1

typedef enum AttachType {
	ATTACH_NONE = 0, ATTACH_OBJECT = 1, ATTACH_CELL = 2
} AttachType;

class HouseClass {
	public:
		int Idx;
		HouseClass(void) : Idx(0) {}
		static HouseClass *As_Pointer(int house);
		CELL FlagHome;
		void Flag_Attach(CELL cell, bool attach);
		void Flag_Remove(TARGET target, bool attach);
};
extern HouseClass *PlayerPtr;

class HouseTypeClass {
	public:
		char IniName[24];
		HouseTypeClass(void) { IniName[0] = 0; }
		static HouseTypeClass &As_Reference(HousesType house);
};
extern HouseTypeClass HouseTypeTable[32];

class ObjectClass;
class TechnoClass;
class BuildingClass;
class InfantryClass;
class TriggerClass;

class ObjectTypeClass {
	public:
		int RTTI_;
		short Occupy[16];
		char FullNameBuf[32];
		int Type;
		int Width;
		bool IsTiberium;
		int CreateFail;
		int TemplateIdx;
		ObjectTypeClass(void)
			: RTTI_(0), OwnableMask(0), Type(0), Width(0), IsTiberium(false), CreateFail(0), TemplateIdx(0)
		{
			for (int i = 0; i < 16; i++) Occupy[i] = (short)REFRESH_EOL;
			FullNameBuf[0] = 0;
		}
		int What_Am_I(void) const { return (RTTI_); }
		int OwnableMask;
		int Get_Ownable(void) const { return (OwnableMask); }
		short const *Occupy_List(void) const;
		char const *Full_Name(void) const;
		void Display(int x, int y, int window, HousesType house) const;
		ObjectClass *Create_One_Of(HouseClass *house) const;
		static void Prep_For_Add_Category(int category);
};
// Subtype aliases with identical post-base layout (the unit casts
// ObjectTypeClass* to these and reads Type/Width/IsTiberium).
class TemplateTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(0); }
};
class OverlayTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(1); }
};
class SmudgeTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(2); }
};
class TerrainTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(3); }
};
class UnitTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(4); }
};
class InfantryTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(5); }
};
class VesselTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(6); }
};
class BuildingTypeClass : public ObjectTypeClass {
	public:
		int Level;
		BuildingTypeClass(void) : Level(0) {}
		static void Prep_For_Add(void) { Prep_For_Add_Category(7); }
		static BuildingTypeClass &As_Reference(int type);
};
class AircraftTypeClass : public ObjectTypeClass {
	public:
		static void Prep_For_Add(void) { Prep_For_Add_Category(8); }
};

class TriggerClass {
	public:
		int Idx;
		int Attaches;
		TriggerClass(void) : Idx(0), Attaches(0) {}
		AttachType Attaches_To(void);
		bool Is_Valid(void) const { return (true); }
};
extern TriggerClass TriggerTable[8];
TriggerClass *Find_Or_Make(TriggerClass *trigger);

class TriggerRef {
	public:
		TriggerClass *Ptr;
		TriggerRef(void) : Ptr(0) {}
		bool Is_Valid(void) const { return (Ptr != 0); }
		TriggerRef &operator=(TriggerClass *t) { Ptr = t; return (*this); }
};

class ObjectTypeClass;
class TechnoTypeClass : public ObjectTypeClass {
	public:
		bool IsTurretEquipped;
		int MaxStrength;
		TechnoTypeClass(void) : IsTurretEquipped(false), MaxStrength(0) {}
};

class ObjectClass {
	public:
		int Idx;
		int TemplateIdx;
		bool IsTechnoFlag;
		bool IsInfantryFlag;
		COORDINATE Coord;
		HousesType OwnerHouse;
		TriggerRef Trigger;
		int UnlimboResult;
		TechnoTypeClass *TypePtr;
		int RTTI_;
		int Strength;
		int Mission;
		int HealthRatio;
		cnc_long TargetVal;
		char FullNameBuf[32];
		ObjectClass(void)
			: Idx(0), TemplateIdx(0), IsTechnoFlag(false), IsInfantryFlag(false), Coord(0),
			  OwnerHouse(HOUSE_NONE), Trigger(), UnlimboResult(1), TypePtr(0), RTTI_(0),
			  Strength(0), Mission(0), HealthRatio(0), TargetVal(0) { FullNameBuf[0] = 0; }
		virtual ~ObjectClass(void);
		bool Is_Techno(void) const { return (IsTechnoFlag); }
		HousesType Owner(void) const { return (OwnerHouse); }
		int Mark(int mark);
		int Can_Enter_Cell(CELL cell);
		bool Unlimbo(COORDINATE coord);
		void Select(void);
		void Unselect(void);
		int What_Am_I(void) const { return (RTTI_); }
		void Move(DirType dir);
		TARGET As_Target(void) const { return ((TARGET)TargetVal); }
		TechnoTypeClass &Class_Of(void);
		int Get_Mission(void) const { return (Mission); }
		int Health_Ratio(void) const { return (HealthRatio); }
		bool Is_Infantry(void) const { return (IsInfantryFlag); }
		char const *Full_Name(void) const { return (FullNameBuf); }
};
class FacingClass {
	public:
		int Val;
		FacingClass(void) : Val(0) {}
		operator DirType(void) const { return ((DirType)Val); }
		int Get(void) const { return (Val); }
		void Set(DirType facing) { Val = (int)facing; }
};
class fixed {
	public:
		int Raw;
		fixed(void) : Raw(0) {}
		fixed(int numerator, int denominator) : Raw(denominator ? (int)(((long long)numerator << 16) / denominator) : 0) {}
		operator int(void) const { return (Raw >> 16); }
};
inline fixed operator*(int a, fixed const &b)
{
	fixed r;
	r.Raw = (int)(((long long)a * b.Raw));
	return (r);
}
inline fixed operator*(fixed const &a, int b)
{
	fixed r;
	r.Raw = (int)(((long long)a.Raw * b));
	return (r);
}

class TechnoClass : public ObjectClass {
	public:
		HouseClass *House;
		bool IsOwnedByPlayer;
		FacingClass PrimaryFacing;
		void Set_Mission(int mission) { Mission = mission; }
		TechnoClass(void) : House(0), IsOwnedByPlayer(false), PrimaryFacing() {}
};
class BuildingClass : public TechnoClass {
	public:
		bool IsAllowedToSell;
		bool IsToRebuild;
		BuildingTypeClass *Class;
		BuildingClass(void) : IsAllowedToSell(false), IsToRebuild(false), Class(0) {}
};
class InfantryClass : public TechnoClass {
	public:
		void Set_Occupy_Bit(COORDINATE coord);
		void Clear_Occupy_Bit(COORDINATE coord);
};
class UnitClass : public TechnoClass {
	public:
		FacingClass SecondaryFacing;
		UnitClass(void) : SecondaryFacing() {}
};

class CellClass {
	public:
		TemplateType TType;
		unsigned char TIcon;
		unsigned char Overlay;
		int OverlayData;
		unsigned char Smudge;
		TriggerRef Trigger;
		ObjectClass *Occupier;
		int IsWaypoint;
		CellClass(void)
			: TType(0), TIcon(0), Overlay(0), OverlayData(0), Smudge(0),
			  Trigger(), Occupier(0), IsWaypoint(0) {}
		ObjectClass *Cell_Occupier(void);
		void Recalc_Attributes(void);
		void Wall_Update(void);
		void Concrete_Calc(void);
		static int Spot_Index(COORDINATE coord) { (void)coord; return (0); }
};
extern CellClass CellTable[256];

class BaseNodeClass {
	public:
		int Type;
		CELL Cell;
		BuildingClass *Building;
		BaseNodeClass(void) : Type(0), Cell(0), Building(0) {}
		BaseNodeClass(int type, CELL cell) : Type(type), Cell(cell), Building(0) {}
		bool operator==(BaseNodeClass const &o) const { return (Type == o.Type && Cell == o.Cell && Building == o.Building); }
};

template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ActiveCount(0) {}
		int Add(T const &object)
		{
			if (ActiveCount >= 64) return (false);
			Items[ActiveCount++] = object;
			return (true);
		}
		void Clear(void) { ActiveCount = 0; }
		void Delete(T const &object) { for (int i = 0; i < ActiveCount; i++) if (Items[i] == object) { for (int k = i; k + 1 < ActiveCount; k++) Items[k] = Items[k + 1]; ActiveCount--; break; } }
		int Count(void) const { return (ActiveCount); }
		T &operator[](int index) { return (Items[index]); }
		T const &operator[](int index) const { return (Items[index]); }
	private:
		T Items[64];
		int ActiveCount;
};

class BaseClass {
	public:
		DynamicVectorClass<BaseNodeClass> Nodes;
		HousesType House;
		BaseClass(void) : House(HOUSE_NONE) {}
		bool Is_Built(int index);
		BuildingClass *Get_Building(int index);
		bool Is_Node(BuildingClass *building);
		BaseNodeClass *Get_Node(BuildingClass *building);
};
extern BaseClass Base;

class ScenarioClass {
	public:
		int Percent;
		int Waypoint[WAYPT_COUNT];
		int CarryOverMoney;
		char ScenarioName[64];
		ScenarioClass(void) : Percent(100), CarryOverMoney(0) { for (int i = 0; i < WAYPT_COUNT; i++) Waypoint[i] = -1; ScenarioName[0] = 0; }
};
extern ScenarioClass Scen;

class RemapControlType {
	public:
		int Bright;
		int Shadow;
		RemapControlType(void) : Bright(0), Shadow(0) {}
};
class GadgetClass {
	public:
	public:
		enum { LEFTPRESS = 1, LEFTRELEASE = 2 };
		int Id;
		int OnOff;
		GadgetClass(void) : Id(0), OnOff(0) {}
		static RemapControlType *Get_Color_Scheme(void);
		void Turn_On(void);
		void Turn_Off(void);
		GadgetClass *Extract_Gadget(int id);
		void Flag_List_To_Redraw(void);
};
extern GadgetClass GadgetTable[32];

class ControlClass : public GadgetClass {
	public:
		ControlClass *Next;
		ControlClass(void) : Next(0) {}
		void Add_Tail(ControlClass &control);
		void Draw_All(void);
		KeyNumType Input(void);
		ControlClass(int id, int x, int y, int w, int h, int flags, bool pressed);
		void Flag_List_To_Redraw(void);
};
class TextButtonClass : public ControlClass {
	public:
		TextButtonClass(int id, int text, TextPrintType flags, int x, int y, int w, int h);
		TextButtonClass(int id, char const *text, TextPrintType flags, int x, int y, int w, int h);
		TextButtonClass(int id, int text, TextPrintType flags, int x, int y, int w);
};
class ListClass : public ControlClass {
	public:
		int CurrentIndex;
		int SelectedIndex;
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const *up, void const *down);
		void Add_Item(char const *text);
		int Current_Index(void);
		void Set_Selected_Index(int idx) { SelectedIndex = idx; }
};
class MFCD {
	public:
		static void const *Retrieve(char const *name);
};

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass HidPage;
extern GraphicBufferClass *SeenBuff;

class GraphicPageClass {
	public:
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
		void Draw_Line(int x1, int y1, int x2, int y2, int color);
};
extern GraphicPageClass *LogicPage;

class KeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
		KeyboardClass(void) : MouseQX(0), MouseQY(0) {}
		bool Down(KeyNumType key);
};
extern KeyboardClass *Keyboard;

class WWMessageBox {
	public:
		int Process(char const *text);
		int Process(char const *text, int yes, int no);
		int Process(char const *text, int yes, int no, int cancel);
};

extern int ScenarioInit;
extern int WindowList[4][4];
extern int WinW;
extern int WinH;

void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Draw_Box(int x, int y, int w, int h, int style, bool filled);
void Change_Window(int window);
void Set_Logic_Page(GraphicBufferClass *page);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *scheme,
	int color, TextPrintType flags);
void Flag_To_Redraw(bool redraw);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *scheme,
	int color, TextPrintType flags, cnc_long value);
CELL Click_Cell_Calc(int x, int y);
ObjectClass *Cell_Object(CELL cell, int x, int y);
COORDINATE Pixel_To_Coord(int x, int y);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
bool Is_Spot_Free(COORDINATE coord);
COORDINATE Closest_Free_Spot(COORDINATE coord);
void Set_Default_Mouse(int shape);
void Override_Mouse_Shape(int shape);
void Add_A_Button(GadgetClass &gadget);
void Remove_A_Button(GadgetClass &gadget);
void Flag_Cell(CELL cell);
TARGET As_Target(CELL cell);
char const *Text_String(char const *text);
int Do_Menu(char const **menus, bool state);
bool Main_Loop(void);
void Start_Scenario(char const *name);
void Go_Editor(bool editor);
void Emergency_Exit(int code);
void Mono_Clear_Screen(void);
class CCINIClass {
	public:
		int Get_Int(char const *section, char const *key, int def);
		void Get_String(char const *section, char const *key, char const *def, char *buf, int size);
		void Put_Int(char const *section, char const *key, int value);
		void Put_String(char const *section, char const *key, char const *value);
};
extern RemapControlType ColorRemaps[16];
extern GraphicBufferClass SeenPage;
class PaletteClass {
	public:
		void Set(void);
};
extern PaletteClass GamePalette;
class SessionStubClass {
	public:
		int Type;
		SessionStubClass(void) : Type(GAME_NORMAL) {}
};
extern SessionStubClass Session;
extern bool Debug_Map;
extern bool Debug_Passable;
extern bool Debug_Flag;
class TickCountClass {
	public:
		cnc_ulong operator()(void) const;
		operator cnc_ulong(void) const;
};
extern TickCountClass TickCount;
DirType KN_To_Facing(KeyNumType input);
extern int Frame;
extern int MapCellX;
extern int MapCellY;
extern int MapCellWidth;
extern int MapCellHeight;
void Mono_Printf(char const *fmt, ...);

class GaugeClass : public GadgetClass {
	public:
		int Maximum;
		int Value;
		GaugeClass(void) : Maximum(0), Value(0) {}
		GaugeClass(int id, int x, int y, int w, int h) { (void)id; (void)x; (void)y; (void)w; (void)h; Maximum = 0; Value = 0; }
		void Set_Maximum(int max);
		void Set_Value(int value);
		int Get_Value(void) const { return (Value); }
};
class TriColorGaugeClass : public GaugeClass {
	public:
		TriColorGaugeClass(int id, int x, int y, int w, int h) : GaugeClass(id, x, y, w, h) {}
		void Use_Thumb(bool use) { (void)use; }
		void Set_Red_Limit(int limit) { (void)limit; }
		void Set_Yellow_Limit(int limit) { (void)limit; }
};
class Dial8Class : public GadgetClass {
	public:
		int Direction;
		Dial8Class(void) : Direction(0) {}
		Dial8Class(int id, int x, int y, int w, int h, DirType dir) { (void)id; (void)x; (void)y; (void)w; (void)h; Direction = (int)dir; }
		void Set_Direction(int dir) { Direction = dir; }
		int Get_Direction(void) const { return (Direction); }
};
class TextLabelClass : public GadgetClass {
	public:
		TextLabelClass(char *text, int x, int y, RemapControlType *scheme, TextPrintType flags) { (void)text; (void)x; (void)y; (void)scheme; (void)flags; }
		TextLabelClass(char const *text, int x, int y, RemapControlType *scheme, TextPrintType flags) { (void)text; (void)x; (void)y; (void)scheme; (void)flags; }
};
class EditClass : public ControlClass {
	public:
		enum EditEnum { ALPHANUMERIC = 1, NUMERIC = 2 };
		EditClass(int id, char *text, int maxlen, TextPrintType flags, int x, int y, int w, int h, int mode);
		void Set_Focus(void);
		void Flag_To_Redraw(void);
};
class MissionClass {
	public:
		static char const *Mission_Name(MissionType mission);
};
class TeamTypeClass {
	public:
		int Idx;
		TeamTypeClass(void) : Idx(0) {}
};
class SelectedObjectsType {
	public:
		ObjectClass *Items[16];
		int Count_;
		SelectedObjectsType(void) : Count_(0) {}
		int Count(void) const { return (Count_); }
		ObjectClass *&operator[](int index) { return (Items[index]); }
		void Clear(void) { Count_ = 0; }
		void Add(ObjectClass *obj) { if (Count_ < 16) Items[Count_++] = obj; }
};
extern SelectedObjectsType CurrentObject;

class MouseClass {
	public:
		COORDINATE TacticalCoord;
		CELL ZoneCell;
		short ZoneOffset;
		int TacPixelX;
		int TacPixelY;
		LEPTON TacLeptonWidth;
		LEPTON TacLeptonHeight;
		ObjectClass *PendingObjectPtr;
		ObjectTypeClass const *PendingObject;
		HousesType PendingHouse;
		cnc_long TotalValue;
		MouseClass(void)
			: TacticalCoord(0), ZoneCell(0), ZoneOffset(0), TacPixelX(0),
			  TacPixelY(0), TacLeptonWidth(0), TacLeptonHeight(0),
			  PendingObjectPtr(0), PendingObject(0), PendingHouse(HOUSE_NONE),
			  TotalValue(0), CurrentCell(0) {}
		CellClass &operator[](CELL cell) { return (CellTable[cell & 0xFF]); }
		void Render(void);
		void Set_Cursor_Pos(void);
		void Set_Cursor_Pos(CELL cell);
		void Set_Cursor_Shape(short const *shape);
		cnc_long Overpass(void);
		static GadgetClass *Buttons;
		CELL CurrentCell;
		virtual void One_Time(void);
		virtual void Init_IO(void);
		virtual void AI(KeyNumType &input, int x, int y);
		virtual void Draw_It(bool forced);
		virtual void Read_INI(CCINIClass &ini);
		virtual void Write_INI(CCINIClass &ini);
		virtual bool Scroll_Map(DirType facing, int &distance, bool really);
		void Unselect_All(void);
		void Set_Tactical_Position(COORDINATE coord);
};

class MapClass {
	public:
		CellClass &operator[](CELL cell) { return (CellTable[cell & 0xFF]); }
		ObjectClass *Next_Object(ObjectClass *obj);
		void Flag_To_Redraw(bool redraw);
};
extern MapClass Map;

class MapEditClass;
extern MapEditClass *ActiveEditor;

class MapEditClass : public MouseClass {
	public:
		ObjectTypeClass const *Objects[MAX_EDIT_OBJECTS];
		int ObjCount;
		int LastChoice;
		HousesType LastHouse;
		int NumType[NUM_EDIT_CLASSES];
		int TypeOffset[NUM_EDIT_CLASSES];
		TriggerClass *CurTrigger;
		unsigned int BaseBuilding;
		ListClass *HouseList;
		MapEditClass(void);
		ObjectClass *GrabbedObject;
		CELL GrabOffset;
		cnc_ulong LastClickTime;
		unsigned int Changed;
		unsigned int LMouseDown;
		TeamTypeClass *CurTeam;
		ListClass *MissionList;
		TriColorGaugeClass *HealthGauge;
		Dial8Class *FacingDial;
		ControlClass *MapArea;
		TextLabelClass *HealthText;
		TextButtonClass *Sellable;
		TextButtonClass *Rebuildable;
		GaugeClass *BaseGauge;
		TextLabelClass *BaseLabel;
		static char HealthBuf[20];
		static MissionType MapEditMissions[];
		virtual void One_Time(void);
		virtual void Init_IO(void);
		virtual void AI(KeyNumType &input, int x, int y);
		virtual void Draw_It(bool forced = true);
		virtual bool Scroll_Map(DirType facing, int &distance, bool really = true);
		virtual void Read_INI(CCINIClass &ini);
		virtual void Write_INI(CCINIClass &ini);
		virtual void Detach(ObjectClass *object);
		bool Get_Waypoint_Name(char wayptname[]);
		void Update_Waypoint(int waypt_idx);
		bool Add_To_List(ObjectTypeClass const *object);
		void Main_Menu(void);
		void AI_Menu(void);
		bool Mouse_Moved(void);
		void Fatal(int txt);
		int Select_Object(void);
		void Select_Next(void);
		void Popup_Controls(void);
		void Grab_Object(void);
		int Move_Grabbed_Object(void);
		bool Change_House(HousesType newhouse);
		int New_Scenario(void);
		int Load_Scenario(void);
		int Save_Scenario(void);
		int Size_Map(int x, int y, int w, int h);
		int Scenario_Dialog(void);
		void Handle_Triggers(void);
		int Select_Trigger(void);
		void Handle_Teams(char const *caption);
		int Select_Team(char const *caption);
		int Team_Members(HousesType house);
		int Placement_Dialog(void);
		void Start_Placement(void);
		int Place_Object(void);
		void Cancel_Placement(void);
		void Place_Next(void);
		void Place_Prev(void);
		void Place_Next_Category(void);
		void Place_Prev_Category(void);
		void Place_Home(void);
		void Toggle_House(void);
		void Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id);
		void Start_Trigger_Placement(void);
		void Stop_Trigger_Placement(void);
		void Place_Trigger(void);
		void Start_Base_Building(void);
		void Cancel_Base_Building(void);
		void Build_Base_To(int percent);
		void Clear_List(void);
		bool Verify_House(HousesType house, ObjectTypeClass const *objtype);
		HousesType Cycle_House(HousesType curhouse, ObjectTypeClass const *objtype);
};
struct MapeditStubRecord {
	int PrepForAddCalls[9];
	int TypeCounts[9];
	int ClearListCalls;
	int CreateOneOfCalls;
	int LastCreateHouse;
	int UnlimboCalls;
	int LastUnlimboCoord;
	int UnlimboScenarioInit;
	int MarkCalls;
	int LastMark;
	int LastMarkIdx;
	int CanEnterCalls;
	int LastCanEnterCell;
	int CanEnterResult;
	int CellOccupierCalls;
	int RecalcCalls;
	int WallUpdateCalls;
	int ConcreteCalcCalls;
	int SetOccupyBitCalls;
	long long LastSetOccupyCoord;
	int SpotFreeCalls;
	int SpotFreeResult;
	int ClosestCalls;
	long long ClosestSpot;
	long long PixelCoord;
	int SetCursorPosCalls;
	int SetCursorShapeCalls;
	int LastCursorShapeNull;
	int LastCursorShapeFirst;
	int DefaultMouseCalls;
	int LastDefaultMouse;
	int OverrideMouseCalls;
	int LastOverrideMouse;
	int HidClearCalls;
	int FlagRedrawCalls;
	int LastFlagRedraw;
	int RenderCalls;
	int OverpassCalls;
	int OverpassValue;
	int VerifyHouseCalls;
	int LastVerifyHouse;
	int VerifyHouseResult;
	int CycleHouseCalls;
	int LastCycleHouse;
	int CycleHouseResult;
	int HouseAsPointerCalls;
	int LastHouseArg;
	int HouseNull;
	int InputCalls;
	int InputQueue[32];
	int InputLen;
	int InputPos;
	int AddTailCalls;
	int DrawAllCalls;
	int TurnOnCalls;
	int TurnOffCalls;
	int ListAddItemCalls;
	int ListCurrentIndex;
	int ListCtorCalls;
	int TextButtonCtorCalls;
	int MFCDRetrieveCalls;
	char LastMFCDName[32];
	int DialogBoxCalls;
	int LastDialogX;
	int LastDialogY;
	int LastDialogW;
	int LastDialogH;
	int DrawCaptionCalls;
	int LastCaptionId;
	int DrawBoxCalls;
	int ChangeWindowCalls;
	int SetLogicPageCalls;
	int HideMouseCalls;
	int ShowMouseCalls;
	int CallBackCalls;
	int FancyTextCalls;
	char LastFancyText[64];
	int LastFancyFlags;
	int FillRectCalls;
	int DrawLineCalls;
	int GetColorSchemeCalls;
	int WWMessageBoxCalls;
	char LastMessageBoxText[64];
	int FindOrMakeCalls;
	int FindOrMakeNull;
	int ObjectDeleteCalls;
	int LastDeletedTemplate;
	int DisplayCalls;
	int LastDisplayX;
	int LastDisplayY;
	int LastDisplayWindow;
	int LastDisplayHouse;
	int OccupyListCalls;
	int FullNameCalls;
	int AttachCalls;
	int ClickCellCalcCalls;
	int CellObjectCalls;
	int CellObjectIdx;
	int ClickCell;
	int BaseIsBuiltCalls;
	int BaseGetBuildingCalls;
	int StubPlacementDialogCalls;
	int PlacementDialogResult;
	int StubStartPlacementCalls;
	int StubPlaceObjectCalls;
	int PlaceObjectResult;
	int StubCancelPlacementCalls;
	int StubPlaceNextCalls;
	int StubPlacePrevCalls;
	int StubPlaceNextCategoryCalls;
	int StubPlacePrevCategoryCalls;
	int StubPlaceHomeCalls;
	int StubToggleHouseCalls;
	int StubSetHouseButtonsCalls;
	int LastSetHouseButtonsHouse;
	int StubStartTriggerPlacementCalls;
	int StubStopTriggerPlacementCalls;
	int StubPlaceTriggerCalls;
	int StubStartBaseBuildingCalls;
	int StubCancelBaseBuildingCalls;
	int StubBuildBaseToCalls;
	int LastBuildBasePercent;
	int StubNewScenarioCalls;
	int NewScenarioResult;
	int StubLoadScenarioCalls;
	int LoadScenarioResult;
	int StubSaveScenarioCalls;
	int SaveScenarioResult;
	int StubSizeMapCalls;
	int SizeMapResult;
	int StubScenarioDialogCalls;
	int ScenarioDialogResult;
	int StubHandleTriggersCalls;
	int StubSelectTriggerCalls;
	int SelectTriggerResult;
	int StubHandleTeamsCalls;
	int StubSelectTeamCalls;
	int SelectTeamResult;
	int StubTeamMembersCalls;
	int TeamMembersResult;
	int DoMenuCalls;
	int DoMenuResult;
	int WWMessageBoxResult;
	int StartScenarioCalls;
	int GoEditorCalls;
	int LastGoEditorValue;
	int EmergencyExitCalls;
	int MonoPrintfCalls;
	int MonoClearCalls;
	int FlagCellCalls;
	int TextStringCalls;
	int MainLoopCalls;
	int MainLoopResult;
	int PaletteSetCalls;
	int MouseOneTimeCalls;
	int MouseInitIOCalls;
	int MouseAICalls;
	int MouseDrawItCalls;
	int MouseReadINICalls;
	int MouseWriteINICalls;
	int MouseScrollMapCalls;
	int MouseScrollMapResult;
	int UnselectAllCalls;
	int SetTacticalCalls;
	long long LastTacticalCoord;
	int AddButtonCalls;
	int AddSeq[32];
	int AddSeqLen;
	int RemoveButtonCalls;
	int RemoveSeq[32];
	int RemoveSeqLen;
	int SelectCalls;
	int LastSelectedIdx;
	int NextObjectCalls;
	int NextObjectIdx;
	int DefaultMouseAtTactical;
	int EditCtorCalls;
	int EditSetFocusCalls;
	int ControlFlagRedrawCalls;
	int MapFlagRedrawCalls;
	int GaugeSetValueCalls;
	int LastGaugeValue;
	int MissionNameCalls;
	int DoMenuUnknownKey;
	cnc_ulong TickCountValue;
	int DownResult;
	int UnselectCalls;
	int ClearOccupyCalls;
	long long LastClearOccupyCoord;
	int LastMoveFacing;
	int LastCursorPosCell;
	char LastStartScenarioName[64];
	int LastDrawBoxStyle;
	int LastWindow;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapeditStubRecord *CNC_MAPEDIT_Record_Get(void);
void CNC_MAPEDIT_Record_Reset(void);
void CNC_MAPEDIT_TypeCount_Set(int category, int count);
void CNC_MAPEDIT_Object_Set(int idx, int field, long long value);
void CNC_MAPEDIT_Object_Occupy_Set(int idx, int pos, long long value);
void CNC_MAPEDIT_Object_Name_Set(int idx, char const *name);
void CNC_MAPEDIT_Input_Set(int pos, int key);
void CNC_MAPEDIT_ListIndex_Set(int idx);
void CNC_MAPEDIT_Cell_Set(int cell, int field, long long value);
void CNC_MAPEDIT_Pooled_Set(int idx, int field, long long value);
void CNC_MAPEDIT_BaseNode_Set(int pos, int type, long long cell);
void CNC_MAPEDIT_BaseHouse_Set(int house);
void CNC_MAPEDIT_BaseBuilt_Set(int pos, int built);
void CNC_MAPEDIT_ScenPercent_Set(int percent);
void CNC_MAPEDIT_VerifyHouse_Set(int result);
void CNC_MAPEDIT_CycleHouse_Set(int result);
void CNC_MAPEDIT_HouseNull_Set(int value);
void CNC_MAPEDIT_CanEnter_Set(int result);
void CNC_MAPEDIT_SpotFree_Set(int result);
void CNC_MAPEDIT_ClosestSpot_Set(long long coord);
void CNC_MAPEDIT_PixelCoord_Set(long long coord);
void CNC_MAPEDIT_CellObject_Set(int idx);
void CNC_MAPEDIT_ClickCell_Set(int cell);
void CNC_MAPEDIT_Mouse_Set(int x, int y);
void CNC_MAPEDIT_FindOrMake_Set(int is_null);
void CNC_MAPEDIT_Trigger_Set(int idx, int attaches);
void CNC_MAPEDIT_CurTrigger_Set(int idx);
void CNC_MAPEDIT_DoMenu_Set(int result, int unknown_key);
void CNC_MAPEDIT_MainLoop_Set(int result);
void CNC_MAPEDIT_WWMessageBoxResult_Set(int result);
void CNC_MAPEDIT_PlacementDialogResult_Set(int result);
void CNC_MAPEDIT_PlaceObjectResult_Set(int result);
void CNC_MAPEDIT_NewScenarioResult_Set(int result);
void CNC_MAPEDIT_LoadScenarioResult_Set(int result);
void CNC_MAPEDIT_SaveScenarioResult_Set(int result);
void CNC_MAPEDIT_SizeMapResult_Set(int result);
void CNC_MAPEDIT_ScenarioDialogResult_Set(int result);
void CNC_MAPEDIT_SelectTriggerResult_Set(int result);
void CNC_MAPEDIT_SelectTeamResult_Set(int result);
void CNC_MAPEDIT_TeamMembersResult_Set(int result);
void CNC_MAPEDIT_ScrollMapResult_Set(int result);
void CNC_MAPEDIT_TickCount_Set(int value);
void CNC_MAPEDIT_Down_Set(int value);
void CNC_MAPEDIT_DebugMap_Set(int value);
void CNC_MAPEDIT_SessionType_Set(int value);
void CNC_MAPEDIT_BaseNodeBuilding_Set(int pos, int pooled_idx);
void CNC_MAPEDIT_HouseFlagHome_Set(int house, long long cell);
void CNC_MAPEDIT_PooledName_Set(int idx, char const *name);
void CNC_MAPEDIT_Current_Add(int idx);
void CNC_MAPEDIT_DebugFlag_Set(int value);
void CNC_MAPEDIT_ScenWaypoint_Set(int idx, long long cell);
void CNC_MAPEDIT_NextObject_Set(int idx);
void CNC_MAPEDIT_Overpass_Set(int value);
#ifdef __cplusplus
}
#endif

#endif
