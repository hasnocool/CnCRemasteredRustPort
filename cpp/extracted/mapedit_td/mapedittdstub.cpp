#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// mapedittdstub.cpp -- recorder definitions for TIBERIANDAWN/MAPEDIT.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapedittdstub.h"
#include <cstdio>
#include <cstring>

static MapeditTdStubRecord record;
static TechnoTypeClass TypeTable[64];
static UnitClass PooledObjects[8];
static HouseClass HouseTable[16];
static TriggerClass TriggerTable[8];
static KeyboardClass KeyboardInstance;
static GraphicViewPortClass LogicPageInstance;
static CCMessageBoxClass messageBox;
static RemapControlType GreenInstance;
static RemapControlType TanInstance;
static char SeenBuffStorage[8];
static char TextStringBuf[32];

HouseClass *PlayerPtr = 0;
BaseClass Base;
SelectedObjectsType CurrentObject;
MapClass Map;
CellClass CellTable[64];
TriggerClass *CellTriggers[64];
GraphicBufferClass HiddenPage;
GraphicViewPortClass *LogicPage = &LogicPageInstance;
KeyboardClass *_Kbd = &KeyboardInstance;
RemapControlType *CC_GREEN = &GreenInstance;
RemapControlType *CC_TAN = &TanInstance;
TickCountClass TickCount;
GadgetClass *MouseClass::Buttons = 0;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_GDI;
int ScenarioInit = 0;
int Frame = 0;
int UnknownKey = 0;
bool Debug_Map = false;
bool Debug_Flag = false;
bool Debug_Passable = false;
bool RunningAsDLL = false;
char ScenarioName[64] = "";
int MapCellX = 0;
int MapCellY = 0;
int MapCellWidth = 32;
int MapCellHeight = 32;


static long long hash_cstr(const char *s)
{
	unsigned long long h = 5381;
	if (s) for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
	return (long long)h;
}

static int pooled_index(ObjectClass *obj)
{
	if (!obj) return -1;
	long long off = (long long)((const char *)obj - (const char *)PooledObjects);
	long long sz = (long long)sizeof(UnitClass);
	if (off < 0 || off >= 8 * sz || off % sz != 0) return -2;
	return (int)(off / sz);
}

static int type_index(ObjectTypeClass const *obj)
{
	if (!obj) return -1;
	long long off = (long long)((const char *)obj - (const char *)TypeTable);
	long long sz = (long long)sizeof(TechnoTypeClass);
	if (off < 0 || off >= 64 * sz || off % sz != 0) return -2;
	return (int)(off / sz);
}

void *ObjectClass::operator new(size_t size)
{
	(void)size;
	record.ObjectDeleteCalls++;
	return PooledObjects;
}

void ObjectClass::operator delete(void *ptr)
{
	record.ObjectDeleteCalls++;
	record.LastDeletedIdx = pooled_index((ObjectClass *)ptr);
}

void ObjectClass::Select(void)
{
	record.SelectCalls++;
	record.LastSelectedIdx = Idx;
	CurrentObject.Add(this);
}

void ObjectClass::Unselect(void)
{
	record.UnselectCalls++;
	record.LastUnselectedIdx = Idx;
}

TechnoTypeClass &ObjectClass::Class_Of(void) { return *TypePtr; }

cnc_long ObjectClass::As_Target(void) { return 1000 + Idx; }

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

void ObjectClass::Move(int facing)
{
	record.MoveCalls++;
	record.LastMoveFacing = facing;
	record.LastMoveIdx = Idx;
}

void TechnoClass::Set_Mission(int mission) { Mission = mission; }

void InfantryClass::Clear_Occupy_Bit(COORDINATE coord)
{
	record.OccupyCalls++;
	record.LastOccupyCoord = (long long)coord;
}

void InfantryClass::Set_Occupy_Bit(COORDINATE coord)
{
	record.OccupyCalls++;
	record.LastOccupyCoord = (long long)coord;
}

HouseClass *HouseClass::As_Pointer(int house)
{
	record.HouseAsPointerCalls++;
	record.LastHouseArg = house;
	if (house < 0 || house >= record.HouseCount) return 0;
	return &HouseTable[house];
}

void HouseClass::Flag_Attach(CELL cell, bool attach)
{
	(void)attach;
	record.FlagAttachCalls++;
	record.LastFlagAttachCell = cell;
	record.FlagAttachUnit = 0;
}

