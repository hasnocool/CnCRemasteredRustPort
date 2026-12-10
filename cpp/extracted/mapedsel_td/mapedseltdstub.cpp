// mapedselstub.cpp -- recorder definitions for TIBERIANDAWN/MAPEDSEL.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapedseltdstub.h"
#include <cstring>

static MapedselTdStubRecord record;
static BuildingClass ObjectTable[16];
static TechnoTypeClass TypeTable[16];
static HouseClass HouseTable[16];
static KeyboardClass KeyboardInstance;

HouseClass *PlayerPtr = 0;
BaseClass Base;
SelectedObjectsType CurrentObject;
KeyboardClass *_Kbd = &KeyboardInstance;
GraphicBufferClass HiddenPage;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_GDI;
GadgetClass *MouseClass::Buttons = 0;
static GadgetClass ButtonsInstance;
MapClass Map;
int ScenarioInit = 0;

char MapEditClass::HealthBuf[20] = "";
MissionType MapEditClass::MapEditMissions[] = {
	MISSION_GUARD, MISSION_STICKY, MISSION_HARMLESS, MISSION_HARVEST,
	MISSION_GUARD_AREA, MISSION_RETURN, MISSION_AMBUSH, MISSION_HUNT,
	MISSION_SLEEP,
};

void ObjectClass::Select(void)
{
	record.SelectCalls++;
	record.LastSelectedIdx = Idx;
	CurrentObject.Add(this);
}

TechnoTypeClass &ObjectClass::Class_Of(void) { return *TypePtr; }

int ObjectClass::Mark(int mark)
{
	record.MarkCalls++;
	record.LastMark = mark;
	record.LastMarkIdx = Idx;
	return 0;
}

int ObjectClass::Can_Enter_Cell(CELL cell)
{
	record.CanEnterCalls++;
	record.LastCanEnterCell = cell;
	return record.CanEnterResult;
}

void InfantryClass::Clear_Occupy_Bit(COORDINATE coord)
{
	record.ClearOccupyCalls++;
	record.LastClearOccupyCoord = (long long)coord;
}

void InfantryClass::Set_Occupy_Bit(COORDINATE coord)
{
	record.SetOccupyCalls++;
	record.LastSetOccupyCoord = (long long)coord;
}

bool BaseClass::Is_Node(BuildingClass *building)
{
	record.BaseIsNodeCalls++;
	for (int i = 0; i < NodeCount; i++)
		if (Nodes[i].Building == building) return true;
	return false;
}

BaseNode *BaseClass::Get_Node(BuildingClass *building)
{
	record.BaseGetNodeCalls++;
	for (int i = 0; i < NodeCount; i++)
		if (Nodes[i].Building == building) return &Nodes[i];
	return 0;
}

HouseClass *HouseClass::As_Pointer(int house)
{
	record.PlayerHouseIdx = house;
	if (record.HouseNull || house < 0 || house >= 16) {
		record.HouseNullLast = 1;
		return 0;
	}
	record.HouseNullLast = 0;
	return &HouseTable[house];
}

void GraphicBufferClass::Clear(void) { record.HidClearCalls++; }

void MouseClass::Unselect_All(void)
{
	record.UnselectCalls++;
	CurrentObject.Clear();
}

void MouseClass::Set_Tactical_Position(COORDINATE coord)
{
	record.SetTacticalCalls++;
	record.LastTacticalCoord = (long long)coord;
	record.ScenarioInitAtTactical = ScenarioInit;
	TacticalCoord = coord;
}

ObjectClass *MapClass::Next_Object(ObjectClass *obj)
{
	(void)obj;
	record.NextObjectCalls++;
	if (record.NextObjectIdx < 0 || record.NextObjectIdx >= 16) return 0;
	return &ObjectTable[record.NextObjectIdx];
}

CELL Click_Cell_Calc(int x, int y)
{
	record.ClickCellCalcCalls++;
	record.LastClickX = x;
	record.LastClickY = y;
	return record.ClickCell;
}

