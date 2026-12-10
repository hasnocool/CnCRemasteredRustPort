// Closure TIBERIANDAWN/WIN32LIB/IRANDOM.CPP needs, narrowed to the reached slice
// with shipped spellings (MISC.H prototypes). RandNumb is pinned to
// unsigned int (32-bit) by the prepare transform, as in miscasm.
#ifndef IRANDOM_W32_TD_H
#define IRANDOM_W32_TD_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
extern "C" unsigned int RandNumb;
int IRandom(int minval, int maxval);
unsigned char __cdecl Random(void);
int __cdecl Get_Random_Mask(int maxval);
#endif