void HouseClass::Flag_Attach(UnitClass *unit, bool attach)
{
	(void)attach;
	record.FlagAttachCalls++;
	record.LastFlagAttachCell = unit ? (int)unit->Coord : -1;
	record.FlagAttachUnit = unit ? unit->Idx : -1;
}

void HouseClass::Flag_Remove(cnc_long target, bool all)
{
	(void)target; (void)all;
	record.FlagRemoveCalls++;
}

bool BaseClass::Is_Node(BuildingClass *building)
{
	for (int i = 0; i < Nodes.Count_; i++)
		if (Nodes.Items[i].Building == building) return true;
	return false;
}

BaseNodeClass *BaseClass::Get_Node(BuildingClass *building)
{
	for (int i = 0; i < Nodes.Count_; i++)
		if (Nodes.Items[i].Building == building) return &Nodes.Items[i];
	return 0;
}

void BaseNodeList::Delete(BaseNodeClass &node)
{
	for (int i = 0; i < Count_; i++) {
		if (&Items[i] == &node) {
			for (int j = i; j + 1 < Count_; j++) Items[j] = Items[j + 1];
			Count_--;
			break;
		}
	}
}

CellClass &MapClass::operator[](CELL cell)
{
	if (cell < 0 || cell >= 64) cell = 0;
	return CellTable[cell];
}

ObjectClass *MapClass::Next_Object(ObjectClass *obj)
{
	int idx = pooled_index(obj);
	int next = (idx < 0 ? 0 : idx + 1);
	if (next >= 8) return 0;
	return &PooledObjects[next];
}

void GadgetClass::Turn_On(void) { OnOff = 1; }
void GadgetClass::Turn_Off(void) { OnOff = 0; }
void GadgetClass::Set_Selected_Index(int index) { SelectedIndex = index; }
void GadgetClass::Set_Value(int value) { Value = value; record.GaugeSetValueCalls++; record.LastGaugeValue = value; }
int GadgetClass::Get_Value(void) { return Value; }
void GadgetClass::Set_Direction(int dir) { Direction = dir; }
int GadgetClass::Get_Direction(void) { return Direction; }

ControlClass::ControlClass(int id, int x, int y, int w, int h, int flags, bool enabled)
{
	(void)x; (void)y; (void)w; (void)h; (void)flags; (void)enabled;
	Id = id;
	record.ControlCtorCalls++;
}

TextButtonClass::TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h)
{
	(void)text; (void)flags; (void)x; (void)y; (void)w; (void)h;
	Id = id;
	record.TextButtonCtorCalls++;
}

ListClass::ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: Count_(0)
{
	(void)x; (void)y; (void)w; (void)h; (void)flags; (void)up; (void)down;
	Id = id;
	record.ListCtorCalls++;
}

void ListClass::Add_Item(char const *item)
{
	record.AddItemCalls++;
	record.LastAddItemHash = hash_cstr(item);
	if (Count_ < 16) Items[Count_++] = item;
}

int ListClass::Current_Index(void)
{
	if (record.ListIndexOverride >= 0) return record.ListIndexOverride;
	return SelectedIndex;
}

GaugeClass::GaugeClass(int id, int x, int y, int w, int h)
{
	(void)x; (void)y; (void)w; (void)h;
	Id = id;
	record.GaugeCtorCalls++;
}

void GaugeClass::Set_Maximum(int maximum)
{
	record.GaugeSetMaximumCalls++;
	record.LastGaugeMaximum = maximum;
}

TriColorGaugeClass::TriColorGaugeClass(int id, int x, int y, int w, int h)
{
	(void)x; (void)y; (void)w; (void)h;
	Id = id;
	record.TriColorCtorCalls++;
}

void TriColorGaugeClass::Use_Thumb(bool use) { (void)use; record.ThumbCalls++; }
void TriColorGaugeClass::Set_Maximum(int maximum) { (void)maximum; record.GaugeSetMaximumCalls++; record.LastGaugeMaximum = maximum; }
void TriColorGaugeClass::Set_Red_Limit(int limit) { (void)limit; record.RedLimitCalls++; }
void TriColorGaugeClass::Set_Yellow_Limit(int limit) { (void)limit; record.YellowLimitCalls++; }

Dial8Class::Dial8Class(int id, int x, int y, int w, int h, DirType dir)
{
	(void)x; (void)y; (void)w; (void)h;
	Id = id;
	Direction = dir;
	record.DialCtorCalls++;
}

