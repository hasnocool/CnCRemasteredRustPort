// Closure TIBERIANDAWN/WIN32LIB/WINHIDE.CPP needs, narrowed to the reached slice
// with shipped spellings (WW_WIN.H WindowIndexType/WindowList, WWSTD.H IBM).
// WindowList storage lives in winhidestub.cpp (16x9 zero-initialised);
// CNC_WINHIDE_W32_TD_* controls drive both sides identically.
#ifndef WINHIDE_W32_TD_H
#define WINHIDE_W32_TD_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef IBM
#define IBM TRUE
#endif

typedef enum {
	WINDOWX,
	WINDOWY,
	WINDOWWIDTH,
	WINDOWHEIGHT,
	WINDOWFCOL,
	WINDOWBCOL,
	WINDOWCURSORX,
	WINDOWCURSORY,
	WINDOWPADDING=0x1000
} WindowIndexType;

extern int WindowList[][9];

void Window_Hide_Mouse(int window);
void Window_Show_Mouse(void);

void CNC_WINHIDE_W32_TD_Reset(void);
void CNC_WINHIDE_W32_TD_SetCell(int window, int index, int value);
int CNC_WINHIDE_W32_TD_GetCell(int window, int index);

#endif
