#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// mapeditstub.cpp -- recorder definitions for REDALERT/MAPEDPLC.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapeditstub.h"
#include <cstring>

static MapeditStubRecord record;
static TemplateTypeClass ObjectTable[64];
static BuildingTypeClass BldgRefTable[8];
static BuildingClass PooledObjects[8];
static TechnoTypeClass TechnoTypeTable[8];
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
GraphicBufferClass HidPage;
GraphicBufferClass *SeenBuff = &SeenInstance;
GraphicPageClass *LogicPage = &LogicPageInstance;
KeyboardClass *Keyboard = &KeyboardInstance;
MapClass Map;
MapEditClass *ActiveEditor = 0;
int ScenarioInit = 0;
int WindowList[4][4];
int WinW = 152;
int WinH = 105;
GraphicBufferClass SeenPage;
PaletteClass GamePalette;
SessionStubClass Session;
bool Debug_Map = false;
bool Debug_Passable = false;
bool Debug_Flag = false;
int Frame = 0;
int MapCellX = 0;
int MapCellY = 0;
int MapCellWidth = 0;
int MapCellHeight = 0;
int UnknownKey = 0;
RemapControlType ColorRemaps[16];
SelectedObjectsType CurrentObject;
GadgetClass *MouseClass::Buttons = 0;
static TechnoTypeClass DummyTechnoType;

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
	BuildingClass *obj = new BuildingClass;
	int t = TemplateIdx & 7;
	obj->Idx = PooledObjects[t].Idx;
	obj->TemplateIdx = TemplateIdx;
	obj->IsTechnoFlag = PooledObjects[t].IsTechnoFlag;
	obj->IsInfantryFlag = PooledObjects[t].IsInfantryFlag;
	obj->Coord = PooledObjects[t].Coord;
	obj->OwnerHouse = PooledObjects[t].OwnerHouse;
	obj->UnlimboResult = PooledObjects[t].UnlimboResult;
	obj->PrimaryFacing = ((TechnoClass *)&PooledObjects[t])->PrimaryFacing;
	obj->RTTI_ = PooledObjects[t].RTTI_;
	obj->Strength = PooledObjects[t].Strength;
	obj->Mission = PooledObjects[t].Mission;
	obj->HealthRatio = PooledObjects[t].HealthRatio;
	obj->TargetVal = PooledObjects[t].TargetVal;
	obj->TypePtr = PooledObjects[t].TypePtr;
	obj->Trigger = PooledObjects[t].Trigger;
	obj->IsAllowedToSell = PooledObjects[t].IsAllowedToSell;
	obj->IsToRebuild = PooledObjects[t].IsToRebuild;
	obj->Class = PooledObjects[t].Class;
	strcpy(obj->FullNameBuf, PooledObjects[t].FullNameBuf);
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
	return (&GadgetTable[id & 31]);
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

int Get_Mouse_X(void) { return (Keyboard->MouseQX); }
int Get_Mouse_Y(void) { return (Keyboard->MouseQY); }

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




void PaletteClass::Set(void) { record.PaletteSetCalls++; }

void HouseClass::Flag_Attach(CELL cell, bool attach)
{
	(void)cell; (void)attach;
	record.FlagCellCalls++;
}

void HouseClass::Flag_Remove(TARGET target, bool attach)
{
	(void)target; (void)attach;
	record.FlagCellCalls++;
}

void ObjectClass::Select(void)
{
	record.SelectCalls++;
	record.LastSelectedIdx = Idx;
	CurrentObject.Add(this);
}

TechnoTypeClass &ObjectClass::Class_Of(void)
{
	return (TypePtr ? *TypePtr : DummyTechnoType);
}

bool BaseClass::Is_Node(BuildingClass *building)
{
	for (int i = 0; i < Nodes.Count(); i++)
		if (Nodes[i].Building == building) return (true);
	return (false);
}

BaseNodeClass *BaseClass::Get_Node(BuildingClass *building)
{
	for (int i = 0; i < Nodes.Count(); i++)
		if (Nodes[i].Building == building) return (&Nodes[i]);
	return (0);
}

char const *MissionClass::Mission_Name(MissionType mission)
{
	record.MissionNameCalls++;
	static char buf[16];
	snprintf(buf, sizeof(buf), "M%d", (int)mission);
	return (buf);
}

