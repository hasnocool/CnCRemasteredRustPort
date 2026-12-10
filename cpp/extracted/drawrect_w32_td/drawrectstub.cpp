#include "drawrect.h"

static int LockCount = 0;
static int UnlockCount = 0;
static int LineCount = 0;
static int LineSX[16];
static int LineSY[16];
static int LineDX[16];
static int LineDY[16];
static int LineColor[16];

GraphicViewPortClass::GraphicViewPortClass(void)
{
}

BOOL GraphicViewPortClass::Lock(void)
{
	LockCount++;
	return(TRUE);
}

BOOL GraphicViewPortClass::Unlock(void)
{
	UnlockCount++;
	return(TRUE);
}

void GraphicViewPortClass::Draw_Line(int sx, int sy, int dx, int dy, unsigned char color)
{
	if (LineCount < 16) {
		LineSX[LineCount] = sx;
		LineSY[LineCount] = sy;
		LineDX[LineCount] = dx;
		LineDY[LineCount] = dy;
		LineColor[LineCount] = color;
	}
	LineCount++;
}

void CNC_DRAWRECT_W32_TD_Reset(void)
{
	LockCount = 0;
	UnlockCount = 0;
	LineCount = 0;
}

int CNC_DRAWRECT_W32_TD_LockCount(void) { return(LockCount); }
int CNC_DRAWRECT_W32_TD_UnlockCount(void) { return(UnlockCount); }
int CNC_DRAWRECT_W32_TD_LineCount(void) { return(LineCount); }

void CNC_DRAWRECT_W32_TD_LineGet(int index, int *sx, int *sy, int *dx, int *dy, int *color)
{
	*sx = LineSX[index];
	*sy = LineSY[index];
	*dx = LineDX[index];
	*dy = LineDY[index];
	*color = LineColor[index];
}
