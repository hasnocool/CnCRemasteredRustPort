#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for TIBERIANDAWN/MAPEDIT.CPP + included MAPEDSEL.CPP
// (cnc_mapedit_td): the reached slice of the map-editor machinery --
// MouseClass/MapClass state, the scripted object/techno/house/cell
// tables, popup-control gadgets, the AI base node list, and
// recorder stubs for the placement/dialog/team methods owned by
// the sibling mapedplc/mapeddlg/mapedtm units. The unit body sits
// under #ifdef SCENARIO_EDITOR, which the shipped build never
// defines (measured 0 own live lines with --defines shipped); this
// stub defines it (the cnc_mcimovie precedent) so the shipped body
// translates. mapedittdstub.cpp is translated with the unit;
// lib.rs mirrors the record accessors.
#ifndef MAPEDITTDSTUB_H
#define MAPEDITTDSTUB_H

#define SCENARIO_EDITOR 1

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>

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
typedef int DirType;
typedef cnc_long TARGET;

#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define NUM_EDIT_CLASSES 8
#define MAX_EDIT_OBJECTS 64
#define MAX_MAIN_MENU_NUM 8
#define MAX_MAIN_MENU_LEN 20
#define MAX_AI_MENU_NUM 6
#define MAX_AI_MENU_LEN 20
#define WAYPT_HOME 26
#define WAYPT_REINF 27
#define WAYPT_COUNT 28
#define MAX_PLAYERS 6
#define MOUSE_NORMAL 0
#define MOUSE_CAN_MOVE 1
#define MOVE_OK 0
#define MARK_UP 1
#define MARK_DOWN 2
#define MARK_CHANGE 3
#define TXT_NONE 0
#define TXT_YES 200
#define TXT_NO 201
#define TBLACK 0
#define BLACK 0
#define TPF_CENTER 0x0001
#define TPF_RIGHT 0x0002
#define TPF_6PT_GRAD 0x0004
#define TPF_USE_GRAD_PAL 0x0008
#define TPF_NOSHADOW 0x0010
#define TPF_DROPSHADOW 0x0020
#define TPF_FULLSHADOW 0x0040

#define KN_NONE 0
#define KN_ESC 0x1B
#define KN_RETURN 0x0D
#define KN_LMOUSE 0x0201
#define KN_RMOUSE 0x0202
#define KN_BUTTON 0x8000
#define KN_ALT_BIT 0x1000
#define KN_CTRL_BIT 0x2000
#define KN_SHIFT_BIT 0x4000
#define KN_RLSE_BIT 0x0800
#define KA_a 0x10
#define KA_1 0x02
#define KN_A 0x10
#define KN_B 0x11
#define KN_C 0x12
#define KN_D 0x13
#define KN_E 0x14
#define KN_F 0x15
#define KN_G 0x16
#define KN_H 0x17
#define KN_I 0x18
#define KN_J 0x19
#define KN_K 0x1A
#define KN_L 0x1B
#define KN_M 0x1C
#define KN_N 0x1D
#define KN_O 0x1E
#define KN_P 0x1F
#define KN_Q 0x20
#define KN_R 0x21
#define KN_S 0x22
#define KN_T 0x23
#define KN_U 0x24
#define KN_V 0x25
#define KN_W 0x26
#define KN_X 0x27
#define KN_Y 0x28
#define KN_Z 0x29
#define KN_1 0x02
#define KN_2 0x03
#define KN_3 0x04
#define KN_4 0x05
#define KN_SPACE 0x39
#define KN_TAB 0x0F
#define KN_F2 0x3C
#define KN_F6 0x40
#define KN_LEFT 0x4B
#define KN_RIGHT 0x4D
#define KN_UP 0x48
#define KN_DOWN 0x50
#define KN_HOME 0x47
#define KN_PGUP 0x49
#define KN_PGDN 0x51
#define KN_INSERT 0x52
#define KN_DELETE 0x53
inline int KN_To_KA(int kn) { return kn; }
inline int KN_To_Facing(int kn) { return kn; }
inline int Lepton_To_Pixel(int lepton) { return ((lepton * ICON_PIXEL_W) + (ICON_LEPTON_W / 2) - ((lepton < 0) ? (ICON_LEPTON_W - 1) : 0)) / ICON_LEPTON_W; }
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	unsigned r = base * fixed + 0x80;
	if (r & 0xFF000000u) r = 0xFFFFFFu;
	return r >> 8;
}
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
inline COORDINATE Cell_Coord(CELL cell)
{
	return XY_Coord((LEPTON)((Cell_X(cell) << 8) + (CELL_LEPTON_W / 2)),
		(LEPTON)((Cell_Y(cell) << 8) + (CELL_LEPTON_H / 2)));
}
inline COORDINATE Coord_Whole(COORDINATE coord) { return coord & 0xFF00FF00L; }

