// The behaviour the help's closure carries -- recorders, not paint.
//
// `HELP.CPP`'s own bodies are the module: the pop-up timer state, the two
// renderer branches, the cost line, the edge clamping, the overlap list and the
// tactical-position reset. The object-model calls they make are declared in
// `helpstub.h`. This file supplies those calls for the C++ side of the
// differential harness, recording what was asked for so the Rust side can be
// compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/help_diff.cpp` (one
// definition per translation unit, identical tokens). The accessor is a plain
// C symbol both sides declare.
#include "help.h"

#include <string.h>

struct CNC_Help_Record {
	int BaseInitClearCalls;
	int BaseAICalls;
	int BaseAIInput[4];
	int BaseAIX[4];
	int BaseAIY[4];
	int BaseDrawItCalls;
	int BaseDrawItComplete[4];
	int BaseScrollMapCalls;
	int BaseScrollFacing[4];
	int BaseScrollDistance[4];
	int BaseScrollReally[4];
	int BaseSetTacticalCalls;
	unsigned BaseSetTacticalCoord[4];

	int MouseX;
	int MouseY;

	int RefreshCalls;
	int RefreshCell[4];
	int RefreshList[4][4];

	int OverlapListCalls;
	char OverlapText[4][32];
	int OverlapX[4];
	int OverlapY[4];

	int WidthCalls;
	char WidthString[4][32];
	unsigned WidthResult[4];

	int PrintCalls;
	int PrintKind[4];
	int PrintTextNum[4];
	char PrintString[4][32];
	unsigned PrintX[4];
	unsigned PrintY[4];
	unsigned PrintFore[4];
	unsigned PrintBack[4];
	unsigned PrintFlag[4];

	int LockCalls;
	int UnlockCalls;
	int LockResult;

	int RectCalls;
	int RectSX[4];
	int RectSY[4];
	int RectDX[4];
	int RectDY[4];
	int RectColor[4];

	int LineCalls;
	int LineSX[4];
	int LineSY[4];
	int LineDX[4];
	int LineDY[4];
	int LineColor[4];

	int TextStringCalls;
	char TextStringBuf[64];
};

static CNC_Help_Record Record;

GraphicViewPortClass *LogicPage;
char FontHeight;

static void copy_string(char *dest, char const *src, int max)
{
	int i = 0;
	if (src != 0) {
		while (src[i] != '\0' && i < max - 1) {
			dest[i] = src[i];
			i++;
		}
	}
	dest[i] = '\0';
}

/* The synthetic text the unit looks up. The shipped body extracts the game's
** string table entry; the table is not this unit's arithmetic, so the recorder
** answers a stable, position-independent string for the same text number. */
char const * Text_String(int string)
{
	int value = string;
	int i = 0;
	char digits[16];
	int n = 0;

	Record.TextStringCalls++;
	Record.TextStringBuf[0] = 'T';
	Record.TextStringBuf[1] = '#';
	i = 2;
	if (value < 0) {
		Record.TextStringBuf[i++] = '-';
		value = -value;
	}
	if (value == 0) {
		digits[n++] = '0';
	}
	while (value > 0 && n < 15) {
		digits[n++] = (char)('0' + value % 10);
		value /= 10;
	}
	while (n > 0) {
		Record.TextStringBuf[i++] = digits[--n];
	}
	Record.TextStringBuf[i] = '\0';
	return Record.TextStringBuf;
}

/* `WIN32LIB/FONT.H:71`. The real width needs the game's font; the recorder
** answers a stable width so both sides' geometry is comparable. */
unsigned int String_Pixel_Width(char const *string)
{
	unsigned int width = 0;
	int i = Record.WidthCalls;
	if (i < 4) {
		copy_string(Record.WidthString[i], string, 32);
	}
	Record.WidthCalls++;
	if (string != 0) {
		while (string[width] != '\0') {
			width++;
		}
	}
	if (i < 4) {
		Record.WidthResult[i] = width * 7U;
	}
	return(width * 7U);
}

int Get_Mouse_X(void)
{
	return Record.MouseX;
}

int Get_Mouse_Y(void)
{
	return Record.MouseY;
}

