#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// mapedplctdstub.cpp -- recorder definitions for REDALERT/MAPEDPLC.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapedplctdstub.h"
#include <cstring>

static MapedplcTdStubRecord record;
static TemplateTypeClass ObjectTable[64];
static BuildingTypeClass BldgRefTable[8];
static ObjectClass PooledObjects[8];
static HouseClass HouseTable[32];
static KeyboardClass KeyboardInstance;
static GraphicBufferClass SeenInstance;
static GraphicPageClass LogicPageInstance;
static RemapControlType SchemeInstance;
static int ObjectCursor = 0;
static int BaseBuiltTable[16];

HouseClass *PlayerPtr = 0;
HouseTypeClass HouseTypeTable[32];
TriggerClass TriggerTable[8];
CellClass CellTable[256];
BaseClass Base;
ScenarioClass Scen;
GadgetClass GadgetTable[32];
GraphicBufferClass HiddenPage;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_GDI;
AllSurfacesType AllSurfaces;
static RemapControlType GreenSchemeInstance;
RemapControlType *CC_GREEN = &GreenSchemeInstance;
TriggerClass *CellTriggers[1024];
GraphicBufferClass *SeenBuff = &SeenInstance;
GraphicPageClass *LogicPage = &LogicPageInstance;
KeyboardClass *_Kbd = &KeyboardInstance;
MapClass Map;
MapEditClass *ActiveEditor = 0;
int ScenarioInit = 0;
int WindowList[4][4];
int WinW = 152;
int WinH = 105;

static void copy_str(char *dst, char const *src, int size)
{
	if (!src) src = "";
	strncpy(dst, src, size - 1);
	dst[size - 1] = 0;
}

HouseClass *HouseClass::As_Pointer(int house)
{
	record.HouseAsPointerCalls++;
	record.LastHouseArg = house;
	if (record.HouseNull || house < 0 || house >= 32) return (0);
	return &HouseTable[house];
}

HouseTypeClass &HouseTypeClass::As_Reference(HousesType house)
{
	int idx = (int)house + 1;
	if (idx < 0) idx = 0;
	if (idx >= 32) idx = 31;
	return (HouseTypeTable[idx]);
}

BuildingTypeClass &BuildingTypeClass::As_Reference(int type)
{
	int idx = type & 7;
	return (BldgRefTable[idx]);
}

short const *ObjectTypeClass::Occupy_List(void) const
{
	record.OccupyListCalls++;
	return (Occupy);
}

char const *ObjectTypeClass::Full_Name(void) const
{
	record.FullNameCalls++;
	return (FullNameBuf);
}

void ObjectTypeClass::Display(int x, int y, int window, HousesType house) const
{
	record.DisplayCalls++;
	record.LastDisplayX = x;
	record.LastDisplayY = y;
	record.LastDisplayWindow = window;
	record.LastDisplayHouse = (int)house;
}

ObjectClass *ObjectTypeClass::Create_One_Of(HouseClass *house) const
{
	record.CreateOneOfCalls++;
	record.LastCreateHouse = house ? house->Idx : -1;
	if (CreateFail) return (0);
	TechnoClass *obj = new TechnoClass;
	int t = TemplateIdx & 7;
	obj->Idx = PooledObjects[t].Idx;
	obj->TemplateIdx = TemplateIdx;
	obj->IsTechnoFlag = PooledObjects[t].IsTechnoFlag;
	obj->Coord = PooledObjects[t].Coord;
	obj->OwnerHouse = PooledObjects[t].OwnerHouse;
	obj->UnlimboResult = PooledObjects[t].UnlimboResult;
	return (obj);
}

void ObjectTypeClass::Prep_For_Add_Category(int category)
{
	record.PrepForAddCalls[category]++;
	int count = record.TypeCounts[category];
	if (ActiveEditor) {
		ActiveEditor->NumType[category] = count;
		for (int k = 0; k < count; k++) {
			int idx = ActiveEditor->ObjCount;
			if (idx >= 0 && idx < MAX_EDIT_OBJECTS) {
				ActiveEditor->Objects[idx] = &ObjectTable[ObjectCursor];
				ActiveEditor->ObjCount++;
			}
			ObjectCursor++;
		}
	}
}

AttachType TriggerClass::Attaches_To(void)
{
	record.AttachCalls++;
	return ((AttachType)Attaches);
}