TextLabelClass::TextLabelClass(char *text, int x, int y, RemapControlType *fore, int flags)
{
	(void)text; (void)x; (void)y; (void)fore; (void)flags;
	record.TextLabelCtorCalls++;
}

TextLabelClass::TextLabelClass(char const *text, int x, int y, RemapControlType *fore, int flags)
{
	(void)text; (void)x; (void)y; (void)fore; (void)flags;
	record.TextLabelCtorCalls++;
}

void GraphicBufferClass::Clear(void) { record.HidClearCalls++; }

void GraphicViewPortClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	record.FillRectCalls++;
	record.LastFillX1 = x1; record.LastFillY1 = y1;
	record.LastFillX2 = x2; record.LastFillY2 = y2;
	record.LastFillColor = color;
}

bool KeyboardClass::Down(int key)
{
	(void)key;
	record.KeyboardDownCalls++;
	return record.KeyboardDownResult != 0;
}

cnc_long TickCountClass::Time(void) { return (cnc_long)record.TickValue; }

void MouseClass::One_Time(void) { record.MouseOneTimeCalls++; }
void MouseClass::Init_IO(void) { record.MouseInitIOCalls++; }

void MouseClass::AI(KeyNumType &input, int x, int y)
{
	(void)x; (void)y;
	record.MouseAICalls++;
	record.LastMouseAIInput = input;
}

void MouseClass::Draw_It(bool forced) { (void)forced; record.MouseDrawItCalls++; }
void MouseClass::Read_INI(char *buffer) { (void)buffer; record.MouseReadINICalls++; }
void MouseClass::Write_INI(char *buffer) { (void)buffer; record.MouseWriteINICalls++; }

bool MouseClass::Scroll_Map(DirType facing, int &distance, bool really)
{
	(void)facing; (void)distance; (void)really;
	record.MouseScrollMapCalls++;
	return true;
}

void MouseClass::Render(void) { record.RenderCalls++; }

void MouseClass::Unselect_All(void)
{
	record.UnselectAllCalls++;
	CurrentObject.Clear();
	for (int i = 0; i < 16; i++) CurrentObject.Items[i] = 0;
}

void MouseClass::Set_Tactical_Position(COORDINATE coord)
{
	record.SetTacticalCalls++;
	record.LastTacticalCoord = (long long)coord;
	TacticalCoord = coord;
}

void MouseClass::Set_Cursor_Pos(CELL cell)
{
	record.SetCursorPosCalls++;
	record.LastCursorPosCell = cell;
}

char const *MissionClass::Mission_Name(MissionType mission)
{
	record.MissionNameCalls++;
	static char const *Missions[MISSION_COUNT] = {
		"Sleep", "Attack", "Move", "Retreat", "Guard", "Sticky", "Enter",
		"Capture", "Harvest", "Area Guard", "Return", "Stop", "Ambush",
		"Hunt", "Timed Hunt", "Unload", "Sabotage", "Construction",
		"Selling", "Repair", "Rescue", "Missile",
	};
	if (mission == MISSION_NONE || mission < 0 || mission >= MISSION_COUNT) return "None";
	return Missions[mission];
}

CELL Click_Cell_Calc(int x, int y)
{
	(void)x; (void)y;
	record.ClickCellCalcCalls++;
	return record.ClickCellResult;
}

ObjectClass *Cell_Object(CELL cell, int x, int y)
{
	(void)cell; (void)x; (void)y;
	record.CellObjectCalls++;
	if (record.CellObjectResult < 0) return 0;
	return &PooledObjects[record.CellObjectResult];
}

COORDINATE Pixel_To_Coord(int x, int y) { (void)x; (void)y; return (COORDINATE)record.PixelCoordResult; }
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
	return (COORDINATE)record.ClosestResult;
}

void Set_Default_Mouse(int shape) { record.DefaultMouseCalls++; record.LastDefaultMouse = shape; }
void Override_Mouse_Shape(int shape) { record.OverrideMouseCalls++; record.LastOverrideMouse = shape; }
void Flag_To_Redraw(bool redraw) { (void)redraw; record.FlagRedrawCalls++; }
void Flag_Cell(CELL cell) { record.FlagCellCalls++; record.LastFlagCell = cell; }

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

