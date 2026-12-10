// miscasm_td.h -- TIBERIANDAWN/MiscAsm.cpp's own declarations.
//
// MiscAsm.cpp has no shipped header of its own; its functions are declared
// across the umbrella headers. These prototypes are transcribed from the
// definitions in the .cpp (with `long` pinned to cnc_long, see
// miscasmtdstub.h), so the extraction's routing header carries exactly the
// unit's own surface.
#ifndef MISCASM_TD_H
#define MISCASM_TD_H

#include "miscasmtdstub.h"

extern "C" void Mem_Copy(void const *source, void *dest, unsigned int bytes_to_copy);
int Distance_Coord(COORDINATE coord1, COORDINATE coord2);
cnc_long Desired_Facing16(cnc_long x1, cnc_long y1, cnc_long x2, cnc_long y2);
int Desired_Facing256(LONG srcx, LONG srcy, LONG dstx, LONG dsty);
int Desired_Facing8(cnc_long x1, cnc_long y1, cnc_long x2, cnc_long y2);
unsigned int Cardinal_To_Fixed(unsigned int base, unsigned int cardinal);
unsigned int Fixed_To_Cardinal(unsigned int base, unsigned int fixed);
void Set_Bit(void *array, int bit, int value);
int Get_Bit(void const *array, int bit);
int First_True_Bit(void const *array);
int First_False_Bit(void const *array);
int Bound(int original, int min, int max);
CELL Coord_Cell(COORDINATE coord);
void Shake_Screen(int shakes);
void *Conquer_Build_Fading_Table(void const *palette, void *dest, int color, int frac);
extern "C" cnc_long Reverse_Long(cnc_long number);
extern "C" short Reverse_Short(short number);
extern "C" cnc_long Swap_Long(cnc_long number);
void strtrim(char *buffer);
void Fat_Put_Pixel(int x, int y, int color, int siz, GraphicViewPortClass &gpage);
extern "C" cnc_long Calculate_CRC(void *buffer, cnc_long length);
extern "C" void Set_Palette_Range(void *palette);

#endif