TriggerClass *Find_Or_Make(TriggerClass *trigger)
{
	record.FindOrMakeCalls++;
	if (record.FindOrMakeNull) return (0);
	if (!trigger) return (0);
	return (&TriggerTable[trigger->Idx & 7]);
}

ObjectClass::~ObjectClass(void)
{
	record.ObjectDeleteCalls++;
	record.LastDeletedTemplate = TemplateIdx;
}

int ObjectClass::Mark(int mark)
{
	record.MarkCalls++;
	record.LastMark = mark;
	record.LastMarkIdx = Idx;
	return (0);
}

int ObjectClass::Can_Enter_Cell(CELL cell)
{
	record.CanEnterCalls++;
	record.LastCanEnterCell = cell;
	return (record.CanEnterResult);
}

bool ObjectClass::Unlimbo(COORDINATE coord)
{
	record.UnlimboCalls++;
	record.LastUnlimboCoord = (long long)coord;
	record.UnlimboScenarioInit = ScenarioInit;
	return (UnlimboResult != 0);
}

void InfantryClass::Set_Occupy_Bit(COORDINATE coord)
{
	record.SetOccupyBitCalls++;
	record.LastSetOccupyCoord = (long long)coord;
}

ObjectClass *CellClass::Cell_Occupier(void)
{
	record.CellOccupierCalls++;
	return (Occupier);
}

void CellClass::Recalc_Attributes(void) { record.RecalcCalls++; }
void CellClass::Wall_Update(void) { record.WallUpdateCalls++; }
void CellClass::Concrete_Calc(void) { record.ConcreteCalcCalls++; }

bool BaseClass::Is_Built(int index)
{
	record.BaseIsBuiltCalls++;
	return (index >= 0 && index < 16 && BaseBuiltTable[index] != 0);
}

BuildingClass *BaseClass::Get_Building(int index)
{
	record.BaseGetBuildingCalls++;
	(void)index;
	return (new BuildingClass);
}

RemapControlType *GadgetClass::Get_Color_Scheme(void)
{
	record.GetColorSchemeCalls++;
	return (&SchemeInstance);
}

void GadgetClass::Turn_On(void)
{
	record.TurnOnCalls++;
	OnOff = 1;
}

void GadgetClass::Turn_Off(void)
{
	record.TurnOffCalls++;
	OnOff = 0;
}

GadgetClass *GadgetClass::Extract_Gadget(int id)
{
	for (int i = 0; i < 32; i++)
		if (GadgetTable[i].Id == id) return (&GadgetTable[i]);
	return (0);
}

void ControlClass::Add_Tail(ControlClass &control)
{
	record.AddTailCalls++;
	Next = &control;
}

void ControlClass::Draw_All(void) { record.DrawAllCalls++; }

KeyNumType ControlClass::Input(void)
{
	record.InputCalls++;
	if (record.InputPos < record.InputLen) {
		return (record.InputQueue[record.InputPos++]);
	}
	return (KN_ESC);
}

TextButtonClass::TextButtonClass(int id, int text, TextPrintType flags,
	int x, int y, int w, int h)
{
	(void)text; (void)flags; (void)x; (void)y; (void)w; (void)h;
	record.TextButtonCtorCalls++;
	Id = id;
}

TextButtonClass::TextButtonClass(int id, char const *text, TextPrintType flags,
	int x, int y, int w, int h)
{
	(void)text; (void)flags; (void)x; (void)y; (void)w; (void)h;
	record.TextButtonCtorCalls++;
	Id = id;
}

ListClass::ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
	void const *up, void const *down)
{
	(void)x; (void)y; (void)w; (void)h; (void)flags; (void)up; (void)down;
	record.ListCtorCalls++;
	Id = id;
	CurrentIndex = 0;
	SelectedIndex = 0;
}

void ListClass::Add_Item(char const *text)
{
	(void)text;
	record.ListAddItemCalls++;
}

int ListClass::Current_Index(void) { return (record.ListCurrentIndex); }

void const *MFCD::Retrieve(char const *name)
{
	static int dummy;
	record.MFCDRetrieveCalls++;
	copy_str(record.LastMFCDName, name, sizeof(record.LastMFCDName));
	return (&dummy);
}

void GraphicBufferClass::Clear(void) { record.HidClearCalls++; }

void GraphicPageClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	(void)x1; (void)y1; (void)x2; (void)y2; (void)color;
	record.FillRectCalls++;
}

