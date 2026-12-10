#include "font_w32_td.h"

char *FontWidthBlockPtr = NULL;
extern "C" int FontXSpacing = 0;

GraphicViewPortClass::GraphicViewPortClass(void)
{
	Width = 0;
	XAdd = 0;
	Offset = 0;
}

void CNC_FONT_W32_TD_Reset(void)
{
	FontWidthBlockPtr = NULL;
	FontXSpacing = 0;
}

void CNC_FONT_W32_TD_SetFontXSpacing(int value) { FontXSpacing = value; }
int CNC_FONT_W32_TD_GetFontXSpacing(void) { return(FontXSpacing); }
void CNC_FONT_W32_TD_SetWidthBlockPtr(void *ptr) { FontWidthBlockPtr = (char *)ptr; }
void *CNC_FONT_W32_TD_GetWidthBlockPtr(void) { return(FontWidthBlockPtr); }