ObjectClass *Cell_Object(CELL cell, int x, int y)
{
	(void)cell; (void)x; (void)y;
	record.CellObjectCalls++;
	if (record.CellObjectIdx < 0 || record.CellObjectIdx >= 16) return 0;
	return &ObjectTable[record.CellObjectIdx];
}

COORDINATE Pixel_To_Coord(int x, int y)
{
	(void)x; (void)y;
	return (COORDINATE)record.PixelCoord;
}

int Get_Mouse_X(void) { return _Kbd->MouseQX; }
int Get_Mouse_Y(void) { return _Kbd->MouseQY; }

bool Is_Spot_Free(COORDINATE coord)
{
	(void)coord;
	record.SpotFreeCalls++;
	return record.SpotFreeResult != 0;
}

COORDINATE Closest_Free_Spot(COORDINATE coord)
{
	(void)coord;
	record.ClosestCalls++;
	return (COORDINATE)record.ClosestSpot;
}

void Set_Default_Mouse(int shape)
{
	record.DefaultMouseCalls++;
	record.LastDefaultMouse = shape;
}

void Override_Mouse_Shape(int shape)
{
	record.OverrideMouseCalls++;
	record.LastOverrideMouse = shape;
}

void Flag_To_Redraw(bool redraw)
{
	record.FlagRedrawCalls++;
	record.LastFlagRedraw = redraw ? 1 : 0;
}

void Add_A_Button(GadgetClass &gadget)
{
	record.AddButtonCalls++;
	if (record.AddSeqLen < 32) record.AddSeq[record.AddSeqLen++] = gadget.Id;
}

void Remove_A_Button(GadgetClass &gadget)
{
	record.RemoveButtonCalls++;
	if (record.RemoveSeqLen < 32) record.RemoveSeq[record.RemoveSeqLen++] = gadget.Id;
}

bool MapEditClass::Verify_House(HousesType house, ObjectTypeClass const *objtype)
{
	(void)objtype;
	record.VerifyHouseCalls++;
	record.LastVerifyHouse = (int)house;
	return record.VerifyHouseResult != 0;
}
void MapEditClass::Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id)
{
	(void)btnlist;
	record.SetHouseButtonsCalls++;
	record.LastSetHouseButtonsHouse = (int)house;
	record.LastSetHouseButtonsBase = base_id;
}