int Do_Menu(char const **menus, bool hidden)
{
	(void)hidden;
	record.DoMenuCalls++;
	record.LastDoMenuHash = hash_cstr(menus && menus[0] ? menus[0] : "");
	if (record.DoMenuPos < record.DoMenuSeqLen) return record.DoMenuSeq[record.DoMenuPos++];
	return -1;
}

void Go_Editor(int value) { record.GoEditorCalls++; record.LastGoEditorValue = value; }
void Prog_End(void) { record.ProgEndCalls++; }

void Start_Scenario(char const *name)
{
	record.StartScenarioCalls++;
	std::snprintf(record.LastStartScenarioName, sizeof(record.LastStartScenarioName), "%s", name ? name : "");
}

int WWGetPrivateProfileInt(char const *section, char const *key, int def, char *buffer)
{
	(void)def; (void)buffer;
	record.WWGetProfileCalls++;
	record.LastWWGetSectionHash = hash_cstr(section);
	record.LastWWGetKeyHash = hash_cstr(key);
	return record.WWGetProfileResult;
}

int WWWritePrivateProfileInt(char const *section, char const *key, int value, char *buffer)
{
	(void)section; (void)key; (void)buffer;
	record.WWWriteProfileCalls++;
	record.LastWWWriteValue = value;
	return 1;
}

char const *Text_String(int text)
{
	record.TextStringCalls++;
	record.LastTextStringId = text;
	std::snprintf(TextStringBuf, sizeof(TextStringBuf), "TXT%d", text);
	return TextStringBuf;
}

cnc_long As_Target(CELL cell) { return (cnc_long)cell; }

void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Call_Back(void) { record.CallBackCalls++; }

static void fancy_record(long long text_hash, int x, int y, int back, int flags, long long quant)
{
	record.FancyCalls++;
	record.LastFancyTextHash = text_hash;
	record.LastFancyX = x;
	record.LastFancyY = y;
	record.LastFancyBack = back;
	record.LastFancyFlags = flags;
	record.LastFancyQuant = quant;
}

void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags)
{
	(void)fore;
	fancy_record(hash_cstr(text), x, y, back, flags, 0);
}

void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags, cnc_long quant)
{
	(void)fore;
	fancy_record(hash_cstr(text), x, y, back, flags, (long long)quant);
}

void const *Hires_Retrieve(char const *filename)
{
	(void)filename;
	return SeenBuffStorage;
}

int CCMessageBoxClass::Process(char const *message, int yes, int no)
{
	(void)yes; (void)no;
	record.MessageBoxCalls++;
	record.LastMessageHash = hash_cstr(message);
	return record.MessageBoxResult;
}

CCMessageBoxClass &CCMessageBox(void) { return messageBox; }

// --- recorder stubs for sibling-unit methods (mapedplc/mapeddlg/mapedtm) ---

int MapEditClass::Placement_Dialog(void) { record.StubPlacementDialogCalls++; return record.PlacementDialogResult; }
void MapEditClass::Start_Placement(void) { record.StubStartPlacementCalls++; }
int MapEditClass::Place_Object(void) { record.StubPlaceObjectCalls++; return record.PlaceObjectResult; }
void MapEditClass::Cancel_Placement(void) { record.StubCancelPlacementCalls++; }
void MapEditClass::Place_Next(void) { record.StubPlaceNextCalls++; }
void MapEditClass::Place_Prev(void) { record.StubPlacePrevCalls++; }
void MapEditClass::Place_Next_Category(void) { record.StubPlaceNextCategoryCalls++; }
void MapEditClass::Place_Prev_Category(void) { record.StubPlacePrevCategoryCalls++; }
void MapEditClass::Place_Home(void) { record.StubPlaceHomeCalls++; }
void MapEditClass::Toggle_House(void) { record.StubToggleHouseCalls++; }

void MapEditClass::Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id)
{
	(void)btnlist;
	record.SetHouseButtonsCalls++;
	record.LastHouseButtonsHouse = (int)house;
	record.LastHouseButtonsBase = base_id;
}

void MapEditClass::Start_Trigger_Placement(void) { record.StubStartTriggerPlacementCalls++; }
void MapEditClass::Stop_Trigger_Placement(void) { record.StubStopTriggerPlacementCalls++; }
void MapEditClass::Place_Trigger(void) { record.StubPlaceTriggerCalls++; }
void MapEditClass::Start_Base_Building(void) { record.StubStartBaseBuildingCalls++; }
void MapEditClass::Cancel_Base_Building(void) { record.StubCancelBaseBuildingCalls++; }
void MapEditClass::Build_Base_To(int percent) { record.StubBuildBaseToCalls++; record.LastBuildBasePercent = percent; }

