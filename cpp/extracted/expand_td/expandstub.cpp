#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the expansion dialogs' closure carries -- scripts and
// recorders, not a screen.
//
// `TIBERIANDAWN/EXPAND.CPP` is the dialog arithmetic: the gadget layout, the
// scenario file scan, the redraw pass and the input switch. Everything it calls
// that is not that arithmetic lives here (C++ side) or in
// `rust/cnc_expand_td/src/lib.rs` (Rust side), so the differential harness can
// compare both without a display, a font, a MIX archive or a disk:
//
//   * the scripted file table and file body the two `CCFileClass` calls read;
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the font metrics the `TextButtonClass` `-1` measurement consumes and the
//     font-derived `LineHeight` the list takes as an input;
//   * the house prefixes `Set_Scenario_Name` reads (rules data in the shipped
//     build, `HDATA.CPP:237`);
//   * the window and display layer, recorded rather than painted.
//
// The record layout is repeated verbatim in `expandstub.h` and in the crate's
// `#[repr(C)]` record.
#include "expand.h"

// --- the recorded event stream ---------------------------------------------

static CNC_Expand_Record Record;

void CNC_Expand_Push(int kind, int a, int b, int c, int d, int e, int f,
	int g, int h, void const *data, int length)
{
	int i = Record.Count;
	if (i < 1024) {
		CNC_Expand_Event *event = &Record.Event[i];
		event->Kind = kind;
		event->A = a;
		event->B = b;
		event->C = c;
		event->D = d;
		event->E = e;
		event->F = f;
		event->G = g;
		event->H = h;
		if (length < 0) length = 0;
		if (length > 192) length = 192;
		if (data && length) {
			memcpy(event->Text, data, (size_t)length);
		}
		event->TextLength = length;
	}
	Record.Count++;
}

extern "C" const CNC_Expand_Record *CNC_Expand_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Expand_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

// --- the scripted inputs ---------------------------------------------------

#define CNC_FILE_LIMIT 64
#define CNC_INPUT_LIMIT 32

static char FileNames[CNC_FILE_LIMIT][64];
static int FileCount;
static char FileText[1024];
static int InputKeys[CNC_INPUT_LIMIT];
static int InputCount;
static int InputHead;
static int LineHeight = 11;
static int FontHeight = 8;
static int FontSpacing = 2;
static char HousePrefixes[16];
static char ShapeBufferStorage[4096];
char *_ShapeBuffer = ShapeBufferStorage;

void CNC_File_Clear(void)
{
	FileCount = 0;
}

void CNC_File_Add(char const *name)
{
	if (name && FileCount < CNC_FILE_LIMIT) {
		strncpy(FileNames[FileCount], name, 63);
		FileNames[FileCount][63] = '\0';
		FileCount++;
	}
}

void CNC_File_Set_Text(char const *text)
{
	strncpy(FileText, text ? text : "", sizeof(FileText)-1);
	FileText[sizeof(FileText)-1] = '\0';
}

void CNC_Input_Clear(void)
{
	InputCount = 0;
	InputHead = 0;
}

void CNC_Input_Add(int key)
{
	if (InputCount < CNC_INPUT_LIMIT) {
		InputKeys[InputCount++] = key;
	}
}

void CNC_Line_Height_Set(int height)
{
	LineHeight = height;
}

void CNC_Font_Metrics_Set(int height, int spacing)
{
	FontHeight = height;
	FontSpacing = spacing;
}

void CNC_House_Prefix_Set(int house, int value)
{
	if (house >= 0 && house < 16) {
		HousePrefixes[house] = (char)value;
	}
}

void CNC_Seen_Width_Set(int width)
{
	SeenBuff.Width = width;
}

void CNC_In_Main_Loop_Set(int value)
{
	InMainLoop = value != 0;
}

void CNC_Surfaces_Restored_Set(int value)
{
	AllSurfaces.SurfacesRestored = value;
}

extern "C" void CNC_Expand_Reset(void)
{
	CNC_Expand_Record_Reset();
	CNC_File_Clear();
	CNC_Input_Clear();
	strncpy(FileText, "", sizeof(FileText)-1);
	FileText[sizeof(FileText)-1] = '\0';
	LineHeight = 11;
	FontHeight = 8;
	FontSpacing = 2;
	memset(HousePrefixes, 0, sizeof(HousePrefixes));
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	LogicPage = &SeenBuff;
	InMainLoop = false;
	Scenario = 0;
	ScenPlayer = SCEN_PLAYER_GDI;
	ScenDir = SCEN_DIR_EAST;
	Whom = HOUSE_GOOD;
	AllSurfaces.SurfacesRestored = 0;
	memset(ShapeBufferStorage, 0, sizeof(ShapeBufferStorage));
}

int CNC_File_Is_Available(char const *name)
{
	int found = 0;
	if (name) {
		for (int i = 0; i < FileCount; i++) {
			if (strcmp(FileNames[i], name) == 0) {
				found = 1;
				break;
			}
		}
	}
	CNC_Expand_Push(CNC_EV_FILE_QUERY, found, 0, 0, 0, 0, 0, 0, 0,
		name, name ? (int)strlen(name) : 0);
	return(found);
}

