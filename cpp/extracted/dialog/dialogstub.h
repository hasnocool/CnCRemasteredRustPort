// The closure `REDALERT/DIALOG.CPP` needs from the object model.
//
// `DIALOG.CPP` includes `function.h` and `defines.h`, the umbrella and the
// constant tables. The unit is thirteen free functions: `Dialog_Box`,
// `Draw_Box`, `Format_Window_String`, `Window_Box`, `Simple_Text_Print`, the
// two `Fancy_Text_Print` overloads, `Conquer_Clip_Text_Print`, the two
// `Plain_Text_Print` overloads, `Font_Palette` and the two `Draw_Caption`
// overloads. What the closure supplies:
//
//   * the shipped text/box/window enums and the colour indices
//     (`DEFINES.H:2855-2895`, `2638-2662`, `3015-3028`, `1218-1243`), and the
//     `ColorType` names (`WWSTD.H:318-340`);
//   * `RemapControlType` and the `ColorRemaps` table, and
//     `GadgetClass::Get_Color_Scheme` returning the grey scheme
//     (`GADGET.CPP:83`, `{15}`);
//   * the fixed six-pixel font metrics and the font/palette setters;
//   * the window/page layer (`WindowList`, `LogicPage`, `HidPage`,
//     `SeenBuff`, `Set_Logic_Page`), the shape layer (`MFCD::Retrieve`,
//     `CC_Draw_Shape`) and the mouse layer (`WWMouse`, `Conditional_*`);
//   * the text lookup `Text_String` and `strchr`/`strcpy`/`memset`/`memcpy`.
//
// The recorders are declared here as `CNC_Record_*` and defined in
// `dialogstub.cpp`; the Rust crate mirrors them.
#ifndef DIALOGSTUB_H
#define DIALOGSTUB_H

#include <stdarg.h>
#include <stddef.h>
#include <string.h>
#include <stdio.h>

#define FALSE 0
#define TRUE 1

// `DEFINES.H:222`.
#define RESFACTOR 2

// `CONQUER.H:16`.
#define TXT_NONE 0

// `DEFINES.H:2855-2875`.
#define TPF_6POINT        0x0001
#define TPF_8POINT        0x0002
#define TPF_3POINT        0x0003
#define TPF_LED           0x0004
#define TPF_VCR           0x0005
#define TPF_6PT_GRAD      0x0006
#define TPF_MAP           0x0007
#define TPF_METAL12       0x0008
#define TPF_EFNT          0x0009
#define TPF_TYPE          0x000A
#define TPF_SCORE         0x000B
#define TPF_NOSHADOW      0x0010
#define TPF_DROPSHADOW    0x0020
#define TPF_FULLSHADOW    0x0040
#define TPF_LIGHTSHADOW   0x0080
#define TPF_CENTER        0x0100
#define TPF_RIGHT         0x0200
#define TPF_MEDIUM_COLOR  0x1000
#define TPF_BRIGHT_COLOR  0x2000
#define TPF_USE_GRAD_PAL  0x4000
#define TPF_TEXT          (TPF_6PT_GRAD | TPF_NOSHADOW)

typedef unsigned short TextPrintType;

// `DEFINES.H:2640-2662`.
typedef struct {
	int Filler;
	int Shadow;
	int Highlight;
	int Corner;
} BoxStyleType;

typedef enum BoxStyleEnum : unsigned char {
	BOXSTYLE_DOWN,
	BOXSTYLE_RAISED,
	BOXSTYLE_DIS_DOWN,
	BOXSTYLE_DIS_RAISED,
	BOXSTYLE_BOX,
	BOXSTYLE_BORDER,
	BOXSTYLE_COUNT
} BoxStyleEnum;

// `WWSTD.H:318-340` names used by this unit.
#define TBLACK 0
#define BLACK 12
#define DKGREY 13
#define LTGREY 14
#define WHITE 15

