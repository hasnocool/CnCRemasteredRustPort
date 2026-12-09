// The behaviour the check-list's closure carries -- recorders, not paint.
//
// `CHEKLIST.CPP`'s `Draw_Entry` prints through `Conquer_Clip_Text_Print` and
// asks `LogicPage` for a fill; its base `ListClass::Action` reads
// `Get_Mouse_Y`; the constructor reads the font-derived `LineHeight`. Those
// are inputs and recorders, not this unit's arithmetic. This file supplies
// them for the C++ side of the differential harness, recording what was
// asked for so the Rust side can be compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/cheklist_diff.cpp`
// (one definition per translation unit, identical tokens). The accessor is a
// plain C symbol both sides declare.
#include "cheklist.h"

struct CNC_ChekList_Record {
	int PrintCalls;
	int PrintX[8];
	int PrintY[8];
	int PrintText[8];
	int PrintLength[8];
	int PrintFore[8];
	int PrintBack[8];
	int PrintFlags[8];
	int PrintWidth[8];

	int FillRectCalls;
	int FillRectX1[4];
	int FillRectY1[4];
	int FillRectX2[4];
	int FillRectY2[4];
	int FillRectColor[4];

	int TextStringCalls;
	int TextStringArg[8];
	int TextStringFirst[8];
	int TextStringLength[8];
};

static CNC_ChekList_Record Record;
static GraphicViewPortClass ThePage;

/* The font-derived line height (`LIST.CPP:122-124`), supplied by the harness.
** The shipped constructor computes `FontHeight+FontYSpacing-1`; the stub
** takes the already-derived value because font state is display state. */
int CNC_ChekList_LineHeight = 10;

/* `GADGET.CPP:84`'s static scheme, narrowed to the one pointer `Draw_Entry`
** reads through. */
RemapControlType *GadgetClass::ColorScheme = 0;

/* `GADGET.H`'s shipped `StuckOn` static; the inline `Sticky_Process` writes
** it. */
ControlClass *ControlClass::StuckOn = 0;

static int TheMouseY;

GraphicViewPortClass *LogicPage = &ThePage;

extern "C" void CNC_ChekList_Mouse_Y_Set(int y)
{
	TheMouseY = y;
}

extern "C" int CNC_ChekList_Mouse_Y_Get(void)
{
	return TheMouseY;
}

extern "C" void CNC_ChekList_LineHeight_Set(int height)
{
	CNC_ChekList_LineHeight = height;
}

extern "C" void CNC_ChekList_Scheme_Color_Set(unsigned char color)
{
	static RemapControlType scheme;
	scheme.Shadow = color;
	GadgetClass::ColorScheme = &scheme;
}

int Get_Mouse_Y(void)
{
	return TheMouseY;
}

/* `JSHELL.H:173-178`: the shipped clamp, no ordering swap. */
int Bound(int original, int min, int max)
{
	if (original < min) return(min);
	if (original > max) return(max);
	return(original);
}

/* `INLINE.H`'s resource lookup, supplied as a stable per-call buffer with
** the same `item<N>` contents the Rust recorder gives. */
char const * Text_String(int string)
{
	static char buffers[32][16];
	static int next = 0;
	char * buffer = buffers[next++ % 32];
	int value = string;
	int length = 0;

	buffer[length++] = 'i';
	buffer[length++] = 't';
	buffer[length++] = 'e';
	buffer[length++] = 'm';
	if (value < 0) {
		buffer[length++] = '-';
		value = -value;
	}
	char digits[10];
	int count = 0;
	do {
		digits[count++] = (char)('0' + value % 10);
		value /= 10;
	} while (value && count < 10);
	while (count) {
		buffer[length++] = digits[--count];
	}
	buffer[length] = 0;

	int i = Record.TextStringCalls;
	if (i < 8) {
		Record.TextStringArg[i] = string;
		Record.TextStringFirst[i] = (unsigned char)buffer[0];
		Record.TextStringLength[i] = length;
	}
	Record.TextStringCalls++;
	return buffer;
}

/* The case-insensitive compare `Remove_Item`/`Set_Selected_Index` use. */
int stricmp(char const * first, char const * second)
{
	while (*first && *second) {
		int a = *first;
		int b = *second;
		if (a >= 'A' && a <= 'Z') a += 'a' - 'A';
		if (b >= 'A' && b <= 'Z') b += 'a' - 'A';
		if (a != b) {
			return a - b;
		}
		first++;
		second++;
	}
	return (unsigned char)*first - (unsigned char)*second;
}

int sprintf(char * buffer, char const * format, ...)
{
	(void)format;
	/* The module's only call copies the item text verbatim (`"%s"`-less
	** `sprintf(&buffer[2], obj->Text)`); record the copy length. */
	int length = 0;
	if (format) {
		while (format[length]) length++;
		for (int i = 0; i <= length; i++) {
			buffer[i] = format[i];
		}
	}
	return length;
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	int i = Record.FillRectCalls;
	if (i < 4) {
		Record.FillRectX1[i] = sx;
		Record.FillRectY1[i] = sy;
		Record.FillRectX2[i] = dx;
		Record.FillRectY2[i] = dy;
		Record.FillRectColor[i] = (int)color;
	}
	Record.FillRectCalls++;
}

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag,
	int width, int const * tabs)
{
	(void)tabs;
	int i = Record.PrintCalls;
	if (i < 8) {
		Record.PrintX[i] = (int)x;
		Record.PrintY[i] = (int)y;
		Record.PrintText[i] = text ? (unsigned char)text[0] : -1;
		Record.PrintLength[i] = 0;
		if (text) {
			while (text[Record.PrintLength[i]]) Record.PrintLength[i]++;
		}
		Record.PrintFore[i] = fore ? (int)fore->Color : -1;
		Record.PrintBack[i] = (int)back;
		Record.PrintFlags[i] = (int)flag;
		Record.PrintWidth[i] = width;
	}
	Record.PrintCalls++;
}

extern "C" const CNC_ChekList_Record *CNC_ChekList_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_ChekList_Record_Reset(void)
{
	Record = CNC_ChekList_Record();
	for (int i = 0; i < 8; i++) {
		Record.PrintX[i] = Record.PrintY[i] = -1;
		Record.PrintText[i] = Record.PrintLength[i] = -1;
		Record.PrintFore[i] = Record.PrintBack[i] = -1;
		Record.PrintFlags[i] = Record.PrintWidth[i] = -1;
		Record.TextStringArg[i] = Record.TextStringFirst[i] = -1;
		Record.TextStringLength[i] = -1;
	}
	for (int i = 0; i < 4; i++) {
		Record.FillRectX1[i] = Record.FillRectY1[i] = -1;
		Record.FillRectX2[i] = Record.FillRectY2[i] = -1;
		Record.FillRectColor[i] = -1;
	}
}
