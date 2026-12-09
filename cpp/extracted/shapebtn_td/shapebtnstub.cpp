// The behaviour the shape button's drawing closure carries -- recorders, not
// paint.
//
// `SHAPEBTN.CPP:120-160` hides the mouse, chooses one of three shape indices
// from the button state, draws that shape, and shows the mouse again. The
// arithmetic of that routine is the module; the display and shape-file calls it
// makes are the closure declared in `shapebtnstub.h`. This file supplies those
// calls for the C++ side of the differential harness, recording what was asked
// for so the Rust side can be compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/shapebtn_td_diff.cpp`
// (one definition per translation unit, identical tokens). The accessor is a
// plain C symbol both sides declare.
#include "shapebtn.h"

struct CNC_ShapeButton_Record {
	int HideCalls;
	int HideX1[4];
	int HideY1[4];
	int HideX2[4];
	int HideY2[4];

	int ShowCalls;

	int ShapeCalls;
	int ShapeNum[4];
	int ShapeX[4];
	int ShapeY[4];
	int ShapeWindow[4];
	int ShapeFlags[4];
	int ShapeNull[4];
};

static CNC_ShapeButton_Record Record;
static GraphicViewPortClass ThePage;

GraphicViewPortClass *LogicPage = &ThePage;
GraphicViewPortClass SeenBuff;

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	int i = Record.HideCalls;
	if (i < 4) {
		Record.HideX1[i] = x1;
		Record.HideY1[i] = y1;
		Record.HideX2[i] = x2;
		Record.HideY2[i] = y2;
	}
	Record.HideCalls++;
}

void Conditional_Show_Mouse(void)
{
	Record.ShowCalls++;
}

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags)
{
	int i = Record.ShapeCalls;
	if (i < 4) {
		Record.ShapeNum[i] = shapenum;
		Record.ShapeX[i] = x;
		Record.ShapeY[i] = y;
		Record.ShapeWindow[i] = (int)window;
		Record.ShapeFlags[i] = (int)flags;
		Record.ShapeNull[i] = shapefile == 0 ? 1 : 0;
	}
	Record.ShapeCalls++;
}

extern "C" const CNC_ShapeButton_Record *CNC_ShapeButton_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_ShapeButton_Record_Reset(void)
{
	Record = CNC_ShapeButton_Record();
	for (int i = 0; i < 4; i++) {
		Record.HideX1[i] = Record.HideY1[i] = Record.HideX2[i] = Record.HideY2[i] = -1;
		Record.ShapeNum[i] = -1;
		Record.ShapeX[i] = Record.ShapeY[i] = -1;
		Record.ShapeWindow[i] = Record.ShapeFlags[i] = -1;
		Record.ShapeNull[i] = -1;
	}
}
