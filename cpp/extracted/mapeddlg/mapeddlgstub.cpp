#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// mapeddlgstub.cpp -- recorder definitions for REDALERT/MAPEDDLG.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapeddlgstub.h"
#include <cstdio>
#include <cstring>

static MapeddlgStubRecord record;
static HouseTypeClass HouseTypeTable[16];
static HouseClass *HousePtrs[16];
static HouseClass HouseTable[16];
static TriggerTypeClass TriggerTable[16];
static ObjectClass ObjectTable[8];
static TerrainClass TerrainTable[8];
static TemplateTypeClass TemplateTable[16];
static TerrainTypeClass TerrainTypeTable[8];
static KeyboardClass KeyboardInstance;
static GraphicViewPortClass LogicPageInstance;
static WWMessageBoxClass messageBox;
static RemapControlType SchemeInstance;
static char SeenBuffStorage[8];
static char ThemeNameBuf[32];

HouseClass *PlayerPtr = 0;
TriggerTypesClass TriggerTypes;
CellClass CellTable[MAP_CELL_TOTAL];
ScenarioClass Scen;
SessionClass Session;
PaletteClass GamePalette;
BaseClass Base;
GraphicBufferClass HidPage;
GraphicViewPortClass *LogicPage = &LogicPageInstance;
void *SeenBuff = SeenBuffStorage;
KeyboardClass *Keyboard = &KeyboardInstance;
RemapControlType ColorRemaps[16];
TheaterType LastTheater = THEATER_NONE;
TheaterInfo Theaters[THEATER_COUNT];
ThemeClass Theme;
RulesInfo Rule;
int GroundColor[LAND_COUNT] = {10, 11, 12, 13, 14, 15, 16, 17};
char const *VQName[VQ_COUNT] = {"vqa0", "vqa1", "vqa2"};
char const *SourceName[4] = {"North", "East", "South", "West"};
VQType v = 0;
HousesType h = 0;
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
	: Idx((int)house), Class(&HouseTypeTable[house + 1]), IsHuman(false),
	  IsPlayerControl(false), Allies(0), RemapColor(0)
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

TriggerTypeClass::TriggerTypeClass(void) : Idx(0)
{
	IniName[0] = '\0';
}

void *TriggerTypeClass::operator new(size_t size) throw()
{
	record.NewCalls++;
	if (record.NewTriggerFails) return 0;
	void *ptr = malloc(size);
	if (ptr) memset(ptr, 0, size);
	return ptr;
}

void TriggerTypeClass::operator delete(void *ptr)
{
	record.DeleteCalls++;
	if (!ptr) return;
	long long off = (long long)((const char *)ptr - (const char *)TriggerTable);
	long long sz = (long long)sizeof(TriggerTypeClass);
	if (off >= 0 && off < 16 * sz && off % sz == 0) return; // pooled table entry
	free(ptr);
}

bool TriggerTypeClass::Edit(void)
{
	record.EditTriggerCalls++;
	record.LastEditTriggerIdx = Idx;
	return record.EditTriggerResult != 0;
}

cnc_long TriggerTypeClass::As_Target(void) { return 2000 + Idx; }
int TriggerTypeClass::Attaches_To(void) { return record.AttachesResult; }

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

char const *ThemeClass::Full_Name(ThemeType theme)
{
	std::snprintf(ThemeNameBuf, sizeof(ThemeNameBuf), "Theme%d", (int)theme);
	return ThemeNameBuf;
}

void Init_Theater(TheaterType theater)
{
	record.InitTheaterCalls++;
	record.LastInitTheater = (int)theater;
}

void Reset_Theater_Shapes(void) { record.ResetTheaterShapesCalls++; }
void TerrainTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void TemplateTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void OverlayTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void UnitTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void InfantryTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void BuildingTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void BulletTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void AnimTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void AircraftTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void VesselTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }
void SmudgeTypeClass::Init(TheaterType theater) { (void)theater; record.TypeInitCalls++; }

CellClass &MapClass::operator[](CELL cell)
{
	if (cell < 0 || cell >= MAP_CELL_TOTAL) cell = 0;
	return CellTable[cell];
}

