// ENDING.CPP's public entry points.
//
// The shipped ENDING.H declares only Nod_Ending. GDI_Ending is defined in
// ENDING.CPP without a declaration, so the extraction declares both functions
// the file defines; the differential harness calls both.
#ifndef ENDING_H
#define ENDING_H

#include "endingstub.h"

void GDI_Ending(void);
void Nod_Ending(void);

#endif
