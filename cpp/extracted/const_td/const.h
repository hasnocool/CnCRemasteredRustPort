// The public header for the `TIBERIANDAWN/CONST.CPP` tables. The shipped unit
// has no header of its own; this publishes exactly the globals it defines so
// the differential harness can read them.
#ifndef CONST_TD_H
#define CONST_TD_H

#include "conststub.h"

extern char const * SourceName[SOURCE_COUNT];

extern COORDINATE const StoppingCoordAbs[5];

extern WeaponTypeClass const Weapons[WEAPON_COUNT];
extern WarheadTypeClass const Warheads[WARHEAD_COUNT];

extern unsigned char const Pixel2Lepton[24];
extern CELL const AdjacentCell[FACING_COUNT];
extern COORDINATE const AdjacentCoord[FACING_COUNT];

extern unsigned char const Facing8[256];
extern unsigned char const Facing32[256];

extern GroundType const Ground[LAND_COUNT];
extern TheaterDataType const Theaters[THEATER_COUNT];

extern unsigned char const RemapGold[256];
extern unsigned char const RemapRed[256];
extern unsigned char const RemapBlue[256];
extern unsigned char const RemapOrange[256];
extern unsigned char const RemapGreen[256];
extern unsigned char const RemapLtBlue[256];
extern unsigned char const RemapNone[256];

#endif
