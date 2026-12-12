#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure MPLAYER.CPP reaches: recorders over scripted inputs.
// Translated with the unit (see mplayerstub.h).
#include "mplayerstub.h"

MplayerStubRecord StubRecord;
int StubKeys[64];
int StubKeyCount;
int StubKeyIndex;
int StubMainLoopResults[16];
int StubMainLoopResultCount;
int StubMainLoopResultIndex;
int StubSerialResult;
int StubColorScheme;

GraphicBufferClass VisiblePage;
GraphicBufferClass SeenBuff;
GraphicBufferClass HidPage;
PaletteClass CCPalette;
KeyboardClass * Keyboard;
MapClass Map;
AllSurfacesClass AllSurfaces;
SessionClass Session;
IPXClass Ipx;

static void stub_copy(char * dst, char const * src, unsigned size)
{
	unsigned i;
	if (size == 0) {
		return;
	}
	for (i = 0; i + 1 < size; i++) {
		dst[i] = src ? src[i] : 0;
		if (src && src[i] == 0) {
			return;
		}
	}
	dst[size - 1] = 0;
}

static HouseClass StubHouses[HOUSE_COUNT];
static cnc_ulong StubRandomState = 12345;
static cnc_ulong StubSimRandomState = 12345;

void Stub_Reset(void)
{
	memset(&StubRecord, 0, sizeof(StubRecord));
	StubKeyCount = 0;
	StubKeyIndex = 0;
	StubMainLoopResultCount = 0;
	StubMainLoopResultIndex = 0;
	StubSerialResult = 0;
	StubColorScheme = 3;
	VisiblePage.Width = 320;
	VisiblePage.Height = 200;
	AllSurfaces.SurfacesRestored = 0;
	{
		int hi;
		for (hi = 0; hi < HOUSE_COUNT; hi++) {
			StubHouses[hi].IsHuman = 0;
			StubHouses[hi].IsDefeated = 0;
			StubHouses[hi].RemapColor = 0;
		}
	}
	MPlayerMax = 6;
	LastMessage[0] = 0;
	MPlayerScenarios.ItemCount = 0;
	MPlayerFilenum.ItemCount = 0;
	StubRandomState = 12345;
	StubSimRandomState = 12345;
	HiddenPage.Width = 320;
	HiddenPage.Height = 200;
	HiddenPage.ClearCalls = 0;
	HiddenPage.BlitCalls = 0;
}

void Stub_PushKey(int key)
{
	if (StubKeyCount < 64) {
		StubKeys[StubKeyCount] = key;
		StubKeyCount++;
	}
}

void Stub_ClearKeys(void)
{
	StubKeyCount = 0;
	StubKeyIndex = 0;
}

void Stub_SetMainLoopResults(int const * results, int count)
{
	int i;
	StubMainLoopResultCount = count < 16 ? count : 16;
	StubMainLoopResultIndex = 0;
	for (i = 0; i < StubMainLoopResultCount; i++) {
		StubMainLoopResults[i] = results[i];
	}
}

void Stub_ListAdd(ListClass * list, char const * text)
{
	if (list && list->ItemCount < 64 && text) {
		unsigned len = 0;
		char * copy;
		while (text[len]) {
			len++;
		}
		copy = new char[len + 1];
		strcpy(copy, text);
		list->Items[list->ItemCount] = copy;
		list->ItemCount++;
	}
}

NodeNameType * Stub_NewNodeName(char const * name)
{
	NodeNameType * node = new NodeNameType();
	stub_copy(node->Name, name, sizeof(node->Name));
	return node;
}

GraphicBufferClass::GraphicBufferClass(void)
{
	Width = 0;
	Height = 0;
	BlitCalls = 0;
	ClearCalls = 0;
}

GraphicBufferClass::GraphicBufferClass(int w, int h, void * buffer)
{
	(void)buffer;
	Width = w;
	Height = h;
	BlitCalls = 0;
	ClearCalls = 0;
}