cnc_long CNC_File_Read(char const *name, void *buffer, cnc_long size)
{
	if (buffer && size > 0) {
		char *dest = (char *)buffer;
		cnc_long length = (cnc_long)strlen(FileText);
		if (length > size) length = size;
		memcpy(dest, FileText, (size_t)length);
		for (cnc_long i = length; i < size; i++) {
			dest[i] = 0;
		}
	}
	CNC_Expand_Push(CNC_EV_FILE_READ, (int)size, 0, 0, 0, 0, 0, 0, 0,
		name, name ? (int)strlen(name) : 0);
	return(size);
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead < InputCount) {
		KeyNumType key = InputKeys[InputHead++];
		if (key == CNC_RESTORE_SURFACES_KEY) {
			AllSurfaces.SurfacesRestored = TRUE;
			return(KN_NONE);
		}
		return(key);
	}
	return(KN_NONE);
}

int CNC_Expand_LineHeight(void)
{
	return(LineHeight);
}

int CNC_Expand_Font_Height(void)
{
	return(FontHeight);
}

int CNC_Expand_Font_Spacing(void)
{
	return(FontSpacing);
}

char CNC_House_Prefix(int house)
{
	if (house >= 0 && house < 16 && HousePrefixes[house]) {
		return(HousePrefixes[house]);
	}
	switch (house) {
		case HOUSE_GOOD: return('G');
		case HOUSE_BAD: return('B');
		case HOUSE_JP: return('J');
		case HOUSE_MULTI1: return('M');
		default: return('X');
	}
}

int Random_Pick(int min, int max)
{
	(void)max;
	return(min);
}

int String_Pixel_Width(char const *text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

int Char_Pixel_Width(char)
{
	return(6);
}

// `FUNCTION.H:774`'s text lookup, supplied as stable per-call buffers.
char const * Text_String(int text)
{
	static char Buffers[16][32];
	static int Next;
	char *buffer = Buffers[Next++ % 16];
	int length = 0;

	if (text == TXT_OK) {
		strcpy(buffer, "OK");
	} else if (text == TXT_CANCEL) {
		strcpy(buffer, "Cancel");
	} else if (text == TXT_MISSION_DESCRIPTION) {
		strcpy(buffer, "Mission Description");
	} else if (text == TXT_BONUS_MISSIONS) {
		strcpy(buffer, "Bonus Missions");
	} else if (text >= TXT_BONUS_MISSION_1 && text <= TXT_BONUS_MISSION_5) {
		sprintf(buffer, "Bonus Mission %d", text - TXT_BONUS_MISSION_1 + 1);
	} else {
		sprintf(buffer, "text%d", text);
	}
	length = (int)strlen(buffer);
	CNC_Expand_Push(CNC_EV_TEXT_STRING, text, length, 0, 0, 0, 0, 0, 0,
		buffer, length + 1);
	return(buffer);
}

// --- the display and window layer -----------------------------------------

GraphicViewPortClass SeenBuff = {320, 200};
GraphicViewPortClass HidPage;
unsigned char *Palette;
GraphicViewPortClass *LogicPage = &SeenBuff;
bool InMainLoop;
unsigned Scenario;
ScenarioPlayerType ScenPlayer = SCEN_PLAYER_GDI;
ScenarioDirType ScenDir = SCEN_DIR_EAST;
HousesType Whom = HOUSE_GOOD;
SurfaceMonitorClass AllSurfaces;

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	CNC_Expand_Push(CNC_EV_FILL, sx, sy, dx, dy, (int)color, 0, 0, 0, NULL, 0);
}

void Set_Logic_Page(GraphicViewPortClass &ptr)
{
	LogicPage = &ptr;
	CNC_Expand_Push(CNC_EV_WINDOW, 5, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Load_Title_Screen(char const *name, GraphicViewPortClass *page,
	unsigned char *palette)
{
	(void)page;
	(void)palette;
	CNC_Expand_Push(CNC_EV_WINDOW, 6, 0, 0, 0, 0, 0, 0, 0,
		name, name ? (int)strlen(name) : 0);
}

void Blit_Hid_Page_To_Seen_Buff(void)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 7, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 3, x, y, w, h, 0, 0, 0, NULL, 0);
}

void Draw_Caption(int text, int x, int y, int w)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 4, text, x, y, w, 0, 0, 0, NULL, 0);
}

void Call_Back(void)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 8, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Hide_Mouse(void)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 1, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Show_Mouse(void)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 2, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 9, x1, y1, x2, y2, 0, 0, 0, NULL, 0);
}

void Conditional_Show_Mouse(void)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 10, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, bool decorative)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 11, x, y, w, h, (int)style,
		decorative ? 1 : 0, 0, NULL, 0);
}

void const * Hires_Retrieve(char const *name)
{
	static int Shape;
	CNC_Expand_Push(CNC_EV_WINDOW, 12, 0, 0, 0, 0, 0, 0, 0,
		name, name ? (int)strlen(name) : 0);
	return(&Shape);
}

void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width,
	int const *tabs)
{
	(void)tabs;
	CNC_Expand_Push(CNC_EV_PRINT, (int)x, (int)y, (int)fore, (int)back,
		(int)flag, (int)width, 0, 0, text,
		text ? (int)strlen(text) : 0);
}
