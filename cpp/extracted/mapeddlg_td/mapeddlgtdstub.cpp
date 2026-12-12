#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// mapeddlgtdstub.cpp -- recorder definitions for TIBERIANDAWN/MAPEDDLG.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapeddlgtdstub.h"
#include <cstdio>
#include <cstring>

static MapeddlgTdStubRecord record;
static HouseTypeClass HouseTypeTable[16];
static HouseClass *HousePtrs[16];
static HouseClass HouseTable[16];
static TriggerClass TriggerTable[16];
static TeamTypeClass TeamTable[16];
static ObjectClass ObjectTable[8];
static TerrainClass TerrainTable[8];
static TerrainTypeClass TerrainTypeTable[8];
static TemplateTypeClass TemplateTable[16];
static KeyboardClass KeyboardInstance;
static GraphicViewPortClass LogicPageInstance;
static CCMessageBoxClass messageBox;
static char SeenBuffStorage[8];
static char IniText[8192];
static TDFile FileInstance;
static char FancyTextBuf[64];

HouseClass *PlayerPtr = 0;
TriggersClass Triggers;
CellClass CellTable[MAP_CELL_TOTAL];
DynamicVectorClass<TriggerClass *> HouseTriggers[16];
GraphicBufferClass HiddenPage;
GraphicViewPortClass *LogicPage = &LogicPageInstance;
void *SeenBuff = SeenBuffStorage;
KeyboardClass *_Kbd = &KeyboardInstance;
RemapControlType ColorRemaps[16];
GroundInfo Ground[LAND_COUNT];
PaletteClass GamePalette;
BaseClass Base;
TheaterType Theater = THEATER_TEMPERATE;
int BuildLevel = 0;
int MPlayerLocalID = 0;
int MPlayerCount = 0;
SurfacesType AllSurfaces;
int ScenarioInit = 0;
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

HouseClass::HouseClass(HousesType house)
	: Idx((int)house), Class(&HouseTypeTable[house + 1]), IsHuman(false), Credits(0), Edge(SOURCE_NONE)
{
	record.HouseCtorCalls++;
	record.LastHouseCtorIdx = (int)house;
	HousePtrs[house + 1] = this;
}

HouseClass *HouseClass::As_Pointer(HousesType house)
{
	record.HouseAsPointerCalls++;
	record.LastHouseArg = (int)house;
	if (house < HOUSE_FIRST || house >= HOUSE_COUNT) return 0;
	return HousePtrs[house + 1];
}

HouseTypeClass const &HouseTypeClass::As_Reference(HousesType house)
{
	return HouseTypeTable[house + 1];
}

HousesType HouseTypeClass::From_Name(char const *name)
{
	if (!name) return HOUSE_NONE;
	for (int i = 0; i < 16; i++) {
		if (HouseTypeTable[i].Suffix[0] && strcmp(HouseTypeTable[i].Suffix, name) == 0)
			return (HousesType)(i - 1);
		if (HouseTypeTable[i].IniName[0] && strcmp(HouseTypeTable[i].IniName, name) == 0)
			return (HousesType)(i - 1);
	}
	return HOUSE_NONE;
}

TriggerClass::TriggerClass(void)
	: Idx(0), Event(EVENT_NONE), Action(ACTION_NONE), Data(0),
	  House(HOUSE_NONE), Team(0), IsPersistant(VOLATILE)
{
	IniName[0] = '\0';
}

void *TriggerClass::operator new(size_t size) throw()
{
	record.NewCalls++;
	if (record.NewTriggerFails) return 0;
	void *ptr = malloc(size);
	if (ptr) memset(ptr, 0, size);
	return ptr;
}

void TriggerClass::operator delete(void *ptr)
{
	record.DeleteCalls++;
	if (!ptr) return;
	long long off = (long long)((const char *)ptr - (const char *)TriggerTable);
	long long sz = (long long)sizeof(TriggerClass);
	if (off >= 0 && off < 16 * sz && off % sz == 0) return;
	free(ptr);
}

