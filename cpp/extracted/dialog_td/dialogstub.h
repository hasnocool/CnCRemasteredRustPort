// The closure `TIBERIANDAWN/DIALOG.CPP` needs from the object model.
//
// `DIALOG.CPP` includes `function.h`, the umbrella. The unit is eight free
// functions: `Dialog_Box`, `Draw_Box`, `Format_Window_String`, `Window_Box`,
// `Simple_Text_Print`, the two `Fancy_Text_Print` overloads and
// `Conquer_Clip_Text_Print`. What the closure supplies:
//
//   * the Tiberian Dawn text/box/window enums and colour indices
//     (`DEFINES.H:1895-1914`, `1744-1773`, `2055-2064`, `WW_WIN.H:57-72`);
//   * the twelve-row `ButtonColors` inputs (`CC_GREEN_*` 140/141/159);
//   * the six-pixel metric shim, the font/palette setters, the page layer, the
//     texture fill and the mix-file lookup.
//
// The recorders are declared here as `CNC_Record_*` and defined in
// `dialogstub.cpp`; the Rust crate mirrors them.
#ifndef DIALOGSTUB_H
#define DIALOGSTUB_H

#include <stdarg.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#define FALSE 0
#define TRUE 1

// `DEFINES.H`'s `RESFACTOR` under WIN32.
#define RESFACTOR 2

// `CONQUER.H`'s TXT_NONE.
#define TXT_NONE 0

// `DEFINES.H:1895-1914`.
#define TPF_LASTPOINT     0x0000
#define TPF_6POINT        0x0001
#define TPF_8POINT        0x0002
#define TPF_3POINT        0x0003
#define TPF_LED           0x0004
#define TPF_VCR           0x0005
#define TPF_6PT_GRAD      0x0006
#define TPF_MAP           0x0007
#define TPF_GREEN12       0x0008
#define TPF_GREEN12_GRAD  0x0009
#define TPF_LASTSHADOW    0x0000
#define TPF_NOSHADOW      0x0010
#define TPF_DROPSHADOW    0x0020
#define TPF_FULLSHADOW    0x0040
#define TPF_LIGHTSHADOW   0x0080
#define TPF_CENTER        0x0100
#define TPF_RIGHT         0x0200
#define TPF_MEDIUM_COLOR  0x1000
#define TPF_BRIGHT_COLOR  0x2000
#define TPF_USE_GRAD_PAL  0x4000

typedef unsigned short TextPrintType;

// `DEFINES.H:1748-1773`.
typedef struct {
	int Filler;
	int Shadow;
	int Highlight;
	int Corner;
} BoxStyleType;

typedef enum BoxStyleEnum : unsigned char {
	BOXSTYLE_DOWN,
	BOXSTYLE_RAISED,
	BOXSTYLE_BLUE_UP,
	BOXSTYLE_DIS_DOWN,
	BOXSTYLE_DIS_RAISED,
	BOXSTYLE_RAISED_ARROW,
	BOXSTYLE_GREEN_DOWN,
	BOXSTYLE_GREEN_RAISED,
	BOXSTYLE_GREEN_DIS_DOWN,
	BOXSTYLE_GREEN_DIS_RAISED,
	BOXSTYLE_GREEN_BOX,
	BOXSTYLE_GREEN_BORDER,
	BOXSTYLE_COUNT
} BoxStyleEnum;

// `WWSTD.H:211-218` and `DEFINES.H:2813-2817`.
#define TBLACK 0
#define BLACK 12
#define DKGREY 13
#define LTGREY 14
#define WHITE 15
#define LTBLUE 10
#define BLUE 11
#define LTCYAN 9
#define CC_GREEN_SHADOW 140
#define CC_GREEN_BKGD 141
#define CC_GREEN_CORNERS CC_GREEN_BKGD
#define CC_LIGHT_GREEN 159
#define CC_GREEN_BOX CC_LIGHT_GREEN

// `WW_WIN.H:57-72`.
typedef enum {
	WINDOWX,
	WINDOWY,
	WINDOWWIDTH,
	WINDOWHEIGHT,
	WINDOWFCOL,
	WINDOWBCOL,
	WINDOWCURSORX,
	WINDOWCURSORY,
	WINDOWPADDING = 0x1000
} WindowIndexType;

// `DEFINES.H:2055-2064`.
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR,
	WINDOW_EDITOR,
	WINDOW_CUSTOM,
	WINDOW_VIRTUAL
} WindowNumberType;

extern int WindowList[8][8];

