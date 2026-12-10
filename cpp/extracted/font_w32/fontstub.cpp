#include "font_w32.h"

char *FontWidthBlockPtr = NULL;
extern "C" int FontXSpacing = 0;

GraphicViewPortClass::GraphicViewPortClass(void)
{
	Width = 0;
	XAdd = 0;
	Offset = 0;
}

void CNC_FONT_W32_Reset(void)
{
	FontWidthBlockPtr = NULL;
	FontXSpacing = 0;
}

void CNC_FONT_W32_SetFontXSpacing(int value) { FontXSpacing = value; }
int CNC_FONT_W32_GetFontXSpacing(void) { return(FontXSpacing); }
void CNC_FONT_W32_SetWidthBlockPtr(void *ptr) { FontWidthBlockPtr = (char *)ptr; }
void *CNC_FONT_W32_GetWidthBlockPtr(void) { return(FontWidthBlockPtr); }
