// The display layer and remastered-UI hook `REDALERT/MSGLIST.CPP` reaches,
// recorded rather than painted, and the list's one dispatch point.
//
// `GadgetClass::Draw_All` walks `GadgetClass *` nodes; the shipped call is
// virtual, and the only node type this closure holds is `TextLabelClass`. The
// helper spells that dispatch explicitly, so the C++ and the translation call
// the same `TextLabelClass::Draw_Me`.
#include "msgliststub.h"
#include <stdarg.h>

static CNC_Msg_Record Record;

/* `EXTERNS.H:303`: the Win32 32-bit timer value the timeout arithmetic reads. */
uint32_t TickCount;

/* `EXTERNS.H:165` and `DEFINES.H:3498`: the remap table. The first byte is a
stable index so the differential harness can compare colours by value. */
RemapControlType ColorRemaps[PCOLOR_COUNT];

KeyboardClass KeyboardInstance;

GraphicViewPortClass SeenBuff;
GraphicViewPortClass * LogicPage = &SeenBuff;

/* `GADGET.CPP:70`: the gadget that has the keyboard focus. */
GadgetClass * GadgetClass::Focused = 0;

extern "C" CNC_Msg_Record const * CNC_Msg_Record_Get(void)
{
	return (&Record);
}

extern "C" void CNC_Msg_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	for (int i = 0; i < PCOLOR_COUNT; i++) {
		ColorRemaps[i].Color = (unsigned char)i;
	}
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

static unsigned record_fore(RemapControlType * fore)
{
	return (fore ? (unsigned)fore->Color : 0);
}

void Simple_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag)
{
	Record.PrintCalls++;
	Record.PrintKind = 1;
	Record.PrintX = x;
	Record.PrintY = y;
	Record.PrintFore = record_fore(fore);
	Record.PrintBack = back;
	Record.PrintFlag = flag;
	Record.PrintWidth = 0;
	record_text(text);
}

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, int width)
{
	Record.PrintCalls++;
	Record.PrintKind = 2;
	Record.PrintX = x;
	Record.PrintY = y;
	Record.PrintFore = record_fore(fore);
	Record.PrintBack = back;
	Record.PrintFlag = flag;
	Record.PrintWidth = (unsigned)width;
	record_text(text);
}

void Fancy_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...)
{
	Record.PrintCalls++;
	Record.PrintKind = 1;
	Record.PrintX = x;
	Record.PrintY = y;
	Record.PrintFore = record_fore(fore);
	Record.PrintBack = back;
	Record.PrintFlag = flag;
	Record.PrintWidth = 0;
	record_text(text);
}

/* `FUNCTION.H:602`: the text-id overload. The edit-line width probe passes
`TXT_NONE` and no vararg (`MSGLIST.CPP:1030`). */
void Fancy_Text_Print(int text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...)
{
	(void)text;
	Record.PrintCalls++;
	Record.PrintKind = 1;
	Record.PrintX = x;
	Record.PrintY = y;
	Record.PrintFore = record_fore(fore);
	Record.PrintBack = back;
	Record.PrintFlag = flag;
	Record.PrintWidth = 0;
	record_text(0);
}

unsigned int String_Pixel_Width(char const * string)
{
	Record.StringWidthCalls++;
	return (string ? (unsigned int)(strlen(string) * 8) : 0);
}

/* `TXTLABEL.CPP:55-72`, body verbatim. */
TextLabelClass::TextLabelClass(char *txt, int x, int y, RemapControlType * color,
	TextPrintType style) : GadgetClass(x, y, 1, 1, 0, 0)
{
	Text = txt;
	Color = color;
	Style = style;
	UserData1 = 0;
	UserData2 = 0;
	PixWidth = -1;
}

/* `TXTLABEL.CPP:87-105`, body verbatim. */
int TextLabelClass::Draw_Me(int forced)
{
	if (GadgetClass::Draw_Me(forced)) {
		if (PixWidth == -1) {
			Simple_Text_Print(Text, X, Y, Color, TBLACK, Style);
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

void On_Message(char const * message, float timeout_seconds, long long message_id)
{
	Record.OnMessageCalls++;
	Record.OnMessageTimeout = timeout_seconds;
	Record.OnMessageId = message_id;
	if (!message) {
		Record.OnMessageText[0] = 0;
	} else {
		strncpy(Record.OnMessageText, message, sizeof(Record.OnMessageText) - 1);
		Record.OnMessageText[sizeof(Record.OnMessageText) - 1] = 0;
	}
}
