#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the Red Alert expansion dialog's closure carries -- scripts and
// recorders, not a screen.
//
// `REDALERT/EXPAND.CPP` is the dialog arithmetic: the gadget layout, the
// scenario file scan, the redraw pass and the input switch. Everything it calls
// that is not that arithmetic lives here (C++ side) or in
// `rust/cnc_expand/src/lib.rs` (Rust side), so the differential harness can
// compare both without a display, a font, a MIX archive or a disk:
//
//   * the scripted file table and file body the two `CCFileClass` calls read;
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the font metrics the `TextButtonClass` `-1` measurement consumes and the
//     font-derived `LineHeight` the list takes as an input;
//   * the Counterstrike-installed answer `Expansion_CS_Present` returns;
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
static int LineHeight = 9;
static int FontHeight = 8;
static int FontSpacing = 2;
static int CSInstalled = 1;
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

void CNC_Seen_Width_Set(int width)
{
	SeenBuff.Width = width;
}

void CNC_Surfaces_Restored_Set(int value)
{
	AllSurfaces.SurfacesRestored = value;
}

void CNC_CS_Installed_Set(int value)
{
	CSInstalled = value;
}

extern "C" void CNC_Expand_Reset(void)
{
	CNC_Expand_Record_Reset();
	CNC_File_Clear();
	CNC_Input_Clear();
	strncpy(FileText, "", sizeof(FileText)-1);
	FileText[sizeof(FileText)-1] = '\0';
	LineHeight = 9;
	FontHeight = 8;
	FontSpacing = 2;
	CSInstalled = 1;
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	LogicPage = &SeenBuff;
	AllSurfaces.SurfacesRestored = 0;
	memset(ShapeBufferStorage, 0, sizeof(ShapeBufferStorage));
	Scen.Scenario = 0;
	Scen.ScenarioName[0] = '\0';
	Whom = HOUSE_GOOD;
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

int CNC_CS_Installed(void)
{
	CNC_Expand_Push(CNC_EV_CS_PRESENT, CSInstalled, 0, 0, 0, 0, 0, 0, 0,
		NULL, 0);
	return(CSInstalled);
}

int String_Pixel_Width(char const *text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

int Char_Pixel_Width(char)
{
	return(6);
}

// `FUNCTION.H`'s text lookup, supplied as stable per-call buffers.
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
	} else if (text == TXT_NEW_MISSIONS) {
		strcpy(buffer, "New Missions");
	} else if (text == TXT_ALLIES) {
		strcpy(buffer, "Allies");
	} else if (text == TXT_SOVIET) {
		strcpy(buffer, "Soviet");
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
GraphicViewPortClass *LogicPage = &SeenBuff;
RemapControlType CNC_ColorScheme;
PaletteClass CCPalette;
ScenarioClass Scen;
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

void PaletteClass::Set(int time, void (*callback)(void)) const
{
	(void)callback;
	CNC_Expand_Push(CNC_EV_WINDOW, 13, time, 0, 0, 0, 0, 0, 0, NULL, 0);
}

void Load_Title_Page(bool visible)
{
	CNC_Expand_Push(CNC_EV_WINDOW, 6, visible ? 1 : 0, 0, 0, 0, 0, 0, 0,
		NULL, 0);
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

bool Is_Counterstrike_Installed(void)
{
	return(CNC_CS_Installed() != 0);
}

void const * MFCD::Retrieve(char const *name)
{
	static int Shape;
	CNC_Expand_Push(CNC_EV_WINDOW, 12, 0, 0, 0, 0, 0, 0, 0,
		name, name ? (int)strlen(name) : 0);
	return(&Shape);
}

void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag, int width,
	int const *tabs)
{
	(void)fore;
	(void)tabs;
	CNC_Expand_Push(CNC_EV_PRINT, (int)x, (int)y, (int)back,
		(int)flag, (int)width, 0, 0, 0, text,
		text ? (int)strlen(text) : 0);
}

// `SCENARIO.CPP:1990-2018`, body verbatim for the shipped (non-FIXIT_CSII)
// build.
void ScenarioClass::Set_Scenario_Name(char const *name)
{
	if (name != NULL) {
		strncpy(ScenarioName, name, sizeof(ScenarioName));
		ScenarioName[sizeof(ScenarioName)-1] = '\0';

		char buf[3];
		memcpy(buf, &ScenarioName[3], 2);
		buf[2] = '\0';
		Scenario = atoi(buf);
	}
	CNC_Expand_Push(CNC_EV_SCENARIO, Scenario, 0, 0, 0, 0, 0, 0, 0,
		name, name ? (int)strlen(name) : 0);
}
