// There is no `REDALERT/DIBFILE.H` in the shipped collection: `DIBFILE.CPP`
// declares its dead prototypes (`ReadDIBFile`, `MyRead`, `SaveDIBFile`,
// `WriteDIB`, `MyWrite`) inside its own `#if (0)` guard (`DIBFILE.CPP:45-702`).
// This header exists only as the harness include point and the K1 route to
// `dibfilestub.h`; it declares nothing, exactly as the shipped build does.
#ifndef DIBFILE_H
#define DIBFILE_H
#include "dibfilestub.h"

#endif
