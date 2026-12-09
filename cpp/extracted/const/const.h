// The public header for the `REDALERT/CONST.CPP` tables. The shipped unit has no
// header of its own; this publishes exactly the globals it defines so the
// differential harness can read them.
#ifndef CONST_H
#define CONST_H

#include "conststub.h"

extern uint32_t const PlayCodes[5];
extern uint32_t const CheatCodes[11];
extern uint32_t const EditorCodes[6];

extern char const * Missions[MISSION_COUNT];
extern int const SpecialWeaponHelp[SPC_COUNT];
extern char const * const SpecialWeaponFile[SPC_COUNT];
extern char const * const QuarryName[QUARRY_COUNT];
extern char const * const FormationName[FORMATION_COUNT];
extern char const * const SourceName[SOURCE_COUNT];
extern char const * const ArmorName[ARMOR_COUNT];
extern char * __test__;
extern char const * const VQName[VQ_COUNT];

extern COORDINATE const StoppingCoordAbs[5];
extern unsigned char const Pixel2Lepton[24];
extern CELL const AdjacentCell[FACING_COUNT];
extern COORDINATE const AdjacentCoord[FACING_COUNT];

extern int CrateShares[CRATE_COUNT];
extern AnimType CrateAnims[CRATE_COUNT];
extern int CrateData[CRATE_COUNT];
extern char const * const CrateNames[CRATE_COUNT];

extern unsigned char const Facing8[256];
extern unsigned char const Facing16[256];
extern signed char const Rotation16[256];
extern unsigned char const Facing32[256];

extern int const GroundColor[LAND_COUNT];
extern int const SnowColor[LAND_COUNT];
extern GroundType Ground[LAND_COUNT];
extern TheaterDataType const Theaters[THEATER_COUNT];

extern unsigned char const RemapCiv2[256];
extern unsigned char const RemapCiv4[256];
extern unsigned char const RemapCiv5[256];
extern unsigned char const RemapCiv6[256];
extern unsigned char const RemapCiv7[256];
extern unsigned char const RemapCiv8[256];
extern unsigned char const RemapCiv9[256];
extern unsigned char const RemapCiv10[256];
extern unsigned char const RemapEmber[256];

extern char const Keys[73];

#endif
