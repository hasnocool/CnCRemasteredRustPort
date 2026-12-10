// miscasmtdstub.h -- the narrowed surface TIBERIANDAWN/MiscAsm.cpp reaches.
//
// The shipped file includes FUNCTION.H, the umbrella that pulls in the whole
// object model. Measured (tools/measure_units.py --defines shipped): the live
// functions reach only COORDINATE, LONG, GraphicViewPortClass (Fat_Put_Pixel),
// CurrentPalette and Set_DD_Palette (Set_Palette_Range). Everything else the
// umbrella carries is reached only from comments. The spellings below are
// transcribed from DEFINES.H (`COORDINATE` is shipped `unsigned long`, pinned
// to 32 bits here the way cnc_shape pins `long`), WIN32LIB/GBUFFER.H's
// GraphicViewPortClass fields (Offset/Width/Height/XAdd/Pitch, in shipped
// order) and WIN32LIB/PALETTE.H + MISC.H (CurrentPalette, Set_DD_Palette).
#ifndef MISCASMTDSTUB_H
#define MISCASMTDSTUB_H

#include <stdint.h>
#include <string.h>

typedef int32_t cnc_long;
typedef cnc_long LONG;
typedef uint32_t COORDINATE;
typedef int16_t CELL;

class GraphicViewPortClass
{
	public:
		cnc_long Offset;
		int Width;
		int Height;
		int XAdd;
		cnc_long Pitch;
};

extern "C" unsigned char CurrentPalette[];
extern "C" void Set_DD_Palette(void *palette);

// Recorder seam for Set_DD_Palette, read by the differential harness.
extern int CNC_MiscAsm_SetDDPaletteCalls;
extern void *CNC_MiscAsm_LastPalette;

#endif
