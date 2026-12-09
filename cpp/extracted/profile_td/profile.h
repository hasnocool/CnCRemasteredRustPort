// The private-profile API, as `FUNCTION.H` declares it for Tiberian Dawn.
//
// `TIBERIANDAWN/PROFILE.CPP` includes `function.h` for these five declarations,
// the `NewConfigType` struct and `MAX_ENTRY_SIZE`, and nothing else. Measured
// with `tools/measure_units.py`: 231 own live lines, **zero** `*Class` names --
// unlike the Red Alert copy, this unit never reaches `INIClass`. So the umbrella
// is dropped and the spellings live in `profilestub.h`, which this header
// includes on the way to declaring the unit's own seven functions.
#ifndef PROFILE_H
#define PROFILE_H

#include "profilestub.h"

/* `FUNCTION.H:605-609`'s declarations, in the shipped spelling. */
int WWGetPrivateProfileInt(char const *section, char const *entry, int def, char *profile);
bool WWWritePrivateProfileInt(char const *section, char const *entry, int value, char *profile);
bool WWWritePrivateProfileString(char const *section, char const *entry, char const *string, char *profile);
char * WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char *profile);
unsigned WWGetPrivateProfileHex (char const *section, char const *entry, char *profile);

/* Defined in `PROFILE.CPP` but not declared by `FUNCTION.H` in this game; the
** shipped translation unit exports it, so the differential harness and the
** translation both need the declaration. */
bool Read_Private_Config_Struct (char *profile, NewConfigType *config);

#endif
