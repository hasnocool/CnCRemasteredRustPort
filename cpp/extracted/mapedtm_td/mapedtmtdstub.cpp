#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// mapedtmtdstub.cpp -- recorder definitions for TIBERIANDAWN/MAPEDTM.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapedtmtdstub.h"
#include <cstdio>
#include <cstring>

static MapedtmTdStubRecord record;
static TeamTypeClass TeamTable[64];
static TechnoTypeClass TypeTable[64];
static HouseTypeClass HouseTable[16];
static KeyboardClass KeyboardInstance;
static GraphicViewPortClass LogicPageInstance;
static CCMessageBoxClass messageBox;
static RemapControlType GreenInstance;
static RemapControlType TanInstance;
static char SeenBuffStorage[8];

TeamTypesClass TeamTypes;
GraphicBufferClass HiddenPage;
GraphicViewPortClass *LogicPage = &LogicPageInstance;
void *SeenBuff = SeenBuffStorage;
KeyboardClass *Keyboard = &KeyboardInstance;
RemapControlType *CC_GREEN = &GreenInstance;
RemapControlType *CC_TAN = &TanInstance;
TickCountClass TickCount;
SurfacesType AllSurfaces;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_GDI;
int WindowList[16][4];
int WinW = 640;
int WinH = 400;

static long long hash_cstr(const char *s)
{
	unsigned long long h = 5381;
	if (s) for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
	return (long long)h;
}

TeamTypeClass::TeamTypeClass(void)
	: Name(0), IsActive(false), IsRoundAbout(false), IsLearning(false),
	  IsSuicide(false), IsAutocreate(false), IsMercenary(false),
	  IsPrebuilt(true), IsReinforcable(true), IsTransient(false),
	  RecruitPriority(7), InitNum(0), MaxAllowed(0), Fear(0),
	  House(HOUSE_NONE), MissionCount(0), ClassCount(0)
{
	IniName[0] = '\0';
	for (int i = 0; i < MAX_TEAM_CLASSCOUNT; i++) {
		Class[i] = 0;
		DesiredNum[i] = 0;
	}
	for (int i = 0; i < MAX_TEAM_MISSIONS; i++) {
		MissionList[i].Mission = TMISSION_NONE;
		MissionList[i].Argument = 0;
	}
}

void *TeamTypeClass::operator new(size_t size) throw()
{
	record.NewCalls++;
	if (record.NewTeamFails) return 0;
	void *ptr = malloc(size);
	if (ptr) memset(ptr, 0, size);
	return ptr;
}

void TeamTypeClass::operator delete(void *ptr)
{
	record.DeleteCalls++;
	free(ptr);
}

void TeamTypeClass::Remove(void)
{
	record.RemoveCalls++;
	record.LastRemoveIdx = -1;
	IsActive = false;
	for (int i = 0; i < TeamTypes.Count_; i++) {
		if (TeamTypes.Items[i] == this) {
			record.LastRemoveIdx = i;
			for (int j = i; j + 1 < TeamTypes.Count_; j++)
				TeamTypes.Items[j] = TeamTypes.Items[j + 1];
			TeamTypes.Count_--;
			break;
		}
	}
}

void TeamTypeClass::Set_Name(char const *buf)
{
	record.SetNameCalls++;
	record.LastSetNameHash = hash_cstr(buf);
	strncpy(IniName, buf ? buf : "", sizeof(IniName));
	IniName[sizeof(IniName) - 1] = '\0';
}

char const *TeamTypeClass::Name_From_Mission(TeamMissionType mission)
{
	static char const *TMissions[TMISSION_COUNT] = {
		"Attack Base",
		"Attack Units",
		"Attack Civil.",
		"Rampage",
		"Defend Base",
		"Move",
		"Move to Cell",
		"Retreat",
		"Guard",
		"Loop",
		"Attack Tarcom",
		"Unload",
	};
	if (mission < 0 || mission >= TMISSION_COUNT) return "";
	return TMissions[mission];
}