ControlClass::ControlClass(int id, int x, int y, int w, int h, int flags, bool pressed)
{
	(void)x; (void)y; (void)w; (void)h; (void)flags; (void)pressed;
	Id = id;
}

void ControlClass::Flag_List_To_Redraw(void) { record.ControlFlagRedrawCalls++; }

TextButtonClass::TextButtonClass(int id, int text, TextPrintType flags, int x, int y, int w)
{
	(void)text; (void)flags; (void)x; (void)y; (void)w;
	record.TextButtonCtorCalls++;
	Id = id;
}

EditClass::EditClass(int id, char *text, int maxlen, TextPrintType flags, int x, int y, int w, int h, int mode)
{
	(void)text; (void)maxlen; (void)flags; (void)x; (void)y; (void)w; (void)h; (void)mode;
	record.EditCtorCalls++;
	Id = id;
}

void EditClass::Set_Focus(void) { record.EditSetFocusCalls++; }
void EditClass::Flag_To_Redraw(void) { record.ControlFlagRedrawCalls++; }

void GaugeClass::Set_Maximum(int max) { Maximum = max; }
void GaugeClass::Set_Value(int value)
{
	record.GaugeSetValueCalls++;
	record.LastGaugeValue = value;
	Value = value;
}

int WWMessageBox::Process(char const *text, int yes, int no)
{
	(void)yes; (void)no;
	record.WWMessageBoxCalls++;
	copy_str(record.LastMessageBoxText, text, sizeof(record.LastMessageBoxText));
	return (record.WWMessageBoxResult);
}

int WWMessageBox::Process(char const *text, int yes, int no, int cancel)
{
	(void)yes; (void)no; (void)cancel;
	record.WWMessageBoxCalls++;
	copy_str(record.LastMessageBoxText, text, sizeof(record.LastMessageBoxText));
	return (record.WWMessageBoxResult);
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

void Flag_Cell(CELL cell)
{
	(void)cell;
	record.FlagCellCalls++;
}

TARGET As_Target(CELL cell) { return ((TARGET)cell); }

char const *Text_String(char const *text)
{
	record.TextStringCalls++;
	return (text);
}

int Do_Menu(char const **menus, bool state)
{
	(void)menus; (void)state;
	record.DoMenuCalls++;
	UnknownKey = record.DoMenuUnknownKey;
	return (record.DoMenuResult);
}

bool Main_Loop(void)
{
	record.MainLoopCalls++;
	return (record.MainLoopResult != 0);
}

void Start_Scenario(char const *name)
{
	record.StartScenarioCalls++;
	copy_str(record.LastStartScenarioName, name, sizeof(record.LastStartScenarioName));
}

void Go_Editor(bool editor)
{
	record.GoEditorCalls++;
	record.LastGoEditorValue = editor ? 1 : 0;
}

void Emergency_Exit(int code)
{
	(void)code;
	record.EmergencyExitCalls++;
}

void Mono_Clear_Screen(void) { record.MonoClearCalls++; }

void Mono_Printf(char const *fmt, ...)
{
	(void)fmt;
	record.MonoPrintfCalls++;
}

int CCINIClass::Get_Int(char const *section, char const *key, int def)
{
	(void)section; (void)key;
	return (def);
}

void CCINIClass::Get_String(char const *section, char const *key, char const *def, char *buf, int size)
{
	(void)section; (void)key;
	if (buf && size > 0) copy_str(buf, def, size);
}

void CCINIClass::Put_Int(char const *section, char const *key, int value)
{
	(void)section; (void)key; (void)value;
}

void CCINIClass::Put_String(char const *section, char const *key, char const *value)
{
	(void)section; (void)key; (void)value;
}

void MouseClass::One_Time(void) { record.MouseOneTimeCalls++; }
void MouseClass::Init_IO(void) { record.MouseInitIOCalls++; }

void MouseClass::AI(KeyNumType &input, int x, int y)
{
	(void)input; (void)x; (void)y;
	record.MouseAICalls++;
}

void MouseClass::Draw_It(bool forced)
{
	(void)forced;
	record.MouseDrawItCalls++;
}

void MouseClass::Read_INI(CCINIClass &ini)
{
	(void)ini;
	record.MouseReadINICalls++;
}

void MouseClass::Write_INI(CCINIClass &ini)
{
	(void)ini;
	record.MouseWriteINICalls++;
}

bool MouseClass::Scroll_Map(DirType facing, int &distance, bool really)
{
	(void)facing; (void)distance; (void)really;
	record.MouseScrollMapCalls++;
	return (record.MouseScrollMapResult != 0);
}

void MouseClass::Unselect_All(void)
{
	record.UnselectAllCalls++;
	CurrentObject.Clear();
}

void MouseClass::Set_Tactical_Position(COORDINATE coord)
{
	record.SetTacticalCalls++;
	record.LastTacticalCoord = (long long)coord;
	record.DefaultMouseAtTactical = ScenarioInit;
	TacticalCoord = coord;
}

ObjectClass *MapClass::Next_Object(ObjectClass *obj)
{
	(void)obj;
	record.NextObjectCalls++;
	if (record.NextObjectIdx < 0 || record.NextObjectIdx >= 8) return (0);
	return (&PooledObjects[record.NextObjectIdx]);
}

void MapClass::Flag_To_Redraw(bool redraw)
{
	(void)redraw;
	record.MapFlagRedrawCalls++;
}

// --- other-file MapEditClass methods (recorder stubs) ---

int MapEditClass::Placement_Dialog(void)
{
	record.StubPlacementDialogCalls++;
	return (record.PlacementDialogResult);
}

void MapEditClass::Start_Placement(void) { record.StubStartPlacementCalls++; }

int MapEditClass::Place_Object(void)
{
	record.StubPlaceObjectCalls++;
	return (record.PlaceObjectResult);
}

void MapEditClass::Cancel_Placement(void) { record.StubCancelPlacementCalls++; }
void MapEditClass::Place_Next(void) { record.StubPlaceNextCalls++; }
void MapEditClass::Place_Prev(void) { record.StubPlacePrevCalls++; }
void MapEditClass::Place_Next_Category(void) { record.StubPlaceNextCategoryCalls++; }
void MapEditClass::Place_Prev_Category(void) { record.StubPlacePrevCategoryCalls++; }
void MapEditClass::Place_Home(void) { record.StubPlaceHomeCalls++; }
void MapEditClass::Toggle_House(void) { record.StubToggleHouseCalls++; }

void MapEditClass::Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id)
{
	(void)btnlist; (void)base_id;
	record.StubSetHouseButtonsCalls++;
	record.LastSetHouseButtonsHouse = (int)house;
	if (HouseList) HouseList->Set_Selected_Index((int)house);
}

