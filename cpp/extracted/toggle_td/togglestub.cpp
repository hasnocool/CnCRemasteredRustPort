// The state the toggle's closure carries -- the statics, not paint.
//
// `TOGGLE.CPP` is pure gadget logic: it sets flags, toggles a state bit and
// hands back a pseudo-key. The only state outside the object is the gadget
// input system's `StuckOn` pointer (`GADGET.CPP:64`) and the cursor position
// the forced-call path tests against the gadget region
// (`WIN32LIB/MOUSE.H:114-117`). Both live here, and this TU is translated with
// the module so the Rust side owns the same two pieces of state.
//
// The cursor is a pair of globals rather than the shipped `WWKeyboardClass`
// member chain: the module reaches it only through `Get_Mouse_X()`/`Get_Mouse_Y()`,
// and the differential harness needs to place the pointer. Nothing else reads it.
#include "togglestub.h"

/* `GADGET.CPP:64`, body verbatim. */
ControlClass *ControlClass::StuckOn = 0;

/* The cursor position `Get_Mouse_X`/`Get_Mouse_Y` report. */
int CNC_Toggle_MouseX = 0;
int CNC_Toggle_MouseY = 0;

/* `WIN32LIB/MOUSE.H:114-117`'s cursor queries. */
int Get_Mouse_X(void)
{
	return CNC_Toggle_MouseX;
}

int Get_Mouse_Y(void)
{
	return CNC_Toggle_MouseY;
}
