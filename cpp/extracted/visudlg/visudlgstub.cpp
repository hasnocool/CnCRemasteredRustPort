// The behaviour the dialog's closure carries -- recorders, not a screen.
//
// `VISUDLG.CPP:56-413` is the visual-controls dialog's arithmetic: the
// resolution-scaled geometry, the eight-gadget list it builds, the slider
// values it seeds from the options store, the redraw pass and the input
// switch. Everything it calls that is not that arithmetic lives here as a
// recorder (C++ side) or in `rust/cnc_visudlg` (Rust side), so the
// differential harness can compare both without a display:
//
//   * the window layer (`Set_Logic_Page`, `Hide_Mouse`, `Dialog_Box`,
//     `Draw_Caption`, `Fancy_Text_Print`, `Show_Mouse`, `Call_Back`,
//     `Main_Loop`);
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the options store's eight accessors, whose shipped bodies live in
//     `visudlgstub.h`;
//   * the font measurements the `TextButtonClass` `-1` branch would consume
//     (both buttons pass an explicit width, so they are fixtures).
//
// The record layout is repeated verbatim in `cpp/harness/visudlg_diff.cpp` and
// `rust/cnc_visudlg/src/lib.rs`.
#include "visudlg.h"

#include <string.h>

struct CNC_VisuDlg_Event {
	int kind;
	int v[14];
};

struct CNC_VisuDlg_Record {
	int EventCount;
	CNC_VisuDlg_Event Event[1024];
};

static CNC_VisuDlg_Record Record;
static int InputQueue[32];
static int InputHead;
static int InputTail;

const fixed fixed::_1_2(1, 2);
const fixed fixed::_1_4(1, 4);

PaletteClass OriginalPalette;
PaletteClass InGamePalette;
OptionsClass Options;
SessionClass Session;
GraphicViewPortClass SeenBuff(320, 200);
RemapControlType * GadgetClass::ColorScheme = NULL;

int FontHeight = 8;
int FontYSpacing = 2;

int String_Pixel_Width(char const * text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

char const * Text_String(int text)
{
	switch (text) {
		case TXT_OK:
			return("OK");
		case TXT_RESET_MENU:
			return("Reset");
		case TXT_VISUAL_CONTROLS:
			return("Display");
		case TXT_BRIGHTNESS:
			return("Brightness");
		case TXT_COLOR:
			return("Color");
		case TXT_CONTRAST:
			return("Contrast");
		case TXT_TINT:
			return("Tint");
		default:
			return("#");
	}
}

static int Begin(int kind)
{
	int index = Record.EventCount;
	if (index < 1024) {
		memset(&Record.Event[index], 0, sizeof(Record.Event[index]));
		Record.Event[index].kind = kind;
	}
	Record.EventCount++;
	return(index);
}

static void Put(int index, int slot, int value)
{
	if (index >= 0 && index < 1024) {
		Record.Event[index].v[slot] = value;
	}
}

void CNC_Record_LogicPage(void)
{
	Begin(1);
}

void CNC_Record_CallBack(void)
{
	Begin(2);
}

void CNC_Record_MainLoop(void)
{
	Begin(3);
}

void CNC_Record_HideMouse(void)
{
	Begin(4);
}

void CNC_Record_ShowMouse(void)
{
	Begin(5);
}

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	int index = Begin(6);
	Put(index, 0, x);
	Put(index, 1, y);
	Put(index, 2, w);
	Put(index, 3, h);
}

void CNC_Record_Caption(int id, int x, int y, int w)
{
	int index = Begin(7);
	Put(index, 0, id);
	Put(index, 1, x);
	Put(index, 2, y);
	Put(index, 3, w);
}

void CNC_Record_FancyText(int id, int x, int y, int back, int flags)
{
	int index = Begin(8);
	Put(index, 0, id);
	Put(index, 1, x);
	Put(index, 2, y);
	Put(index, 3, back);
	Put(index, 4, flags);
}

