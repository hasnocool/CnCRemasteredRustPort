// The behaviour the checkbox's drawing closure carries -- recorders, not paint.
//
// `CHECKBOX.CPP:58-67` hides the mouse, draws a green depressed box, fills it,
// optionally draws the two diagonals of the check, and shows the mouse again.
// The arithmetic of that routine is the module; the display and dialog calls it
// makes are the closure declared in `checkboxstub.h`. This file supplies those
// calls for the C++ side of the differential harness, recording what was asked
// for so the Rust side can be compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/checkbox_td_diff.cpp`
// (one definition per translation unit, identical tokens). The accessor is a
// plain C symbol both sides declare.
#include "checkbox.h"

struct CNC_CheckBox_Record {
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;
	int BoxStyle;
	int BoxFilled;

	int FillCalls;
	int FillX1[4];
	int FillY1[4];
	int FillX2[4];
	int FillY2[4];
	int FillColor[4];

	int LineCalls;
	int LineX1[4];
	int LineY1[4];
	int LineX2[4];
	int LineY2[4];
	int LineColor[4];
};

static CNC_CheckBox_Record Record;
static GraphicViewPortClass ThePage;

GraphicViewPortClass *LogicPage = &ThePage;

void Hide_Mouse(void)
{
	Record.HideMouse++;
}

void Show_Mouse(void)
{
	Record.ShowMouse++;
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)
{
	if (Record.BoxCalls < 1) {
		Record.BoxX = x;
		Record.BoxY = y;
		Record.BoxW = w;
		Record.BoxH = h;
		Record.BoxStyle = (int)up;
		Record.BoxFilled = filled ? 1 : 0;
	}
	Record.BoxCalls++;
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	int i = Record.FillCalls;
	if (i < 4) {
		Record.FillX1[i] = sx;
		Record.FillY1[i] = sy;
		Record.FillX2[i] = dx;
		Record.FillY2[i] = dy;
		Record.FillColor[i] = (int)color;
	}
	Record.FillCalls++;
}

void GraphicViewPortClass::Draw_Line(int sx, int sy, int dx, int dy, unsigned char color)
{
	int i = Record.LineCalls;
	if (i < 4) {
		Record.LineX1[i] = sx;
		Record.LineY1[i] = sy;
		Record.LineX2[i] = dx;
		Record.LineY2[i] = dy;
		Record.LineColor[i] = (int)color;
	}
	Record.LineCalls++;
}

extern "C" const CNC_CheckBox_Record *CNC_CheckBox_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_CheckBox_Record_Reset(void)
{
	Record = CNC_CheckBox_Record();
	Record.BoxX = Record.BoxY = Record.BoxW = Record.BoxH = -1;
	Record.BoxStyle = Record.BoxFilled = -1;
	for (int i = 0; i < 4; i++) {
		Record.FillX1[i] = Record.FillY1[i] = Record.FillX2[i] = Record.FillY2[i] = -1;
		Record.FillColor[i] = -1;
		Record.LineX1[i] = Record.LineY1[i] = Record.LineX2[i] = Record.LineY2[i] = -1;
		Record.LineColor[i] = -1;
	}
}
