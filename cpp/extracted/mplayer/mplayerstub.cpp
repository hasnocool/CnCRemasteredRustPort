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