extern "C" {
MapedselTdStubRecord *CNC_MAPEDSEL_TD_Record_Get(void) { return &record; }
void CNC_MAPEDSEL_TD_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	record.CellObjectIdx = -1;
	record.NextObjectIdx = -1;
	memset(ObjectTable, 0, sizeof(ObjectTable));
	memset(TypeTable, 0, sizeof(TypeTable));
	memset(HouseTable, 0, sizeof(HouseTable));
	for (int i = 0; i < 16; i++) {
		ObjectTable[i].Idx = i;
		ObjectTable[i].TypePtr = &TypeTable[i];
		TypeTable[i].RTTI = 0;
		TypeTable[i].IsTurretEquipped = false;
		HouseTable[i].Idx = i;
	}
	memset(&CurrentObject, 0, sizeof(CurrentObject));
	memset(&Base, 0, sizeof(Base));
	memset(&KeyboardInstance, 0, sizeof(KeyboardInstance));
	memset(MapEditClass::HealthBuf, 0, sizeof(MapEditClass::HealthBuf));
	ScenarioInit = 0;
	PlayerPtr = 0;
	ScenPlayer = SCEN_PLAYER_GDI;
	MouseClass::Buttons = 0;
}
void CNC_MAPEDSEL_TD_Mouse_Set(int x, int y)
{
	KeyboardInstance.MouseQX = x;
	KeyboardInstance.MouseQY = y;
}
void CNC_MAPEDSEL_TD_ClickCell_Set(int cell) { record.ClickCell = cell; }
void CNC_MAPEDSEL_TD_CellObject_Set(int idx) { record.CellObjectIdx = idx; }
void CNC_MAPEDSEL_TD_NextObject_Set(int idx) { record.NextObjectIdx = idx; }
void CNC_MAPEDSEL_TD_SpotFree_Set(int result) { record.SpotFreeResult = result; }
void CNC_MAPEDSEL_TD_ClosestSpot_Set(long long coord) { record.ClosestSpot = coord; }
void CNC_MAPEDSEL_TD_PixelCoord_Set(long long coord) { record.PixelCoord = coord; }
void CNC_MAPEDSEL_TD_CanEnter_Set(int result) { record.CanEnterResult = result; }
void CNC_MAPEDSEL_TD_HouseNull_Set(int value) { record.HouseNull = value; }
void CNC_MAPEDSEL_TD_ScenarioInit_Set(int value) { ScenarioInit = value; }
void CNC_MAPEDSEL_TD_Object_Set(int idx, int field, long long value)
{
	BuildingClass *o = &ObjectTable[idx];
	switch (field) {
	case 0: o->Coord = (COORDINATE)value; break;
	case 1: o->Strength = (int)value; break;
	case 2: o->RTTI = (int)value; break;
	case 3: o->IsTechnoFlag = value != 0; break;
	case 4: o->IsInfantryFlag = value != 0; break;
	case 5: o->Mission = (int)value; break;
	case 6: o->HealthRatio = (int)value; break;
	case 7: o->OwnerHouse = (HousesType)value; break;
	case 8: o->PrimaryFacing = (int)value; break;
	case 9: o->IsAllowedToSell = value != 0; break;
	case 10: o->IsToRebuild = value != 0; break;
	case 11: o->TypePtr->RTTI = (int)value; break;
	case 12: o->TypePtr->IsTurretEquipped = value != 0; break;
	default: break;
	}
}
long long CNC_MAPEDSEL_TD_Object_Get(int idx, int field)
{
	BuildingClass *o = &ObjectTable[idx];
	switch (field) {
	case 0: return (long long)o->Coord;
	case 1: return o->Strength;
	case 2: return o->RTTI;
	case 3: return o->IsTechnoFlag ? 1 : 0;
	case 4: return o->IsInfantryFlag ? 1 : 0;
	case 5: return o->Mission;
	case 6: return o->HealthRatio;
	case 7: return o->OwnerHouse;
	case 8: return o->PrimaryFacing;
	case 9: return o->IsAllowedToSell ? 1 : 0;
	case 10: return o->IsToRebuild ? 1 : 0;
	case 11: return o->TypePtr->RTTI;
	case 12: return o->TypePtr->IsTurretEquipped ? 1 : 0;
	case 13: return o->House ? (long long)(o->House - HouseTable) : -1;
	case 14: return o->IsOwnedByPlayer ? 1 : 0;
	default: return 0;
	}
}
void CNC_MAPEDSEL_TD_Current_Add(int idx) { CurrentObject.Add(&ObjectTable[idx]); }
void CNC_MAPEDSEL_TD_Base_Add_Node(int obj_idx, long long cell)
{
	if (Base.NodeCount < 4) {
		Base.Nodes[Base.NodeCount].Building = &ObjectTable[obj_idx];
		Base.Nodes[Base.NodeCount].Coord = (COORDINATE)cell;
		Base.NodeCount++;
	}
}
void CNC_MAPEDSEL_TD_VerifyHouse_Set(int result) { record.VerifyHouseResult = result; }
void CNC_MAPEDSEL_TD_ScenPlayer_Set(int value) { ScenPlayer = (ScenarioPlayerType)value; }
void CNC_MAPEDSEL_TD_Buttons_Set(int is_null) { MouseClass::Buttons = is_null ? 0 : &ButtonsInstance; }
} /* extern "C" */
