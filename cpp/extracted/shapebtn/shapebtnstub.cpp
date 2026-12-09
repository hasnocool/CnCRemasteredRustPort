// The behaviour the shape button's drawing closure carries -- recorders, not paint.
//
// `SHAPEBTN.CPP:120-160` asks the base for a redraw, hides the mouse when the
// logic page is the seen buffer, selects a shape number from the button state,
// draws that shape, and shows the mouse again. The arithmetic of that routine
// is the module; the display and shape calls it makes are the closure declared
// in `shapebtnstub.h`. This file supplies those calls for the C++ side of the
// differential harness, recording what was asked for so the Rust side can be
// compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/shapebtn_diff.cpp`
// (one definition per translation unit, identical tokens). The accessor is a
// plain C symbol both sides declare.
#include "shapebtn.h"

struct CNC_ShapeButton_Record {
	int HideMouse;
	int HideX1;
	int HideY1;
	int HideX2;
	int HideY2;
	int ShowMouse;

	int ShapeCalls;
	const void *ShapeData;
	int ShapeNum;
	int ShapeX;
	int ShapeY;
	int ShapeWindow;
	int ShapeFlags;
};

static CNC_ShapeButton_Record Record;
static GraphicViewPortClass OtherPage;

GraphicViewPortClass SeenBuff;
GraphicViewPortClass *LogicPage = &SeenBuff;

/* `2KEYFRAM.CPP:46-54`'s shipped header, read at its byte offsets. */
struct KeyFrameHeader {
	unsigned short frames;
	unsigned short x;
	unsigned short y;
	unsigned short width;
	unsigned short height;
	unsigned short largest_frame_size;
	short flags;
};

unsigned short Get_Build_Frame_Width(void const * dataptr)
{
	if (dataptr) {
		return(((KeyFrameHeader const *)dataptr)->width);
	}
	return(0);
}

unsigned short Get_Build_Frame_Height(void const * dataptr)
{
	if (dataptr) {
		return(((KeyFrameHeader const *)dataptr)->height);
	}
	return(0);
}

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	if (Record.HideMouse < 1) {
		Record.HideX1 = x1;
		Record.HideY1 = y1;
		Record.HideX2 = x2;
		Record.HideY2 = y2;
	}
	Record.HideMouse++;
}

void Conditional_Show_Mouse(void)
{
	Record.ShowMouse++;
}

void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags)
{
	if (Record.ShapeCalls < 1) {
		Record.ShapeData = shapefile;
		Record.ShapeNum = shapenum;
		Record.ShapeX = x;
		Record.ShapeY = y;
		Record.ShapeWindow = (int)window;
		Record.ShapeFlags = (int)flags;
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
	Record.HideX1 = Record.HideY1 = Record.HideX2 = Record.HideY2 = -1;
	Record.ShapeData = 0;
	Record.ShapeNum = Record.ShapeX = Record.ShapeY = -1;
	Record.ShapeWindow = Record.ShapeFlags = -1;
}

/* The shipped global points at the seen buffer; the harness can move it away
** to observe the `LogicPage == &SeenBuff` gate's other branch. */
extern "C" void CNC_ShapeButton_Set_Logic_Page(int on_seen)
{
	LogicPage = on_seen ? &SeenBuff : &OtherPage;
}
