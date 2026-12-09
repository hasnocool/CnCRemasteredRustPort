// The TEN connection-control unit's declarations, as `FUNCTION.H` carries them.
//
// `REDALERT/CCTEN.CPP` includes `function.h` for these declarations and for
// the object-model names its `#if(TEN)` halves spell. Measured, `TEN` is `0`
// in the shipped build (`REDALERT/DEFINES.H:186`), so every one of those
// halves compiles out and the unit's whole live body is the nine fallbacks --
// which reach nothing but their own parameters. The umbrella is dropped and
// the nine declarations live here.
#ifndef CCTEN_H
#define CCTEN_H

#include "cctenstub.h"

#endif