enum {
	POPUP_GDI_W = 100, POPUP_GDI_H = 18, POPUP_GDI_X = 20, POPUP_GDI_Y = 320,
	POPUP_NOD_W = 100, POPUP_NOD_H = 18, POPUP_NOD_X = 20, POPUP_NOD_Y = 338,
	POPUP_NEUTRAL_W = 100, POPUP_NEUTRAL_H = 18, POPUP_NEUTRAL_X = 20, POPUP_NEUTRAL_Y = 356,
	POPUP_MULTI1_W = 50, POPUP_MULTI1_H = 18, POPUP_MULTI1_X = 20, POPUP_MULTI1_Y = 320,
	POPUP_MULTI2_W = 50, POPUP_MULTI2_H = 18, POPUP_MULTI2_X = 70, POPUP_MULTI2_Y = 320,
	POPUP_MULTI3_W = 50, POPUP_MULTI3_H = 18, POPUP_MULTI3_X = 20, POPUP_MULTI3_Y = 330,
	POPUP_MULTI4_W = 50, POPUP_MULTI4_H = 18, POPUP_MULTI4_X = 70, POPUP_MULTI4_Y = 338,
	POPUP_MISSION_W = 160, POPUP_MISSION_H = 80, POPUP_MISSION_X = 140, POPUP_MISSION_Y = 300,
	POPUP_FACEBOX_W = 60, POPUP_FACEBOX_H = 60, POPUP_FACEBOX_X = 320, POPUP_FACEBOX_Y = 320,
	POPUP_HEALTH_W = 100, POPUP_HEALTH_H = 20, POPUP_HEALTH_X = 400, POPUP_HEALTH_Y = 340,
	POPUP_BASE_W = 100, POPUP_BASE_H = 16, POPUP_BASE_X = 500, POPUP_BASE_Y = 0,
	POPUP_GDI = 500, POPUP_NOD, POPUP_NEUTRAL, POPUP_HOUSE_JP,
	POPUP_MULTI1, POPUP_MULTI2, POPUP_MULTI3, POPUP_MULTI4, POPUP_MULTI5, POPUP_MULTI6,
	POPUP_MISSIONLIST, POPUP_HEALTHGAUGE, POPUP_FACINGDIAL, POPUP_BASEPERCENT, MAP_AREA,
	BUTTON_FLAG = 0x8000
};

typedef int HousesType;
enum {
	HOUSE_NONE = -1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST = HOUSE_GOOD
};

typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1, SCEN_PLAYER_GDI, SCEN_PLAYER_NOD, SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER, SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;
extern ScenarioPlayerType ScenPlayer;

typedef enum ScenarioVarType : char {
	SCEN_VAR_NONE = -1, SCEN_VAR_A, SCEN_VAR_B, SCEN_VAR_C, SCEN_VAR_D,
	SCEN_VAR_COUNT, SCEN_VAR_LOSE, SCEN_VAR_FIRST = 0
} ScenarioVarType;

typedef enum MissionType : char {
	MISSION_NONE = -1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_RETREAT,
	MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE,
	MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH,
	MISSION_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_HARMLESS, MISSION_COUNT, MISSION_FIRST = 0
} MissionType;

enum {
	RTTI_NONE_STUB = -1,
	RTTI_UNIT = 10, RTTI_UNITTYPE = 11,
	RTTI_INFANTRY = 20, RTTI_INFANTRYTYPE = 21,
	RTTI_VESSEL = 30, RTTI_VESSELTYPE = 31,
	RTTI_AIRCRAFT = 40, RTTI_AIRCRAFTTYPE = 41,
	RTTI_BUILDING = 50, RTTI_BUILDINGTYPE = 51,
	RTTI_TERRAIN = 60, RTTI_TERRAINTYPE = 61,
	RTTI_TEMPLATETYPE = 70, RTTI_OVERLAYTYPE = 71,
	RTTI_SMUDGETYPE = 72
};