void MapEditClass::Start_Trigger_Placement(void) { record.StubStartTriggerPlacementCalls++; }
void MapEditClass::Stop_Trigger_Placement(void) { record.StubStopTriggerPlacementCalls++; }
void MapEditClass::Place_Trigger(void) { record.StubPlaceTriggerCalls++; }
void MapEditClass::Start_Base_Building(void) { record.StubStartBaseBuildingCalls++; }
void MapEditClass::Cancel_Base_Building(void) { record.StubCancelBaseBuildingCalls++; }

void MapEditClass::Build_Base_To(int percent)
{
	record.StubBuildBaseToCalls++;
	record.LastBuildBasePercent = percent;
}

int MapEditClass::New_Scenario(void)
{
	record.StubNewScenarioCalls++;
	return (record.NewScenarioResult);
}

int MapEditClass::Load_Scenario(void)
{
	record.StubLoadScenarioCalls++;
	return (record.LoadScenarioResult);
}

int MapEditClass::Save_Scenario(void)
{
	record.StubSaveScenarioCalls++;
	return (record.SaveScenarioResult);
}

int MapEditClass::Size_Map(int x, int y, int w, int h)
{
	(void)x; (void)y; (void)w; (void)h;
	record.StubSizeMapCalls++;
	return (record.SizeMapResult);
}

int MapEditClass::Scenario_Dialog(void)
{
	record.StubScenarioDialogCalls++;
	return (record.ScenarioDialogResult);
}

void MapEditClass::Handle_Triggers(void) { record.StubHandleTriggersCalls++; }

int MapEditClass::Select_Trigger(void)
{
	record.StubSelectTriggerCalls++;
	return (record.SelectTriggerResult);
}

