#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for TIBERIANDAWN/MAPEDPLC.CPP (cnc_mapedplc_td): the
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
// precedent) so the shipped body translates. mapedplctdstub.cpp
// is translated with the unit; lib.rs mirrors the record
// accessors.
#ifndef MAPEDPLCTDSTUB_H
#define MAPEDPLCTDSTUB_H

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
		(LEPTON)((Cell_Y(cell) << 8) + (CELL_LEPTON_W / 2)));
}

typedef enum HousesType : char {
	HOUSE_NONE = -1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST = HOUSE_GOOD
} HousesType;
inline HousesType &operator++(HousesType &h) { return (h = (HousesType)((int)h + 1)); }
inline HousesType operator++(HousesType &h, int) { HousesType o = h; ++h; return (o); }

typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1, SCEN_PLAYER_GDI, SCEN_PLAYER_NOD, SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER, SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;
extern ScenarioPlayerType ScenPlayer;

typedef enum TextPrintType : unsigned short {
	TPF_CENTER_T = 0x8000, TPF_EFNT = 0x0009, TPF_NOSHADOW = 0x0010,
	TPF_6PT_GRAD = 0x0006, TPF_USE_GRAD_PAL = 0x4000,
	TPF_MEDIUM_COLOR = 0x1000, TPF_BRIGHT_COLOR = 0x2000
} TextPrintType;
inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{
	return ((TextPrintType)((unsigned short)a | (unsigned short)b));
}
#define TPF_CENTER ((TextPrintType)TPF_CENTER_T)
#define TPF_EBUTTON ((TextPrintType)(TPF_CENTER_T | 0x0009 | 0x0010))

// Stub-local RTTI ids (distinct values; both sides share this header).
enum {
	RTTI_NONE_STUB = -1,
	RTTI_TEMPLATETYPE = 11, RTTI_OVERLAYTYPE = 21, RTTI_SMUDGETYPE = 31,
	RTTI_TERRAINTYPE = 41, RTTI_UNITTYPE = 51, RTTI_INFANTRYTYPE = 61,
	RTTI_VESSELTYPE = 71, RTTI_BUILDINGTYPE = 81, RTTI_AIRCRAFTTYPE = 91,
	RTTI_BUILDING = 50, RTTI_INFANTRY = 20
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
#define BOXSTYLE_GREEN_DOWN 2
#define TXT_NONE 916
#define TXT_OK 917
#define TXT_CANCEL 918
#define CC_BRIGHT_GREEN 55
#define CC_GREEN_SHADOW 66
#define EVENT_OBJECTFIRST 1000

typedef enum AttachType {
	ATTACH_NONE = 0, ATTACH_OBJECT = 1, ATTACH_CELL = 2
} AttachType;

class HouseClass {
	public:
		int Idx;
		HouseClass(void) : Idx(0) {}
		static HouseClass *As_Pointer(int house);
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
			: RTTI_(0), Type(0), Width(0), IsTiberium(false), CreateFail(0), TemplateIdx(0)
		{
			for (int i = 0; i < 16; i++) Occupy[i] = (short)REFRESH_EOL;
			FullNameBuf[0] = 0;
		}
		int What_Am_I(void) const { return (RTTI_); }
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
		TriggerClass(void) : Idx(0), Attaches(0), Event(0) {}
		int Event;
		AttachType Attaches_To(void);
		static bool Event_Need_Object(int event);
};
extern TriggerClass TriggerTable[8];
TriggerClass *Find_Or_Make(TriggerClass *trigger);

class ObjectClass {
	public:
		int Idx;
		int TemplateIdx;
		bool IsTechnoFlag;
		COORDINATE Coord;
		HousesType OwnerHouse;
		TriggerClass *Trigger;
		int UnlimboResult;
		ObjectClass(void)
			: Idx(0), TemplateIdx(0), IsTechnoFlag(false), Coord(0),
			  OwnerHouse(HOUSE_NONE), Trigger(0), UnlimboResult(1) {}
		virtual ~ObjectClass(void);
		bool Is_Techno(void) const { return (IsTechnoFlag); }
		HousesType Owner(void) const { return (OwnerHouse); }
		int Mark(int mark);
		int Can_Enter_Cell(CELL cell);
		bool Unlimbo(COORDINATE coord);
};
class TechnoClass : public ObjectClass {
	public:
		HouseClass *House;
		TechnoClass(void) : House(0) {}
};
class BuildingClass : public TechnoClass {
};
class InfantryClass : public TechnoClass {
	public:
		void Set_Occupy_Bit(COORDINATE coord);
};

class CellClass {
	public:
		TemplateType TType;
		unsigned char TIcon;
		unsigned char Overlay;
		int OverlayData;
		unsigned char Smudge;
		TriggerClass *Trigger;
		ObjectClass *Occupier;
		int IsTrigger;
		CellClass(void)
			: TType(0), TIcon(0), Overlay(0), OverlayData(0), Smudge(0),
			  Trigger(0), Occupier(0), IsTrigger(0) {}
		ObjectClass *Cell_Occupier(void);
		void Recalc_Attributes(void);
		void Wall_Update(void);
		void Concrete_Calc(void);
		static int Spot_Index(COORDINATE coord) { (void)coord; return (0); }
};
extern CellClass CellTable[256];
extern TriggerClass *CellTriggers[1024];

class BaseNodeClass {
	public:
		int Type;
		COORDINATE Coord;
		BaseNodeClass(void) : Type(0), Coord(0) {}
		BaseNodeClass(int type, COORDINATE coord) : Type(type), Coord(coord) {}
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
};
extern BaseClass Base;

class ScenarioClass {
	public:
		int Percent;
		ScenarioClass(void) : Percent(100) {}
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
		int Id;
		int OnOff;
		GadgetClass(void) : Id(0), OnOff(0) {}
		static RemapControlType *Get_Color_Scheme(void);
		void Turn_On(void);
		void Turn_Off(void);
		GadgetClass *Extract_Gadget(int id);
};
extern GadgetClass GadgetTable[32];

class ControlClass : public GadgetClass {
	public:
		ControlClass *Next;
		ControlClass(void) : Next(0) {}
		void Add_Tail(ControlClass &control);
		void Draw_All(void);
		KeyNumType Input(void);
};
class TextButtonClass : public ControlClass {
	public:
		TextButtonClass(int id, int text, TextPrintType flags, int x, int y, int w, int h);
		TextButtonClass(int id, char const *text, TextPrintType flags, int x, int y, int w, int h);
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
extern GraphicBufferClass HiddenPage;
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
};
extern KeyboardClass *_Kbd;

extern RemapControlType *CC_GREEN;
class AllSurfacesType {
	public:
		bool SurfacesRestored;
		AllSurfacesType(void) : SurfacesRestored(false) {}
};
extern AllSurfacesType AllSurfaces;

class CCMessageBox {
	public:
		int Process(char const *text);
};

class WWMessageBox {
	public:
		int Process(char const *text);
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
CELL Click_Cell_Calc(int x, int y);
ObjectClass *Cell_Object(CELL cell, int x, int y);
COORDINATE Pixel_To_Coord(int x, int y);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);
bool Is_Spot_Free(COORDINATE coord);
COORDINATE Closest_Free_Spot(COORDINATE coord);
void Set_Default_Mouse(int shape);
void Override_Mouse_Shape(int shape);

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
			  TotalValue(0) {}
		CellClass &operator[](CELL cell) { return (CellTable[cell & 0xFF]); }
		void Render(void);
		void Set_Cursor_Pos(void);
		void Set_Cursor_Shape(short const *shape);
		cnc_long Overpass(void);
};