int MapEditClass::New_Scenario(void) { record.StubNewScenarioCalls++; return record.NewScenarioResult; }
int MapEditClass::Load_Scenario(void) { record.StubLoadScenarioCalls++; return record.LoadScenarioResult; }
int MapEditClass::Save_Scenario(void) { record.StubSaveScenarioCalls++; return record.SaveScenarioResult; }

int MapEditClass::Size_Map(int x, int y, int w, int h)
{
	record.StubSizeMapCalls++;
	record.LastSizeMapX = x; record.LastSizeMapY = y;
	record.LastSizeMapW = w; record.LastSizeMapH = h;
	return record.SizeMapResult;
}

int MapEditClass::Scenario_Dialog(void) { record.StubScenarioDialogCalls++; return record.ScenarioDialogResult; }
void MapEditClass::Handle_Triggers(void) { record.StubHandleTriggersCalls++; }
int MapEditClass::Select_Trigger(void) { record.StubSelectTriggerCalls++; return record.SelectTriggerResult; }
int MapEditClass::Edit_Trigger(void) { record.StubEditTriggerCalls++; return record.EditTriggerResult; }
int MapEditClass::Import_Triggers(void) { record.StubImportTriggersCalls++; return record.ImportTriggersResult; }
int MapEditClass::Import_Teams(void) { record.StubImportTeamsCalls++; return record.ImportTeamsResult; }
void MapEditClass::Handle_Teams(char const *caption) { (void)caption; record.StubHandleTeamsCalls++; }
int MapEditClass::Select_Team(char const *caption) { (void)caption; record.StubSelectTeamCalls++; return record.SelectTeamResult; }
int MapEditClass::Edit_Team(void) { record.StubEditTeamCalls++; return record.EditTeamResult; }

int MapEditClass::Team_Members(HousesType house)
{
	record.StubTeamMembersCalls++;
	record.LastTeamMembersHouse = (int)house;
	return record.TeamMembersResult;
}

void MapEditClass::Draw_Member(TechnoTypeClass const *ptr, int index, int quant, HousesType house, int pic_x, int pic_y)
{
	(void)ptr; (void)index; (void)quant; (void)house; (void)pic_x; (void)pic_y;
	record.StubDrawMemberCalls++;
}

void MapEditClass::Build_Mission_List(int missioncount, void *missions, char (*missionbuf)[20], ListClass *list)
{
	(void)missioncount; (void)missions; (void)missionbuf; (void)list;
	record.StubBuildMissionListCalls++;
}