void TriggerClass::Set_Name(char const *name)
{
	std::snprintf(IniName, sizeof(IniName), "%s", name ? name : "");
}

void TriggerClass::Remove(void)
{
	record.RemoveTriggerCalls++;
	for (int i = 0; i < Triggers.Count_; i++) {
		if (Triggers.Items[i] == this) {
			for (int j = i; j + 1 < Triggers.Count_; j++) Triggers.Items[j] = Triggers.Items[j + 1];
			Triggers.Count_--;
			break;
		}
	}
}

void TriggerClass::Fill_In(char *name, char *entry)
{
	(void)entry;
	record.FillInCalls++;
	record.LastFillInNameHash = hash_cstr(name);
	if (name) std::snprintf(IniName, sizeof(IniName), "%s", name);
	House = (HousesType)record.FillInHouse;
	Event = (EventType)record.FillInEvent;
	Action = (ActionType)record.FillInAction;
}

static char const *EventNames[EVENT_COUNT] = {"Event0", "Credits", "Time", "Unused"};
static char const *ActionNames[TriggerClass::ACTION_COUNT] = {"Action0", "Action1", "Action2", "Action3", "Action4"};

char const *TriggerClass::Name_From_Event(EventType event)
{
	record.NameFromEventCalls++;
	if (event < 0 || event >= EVENT_COUNT) return "";
	return EventNames[event];
}

char const *TriggerClass::Name_From_Action(ActionType action)
{
	record.NameFromActionCalls++;
	if (action < 0 || action >= ACTION_COUNT) return "";
	return ActionNames[action];
}

EventType TriggerClass::Event_From_Name(char const *name)
{
	record.EventFromNameCalls++;
	if (!name) return EVENT_NONE;
	for (int i = 0; i < EVENT_COUNT; i++)
		if (strcmp(EventNames[i], name) == 0) return (EventType)i;
	return EVENT_NONE;
}

bool TriggerClass::Event_Need_Data(EventType event)
{
	if (event < 0 || event >= 31) return false;
	return (record.EventNeedDataMask & (1 << event)) != 0;
}

bool TriggerClass::Event_Need_House(EventType event)
{
	if (event < 0 || event >= 31) return false;
	return (record.EventNeedHouseMask & (1 << event)) != 0;
}

bool TriggerClass::Event_Need_Object(EventType event)
{
	if (event < 0 || event >= 31) return false;
	return (record.EventNeedObjectMask & (1 << event)) != 0;
}

bool TriggerClass::Action_Need_Team(ActionType action)
{
	if (action < 0 || action >= 31) return false;
	return (record.ActionNeedTeamMask & (1 << action)) != 0;
}

void TeamTypeClass::Fill_In(char *name, char *entry)
{
	(void)entry;
	record.FillInCalls++;
	record.LastFillInNameHash = hash_cstr(name);
	if (name) std::snprintf(IniName, sizeof(IniName), "%s", name);
}

template<class T>
void DynamicVectorClass<T>::Clear(void)
{
	record.DynVecClearCalls++;
	Count_ = 0;
}

template class DynamicVectorClass<char *>;
template class DynamicVectorClass<TriggerClass *>;

void TerrainClass::operator delete(void *ptr)
{
	record.TerrainDeleteCalls++;
	if (ptr) {
		long long off = (long long)((const char *)ptr - (const char *)TerrainTable);
		long long sz = (long long)sizeof(TerrainClass);
		record.LastDeletedTerrainIdx = (off >= 0 && off < 8 * sz && off % sz == 0) ? (int)(off / sz) : -2;
	} else {
		record.LastDeletedTerrainIdx = -1;
	}
}

TemplateTypeClass const &TemplateTypeClass::As_Reference(int id)
{
	record.TemplateAsRefCalls++;
	if (id < 0 || id >= 16) id = 0;
	return TemplateTable[id];
}

