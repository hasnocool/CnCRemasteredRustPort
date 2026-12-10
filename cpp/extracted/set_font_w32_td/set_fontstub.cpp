#include "set_font.h"

void const *FontPtr = NULL;
char *FontWidthBlockPtr = NULL;
char FontWidth = 8;
char FontHeight = 8;

void CNC_SETFONT_W32_TD_Reset(void)
{
	FontPtr = NULL;
	FontWidthBlockPtr = NULL;
	FontWidth = 8;
	FontHeight = 8;
}

void *CNC_SETFONT_W32_TD_GetFontPtr(void) { return((void *)FontPtr); }
void CNC_SETFONT_W32_TD_SetFontPtr(void *ptr) { FontPtr = ptr; }
char *CNC_SETFONT_W32_TD_GetWidthBlockPtr(void) { return(FontWidthBlockPtr); }
int CNC_SETFONT_W32_TD_GetFontWidth(void) { return(FontWidth); }
int CNC_SETFONT_W32_TD_GetFontHeight(void) { return(FontHeight); }
