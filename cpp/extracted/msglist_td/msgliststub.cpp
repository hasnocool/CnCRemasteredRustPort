// The display layer `TIBERIANDAWN/MSGLIST.CPP` reaches, recorded rather than
// painted, and the list's one dispatch point.
//
// `GadgetClass::Draw_All` walks `GadgetClass *` nodes; the shipped call is
// virtual, and the only node type this closure holds is `TextLabelClass`. The
// helper spells that dispatch explicitly, so the C++ and the translation call
// the same `TextLabelClass::Draw_Me`.
#include "msgliststub.h"
#include <stdarg.h>

static CNC_Msg_Record Record;

TimerClass TickCount;

extern "C" CNC_Msg_Record const * CNC_Msg_Record_Get(void)
{
	return (&Record);
}

extern "C" void CNC_Msg_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
}

int cnc_draw_one(GadgetClass * gadget, int forced)
{
	return (((TextLabelClass *)gadget)->Draw_Me(forced));
}

static void record_text(char const * text)
{
	if (!text) {
		Record.PrintText[0] = 0;
		return;
	}
	strncpy(Record.PrintText, text, sizeof(Record.PrintText) - 1);
	Record.PrintText[sizeof(Record.PrintText) - 1] = 0;
}

void Fancy_Text_Print(char const * text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...)
{
	/* The edit-line redraw passes `TXT_NONE` with no vararg (`MSGLIST.CPP:706`),
	so the first argument is only read when a format was given. */
	char const * arg = 0;
	if (text) {
		va_list args;
		va_start(args, flag);
		arg = va_arg(args, char const *);
		va_end(args);
	}
	Record.PrintCalls++;
	Record.PrintKind = 1;
	Record.PrintX = x;
	Record.PrintY = y;
	Record.PrintFore = fore;
	Record.PrintBack = back;
	Record.PrintFlag = flag;
	Record.PrintWidth = 0;
	record_text(arg);
}

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width)
{
	Record.PrintCalls++;
	Record.PrintKind = 2;
	Record.PrintX = x;
	Record.PrintY = y;
	Record.PrintFore = fore;
	Record.PrintBack = back;
	Record.PrintFlag = flag;
	Record.PrintWidth = width;
	record_text(text);
}

unsigned int String_Pixel_Width(char const * string)
{
	Record.StringWidthCalls++;
	return (string ? (unsigned int)(strlen(string) * 8) : 0);
}

/* `TXTLABEL.CPP:55-72`, body verbatim. */
TextLabelClass::TextLabelClass(char *txt, int x, int y, int color,
	TextPrintType style) : GadgetClass(x, y, 1, 1, 0, 0)
{
	Text = txt;
	Color = color;
	Style = style;
	UserData = 0;
	PixWidth = -1;
	Segments = 0;
}

/* `TXTLABEL.CPP:87-105`, body verbatim. */
int TextLabelClass::Draw_Me(int forced)
{
	if (GadgetClass::Draw_Me(forced)) {
		if (PixWidth == -1) {
			Fancy_Text_Print("%s", X, Y, Color, TBLACK, Style, Text);
		} else {
			Conquer_Clip_Text_Print(Text, X, Y, Color, TBLACK, Style, PixWidth);
		}
		return (true);
	}
	return (false);
}

void Hide_Mouse(void)
{
	Record.HideCalls++;
}

void Show_Mouse(void)
{
	Record.ShowCalls++;
}
