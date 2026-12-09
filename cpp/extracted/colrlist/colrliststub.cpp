// The behaviour the colour list's drawing closure carries -- recorders, not
// paint.
//
// `COLRLIST.CPP:244-275` draws one entry: it prints the text through
// `Conquer_Clip_Text_Print`, and for the boxed/barred/inverted selected styles
// it asks `LogicPage` for a rectangle. The arithmetic of that routine is the
// module; the display calls it makes are the closure declared in
// `colrliststub.h`. This file supplies those calls for the C++ side of the
// differential harness, recording what was asked for so the Rust side can be
// compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/colrlist_diff.cpp`
// (one definition per translation unit, identical tokens). The accessor is a
// plain C symbol both sides declare.
#include "colrlist.h"

struct CNC_ColorList_Record {
	int PrintCalls;
	int PrintX[8];
	int PrintY[8];
	int PrintText[8];
	int PrintLength[8];
	int PrintFore[8];
	int PrintBack[8];
	int PrintFlags[8];
	int PrintWidth[8];

	int DrawRectCalls;
	int DrawRectX1[4];
	int DrawRectY1[4];
	int DrawRectX2[4];
	int DrawRectY2[4];
	int DrawRectColor[4];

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

static CNC_ColorList_Record Record;
static GraphicViewPortClass ThePage;

/* The font-derived line height (`LIST.CPP:107`), supplied by the harness. */
int CNC_ColorList_LineHeight = 10;

extern "C" void CNC_ColorList_LineHeight_Set(int height)
{
	CNC_ColorList_LineHeight = height;
}

GraphicViewPortClass *LogicPage = &ThePage;

void GraphicViewPortClass::Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	int i = Record.DrawRectCalls;
	if (i < 4) {
		Record.DrawRectX1[i] = sx;
		Record.DrawRectY1[i] = sy;
		Record.DrawRectX2[i] = dx;
		Record.DrawRectY2[i] = dy;
		Record.DrawRectColor[i] = (int)color;
	}
	Record.DrawRectCalls++;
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

/* `INLINE.H:921`'s resource lookup, supplied as a stable per-call buffer. The
** shipped tables are display state; the harness only needs the pointer to be
** stable for as long as the list holds it. */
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

extern "C" const CNC_ColorList_Record *CNC_ColorList_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_ColorList_Record_Reset(void)
{
	Record = CNC_ColorList_Record();
	for (int i = 0; i < 8; i++) {
		Record.PrintX[i] = Record.PrintY[i] = -1;
		Record.PrintText[i] = Record.PrintLength[i] = -1;
		Record.PrintFore[i] = Record.PrintBack[i] = -1;
		Record.PrintFlags[i] = Record.PrintWidth[i] = -1;
		Record.TextStringArg[i] = Record.TextStringFirst[i] = -1;
		Record.TextStringLength[i] = -1;
	}
	for (int i = 0; i < 4; i++) {
		Record.DrawRectX1[i] = Record.DrawRectY1[i] = -1;
		Record.DrawRectX2[i] = Record.DrawRectY2[i] = -1;
		Record.DrawRectColor[i] = -1;
		Record.FillRectX1[i] = Record.FillRectY1[i] = -1;
		Record.FillRectX2[i] = Record.FillRectY2[i] = -1;
		Record.FillRectColor[i] = -1;
	}
}