class UnitClass;
class HouseClass {
	public:
		int Idx;
		CELL FlagHome;
		HouseClass(void) : Idx(0), FlagHome(-1) {}
		static HouseClass *As_Pointer(int house);
		void Flag_Attach(CELL cell, bool attach);
		void Flag_Attach(UnitClass *unit, bool attach);
		void Flag_Remove(cnc_long target, bool all);
};
extern HouseClass *PlayerPtr;

class TriggerClass {
	public:
		int Idx;
		TriggerClass(void) : Idx(0) {}
};
extern TriggerClass *CellTriggers[64];

class ObjectTypeClass {
	public:
		int Idx;
		int RTTI;
		char IniName[32];
		int Name;
		bool IsTurretEquipped;
		int OwnableMask;
		ObjectTypeClass(void) : Idx(0), RTTI(0), Name(0), IsTurretEquipped(false), OwnableMask(0) { IniName[0] = '\0'; }
		int What_Am_I(void) const { return RTTI; }
		unsigned short Get_Ownable(void) const { return (unsigned short)OwnableMask; }
		int Full_Name(void) const { return Name; }
};
class TechnoTypeClass : public ObjectTypeClass {
	public:
		int MaxStrength;
		TechnoTypeClass(void) : MaxStrength(0) {}
};

class FacingClass {
	public:
		int Value;
		FacingClass(void) : Value(0) {}
		int Get(void) const { return Value; }
		void Set(int v) { Value = v; }
		operator int(void) const { return Value; }
};

class ObjectClass {
	public:
		int Idx;
		bool IsTechnoFlag;
		bool IsInfantryFlag;
		int RTTI;
		COORDINATE Coord;
		int Strength;
		int Mission;
		int HealthRatio;
		HousesType OwnerHouse;
		TechnoTypeClass *TypePtr;
		TriggerClass *Trigger;
		ObjectClass(void)
			: Idx(0), IsTechnoFlag(false), IsInfantryFlag(false), RTTI(0), Coord(0),
			  Strength(0), Mission(0), HealthRatio(0), OwnerHouse(HOUSE_NONE), TypePtr(0), Trigger(0) {}
		static void *operator new(size_t size);
		static void operator delete(void *ptr);
		void Select(void);
		void Unselect(void);
		bool Is_Techno(void) const { return IsTechnoFlag; }
		bool Is_Infantry(void) const { return IsInfantryFlag; }
		int What_Am_I(void) const { return RTTI; }
		TechnoTypeClass &Class_Of(void);
		HousesType Owner(void) const { return OwnerHouse; }
		int Get_Mission(void) const { return Mission; }
		int Health_Ratio(void) const { return HealthRatio; }
		int Full_Name(void) const { return Idx; }
		cnc_long As_Target(void);
		int Mark(int mark);
		int Can_Enter_Cell(CELL cell);
		void Move(int facing);
};

class TechnoClass : public ObjectClass {
	public:
		FacingClass PrimaryFacing;
		HouseClass *House;
		bool IsOwnedByPlayer;
		TechnoClass(void) : House(0), IsOwnedByPlayer(false) {}
		void Set_Mission(int mission);
};

class BuildingClass : public TechnoClass {
	public:
		bool IsAllowedToSell;
		bool IsToRebuild;
		BuildingClass(void) : IsAllowedToSell(false), IsToRebuild(false) {}
};

class InfantryClass : public TechnoClass {
	public:
		void Clear_Occupy_Bit(COORDINATE coord);
		void Set_Occupy_Bit(COORDINATE coord);
};

class UnitClass : public TechnoClass {
	public:
		FacingClass SecondaryFacing;
};

class CellClass {
	public:
		int IsWaypoint;
		int IsTrigger;
		int TType;
		int TIcon;
		int Overlay;
		int OverlayData;
		int Smudge;
		TriggerClass *Trigger;
		ObjectClass *Occupier;
		CellClass(void) : IsWaypoint(0), IsTrigger(0), TType(0), TIcon(0), Overlay(0), OverlayData(0), Smudge(0), Trigger(0), Occupier(0) {}
};
extern CellClass CellTable[64];

class BaseNodeClass {
	public:
		BuildingClass *Building;
		COORDINATE Coord;
		BaseNodeClass(void) : Building(0), Coord(0) {}
};

