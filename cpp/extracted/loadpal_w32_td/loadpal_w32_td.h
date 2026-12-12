#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/LOADPAL.CPP needs, narrowed to the reached
// slice with shipped spellings (WIN32LIB/WWSTD.H IBM=TRUE, IFF.H Load_Data,
// PALETTE.H Load_Palette). IBM is TRUE as shipped, so Load_Palette calls
// Load_Data(name, ptr, 768); the BIT_PLANES branch is dead. Load_Data is a
// recorder in loadpalstub.cpp; CNC_LOADPAL_W32_TD_* controls drive both sides.
#ifndef LOADPAL_W32_TD_H
#define LOADPAL_W32_TD_H
#include <windows.h>
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef IBM
#define IBM TRUE
#endif

void __cdecl Load_Palette(char *palette_file_name, void *palette_pointer);
cnc_ulong __cdecl Load_Data(char const *name, void *ptr, cnc_ulong size);

void CNC_LOADPAL_W32_TD_Reset(void);
int CNC_LOADPAL_W32_TD_CallCount(void);
cnc_ulong CNC_LOADPAL_W32_TD_LastSize(void);
void *CNC_LOADPAL_W32_TD_LastPtr(void);
char const *CNC_LOADPAL_W32_TD_LastName(void);

#endif
