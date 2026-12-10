// miscasmtdstub.cpp -- storage for the two names Set_Palette_Range reaches.
#include "miscasmtdstub.h"

unsigned char CurrentPalette[768];

int CNC_MiscAsm_SetDDPaletteCalls = 0;
void *CNC_MiscAsm_LastPalette = 0;

extern "C" void Set_DD_Palette(void *palette)
{
	CNC_MiscAsm_SetDDPaletteCalls++;
	CNC_MiscAsm_LastPalette = palette;
}