int GraphicBufferClass::Get_Width(void)
{
	return Width;
}

int GraphicBufferClass::Get_Height(void)
{
	return Height;
}

void GraphicBufferClass::Blit(GraphicBufferClass & source)
{
	(void)source;
	BlitCalls++;
}

void GraphicBufferClass::Clear(void)
{
	ClearCalls++;
}

PaletteClass::PaletteClass(void)
{
	SetCalls = 0;
}

void PaletteClass::Set(void)
{
	SetCalls++;
	StubRecord.PaletteSetCalls++;
}

KeyboardClass::KeyboardClass(void)
{
	ClearCalls = 0;
}

void KeyboardClass::Clear(void)
{
	ClearCalls++;
	StubRecord.KeyboardClearCalls++;
}

ControlClass::ControlClass(void)
{
	X = 0;
	Y = 0;
	Width = 0;
	Height = 0;
	Flags = 0;
	IsToRepaint = 0;
	IsOn = 0;
	ID = 0;
	Next = NULL;
	Prev = NULL;
}

ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
{
	(void)sticky;
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = flags;
	IsToRepaint = 0;
	IsOn = 0;
	ID = id;
	Next = NULL;
	Prev = NULL;
}

ControlClass & ControlClass::Add_Tail(ControlClass & object)
{
	ControlClass * ptr;
	ControlClass * link;
	StubRecord.AddTailCalls++;
	StubRecord.LastAddTailThisId = (int)ID;
	StubRecord.LastAddTailObjectId = (int)object.ID;
	ptr = &object;
	while (ptr->Next) {
		ptr = ptr->Next;
	}
	ptr->Next = this;
	Prev = ptr;
	Next = NULL;
	link = this;
	while (link->Prev) {
		link = link->Prev;
	}
	return (*link);
}

KeyNumType ControlClass::Input(void)
{
	StubRecord.InputCalls++;
	if (StubKeyIndex < StubKeyCount) {
		int key = StubKeys[StubKeyIndex];
		StubKeyIndex++;
		return key;
	}
	return KN_ESC;
}

void ControlClass::Flag_List_To_Redraw(void)
{
	ControlClass * ptr = this;
	StubRecord.FlagListRedrawCalls++;
	while (ptr) {
		ptr->IsToRepaint = 1;
		ptr = ptr->Next;
	}
}

void ControlClass::Flag_To_Redraw(void)
{
	IsToRepaint = 1;
	StubRecord.FlagRedrawCalls++;
}

void ControlClass::Turn_On(void)
{
	IsOn = 1;
	StubRecord.TurnOnCalls++;
	StubRecord.LastTurnOnId = (int)ID;
}

void ControlClass::Turn_Off(void)
{
	IsOn = 0;
	StubRecord.TurnOffCalls++;
	StubRecord.LastTurnOffId = (int)ID;
}

int ControlClass::Draw_Me(int forced)
{
	StubRecord.DrawMeCalls++;
	StubRecord.LastDrawMeId = (int)ID;
	StubRecord.LastDrawMeForced = forced;
	return 0;
}

int ControlClass::Get_Color_Scheme(void)
{
	return StubColorScheme;
}

TextButtonClass::TextButtonClass(unsigned id, int text, int style, int x, int y, int w, int h)
	: ControlClass(id, x, y, w, h, 0, 0)
{
	TextID = text;
	PrintFlags = (unsigned)style;
	IsPressed = 0;
	String = Text_String(text);
	StubRecord.ButtonCtorCalls++;
	StubRecord.LastButtonId = (int)id;
	StubRecord.LastButtonText = text;
	StubRecord.LastButtonX = x;
	StubRecord.LastButtonY = y;
	StubRecord.LastButtonW = w;
	StubRecord.LastButtonH = h;
}

MapClass::MapClass(void)
{
	FlagRedrawCalls = 0;
	RenderCalls = 0;
}