class MapClass {
	public:
		CellClass &operator[](CELL cell) { return (CellTable[cell & 0xFF]); }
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
		int BasePercent;
		ListClass *HouseList;
		MapEditClass(void)
			: ObjCount(0), LastChoice(0), LastHouse(HOUSE_GOOD), CurTrigger(0), BasePercent(0),
			  BaseBuilding(0), HouseList(0)
		{
			for (int i = 0; i < MAX_EDIT_OBJECTS; i++) Objects[i] = 0;
			for (int i = 0; i < NUM_EDIT_CLASSES; i++) NumType[i] = TypeOffset[i] = 0;
			ActiveEditor = this;
		}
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
struct MapedplcTdStubRecord {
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
	int LastDrawBoxStyle;
	int LastWindow;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapedplcTdStubRecord *CNC_MAPEDPLC_TD_Record_Get(void);
void CNC_MAPEDPLC_TD_Record_Reset(void);
void CNC_MAPEDPLC_TD_TypeCount_Set(int category, int count);
void CNC_MAPEDPLC_TD_Object_Set(int idx, int field, long long value);
void CNC_MAPEDPLC_TD_Object_Occupy_Set(int idx, int pos, long long value);
void CNC_MAPEDPLC_TD_Object_Name_Set(int idx, char const *name);
void CNC_MAPEDPLC_TD_Input_Set(int pos, int key);
void CNC_MAPEDPLC_TD_ListIndex_Set(int idx);
void CNC_MAPEDPLC_TD_Cell_Set(int cell, int field, long long value);
void CNC_MAPEDPLC_TD_Pooled_Set(int idx, int field, long long value);
void CNC_MAPEDPLC_TD_BaseNode_Set(int pos, int type, long long cell);
void CNC_MAPEDPLC_TD_BaseHouse_Set(int house);
void CNC_MAPEDPLC_TD_BaseBuilt_Set(int pos, int built);
void CNC_MAPEDPLC_TD_ScenPercent_Set(int percent);
void CNC_MAPEDPLC_TD_VerifyHouse_Set(int result);
void CNC_MAPEDPLC_TD_CycleHouse_Set(int result);
void CNC_MAPEDPLC_TD_HouseNull_Set(int value);
void CNC_MAPEDPLC_TD_CanEnter_Set(int result);
void CNC_MAPEDPLC_TD_SpotFree_Set(int result);
void CNC_MAPEDPLC_TD_ClosestSpot_Set(long long coord);
void CNC_MAPEDPLC_TD_PixelCoord_Set(long long coord);
void CNC_MAPEDPLC_TD_CellObject_Set(int idx);
void CNC_MAPEDPLC_TD_ClickCell_Set(int cell);
void CNC_MAPEDPLC_TD_Mouse_Set(int x, int y);
void CNC_MAPEDPLC_TD_FindOrMake_Set(int is_null);
void CNC_MAPEDPLC_TD_Trigger_Set(int idx, int attaches);
void CNC_MAPEDPLC_TD_CurTrigger_Set(int idx);
void CNC_MAPEDPLC_TD_ScenPlayer_Set(int value);
void CNC_MAPEDPLC_TD_Gadget_Set(int pos, int id);
void CNC_MAPEDPLC_TD_Overpass_Set(int value);
#ifdef __cplusplus
}
#endif

#endif
