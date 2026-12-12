#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// mapedtmstub.cpp -- recorder definitions for REDALERT/MAPEDTM.CPP
// closure. Translated with the unit; lib.rs mirrors the record
// accessors.
#include "mapedtmstub.h"
#include <cstdio>
#include <cstring>

static MapedtmStubRecord record;
static TeamTypeClass TeamTable[16];
static TechnoTypeClass TypeTable[16];
static KeyboardClass KeyboardInstance;
static GraphicViewPortClass LogicPageInstance;
static WWMessageBoxClass messageBox;
static RemapControlType SchemeInstance;
static char SeenBuffStorage[8];

RemapControlType ColorRemaps[16];
TeamTypesClass TeamTypes;
RemapControlType *SchemeDummy = &SchemeInstance;
GraphicBufferClass SysMemPage;
GraphicBufferClass HidPage;
GraphicViewPortClass *LogicPage = &LogicPageInstance;
void *SeenBuff = SeenBuffStorage;
KeyboardClass *Keyboard = &KeyboardInstance;
int WindowList[16][4];
int WinW = 640;
int WinH = 400;
cnc_long TickCount = 0;

static long long hash_cstr(const char *s)
{
	unsigned long long h = 5381;
	if (s) for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
	return (long long)h;
}

TeamTypeClass::TeamTypeClass(void) : IsActive(true), Idx(0), ClassCount(0)
{
	Name[0] = '\0';
}

void *TeamTypeClass::operator new(size_t size) throw()
{
	record.NewCalls++;
	if (record.NewTeamFails) return 0;
	return malloc(size);
}

void TeamTypeClass::operator delete(void *ptr)
{
	record.DeleteCalls++;
	free(ptr);
}

bool TeamTypeClass::Edit(void)
{
	record.EditCalls++;
	record.LastEditIdx = Idx;
	return record.EditResult != 0;
}

cnc_long TeamTypeClass::As_Target(void) { return 1000 + Idx; }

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
TechnoTypeClass const &VesselTypeClass::As_Reference(int id)
{
	return TypeTable[INFANTRY_COUNT + AIRCRAFT_COUNT + UNIT_COUNT + id];
}

template<class T>
TListClass<T>::TListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down)
	: Count_(0), SelectedIndex(0)
{
	(void)id; (void)x; (void)y; (void)w; (void)h; (void)flags; (void)up; (void)down;
	Tabs[0] = Tabs[1] = Tabs[2] = Tabs[3] = 0;
	record.ListCtorCalls++;
}

template<class T>
void TListClass<T>::Add_Item(T item)
{
	record.AddItemCalls++;
	if (Count_ < 16) Items[Count_++] = item;
}

template<class T>
void TListClass<T>::Set_Selected_Index(TeamTypeClass *team)
{
	SelectedIndex = 0;
	for (int i = 0; i < Count_; i++) {
		if (Items[i].Ptr == team) {
			SelectedIndex = i;
			break;
		}
	}
}

template<class T>
TeamTypeClass *TListClass<T>::Current_Item(void)
{
	if (SelectedIndex < 0 || SelectedIndex >= Count_) return 0;
	return Items[SelectedIndex].Ptr;
}

template<class T>
void TListClass<T>::Set_Tabs(int *tabs)
{
	record.SetTabsCalls++;
	for (int i = 0; i < 4; i++) {
		Tabs[i] = tabs[i];
		record.LastTabs[i] = tabs[i];
	}
}

template class TListClass<CCPtr<TeamTypeClass> >;