void Init_Theater(TheaterType theater)
{
	record.InitTheaterCalls++;
	record.LastInitTheater = (int)theater;
}

void TerrainTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void TemplateTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void OverlayTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void UnitTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void InfantryTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void BuildingTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void BulletTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void AnimTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void AircraftTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void SmudgeTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }

CellClass &MapClass::operator[](CELL cell)
{
	if (cell < 0 || cell >= MAP_CELL_TOTAL) cell = 0;
	return CellTable[cell];
}

void GadgetClass::Turn_On(void) { OnOff = 1; record.TurnOnCalls++; }
void GadgetClass::Turn_Off(void) { OnOff = 0; record.TurnOffCalls++; }
void GadgetClass::Zap(void) { record.ZapCalls++; }
void GadgetClass::Flag_List_To_Redraw(void) { record.FlagListRedrawCalls++; }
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

TextButtonClass::TextButtonClass(int id, int text, int flags, int x, int y, int w, int h)
	: ButtonId(id), TextId(text), TextHash(0)
{
	(void)flags;
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.TextButtonCtorCalls++;
}

TextButtonClass::TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h)
	: ButtonId(id), TextId(-1), TextHash(hash_cstr(text))
{
	(void)flags;
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.TextButtonCtorCalls++;
}

EditClass::EditClass(int id, char *buf, int len, int flags, int x, int y, int w, int h, int kind)
	: ButtonId(id), Kind(kind), Buf(buf)
{
	(void)len; (void)flags;
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.EditCtorCalls++;
}

void EditClass::Set_Text(char const *text, int maxlen)
{
	record.SetTextCalls++;
	(void)maxlen;
	if (Buf && text && Buf != text) std::snprintf(Buf, 64, "%s", text);
}

char const *EditClass::Get_Text(void)
{
	record.GetTextCalls++;
	return Buf ? Buf : "";
}

ListClass::ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: Count_(0), SelectedIndex(0)
{
	(void)flags; (void)up; (void)down;
	Id = id; X = x; Y = y; Width = w; Height = h;
	Tabs[0] = Tabs[1] = Tabs[2] = Tabs[3] = 0;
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
	if (record.ListIndexOverride >= 0) return record.ListIndexOverride;
	return SelectedIndex;
}

void ListClass::Set_Selected_Index(int index)
{
	SelectedIndex = index;
	record.SetSelectedIndexCalls++;
	record.LastSelectedIndex = index;
}

void ListClass::Set_Tabs(int *tabs)
{
	record.SetTabsCalls++;
	for (int i = 0; i < 2; i++) {
		Tabs[i] = tabs[i];
		record.LastTabs[i] = tabs[i];
	}
	record.LastTabs[2] = 0;
	record.LastTabs[3] = 0;
}

CheckListClass::CheckListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: Count_(0), SelectedIndex(0), CheckedMask(0)
{
	(void)flags; (void)up; (void)down;
	Id = id; X = x; Y = y; Width = w; Height = h;
	Tabs[0] = Tabs[1] = Tabs[2] = Tabs[3] = 0;
	record.CheckListCtorCalls++;
}

void CheckListClass::Add_Item(char const *item)
{
	record.AddItemCalls++;
	record.LastAddItemHash = hash_cstr(item);
	if (Count_ < 32) Items[Count_++] = item;
}

void CheckListClass::Remove_Item(char const *item)
{
	record.RemoveItemCalls++;
	for (int i = 0; i < Count_; i++) {
		if (Items[i] == item) {
			for (int j = i; j + 1 < Count_; j++) Items[j] = Items[j + 1];
			Count_--;
			break;
		}
	}
}

char const *CheckListClass::Get_Item(int index)
{
	record.GetItemCalls++;
	if (index < 0 || index >= Count_) return "";
	return Items[index];
}

void CheckListClass::Check_Item(int index, bool check)
{
	record.CheckItemCalls++;
	if (check) CheckedMask |= (1 << index);
	else CheckedMask &= ~(1 << index);
}