void CNC_Record_Input(int key)
{
	int index = Begin(9);
	Put(index, 0, key);
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	int index = Begin(10);
	Put(index, 0, this_kind);
	Put(index, 1, this_id);
	Put(index, 2, this_x);
	Put(index, 3, this_y);
	Put(index, 4, this_w);
	Put(index, 5, this_h);
	Put(index, 6, list_kind);
	Put(index, 7, list_id);
	Put(index, 8, list_x);
	Put(index, 9, list_y);
	Put(index, 10, list_w);
	Put(index, 11, list_h);
}

void CNC_Record_DrawAll(int forced)
{
	int index = Begin(11);
	Put(index, 0, forced ? 1 : 0);
}

void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint)
{
	int index = Begin(12);
	Put(index, 0, kind);
	Put(index, 1, id);
	Put(index, 2, x);
	Put(index, 3, y);
	Put(index, 4, w);
	Put(index, 5, h);
	Put(index, 6, redrew);
	Put(index, 7, repaint);
}

void CNC_Record_Option(int op, unsigned int raw)
{
	int index = Begin(13);
	Put(index, 0, op);
	Put(index, 1, (int)raw);
}

void CNC_Record_SliderCreate(int id, int x, int y, int w, int h, int belong)
{
	int index = Begin(14);
	Put(index, 0, id);
	Put(index, 1, x);
	Put(index, 2, y);
	Put(index, 3, w);
	Put(index, 4, h);
	Put(index, 5, belong);
}

void CNC_Record_SliderThumb(int id, int thumb, int thumb_size)
{
	int index = Begin(15);
	Put(index, 0, id);
	Put(index, 1, thumb);
	Put(index, 2, thumb_size);
}

void CNC_Record_SliderValue(int id, int value, int changed)
{
	int index = Begin(16);
	Put(index, 0, id);
	Put(index, 1, value);
	Put(index, 2, changed);
}

void CNC_Record_SliderBump(int id, int up, int changed, int value)
{
	int index = Begin(17);
	Put(index, 0, id);
	Put(index, 1, up);
	Put(index, 2, changed);
	Put(index, 3, value);
}

void CNC_Record_TextButton(int id, int text, int style, int x, int y, int w,
	int h)
{
	int index = Begin(18);
	Put(index, 0, id);
	Put(index, 1, text);
	Put(index, 2, style);
	Put(index, 3, x);
	Put(index, 4, y);
	Put(index, 5, w);
	Put(index, 6, h);
}

void CNC_Record_Toggle(int id, int is_on)
{
	int index = Begin(19);
	Put(index, 0, id);
	Put(index, 1, is_on);
}

void CNC_Record_FlagToRedraw(int kind, int id)
{
	int index = Begin(20);
	Put(index, 0, kind);
	Put(index, 1, id);
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return(0);
	}
	return(InputQueue[InputHead++ % 32]);
}

void Set_Logic_Page(GraphicViewPortClass &)
{
	CNC_Record_LogicPage();
}

void Hide_Mouse(void)
{
	CNC_Record_HideMouse();
}

void Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Record_DialogBox(x, y, w, h);
}

void Draw_Caption(int text, int x, int y, int w)
{
	CNC_Record_Caption(text, x, y, w);
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType *,
	unsigned back, TextPrintType flag)
{
	CNC_Record_FancyText(text, (int)x, (int)y, (int)back, (int)flag);
}

void Call_Back(void)
{
	CNC_Record_CallBack();
}

bool Main_Loop(void)
{
	CNC_Record_MainLoop();
	return(false);
}

extern "C" const CNC_VisuDlg_Record *CNC_VisuDlg_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_VisuDlg_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;

	// The fixture resets the options store and session the way the dialog
	// starts, so every scenario and every Rust test begins from the shipped
	// `fixed::_1_2` defaults (`OPTIONS.CPP:100-103`).
	Options.Brightness = fixed::_1_2;
	Options.Tint = fixed::_1_2;
	Options.Saturation = fixed::_1_2;
	Options.Contrast = fixed::_1_2;
	Session.Type = GAME_NORMAL;
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
}

extern "C" void CNC_VisuDlg_Push_Input(int key)
{
	InputQueue[InputTail++ % 32] = key;
}
