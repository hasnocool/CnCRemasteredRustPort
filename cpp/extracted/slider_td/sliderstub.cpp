// The state and display closure `slider.cpp` carries -- the gadget statics,
// the shape lookup, the peers it builds, and recorders, not paint.
//
// `SLIDER.CPP:59-91` builds two `ShapeButtonClass` peers when the slider does
// not belong to a list (`MixFileClass::Retrieve("BTN-PLUS.SHP")` and
// `"BTN-MINS.SHP"`), points their `Peer` back at the slider, adds them to the
// gadget list and flags them for redraw. Those are the object model and the
// display layer, not this unit's arithmetic: this TU supplies them for the
// C++ side and is translated with the module, so the Rust side owns the same
// pieces of state.
//
// The recorders let the differential harness compare the constructed gadget
// geometry, the shape lookups, the peer wiring and every painted call without
// a screen. The record layout is repeated verbatim in
// `cpp/harness/slider_td_diff.cpp` (one definition per translation unit,
// identical tokens). The C accessors are plain C symbols both sides declare.
#include "slider.h"

/* `GADGET.CPP:64`, body verbatim. */
GadgetClass *GadgetClass::StuckOn = 0;

/* `EXTERNS.H:361`'s display pages; only their addresses are compared. */
GraphicViewPortClass SeenBuff;
static GraphicViewPortClass OtherPage;
GraphicViewPortClass *LogicPage = &SeenBuff;

/* `WIN32LIB/MOUSE.H:114-117`'s cursor position; the harness places it. */
int CNC_Slider_MouseX = 0;
int CNC_Slider_MouseY = 0;

int Get_Mouse_X(void)
{
	return CNC_Slider_MouseX;
}

int Get_Mouse_Y(void)
{
	return CNC_Slider_MouseY;
}

/* The record of everything the closure was asked to do. */
struct CNC_Slider_Record {
	int RetrieveCalls;
	int RetrieveName[4];

	int GadgetCalls;
	int GadgetID[4];
	int GadgetX[4];
	int GadgetY[4];
	int GadgetHasShape[4];

	int AddCalls;
	int AddX[4];
	int AddFromID[4];

	int MakePeerCalls;
	int MakePeerID[4];
	int MakePeerX[4];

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
	int FillX1[4];
	int FillY1[4];
	int FillX2[4];
	int FillY2[4];
	int FillColor[4];
};

static CNC_Slider_Record Record;

/* The two shape names this unit retrieves, in the shipped order. */
static char PlusShapeTag;
static char MinusShapeTag;

/* `MIXFILE.CPP`'s lookup, narrowed to the two names the slider passes. The
** returned pointers are distinct and stable; the name is what the harness
** compares. */
static int CNC_Slider_Strcmp(char const * left, char const * right)
{
	while (*left && *left == *right) {
		left++;
		right++;
	}
	return ((int)(unsigned char)*left - (int)(unsigned char)*right);
}

void const * MixFileClass::Retrieve(char const * name)
{
	int i = Record.RetrieveCalls;
	if (i < 4) {
		Record.RetrieveName[i] =
			(name && CNC_Slider_Strcmp(name, "BTN-PLUS.SHP") == 0) ? 1 :
			(name && CNC_Slider_Strcmp(name, "BTN-MINS.SHP") == 0) ? 2 : 0;
	}
	Record.RetrieveCalls++;
	return (name && name[4] == 'P') ? (void const *)&PlusShapeTag
		: (void const *)&MinusShapeTag;
}

void CNC_Slider_Gadget_Built(unsigned id, void const * shape, int x, int y)
{
	int i = Record.GadgetCalls;
	if (i < 4) {
		Record.GadgetID[i] = (int)id;
		Record.GadgetX[i] = x;
		Record.GadgetY[i] = y;
		Record.GadgetHasShape[i] = shape ? 1 : 0;
	}
	Record.GadgetCalls++;
}

void CNC_Slider_Make_Peer(unsigned id, int x)
{
	int i = Record.MakePeerCalls;
	if (i < 4) {
		Record.MakePeerID[i] = (int)id;
		Record.MakePeerX[i] = x;
	}
	Record.MakePeerCalls++;
}

/* `LINK.CPP:280-...`'s list insertion is not observable here; the recorder
** keeps the gadget's position and the list owner's ID. */
void GadgetClass::Add(ControlClass & object)
{
	int i = Record.AddCalls;
	if (i < 4) {
		Record.AddX[i] = X;
		Record.AddFromID[i] = (int)object.ID;
	}
	Record.AddCalls++;
}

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
	if (i < 4) {
		Record.FillX1[i] = sx;
		Record.FillY1[i] = sy;
		Record.FillX2[i] = dx;
		Record.FillY2[i] = dy;
		Record.FillColor[i] = (int)color;
	}
	Record.FillCalls++;
}

extern "C" const CNC_Slider_Record *CNC_Slider_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_Slider_Record_Reset(void)
{
	Record = CNC_Slider_Record();
	for (int i = 0; i < 4; i++) {
		Record.RetrieveName[i] = -1;
		Record.GadgetID[i] = -1;
		Record.GadgetX[i] = -1;
		Record.GadgetY[i] = -1;
		Record.GadgetHasShape[i] = -1;
		Record.AddX[i] = -1;
		Record.AddFromID[i] = -1;
		Record.MakePeerID[i] = -1;
		Record.MakePeerX[i] = -1;
		Record.FillX1[i] = -1;
		Record.FillY1[i] = -1;
		Record.FillX2[i] = -1;
		Record.FillY2[i] = -1;
		Record.FillColor[i] = -1;
	}
	for (int i = 0; i < 8; i++) {
		Record.BoxX[i] = -1;
		Record.BoxY[i] = -1;
		Record.BoxW[i] = -1;
		Record.BoxH[i] = -1;
		Record.BoxStyle[i] = -1;
		Record.BoxFilled[i] = -1;
	}
}

extern "C" void CNC_Slider_Mouse_Set(int x, int y)
{
	CNC_Slider_MouseX = x;
	CNC_Slider_MouseY = y;
}

extern "C" void CNC_Slider_Logic_Page_Set(int seen)
{
	LogicPage = seen ? &SeenBuff : &OtherPage;
}