void TechnoTypeClass::Display(int x, int y, int window, HousesType house) const
{
	record.DisplayCalls++;
	record.LastDisplayIdx = Idx;
	record.LastDisplayX = x;
	record.LastDisplayY = y;
	record.LastDisplayWindow = window;
	record.LastDisplayHouse = (int)house;
}

TechnoTypeClass const &InfantryTypeClass::As_Reference(int id)
{
	return TypeTable[id];
}
TechnoTypeClass const &AircraftTypeClass::As_Reference(int id)
{
	return TypeTable[INFANTRY_COUNT + id];
}
TechnoTypeClass const &UnitTypeClass::As_Reference(int id)
{
	return TypeTable[INFANTRY_COUNT + AIRCRAFT_COUNT + id];
}
HouseTypeClass const &HouseTypeClass::As_Reference(HousesType house)
{
	return HouseTable[house + 1];
}

ListClass::ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: Count_(0), SelectedIndex(0)
{
	(void)x; (void)y; (void)w; (void)h; (void)flags; (void)up; (void)down;
	Id = id;
	Tabs[0] = Tabs[1] = 0;
	record.ListCtorCalls++;
}

void ListClass::Add_Item(char const *item)
{
	record.AddItemCalls++;
	record.LastAddItemHash = hash_cstr(item);
	if (Count_ < 64) Items[Count_++] = item;
}

void ListClass::Remove_Item(char const *item)
{
	record.RemoveItemCalls++;
	record.LastRemovedItemHash = hash_cstr(item);
	for (int i = 0; i < Count_; i++) {
		if (Items[i] == item) {
			for (int j = i; j + 1 < Count_; j++) Items[j] = Items[j + 1];
			Count_--;
			break;
		}
	}
}

char const *ListClass::Get_Item(int index)
{
	record.GetItemCalls++;
	if (index < 0 || index >= Count_) return "";
	return Items[index];
}

int ListClass::Current_Index(void)
{
	if (Id == 100 && record.TeamListIndex >= 0) return record.TeamListIndex;
	if (Id == 122 && record.Mission1Index >= 0) return record.Mission1Index;
	if (Id == 123 && record.Mission2Index >= 0) return record.Mission2Index;
	return SelectedIndex;
}

void ListClass::Set_Selected_Index(int index)
{
	SelectedIndex = index;
}

void ListClass::Set_Tabs(int *tabs)
{
	record.SetTabsCalls++;
	Tabs[0] = tabs[0];
	Tabs[1] = tabs[1];
	record.LastTabs[0] = tabs[0];
	record.LastTabs[1] = tabs[1];
	record.LastTabs[2] = 0;
	record.LastTabs[3] = 0;
}

TextButtonClass::TextButtonClass(int id, int text, int flags, int x, int y, int w, int h)
	: ButtonId(id), TextId(text), TextHash(0), X(x), Y(y), W(w), H(h)
{
	(void)flags;
	record.TextButtonCtorCalls++;
}

TextButtonClass::TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h)
	: ButtonId(id), TextId(-1), TextHash(hash_cstr(text)), X(x), Y(y), W(w), H(h)
{
	(void)flags;
	record.TextButtonCtorCalls++;
}

TextButtonClass::TextButtonClass(int id, char const *text, int flags, int x, int y, int w)
	: ButtonId(id), TextId(-1), TextHash(hash_cstr(text)), X(x), Y(y), W(w), H(0)
{
	(void)flags;
	record.TextButtonCtorCalls++;
}

EditClass::EditClass(int id, char *buf, int len, int flags, int x, int y, int w, int h, int kind)
	: ButtonId(id), Kind(kind), MaxLen(len), X(x), Y(y), W(w), H(h)
{
	(void)buf; (void)flags;
	record.EditCtorCalls++;
}

void EditClass::Set_Text(char const *text, int maxlen)
{
	record.EditSetTextCalls++;
	record.LastEditSetTextId = ButtonId;
	record.LastEditSetTextHash = hash_cstr(text);
	record.LastEditSetTextLen = maxlen;
}

void GadgetClass::Turn_On(void) { OnOff = 1; record.TurnOnCalls++; }
void GadgetClass::Turn_Off(void) { OnOff = 0; record.TurnOffCalls++; }
void GadgetClass::Draw_All(void) { record.DrawAllCalls++; }