bool CheckListClass::Is_Checked(int index)
{
	record.IsCheckedCalls++;
	if (record.CheckedMaskOverride >= 0)
		return (record.CheckedMaskOverride & (1 << index)) != 0;
	return (CheckedMask & (1 << index)) != 0;
}

void CheckListClass::Set_Selected_Index(int index)
{
	SelectedIndex = index;
	record.SetSelectedIndexCalls++;
	record.LastSelectedIndex = index;
}

void CheckListClass::Set_Tabs(int *tabs)
{
	record.SetTabsCalls++;
	for (int i = 0; i < 2; i++) {
		Tabs[i] = tabs[i];
		record.LastTabs[i] = tabs[i];
	}
	record.LastTabs[2] = 0;
	record.LastTabs[3] = 0;
}

void GraphicBufferClass::Clear(void) { record.HidClearCalls++; }
void MouseClass::Render(void) { record.RenderCalls++; }

void MouseClass::Set_Tactical_Position(COORDINATE coord)
{
	record.SetTacticalCalls++;
	record.LastTacticalCoord = (long long)coord;
	TacticalCoord = coord;
}

bool GraphicViewPortClass::Lock(void) { record.LockCalls++; return true; }
void GraphicViewPortClass::Unlock(void) { record.UnlockCalls++; }

void GraphicViewPortClass::Fill_Rect(int x1, int y1, int x2, int y2, int color)
{
	record.FillRectCalls++;
	record.LastFillX1 = x1; record.LastFillY1 = y1;
	record.LastFillX2 = x2; record.LastFillY2 = y2;
	record.LastFillColor = color;
}

void GraphicViewPortClass::Draw_Rect(int x1, int y1, int x2, int y2, int color)
{
	record.DrawRectCalls++;
	record.LastRectX1 = x1; record.LastRectY1 = y1;
	record.LastRectX2 = x2; record.LastRectY2 = y2;
	record.LastRectColor = color;
}

void GraphicViewPortClass::Put_Pixel(int x, int y, int color)
{
	record.PutPixelCalls++;
	record.LastPutPixelX = x; record.LastPutPixelY = y; record.LastPutPixelColor = color;
}

void GraphicViewPortClass::Draw_Line(int x1, int y1, int x2, int y2, int color)
{
	(void)x1; (void)y1; (void)x2; (void)y2; (void)color;
	record.DrawLineCalls++;
}

int Get_Mouse_X(void) { return _Kbd->MouseQX; }
int Get_Mouse_Y(void) { return _Kbd->MouseQY; }

void *Set_Logic_Page(void *page)
{
	(void)page;
	record.SetLogicPageCalls++;
	return SeenBuff;
}

