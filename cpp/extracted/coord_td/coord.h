// The coordinate system's declarations, as `FUNCTION.H` carries them.
//
// The Tiberian Dawn tree has no `COORD.H`; `TIBERIANDAWN/COORD.CPP` includes the
// umbrella `function.h` and the declarations of its own five live functions
// live there (`FUNCTION.H:411-421`). This header carries those declarations --
// the Red Alert twin's `coord.h` shape -- plus the two `__cdecl` helpers the
// shipped file declares inline above `Move_Point`. It includes `coordstub.h`
// on the way, so `COORD.CPP`'s one include reaches the whole closure.
#ifndef COORD_H
#define COORD_H

#include "coordstub.h"

/* `FUNCTION.H`'s declarations of the unit's own functions. */
short const * Coord_Spillage_List(COORDINATE coord, int maxsize);
COORDINATE Coord_Move(COORDINATE start, DirType facing, unsigned short distance);
COORDINATE Coord_Scatter(COORDINATE coord, unsigned distance, bool lock = false);
void Move_Point(short &x, short &y, register DirType dir, unsigned short distance);

/* The two spelled in MSVC inline assembly in the shipped file. */
int __cdecl calcx(signed short param1, short distance);
int __cdecl calcy(signed short param1, short distance);

#endif