CELL Coord_Cell(COORDINATE coord)
{
	/* The shipped composite's bitfields: `COORD.CPP:69-74`. */
	unsigned int high = (unsigned int)(coord >> 16);
	return (CELL)(((high & 0xFF00U) >> 2) | ((unsigned int)(coord >> 8) & 0xFFU));
}

bool GraphicViewPortClass::Lock(void)
{
	Record.LockCalls++;
	return Record.LockResult != 0;
}

bool GraphicViewPortClass::Unlock(void)
{
	Record.UnlockCalls++;
	return true;
}

void GraphicViewPortClass::Draw_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	int i = Record.RectCalls;
	if (i < 4) {
		Record.RectSX[i] = sx;
		Record.RectSY[i] = sy;
		Record.RectDX[i] = dx;
		Record.RectDY[i] = dy;
		Record.RectColor[i] = (int)color;
	}
	Record.RectCalls++;
}

void GraphicViewPortClass::Draw_Line(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	int i = Record.LineCalls;
	if (i < 4) {
		Record.LineSX[i] = sx;
		Record.LineSY[i] = sy;
		Record.LineDX[i] = dx;
		Record.LineDY[i] = dy;
		Record.LineColor[i] = (int)color;
	}
	Record.LineCalls++;
}

TabClass::TabClass(void)
{
}

void TabClass::Init_Clear(void)
{
	Record.BaseInitClearCalls++;
}

void TabClass::AI(KeyNumType & input, int x, int y)
{
	int i = Record.BaseAICalls;
	if (i < 4) {
		Record.BaseAIInput[i] = (int)input;
		Record.BaseAIX[i] = x;
		Record.BaseAIY[i] = y;
	}
	Record.BaseAICalls++;
}

void TabClass::Draw_It(bool complete)
{
	int i = Record.BaseDrawItCalls;
	if (i < 4) {
		Record.BaseDrawItComplete[i] = complete ? 1 : 0;
	}
	Record.BaseDrawItCalls++;
}

bool TabClass::Scroll_Map(DirType facing, int & distance, bool really)
{
	int i = Record.BaseScrollMapCalls;
	if (i < 4) {
		Record.BaseScrollFacing[i] = (int)facing;
		Record.BaseScrollDistance[i] = distance;
		Record.BaseScrollReally[i] = really ? 1 : 0;
	}
	Record.BaseScrollMapCalls++;
	return true;
}

void TabClass::Set_Tactical_Position(COORDINATE coord)
{
	int i = Record.BaseSetTacticalCalls;
	if (i < 4) {
		Record.BaseSetTacticalCoord[i] = (unsigned)coord;
	}
	Record.BaseSetTacticalCalls++;
}

void TabClass::Refresh_Cells(CELL cell, short const *list)
{
	int i = Record.RefreshCalls;
	if (i < 4) {
		int j;
		Record.RefreshCell[i] = (int)cell;
		for (j = 0; j < 4; j++) {
			Record.RefreshList[i][j] = (int)list[j];
		}
	}
	Record.RefreshCalls++;
}

/* The synthetic overlap list. The shipped body builds the list from the text
** and the font metrics; those belong to the display, so the recorder answers a
** deterministic list for the same arguments. The Red Alert buffer is 60
** entries and the call has no `lines` argument. */
short const * TabClass::Text_Overlap_List(char const * text, int x, int y) const
{
	static short list[60];
	int i = Record.OverlapListCalls;
	int len = 0;
	int j;

	if (i < 4) {
		copy_string(Record.OverlapText[i], text, 32);
		Record.OverlapX[i] = x;
		Record.OverlapY[i] = y;
	}
	Record.OverlapListCalls++;

	if (text != 0) {
		while (text[len] != '\0') {
			len++;
		}
	}
	if (len == 0) {
		len = 1;
	}
	for (j = 0; j < 60; j++) {
		unsigned char ch = text != 0 ? (unsigned char)text[j % len] : 0;
		list[j] = (short)((j * 37 + x * 3 + y * 5 + ch) & 0x7FFF);
	}
	return list;
}

