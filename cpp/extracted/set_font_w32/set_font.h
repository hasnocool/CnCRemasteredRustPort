// Closure REDALERT/WIN32LIB/SET_FONT.CPP needs, narrowed to the reached slice
// with shipped spellings (FONT.H globals/constants, LOADFONT.CPP initial
// values). The four font globals are defined in set_fontstub.cpp with the
// LOADFONT.CPP initializers; CNC_SETFONT_W32_* controls drive both sides.
#ifndef SET_FONT_W32_H
#define SET_FONT_W32_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define FONTINFOBLOCK			4
#define FONTWIDTHBLOCK			8
#define FONTINFOMAXHEIGHT		4
#define FONTINFOMAXWIDTH		5

extern "C" void const *FontPtr;
extern char *FontWidthBlockPtr;
extern char FontWidth;
extern char FontHeight;

void * __cdecl Set_Font(void const *fontptr);

void CNC_SETFONT_W32_Reset(void);
void *CNC_SETFONT_W32_GetFontPtr(void);
void CNC_SETFONT_W32_SetFontPtr(void *ptr);
char *CNC_SETFONT_W32_GetWidthBlockPtr(void);
int CNC_SETFONT_W32_GetFontWidth(void);
int CNC_SETFONT_W32_GetFontHeight(void);

#endif
