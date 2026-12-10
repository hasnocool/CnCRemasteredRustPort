#include "set_font.h"

void const *FontPtr = NULL;
char *FontWidthBlockPtr = NULL;
char FontWidth = 8;
char FontHeight = 8;

void CNC_SETFONT_W32_Reset(void)
{
	FontPtr = NULL;
	FontWidthBlockPtr = NULL;
	FontWidth = 8;
	FontHeight = 8;
}

void *CNC_SETFONT_W32_GetFontPtr(void) { return((void *)FontPtr); }
void CNC_SETFONT_W32_SetFontPtr(void *ptr) { FontPtr = ptr; }
char *CNC_SETFONT_W32_GetWidthBlockPtr(void) { return(FontWidthBlockPtr); }
int CNC_SETFONT_W32_GetFontWidth(void) { return(FontWidth); }
int CNC_SETFONT_W32_GetFontHeight(void) { return(FontHeight); }
