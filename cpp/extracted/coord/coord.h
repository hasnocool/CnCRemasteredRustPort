// The coordinate system's declarations, as `FUNCTION.H` carries them.
//
// `REDALERT/COORD.CPP` includes `function.h` for these and nothing else: the
// live functions name only the composite unions, the inline accessors that read
// them, `Rect`, `TargetClass` and the facing. So the umbrella is dropped and the
// spellings live in `coordstub.h`, which this header includes on the way to
// declaring the unit's own ten functions.
#ifndef COORD_H
#define COORD_H

#include "coordstub.h"

/* `FUNCTION.H`'s declarations of the unit's own functions. */
CELL Coord_Cell(COORDINATE coord);
int Distance(COORDINATE coord1, COORDINATE coord2);
int Distance(TARGET target1, TARGET target2);
short const * Coord_Spillage_List(COORDINATE coord, Rect const & rect,
                                  bool nocenter = true);
short const * Coord_Spillage_List(COORDINATE coord, int maxsize);
void Normal_Move_Point(short &x, short &y, register DirType dir,
                       unsigned short distance);
void Move_Point(short &x, short &y, register DirType dir,
                unsigned short distance);
COORDINATE Coord_Move(COORDINATE start, DirType facing, unsigned short distance);
COORDINATE Coord_Scatter(COORDINATE coord, unsigned distance, bool lock = false);

/* The two spelled in MSVC inline assembly in the shipped file. */
int __cdecl calcx(signed short param1, short distance);
int __cdecl calcy(signed short param1, short distance);

#endif