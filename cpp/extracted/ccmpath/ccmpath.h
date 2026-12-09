// The MPATH connection-control unit's declarations, as `FUNCTION.H` carries them.
//
// `REDALERT/CCMPATH.CPP` includes `function.h` for these declarations and for
// the object-model names its `#if(MPATH)` halves spell. Measured, `MPATH` is
// `0` in the shipped build (`REDALERT/DEFINES.H:179`), so every one of those
// halves compiles out and the unit's whole live body is the four `#else`
// fallbacks -- which reach nothing but their own parameters. The umbrella is
// dropped and the four declarations live here, spelled with the closure the
// fallbacks need: nothing but the module's own header.
#ifndef CCMPATH_H
#define CCMPATH_H

#include "ccmpathstub.h"

/* `FUNCTION.H`'s declarations of the unit's own four functions. */
int Init_MPATH(void);
void Shutdown_MPATH(void);
void Connect_MPATH(void);
void Destroy_MPATH_Connection(int id, int error);

#endif