void MapEditClass::Handle_Teams(char const *caption)
{
	(void)caption;
	record.StubHandleTeamsCalls++;
}

int MapEditClass::Select_Team(char const *caption)
{
	(void)caption;
	record.StubSelectTeamCalls++;
	return (record.SelectTeamResult);
}

int MapEditClass::Team_Members(HousesType house)
{
	(void)house;
	record.StubTeamMembersCalls++;
	return (record.TeamMembersResult);
}


TickCountClass TickCount;
cnc_ulong TickCountClass::operator()(void) const { return (record.TickCountValue); }
TickCountClass::operator cnc_ulong(void) const { return (record.TickCountValue); }

DirType KN_To_Facing(KeyNumType input) { return ((DirType)(input & 0xFF)); }

bool KeyboardClass::Down(KeyNumType key)
{
	(void)key;
	return (record.DownResult != 0);
}

void ObjectClass::Unselect(void)
{
	record.UnselectCalls++;
	for (int i = 0; i < CurrentObject.Count(); i++) {
		if (CurrentObject.Items[i] == this) {
			for (int k = i; k + 1 < CurrentObject.Count(); k++)
				CurrentObject.Items[k] = CurrentObject.Items[k + 1];
			CurrentObject.Count_--;
			break;
		}
	}
}

void ObjectClass::Move(DirType dir)
{
	record.LastMoveFacing = (int)dir;
}

void InfantryClass::Clear_Occupy_Bit(COORDINATE coord)
{
	record.ClearOccupyCalls++;
	record.LastClearOccupyCoord = (long long)coord;
}

void GadgetClass::Flag_List_To_Redraw(void) { record.ControlFlagRedrawCalls++; }

void MouseClass::Set_Cursor_Pos(CELL cell)
{
	record.SetCursorPosCalls++;
	record.LastCursorPosCell = (int)cell;
}

void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *scheme,
	int color, TextPrintType flags, cnc_long value)
{
	(void)x; (void)y; (void)scheme; (void)color; (void)value;
	record.FancyTextCalls++;
	copy_str(record.LastFancyText, text, sizeof(record.LastFancyText));
	record.LastFancyFlags = (int)flags;
}


