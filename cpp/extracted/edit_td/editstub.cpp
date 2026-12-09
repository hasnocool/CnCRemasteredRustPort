// The behaviour the edit gadget's closure carries -- recorders, not paint.
//
// `EDIT.CPP` reaches the display, font and keyboard layers through
// `LogicPage`, `Conditional_Hide_Mouse`/`Conditional_Show_Mouse`, `Draw_Box`,
// `Conquer_Clip_Text_Print`, `String_Pixel_Width`, `Char_Pixel_Width`,
// `FontHeight`, `FontXSpacing` and `Keyboard::To_ASCII`. Those are declared in
// `editstub.h`; this file supplies them for the C++ side of the differential
// harness, recording what the gadget asked for so the Rust side can be
// compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/edit_td_diff.cpp` and
// in `rust/cnc_edit_td/src/lib.rs`.
#include "edit.h"
#include <string.h>

struct CNC_Edit_Record {
	int DrawMeForced;
	int DrawMeResult;
	int DrawBgCalls;
	int DrawTextCalls;
	int DrawTextLen;
	int DrawTextX;
	int DrawTextY;
	int DrawTextColor;
	int DrawTextFlags;
	int DrawTextWidth;
	int HideMouseCalls;
	int HideMouseX1;
	int HideMouseY1;
	int HideMouseX2;
	int HideMouseY2;
	int ShowCalls;
	int DrawBoxCalls;
	int DrawBoxX;
	int DrawBoxY;
	int DrawBoxW;
	int DrawBoxH;
	int DrawBoxStyle;
	int DrawBoxFilled;
	int StringWidthCalls;
	int StringWidthLast;
	int StringWidthResult;
	int CharWidthCalls;
	int CharWidthLast;
	int CharWidthResult;
	int FontHeight;
	int FontXSpacing;
};

static CNC_Edit_Record Record;

GraphicViewPortClass SeenBuff;
static GraphicViewPortClass OtherPage;
GraphicViewPortClass *LogicPage = &SeenBuff;
GadgetClass *GadgetClass::StuckOn = 0;
GadgetClass *GadgetClass::Focused = 0;
RemapControlType *GadgetClass::ColorScheme = 0;
int FontXSpacing = 1;
char FontHeight = 12;
void *FontPtr = 0;
void *GradFont6Ptr = 0;

/* The keyboard knob the shipped `To_ASCII` would fill from Windows. */
static int EditStubAscii = 0;

KeyNumType Keyboard::Get(void)
{
	return KN_NONE;
}

KeyNumType Keyboard::Check(void)
{
	return KN_NONE;
}

KeyASCIIType Keyboard::To_ASCII(KeyNumType key)
{
	(void)key;
	return (KeyASCIIType)(EditStubAscii & 0x00FF);
}

void Keyboard::Clear(void) {}
void Keyboard::Stuff(KeyNumType key) { (void)key; }
int Keyboard::Down(KeyNumType key) { (void)key; return 0; }
int Keyboard::Mouse_X(void) { return 0; }
int Keyboard::Mouse_Y(void) { return 0; }

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	Record.HideMouseCalls++;
	Record.HideMouseX1 = x1;
	Record.HideMouseY1 = y1;
	Record.HideMouseX2 = x2;
	Record.HideMouseY2 = y2;
}

void Conditional_Show_Mouse(void)
{
	Record.ShowCalls++;
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)
{
	Record.DrawBoxCalls++;
	Record.DrawBoxX = x;
	Record.DrawBoxY = y;
	Record.DrawBoxW = w;
	Record.DrawBoxH = h;
	Record.DrawBoxStyle = up;
	Record.DrawBoxFilled = filled;
}

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	int fore, unsigned back, TextPrintType flag, int width, int const * tabs)
{
	(void)back; (void)tabs;
	Record.DrawTextCalls++;
	Record.DrawTextLen = (int)strlen(text);
	Record.DrawTextX = (int)x;
	Record.DrawTextY = (int)y;
	Record.DrawTextColor = fore;
	Record.DrawTextFlags = flag;
	Record.DrawTextWidth = width;
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore, unsigned back, TextPrintType flag, ...)
{
	(void)text; (void)x; (void)y; (void)fore; (void)back; (void)flag;
}

unsigned int String_Pixel_Width(char const * string)
{
	Record.StringWidthCalls++;
	Record.StringWidthLast = string ? (int)string[0] : 0;
	unsigned int w = (unsigned int)(string ? strlen(string) * 7 : 0);
	Record.StringWidthResult = (int)w;
	return w;
}

int Char_Pixel_Width(char chr)
{
	Record.CharWidthCalls++;
	Record.CharWidthLast = chr;
	Record.CharWidthResult = 7;
	return 7;
}

void GraphicViewPortClass::Draw_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	(void)sx; (void)sy; (void)dx; (void)dy; (void)color;
}

extern "C" const CNC_Edit_Record *CNC_Edit_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_Edit_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	Record.DrawMeForced = -1;
	Record.DrawMeResult = -1;
}

extern "C" void CNC_Edit_Set_Logic_Page(int on_seen)
{
	LogicPage = on_seen ? &SeenBuff : &OtherPage;
}

extern "C" void CNC_Edit_Set_Color_Scheme(RemapControlType * scheme)
{
	GadgetClass::ColorScheme = scheme;
}

extern "C" void CNC_Edit_Set_Font(int height, int x_spacing)
{
	FontHeight = (char)height;
	FontXSpacing = x_spacing;
}

extern "C" void CNC_Edit_Set_Keyboard_Ascii(int ascii)
{
	EditStubAscii = ascii;
}

extern "C" void CNC_Edit_Reset_Focus(void)
{
	GadgetClass::Focused = 0;
}

extern "C" void *CNC_Edit_Get_Focused(void)
{
	return GadgetClass::Focused;
}