KeyNumType GadgetClass::Input(void)
{
	record.InputCalls++;
	if (record.InputPos < record.InputSeqLen)
		return record.InputSeq[record.InputPos++];
	return KN_ESC;
}

void GadgetClass::Add_Tail(GadgetClass &gadget)
{
	(void)gadget;
	record.AddTailCalls++;
}

void GraphicBufferClass::Clear(void) { record.HidClearCalls++; }
void MouseClass::Render(void) { record.RenderCalls++; }
cnc_long TickCountClass::Time(void) { return (cnc_long)record.TickValue; }

void GraphicViewPortClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	record.FillRectCalls++;
	record.LastFillX1 = x1; record.LastFillY1 = y1;
	record.LastFillX2 = x2; record.LastFillY2 = y2;
	record.LastFillColor = color;
}

int Get_Mouse_X(void) { return Keyboard->MouseQX; }
int Get_Mouse_Y(void) { return Keyboard->MouseQY; }

void *Set_Logic_Page(void *page)
{
	(void)page;
	record.SetLogicPageCalls++;
	return SeenBuff;
}

static void fancy_record(long long text_hash, int x, int y, int back, int flags, int quant)
{
	record.FancyCalls++;
	record.LastFancyTextHash = text_hash;
	record.LastFancyX = x;
	record.LastFancyY = y;
	record.LastFancyBack = back;
	record.LastFancyFlags = flags;
	record.LastFancyQuant = quant;
}

void Fancy_Text_Print(int text, int x, int y, RemapControlType *fore, int back, int flags)
{
	(void)fore;
	fancy_record(text, x, y, back, flags, 0);
}

void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags)
{
	(void)fore;
	fancy_record(hash_cstr(text), x, y, back, flags, 0);
}

void Fancy_Text_Print(char const *text, int x, int y, RemapControlType *fore, int back, int flags, int quant)
{
	(void)fore;
	fancy_record(hash_cstr(text), x, y, back, flags, quant);
}

void Dialog_Box(int x, int y, int w, int h)
{
	record.DialogBoxCalls++;
	record.LastBoxX = x; record.LastBoxY = y; record.LastBoxW = w; record.LastBoxH = h;
}

void Draw_Caption(int text, int x, int y, int w)
{
	(void)x; (void)y; (void)w;
	record.DrawCaptionCalls++;
	record.LastCaptionText = text;
}

void Draw_Box(int x, int y, int w, int h, int style, bool filled)
{
	(void)filled;
	record.DrawBoxCalls++;
	record.LastDrawBoxX = x; record.LastDrawBoxY = y;
	record.LastDrawBoxW = w; record.LastDrawBoxH = h;
	record.LastDrawBoxStyle = style;
}

void Change_Window(int window)
{
	record.ChangeWindowCalls++;
	record.LastChangeWindow = window;
}

void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Call_Back(void) { record.CallBackCalls++; }

void Flag_To_Redraw(bool redraw)
{
	(void)redraw;
	record.FlagRedrawCalls++;
}

void const *Hires_Retrieve(char const *filename)
{
	record.HiresCalls++;
	record.LastHiresHash = hash_cstr(filename);
	return SeenBuffStorage;
}

void CCMessageBoxClass::Process(char const *message)
{
	record.MessageBoxCalls++;
	std::snprintf(record.LastMessage, sizeof(record.LastMessage), "%s", message ? message : "");
}

CCMessageBoxClass &CCMessageBox(void) { return messageBox; }

bool MapEditClass::Verify_House(HousesType house, ObjectTypeClass const *objtype)
{
	record.VerifyHouseCalls++;
	record.LastVerifyHouse = (int)house;
	if (!objtype) {
		record.LastVerifyObjIdx = -1;
	} else {
		long long off = (long long)((const char *)objtype - (const char *)TypeTable);
		long long sz = (long long)sizeof(TechnoTypeClass);
		record.LastVerifyObjIdx = (off >= 0 && off < 64 * sz && off % sz == 0) ? (int)(off / sz) : -2;
	}
	return record.VerifyHouseResult != 0;
}