void Fancy_Text_Print(char const *text, int x, int y, int fore, int back, int flags)
{
	record.FancyCalls++;
	record.LastFancyTextHash = hash_cstr(text);
	record.LastFancyX = x;
	record.LastFancyY = y;
	record.LastFancyFore = fore;
	record.LastFancyBack = back;
	record.LastFancyFlags = flags;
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

void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Call_Back(void) { record.CallBackCalls++; }
void Flag_To_Redraw(bool redraw) { (void)redraw; record.FlagRedrawCalls++; }
void Flag_Cell(CELL cell) { record.FlagCellCalls++; record.LastFlagCell = cell; }

void Clear_Scenario(void) { record.ClearScenarioCalls++; }
void Init_Clear(void) { record.InitClearCalls++; }
void Fill_In_Data(void) { record.FillInDataCalls++; }
void Set_Palette(PaletteClass &palette) { (void)palette; record.SetPaletteCalls++; }

int Read_Scenario_Ini(char const *name)
{
	record.ReadIniCalls++;
	record.LastReadIniHash = hash_cstr(name);
	return record.ReadIniResult;
}

void Write_Scenario_Ini(char const *name)
{
	record.WriteIniCalls++;
	record.LastWriteIniHash = hash_cstr(name);
}

static char player_letter(ScenarioPlayerType player)
{
	switch (player) {
	case SCEN_PLAYER_GDI: return 'G';
	case SCEN_PLAYER_NOD: return 'N';
	case SCEN_PLAYER_JP: return 'J';
	case SCEN_PLAYER_MPLAYER: return 'M';
	default: return 'G';
	}
}

void Set_Scenario_Name(char *buffer, int scen_num, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	record.SetScenarioNameCalls++;
	record.LastSetScenNum = scen_num;
	record.LastSetScenPlayer = (int)player;
	record.LastSetScenDir = (int)dir;
	record.LastSetScenVar = (int)var;
	if (buffer) {
		std::snprintf(buffer, 64, "SC%c%02d%c%c.INI",
			player_letter(player), scen_num,
			var >= 0 && var < 26 ? 'A' + (char)var : 'A',
			dir == SCEN_DIR_EAST ? 'E' : 'W');
	}
}

void const *Hires_Retrieve(char const *filename)
{
	(void)filename;
	return SeenBuffStorage;
}

void CCMessageBoxClass::Process(char const *message)
{
	record.MessageBoxCalls++;
	std::snprintf(record.LastMessage, sizeof(record.LastMessage), "%s", message ? message : "");
}

int CCMessageBoxClass::Process(char const *message, int yes, int no)
{
	(void)yes; (void)no;
	record.MessageBoxCalls++;
	std::snprintf(record.LastMessage, sizeof(record.LastMessage), "%s", message ? message : "");
	return record.MessageBoxResult;
}

CCMessageBoxClass &CCMessageBox(void) { return messageBox; }

int Build_MPlayerID(int count, HousesType house)
{
	record.BuildMPlayerIDCalls++;
	record.LastBuildMPlayerArg = count;
	(void)house;
	return record.BuildMPlayerIDResult;
}

void MapEditClass::Handle_Teams(char const *caption)
{
	(void)caption;
	record.HandleTeamsCalls++;
}

void MapEditClass::Set_House_Buttons(HousesType house, GadgetClass *btnlist, int base_id)
{
	(void)btnlist;
	record.SetHouseButtonsCalls++;
	record.LastHouseButtonsHouse = (int)house;
	record.LastHouseButtonsBase = base_id;
}

char const *CCFileClass::Set_Name(char const *name)
{
	record.LastFileNameHash = hash_cstr(name);
	std::snprintf(NameBuf, sizeof(NameBuf), "%s", name ? name : "");
	return NameBuf;
}

bool CCFileClass::Is_Available(void) { return record.FileAvailableResult != 0; }

int CCFileClass::Read(void *buffer, int size)
{
	record.FileReadCalls++;
	if (!buffer || size <= 0) return 0;
	std::snprintf((char *)buffer, (size_t)size, "%s", IniText);
	return (int)strlen(IniText);
}

void CCFileClass::Close(void) { record.FileCloseCalls++; }

FILE *td_fopen(char const *name, char const *mode)
{
	(void)name; (void)mode;
	record.FopenCalls++;
	record.LastFileNameHash = hash_cstr(name);
	return record.FopenResult ? (FILE *)&FileInstance : 0;
}

int td_fclose(FILE *fp)
{
	(void)fp;
	record.FcloseCalls++;
	return 0;
}

// Minimal INI reader over the scripted buffer: finds [section], then
// either enumerates keys (key==NULL: double-null-terminated list) or
// copies the value for `key`. Returns chars written (excluding NUL).
int WWGetPrivateProfileString(char const *section, char const *key, char const *def,
	char *out, int size, char const *inibuf)
{
	record.IniGetStringCalls++;
	if (!out || size <= 0 || !inibuf) return 0;
	out[0] = '\0';
	if (!section) section = "";
	const char *p = inibuf;
	// Find section header.
	char secbuf[128];
	std::snprintf(secbuf, sizeof(secbuf), "[%s]", section);
	const char *sec = strstr(p, secbuf);
	if (!sec) {
		if (def) std::snprintf(out, (size_t)size, "%s", def);
		return (int)strlen(out);
	}
	p = sec + strlen(secbuf);
	if (!key) {
		int written = 0;
		while (*p) {
			const char *line_end = strchr(p, '\n');
			if (!line_end) line_end = p + strlen(p);
			const char *eq = NULL;
			for (const char *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
			if (eq) {
				const char *ks = p;
				while (ks < eq && (*ks == ' ' || *ks == '\t' || *ks == '\r')) ks++;
				const char *ke = eq;
				while (ke > ks && (ke[-1] == ' ' || ke[-1] == '\t' || ke[-1] == '\r')) ke--;
				int klen = (int)(ke - ks);
				if (written + klen + 1 < size) {
					memcpy(out + written, ks, (size_t)klen);
					written += klen;
					out[written++] = '\0';
				}
			}
			if (*line_end == '\n') {
				p = line_end + 1;
				if (*p == '[') break;
			} else break;
		}
		if (written < size) out[written] = '\0';
		return written;
	}
	while (*p) {
		const char *line_end = strchr(p, '\n');
		if (!line_end) line_end = p + strlen(p);
		if (p < line_end && *p == '[') break;
		const char *eq = NULL;
		for (const char *q = p; q < line_end; q++) if (*q == '=') { eq = q; break; }
		if (eq) {
			const char *ks = p;
			while (ks < eq && (*ks == ' ' || *ks == '\t' || *ks == '\r')) ks++;
			const char *ke = eq;
			while (ke > ks && (ke[-1] == ' ' || ke[-1] == '\t' || ke[-1] == '\r')) ke--;
			int klen = (int)(ke - ks);
			if ((int)strlen(key) == klen && strncmp(ks, key, (size_t)klen) == 0) {
				const char *vs = eq + 1;
				while (vs < line_end && (*vs == ' ' || *vs == '\t')) vs++;
				const char *ve = line_end;
				while (ve > vs && (ve[-1] == ' ' || ve[-1] == '\t' || ve[-1] == '\r')) ve--;
				int vlen = (int)(ve - vs);
				if (vlen >= size) vlen = size - 1;
				memcpy(out, vs, (size_t)vlen);
				out[vlen] = '\0';
				return vlen;
			}
		}
		if (*line_end == '\n') p = line_end + 1;
		else break;
	}
	if (def) std::snprintf(out, (size_t)size, "%s", def);
	return (int)strlen(out);
}

extern "C" {
MapeddlgTdStubRecord *CNC_MAPEDDLG_TD_Record_Get(void) { return &record; }
void CNC_MAPEDDLG_TD_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(HouseTypeTable, 0, sizeof(HouseTypeTable));
	memset(HousePtrs, 0, sizeof(HousePtrs));
	memset(HouseTable, 0, sizeof(HouseTable));
	memset(TriggerTable, 0, sizeof(TriggerTable));
	memset(TeamTable, 0, sizeof(TeamTable));
	memset(ObjectTable, 0, sizeof(ObjectTable));
	memset(TerrainTable, 0, sizeof(TerrainTable));
	memset(TerrainTypeTable, 0, sizeof(TerrainTypeTable));
	memset(TemplateTable, 0, sizeof(TemplateTable));
	memset(CellTable, 0, sizeof(CellTable));
	memset(&KeyboardInstance, 0, sizeof(KeyboardInstance));
	memset(HouseTriggers, 0, sizeof(HouseTriggers));
	memset(IniText, 0, sizeof(IniText));
	for (int i = 0; i < 16; i++) HouseTable[i].Idx = i;
	for (int i = 0; i < 16; i++) HouseTypeTable[i].House = (HousesType)(i - 1);
	for (int i = 0; i < 16; i++) TriggerTable[i].Idx = i;
	for (int i = 0; i < 16; i++) TeamTable[i].Idx = i;
	for (int i = 0; i < 8; i++) ObjectTable[i].Idx = i;
	for (int i = 0; i < 8; i++) TerrainTable[i].Idx = i;
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		CellTable[i].TType = TEMPLATE_NONE;
		CellTable[i].TIcon = 0;
		CellTable[i].IsWaypoint = 0;
		CellTable[i].LandTypeVal = 0;
		CellTable[i].Occupier = 0;
		CellTable[i].Terrain = 0;
	}
	for (int i = 0; i < LAND_COUNT; i++) Ground[i].Color = 10 + i;
	PlayerPtr = 0;
	Triggers.Count_ = 0;
	for (int i = 0; i < 16; i++) Triggers.Items[i] = 0;
	Theater = THEATER_TEMPERATE;
	BuildLevel = 0;
	MPlayerLocalID = 0;
	MPlayerCount = 0;
	ScenarioInit = 0;
	MapCellX = 0; MapCellY = 0; MapCellWidth = 32; MapCellHeight = 32;
	AllSurfaces.SurfacesRestored = false;
	Base.House = HOUSE_NONE;
	record.ReadIniResult = 1;
	record.FileAvailableResult = 1;
	record.ListIndexOverride = -1;
	record.CheckedMaskOverride = -1;
	record.EventNeedObjectMask = 0x7FFFFFFF;
}
void CNC_MAPEDDLG_TD_NewTriggerFails_Set(int value) { record.NewTriggerFails = value; }
void CNC_MAPEDDLG_TD_FillIn_Set(int house, int event, int action)
{
	record.FillInHouse = house;
	record.FillInEvent = event;
	record.FillInAction = action;
}
void CNC_MAPEDDLG_TD_NeedMask_Set(int which, int mask)
{
	if (which == 0) record.EventNeedDataMask = mask;
	else if (which == 1) record.EventNeedHouseMask = mask;
	else if (which == 2) record.EventNeedObjectMask = mask;
	else if (which == 3) record.ActionNeedTeamMask = mask;
}
void CNC_MAPEDDLG_TD_Input_Set(int index, int keynum)
{
	if (index >= 0 && index < 32) {
		record.InputSeq[index] = keynum;
		if (index + 1 > record.InputSeqLen) record.InputSeqLen = index + 1;
	}
}
void CNC_MAPEDDLG_TD_Input_Clear(void) { record.InputSeqLen = 0; record.InputPos = 0; }
void CNC_MAPEDDLG_TD_Mouse_Set(int x, int y) { KeyboardInstance.MouseQX = x; KeyboardInstance.MouseQY = y; }
void CNC_MAPEDDLG_TD_MessageBox_Set(int result) { record.MessageBoxResult = result; }
void CNC_MAPEDDLG_TD_ReadIni_Set(int result) { record.ReadIniResult = result; }
void CNC_MAPEDDLG_TD_ListIndex_Set(int value) { record.ListIndexOverride = value; }
void CNC_MAPEDDLG_TD_Scen_Set(int field, long long value)
{
	(void)field; (void)value;
}
void CNC_MAPEDDLG_TD_ScenName_Set(char const *name)
{
	(void)name;
}
void CNC_MAPEDDLG_TD_House_Set(int idx, int field, long long value)
{
	HouseClass *h = &HouseTable[idx];
	switch (field) {
	case 0: h->Class = &HouseTypeTable[value + 1]; break;
	case 1: h->IsHuman = value != 0; break;
	case 2: h->Credits = (cnc_long)value; break;
	case 3: h->Edge = (SourceType)value; break;
	default: break;
	}
	HousePtrs[idx] = h;
}
void CNC_MAPEDDLG_TD_HouseName_Set(int idx, char const *name)
{
	if (name && idx >= 0 && idx < 16) std::snprintf(HouseTypeTable[idx].IniName, sizeof(HouseTypeTable[idx].IniName), "%s", name);
}
void CNC_MAPEDDLG_TD_Trigger_Set(int idx, int field, long long value)
{
	TriggerClass *t = &TriggerTable[idx];
	switch (field) {
	case 0: t->Event = (EventType)value; break;
	case 1: t->Action = (TriggerClass::ActionType)value; break;
	case 2: t->Data = (cnc_long)value; break;
	case 3: t->House = (HousesType)value; break;
	case 4: t->Team = value < 0 ? 0 : &TeamTable[value]; break;
	case 5: t->IsPersistant = (TriggerClass::PersistantType)value; break;
	default: break;
	}
	if (idx + 1 > Triggers.Count_) {
		Triggers.Count_ = idx + 1;
		Triggers.Items[idx] = t;
	}
}
void CNC_MAPEDDLG_TD_TriggerName_Set(int idx, char const *name)
{
	if (name && idx >= 0 && idx < 16) std::snprintf(TriggerTable[idx].IniName, sizeof(TriggerTable[idx].IniName), "%s", name);
	if (idx + 1 > Triggers.Count_) {
		Triggers.Count_ = idx + 1;
		Triggers.Items[idx] = &TriggerTable[idx];
	}
}
void CNC_MAPEDDLG_TD_Cell_Set(int cell, int field, long long value)
{
	CellClass *c = &CellTable[cell];
	switch (field) {
	case 0: c->TType = (int)value; break;
	case 1: c->TIcon = (int)value; break;
	case 2: c->IsWaypoint = (int)value; break;
	case 3: c->LandTypeVal = (int)value; break;
	case 4: c->Occupier = value < 0 ? 0 : &ObjectTable[value]; break;
	case 5: c->Terrain = value < 0 ? 0 : &TerrainTable[value]; break;
	default: break;
	}
}
void CNC_MAPEDDLG_TD_Object_Set(int idx, int field, long long value)
{
	if (field == 0) ObjectTable[idx].OwnerHouse = (HousesType)value;
}
void CNC_MAPEDDLG_TD_Terrain_Set(int idx, int field, long long value)
{
	if (field == 0) TerrainTable[idx].Class = value < 0 ? 0 : &TerrainTypeTable[value];
	else if (field == 1) TerrainTypeTable[idx].Theater = (unsigned char)value;
}
void CNC_MAPEDDLG_TD_Template_Set(int idx, int theater_mask)
{
	if (idx >= 0 && idx < 16) TemplateTable[idx].Theater = (unsigned char)theater_mask;
}
void CNC_MAPEDDLG_TD_FileAvailable_Set(int result) { record.FileAvailableResult = result; }
void CNC_MAPEDDLG_TD_Fopen_Set(int result) { record.FopenResult = result; }
void CNC_MAPEDDLG_TD_Ini_Set(char const *text) { std::snprintf(IniText, sizeof(IniText), "%s", text ? text : ""); }
void CNC_MAPEDDLG_TD_BuildMPlayerID_Set(int result) { record.BuildMPlayerIDResult = result; }
void CNC_MAPEDDLG_TD_CheckedMask_Set(int mask) { record.CheckedMaskOverride = mask; }
void CNC_MAPEDDLG_TD_Surfaces_Set(int value) { AllSurfaces.SurfacesRestored = value != 0; record.SurfacesSet = value; }
void CNC_MAPEDDLG_TD_SetCurTeam(int idx)
{
	(void)idx;
}
void CNC_MAPEDDLG_TD_SetPlayerPtr(int idx)
{
	PlayerPtr = idx < 0 ? 0 : &HouseTable[idx];
}
TriggerClass *CNC_MAPEDDLG_TD_Trigger_Ptr(int idx) { return &TriggerTable[idx]; }
TeamTypeClass *CNC_MAPEDDLG_TD_Team_Ptr(int idx) { return &TeamTable[idx]; }
ObjectClass *CNC_MAPEDDLG_TD_Object_Ptr(int idx) { return &ObjectTable[idx]; }
HouseClass *CNC_MAPEDDLG_TD_House_Ptr(int idx) { return &HouseTable[idx]; }
} /* extern "C" */
