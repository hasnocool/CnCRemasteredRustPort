// Closure TIBERIANDAWN/WIN32LIB/DIPTHONG.CPP needs, narrowed to the reached slice
// with shipped spellings (DIPTHONG.H prototypes/tables, KEYBOARD.H
// KA_EXTEND = VK_ESCAPE | WWKEY_VK_BIT = 0x1B | 0x1000). Common/Dipthong are
// defined in dipthongstub.cpp with the _DIPTABL.CPP shipped values.
#ifndef DIPTHONG_W32_TD_H
#define DIPTHONG_W32_TD_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define KA_EXTEND (0x1B | 0x1000)

int Dip_Text(char const *source, char *dest);
int UnDip_Text(char const *source, char *dest);
char *Extract_String(void const *data, int string);
void Fixup_Text(char const *source, char *dest);
extern char Common[];
extern char Dipthong[16][8];

#endif
