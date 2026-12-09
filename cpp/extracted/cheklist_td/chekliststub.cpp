// The inputs the list's base closure takes from the display/input layer.
//
// `CHEKLIST.CPP` never draws. Its `Action` reaches the display layer only
// through `ListClass::Action`, which reads `Get_Mouse_Y` and clamps a view index
// with `Bound`; the constructor reads the font-derived `LineHeight`. Those are
// inputs, not this unit's arithmetic, so they are supplied here for the C++ side
// of the differential harness, with the same values the Rust side is given.
//
// `ControlClass::StuckOn` is the shipped static (`GADGET.H:222`); it is defined
// here because the inline `Sticky_Process` writes it.
#include "cheklist.h"

int CNC_ChekList_LineHeight = 10;

static int TheMouseY;

ControlClass *ControlClass::StuckOn = 0;

int Get_Mouse_Y(void)
{
	return TheMouseY;
}

/* `JSHELL.H:135`'s shipped clamp; the vendor library does not carry the body,
** so the obvious clamp is spelled here. */
int Bound(int original, int min, int max)
{
	if (original < min) {
		original = min;
	}
	if (original > max) {
		original = max;
	}
	return original;
}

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