void GraphicPageClass::Draw_Line(int x1, int y1, int x2, int y2, int color)
{
	(void)x1; (void)y1; (void)x2; (void)y2; (void)color;
	record.DrawLineCalls++;
}

int WWMessageBox::Process(char const *text)
{
	record.WWMessageBoxCalls++;
	copy_str(record.LastMessageBoxText, text, sizeof(record.LastMessageBoxText));
	return (0);
}

void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Call_Back(void) { record.CallBackCalls++; }

void Dialog_Box(int x, int y, int w, int h)
{
	record.DialogBoxCalls++;
	record.LastDialogX = x;
	record.LastDialogY = y;
	record.LastDialogW = w;
	record.LastDialogH = h;
}

void Draw_Caption(int id, int x, int y, int w)
{
	record.DrawCaptionCalls++;
	record.LastCaptionId = id;
	(void)x; (void)y; (void)w;
}

void Draw_Box(int x, int y, int w, int h, int style, bool filled)
{
	(void)x; (void)y; (void)w; (void)h; (void)filled;
	record.DrawBoxCalls++;
	record.LastDrawBoxStyle = style;
}

void Change_Window(int window)
{
	record.ChangeWindowCalls++;
	record.LastWindow = window;
}

void Set_Logic_Page(GraphicBufferClass *page)
{
	(void)page;
	record.SetLogicPageCalls++;
}

void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *scheme,
	int color, TextPrintType flags)
{
	(void)x; (void)y; (void)scheme; (void)color;
	record.FancyTextCalls++;
	copy_str(record.LastFancyText, text, sizeof(record.LastFancyText));
	record.LastFancyFlags = (int)flags;
}

void Flag_To_Redraw(bool redraw)
{
	record.FlagRedrawCalls++;
	record.LastFlagRedraw = redraw ? 1 : 0;
}

CELL Click_Cell_Calc(int x, int y)
{
	(void)x; (void)y;
	record.ClickCellCalcCalls++;
	return (record.ClickCell);
}

ObjectClass *Cell_Object(CELL cell, int x, int y)
{
	(void)cell; (void)x; (void)y;
	record.CellObjectCalls++;
	if (record.CellObjectIdx < 0 || record.CellObjectIdx >= 8) return (0);
	return (&PooledObjects[record.CellObjectIdx]);
}

COORDINATE Pixel_To_Coord(int x, int y)
{
	(void)x; (void)y;
	return ((COORDINATE)record.PixelCoord);
}

int Get_Mouse_X(void) { return (_Kbd->MouseQX); }
int Get_Mouse_Y(void) { return (_Kbd->MouseQY); }

bool Is_Spot_Free(COORDINATE coord)
{
	(void)coord;
	record.SpotFreeCalls++;
	return (record.SpotFreeResult != 0);
}