void MapEditClass::Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id)
{
	(void)btnlist;
	record.SetHouseButtonsCalls++;
	record.LastHouseButtonsHouse = (int)house;
	record.LastHouseButtonsBase = base_id;
}

extern "C" {
MapedtmTdStubRecord *CNC_MAPEDTM_TD_Record_Get(void) { return &record; }
void CNC_MAPEDTM_TD_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(TeamTable, 0, sizeof(TeamTable));
	memset(TypeTable, 0, sizeof(TypeTable));
	memset(HouseTable, 0, sizeof(HouseTable));
	memset(&KeyboardInstance, 0, sizeof(KeyboardInstance));
	memset(WindowList, 0, sizeof(WindowList));
	for (int i = 0; i < 64; i++) {
		TeamTable[i].IsActive = true;
		TeamTable[i].RecruitPriority = 7;
		TeamTable[i].IsPrebuilt = true;
		TeamTable[i].IsReinforcable = true;
		TeamTable[i].House = HOUSE_NONE;
	}
	for (int i = 0; i < 64; i++) TypeTable[i].Idx = i;
	{
		const char *suffixes[12] = {"", "GDI", "NOD", "NEU", "JP", "M1", "M2", "M3", "M4", "M5", "M6", ""};
		for (int i = 0; i < 12; i++) std::snprintf(HouseTable[i].Suffix, sizeof(HouseTable[i].Suffix), "%s", suffixes[i]);
	}
	TeamTypes.Count_ = 0;
	for (int i = 0; i < 64; i++) TeamTypes.Items[i] = 0;
	WinW = 640;
	WinH = 400;
	record.TickValue = 0;
	record.VerifyHouseResult = 1;
	record.TeamListIndex = -1;
	record.Mission1Index = -1;
	record.Mission2Index = -1;
	record.LastRemoveIdx = -1;
	AllSurfaces.SurfacesRestored = false;
	ScenPlayer = SCEN_PLAYER_GDI;
}
void CNC_MAPEDTM_TD_NewFails_Set(int value) { record.NewTeamFails = value; }
void CNC_MAPEDTM_TD_Input_Set(int index, int keynum)
{
	if (index >= 0 && index < 32) {
		record.InputSeq[index] = keynum;
		if (index + 1 > record.InputSeqLen) record.InputSeqLen = index + 1;
	}
}
void CNC_MAPEDTM_TD_Input_Clear(void)
{
	record.InputSeqLen = 0;
	record.InputPos = 0;
}
void CNC_MAPEDTM_TD_Tick_Set(cnc_long value)
{
	record.TickValue = value;
}
void CNC_MAPEDTM_TD_Mouse_Set(int x, int y)
{
	KeyboardInstance.MouseQX = x;
	KeyboardInstance.MouseQY = y;
}
void CNC_MAPEDTM_TD_Win_Set(int w, int h) { WinW = w; WinH = h; }
void CNC_MAPEDTM_TD_VerifyHouse_Set(int result) { record.VerifyHouseResult = result; }
void CNC_MAPEDTM_TD_ListIndex_Set(int which, int idx)
{
	if (which == 0) record.TeamListIndex = idx;
	else if (which == 1) record.Mission1Index = idx;
	else if (which == 2) record.Mission2Index = idx;
}
void CNC_MAPEDTM_TD_Surfaces_Set(int value) { AllSurfaces.SurfacesRestored = value != 0; }
void CNC_MAPEDTM_TD_ScenPlayer_Set(int value) { ScenPlayer = (ScenarioPlayerType)value; }
static void team_register(int idx)
{
	if (idx + 1 > TeamTypes.Count_) {
		TeamTypes.Count_ = idx + 1;
		TeamTypes.Items[idx] = &TeamTable[idx];
	}
}
void CNC_MAPEDTM_TD_Team_Set(int idx, int field, long long value)
{
	TeamTypeClass *t = &TeamTable[idx];
	switch (field) {
	case 0: t->IsActive = value != 0; break;
	case 1: t->ClassCount = (int)value; break;
	case 2: t->Class[0] = &TypeTable[value]; break;
	case 3: t->DesiredNum[0] = (int)value; break;
	case 4: t->Class[1] = &TypeTable[value]; break;
	case 5: t->DesiredNum[1] = (int)value; break;
	case 6: t->Class[2] = &TypeTable[value]; break;
	case 7: t->DesiredNum[2] = (int)value; break;
	case 8: t->Class[3] = &TypeTable[value]; break;
	case 9: t->DesiredNum[3] = (int)value; break;
	case 10: t->Class[4] = &TypeTable[value]; break;
	case 11: t->DesiredNum[4] = (int)value; break;
	case 12: t->RecruitPriority = (int)value; break;
	case 13: t->MaxAllowed = (int)value; break;
	case 14: t->InitNum = (int)value; break;
	case 15: t->Fear = (int)value; break;
	case 16: t->House = (HousesType)value; break;
	case 17: t->MissionCount = (int)value; break;
	case 18: t->IsRoundAbout = value != 0; break;
	case 19: t->IsLearning = value != 0; break;
	case 20: t->IsSuicide = value != 0; break;
	case 21: t->IsAutocreate = value != 0; break;
	case 22: t->IsMercenary = value != 0; break;
	case 23: t->IsPrebuilt = value != 0; break;
	case 24: t->IsReinforcable = value != 0; break;
	default: {
		int mi = (field - 25) / 2;
		if (mi >= 0 && mi < 20) {
			if (((field - 25) % 2) == 0) t->MissionList[mi].Mission = (TeamMissionType)value;
			else t->MissionList[mi].Argument = (int)value;
		}
		break;
	}
	}
	team_register(idx);
}
void CNC_MAPEDTM_TD_TeamName_Set(int idx, char const *name)
{
	if (name) std::snprintf(TeamTable[idx].IniName, sizeof(TeamTable[idx].IniName), "%s", name);
	team_register(idx);
}
long long CNC_MAPEDTM_TD_Team_Get(int idx, int field)
{
	TeamTypeClass *t = &TeamTable[idx];
	switch (field) {
	case 0: return t->IsActive ? 1 : 0;
	case 1: return t->ClassCount;
	case 2: return t->Class[0] ? t->Class[0]->Idx : -1;
	case 3: return t->DesiredNum[0];
	case 4: return t->Class[1] ? t->Class[1]->Idx : -1;
	case 5: return t->DesiredNum[1];
	case 6: return t->Class[2] ? t->Class[2]->Idx : -1;
	case 7: return t->DesiredNum[2];
	case 8: return t->Class[3] ? t->Class[3]->Idx : -1;
	case 9: return t->DesiredNum[3];
	case 10: return t->Class[4] ? t->Class[4]->Idx : -1;
	case 11: return t->DesiredNum[4];
	case 12: return t->RecruitPriority;
	case 13: return t->MaxAllowed;
	case 14: return t->InitNum;
	case 15: return t->Fear;
	case 16: return (int)t->House;
	case 17: return t->MissionCount;
	case 18: return t->IsRoundAbout ? 1 : 0;
	case 19: return t->IsLearning ? 1 : 0;
	case 20: return t->IsSuicide ? 1 : 0;
	case 21: return t->IsAutocreate ? 1 : 0;
	case 22: return t->IsMercenary ? 1 : 0;
	case 23: return t->IsPrebuilt ? 1 : 0;
	case 24: return t->IsReinforcable ? 1 : 0;
	default: {
		int mi = (field - 25) / 2;
		if (mi >= 0 && mi < 20) {
			if (((field - 25) % 2) == 0) return (int)t->MissionList[mi].Mission;
			return t->MissionList[mi].Argument;
		}
		return 0;
	}
	}
}
TeamTypeClass *CNC_MAPEDTM_TD_Team_Ptr(int idx) { return &TeamTable[idx]; }
void CNC_MAPEDTM_TD_TypeName_Set(int global_idx, char const *name)
{
	if (name && global_idx >= 0 && global_idx < 64) {
		std::snprintf(TypeTable[global_idx].IniName, sizeof(TypeTable[global_idx].IniName), "%s", name);
		TypeTable[global_idx].Name = global_idx;
	}
}
} /* extern "C" */