class BaseNodeList {
	public:
		BaseNodeClass Items[4];
		int Count_;
		BaseNodeList(void) : Count_(0) {}
		int Count(void) { return Count_; }
		void Delete(BaseNodeClass &node);
};

class BaseClass {
	public:
		BaseNodeList Nodes;
		bool Is_Node(BuildingClass *building);
		BaseNodeClass *Get_Node(BuildingClass *building);
};
extern BaseClass Base;

class SelectedObjectsType {
	public:
		ObjectClass *Items[16];
		int Count_;
		SelectedObjectsType(void) : Count_(0) {}
		int Count(void) const { return Count_; }
		ObjectClass *&operator[](int index) { return Items[index]; }
		void Clear(void) { Count_ = 0; }
		void Add(ObjectClass *obj) { if (Count_ < 16) Items[Count_++] = obj; }
};
extern SelectedObjectsType CurrentObject;

class RemapControlType {
	public:
		int Idx;
		RemapControlType(void) : Idx(0) {}
};
extern RemapControlType *CC_GREEN;
extern RemapControlType *CC_TAN;

class GadgetClass {
	public:
		enum GadgetFlags {
			LEFTPRESS = 1,
			LEFTRELEASE = 2
		};
		int Id;
		int OnOff;
		int SelectedIndex;
		int Value;
		int Direction;
		GadgetClass(void) : Id(0), OnOff(0), SelectedIndex(0), Value(0), Direction(0) {}
		void Turn_On(void);
		void Turn_Off(void);
		void Set_Selected_Index(int index);
		void Set_Value(int value);
		int Get_Value(void);
		void Set_Direction(int dir);
		int Get_Direction(void);
};

class ControlClass : public GadgetClass {
	public:
		ControlClass(int id, int x, int y, int w, int h, int flags, bool enabled);
};

class TextButtonClass : public GadgetClass {
	public:
		TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h);
};

class ListClass : public GadgetClass {
	public:
		char const *Items[16];
		int Count_;
		ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(char const *item);
		int Current_Index(void);
};

class GaugeClass : public GadgetClass {
	public:
		GaugeClass(int id, int x, int y, int w, int h);
		void Set_Maximum(int maximum);
};

class TriColorGaugeClass : public GadgetClass {
	public:
		TriColorGaugeClass(int id, int x, int y, int w, int h);
		void Use_Thumb(bool use);
		void Set_Maximum(int maximum);
		void Set_Red_Limit(int limit);
		void Set_Yellow_Limit(int limit);
};

class Dial8Class : public GadgetClass {
	public:
		Dial8Class(int id, int x, int y, int w, int h, DirType dir);
};

class TextLabelClass : public GadgetClass {
	public:
		TextLabelClass(char *text, int x, int y, RemapControlType *fore, int flags);
		TextLabelClass(char const *text, int x, int y, RemapControlType *fore, int flags);
};

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass HiddenPage;

class GraphicViewPortClass {
	public:
		void Fill_Rect(int x1, int y1, int x2, int y2, int color);
};
extern GraphicViewPortClass *LogicPage;

class KeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
		KeyboardClass(void) : MouseQX(0), MouseQY(0) {}
		static bool Down(int key);
};
extern KeyboardClass *_Kbd;
typedef KeyboardClass Keyboard;

class TickCountClass {
	public:
		cnc_long Time(void);
};
extern TickCountClass TickCount;

class TeamTypeClass {
	public:
		int Idx;
		TeamTypeClass(void) : Idx(0) {}
};

class MapClass {
	public:
		CellClass &operator[](CELL cell);
		ObjectClass *Next_Object(ObjectClass *obj);
};

extern MapClass Map;

class MouseClass : public MapClass {
	public:
		COORDINATE TacticalCoord;
		CELL ZoneCell;
		int TacPixelX;
		int TacPixelY;
		LEPTON TacLeptonWidth;
		LEPTON TacLeptonHeight;
		ObjectTypeClass const *PendingObject;
		HousesType PendingHouse;
		CELL CurrentCell;
		CELL Waypoint[WAYPT_COUNT];
		cnc_long TotalValue;
		int CarryOverMoney;
		static GadgetClass *Buttons;
		MouseClass(void)
			: TacticalCoord(0), ZoneCell(0), TacPixelX(0), TacPixelY(0),
			  TacLeptonWidth(0), TacLeptonHeight(0), PendingObject(0),
			  PendingHouse(HOUSE_NONE), CurrentCell(0), TotalValue(0), CarryOverMoney(0)
		{
			for (int i = 0; i < WAYPT_COUNT; i++) Waypoint[i] = -1;
		}
		void One_Time(void);
		void Init_IO(void);
		void AI(KeyNumType &input, int x, int y);
		void Draw_It(bool forced);
		void Read_INI(char *buffer);
		void Write_INI(char *buffer);
		bool Scroll_Map(DirType facing, int &distance, bool really);
		void Render(void);
		void Unselect_All(void);
		void Set_Tactical_Position(COORDINATE coord);
		void Set_Cursor_Pos(CELL cell);
};