void PNBubble_Sort(CCPtr<TeamTypeClass> *arr, int count)
{
	record.SortCalls++;
	for (int i = 0; i < count; i++) {
		for (int j = 0; j + 1 < count - i; j++) {
			const char *a = arr[j].Ptr ? arr[j].Ptr->Name : "";
			const char *b = arr[j + 1].Ptr ? arr[j + 1].Ptr->Name : "";
			if (strcmp(a, b) > 0) {
				CCPtr<TeamTypeClass> tmp = arr[j];
				arr[j] = arr[j + 1];
				arr[j + 1] = tmp;
			}
		}
	}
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
void KeyboardClass::Clear(void) {}
void MouseClass::Render(void) { record.RenderCalls++; }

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

void WWMessageBoxClass::Process(int message, int button)
{
	(void)button;
	record.MessageBoxCalls++;
	std::snprintf(record.LastMessage, sizeof(record.LastMessage), "MSG %d", message);
}

WWMessageBoxClass &WWMessageBox(void) { return messageBox; }

void const *MFCD::Retrieve(char const *filename)
{
	record.MFCDCalls++;
	std::snprintf(record.LastMFCDName, sizeof(record.LastMFCDName), "%s", filename ? filename : "");
	return SeenBuffStorage;
}

extern "C" {
MapedtmStubRecord *CNC_MAPEDTM_Record_Get(void) { return &record; }
void CNC_MAPEDTM_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	memset(TeamTable, 0, sizeof(TeamTable));
	memset(TypeTable, 0, sizeof(TypeTable));
	memset(&KeyboardInstance, 0, sizeof(KeyboardInstance));
	memset(WindowList, 0, sizeof(WindowList));
	for (int i = 0; i < 16; i++) {
		TeamTable[i].Idx = i;
		TeamTable[i].IsActive = true;
	}
	for (int i = 0; i < 16; i++) TypeTable[i].Idx = i;
	TeamTypes.Count_ = 0;
	for (int i = 0; i < 16; i++) TeamTypes.Items[i] = 0;
	WinW = 640;
	WinH = 400;
	TickCount = 0;
}
void CNC_MAPEDTM_Edit_Set(int result) { record.EditResult = result; }
void CNC_MAPEDTM_NewFails_Set(int value) { record.NewTeamFails = value; }
void CNC_MAPEDTM_Input_Set(int index, int keynum)
{
	if (index >= 0 && index < 16) {
		record.InputSeq[index] = keynum;
		if (index + 1 > record.InputSeqLen) record.InputSeqLen = index + 1;
	}
}
void CNC_MAPEDTM_Input_Clear(void)
{
	record.InputSeqLen = 0;
	record.InputPos = 0;
}
void CNC_MAPEDTM_Tick_Set(cnc_long value)
{
	record.TickValue = value;
	TickCount = value;
}
void CNC_MAPEDTM_Mouse_Set(int x, int y)
{
	KeyboardInstance.MouseQX = x;
	KeyboardInstance.MouseQY = y;
}
void CNC_MAPEDTM_Win_Set(int w, int h) { WinW = w; WinH = h; }
void CNC_MAPEDTM_Team_Set(int idx, int field, long long value)
{
	TeamTypeClass *t = &TeamTable[idx];
	switch (field) {
	case 0: t->IsActive = value != 0; break;
	case 1: t->ClassCount = (int)value; break;
	case 2: t->Members[0].Class = &TypeTable[value]; break;
	case 3: t->Members[0].Quantity = (int)value; break;
	case 4: t->Members[1].Class = &TypeTable[value]; break;
	case 5: t->Members[1].Quantity = (int)value; break;
	case 6: t->Members[2].Class = &TypeTable[value]; break;
	case 7: t->Members[2].Quantity = (int)value; break;
	case 8: t->Members[3].Class = &TypeTable[value]; break;
	case 9: t->Members[3].Quantity = (int)value; break;
	case 10: t->Members[4].Class = &TypeTable[value]; break;
	case 11: t->Members[4].Quantity = (int)value; break;
	default: break;
	}
	if (idx + 1 > TeamTypes.Count_) {
		TeamTypes.Count_ = idx + 1;
		TeamTypes.Items[idx] = t;
	}
}
void CNC_MAPEDTM_TeamName_Set(int idx, char const *name)
{
	if (name) std::snprintf(TeamTable[idx].Name, sizeof(TeamTable[idx].Name), "%s", name);
	if (idx + 1 > TeamTypes.Count_) {
		TeamTypes.Count_ = idx + 1;
		TeamTypes.Items[idx] = &TeamTable[idx];
	}
}
long long CNC_MAPEDTM_Team_Get(int idx, int field)
{
	TeamTypeClass *t = &TeamTable[idx];
	switch (field) {
	case 0: return t->IsActive ? 1 : 0;
	case 1: return t->ClassCount;
	case 2: return t->Members[0].Class ? t->Members[0].Class->Idx : -1;
	case 3: return t->Members[0].Quantity;
	case 4: return t->Members[1].Class ? t->Members[1].Class->Idx : -1;
	case 5: return t->Members[1].Quantity;
	case 6: return t->Members[2].Class ? t->Members[2].Class->Idx : -1;
	case 7: return t->Members[2].Quantity;
	case 8: return t->Members[3].Class ? t->Members[3].Class->Idx : -1;
	case 9: return t->Members[3].Quantity;
	case 10: return t->Members[4].Class ? t->Members[4].Class->Idx : -1;
	case 11: return t->Members[4].Quantity;
	default: return 0;
	}
}
TeamTypeClass *CNC_MAPEDTM_Team_Ptr(int idx) { return &TeamTable[idx]; }
void CNC_MAPEDTM_TypeName_Set(int global_idx, char const *name)
{
	if (name && global_idx >= 0 && global_idx < 16)
		std::snprintf(TypeTable[global_idx].NameBuf, sizeof(TypeTable[global_idx].NameBuf), "%s", name);
}
} /* extern "C" */
