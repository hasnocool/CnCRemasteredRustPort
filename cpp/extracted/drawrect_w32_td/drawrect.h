// Closure TIBERIANDAWN/WIN32LIB/DRAWRECT.CPP needs, narrowed to the reached slice
// with shipped spellings (GBUFFER.H GraphicViewPortClass). Lock/Unlock/
// Draw_Line are recorders with identical semantics in drawrectstub.cpp and
// in the Rust patch postlude; CNC_DRAWRECT_W32_TD_* controls drive both sides.
#ifndef DRAWRECT_W32_TD_H
#define DRAWRECT_W32_TD_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		BOOL Lock(void);
		BOOL Unlock(void);
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);
		VOID Draw_Rect(int x1_pixel, int y1_pixel, int x2_pixel, int y2_pixel, unsigned char color);
};

void CNC_DRAWRECT_W32_TD_Reset(void);
int CNC_DRAWRECT_W32_TD_LockCount(void);
int CNC_DRAWRECT_W32_TD_UnlockCount(void);
int CNC_DRAWRECT_W32_TD_LineCount(void);
void CNC_DRAWRECT_W32_TD_LineGet(int index, int *sx, int *sy, int *dx, int *dy, int *color);

#endif