extern "C" {
MapeditTdStubRecord *CNC_MAPEDIT_TD_Record_Get(void) { return &record; }
void CNC_MAPEDIT_TD_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(TypeTable, 0, sizeof(TypeTable));
	memset(PooledObjects, 0, sizeof(PooledObjects));
	memset(HouseTable, 0, sizeof(HouseTable));
	memset(TriggerTable, 0, sizeof(TriggerTable));
	memset(CellTable, 0, sizeof(CellTable));
	memset(CellTriggers, 0, sizeof(CellTriggers));
	memset(&KeyboardInstance, 0, sizeof(KeyboardInstance));
	memset(&Base, 0, sizeof(Base));
	memset(&CurrentObject, 0, sizeof(CurrentObject));
	memset(ScenarioName, 0, sizeof(ScenarioName));
	for (int i = 0; i < 64; i++) {
		TypeTable[i].Idx = i;
		TypeTable[i].OwnableMask = 0x3;
	}
	for (int i = 0; i < 8; i++) PooledObjects[i].Idx = i;
	for (int i = 0; i < 16; i++) {
		HouseTable[i].Idx = i;
		HouseTable[i].FlagHome = -1;
	}
	for (int i = 0; i < 8; i++) TriggerTable[i].Idx = i;
	for (int i = 0; i < 64; i++) CellTable[i].Trigger = 0;
	PlayerPtr = 0;
	MouseClass::Buttons = 0;
	ScenPlayer = SCEN_PLAYER_GDI;
	ScenarioInit = 0;
	Frame = 0;
	UnknownKey = 0;
	Debug_Map = false;
	Debug_Flag = false;
	Debug_Passable = false;
	RunningAsDLL = false;
	MapCellX = 0; MapCellY = 0; MapCellWidth = 32; MapCellHeight = 32;
	record.HouseCount = 16;
	record.SpotFreeResult = 1;
	record.ClickCellResult = -1;
	record.CellObjectResult = -1;
	record.ListIndexOverride = -1;
	record.TickValue = 0;
}
void CNC_MAPEDIT_TD_Object_Set(int idx, int field, long long value)
{
	UnitClass *o = &PooledObjects[idx];
	switch (field) {
	case 0: o->IsTechnoFlag = value != 0; break;
	case 1: o->IsInfantryFlag = value != 0; break;
	case 2: o->RTTI = (int)value; break;
	case 3: o->Coord = (COORDINATE)value; break;
	case 4: o->Strength = (int)value; break;
	case 5: o->Mission = (int)value; break;
	case 6: o->HealthRatio = (int)value; break;
	case 7: o->OwnerHouse = (HousesType)value; break;
	case 8: o->TypePtr = &TypeTable[value]; break;
	case 9: o->Trigger = value < 0 ? 0 : &TriggerTable[value]; break;
	case 10: o->PrimaryFacing.Value = (int)value; break;
	case 11: o->House = value < 0 ? 0 : &HouseTable[value]; break;
	case 12: o->SecondaryFacing.Value = (int)value; break;
	default: break;
	}
}
void CNC_MAPEDIT_TD_Object_Name_Set(int idx, char const *name)
{
	(void)idx; (void)name;
}
void CNC_MAPEDIT_TD_Type_Set(int idx, int field, long long value)
{
	TechnoTypeClass *t = &TypeTable[idx];
	switch (field) {
	case 0: t->RTTI = (int)value; break;
	case 1: t->OwnableMask = (int)value; break;
	case 2: t->MaxStrength = (int)value; break;
	case 3: t->IsTurretEquipped = value != 0; break;
	case 4: t->Name = (int)value; break;
	default: break;
	}
}
void CNC_MAPEDIT_TD_TypeName_Set(int idx, char const *name)
{
	if (name && idx >= 0 && idx < 64)
		std::snprintf(TypeTable[idx].IniName, sizeof(TypeTable[idx].IniName), "%s", name);
}
void CNC_MAPEDIT_TD_Cell_Set(int cell, int field, long long value)
{
	CellClass *c = &CellTable[cell];
	switch (field) {
	case 0: c->IsWaypoint = (int)value; break;
	case 1: c->IsTrigger = (int)value; break;
	case 2: c->TType = (int)value; break;
	case 3: c->TIcon = (int)value; break;
	case 4: c->Overlay = (int)value; break;
	case 5: c->OverlayData = (int)value; break;
	case 6: c->Smudge = (int)value; break;
	case 7: c->Trigger = value < 0 ? 0 : &TriggerTable[value]; break;
	case 8: c->Occupier = value < 0 ? 0 : (ObjectClass *)&PooledObjects[value]; break;
	default: break;
	}
}
void CNC_MAPEDIT_TD_CellTrigger_Set(int cell, int tidx)
{
	CellTriggers[cell] = tidx < 0 ? 0 : &TriggerTable[tidx];
}
void CNC_MAPEDIT_TD_Trigger_Set(int idx, int attaches)
{
	(void)attaches;
	TriggerTable[idx].Idx = idx;
}
void CNC_MAPEDIT_TD_House_Set(int idx, int field, long long value)
{
	switch (field) {
	case 0: HouseTable[idx].FlagHome = (CELL)value; break;
	default: break;
	}
}
void CNC_MAPEDIT_TD_HouseCount_Set(int value) { record.HouseCount = value; }
void CNC_MAPEDIT_TD_BaseNode_Set(int pos, int pooled_idx, long long coord)
{
	if (pos < 0 || pos >= 4) return;
	Base.Nodes.Items[pos].Building = pooled_idx < 0 ? 0 : (BuildingClass *)&PooledObjects[pooled_idx];
	Base.Nodes.Items[pos].Coord = (COORDINATE)coord;
	if (pos + 1 > Base.Nodes.Count_) Base.Nodes.Count_ = pos + 1;
}
void CNC_MAPEDIT_TD_Mouse_Set(int x, int y)
{
	KeyboardInstance.MouseQX = x;
	KeyboardInstance.MouseQY = y;
}
void CNC_MAPEDIT_TD_Tick_Set(long long value) { record.TickValue = value; }
void CNC_MAPEDIT_TD_Frame_Set(int value) { Frame = value; }
void CNC_MAPEDIT_TD_UnknownKey_Set(int value) { UnknownKey = value; }
void CNC_MAPEDIT_TD_Debug_Set(int which, int value)
{
	if (which == 0) Debug_Map = value != 0;
	else if (which == 1) Debug_Flag = value != 0;
	else if (which == 2) Debug_Passable = value != 0;
}
void CNC_MAPEDIT_TD_ScenPlayer_Set(int value) { ScenPlayer = (ScenarioPlayerType)value; }
void CNC_MAPEDIT_TD_ScenarioInit_Set(int value) { ScenarioInit = value; }
void CNC_MAPEDIT_TD_DoMenu_Set(int pos, int result)
{
	if (pos >= 0 && pos < 16) {
		record.DoMenuSeq[pos] = result;
		if (pos + 1 > record.DoMenuSeqLen) record.DoMenuSeqLen = pos + 1;
	}
}
void CNC_MAPEDIT_TD_MessageBox_Set(int result) { record.MessageBoxResult = result; }
void CNC_MAPEDIT_TD_WWGetProfile_Set(int result) { record.WWGetProfileResult = result; }
void CNC_MAPEDIT_TD_KeyboardDown_Set(int result) { record.KeyboardDownResult = result; }
void CNC_MAPEDIT_TD_ClickCell_Set(int value) { record.ClickCellResult = value; }
void CNC_MAPEDIT_TD_CellObject_Set(int value) { record.CellObjectResult = value; }
void CNC_MAPEDIT_TD_PixelCoord_Set(long long value) { record.PixelCoordResult = value; }
void CNC_MAPEDIT_TD_SpotFree_Set(int result) { record.SpotFreeResult = result; }
void CNC_MAPEDIT_TD_ClosestSpot_Set(long long value) { record.ClosestResult = value; }
void CNC_MAPEDIT_TD_CanEnter_Set(int result) { record.CanEnterResult = result; }
void CNC_MAPEDIT_TD_ListIndex_Set(int value) { record.ListIndexOverride = value; }
void CNC_MAPEDIT_TD_MapCell_Set(int x, int y, int w, int h)
{
	MapCellX = x; MapCellY = y; MapCellWidth = w; MapCellHeight = h;
}
void CNC_MAPEDIT_TD_ScenarioName_Set(char const *name)
{
	std::snprintf(ScenarioName, sizeof(ScenarioName), "%s", name ? name : "");
}
void CNC_MAPEDIT_TD_Result_Set(int which, int result)
{
	switch (which) {
	case 0: record.PlacementDialogResult = result; break;
	case 1: record.PlaceObjectResult = result; break;
	case 2: record.NewScenarioResult = result; break;
	case 3: record.LoadScenarioResult = result; break;
	case 4: record.SaveScenarioResult = result; break;
	case 5: record.SizeMapResult = result; break;
	case 6: record.ScenarioDialogResult = result; break;
	case 7: record.SelectTriggerResult = result; break;
	case 8: record.EditTriggerResult = result; break;
	case 9: record.ImportTriggersResult = result; break;
	case 10: record.ImportTeamsResult = result; break;
	case 11: record.SelectTeamResult = result; break;
	case 12: record.EditTeamResult = result; break;
	case 13: record.TeamMembersResult = result; break;
	default: break;
	}
}
void CNC_MAPEDIT_TD_CurrentObject_Set(int idx, int count)
{
	CurrentObject.Count_ = 0;
	for (int i = 0; i < 16; i++) CurrentObject.Items[i] = 0;
	if (count > 0 && idx >= 0) {
		CurrentObject.Items[0] = &PooledObjects[idx];
		CurrentObject.Count_ = count;
	}
}
ObjectClass *CNC_MAPEDIT_TD_Pooled_Ptr(int idx) { return &PooledObjects[idx]; }
ObjectTypeClass *CNC_MAPEDIT_TD_Type_Ptr(int idx) { return &TypeTable[idx]; }
HouseClass *CNC_MAPEDIT_TD_House_Ptr(int idx) { return &HouseTable[idx]; }
} /* extern "C" */