void MapClass::Flag_To_Redraw(int forced)
{
	(void)forced;
	FlagRedrawCalls++;
}

void MapClass::Render(void)
{
	RenderCalls++;
}

AllSurfacesClass::AllSurfacesClass(void)
{
	SurfacesRestored = 0;
}

SessionClass::SessionClass(void)
{
	Type = GAME_NORMAL;
}

IPXClass::IPXClass(void)
{
	Active = 0;
}

int IPXClass::Is_IPX(void)
{
	return Active;
}

ListClass::ListClass(void)
{
	ItemCount = 0;
	FlagRedrawCalls = 0;
	RemoveCalls = 0;
}

int ListClass::Count(void)
{
	return ItemCount;
}

void * ListClass::Get_Item(int index)
{
	if (index < 0 || index >= ItemCount) {
		return NULL;
	}
	return Items[index];
}

void ListClass::Remove_Item(void * item)
{
	int i;
	RemoveCalls++;
	for (i = 0; i < ItemCount; i++) {
		if (Items[i] == item) {
			int j;
			for (j = i; j + 1 < ItemCount; j++) {
				Items[j] = Items[j + 1];
			}
			ItemCount--;
			return;
		}
	}
}

void ListClass::Flag_To_Redraw(void)
{
	FlagRedrawCalls++;
	StubRecord.FlagRedrawCalls++;
}

NodeNameType::NodeNameType(void)
{
	Name[0] = 0;
}

void Set_Logic_Page(GraphicBufferClass & page)
{
	(void)page;
	StubRecord.SetLogicPageCalls++;
}

void Hide_Mouse(void)
{
	StubRecord.HideMouseCalls++;
}

void Show_Mouse(void)
{
	StubRecord.ShowMouseCalls++;
}

void Call_Back(void)
{
	StubRecord.CallBackCalls++;
}

bool Main_Loop(void)
{
	StubRecord.MainLoopCalls++;
	if (StubMainLoopResultIndex < StubMainLoopResultCount) {
		int result = StubMainLoopResults[StubMainLoopResultIndex];
		StubMainLoopResultIndex++;
		return result != 0;
	}
	return false;
}

void Load_Title_Page(bool)
{
	StubRecord.LoadTitleCalls++;
}

void Dialog_Box(int x, int y, int w, int h)
{
	StubRecord.DialogBoxCalls++;
	StubRecord.LastDialogX = x;
	StubRecord.LastDialogY = y;
	StubRecord.LastDialogW = w;
	StubRecord.LastDialogH = h;
}

void Draw_Caption(int text, int x, int y, int w)
{
	StubRecord.DrawCaptionCalls++;
	StubRecord.LastCaptionText = text;
	StubRecord.LastCaptionX = x;
	StubRecord.LastCaptionY = y;
	StubRecord.LastCaptionW = w;
}

void Fancy_Text_Print(char const * text, int x, int y, int fore, int back, int flags)
{
	(void)fore;
	(void)back;
	StubRecord.FancyTextStrCalls++;
	StubRecord.LastFancyX = x;
	StubRecord.LastFancyY = y;
	StubRecord.LastFancyFlags = flags;
	stub_copy(StubRecord.LastFancyText, text, sizeof(StubRecord.LastFancyText));
}

void Fancy_Text_Print(int text, int x, int y, int fore, int back, int flags)
{
	(void)fore;
	(void)back;
	StubRecord.FancyTextIntCalls++;
	StubRecord.LastFancyTextId = text;
	StubRecord.LastFancyX = x;
	StubRecord.LastFancyY = y;
	StubRecord.LastFancyFlags = flags;
	StubRecord.LastFancyText[0] = 0;
}