COORDINATE Closest_Free_Spot(COORDINATE coord)
{
	(void)coord;
	record.ClosestCalls++;
	return ((COORDINATE)record.ClosestSpot);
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

void MouseClass::Render(void) { record.RenderCalls++; }

void MouseClass::Set_Cursor_Pos(void) { record.SetCursorPosCalls++; }

void MouseClass::Set_Cursor_Shape(short const *shape)
{
	record.SetCursorShapeCalls++;
	record.LastCursorShapeNull = shape ? 0 : 1;
	record.LastCursorShapeFirst = shape ? (int)shape[0] : -99;
}

cnc_long MouseClass::Overpass(void)
{
	record.OverpassCalls++;
	return (record.OverpassValue);
}

void MapEditClass::Clear_List(void)
{
	record.ClearListCalls++;
	ObjCount = 0;
	ObjectCursor = 0;
	for (int i = 0; i < MAX_EDIT_OBJECTS; i++) Objects[i] = 0;
	for (int i = 0; i < NUM_EDIT_CLASSES; i++) NumType[i] = 0;
}

bool MapEditClass::Verify_House(HousesType house, ObjectTypeClass const *objtype)
{
	(void)objtype;
	record.VerifyHouseCalls++;
	record.LastVerifyHouse = (int)house;
	return (record.VerifyHouseResult != 0);
}

HousesType MapEditClass::Cycle_House(HousesType curhouse, ObjectTypeClass const *objtype)
{
	(void)objtype;
	record.CycleHouseCalls++;
	record.LastCycleHouse = (int)curhouse;
	return ((HousesType)record.CycleHouseResult);
}

bool TriggerClass::Event_Need_Object(int event)
{
	record.AttachCalls++;
	return (event > EVENT_OBJECTFIRST);
}

int CCMessageBox::Process(char const *text)
{
	record.WWMessageBoxCalls++;
	copy_str(record.LastMessageBoxText, text, sizeof(record.LastMessageBoxText));
	return (0);
}

extern "C" {
MapedplcTdStubRecord *CNC_MAPEDPLC_TD_Record_Get(void) { return &record; }
void CNC_MAPEDPLC_TD_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(ObjectTable, 0, sizeof(ObjectTable));
	for (int i = 0; i < 64; i++) {
		ObjectTable[i].TemplateIdx = i;
		for (int k = 0; k < 16; k++) ObjectTable[i].Occupy[k] = (short)REFRESH_EOL;
	}
	memset(BldgRefTable, 0, sizeof(BldgRefTable));
	for (int i = 0; i < 8; i++) BldgRefTable[i].TemplateIdx = i;
	memset(PooledObjects, 0, sizeof(PooledObjects));
	for (int i = 0; i < 8; i++) {
		PooledObjects[i].Idx = i;
		PooledObjects[i].TemplateIdx = i;
		PooledObjects[i].UnlimboResult = 1;
	}
	memset(HouseTable, 0, sizeof(HouseTable));
	for (int i = 0; i < 32; i++) HouseTable[i].Idx = i;
	memset(&KeyboardInstance, 0, sizeof(KeyboardInstance));
	memset(CellTable, 0, sizeof(CellTable));
	memset(&Base, 0, sizeof(Base));
	Base.House = HOUSE_NONE;
	memset(BaseBuiltTable, 0, sizeof(BaseBuiltTable));
	Scen.Percent = 100;
	memset(TriggerTable, 0, sizeof(TriggerTable));
	for (int i = 0; i < 8; i++) TriggerTable[i].Idx = i;
	memset(GadgetTable, 0, sizeof(GadgetTable));
	memset(HouseTypeTable, 0, sizeof(HouseTypeTable));
	for (int i = 0; i < 32; i++) snprintf(HouseTypeTable[i].IniName, 24, "H%d", i - 1);
	SchemeInstance.Bright = 55;
	SchemeInstance.Shadow = 77;
	ObjectCursor = 0;
	ScenarioInit = 0;
	PlayerPtr = 0;
	ScenPlayer = SCEN_PLAYER_GDI;
	AllSurfaces.SurfacesRestored = false;
	memset(CellTriggers, 0, sizeof(CellTriggers));
	GreenSchemeInstance.Bright = 55;
	GreenSchemeInstance.Shadow = 77;
	WinW = 152;
	WinH = 105;
	memset(WindowList, 0, sizeof(WindowList));
	if (ActiveEditor) {
		ActiveEditor->ObjCount = 0;
		for (int i = 0; i < MAX_EDIT_OBJECTS; i++) ActiveEditor->Objects[i] = 0;
		for (int i = 0; i < NUM_EDIT_CLASSES; i++)
			ActiveEditor->NumType[i] = ActiveEditor->TypeOffset[i] = 0;
	}
}
void CNC_MAPEDPLC_TD_TypeCount_Set(int category, int count)
{
	if (category >= 0 && category < 9) record.TypeCounts[category] = count;
}
void CNC_MAPEDPLC_TD_Object_Set(int idx, int field, long long value)
{
	if (idx < 0 || idx >= 64) return;
	TemplateTypeClass *o = &ObjectTable[idx];
	switch (field) {
	case 0: o->RTTI_ = (int)value; break;
	case 1: o->Type = (int)value; break;
	case 2: o->Width = (int)value; break;
	case 3: o->IsTiberium = value != 0; break;
	case 4: o->CreateFail = (int)value; break;
	default: break;
	}
}
void CNC_MAPEDPLC_TD_Object_Occupy_Set(int idx, int pos, long long value)
{
	if (idx < 0 || idx >= 64 || pos < 0 || pos >= 16) return;
	ObjectTable[idx].Occupy[pos] = (short)value;
}
void CNC_MAPEDPLC_TD_Object_Name_Set(int idx, char const *name)
{
	if (idx < 0 || idx >= 64) return;
	copy_str(ObjectTable[idx].FullNameBuf, name, sizeof(ObjectTable[idx].FullNameBuf));
}
void CNC_MAPEDPLC_TD_Input_Set(int pos, int key)
{
	if (pos < 0 || pos >= 32) return;
	record.InputQueue[pos] = key;
	if (pos + 1 > record.InputLen) record.InputLen = pos + 1;
}
void CNC_MAPEDPLC_TD_ListIndex_Set(int idx) { record.ListCurrentIndex = idx; }
void CNC_MAPEDPLC_TD_Cell_Set(int cell, int field, long long value)
{
	if (cell < 0 || cell >= 256) return;
	CellClass *c = &CellTable[cell];
	switch (field) {
	case 0: c->Occupier = (value >= 0 && value < 8) ? &PooledObjects[value] : 0; break;
	case 1: c->TType = (TemplateType)value; break;
	case 2: c->TIcon = (unsigned char)value; break;
	case 3: c->Overlay = (unsigned char)value; break;
	case 4: c->OverlayData = (int)value; break;
	case 5: c->Smudge = (unsigned char)value; break;
	case 6: c->Trigger = (value >= 0 && value < 8) ? &TriggerTable[value] : 0; break;
	default: break;
	}
}
void CNC_MAPEDPLC_TD_Pooled_Set(int idx, int field, long long value)
{
	if (idx < 0 || idx >= 8) return;
	ObjectClass *o = &PooledObjects[idx];
	switch (field) {
	case 0: o->IsTechnoFlag = value != 0; break;
	case 1: o->Coord = (COORDINATE)value; break;
	case 2: o->OwnerHouse = (HousesType)value; break;
	case 3: o->UnlimboResult = (int)value; break;
	default: break;
	}
}
void CNC_MAPEDPLC_TD_BaseNode_Set(int pos, int type, long long cell)
{
	(void)pos;
	Base.Nodes.Add(BaseNodeClass(type, (COORDINATE)cell));
}
void CNC_MAPEDPLC_TD_BaseHouse_Set(int house) { Base.House = (HousesType)house; }
void CNC_MAPEDPLC_TD_BaseBuilt_Set(int pos, int built)
{
	if (pos >= 0 && pos < 16) BaseBuiltTable[pos] = built;
}
void CNC_MAPEDPLC_TD_ScenPercent_Set(int percent) { Scen.Percent = percent; }
void CNC_MAPEDPLC_TD_VerifyHouse_Set(int result) { record.VerifyHouseResult = result; }
void CNC_MAPEDPLC_TD_CycleHouse_Set(int result) { record.CycleHouseResult = result; }
void CNC_MAPEDPLC_TD_HouseNull_Set(int value) { record.HouseNull = value; }
void CNC_MAPEDPLC_TD_CanEnter_Set(int result) { record.CanEnterResult = result; }
void CNC_MAPEDPLC_TD_SpotFree_Set(int result) { record.SpotFreeResult = result; }
void CNC_MAPEDPLC_TD_ClosestSpot_Set(long long coord) { record.ClosestSpot = coord; }
void CNC_MAPEDPLC_TD_PixelCoord_Set(long long coord) { record.PixelCoord = coord; }
void CNC_MAPEDPLC_TD_CellObject_Set(int idx) { record.CellObjectIdx = idx; }
void CNC_MAPEDPLC_TD_ClickCell_Set(int cell) { record.ClickCell = cell; }
void CNC_MAPEDPLC_TD_Mouse_Set(int x, int y)
{
	KeyboardInstance.MouseQX = x;
	KeyboardInstance.MouseQY = y;
}
void CNC_MAPEDPLC_TD_FindOrMake_Set(int is_null) { record.FindOrMakeNull = is_null; }
void CNC_MAPEDPLC_TD_Trigger_Set(int idx, int attaches)
{
	if (idx >= 0 && idx < 8) { TriggerTable[idx].Attaches = attaches; TriggerTable[idx].Event = attaches; }
}
void CNC_MAPEDPLC_TD_CurTrigger_Set(int idx)
{
	if (ActiveEditor)
		ActiveEditor->CurTrigger = (idx >= 0 && idx < 8) ? &TriggerTable[idx] : 0;
}
void CNC_MAPEDPLC_TD_Overpass_Set(int value) { record.OverpassValue = value; }
void CNC_MAPEDPLC_TD_ScenPlayer_Set(int value) { ScenPlayer = (ScenarioPlayerType)value; }
void CNC_MAPEDPLC_TD_Gadget_Set(int pos, int id)
{
	if (pos >= 0 && pos < 32) {
		GadgetTable[pos].Id = id;
		GadgetTable[pos].OnOff = 0;
	}
}
} /* extern "C" */