void Plain_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...)
{
	int i = Record.PrintCalls;
	if (i < 4) {
		Record.PrintKind[i] = 0;
		Record.PrintTextNum[i] = text;
		Record.PrintString[i][0] = '\0';
		Record.PrintX[i] = x;
		Record.PrintY[i] = y;
		Record.PrintFore[i] = fore;
		Record.PrintBack[i] = back;
		Record.PrintFlag[i] = (unsigned)flag;
	}
	Record.PrintCalls++;
}

void Plain_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...)
{
	int i = Record.PrintCalls;
	if (i < 4) {
		Record.PrintKind[i] = 1;
		Record.PrintTextNum[i] = -1;
		copy_string(Record.PrintString[i], text, 32);
		Record.PrintX[i] = x;
		Record.PrintY[i] = y;
		Record.PrintFore[i] = fore;
		Record.PrintBack[i] = back;
		Record.PrintFlag[i] = (unsigned)flag;
	}
	Record.PrintCalls++;
}

extern "C" const CNC_Help_Record * CNC_Help_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. Every
** argument slot starts at -1 so an unrecorded call can never read as a painted
** zero. The inputs are the closure's substitutes: the two mouse coordinates,
** the font height, and whether the logic page locks. */
extern "C" void CNC_Help_Record_Reset(void)
{
	int i, j;
	memset(&Record, 0, sizeof(Record));
	Record.BaseInitClearCalls = 0;
	Record.BaseAICalls = 0;
	Record.BaseDrawItCalls = 0;
	Record.BaseScrollMapCalls = 0;
	Record.BaseSetTacticalCalls = 0;
	for (i = 0; i < 4; i++) {
		Record.BaseAIInput[i] = -1;
		Record.BaseAIX[i] = -1;
		Record.BaseAIY[i] = -1;
		Record.BaseDrawItComplete[i] = -1;
		Record.BaseScrollFacing[i] = -1;
		Record.BaseScrollDistance[i] = -1;
		Record.BaseScrollReally[i] = -1;
		Record.BaseSetTacticalCoord[i] = 0xFFFFFFFFU;
		Record.RefreshCell[i] = -1;
		for (j = 0; j < 4; j++) {
			Record.RefreshList[i][j] = -1;
		}
		Record.OverlapText[i][0] = '\0';
		Record.OverlapX[i] = -1;
		Record.OverlapY[i] = -1;
		Record.WidthString[i][0] = '\0';
		Record.WidthResult[i] = 0;
		Record.PrintKind[i] = -1;
		Record.PrintTextNum[i] = -1;
		Record.PrintString[i][0] = '\0';
		Record.PrintX[i] = 0;
		Record.PrintY[i] = 0;
		Record.PrintFore[i] = 0;
		Record.PrintBack[i] = 0;
		Record.PrintFlag[i] = 0;
		Record.RectSX[i] = -1;
		Record.RectSY[i] = -1;
		Record.RectDX[i] = -1;
		Record.RectDY[i] = -1;
		Record.RectColor[i] = -1;
		Record.LineSX[i] = -1;
		Record.LineSY[i] = -1;
		Record.LineDX[i] = -1;
		Record.LineDY[i] = -1;
		Record.LineColor[i] = -1;
	}
	Record.MouseX = -7;
	Record.MouseY = -9;
	Record.RefreshCalls = 0;
	Record.OverlapListCalls = 0;
	Record.WidthCalls = 0;
	Record.PrintCalls = 0;
	Record.LockCalls = 0;
	Record.UnlockCalls = 0;
	Record.LockResult = 1;
	Record.RectCalls = 0;
	Record.LineCalls = 0;
	Record.TextStringCalls = 0;
	for (i = 0; i < 64; i++) {
		Record.TextStringBuf[i] = '\0';
	}
	FontHeight = 8;
	LogicPage = 0;
}

extern "C" void CNC_Help_Record_SetInputs(int mouse_x, int mouse_y,
	int font_height, int lock_result)
{
	Record.MouseX = mouse_x;
	Record.MouseY = mouse_y;
	FontHeight = (char)font_height;
	Record.LockResult = lock_result;
}

struct CNC_Help_Record_Initializer {
	CNC_Help_Record_Initializer() { CNC_Help_Record_Reset(); }
};
static CNC_Help_Record_Initializer TheInitializer;