static char player_letter(ScenarioPlayerType player)
{
	switch (player) {
	case SCEN_PLAYER_SPAIN: return 'G';
	case SCEN_PLAYER_GREECE: return 'G';
	case SCEN_PLAYER_USSR: return 'U';
	case SCEN_PLAYER_MPLAYER: return 'M';
	default: return 'U';
	}
}

void ScenarioClass::Set_Scenario_Name(int scen_num, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	record.SetScenarioNameCalls++;
	record.LastSetScenNum = scen_num;
	record.LastSetScenPlayer = (int)player;
	record.LastSetScenDir = (int)dir;
	record.LastSetScenVar = (int)var;
	Scenario = scen_num;
	std::snprintf(ScenarioName, sizeof(ScenarioName), "SC%c%02d%c%c.INI",
		player_letter(player), scen_num,
		var >= 0 && var < 26 ? 'A' + (char)var : 'A',
		dir == SCEN_DIR_EAST ? 'E' : 'W');
}

void Disect_Scenario_Name(char const *name, int &scen_num, ScenarioPlayerType &player, ScenarioDirType &dir, ScenarioVarType &var)
{
	record.DisectCalls++;
	scen_num = 0;
	player = SCEN_PLAYER_USSR;
	dir = SCEN_DIR_WEST;
	var = SCEN_VAR_A;
	if (!name) return;
	if (name[2] == 'G') player = SCEN_PLAYER_GREECE;
	else if (name[2] == 'S') player = SCEN_PLAYER_SPAIN;
	else if (name[2] == 'M') player = SCEN_PLAYER_MPLAYER;
	else if (name[2] == 'U') player = SCEN_PLAYER_USSR;
	scen_num = atoi(name + 3);
	if (name[5] >= 'A' && name[5] <= 'D') var = (ScenarioVarType)(name[5] - 'A');
	if (name[6] == 'E') dir = SCEN_DIR_EAST;
}

void Clear_Vector(PlayerListClass *list)
{
	record.ClearVectorCalls++;
	if (list) list->Count_ = 0;
}

void PaletteClass::Set(void) { record.GamePaletteSetCalls++; }

void Clear_Scenario(void) { record.ClearScenarioCalls++; }
void Fill_In_Data(void) { record.FillInDataCalls++; }

int Read_Scenario_INI(char const *name)
{
	record.ReadScenarioINICalls++;
	record.LastReadScenarioHash = hash_cstr(name);
	return record.ReadScenarioResult;
}

void Write_Scenario_INI(char const *name)
{
	record.WriteScenarioINICalls++;
	record.LastWriteScenarioHash = hash_cstr(name);
}

void GadgetClass::Turn_On(void) { OnOff = 1; record.TurnOnCalls++; }
void GadgetClass::Turn_Off(void) { OnOff = 0; record.TurnOffCalls++; }
void GadgetClass::Flag_List_To_Redraw(void) { record.FlagListRedrawCalls++; }
void GadgetClass::Draw_All(void) { record.DrawAllCalls++; }
void GadgetClass::Draw_All(bool forced) { (void)forced; record.DrawAllCalls++; }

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

RemapControlType *GadgetClass::Get_Color_Scheme(void) { return &SchemeInstance; }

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

TextButtonClass::TextButtonClass(int id, char const *text, int flags, int x, int y, int w)
	: ButtonId(id), TextId(-1), TextHash(hash_cstr(text))
{
	(void)flags;
	Id = id; X = x; Y = y; Width = w; Height = 0;
	record.TextButtonCtorCalls++;
}

EditClass::EditClass(int id, char *buf, int len, int flags, int x, int y, int w, int h, int kind)
	: ButtonId(id), Kind(kind), Buf(buf)
{
	(void)len; (void)flags;
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.EditCtorCalls++;
}

EditClass::EditClass(int id, char *buf, int len, int flags, int x, int y, int w)
	: ButtonId(id), Kind(0), Buf(buf)
{
	(void)len; (void)flags;
	Id = id; X = x; Y = y; Width = w; Height = 0;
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
	record.ListCtorCalls++;
}