class MissionClass {
	public:
		static char const *Mission_Name(MissionType mission);
};

class MapEditClass : public MouseClass {
	public:
		ScenarioVarType ScenVar;
		ObjectTypeClass const *Objects[MAX_EDIT_OBJECTS];
		int ObjCount;
		int LastChoice;
		HousesType LastHouse;
		ObjectClass *GrabbedObject;
		CELL GrabOffset;
		cnc_ulong LastClickTime;
		int NumType[NUM_EDIT_CLASSES];
		int TypeOffset[NUM_EDIT_CLASSES];
		TriggerClass *CurTrigger;
		TeamTypeClass *CurTeam;
		int Changed;
		int LMouseDown;
		int BaseBuilding;
		int BasePercent;
		TextButtonClass *GDIButton;
		TextButtonClass *NODButton;
		TextButtonClass *NeutralButton;
		TextButtonClass *Multi1Button;
		TextButtonClass *Multi2Button;
		TextButtonClass *Multi3Button;
		TextButtonClass *Multi4Button;
		ListClass *MissionList;
		TriColorGaugeClass *HealthGauge;
		Dial8Class *FacingDial;
		ControlClass *MapArea;
		TextLabelClass *HealthText;
		GaugeClass *BaseGauge;
		TextLabelClass *BaseLabel;
		MapEditClass(void);
		void One_Time(void);
		void Init_IO(void);
		void AI(KeyNumType &input, int x, int y);
		void Draw_It(bool forced);
		bool Scroll_Map(DirType facing, int &distance, bool really);
		void Read_INI(char *buffer);
		void Write_INI(char *buffer);
		void Detach(ObjectClass *object);
		void Clear_List(void);
		bool Add_To_List(ObjectTypeClass const *object);
		void Main_Menu(void);
		void AI_Menu(void);
		bool Mouse_Moved(void);
		bool Verify_House(HousesType house, ObjectTypeClass const *objtype);
		HousesType Cycle_House(HousesType curhouse, ObjectTypeClass const *objtype);
		void Fatal(int txt);
		int Select_Object(void);
		void Select_Next(void);
		void Popup_Controls(void);
		void Grab_Object(void);
		int Move_Grabbed_Object(void);
		bool Change_House(HousesType newhouse);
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
		int New_Scenario(void);
		int Load_Scenario(void);
		int Save_Scenario(void);
		int Size_Map(int x, int y, int w, int h);
		int Scenario_Dialog(void);
		void Handle_Triggers(void);
		int Select_Trigger(void);
		int Edit_Trigger(void);
		int Import_Triggers(void);
		int Import_Teams(void);
		void Handle_Teams(char const *caption);
		int Select_Team(char const *caption);
		int Edit_Team(void);
		int Team_Members(HousesType house);
		void Draw_Member(TechnoTypeClass const *ptr, int index, int quant, HousesType house, int pic_x, int pic_y);
		void Build_Mission_List(int missioncount, void *missions, char (*missionbuf)[20], ListClass *list);
		static char HealthBuf[20];
		static MissionType MapEditMissions[];
};

extern int ScenarioInit;
extern int Frame;
extern int UnknownKey;
extern bool Debug_Map;
extern bool Debug_Flag;
extern bool Debug_Passable;
extern bool RunningAsDLL;
extern char ScenarioName[64];
extern int MapCellX;
extern int MapCellY;
extern int MapCellWidth;
extern int MapCellHeight;