extern "C" {
MapeditStubRecord *CNC_MAPEDIT_Record_Get(void) { return &record; }
void CNC_MAPEDIT_Record_Reset(void)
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
		PooledObjects[i].TypePtr = &TechnoTypeTable[i];
	}
	memset(TechnoTypeTable, 0, sizeof(TechnoTypeTable));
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
	WinW = 152;
	WinH = 105;
	memset(WindowList, 0, sizeof(WindowList));
	Debug_Map = false;
	Debug_Passable = false;
	Debug_Flag = false;
	record.TickCountValue = 0;
	record.DownResult = 0;
	Frame = 0;
	UnknownKey = 0;
	Session.Type = GAME_NORMAL;
	memset(ColorRemaps, 0, sizeof(ColorRemaps));
	ColorRemaps[PCOLOR_BROWN].Shadow = 103;
	ColorRemaps[PCOLOR_GREY].Shadow = 102;
	memset(&CurrentObject, 0, sizeof(CurrentObject));
	MouseClass::Buttons = 0;
	MapCellX = MapCellY = MapCellWidth = MapCellHeight = 0;
	if (ActiveEditor) {
		ActiveEditor->ObjCount = 0;
		for (int i = 0; i < MAX_EDIT_OBJECTS; i++) ActiveEditor->Objects[i] = 0;
		for (int i = 0; i < NUM_EDIT_CLASSES; i++)
			ActiveEditor->NumType[i] = ActiveEditor->TypeOffset[i] = 0;
	}
}
void CNC_MAPEDIT_TypeCount_Set(int category, int count)
{
	if (category >= 0 && category < 9) record.TypeCounts[category] = count;
}
void CNC_MAPEDIT_Object_Set(int idx, int field, long long value)
{
	if (idx < 0 || idx >= 64) return;
	TemplateTypeClass *o = &ObjectTable[idx];
	switch (field) {
	case 0: o->RTTI_ = (int)value; break;
	case 1: o->Type = (int)value; break;
	case 2: o->Width = (int)value; break;
	case 3: o->IsTiberium = value != 0; break;
	case 4: o->CreateFail = (int)value; break;
	case 6: o->OwnableMask = (int)value; break;
	default: break;
	}
}
void CNC_MAPEDIT_Object_Occupy_Set(int idx, int pos, long long value)
{
	if (idx < 0 || idx >= 64 || pos < 0 || pos >= 16) return;
	ObjectTable[idx].Occupy[pos] = (short)value;
}
void CNC_MAPEDIT_Object_Name_Set(int idx, char const *name)
{
	if (idx < 0 || idx >= 64) return;
	copy_str(ObjectTable[idx].FullNameBuf, name, sizeof(ObjectTable[idx].FullNameBuf));
}
void CNC_MAPEDIT_Input_Set(int pos, int key)
{
	if (pos < 0 || pos >= 32) return;
	record.InputQueue[pos] = key;
	if (pos + 1 > record.InputLen) record.InputLen = pos + 1;
}
void CNC_MAPEDIT_ListIndex_Set(int idx) { record.ListCurrentIndex = idx; }
void CNC_MAPEDIT_Cell_Set(int cell, int field, long long value)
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
void CNC_MAPEDIT_Pooled_Set(int idx, int field, long long value)
{
	if (idx < 0 || idx >= 8) return;
	ObjectClass *o = &PooledObjects[idx];
	switch (field) {
	case 0: o->IsTechnoFlag = value != 0; break;
	case 1: o->Coord = (COORDINATE)value; break;
	case 2: o->OwnerHouse = (HousesType)value; break;
	case 3: o->UnlimboResult = (int)value; break;
	case 4: o->IsInfantryFlag = value != 0; break;
	case 5: o->RTTI_ = (int)value; break;
	case 6: ((TechnoClass *)o)->PrimaryFacing.Set((DirType)value); break;
	case 7: o->Strength = (int)value; break;
	case 8: o->TargetVal = (cnc_long)value; break;
	case 9: o->Mission = (int)value; break;
	case 10: o->HealthRatio = (int)value; break;
	case 13: ((BuildingClass *)o)->IsAllowedToSell = value != 0; break;
	case 14: ((BuildingClass *)o)->IsToRebuild = value != 0; break;
	case 15: TechnoTypeTable[idx].RTTI_ = (int)value; o->TypePtr = &TechnoTypeTable[idx]; break;
	case 16: TechnoTypeTable[idx].IsTurretEquipped = value != 0; o->TypePtr = &TechnoTypeTable[idx]; break;
	case 17: o->Trigger = (value >= 0 && value < 8) ? &TriggerTable[value] : 0; break;
	case 18: {
		BuildingClass *b = (BuildingClass *)o;
		static BuildingTypeClass ClassTable[8];
		b->Class = &ClassTable[idx];
		b->Class->Level = (int)value;
		break;
	}
	default: break;
	}
}
void CNC_MAPEDIT_BaseNode_Set(int pos, int type, long long cell)
{
	(void)pos;
	Base.Nodes.Add(BaseNodeClass(type, (CELL)cell));
}
void CNC_MAPEDIT_BaseHouse_Set(int house) { Base.House = (HousesType)house; }
void CNC_MAPEDIT_BaseBuilt_Set(int pos, int built)
{
	if (pos >= 0 && pos < 16) BaseBuiltTable[pos] = built;
}
void CNC_MAPEDIT_ScenPercent_Set(int percent) { Scen.Percent = percent; }
void CNC_MAPEDIT_VerifyHouse_Set(int result) { record.VerifyHouseResult = result; }
void CNC_MAPEDIT_CycleHouse_Set(int result) { record.CycleHouseResult = result; }
void CNC_MAPEDIT_HouseNull_Set(int value) { record.HouseNull = value; }
void CNC_MAPEDIT_CanEnter_Set(int result) { record.CanEnterResult = result; }
void CNC_MAPEDIT_SpotFree_Set(int result) { record.SpotFreeResult = result; }
void CNC_MAPEDIT_ClosestSpot_Set(long long coord) { record.ClosestSpot = coord; }
void CNC_MAPEDIT_PixelCoord_Set(long long coord) { record.PixelCoord = coord; }
void CNC_MAPEDIT_CellObject_Set(int idx) { record.CellObjectIdx = idx; }
void CNC_MAPEDIT_ClickCell_Set(int cell) { record.ClickCell = cell; }
void CNC_MAPEDIT_Mouse_Set(int x, int y)
{
	KeyboardInstance.MouseQX = x;
	KeyboardInstance.MouseQY = y;
}
void CNC_MAPEDIT_FindOrMake_Set(int is_null) { record.FindOrMakeNull = is_null; }
void CNC_MAPEDIT_Trigger_Set(int idx, int attaches)
{
	if (idx >= 0 && idx < 8) TriggerTable[idx].Attaches = attaches;
}
void CNC_MAPEDIT_CurTrigger_Set(int idx)
{
	if (ActiveEditor)
		ActiveEditor->CurTrigger = (idx >= 0 && idx < 8) ? &TriggerTable[idx] : 0;
}
void CNC_MAPEDIT_Overpass_Set(int value) { record.OverpassValue = value; }

