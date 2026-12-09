// The random-number tables' declarations, as `FUNCTION.H` carries them.
//
// `REDALERT/RAND.CPP` includes `function.h` for the declarations of its own two
// functions and `COORDA.h` for `Fixed_To_Cardinal`. The umbrella is dropped --
// measured, the only name the live code reaches that is not its own is
// `Fixed_To_Cardinal`, whose shipped body is `JSHELL.H`'s `#pragma aux`. So the
// closure is carried in `randstub.h`, which this header includes on the way to
// declaring the two functions.
#ifndef RAND_H
#define RAND_H

#include "randstub.h"

/* `FUNCTION.H`'s declarations of the unit's own functions. */
int Sim_Random(void);
int Sim_IRandom(int minval, int maxval);

/* The file-scope index the table walk advances, defined in `rand.cpp`. */
extern int SimRandIndex;

#endif
