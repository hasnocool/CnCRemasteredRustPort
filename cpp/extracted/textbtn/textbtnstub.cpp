// The behaviour the text button's drawing closure carries -- recorders, not
// paint.
//
// `TEXTBTN.CPP` reaches the display, font, string and dialog layers through
// `LogicPage`, `Conditional_Hide_Mouse`/`Conditional_Show_Mouse`, `Draw_Box`,
// `Fancy_Text_Print`, `String_Pixel_Width`, `FontHeight`, `FontYSpacing` and
// `Text_String`. Those are declared in `textbtnstub.h`; this file supplies
// them for the C++ side of the differential harness, recording what the button
// asked for so the Rust side can be compared against it without a screen.
//
// `Text_String` is `INLINE.H:921`, which reads the shipped string tables. The
// table itself is not this unit's arithmetic; the stub returns a deterministic
// per-id string (`T<id>`) and records the requested id, so the Rust side can
// repeat the same deterministic mapping.
//
// The record layout is repeated verbatim in `cpp/harness/textbtn_diff.cpp` and
// in `rust/cnc_textbtn/src/lib.rs` (one definition per side, identical
// `#[repr(C)]`/plain-struct tokens). The accessor is a plain C symbol.
#include "textbtn.h"

#include <string.h>

struct CNC_TextButton_Record {
	int HideCalls;
	int HideX1;
	int HideY1;
	int HideX2;
	int HideY2;
	int ShowCalls;

	int RectCalls;
	int RectX1;
	int RectY1;
	int RectX2;
	int RectY2;
	int RectColor;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;
	int BoxStyle;
	int BoxFilled;

	int FancyCalls;
	unsigned FancyX;
	unsigned FancyY;
	int FancyForeNull;
	int FancyForeIsScheme;
	unsigned FancyBack;
	unsigned short FancyFlag;
	const char *FancyText;

	int PixelCalls;
	unsigned PixelWidth;
	const char *PixelText;

	int TextStringCalls;
	int TextStringId;
	const char *TextStringResult;
};

static CNC_TextButton_Record Record;

GraphicViewPortClass SeenBuff;
static GraphicViewPortClass OtherPage;
GraphicViewPortClass *LogicPage = &SeenBuff;
RemapControlType *GadgetClass::ColorScheme = 0;
int FontYSpacing = 3;
char FontHeight = 12;

static char TextStringBuffer[32];

char const * Text_String(int string)
{
	char digits[16];
	int n = string;
	unsigned int count = 0;
	unsigned int pos = 0;
	bool negative = false;

	if (n < 0) {
		negative = true;
		n = -n;
	}
	do {
		digits[count++] = (char)('0' + (n % 10));
		n /= 10;
	} while (n != 0);

	if (negative) {
		TextStringBuffer[pos++] = '-';
	}
	TextStringBuffer[pos++] = 'T';
	while (count != 0) {
		TextStringBuffer[pos++] = digits[--count];
	}
	TextStringBuffer[pos] = '\0';

	if (Record.TextStringCalls < 1) {
		Record.TextStringId = string;
		Record.TextStringResult = TextStringBuffer;
	}
	Record.TextStringCalls++;
	return(TextStringBuffer);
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

unsigned int String_Pixel_Width(char const *string)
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

void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...)
{
	if (Record.FancyCalls < 1) {
		Record.FancyX = x;
		Record.FancyY = y;
		Record.FancyForeNull = (fore == 0);
		Record.FancyForeIsScheme = (fore == GadgetClass::ColorScheme);
		Record.FancyBack = back;
		Record.FancyFlag = flag;
		Record.FancyText = text;
	}
	Record.FancyCalls++;
}

extern "C" const CNC_TextButton_Record *CNC_TextButton_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_TextButton_Record_Reset(void)
{
	Record = CNC_TextButton_Record();
	Record.HideX1 = Record.HideY1 = Record.HideX2 = Record.HideY2 = -1;
	Record.RectX1 = Record.RectY1 = Record.RectX2 = Record.RectY2 = -1;
	Record.RectColor = -1;
	Record.BoxX = Record.BoxY = Record.BoxW = Record.BoxH = -1;
	Record.BoxStyle = Record.BoxFilled = -1;
	Record.FancyX = Record.FancyY = 0;
	Record.FancyBack = 0;
	Record.FancyFlag = 0;
	Record.FancyText = 0;
	Record.PixelWidth = 0;
	Record.PixelText = 0;
	Record.TextStringId = -1;
	Record.TextStringResult = 0;
}

/* The shipped global points at the seen buffer; the harness can move it away
** to observe the `LogicPage == &SeenBuff` gate's other branch. */
extern "C" void CNC_TextButton_Set_Logic_Page(int on_seen)
{
	LogicPage = on_seen ? &SeenBuff : &OtherPage;
}

/* The colour scheme `Draw_Text` forwards from `GadgetClass::Get_Color_Scheme`. */
extern "C" void CNC_TextButton_Set_Color_Scheme(RemapControlType *scheme)
{
	GadgetClass::ColorScheme = scheme;
}

extern "C" void CNC_TextButton_Set_Font(int height, int y_spacing)
{
	FontHeight = (char)height;
	FontYSpacing = y_spacing;
}
