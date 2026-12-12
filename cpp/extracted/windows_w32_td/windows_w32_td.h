#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/WINDOWS.CPP needs, narrowed to the reached slice
// with shipped spellings/values (WW_WIN.H WindowList indices, KEYBOARD.H
// KA_* values, FONT.H globals, GBUFFER.H GraphicViewPortClass Print/Fill/
// Blit). The viewport is a recorder in windowsstub.cpp (identical semantics
// in the generated stub TU); Char/String_Pixel_Width are the real FONT.CPP
// formulas over the stub width block. CNC_WINDOWS_W32_TD_* controls drive
// both sides identically.
#ifndef WINDOWS_W32_TD_H
#define WINDOWS_W32_TD_H
#include <windows.h>
#include <string.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define PRIVATE static

template<class T> T MAX(T a, T b) { return (b > a) ? b : a; }
template<class T> T MIN(T a, T b) { return (b < a) ? b : a; }

#define KA_MORE 1
#define KA_SETBKGDCOL 2
#define KA_SETFORECOL 6
#define KA_FORMFEED 12
#define KA_SPCTAB 20
#define KA_SETX 25
#define KA_SETY 26
#define KA_SPACE 32
#define KA_EXTEND (0x1B | 0x1000)
#define KA_RETURN (0x0D | 0x1000)
#define KA_TAB (0x09 | 0x1000)

enum {
	WINDOWX,
	WINDOWY,
	WINDOWWIDTH,
	WINDOWHEIGHT,
	WINDOWFCOL,
	WINDOWBCOL,
	WINDOWCURSORX,
	WINDOWCURSORY,
	WINDOWMAX
};
extern int WindowList[][9];

extern char FontWidth;
extern char FontHeight;
extern "C" int FontXSpacing;
extern "C" int FontYSpacing;
extern char *FontWidthBlockPtr;
int __cdecl Char_Pixel_Width(char chr);
unsigned int __cdecl String_Pixel_Width(char const *string);

extern char Common[];
extern char Dipthong[16][8];

class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void);
		cnc_ulong Print(char const *string, int x_pixel, int y_pixel, int fcolor, int bcolor);
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		cnc_long Blit(GraphicViewPortClass &dest, int x_pixel, int y_pixel, int dx_pixel, int dy_pixel, int pixel_width, int pixel_height);
		int StubId;
};
extern GraphicViewPortClass *LogicPage;

extern int WindowColumns;
extern int WindowLines;
extern int WindowWidth;
extern unsigned int WinB;
extern unsigned int WinC;
extern unsigned int WinX;
extern unsigned int WinY;
extern unsigned int WinCx;
extern unsigned int WinCy;
extern unsigned int WinH;
extern unsigned int WinW;
extern unsigned int Window;
extern int MoreOn;
extern char *TXT_MoreText;
extern void (*Window_More_Ptr)(char const *, int, int, int);

void Standard_More_Prompt(char const *prompt, int space, int fcolor, int bcolor);
void Set_More_Prompt(char const *prompt, int space, int fcolor, int bcolor);
void Set_More_On(void);
void Set_More_Off(void);
int Change_Window(int windnum);
int Change_New_Window(int windnum);
void New_Window(void);
void Window_Int_Print(int num);
void Window_Print(char const string[], ...);

void CNC_WINDOWS_W32_TD_Reset(void);
void CNC_WINDOWS_W32_TD_SetWidthBlock(void *ptr);
void CNC_WINDOWS_W32_TD_SetFontXSpacing(int value);
void CNC_WINDOWS_W32_TD_SetFontYSpacing(int value);
void CNC_WINDOWS_W32_TD_SetLogicPage(void *ptr);
int CNC_WINDOWS_W32_TD_PrintCalls(void);
void CNC_WINDOWS_W32_TD_PrintLastText(char *buf, int cap);
int CNC_WINDOWS_W32_TD_PrintLastX(void);
int CNC_WINDOWS_W32_TD_PrintLastY(void);
int CNC_WINDOWS_W32_TD_PrintLastF(void);
int CNC_WINDOWS_W32_TD_PrintLastB(void);
int CNC_WINDOWS_W32_TD_FillCalls(void);
int CNC_WINDOWS_W32_TD_FillLastX1(void);
int CNC_WINDOWS_W32_TD_FillLastY1(void);
int CNC_WINDOWS_W32_TD_FillLastX2(void);
int CNC_WINDOWS_W32_TD_FillLastY2(void);
int CNC_WINDOWS_W32_TD_FillLastColor(void);
int CNC_WINDOWS_W32_TD_BlitCalls(void);

#endif
