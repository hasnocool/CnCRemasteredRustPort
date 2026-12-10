// The `MAPSEL.CPP` (Tiberian Dawn) unit's declarations, as the shipped
// file carries them at its head. The unit has no header of its own; this
// one is written from those declarations and includes the closure stub
// on the way (`function.h`/`textblit.h` are routed here).
#ifndef MAPSEL_TD_H
#define MAPSEL_TD_H

#include "mapsel_tdstub.h"

void Map_Selection(void);
void Fading_Byte_Blit(int srcx, int srcy, int destx, int desty, int w, int h, GraphicBufferClass *src, GraphicBufferClass *dest);
void Print_Statistics(int country, int xpos, int ypos);
void Cycle_Call_Back_Delay(int time, unsigned char *pal);
int LowMedHiStr(int percentage);
void Bit_It_In_Scale(int x, int y, int w, int h, GraphicBufferClass *src, GraphicBufferClass *dest, GraphicViewPortClass *seen, int delay=0, int dagger=0);
void Bit_It_In(int x, int y, int w, int h, GraphicBufferClass *src, GraphicBufferClass *dest, int delay=0, int dagger=0);
extern int ControlQ;

#endif
