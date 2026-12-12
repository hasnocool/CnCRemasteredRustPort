#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The two globals the radio closure names, defined exactly once.
//
// `FUNCTION.H:275-276` declares `GameActive` and `LParam`; the module's default
// parameter reads `LParam`, and the flattened base `Limbo` reads `GameActive`.
// The differential harness sets them through the C ABI below so both sides see
// the same inputs.
#include "radio.h"

bool GameActive = false;
cnc_long LParam = 0;

/*
**	`RADIO.H` declares the save/load pointer fixups; their shipped bodies live
**	in `IOOBJ.CPP:688-731`, a different unit, and nothing in this unit's live
**	lines calls them. They are defined here only so the virtual declarations can
**	be linked; the body is empty because there is no object-model state this
**	translation carries for them to rewrite.
*/
void RadioClass::Code_Pointers(void)
{
}

void RadioClass::Decode_Pointers(void)
{
}


extern "C" void CNC_Radio_Set_Game_Active(int active)
{
	GameActive = (active != 0);
}

extern "C" cnc_long CNC_Radio_Get_LParam(void)
{
	return(LParam);
}

extern "C" void CNC_Radio_Set_LParam(cnc_long value)
{
	LParam = value;
}
