// drawmiscstub.cpp -- recorder for Set_DD_Palette (WIN32LIB/MISC.H), the
// one external the extracted DrawMisc.cpp reaches from live C++ code
// (Set_Palette_Range). The recorder seam is read by a future differential
// harness; it counts installs and remembers the last palette pointer.
#include "drawmiscstub.h"

int CNC_DrawMisc_SetDDPaletteCalls = 0;
void *CNC_DrawMisc_LastPalette = 0;

extern "C" void Set_DD_Palette(void *palette)
{
	CNC_DrawMisc_SetDDPaletteCalls++;
	CNC_DrawMisc_LastPalette = palette;
}
