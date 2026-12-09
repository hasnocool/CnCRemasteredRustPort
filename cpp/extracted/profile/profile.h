// The private-profile API, as `FUNCTION.H` declares it for Red Alert.
//
// `REDALERT/PROFILE.CPP` includes `function.h` for these declarations and the
// C-library closure. The unit's only object-model reach is
// `Read_Private_Config_Struct`, which builds an `INIClass` over a `FileClass`;
// that function is carved out of the extraction and stays in the C++ core.
// Everything below it -- the six `WW*` scanner calls and the fourteen
// `Read_Bin_*` / `Write_Bin_*` helpers -- is standalone code over a caller's
// buffer.
#ifndef PROFILE_H
#define PROFILE_H

#include "profilestub.h"

/* `FUNCTION.H:829-833`'s declarations, in the shipped spelling. */
int WWGetPrivateProfileInt(char const *section, char const *entry, int def, char *profile);
bool WWWritePrivateProfileInt(char const *section, char const *entry, int value, char *profile);
bool WWWritePrivateProfileString(char const *section, char const *entry, char const *string, char *profile);
char * WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char const *profile);
unsigned WWGetPrivateProfileHex (char const *section, char const *entry, char *profile);

/* `FUNCTION.H:835-849`, the in-memory binary serialisation helpers. */
char *Read_Bin_Buffer( void );
bool Read_Bin_Init( char *buffer, int length );
int Read_Bin_Length( char *buffer );
bool Read_Bin_Num( void *num, int length, char *buffer );
int Read_Bin_Pos( char *buffer );
int Read_Bin_PosSet( unsigned int pos, char *buffer );
bool Read_Bin_String( char *string, char *buffer );

char *Write_Bin_Buffer( void );
bool Write_Bin_Init( char *buffer, int length );
int Write_Bin_Length( char *buffer );
bool Write_Bin_Num( void *num, int length, char *buffer );
int Write_Bin_Pos( char *buffer );
int Write_Bin_PosSet( unsigned int pos, char *buffer );
bool Write_Bin_String( char *string, int length, char *buffer );

#endif
