// The state and display closure `gauge.cpp` carries -- the gadget statics, the
// color scheme and the recorders, not paint.
//
// `REDALERT/GAUGE.CPP` draws through `LogicPage`/`SeenBuff`, hides the mouse,
// and paints with `Draw_Box` and `GraphicViewPortClass::Fill_Rect`, taking the
// colorized fill color from `GadgetClass::Get_Color_Scheme()->Bright`. Those
// are the display layer, not this unit's arithmetic: this TU supplies them for
// the C++ side and is translated with the module, so the Rust side owns the
// same pieces of state.
//
// The recorders let the differential harness compare the constructed gadget
// geometry and every painted call without a screen. The record layout is
// repeated verbatim in `cpp/harness/gauge_diff.cpp` (one definition per
// translation unit, identical tokens). The C accessors are plain C symbols
// both sides declare.
#include "gauge.h"

/* `GADGET.CPP:64`, body verbatim. */
GadgetClass *GadgetClass::StuckOn = 0;

/* `GADGET.H:245`'s active scheme; the harness sets `Bright` with
** `CNC_Gauge_Color_Set`. */
static RemapControlType Scheme;
RemapControlType *GadgetClass::ColorScheme = &Scheme;

void CNC_Gauge_Color_Set(int bright)
{
	Scheme.Bright = (unsigned char)bright;
}

/* `EXTERNS.H`'s display pages; only their addresses are compared. */
GraphicViewPortClass SeenBuff;
static GraphicViewPortClass OtherPage;
GraphicViewPortClass *LogicPage = &SeenBuff;

/* `WIN32LIB/MOUSE.H:114-117`'s cursor position; the harness places it. */
int CNC_Gauge_MouseX = 0;
int CNC_Gauge_MouseY = 0;

int Get_Mouse_X(void)
{
	return CNC_Gauge_MouseX;
}

int Get_Mouse_Y(void)
{
	return CNC_Gauge_MouseY;
}

/* The record of everything the closure was asked to do. */
struct CNC_Gauge_Record {
	int HideCalls;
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
};

static CNC_Gauge_Record Record;

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	(void)x1;
	(void)y1;
	(void)x2;
	(void)y2;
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

extern "C" const CNC_Gauge_Record *CNC_Gauge_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_Gauge_Record_Reset(void)
{
	Record = CNC_Gauge_Record();
	for (int i = 0; i < 8; i++) {
		Record.BoxX[i] = -1;
		Record.BoxY[i] = -1;
		Record.BoxW[i] = -1;
		Record.BoxH[i] = -1;
		Record.BoxStyle[i] = -1;
		Record.BoxFilled[i] = -1;
		Record.FillX1[i] = -1;
		Record.FillY1[i] = -1;
		Record.FillX2[i] = -1;
		Record.FillY2[i] = -1;
		Record.FillColor[i] = -1;
	}
}

extern "C" void CNC_Gauge_Mouse_Set(int x, int y)
{
	CNC_Gauge_MouseX = x;
	CNC_Gauge_MouseY = y;
}

extern "C" void CNC_Gauge_Logic_Page_Set(int seen)
{
	LogicPage = seen ? &SeenBuff : &OtherPage;
}
