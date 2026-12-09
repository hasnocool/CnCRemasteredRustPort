// The module header: the INTERPAL.CPP section the umbrella `function.h`
// carried, routed at the stub so the shipped Red Alert source compiles
// without the object model.
//
// The Red Alert unit defines its own globals -- `InterpolationPaletteChanged`,
// `PaletteInterpolationTable` and `InterpolationPalette` -- so the header only
// declares the functions the unit exports. `SIZE_OF_PALETTE` is defined by the
// unit itself (`INTERPAL.CPP:66` in the shipped file), not here.
#ifndef INTERPAL_H
#define INTERPAL_H

#include "interpalstub.h"

/*
** INTERPAL.CPP
*/
void Read_Interpolation_Palette (char const * palette_file_name);
void Write_Interpolation_Palette (char const * palette_file_name);
void Increase_Palette_Luminance (unsigned char * palette , int red_percentage , int green_percentage , int blue_percentage , int cap);

#endif