// `Dialog_Box` calls `Draw_Box` before its definition.
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);
extern bool InMainLoop;

class GraphicViewPortClass;

// The recorder surface (`dialogstub.cpp`).
extern "C" void CNC_Record_FillRect(int x1, int y1, int x2, int y2, int color);
extern "C" void CNC_Record_DrawRect(int x1, int y1, int x2, int y2, int color);
extern "C" void CNC_Record_DrawLine(int x1, int y1, int x2, int y2, int color);
extern "C" void CNC_Record_PutPixel(int x, int y, int color);
extern "C" void CNC_Record_Print(char const * text, unsigned x, unsigned y, int fore, int back);
extern "C" void CNC_Record_LogicPage(void);
extern "C" void CNC_Record_HideMouse(int x1, int y1, int x2, int y2);
extern "C" void CNC_Record_ShowMouse(void);
extern "C" void CNC_Record_Retrieve(char const * name);
extern "C" void CNC_Record_TextureFill(void const * shape, int shape_num, int x, int y, int w, int h);
extern "C" void CNC_Record_SetFont(void const * font);
extern "C" void CNC_Record_SetFontPalette(unsigned char const * palette);

class GraphicViewPortClass {
	public:
		int Width;
		int Height;

		void Fill_Rect(int x1, int y1, int x2, int y2, int color)
		{
			CNC_Record_FillRect(x1, y1, x2, y2, color);
		}

		void Draw_Rect(int x1, int y1, int x2, int y2, int color)
		{
			CNC_Record_DrawRect(x1, y1, x2, y2, color);
		}

		void Draw_Line(int x1, int y1, int x2, int y2, int color)
		{
			CNC_Record_DrawLine(x1, y1, x2, y2, color);
		}

		void Put_Pixel(int x, int y, int color)
		{
			CNC_Record_PutPixel(x, y, color);
		}

		void Print(char const * text, unsigned x, unsigned y, int fore, int back)
		{
			CNC_Record_Print(text, x, y, fore, back);
		}

		int Get_Width(void) const { return Width; }
		int Get_Height(void) const { return Height; }
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern GraphicViewPortClass * LogicPage;

inline GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass & page)
{
	CNC_Record_LogicPage();
	GraphicViewPortClass * old = LogicPage;
	LogicPage = &page;
	return old;
}

inline GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass * page)
{
	CNC_Record_LogicPage();
	GraphicViewPortClass * old = LogicPage;
	LogicPage = page;
	return old;
}

inline void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	CNC_Record_HideMouse(x1, y1, x2, y2);
}

inline void Conditional_Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}

class MixFileClass {
	public:
		static void const * Retrieve(char const * filename)
		{
			CNC_Record_Retrieve(filename);
			return (void const *)1;
		}
};

inline void CC_Texture_Fill(void const * shape, int shape_num, int x, int y,
	int width, int height)
{
	CNC_Record_TextureFill(shape, shape_num, x, y, width, height);
}

// `FONT.H:103-110`.
extern int FontXSpacing;
extern int FontYSpacing;
extern char FontHeight;
extern void const * FontPtr;
extern void const * ScoreFontPtr;
extern void const * Metal12FontPtr;
extern void const * MapFontPtr;
extern void const * VCRFontPtr;
extern void const * GradFont6Ptr;
extern void const * Font3Ptr;
extern void const * Font6Ptr;
extern void const * Font8Ptr;
extern void const * FontLEDPtr;
extern void const * Green12FontPtr;
extern void const * Green12GradFontPtr;

inline void Set_Font(void const * font)
{
	CNC_Record_SetFont(font);
}

inline void Set_Font_Palette(unsigned char * palette)
{
	CNC_Record_SetFontPalette(palette);
}

// The fixed metric shim: six pixels per character, ten-line height.
inline int Char_Pixel_Width(char)
{
	return 6;
}

inline int String_Pixel_Width(char const * text)
{
	int width = 0;
	while (*text++) {
		width += 6;
	}
	return width;
}

inline char const * Text_String(int string)
{
	static char buffer[32];
	char * out = buffer;
	int value = string;
	if (value < 0) {
		*out++ = '-';
		value = -value;
	}
	char digits[12];
	int count = 0;
	if (value == 0) {
		digits[count++] = '0';
	}
	while (value) {
		digits[count++] = (char)('0' + value % 10);
		value /= 10;
	}
	while (count) {
		*out++ = digits[--count];
	}
	*out = '\0';
	return buffer;
}

#endif
