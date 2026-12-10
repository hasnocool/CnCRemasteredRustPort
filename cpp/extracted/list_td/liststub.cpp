// The behaviour the list box's closure carries -- recorders, not paint.
//
// `LIST.CPP`'s `Draw_Me`/`Draw_Entry` print and fill through the display
// layer, its `Action` reads `Get_Mouse_Y`, its constructor reads the font
// globals, and its scroll gadgets size themselves from
// `Get_Build_Frame_Width`/`Get_Build_Frame_Height`. Those are inputs and
// recorders, not this unit's arithmetic. This file supplies them for the
// C++ side of the differential harness, recording what was asked for so
// the Rust side can be compared against it without a screen.
#include "list.h"

#include <string.h>

static CNC_List_Record Record;
static GraphicViewPortClass ThePage;
static RemapControlType TheScheme;
static int TheMouseY;
static unsigned short TheFrameWidth = 12;
static unsigned short TheFrameHeight = 9;
static char TheTextStringBuf[128];

char FontHeight = 10;
extern "C" int FontYSpacing = 1;

GraphicViewPortClass SeenBuff;
GraphicViewPortClass *LogicPage = &ThePage;

RemapControlType *GadgetClass::ColorScheme = 0;
GadgetClass *GadgetClass::LastList = 0;
GadgetClass *GadgetClass::Focused = 0;
GadgetClass *GadgetClass::StuckOn = 0;

extern "C" void CNC_List_Mouse_Y_Set(int y)
{
	TheMouseY = y;
}

extern "C" void CNC_List_Font_Set(int height, int spacing)
{
	FontHeight = (char)height;
	FontYSpacing = spacing;
}

extern "C" void CNC_List_Frame_Set(unsigned short width, unsigned short height)
{
	TheFrameWidth = width;
	TheFrameHeight = height;
}

extern "C" void CNC_List_Scheme_Set(unsigned char shadow)
{
	memset(&TheScheme, 0, sizeof(TheScheme));
	TheScheme.Shadow = shadow;
	GadgetClass::ColorScheme = &TheScheme;
}

extern "C" void CNC_List_LogicSeen_Set(int seen)
{
	if (seen) {
		LogicPage = &SeenBuff;
	} else {
		LogicPage = &ThePage;
	}
}

int Get_Mouse_Y(void)
{
	return TheMouseY;
}

/* `JSHELL.H:173-178`: the shipped clamp, no ordering swap. */
int Bound(int original, int min, int max)
{
	if (original < min) return(min);
	if (original > max) return(max);
	return(original);
}

/* `INLINE.H`'s resource lookup, supplied as a stable per-call buffer with
** `item<N>` contents. */
char const * Text_String(int string)
{
	Record.TextStringCalls++;
	Record.LastTextStringArg = string;
	{
		char digits[16];
		int nd = 0;
		int v = string < 0 ? -string : string;
		const char *prefix = "item";
		int pos = 0;
		while (*prefix) TheTextStringBuf[pos++] = *prefix++;
		if (string < 0) TheTextStringBuf[pos++] = '-';
		do { digits[nd++] = (char)('0' + (v % 10)); v /= 10; } while (v);
		while (nd > 0) TheTextStringBuf[pos++] = digits[--nd];
		TheTextStringBuf[pos] = 0;
	}
	return TheTextStringBuf;
}

unsigned short Get_Build_Frame_Width(void const *)
{
	Record.FrameWidthCalls++;
	return TheFrameWidth;
}

unsigned short Get_Build_Frame_Height(void const *)
{
	Record.FrameHeightCalls++;
	return TheFrameHeight;
}

/* The case-insensitive compare (libc `stricmp` stand-in). */
int stricmp(char const * first, char const * second)
{
	if (!first || !second) {
		return (first == second) ? 0 : 1;
	}
	while (*first && *second) {
		int a = (unsigned char)*first;
		int b = (unsigned char)*second;
		if (a >= 'A' && a <= 'Z') a += 32;
		if (b >= 'A' && b <= 'Z') b += 32;
		if (a != b) return a - b;
		first++;
		second++;
	}
	return (unsigned char)*first - (unsigned char)*second;
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color)
{
	Record.FillCalls++;
	Record.FillX0 = sx;
	Record.FillY0 = sy;
	Record.FillX1 = dx;
	Record.FillY1 = dy;
	Record.FillColor = color;
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...)
{
	Record.FancyCalls++;
	Record.FancyTextArg = text;
	Record.FancyX = (int)x;
	Record.FancyY = (int)y;
	Record.FancyFore = fore;
	Record.FancyBack = back;
	Record.FancyFlag = flag;
}

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag,
	int width, int const * tabs)
{
	Record.PrintCalls++;
	Record.PrintX = (int)x;
	Record.PrintY = (int)y;
	Record.PrintForeIsScheme = 0;
	Record.PrintForeShadow = fore;
	Record.PrintBack = back;
	Record.PrintFlag = flag;
	Record.PrintWidth = width;
	Record.PrintTabsIsNull = tabs ? 0 : 1;
	memset(Record.PrintText, 0, sizeof(Record.PrintText));
	if (text) {
		strncpy(Record.PrintText, text, sizeof(Record.PrintText) - 1);
	}
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, int filled)
{
	Record.DrawBoxCalls++;
	Record.DrawBoxX = x;
	Record.DrawBoxY = y;
	Record.DrawBoxW = w;
	Record.DrawBoxH = h;
	Record.DrawBoxStyle = (int)style;
	Record.DrawBoxFilled = filled;
}

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	Record.HideCalls++;
	Record.HideX0 = x1;
	Record.HideY0 = y1;
	Record.HideX1 = x2;
	Record.HideY1 = y2;
}

void Conditional_Show_Mouse(void)
{
	Record.ShowCalls++;
}

extern "C" const CNC_List_Record *CNC_List_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_List_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}
