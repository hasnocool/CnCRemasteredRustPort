// The behaviour the slider's closure carries -- recorders, not paint.
//
// `SLIDER.CPP`'s `Draw_Me`/`Draw_Thumb` hide and show the mouse and draw two
// boxes; `GaugeClass::Draw_Me` additionally draws the gauge body and, when
// colorized, a fill. The arithmetic of those routines is the module; the
// display calls they make are the closure declared in `sliderstub.h`. This
// file supplies those calls for the C++ side of the differential harness,
// recording what was asked for so the Rust side can be compared against it
// without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/slider_diff.cpp`
// (one definition per translation unit, identical tokens). The accessors are
// plain C symbols both sides declare.
#include "slider.h"

/* `GADGET.CPP:83-84`: the shipped grey scheme and the active pointer. The
** slider sets `IsColorized = 0`, but the gauge body still reads the pointer
** shape, so it is supplied here. */
static RemapControlType TheScheme = {15};
RemapControlType * GaugeClass::ColorScheme = &TheScheme;

/* `GADGET.CPP:65`: the sticky gadget, null until a press over a sticky
** gadget. The shipped build defines it in `GADGET.CPP`; this TU supplies the
** one `GaugeClass::Sticky_Process` writes. */
GaugeClass * GaugeClass::StuckOn = 0;

/* `WIN32LIB/DRAWBUFF.H:62` and `EXTERNS.H:127`. `LogicPage` is bound to
** `SeenBuff` so the shipped identity test takes the hide/show branch. */
GraphicViewPortClass ThePage;
GraphicViewPortClass SeenBuff;
GraphicViewPortClass * LogicPage = &SeenBuff;

struct CNC_Slider_Record {
	int HideCalls;
	int HideX1[8];
	int HideY1[8];
	int HideX2[8];
	int HideY2[8];
	int ShowCalls;

	int BoxCalls;
	int BoxX[8];
	int BoxY[8];
	int BoxW[8];
	int BoxH[8];
	int BoxStyle[8];
	int BoxFilled[8];

	int FillCalls;
	int FillX1[8];
	int FillY1[8];
	int FillX2[8];
	int FillY2[8];
	int FillColor[8];

	int MouseX;
	int MouseY;
};

static CNC_Slider_Record Record;

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	int i = Record.HideCalls;
	if (i < 8) {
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

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)
{
	int i = Record.BoxCalls;
	if (i < 8) {
		Record.BoxX[i] = x;
		Record.BoxY[i] = y;
		Record.BoxW[i] = w;
		Record.BoxH[i] = h;
		Record.BoxStyle[i] = (int)up;
		Record.BoxFilled[i] = filled ? 1 : 0;
	}
	Record.BoxCalls++;
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	int i = Record.FillCalls;
	if (i < 8) {
		Record.FillX1[i] = sx;
		Record.FillY1[i] = sy;
		Record.FillX2[i] = dx;
		Record.FillY2[i] = dy;
		Record.FillColor[i] = (int)color;
	}
	Record.FillCalls++;
}

int Get_Mouse_X(void)
{
	return (Record.MouseX);
}

int Get_Mouse_Y(void)
{
	return (Record.MouseY);
}

extern "C" const CNC_Slider_Record * CNC_Slider_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Slider_Record_Reset(void)
{
	Record = CNC_Slider_Record();
	for (int i = 0; i < 8; i++) {
		Record.HideX1[i] = Record.HideY1[i] = Record.HideX2[i] = Record.HideY2[i] = -1;
		Record.BoxX[i] = Record.BoxY[i] = Record.BoxW[i] = Record.BoxH[i] = -1;
		Record.BoxStyle[i] = Record.BoxFilled[i] = -1;
		Record.FillX1[i] = Record.FillY1[i] = Record.FillX2[i] = Record.FillY2[i] = -1;
		Record.FillColor[i] = -1;
	}
	Record.MouseX = 0;
	Record.MouseY = 0;
}

extern "C" void CNC_Slider_Set_Mouse(int x, int y)
{
	Record.MouseX = x;
	Record.MouseY = y;
}