void CNC_MAPEDIT_DoMenu_Set(int result, int unknown_key)
{
	record.DoMenuResult = result;
	record.DoMenuUnknownKey = unknown_key;
}
void CNC_MAPEDIT_MainLoop_Set(int result) { record.MainLoopResult = result; }
void CNC_MAPEDIT_WWMessageBoxResult_Set(int result) { record.WWMessageBoxResult = result; }
void CNC_MAPEDIT_PlacementDialogResult_Set(int result) { record.PlacementDialogResult = result; }
void CNC_MAPEDIT_PlaceObjectResult_Set(int result) { record.PlaceObjectResult = result; }
void CNC_MAPEDIT_NewScenarioResult_Set(int result) { record.NewScenarioResult = result; }
void CNC_MAPEDIT_LoadScenarioResult_Set(int result) { record.LoadScenarioResult = result; }
void CNC_MAPEDIT_SaveScenarioResult_Set(int result) { record.SaveScenarioResult = result; }
void CNC_MAPEDIT_SizeMapResult_Set(int result) { record.SizeMapResult = result; }
void CNC_MAPEDIT_ScenarioDialogResult_Set(int result) { record.ScenarioDialogResult = result; }
void CNC_MAPEDIT_SelectTriggerResult_Set(int result) { record.SelectTriggerResult = result; }
void CNC_MAPEDIT_SelectTeamResult_Set(int result) { record.SelectTeamResult = result; }
void CNC_MAPEDIT_TeamMembersResult_Set(int result) { record.TeamMembersResult = result; }
void CNC_MAPEDIT_ScrollMapResult_Set(int result) { record.MouseScrollMapResult = result; }
void CNC_MAPEDIT_TickCount_Set(int value) { record.TickCountValue = (cnc_ulong)value; }
void CNC_MAPEDIT_Down_Set(int value) { record.DownResult = value; }
void CNC_MAPEDIT_DebugMap_Set(int value) { Debug_Map = value != 0; }
void CNC_MAPEDIT_SessionType_Set(int value) { Session.Type = value; }
void CNC_MAPEDIT_BaseNodeBuilding_Set(int pos, int pooled_idx)
{
	if (pos >= 0 && pos < Base.Nodes.Count() && pooled_idx >= 0 && pooled_idx < 8)
		Base.Nodes[pos].Building = (BuildingClass *)&PooledObjects[pooled_idx];
}
void CNC_MAPEDIT_HouseFlagHome_Set(int house, long long cell)
{
	if (house >= 0 && house < 32) HouseTable[house].FlagHome = (CELL)cell;
}
void CNC_MAPEDIT_PooledName_Set(int idx, char const *name)
{
	if (idx >= 0 && idx < 8) copy_str(PooledObjects[idx].FullNameBuf, name, sizeof(PooledObjects[idx].FullNameBuf));
}
void CNC_MAPEDIT_Current_Add(int idx)
{
	if (idx >= 0 && idx < 8) CurrentObject.Add(&PooledObjects[idx]);
}
void CNC_MAPEDIT_DebugFlag_Set(int value) { Debug_Flag = value != 0; }
void CNC_MAPEDIT_ScenWaypoint_Set(int idx, long long cell)
{
	if (idx >= 0 && idx < WAYPT_COUNT) Scen.Waypoint[idx] = (int)cell;
}
void CNC_MAPEDIT_NextObject_Set(int idx) { record.NextObjectIdx = idx; }
} /* extern "C" */
