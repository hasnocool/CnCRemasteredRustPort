#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "windows_w32_td.h"

int WindowList[16][9];

char FontWidth = 8;
char FontHeight = 8;
extern "C" int FontXSpacing = 0;
extern "C" int FontYSpacing = 0;
char *FontWidthBlockPtr = NULL;

char Common[16] = {' ', 'e', 't', 'a', 'i', 'n', 'o', 's', 'r', 'l', 'h', 'c', 'd', 'u', 'p', 'm'};

char Dipthong[16][8] = {
	{'t', 'a', 's', 'i', 'o', ' ', 'w', 'b'},
	{' ', 'r', 'n', 's', 'd', 'a', 'l', 'm'},
	{'h', ' ', 'i', 'e', 'o', 'r', 'a', 's'},
	{'n', 'r', 't', 'l', 'c', ' ', 's', 'y'},
	{'n', 's', 't', 'c', 'l', 'o', 'e', 'r'},
	{' ', 'd', 't', 'g', 'e', 's', 'i', 'o'},
	{'n', 'r', ' ', 'u', 'f', 'm', 's', 'w'},
	{' ', 't', 'e', 'p', '.', 'i', 'c', 'a'},
	{'e', ' ', 'o', 'i', 'a', 'd', 'u', 'r'},
	{' ', 'l', 'a', 'e', 'i', 'y', 'o', 'd'},
	{'e', 'i', 'a', ' ', 'o', 't', 'r', 'u'},
	{'e', 't', 'o', 'a', 'k', 'h', 'l', 'r'},
	{' ', 'e', 'i', 'u', ',', '.', 'o', 'a'},
	{'n', 's', 'r', 'c', 't', 'l', 'a', 'i'},
	{'l', 'e', 'o', 'i', 'r', 'a', 't', 'p'},
	{'e', 'a', 'o', 'i', 'p', ' ', 'b', 'm'},
};

GraphicViewPortClass *LogicPage = NULL;

static int PrintCalls = 0;
static char PrintText[512];
static int PrintX = 0, PrintY = 0, PrintF = 0, PrintB = 0;
static int FillCalls = 0;
static int FillX1 = 0, FillY1 = 0, FillX2 = 0, FillY2 = 0, FillColor = 0;
static int BlitCalls = 0;

GraphicViewPortClass::GraphicViewPortClass(void) { StubId = 3; }

cnc_ulong GraphicViewPortClass::Print(char const *string, int x_pixel, int y_pixel, int fcolor, int bcolor)
{
	PrintCalls++;
	strncpy(PrintText, string, sizeof(PrintText) - 1);
	PrintText[sizeof(PrintText) - 1] = '\0';
	PrintX = x_pixel;
	PrintY = y_pixel;
	PrintF = fcolor;
	PrintB = bcolor;
	return(0);
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	FillCalls++;
	FillX1 = sx;
	FillY1 = sy;
	FillX2 = dx;
	FillY2 = dy;
	FillColor = color;
}

cnc_long GraphicViewPortClass::Blit(GraphicViewPortClass &dest, int x_pixel, int y_pixel, int dx_pixel, int dy_pixel, int pixel_width, int pixel_height)
{
	(void)dest;
	(void)x_pixel;
	(void)y_pixel;
	(void)dx_pixel;
	(void)dy_pixel;
	(void)pixel_width;
	(void)pixel_height;
	BlitCalls++;
	return(0);
}

int __cdecl Char_Pixel_Width(char chr)
{
	int width;
	width = (unsigned char)*(FontWidthBlockPtr + (unsigned char)chr) + FontXSpacing;
	return(width);
}

unsigned int __cdecl String_Pixel_Width(char const *string)
{
	WORD width;
	WORD largest = 0;
	if (!string) return(0);
	width = 0;
	while (*string) {
		if (*string == '\r') {
			string++;
			largest = MAX(largest, width);
			width = 0;
		} else {
			width += Char_Pixel_Width(*string++);
		}
	}
	largest = MAX(largest, width);
	return(largest);
}

void CNC_WINDOWS_W32_TD_Reset(void)
{
	memset(WindowList, 0, sizeof(WindowList));
	FontWidthBlockPtr = NULL;
	FontXSpacing = 0;
	FontYSpacing = 0;
	FontWidth = 8;
	FontHeight = 8;
	LogicPage = NULL;
	PrintCalls = 0;
	PrintText[0] = '\0';
	PrintX = PrintY = PrintF = PrintB = 0;
	FillCalls = 0;
	FillX1 = FillY1 = FillX2 = FillY2 = FillColor = 0;
	BlitCalls = 0;
}

void CNC_WINDOWS_W32_TD_SetWidthBlock(void *ptr) { FontWidthBlockPtr = (char *)ptr; }
void CNC_WINDOWS_W32_TD_SetFontXSpacing(int value) { FontXSpacing = value; }
void CNC_WINDOWS_W32_TD_SetFontYSpacing(int value) { FontYSpacing = value; }
void CNC_WINDOWS_W32_TD_SetLogicPage(void *ptr) { LogicPage = (GraphicViewPortClass *)ptr; }
int CNC_WINDOWS_W32_TD_PrintCalls(void) { return(PrintCalls); }
void CNC_WINDOWS_W32_TD_PrintLastText(char *buf, int cap)
{
	strncpy(buf, PrintText, cap - 1);
	buf[cap - 1] = '\0';
}
int CNC_WINDOWS_W32_TD_PrintLastX(void) { return(PrintX); }
int CNC_WINDOWS_W32_TD_PrintLastY(void) { return(PrintY); }
int CNC_WINDOWS_W32_TD_PrintLastF(void) { return(PrintF); }
int CNC_WINDOWS_W32_TD_PrintLastB(void) { return(PrintB); }
int CNC_WINDOWS_W32_TD_FillCalls(void) { return(FillCalls); }
int CNC_WINDOWS_W32_TD_FillLastX1(void) { return(FillX1); }
int CNC_WINDOWS_W32_TD_FillLastY1(void) { return(FillY1); }
int CNC_WINDOWS_W32_TD_FillLastX2(void) { return(FillX2); }
int CNC_WINDOWS_W32_TD_FillLastY2(void) { return(FillY2); }
int CNC_WINDOWS_W32_TD_FillLastColor(void) { return(FillColor); }
int CNC_WINDOWS_W32_TD_BlitCalls(void) { return(BlitCalls); }
