// The `MAPSEL.CPP` unit's declarations, as `FUNCTION.H` carries them.
//
// `REDALERT/MAPSEL.CPP` includes `function.h` for the object model and for the
// three of its own functions that `FUNCTION.H` declares. The unit has no
// header of its own, so this one is written from the shipped declarations and
// includes the closure stub on the way.
#ifndef MAPSEL_H
#define MAPSEL_H

#include "mapselstub.h"

/* The unit's own four functions. */
char const * Map_Selection(void);
int Mouse_Over_Spot(int house, int scenario);
void Cycle_Call_Back_Delay(int time, PaletteClass &pal);
void Set_Mouse(MouseType shape, int &start, int &count, int &delay, int &xspot, int &yspot);

#endif
