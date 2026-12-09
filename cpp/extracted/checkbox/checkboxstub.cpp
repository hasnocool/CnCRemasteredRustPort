// The behaviour the checkbox's drawing and action closure carries -- records,
// not paint.
//
// `CHECKBOX.CPP:55-69` hides the mouse, draws a depressed box, fills it, fills
// it light green when checked, and shows the mouse again. `CHECKBOX.CPP:89-99`
// toggles `IsOn` on a left release and hands the event to the base `Action`,
// which reads the cursor through `Get_Mouse_X`/`Get_Mouse_Y`. This file supplies
// those calls for the C++ side of the differential harness, recording what was
// asked for so the Rust side can be compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/checkbox_diff.cpp`
// (one definition per translation unit, identical tokens). The accessors are
// plain C symbols both sides declare.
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
};

struct CNC_CheckBox_Mouse {
	int X;
	int Y;
};

static CNC_CheckBox_Record Record;
static CNC_CheckBox_Mouse TheMouse;
static GraphicViewPortClass ThePage;

GraphicViewPortClass *LogicPage = &ThePage;

ControlClass *ControlClass::StuckOn = 0;

void Hide_Mouse(void)
{
	Record.HideMouse++;
}

void Show_Mouse(void)
{
	Record.ShowMouse++;
}

int Get_Mouse_X(void)
{
	return TheMouse.X;
}

int Get_Mouse_Y(void)
{
	return TheMouse.Y;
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
	}
}

extern "C" void CNC_CheckBox_Mouse_Set(int x, int y)
{
	TheMouse.X = x;
	TheMouse.Y = y;
}

extern "C" int CNC_CheckBox_Mouse_Get_X(void)
{
	return TheMouse.X;
}

extern "C" int CNC_CheckBox_Mouse_Get_Y(void)
{
	return TheMouse.Y;
}