CELL Click_Cell_Calc(int x, int y);
ObjectClass *Cell_Object(CELL cell, int x, int y);
COORDINATE Pixel_To_Coord(int x, int y);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
bool Is_Spot_Free(COORDINATE coord);
COORDINATE Closest_Free_Spot(COORDINATE coord);
void Set_Default_Mouse(int shape);
void Override_Mouse_Shape(int shape);
void Flag_To_Redraw(bool redraw);
void Flag_Cell(CELL cell);
void Add_A_Button(GadgetClass &gadget);
void Remove_A_Button(GadgetClass &gadget);
int Do_Menu(char const **menus, bool hidden);
void Go_Editor(int value);
void Prog_End(void);
void Start_Scenario(char const *name);
int WWGetPrivateProfileInt(char const *section, char const *key, int def, char *buffer);
int WWWritePrivateProfileInt(char const *section, char const *key, int value, char *buffer);
char const *Text_String(int text);
cnc_long As_Target(CELL cell);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags);
void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags, cnc_long quant);
void const *Hires_Retrieve(char const *filename);

class CCMessageBoxClass {
	public:
		int Process(char const *message, int yes, int no);
};
CCMessageBoxClass &CCMessageBox(void);

struct MapeditTdStubRecord {
	int MouseOneTimeCalls;
	int MouseInitIOCalls;
	int MouseAICalls;
	int LastMouseAIInput;
	int MouseDrawItCalls;
	int MouseReadINICalls;
	int MouseWriteINICalls;
	int MouseScrollMapCalls;
	int RenderCalls;
	int UnselectAllCalls;
	int SetTacticalCalls;
	long long LastTacticalCoord;
	int SetCursorPosCalls;
	int LastCursorPosCell;
	int ControlCtorCalls;
	int TextButtonCtorCalls;
	int ListCtorCalls;
	int GaugeCtorCalls;
	int TriColorCtorCalls;
	int DialCtorCalls;
	int TextLabelCtorCalls;
	int GaugeSetValueCalls;
	int LastGaugeValue;
	int GaugeSetMaximumCalls;
	int LastGaugeMaximum;
	int ThumbCalls;
	int RedLimitCalls;
	int YellowLimitCalls;
	int AddItemCalls;
	long long LastAddItemHash;
	int ListIndexOverride;
	int AddButtonCalls;
	int RemoveButtonCalls;
	int AddSeq[32];
	int AddSeqLen;
	int RemoveSeq[32];
	int RemoveSeqLen;
	int DoMenuCalls;
	int DoMenuSeq[16];
	int DoMenuSeqLen;
	int DoMenuPos;
	long long LastDoMenuHash;
	int MessageBoxCalls;
	int MessageBoxResult;
	long long LastMessageHash;
	int GoEditorCalls;
	int LastGoEditorValue;
	int ProgEndCalls;
	int StartScenarioCalls;
	char LastStartScenarioName[64];
	int WWGetProfileCalls;
	int WWGetProfileResult;
	long long LastWWGetSectionHash;
	long long LastWWGetKeyHash;
	int WWWriteProfileCalls;
	int LastWWWriteValue;
	int SetHouseButtonsCalls;
	int LastHouseButtonsHouse;
	int LastHouseButtonsBase;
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
	int LastSizeMapX;
	int LastSizeMapY;
	int LastSizeMapW;
	int LastSizeMapH;
	int StubScenarioDialogCalls;
	int ScenarioDialogResult;
	int StubHandleTriggersCalls;
	int StubSelectTriggerCalls;
	int SelectTriggerResult;
	int StubEditTriggerCalls;
	int EditTriggerResult;
	int StubImportTriggersCalls;
	int ImportTriggersResult;
	int StubImportTeamsCalls;
	int ImportTeamsResult;
	int StubHandleTeamsCalls;
	int StubSelectTeamCalls;
	int SelectTeamResult;
	int StubEditTeamCalls;
	int EditTeamResult;
	int StubTeamMembersCalls;
	int TeamMembersResult;
	int LastTeamMembersHouse;
	int StubDrawMemberCalls;
	int StubBuildMissionListCalls;
	int SelectCalls;
	int LastSelectedIdx;
	int UnselectCalls;
	int LastUnselectedIdx;
	int MarkCalls;
	int LastMark;
	int LastMarkIdx;
	int CanEnterCalls;
	int LastCanEnterCell;
	int CanEnterResult;
	int MoveCalls;
	int LastMoveFacing;
	int LastMoveIdx;
	int ObjectDeleteCalls;
	int LastDeletedIdx;
	int OccupyCalls;
	long long LastOccupyCoord;
	int SpotFreeCalls;
	int SpotFreeResult;
	int ClosestCalls;
	long long ClosestResult;
	int ClickCellCalcCalls;
	int ClickCellResult;
	int CellObjectCalls;
	int CellObjectResult;
	long long PixelCoordResult;
	int DefaultMouseCalls;
	int LastDefaultMouse;
	int OverrideMouseCalls;
	int LastOverrideMouse;
	int FlagRedrawCalls;
	int FlagCellCalls;
	int LastFlagCell;
	int HidClearCalls;
	int FillRectCalls;
	int LastFillX1;
	int LastFillY1;
	int LastFillX2;
	int LastFillY2;
	int LastFillColor;
	int FancyCalls;
	long long LastFancyTextHash;
	int LastFancyX;
	int LastFancyY;
	int LastFancyBack;
	int LastFancyFlags;
	long long LastFancyQuant;
	int HideMouseCalls;
	int ShowMouseCalls;
	int CallBackCalls;
	int HouseAsPointerCalls;
	int LastHouseArg;
	int FlagAttachCalls;
	int LastFlagAttachCell;
	int FlagAttachUnit;
	int FlagRemoveCalls;
	int KeyboardDownCalls;
	int KeyboardDownResult;
	int TextStringCalls;
	int LastTextStringId;
	int MissionNameCalls;
	int HouseCount;
	long long TickValue;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapeditTdStubRecord *CNC_MAPEDIT_TD_Record_Get(void);
void CNC_MAPEDIT_TD_Record_Reset(void);
void CNC_MAPEDIT_TD_Object_Set(int idx, int field, long long value);
void CNC_MAPEDIT_TD_Object_Name_Set(int idx, char const *name);
void CNC_MAPEDIT_TD_Type_Set(int idx, int field, long long value);
void CNC_MAPEDIT_TD_TypeName_Set(int idx, char const *name);
void CNC_MAPEDIT_TD_Cell_Set(int cell, int field, long long value);
void CNC_MAPEDIT_TD_CellTrigger_Set(int cell, int tidx);
void CNC_MAPEDIT_TD_Trigger_Set(int idx, int attaches);
void CNC_MAPEDIT_TD_House_Set(int idx, int field, long long value);
void CNC_MAPEDIT_TD_HouseCount_Set(int value);
void CNC_MAPEDIT_TD_BaseNode_Set(int pos, int pooled_idx, long long coord);
void CNC_MAPEDIT_TD_Mouse_Set(int x, int y);
void CNC_MAPEDIT_TD_Tick_Set(long long value);
void CNC_MAPEDIT_TD_Frame_Set(int value);
void CNC_MAPEDIT_TD_UnknownKey_Set(int value);
void CNC_MAPEDIT_TD_Debug_Set(int which, int value);
void CNC_MAPEDIT_TD_ScenPlayer_Set(int value);
void CNC_MAPEDIT_TD_ScenarioInit_Set(int value);
void CNC_MAPEDIT_TD_DoMenu_Set(int pos, int result);
void CNC_MAPEDIT_TD_MessageBox_Set(int result);
void CNC_MAPEDIT_TD_WWGetProfile_Set(int result);
void CNC_MAPEDIT_TD_KeyboardDown_Set(int result);
void CNC_MAPEDIT_TD_ClickCell_Set(int value);
void CNC_MAPEDIT_TD_CellObject_Set(int value);
void CNC_MAPEDIT_TD_PixelCoord_Set(long long value);
void CNC_MAPEDIT_TD_SpotFree_Set(int result);
void CNC_MAPEDIT_TD_ClosestSpot_Set(long long value);
void CNC_MAPEDIT_TD_CanEnter_Set(int result);
void CNC_MAPEDIT_TD_ListIndex_Set(int value);
void CNC_MAPEDIT_TD_MapCell_Set(int x, int y, int w, int h);
void CNC_MAPEDIT_TD_ScenarioName_Set(char const *name);
void CNC_MAPEDIT_TD_Result_Set(int which, int result);
void CNC_MAPEDIT_TD_CurrentObject_Set(int idx, int count);
ObjectClass *CNC_MAPEDIT_TD_Pooled_Ptr(int idx);
ObjectTypeClass *CNC_MAPEDIT_TD_Type_Ptr(int idx);
HouseClass *CNC_MAPEDIT_TD_House_Ptr(int idx);
#ifdef __cplusplus
}
#endif

#endif