char const * Text_String(int text)
{
	static char buffer[64];
	unsigned len = 0;
	int value = text;
	char digits[16];
	unsigned dlen = 0;
	StubRecord.TextStringCalls++;
	StubRecord.LastTextStringId = text;
	if (value < 0) {
		buffer[len++] = '-';
		value = -value;
	}
	if (value == 0) {
		digits[dlen++] = '0';
	}
	while (value > 0) {
		digits[dlen++] = (char)('0' + (value % 10));
		value /= 10;
	}
	buffer[len++] = 'T';
	buffer[len++] = 'X';
	buffer[len++] = 'T';
	while (dlen > 0) {
		dlen--;
		buffer[len++] = digits[dlen];
	}
	buffer[len] = 0;
	return buffer;
}

GameType Select_Serial_Dialog(void)
{
	StubRecord.SerialDialogCalls++;
	return (GameType)StubSerialResult;
}

// ---- TD additions: houses, messages, files, INI, scenario names, random ----
GraphicBufferClass HiddenPage;
CCFileClass::CCFileClass(void) : Pos(0) { Name[0] = 0; }
void CCFileClass::Set_Name(char const * name) { stub_copy(Name, name, sizeof(Name)); Pos = 0; }
HouseClass * HouseClass::As_Pointer(HousesType house)
{
	int index = (int)house;
	if (index < 0 || index >= HOUSE_COUNT) index = 0;
	return (&StubHouses[index]);
}
MessagesClass Messages;
MessagesClass::MessagesClass(void) {}
void MessagesClass::Add_Message(char const * text, int color, int flags, int duration, int x, int y)
{
	(void)x; (void)y;
	StubRecord.AddMessageCalls++;
	StubRecord.LastMessageColor = color;
	StubRecord.LastMessageFlags = flags;
	StubRecord.LastMessageDuration = duration;
	stub_copy(StubRecord.LastMessageText, text, sizeof(StubRecord.LastMessageText));
}
int MPlayerMax = 6;
int MPlayerTColors[6] = {5, 8, 2, 1, 3, 10};
char LastMessage[84];
char MPlayerDescriptions[100][40];
DynamicVectorClass<char *> MPlayerScenarios;
DynamicVectorClass<int> MPlayerFilenum;
char ScenarioName[512];
static char StubShapeBufferData[32768];
char * _ShapeBuffer = StubShapeBufferData;
cnc_long _ShapeBufferSize = 32768;
struct StubMemFile { char Name[64]; unsigned char Data[32768]; cnc_long Len; bool Used; };
static StubMemFile * StubMemFiles = new StubMemFile[16];
static StubMemFile * StubFindFile(char const * name, bool create)
{
	int i;
	for (i = 0; i < 16; i++) {
		if (StubMemFiles[i].Used && strcmp(StubMemFiles[i].Name, name ? name : "") == 0) return &StubMemFiles[i];
	}
	if (!create) return 0;
	for (i = 0; i < 16; i++) {
		if (!StubMemFiles[i].Used) {
			StubMemFiles[i].Used = true;
			StubMemFiles[i].Len = 0;
			stub_copy(StubMemFiles[i].Name, name, sizeof(StubMemFiles[i].Name));
			return &StubMemFiles[i];
		}
	}
	return 0;
}
void CNC_File_Put(const char * name, const unsigned char * data, cnc_long len)
{
	StubMemFile * f = StubFindFile(name, true);
	if (!f) return;
	if (len > 32768) len = 32768;
	memcpy(f->Data, data, (size_t)len);
	f->Len = len;
}
cnc_long CNC_File_Get(const char * name, unsigned char * buf, cnc_long cap)
{
	StubMemFile * f = StubFindFile(name, false);
	if (!f) return -1;
	cnc_long n = f->Len < cap ? f->Len : cap;
	memcpy(buf, f->Data, (size_t)n);
	return f->Len;
}
void CNC_File_ClearAll(void)
{
	int i;
	for (i = 0; i < 16; i++) StubMemFiles[i].Used = false;
}
int CNC_File_Exists(const char * name) { return StubFindFile(name, false) != 0; }
bool CCFileClass::Is_Available(void)
{
	StubRecord.FileAvailableCalls++;
	return StubFindFile(Name, false) != 0;
}
int CCFileClass::Read(void * buffer, int size)
{
	StubMemFile * f = StubFindFile(Name, false);
	StubRecord.FileReadCalls++;
	if (!f || !buffer || size <= 0) return 0;
	cnc_long avail = f->Len - Pos;
	if (avail < 0) avail = 0;
	cnc_long n = size < avail ? size : avail;
	memcpy(buffer, f->Data + Pos, (size_t)n);
	Pos += n;
	return (int)n;
}
void CCFileClass::Close(void) { Pos = 0; }
int WWGetPrivateProfileString(char const * section, char const * entry, char const * def, char * retbuffer, int retlen, char * profile)
{
	char found[512];
	bool have = false;
	found[0] = 0;
	if (profile) {
		char current[64];
		char * p = profile;
		current[0] = 0;
		while (*p) {
			char * line = p;
			char * nl = strchr(p, '\n');
			char saved = 0;
			if (nl) { saved = *nl; *nl = 0; }
			{
				char * s = line;
				while (*s == ' ' || *s == '\t' || *s == '\r') s++;
				if (*s == '[') {
					char * e = strchr(s + 1, ']');
					if (e) {
						size_t len = (size_t)(e - (s + 1));
						if (len >= sizeof(current)) len = sizeof(current) - 1;
						memcpy(current, s + 1, len);
						current[len] = 0;
					}
				} else if (section && strcmp(current, section) == 0 && entry) {
					char * eq = strchr(s, '=');
					if (eq) {
						char key[128];
						size_t klen = (size_t)(eq - s);
						while (klen > 0 && (s[klen - 1] == ' ' || s[klen - 1] == '\t')) klen--;
						if (klen >= sizeof(key)) klen = sizeof(key) - 1;
						memcpy(key, s, klen);
						key[klen] = 0;
						if (strcmp(key, entry) == 0) {
							char * v = eq + 1;
							while (*v == ' ' || *v == '\t') v++;
							char * e2 = v + strlen(v);
							while (e2 > v && (e2[-1] == ' ' || e2[-1] == '\t' || e2[-1] == '\r')) *--e2 = 0;
							stub_copy(found, v, sizeof(found));
							have = true;
						}
					}
				}
			}
			if (!nl) break;
			*nl = saved;
			p = nl + 1;
		}
	}
	{
		char const * src = have ? found : (def ? def : "");
		int len = 0;
		if (retbuffer && retlen > 0) {
			while (len < retlen - 1 && src[len]) { retbuffer[len] = src[len]; len++; }
			retbuffer[len] = 0;
		}
		return len;
	}
}
void Set_Scenario_Name(char * name, int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)
{
	(void)player; (void)dir; (void)var;
	StubRecord.SetScenarioNameCalls++;
	StubRecord.LastScenarioNum = scenario;
	if (name) {
		snprintf(name, 512, "SCEN%03d", scenario);
	}
}
extern "C" void CNC_MPlayer_Random_Set(cnc_ulong value)
{
	StubRandomState = value;
	StubSimRandomState = value;
}
int IRandom(int low, int high)
{
	StubRecord.IRandomCalls++;
	StubRandomState = StubRandomState * 1103515245UL + 12345UL;
	if (high < low) return low;
	return low + (int)(((StubRandomState >> 16) & 0x7FFF) % (cnc_ulong)(high - low + 1));
}
int Sim_IRandom(int low, int high)
{
	StubRecord.SimIRandomCalls++;
	StubSimRandomState = StubSimRandomState * 1103515245UL + 12345UL;
	if (high < low) return low;
	return low + (int)(((StubSimRandomState >> 16) & 0x7FFF) % (cnc_ulong)(high - low + 1));
}