void ListClass::Add_Item(char const *item)
{
	record.AddItemCalls++;
	record.LastAddItemHash = hash_cstr(item);
	if (Count_ < 32) Items[Count_++] = item;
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

DropListClass::DropListClass(int id, char *textbuf, int maxlen, int flags, int x, int y, int w, int h, void const *up, void const *down)
	: Count_(0), SelectedIndex(0)
{
	(void)textbuf; (void)maxlen; (void)flags; (void)up; (void)down;
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.DropListCtorCalls++;
}

void DropListClass::Add_Item(char const *item)
{
	record.AddItemCalls++;
	record.LastAddItemHash = hash_cstr(item);
	if (Count_ < 64) Items[Count_++] = item;
}

int DropListClass::Current_Index(void)
{
	if (record.ListIndexOverride >= 0) return record.ListIndexOverride;
	return SelectedIndex;
}

void DropListClass::Set_Selected_Index(int index)
{
	SelectedIndex = index;
	record.SetSelectedIndexCalls++;
	record.LastSelectedIndex = index;
}

void DropListClass::Collapse(void) { record.CollapseCalls++; }

CheckBoxClass::CheckBoxClass(int id, int x, int y) : IsOn(false)
{
	Id = id; X = x; Y = y;
	record.CheckBoxCtorCalls++;
}

void CheckBoxClass::Turn_On(void) { IsOn = true; record.TurnOnCalls++; }
void CheckBoxClass::Turn_Off(void) { IsOn = false; record.TurnOffCalls++; }

CheckListClass::CheckListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: Count_(0), SelectedIndex(0), CheckedMask(0)
{
	(void)flags; (void)up; (void)down;
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.CheckListCtorCalls++;
}

void CheckListClass::Add_Item(char const *item)
{
	record.AddItemCalls++;
	record.LastAddItemHash = hash_cstr(item);
	if (Count_ < 16) Items[Count_++] = item;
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
	return (CheckedMask & (1 << index)) != 0;
}

void CheckListClass::Set_Selected_Index(int index)
{
	SelectedIndex = index;
	record.SetSelectedIndexCalls++;
	record.LastSelectedIndex = index;
}

SliderClass::SliderClass(int id, int x, int y, int w, int h) : Value(0), Maximum(0)
{
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.SliderCtorCalls++;
}

void SliderClass::Set_Maximum(int maximum) { Maximum = maximum; record.SliderSetMaximumCalls++; record.LastSliderMaximum = maximum; }
void SliderClass::Set_Value(int value) { Value = value; record.SliderSetValueCalls++; record.LastSliderValue = value; }
int SliderClass::Get_Value(void) { return Value; }

StaticButtonClass::StaticButtonClass(int id, char const *text, int flags, int x, int y)
{
	(void)text; (void)flags;
	Id = id; X = x; Y = y;
	record.StaticButtonCtorCalls++;
}

void StaticButtonClass::Set_Text(char const *text) { (void)text; record.SetTextCalls++; }
void StaticButtonClass::Draw_Me(void) { record.DrawMeCalls++; }

template<class T>
TListClass<T>::TListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: Count_(0), SelectedIndex(0)
{
	(void)flags; (void)up; (void)down;
	Id = id; X = x; Y = y; Width = w; Height = h;
	record.TListCtorCalls++;
}

template<class T>
void TListClass<T>::Add_Item(T item)
{
	record.AddItemCalls++;
	record.LastAddItemHash = item.Ptr ? hash_cstr(item.Ptr->IniName) : 0;
	if (Count_ < 16) Items[Count_++] = item;
}

template<class T>
void TListClass<T>::Set_Selected_Index(int index)
{
	SelectedIndex = index;
	record.SetSelectedIndexCalls++;
	record.LastSelectedIndex = index;
}

template<class T>
void TListClass<T>::Set_Selected_Index(TriggerTypeClass *trigger)
{
	SelectedIndex = 0;
	for (int i = 0; i < Count_; i++) {
		if (Items[i].Ptr == trigger) {
			SelectedIndex = i;
			break;
		}
	}
	record.SetSelectedIndexCalls++;
	record.LastSelectedIndex = SelectedIndex;
}

template<class T>
T &TListClass<T>::Current_Item(void)
{
	if (SelectedIndex < 0 || SelectedIndex >= Count_) SelectedIndex = 0;
	return Items[SelectedIndex];
}

template class TListClass<CCPtr<TriggerTypeClass> >;

void PNBubble_Sort(CCPtr<TriggerTypeClass> *arr, int count)
{
	record.SortCalls++;
	for (int i = 0; i < count; i++) {
		for (int j = 0; j + 1 < count - i; j++) {
			const char *a = arr[j].Ptr ? arr[j].Ptr->IniName : "";
			const char *b = arr[j + 1].Ptr ? arr[j + 1].Ptr->IniName : "";
			if (strcmp(a, b) > 0) {
				CCPtr<TriggerTypeClass> tmp = arr[j];
				arr[j] = arr[j + 1];
				arr[j + 1] = tmp;
			}
		}
	}
}

void GraphicBufferClass::Clear(void) { record.HidClearCalls++; }
void MouseClass::Render(void) { record.RenderCalls++; }

void MouseClass::Set_Tactical_Position(COORDINATE coord)
{
	record.SetTacticalCalls++;
	record.LastTacticalCoord = (long long)coord;
	TacticalCoord = coord;
}

bool GraphicViewPortClass::Lock(void) { record.LockCalls++; return record.LogicLockResult != 0; }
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

void Plain_Text_Print(char const *text, int x, int y, int fore, int back, int flags)
{
	record.PlainTextCalls++;
	record.LastPlainTextHash = hash_cstr(text);
	record.LastPlainX = x; record.LastPlainY = y;
	record.LastPlainFore = fore;
	(void)back; (void)flags;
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
	record.LastCaptionHash = text;
}

void Draw_Caption(char const *text, int x, int y, int w)
{
	(void)x; (void)y; (void)w;
	record.DrawCaptionCalls++;
	record.LastCaptionHash = hash_cstr(text);
}

void Hide_Mouse(void) { record.HideMouseCalls++; }
void Show_Mouse(void) { record.ShowMouseCalls++; }
void Call_Back(void) { record.CallBackCalls++; }
void Flag_To_Redraw(bool redraw) { (void)redraw; record.FlagRedrawCalls++; }
void Flag_Cell(CELL cell) { record.FlagCellCalls++; record.LastFlagCell = cell; }

void Detach_This_From_All(cnc_long target, bool all)
{
	(void)all;
	record.DetachAllCalls++;
	record.LastDetachTarget = (long long)target;
}

void WWMessageBoxClass::Process(char const *message)
{
	record.MessageBoxCalls++;
	std::snprintf(record.LastMessage, sizeof(record.LastMessage), "%s", message ? message : "");
}

WWMessageBoxClass &WWMessageBox(void) { return messageBox; }

void const *MFCD::Retrieve(char const *filename)
{
	record.MFCDCalls++;
	record.LastMFCDHash = hash_cstr(filename);
	return SeenBuffStorage;
}

extern "C" {
MapeddlgStubRecord *CNC_MAPEDDLG_Record_Get(void) { return &record; }
void CNC_MAPEDDLG_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(HouseTypeTable, 0, sizeof(HouseTypeTable));
	memset(HousePtrs, 0, sizeof(HousePtrs));
	memset(HouseTable, 0, sizeof(HouseTable));
	memset(TriggerTable, 0, sizeof(TriggerTable));
	memset(ObjectTable, 0, sizeof(ObjectTable));
	memset(TerrainTable, 0, sizeof(TerrainTable));
	memset(TemplateTable, 0, sizeof(TemplateTable));
	memset(CellTable, 0, sizeof(CellTable));
	memset(&KeyboardInstance, 0, sizeof(KeyboardInstance));
	memset(&Scen, 0, sizeof(Scen));
	memset(&Session, 0, sizeof(Session));
	memset(Theaters, 0, sizeof(Theaters));
	for (int i = 0; i < 16; i++) HouseTable[i].Idx = i;
	for (int i = 0; i < 16; i++) HouseTypeTable[i].House = (HousesType)(i - 1);
	for (int i = 0; i < 16; i++) TriggerTable[i].Idx = i;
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
	PlayerPtr = 0;
	TriggerTypes.Count_ = 0;
	for (int i = 0; i < 16; i++) TriggerTypes.Items[i] = 0;
	Scen.Theater = THEATER_TEMPERATE;
	Scen.TransitTheme = THEME_NONE;
	for (int i = 0; i < WAYPT_COUNT; i++) Scen.Waypoint[i] = -1;
	Base.House = HOUSE_NONE;
	LastTheater = THEATER_NONE;
	ScenarioInit = 0;
	MapCellX = 0; MapCellY = 0; MapCellWidth = 32; MapCellHeight = 32;
	Rule.MaxIQ = 4;
	record.LogicLockResult = 1;
	record.ReadScenarioResult = 1;
	record.AttachesResult = 3;
	record.ListIndexOverride = -1;
	record.EditTriggerResult = 1;
}
void CNC_MAPEDDLG_NewTriggerFails_Set(int value) { record.NewTriggerFails = value; }
void CNC_MAPEDDLG_EditTrigger_Set(int result) { record.EditTriggerResult = result; }
void CNC_MAPEDDLG_Attaches_Set(int result) { record.AttachesResult = result; }
void CNC_MAPEDDLG_Input_Set(int index, int keynum)
{
	if (index >= 0 && index < 32) {
		record.InputSeq[index] = keynum;
		if (index + 1 > record.InputSeqLen) record.InputSeqLen = index + 1;
	}
}
void CNC_MAPEDDLG_Input_Clear(void) { record.InputSeqLen = 0; record.InputPos = 0; }
void CNC_MAPEDDLG_Mouse_Set(int x, int y) { KeyboardInstance.MouseQX = x; KeyboardInstance.MouseQY = y; }
void CNC_MAPEDDLG_LogicLock_Set(int result) { record.LogicLockResult = result; }
void CNC_MAPEDDLG_ReadScenario_Set(int result) { record.ReadScenarioResult = result; }
void CNC_MAPEDDLG_ListIndex_Set(int value) { record.ListIndexOverride = value; }
void CNC_MAPEDDLG_Scen_Set(int field, long long value)
{
	switch (field) {
	case 0: Scen.Scenario = (int)value; break;
	case 1: Scen.Theater = (TheaterType)value; break;
	case 2: Scen.IntroMovie = (VQType)value; break;
	case 3: Scen.BriefMovie = (VQType)value; break;
	case 4: Scen.ActionMovie = (VQType)value; break;
	case 5: Scen.WinMovie = (VQType)value; break;
	case 6: Scen.LoseMovie = (VQType)value; break;
	case 7: Scen.TransitTheme = (ThemeType)value; break;
	case 8: Scen.Waypoint[WAYPT_HOME] = (CELL)value; break;
	case 9: Scen.Waypoint[WAYPT_REINF] = (CELL)value; break;
	case 10: Scen.IsToInherit = value != 0; break;
	case 11: Scen.IsToCarryOver = value != 0; break;
	case 12: Scen.IsTanyaEvac = value != 0; break;
	case 13: Scen.IsEndOfGame = value != 0; break;
	case 14: Scen.IsInheritTimer = value != 0; break;
	case 15: Scen.IsNoSpyPlane = value != 0; break;
	case 16: Scen.IsSkipScore = value != 0; break;
	case 17: Scen.IsNoMapSel = value != 0; break;
	case 18: Scen.IsOneTimeOnly = value != 0; break;
	case 19: Scen.IsTruckCrate = value != 0; break;
	case 20: Scen.IsMoneyTiberium = value != 0; break;
	default: break;
	}
}
void CNC_MAPEDDLG_ScenName_Set(char const *name) { std::snprintf(Scen.ScenarioName, sizeof(Scen.ScenarioName), "%s", name ? name : ""); }
void CNC_MAPEDDLG_ScenDescription_Set(char const *text) { std::snprintf(Scen.Description, sizeof(Scen.Description), "%s", text ? text : ""); }
void CNC_MAPEDDLG_House_Set(int idx, int field, long long value)
{
	HouseClass *h = &HouseTable[idx];
	switch (field) {
	case 0: h->Class = &HouseTypeTable[value + 1]; break;
	case 1: h->IsHuman = value != 0; break;
	case 2: h->IsPlayerControl = value != 0; break;
	case 3: h->Allies = (cnc_long)value; break;
	case 4: h->RemapColor = (int)value; break;
	default: break;
	}
	HousePtrs[idx] = h;
}
void CNC_MAPEDDLG_HouseControl_Set(int idx, int field, long long value)
{
	HouseStaticClass *c = &HouseTable[idx].Control;
	switch (field) {
	case 0: c->InitialCredits = (int)value; break;
	case 1: c->TechLevel = (int)value; break;
	case 2: c->Edge = (int)value; break;
	case 3: c->MaxUnit = (int)value; break;
	case 4: c->MaxInfantry = (int)value; break;
	case 5: c->IQ = (int)value; break;
	case 6: c->Allies = (cnc_long)value; break;
	default: break;
	}
}
void CNC_MAPEDDLG_HouseName_Set(int idx, char const *name)
{
	if (name && idx >= 0 && idx < 16) std::snprintf(HouseTypeTable[idx].IniName, sizeof(HouseTypeTable[idx].IniName), "%s", name);
}
void CNC_MAPEDDLG_Trigger_Set(int idx, int field, long long value)
{
	(void)value;
	TriggerTable[idx].Idx = idx;
	if (idx + 1 > TriggerTypes.Count_) {
		TriggerTypes.Count_ = idx + 1;
		TriggerTypes.Items[idx] = &TriggerTable[idx];
	}
}
void CNC_MAPEDDLG_TriggerName_Set(int idx, char const *name)
{
	if (name && idx >= 0 && idx < 16) std::snprintf(TriggerTable[idx].IniName, sizeof(TriggerTable[idx].IniName), "%s", name);
	if (idx + 1 > TriggerTypes.Count_) {
		TriggerTypes.Count_ = idx + 1;
		TriggerTypes.Items[idx] = &TriggerTable[idx];
	}
}
void CNC_MAPEDDLG_TheaterName_Set(int idx, char const *name)
{
	if (name && idx >= 0 && idx < THEATER_COUNT) std::snprintf(Theaters[idx].Name, sizeof(Theaters[idx].Name), "%s", name);
}
void CNC_MAPEDDLG_Cell_Set(int cell, int field, long long value)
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
void CNC_MAPEDDLG_Object_Set(int idx, int field, long long value)
{
	if (field == 0) ObjectTable[idx].OwnerHouse = (HousesType)value;
}
void CNC_MAPEDDLG_Template_Set(int idx, int theater_mask)
{
	if (idx >= 0 && idx < 16) TemplateTable[idx].Theater = (unsigned char)theater_mask;
}
void CNC_MAPEDDLG_Terrain_Set(int idx, int field, long long value)
{
	if (field == 0) TerrainTable[idx].Class = value < 0 ? 0 : &TerrainTypeTable[value];
	else if (field == 1) TerrainTypeTable[idx].Theater = (unsigned char)value;
}
void CNC_MAPEDDLG_Session_Set(int field, long long value)
{
	switch (field) {
	case 0: Session.NumPlayers = (int)value; break;
	case 1: Session.House = (HousesType)value; break;
	case 2: Session.ColorIdx = (int)value; break;
	default: break;
	}
}
void CNC_MAPEDDLG_SessionHandle_Set(char const *name) { std::snprintf(Session.Handle, sizeof(Session.Handle), "%s", name ? name : ""); }
void CNC_MAPEDDLG_Rule_Set(int value) { Rule.MaxIQ = value; }
void CNC_MAPEDDLG_LastTheater_Set(int value) { LastTheater = (TheaterType)value; }
TriggerTypeClass *CNC_MAPEDDLG_Trigger_Ptr(int idx) { return &TriggerTable[idx]; }
ObjectClass *CNC_MAPEDDLG_Object_Ptr(int idx) { return &ObjectTable[idx]; }
HouseClass *CNC_MAPEDDLG_House_Ptr(int idx) { return &HouseTable[idx]; }
} /* extern "C" */
