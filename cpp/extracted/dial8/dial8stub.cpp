// The behaviour the dial's closure carries -- recorders, not paint.
//
// `DIAL8.CPP` draws a depressed frame, eight raised decorations and the two
// lines of the hand in the current scheme's shadow/highlight colours, hides
// and shows the mouse around the paint, and asks the mouse/geometry layer for
// the new facing on a press. The arithmetic of those routines is the module;
// the display, mouse and facing calls it makes are the closure declared in
// `dial8stub.h`. This file supplies those calls for the C++ side of the
// differential harness, recording what was asked for so the Rust side can be
// compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/dial8_diff.cpp` (one
// definition per translation unit, identical tokens). The accessors are plain
// C symbols both sides declare.
#include "dial8.h"

struct CNC_Dial8_Record {
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX[10];
	int BoxY[10];
	int BoxW[10];
	int BoxH[10];
	int BoxStyle[10];
	int BoxFilled[10];

	int LineCalls;
	int LineX1[4];
	int LineY1[4];
	int LineX2[4];
	int LineY2[4];
	int LineColor[4];

	int DesiredCalls;
	int DesiredX1[4];
	int DesiredY1[4];
	int DesiredX2[4];
	int DesiredY2[4];

	int PeerCalls;
	int PeerFlags[4];
	int PeerKey[4];
	int PeerFromID[4];
};

static CNC_Dial8_Record Record;

static GraphicViewPortClass ThePage;
static GraphicViewPortClass OtherPage;

GraphicViewPortClass *LogicPage = &ThePage;
GraphicViewPortClass SeenBuff;

/* `GADGET.CPP:83-84`: `static RemapControlType _GreyScheme = {15};` and the
** shipped pointer. Only `Shadow` and `Highlight` are read by this unit; the
** harness overwrites the two through the setters below. */
static RemapControlType TheScheme = {15};
RemapControlType *GadgetClass::ColorScheme = &TheScheme;

static int DesiredResult = 0;
static int MouseX = 0;
static int MouseY = 0;

/* `GADGET.H:135`'s empty base, recording the notification the module sends
** through `Peer` (`CONTROL.CPP:122-142`). */
void ControlClass::Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from)
{
	int i = Record.PeerCalls;
	if (i < 4) {
		Record.PeerFlags[i] = (int)flags;
		Record.PeerKey[i] = key;
		Record.PeerFromID[i] = (int)from.ID;
	}
	Record.PeerCalls++;
}

/* `GADGET.CPP:65`, body verbatim. */
ControlClass *ControlClass::StuckOn = 0;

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
	int i = Record.BoxCalls;
	if (i < 10) {
		Record.BoxX[i] = x;
		Record.BoxY[i] = y;
		Record.BoxW[i] = w;
		Record.BoxH[i] = h;
		Record.BoxStyle[i] = (int)up;
		Record.BoxFilled[i] = filled ? 1 : 0;
	}
	Record.BoxCalls++;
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

int Desired_Facing8(int x1, int y1, int x2, int y2)
{
	int i = Record.DesiredCalls;
	if (i < 4) {
		Record.DesiredX1[i] = x1;
		Record.DesiredY1[i] = y1;
		Record.DesiredX2[i] = x2;
		Record.DesiredY2[i] = y2;
	}
	Record.DesiredCalls++;
	return DesiredResult;
}

int Get_Mouse_X(void)
{
	return MouseX;
}

int Get_Mouse_Y(void)
{
	return MouseY;
}

extern "C" void CNC_Dial8_Set_Desired(int dir)
{
	DesiredResult = dir;
}

extern "C" void CNC_Dial8_Set_Mouse(int x, int y)
{
	MouseX = x;
	MouseY = y;
}

extern "C" void CNC_Dial8_Set_Scheme(int shadow, int highlight)
{
	TheScheme.Shadow = (unsigned char)shadow;
	TheScheme.Highlight = (unsigned char)highlight;
}

/* `LogicPage == &SeenBuff` is the shipped "is this the visible page" test. */
extern "C" void CNC_Dial8_Set_LogicPage_Seen(int on)
{
	LogicPage = on ? &SeenBuff : &OtherPage;
}

extern "C" const CNC_Dial8_Record *CNC_Dial8_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Dial8_Record_Reset(void)
{
	Record = CNC_Dial8_Record();
	for (int i = 0; i < 10; i++) {
		Record.BoxX[i] = Record.BoxY[i] = Record.BoxW[i] = Record.BoxH[i] = -1;
		Record.BoxStyle[i] = Record.BoxFilled[i] = -1;
	}
	for (int i = 0; i < 4; i++) {
		Record.LineX1[i] = Record.LineY1[i] = Record.LineX2[i] = Record.LineY2[i] = -1;
		Record.LineColor[i] = -1;
		Record.DesiredX1[i] = Record.DesiredY1[i] = -1;
		Record.DesiredX2[i] = Record.DesiredY2[i] = -1;
		Record.PeerFlags[i] = -1;
		Record.PeerKey[i] = -1;
		Record.PeerFromID[i] = -1;
	}
}

/* `GADGET.CPP:65`'s sticky pointer, reset by the harness between cases. */
extern "C" void CNC_Dial8_Stuck_Reset(void)
{
	ControlClass::StuckOn = 0;
}

extern "C" void *CNC_Dial8_Stuck_Get(void)
{
	return ControlClass::StuckOn;
}
