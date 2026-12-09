// The behaviour the edit gadget's closure carries -- recorders, not paint.
//
// `EDIT.CPP` reaches the display, font and keyboard layers through
// `LogicPage`, `Conditional_Hide_Mouse`/`Conditional_Show_Mouse`, `Draw_Box`,
// `Conquer_Clip_Text_Print`, `String_Pixel_Width`, `Char_Pixel_Width`,
// `FontHeight`, `FontXSpacing` and `Keyboard->To_ASCII`. Those are declared in
// `editstub.h`; this file supplies them for the C++ side of the differential
// harness, recording what the gadget asked for so the Rust side can be
// compared against it without a screen.
//
// The record layout is repeated verbatim in `cpp/harness/edit_diff.cpp` and in
// `rust/cnc_edit/src/lib.rs` (one definition per side, identical
// `#[repr(C)]`/plain-struct tokens). The accessors are plain C symbols.
#include "edit.h"

#include <string.h>

struct CNC_Edit_Record {
	int HideCalls;
	int HideX1;
	int HideY1;
	int HideX2;
	int HideY2;
	int ShowCalls;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;
	int BoxStyle;
	int BoxFilled;

	int PrintCalls;
	unsigned PrintX;
	unsigned PrintY;
	int PrintForeNull;
	int PrintForeIsScheme;
	unsigned PrintBack;
	unsigned short PrintFlag;
	int PrintWidth;
	const char *PrintText;

	int PixelCalls;
	unsigned PixelWidth;
	const char *PixelText;

	int CharPixelCalls;
	int CharPixelWidth;
	int CharPixelChar;

	int KeyboardCalls;
	int KeyboardKey;
	int KeyboardAscii;

	int RectCalls;
	int RectX1;
	int RectY1;
	int RectX2;
	int RectY2;
	int RectColor;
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

/* The keyboard knob the shipped `To_ASCII` would fill from Windows. */
static int EditStubAscii = 0;
static KeyboardClass KeyboardStub;
KeyboardClass *Keyboard = &KeyboardStub;

KeyASCIIType KeyboardClass::To_ASCII(KeyNumType key)
{
	Record.KeyboardCalls++;
	Record.KeyboardKey = (int)key;
	Record.KeyboardAscii = EditStubAscii;
	return((KeyASCIIType)EditStubAscii);
}

void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)
{
	if (Record.HideCalls < 1) {
		Record.HideX1 = x1;
		Record.HideY1 = y1;
		Record.HideX2 = x2;
		Record.HideY2 = y2;
	}
	Record.HideCalls++;
}

void Conditional_Show_Mouse(void)
{
	Record.ShowCalls++;
}

void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)
{
	if (Record.BoxCalls < 1) {
		Record.BoxX = x;
		Record.BoxY = y;
		Record.BoxW = w;
		Record.BoxH = h;
		Record.BoxStyle = (int)up;
		Record.BoxFilled = filled ? 1 : 0;
	}
	Record.BoxCalls++;
}

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, int width,
	int const * tabs)
{
	(void)tabs;
	if (Record.PrintCalls < 1) {
		Record.PrintX = x;
		Record.PrintY = y;
		Record.PrintForeNull = (fore == 0);
		Record.PrintForeIsScheme = (fore == GadgetClass::ColorScheme);
		Record.PrintBack = back;
		Record.PrintFlag = flag;
		Record.PrintWidth = width;
		Record.PrintText = text;
	}
	Record.PrintCalls++;
}

unsigned int String_Pixel_Width(char const * string)
{
	unsigned int width = 0;
	if (string != 0) {
		width = (unsigned int)(strlen(string) * 6);
	}
	Record.PixelCalls++;
	Record.PixelWidth = width;
	Record.PixelText = string;
	return(width);
}

int Char_Pixel_Width(char chr)
{
	Record.CharPixelCalls++;
	Record.CharPixelWidth = 6;
	Record.CharPixelChar = (int)(unsigned char)chr;
	return(6);
}

void GraphicViewPortClass::Draw_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	if (Record.RectCalls < 1) {
		Record.RectX1 = sx;
		Record.RectY1 = sy;
		Record.RectX2 = dx;
		Record.RectY2 = dy;
		Record.RectColor = (int)color;
	}
	Record.RectCalls++;
}

extern "C" const CNC_Edit_Record *CNC_Edit_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Edit_Record_Reset(void)
{
	Record = CNC_Edit_Record();
	Record.HideX1 = Record.HideY1 = Record.HideX2 = Record.HideY2 = -1;
	Record.BoxX = Record.BoxY = Record.BoxW = Record.BoxH = -1;
	Record.BoxStyle = Record.BoxFilled = -1;
	Record.PrintForeIsScheme = -1;
	Record.PrintWidth = -2;
	Record.RectX1 = Record.RectY1 = Record.RectX2 = Record.RectY2 = -1;
	Record.RectColor = -1;
	Record.CharPixelChar = -1;
	Record.KeyboardKey = -1;
	Record.KeyboardAscii = -1;
}

/* The shipped global points at the seen buffer; the harness can move it away
** to observe the `LogicPage == &SeenBuff` gate's other branch. */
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

/* The harness's ASCII knob, beside the read the Rust side mirrors. */
extern "C" void CNC_Edit_Set_Keyboard_Ascii(int ascii)
{
	EditStubAscii = ascii;
}

extern "C" void CNC_Edit_Reset_Focus(void)
{
	GadgetClass::Focused = 0;
	GadgetClass::StuckOn = 0;
}

extern "C" void *CNC_Edit_Get_Focused(void)
{
	return GadgetClass::Focused;
}
