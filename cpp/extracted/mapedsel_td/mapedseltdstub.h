#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Stub closure for TIBERIANDAWN/MAPEDSEL.CPP (cnc_mapedsel_td): the
// reached slice of the map-editor object model -- MouseClass
// selection state, the scripted Object/Techno/Building/Infantry
// table, popup-control gadgets, coordinate helpers with the
// shipped INLINE.H formulas, and the AI-base node list. The unit
// body sits under #ifdef SCENARIO_EDITOR, which the shipped build
// never defines (measured 0 own live lines with --defines shipped);
// this stub defines it (the cnc_mcimovie precedent) so the shipped
// body translates. mapedseltdstub.cpp is translated with the unit;
// lib.rs mirrors the record accessors.
#ifndef MAPEDSELTDSTUB_H
#define MAPEDSELTDSTUB_H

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

#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define NUM_EDIT_MISSIONS 9
#define MOUSE_NORMAL 0
#define MOVE_OK 0
#define MOVE_BLOCKED 1
#define MARK_UP 1
#define MARK_DOWN 2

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

typedef enum HousesType : char {
	HOUSE_NONE = -1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5,
	HOUSE_MULTI6, HOUSE_COUNT, HOUSE_FIRST = HOUSE_GOOD
} HousesType;

typedef enum ScenarioPlayerType : char {
	SCEN_PLAYER_NONE = -1, SCEN_PLAYER_GDI, SCEN_PLAYER_NOD, SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER, SCEN_PLAYER_MPLAYER, SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0
} ScenarioPlayerType;
extern ScenarioPlayerType ScenPlayer;
enum { POPUP_GDI = 500, POPUP_NOD, POPUP_NEUTRAL, POPUP_MULTI1, POPUP_MULTI2, POPUP_MULTI3, POPUP_MULTI4 };

typedef enum MissionType : char {
	MISSION_NONE = -1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_QMOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE,
	MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH,
	MISSION_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_HARMLESS, MISSION_COUNT, MISSION_FIRST = 0
} MissionType;

// Stub-local RTTI ids (distinct values; both sides share this header).
enum {
	RTTI_NONE_STUB = -1,
	RTTI_UNIT = 10,
	RTTI_UNITTYPE = 11,
	RTTI_INFANTRY = 20,
	RTTI_INFANTRYTYPE = 21,
	RTTI_VESSEL = 30,
	RTTI_VESSELTYPE = 31,
	RTTI_AIRCRAFT = 40,
	RTTI_AIRCRAFTTYPE = 41,
	RTTI_BUILDING = 50,
	RTTI_BUILDINGTYPE = 51,
	RTTI_TERRAIN = 60,
	RTTI_TERRAINTYPE = 61
};

class HouseClass {
	public:
		int Idx;
		HouseClass(void) : Idx(0) {}
		static HouseClass *As_Pointer(int house);
};
extern HouseClass *PlayerPtr;

class ObjectTypeClass {
	public:
		int RTTI;
		bool IsTurretEquipped;
		ObjectTypeClass(void) : RTTI(0), IsTurretEquipped(false) {}
		int What_Am_I(void) const { return RTTI; }
};
class TechnoTypeClass : public ObjectTypeClass {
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
		ObjectClass(void)
			: Idx(0), IsTechnoFlag(false), IsInfantryFlag(false), RTTI(0), Coord(0),
			  Strength(0), Mission(0), HealthRatio(0), OwnerHouse(HOUSE_NONE), TypePtr(0) {}
		void Select(void);
		bool Is_Techno(void) const { return IsTechnoFlag; }
		bool Is_Infantry(void) const { return IsInfantryFlag; }
		int What_Am_I(void) const { return RTTI; }
		TechnoTypeClass &Class_Of(void);
		HousesType Owner(void) const { return OwnerHouse; }
		int Get_Mission(void) const { return Mission; }
		int Health_Ratio(void) const { return HealthRatio; }
		int Mark(int mark);
		int Can_Enter_Cell(CELL cell);
};

class TechnoClass : public ObjectClass {
	public:
		int PrimaryFacing;
		HouseClass *House;
		bool IsOwnedByPlayer;
		TechnoClass(void) : PrimaryFacing(0), House(0), IsOwnedByPlayer(false) {}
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

struct BaseNode {
	BuildingClass *Building;
	COORDINATE Coord;
};

class BaseClass {
	public:
		BaseNode Nodes[4];
		int NodeCount;
		BaseClass(void) : NodeCount(0) {}
		bool Is_Node(BuildingClass *building);
		BaseNode *Get_Node(BuildingClass *building);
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

class GadgetClass {
	public:
		int Id;
		int SelectedIndex;
		int Value;
		int Direction;
		int OnOff;
		GadgetClass(void) : Id(0), SelectedIndex(0), Value(0), Direction(0), OnOff(0) {}
		void Set_Selected_Index(int index) { SelectedIndex = index; }
		void Set_Value(int value) { Value = value; }
		void Set_Direction(int dir) { Direction = dir; }
		void Turn_On(void) { OnOff = 1; }
		void Turn_Off(void) { OnOff = 0; }
};

class KeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
		KeyboardClass(void) : MouseQX(0), MouseQY(0) {}
};
extern KeyboardClass *_Kbd;

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass HiddenPage;

class MouseClass {
	public:
		COORDINATE TacticalCoord;
		CELL ZoneCell;
		int TacPixelX;
		int TacPixelY;
		LEPTON TacLeptonWidth;
		LEPTON TacLeptonHeight;
		static GadgetClass *Buttons;
		MouseClass(void)
			: TacticalCoord(0), ZoneCell(0), TacPixelX(0), TacPixelY(0),
			  TacLeptonWidth(0), TacLeptonHeight(0) {}
		void Unselect_All(void);
		void Set_Tactical_Position(COORDINATE coord);
};

class MapEditClass : public MouseClass {
	public:
		ObjectClass *GrabbedObject;
		CELL GrabOffset;
		GadgetClass *GDIButton;
		GadgetClass *NODButton;
		GadgetClass *NeutralButton;
		GadgetClass *Multi1Button;
		GadgetClass *Multi2Button;
		GadgetClass *Multi3Button;
		GadgetClass *Multi4Button;
		GadgetClass *MissionList;
		GadgetClass *HealthGauge;
		GadgetClass *FacingDial;
		GadgetClass *MapArea;
		GadgetClass *HealthText;
		GadgetClass *BaseGauge;
		GadgetClass *BaseLabel;
		MapEditClass(void)
			: GrabbedObject(0), GrabOffset(0), GDIButton(0), NODButton(0), NeutralButton(0), Multi1Button(0), Multi2Button(0), Multi3Button(0), Multi4Button(0), MissionList(0),
			  HealthGauge(0), FacingDial(0), MapArea(0), HealthText(0),
			  BaseGauge(0), BaseLabel(0) {}

