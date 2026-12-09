// The behaviour the toggle's base closure carries -- state, not paint.
//
// `TOGGLE.CPP`'s `Action` never draws; it reads the mouse position, mutates
// the pressed/on bits and flags a redraw. The only thing this file must supply
// beyond the inline bodies in `togglestub.h` is the static sticky pointer and
// the mouse accessors, recorded so the differential harness can observe what
// `Action` saw without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/toggle_diff.cpp`
// (one definition per translation unit, identical tokens). The accessor is a
// plain C symbol both sides declare.
#include "toggle.h"

struct CNC_Toggle_Mouse {
	int X;
	int Y;
};

static CNC_Toggle_Mouse TheMouse;

ControlClass *ControlClass::StuckOn = 0;

int Get_Mouse_X(void)
{
	return TheMouse.X;
}

int Get_Mouse_Y(void)
{
	return TheMouse.Y;
}

extern "C" const CNC_Toggle_Mouse *CNC_Toggle_Mouse_Get(void)
{
	return &TheMouse;
}

extern "C" void CNC_Toggle_Mouse_Set(int x, int y)
{
	TheMouse.X = x;
	TheMouse.Y = y;
}