// `DEFINES.H:1218-1243`.
#define PCOLOR_RED 2
#define PCOLOR_BLUE 6
#define PCOLOR_GREY 7
#define PCOLOR_COUNT 11

typedef struct {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char RemapTable[256];
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;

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

// `DEFINES.H:3015-3028`.
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR,
	WINDOW_EDITOR,
	WINDOW_PARTIAL,
	WINDOW_CUSTOM,
	WINDOW_VIRTUAL
} WindowNumberType;

// `SHAPE.H:70`.
#define SHAPE_WIN_REL 0x0010

extern int WindowList[9][9];

class GraphicViewPortClass;

// The recorder surface (`dialogstub.cpp`).
extern "C" void CNC_Record_FillRect(int x1, int y1, int x2, int y2, int color);
extern "C" void CNC_Record_DrawRect(int x1, int y1, int x2, int y2, int color);
extern "C" void CNC_Record_DrawLine(int x1, int y1, int x2, int y2, int color);
extern "C" void CNC_Record_PutPixel(int x, int y, int color);
extern "C" void CNC_Record_Print(char const * text, unsigned x, unsigned y, int fore, int back);
extern "C" void CNC_Record_Blit(int x1, int y1, int x2, int y2, int w, int h, int has_source);
extern "C" void CNC_Record_LogicPage(void);
extern "C" void CNC_Record_HideMouse(int x1, int y1, int x2, int y2);
extern "C" void CNC_Record_ShowMouse(void);
extern "C" void CNC_Record_Retrieve(char const * name);
extern "C" void CNC_Record_DrawShape(void const * shape, int shape_num, int x, int y, int window, int flags);
extern "C" void CNC_Record_DrawMouse(void);
extern "C" void CNC_Record_EraseMouse(int forced);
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

		void Blit(GraphicViewPortClass & source, int x1, int y1, int x2, int y2,
			int w, int h, int has_source)
		{
			(void)source;
			CNC_Record_Blit(x1, y1, x2, y2, w, h, has_source);
		}

		int Get_Width(void) const { return Width; }
		int Get_Height(void) const { return Height; }
};

class WWMouseClass {
	public:
		void Draw_Mouse(GraphicViewPortClass *) { CNC_Record_DrawMouse(); }
		void Erase_Mouse(GraphicViewPortClass *, int forced) { CNC_Record_EraseMouse(forced); }
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern GraphicViewPortClass * LogicPage;
extern WWMouseClass * WWMouse;
extern RemapControlType ColorRemaps[PCOLOR_COUNT];
extern bool Debug_Map;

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

class MFCD {
	public:
		static void const * Retrieve(char const * filename)
		{
			CNC_Record_Retrieve(filename);
			return (void const *)1;
		}
};

inline void CC_Draw_Shape(void const * shape, int shape_num, int x, int y,
	WindowNumberType window, int flags)
{
	CNC_Record_DrawShape(shape, shape_num, x, y, (int)window, flags);
}

inline void CC_Draw_Shape(void const * shape, int shape_num, int x, int y,
	WindowNumberType window, int flags, void const *, void const *, int)
{
	CNC_Record_DrawShape(shape, shape_num, x, y, (int)window, flags);
}

// `GADGET.CPP:83-84`: the grey scheme is `{15}` (BrightColor only).
class GadgetClass {
	public:
		static RemapControlType * Get_Color_Scheme(void)
		{
			static RemapControlType grey = {15};
			return &grey;
		}
};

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
extern void const * TypeFontPtr;
extern void const * EditorFont;

inline void Set_Font(void const * font)
{
	CNC_Record_SetFont(font);
}

inline void Set_Font_Palette(unsigned char * palette)
{
	CNC_Record_SetFontPalette(palette);
}

// `FUNCTION.H`'s two `Draw_Caption` overloads; the int one calls the string
// one before its definition.
void Draw_Caption(char const * text, int x, int y, int w);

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