		int Select_Object(void);
		void Select_Next(void);
		void Popup_Controls(void);
		void Grab_Object(void);
		int Move_Grabbed_Object(void);
		bool Change_House(HousesType newhouse);
		bool Verify_House(HousesType house, ObjectTypeClass const *objtype);
		void Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id);

		static char HealthBuf[20];
		static MissionType MapEditMissions[];
};

class MapClass {
	public:
		ObjectClass *Next_Object(ObjectClass *obj);
};
extern MapClass Map;

extern int ScenarioInit;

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
void Add_A_Button(GadgetClass &gadget);
void Remove_A_Button(GadgetClass &gadget);

struct MapedselTdStubRecord {
	int SelectCalls;
	int LastSelectedIdx;
	int UnselectCalls;
	int SetTacticalCalls;
	long long LastTacticalCoord;
	int ScenarioInitAtTactical;
	int DefaultMouseCalls;
	int LastDefaultMouse;
	int OverrideMouseCalls;
	int LastOverrideMouse;
	int HidClearCalls;
	int FlagRedrawCalls;
	int LastFlagRedraw;
	int ClickCellCalcCalls;
	int LastClickX;
	int LastClickY;
	int CellObjectCalls;
	int NextObjectCalls;
	int AddButtonCalls;
	int AddSeq[32];
	int AddSeqLen;
	int RemoveButtonCalls;
	int RemoveSeq[32];
	int RemoveSeqLen;
	int MarkCalls;
	int LastMark;
	int LastMarkIdx;
	int CanEnterCalls;
	int LastCanEnterCell;
	int SpotFreeCalls;
	int ClosestCalls;
	int ClearOccupyCalls;
	long long LastClearOccupyCoord;
	int SetOccupyCalls;
	long long LastSetOccupyCoord;
	int PlayerHouseIdx;
	int HouseNullLast;
	int BaseIsNodeCalls;
	int BaseGetNodeCalls;
	int VerifyHouseCalls;
	int LastVerifyHouse;
	int VerifyHouseResult;
	int SetHouseButtonsCalls;
	int LastSetHouseButtonsHouse;
	int LastSetHouseButtonsBase;
	int ScenPlayerVal;
	int ButtonsNull;
	int ClickCell;
	int CellObjectIdx;
	int NextObjectIdx;
	int SpotFreeResult;
	long long ClosestSpot;
	long long PixelCoord;
	int CanEnterResult;
	int HouseNull;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MapedselTdStubRecord *CNC_MAPEDSEL_TD_Record_Get(void);
void CNC_MAPEDSEL_TD_Record_Reset(void);
void CNC_MAPEDSEL_TD_Mouse_Set(int x, int y);
void CNC_MAPEDSEL_TD_ClickCell_Set(int cell);
void CNC_MAPEDSEL_TD_CellObject_Set(int idx);
void CNC_MAPEDSEL_TD_NextObject_Set(int idx);
void CNC_MAPEDSEL_TD_SpotFree_Set(int result);
void CNC_MAPEDSEL_TD_ClosestSpot_Set(long long coord);
void CNC_MAPEDSEL_TD_PixelCoord_Set(long long coord);
void CNC_MAPEDSEL_TD_CanEnter_Set(int result);
void CNC_MAPEDSEL_TD_HouseNull_Set(int value);
void CNC_MAPEDSEL_TD_ScenarioInit_Set(int value);
void CNC_MAPEDSEL_TD_Object_Set(int idx, int field, long long value);
long long CNC_MAPEDSEL_TD_Object_Get(int idx, int field);
void CNC_MAPEDSEL_TD_Current_Add(int idx);
void CNC_MAPEDSEL_TD_Base_Add_Node(int obj_idx, long long cell);
void CNC_MAPEDSEL_TD_VerifyHouse_Set(int result);
void CNC_MAPEDSEL_TD_ScenPlayer_Set(int value);
void CNC_MAPEDSEL_TD_Buttons_Set(int is_null);
#ifdef __cplusplus
}
#endif

#endif
