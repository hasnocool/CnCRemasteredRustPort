// The behaviour the dialog's closure carries -- recorders, not a screen.
//
// `VISUDLG.CPP:39-421` is the visual-controls dialog's arithmetic: the
// resolution-scaled geometry `Init` computes, the eight-gadget list `Process`
// builds, the slider values it seeds from the options store, the redraw passes
// and the input switch. Everything it calls that is not that arithmetic lives
// here as a recorder (C++ side) or in `rust/cnc_visudlg_td` (Rust side), so
// the differential harness can compare both without a display:
//
//   * the window layer (`Set_Logic_Page`, `Hide_Mouse`, `Dialog_Box`,
//     `Draw_Caption`, `Fancy_Text_Print`, `Show_Mouse`, `Call_Back`,
//     `Main_Loop`, and the palette `Set` the options store guards);
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the font measurements the `TextButtonClass` `-1` branch consumes (a
//     fixed 6 pixels per character, an 8 px font with 2 px spacing);
//   * the text resource lookup.
//
// The record layout is repeated verbatim in `cpp/harness/visudlg_td_diff.cpp`
// and `rust/cnc_visudlg_td/src/lib.rs`.
#include "visudlg.h"

#include <string.h>

// Event kinds, shared with the crate and the harness.
enum {
	EVENT_LOGIC_PAGE = 1,
	EVENT_CALL_BACK = 2,
	EVENT_MAIN_LOOP = 3,
	EVENT_HIDE_MOUSE = 4,
	EVENT_SHOW_MOUSE = 5,
	EVENT_DIALOG_BOX = 6,
	EVENT_CAPTION = 7,
	EVENT_FANCY_TEXT = 8,
	EVENT_INPUT = 9,
	EVENT_ADD_TAIL = 10,
	EVENT_DRAW_ALL = 11,
	EVENT_DRAW_VISIT = 12,
	EVENT_OPTION = 13,
	EVENT_SLIDER_CREATE = 14,
	EVENT_SLIDER_SHAPE = 15,
	EVENT_SLIDER_THUMB = 16,
	EVENT_SLIDER_VALUE = 17,
	EVENT_SLIDER_BUMP = 18,
	EVENT_TEXT_BUTTON = 19,
	EVENT_TOGGLE = 20,
	EVENT_FLAG_TO_REDRAW = 21
};

struct CNC_VisuDlg_TD_Event {
	int kind;
	int v[14];
};

struct CNC_VisuDlg_TD_Record {
	int EventCount;
	CNC_VisuDlg_TD_Event Event[1024];
};

static CNC_VisuDlg_TD_Record Record;
static int InputQueue[32];
static int InputHead;
static int InputTail;

// The scripted key source's surface-restore sentinel. It is never returned to
// `Process`; it sets the flag and yields an unknown key so the next iteration
// takes the shipped redraw branch.
#define CNC_RESTORE_SURFACES_KEY 0x5EED

GraphicViewPortClass SeenBuff(320, 200);
SurfaceMonitorClass AllSurfaces = {0};
GameType GameToPlay = GAME_NORMAL;
OptionsClass Options;
unsigned char * OriginalPalette = 0;
unsigned char * InGamePalette = 0;
bool InMainLoop = false;

int FontHeight = 8;
int FontYSpacing = 2;

int String_Pixel_Width(char const * text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

char const * Text_String(int text)
{
	switch (text) {
		case TXT_GAME_CONTROLS:
			return("Game Controls");
		case TXT_RESET_MENU:
			return("Reset Values");
		case TXT_VISUAL_CONTROLS:
			return("Visual Controls");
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
	if (index >= 0 && index < 1024) {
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

void CNC_Record_LogicPage(int width, int height)
{
	int index = Begin(EVENT_LOGIC_PAGE);
	Put(index, 0, width);
	Put(index, 1, height);
}

void CNC_Record_CallBack(void)
{
	Begin(EVENT_CALL_BACK);
}

void CNC_Record_MainLoop(void)
{
	Begin(EVENT_MAIN_LOOP);
}

void CNC_Record_HideMouse(void)
{
	Begin(EVENT_HIDE_MOUSE);
}

void CNC_Record_ShowMouse(void)
{
	Begin(EVENT_SHOW_MOUSE);
}

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	int index = Begin(EVENT_DIALOG_BOX);
	Put(index, 0, x);
	Put(index, 1, y);
	Put(index, 2, w);
	Put(index, 3, h);
}

void CNC_Record_Caption(int id, int x, int y, int w)
{
	int index = Begin(EVENT_CAPTION);
	Put(index, 0, id);
	Put(index, 1, x);
	Put(index, 2, y);
	Put(index, 3, w);
}

void CNC_Record_FancyText(int id, int x, int y, int fore, int back, int flags)
{
	int index = Begin(EVENT_FANCY_TEXT);
	Put(index, 0, id);
	Put(index, 1, x);
	Put(index, 2, y);
	Put(index, 3, fore);
	Put(index, 4, back);
	Put(index, 5, flags);
}

void CNC_Record_Input(int key)
{
	int index = Begin(EVENT_INPUT);
	Put(index, 0, key);
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	int index = Begin(EVENT_ADD_TAIL);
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
	int index = Begin(EVENT_DRAW_ALL);
	Put(index, 0, forced ? 1 : 0);
}

void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint)
{
	int index = Begin(EVENT_DRAW_VISIT);
	Put(index, 0, kind);
	Put(index, 1, id);
	Put(index, 2, x);
	Put(index, 3, y);
	Put(index, 4, w);
	Put(index, 5, h);
	Put(index, 6, redrew);
	Put(index, 7, repaint);
}

void CNC_Record_Option(int op, int value)
{
	int index = Begin(EVENT_OPTION);
	Put(index, 0, op);
	Put(index, 1, value);
}

void CNC_Record_SliderCreate(int id, int x, int y, int w, int h, int belong)
{
	int index = Begin(EVENT_SLIDER_CREATE);
	Put(index, 0, id);
	Put(index, 1, x);
	Put(index, 2, y);
	Put(index, 3, w);
	Put(index, 4, h);
	Put(index, 5, belong);
}

void CNC_Record_SliderShape(int id, int plus_x, int plus_y, int minus_x,
	int minus_y)
{
	int index = Begin(EVENT_SLIDER_SHAPE);
	Put(index, 0, id);
	Put(index, 1, plus_x);
	Put(index, 2, plus_y);
	Put(index, 3, minus_x);
	Put(index, 4, minus_y);
}

void CNC_Record_SliderThumb(int id, int thumb, int thumb_size)
{
	int index = Begin(EVENT_SLIDER_THUMB);
	Put(index, 0, id);
	Put(index, 1, thumb);
	Put(index, 2, thumb_size);
}

void CNC_Record_SliderValue(int id, int value, int changed)
{
	int index = Begin(EVENT_SLIDER_VALUE);
	Put(index, 0, id);
	Put(index, 1, value);
	Put(index, 2, changed);
}

void CNC_Record_SliderBump(int id, int up, int changed, int value)
{
	int index = Begin(EVENT_SLIDER_BUMP);
	Put(index, 0, id);
	Put(index, 1, up);
	Put(index, 2, changed);
	Put(index, 3, value);
}

void CNC_Record_TextButton(int id, int text, int style, int x, int y, int w,
	int h)
{
	int index = Begin(EVENT_TEXT_BUTTON);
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
	int index = Begin(EVENT_TOGGLE);
	Put(index, 0, id);
	Put(index, 1, is_on);
}

void CNC_Record_FlagToRedraw(int kind, int id)
{
	int index = Begin(EVENT_FLAG_TO_REDRAW);
	Put(index, 0, kind);
	Put(index, 1, id);
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return(0);
	}
	KeyNumType key = (KeyNumType)InputQueue[InputHead++ % 32];
	if (key == CNC_RESTORE_SURFACES_KEY) {
		AllSurfaces.SurfacesRestored = 1;
		return((KeyNumType)0x1234);
	}
	return(key);
}

void Set_Logic_Page(GraphicViewPortClass & page)
{
	CNC_Record_LogicPage(page.Get_Width(), page.Get_Height());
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

void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...)
{
	CNC_Record_FancyText(text, (int)x, (int)y, (int)fore, (int)back,
		(int)flag);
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

void Set_Palette(void *)
{
}

extern "C" const CNC_VisuDlg_TD_Record *CNC_VisuDlg_TD_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_VisuDlg_TD_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;

	// The fixture resets the state the shipped globals start with:
	// `OPTIONS.CPP`'s constructor sets every visual setting to 0x80, `SeenBuff`
	// is 320x200, the game type is the normal game, and no surface is waiting
	// to be restored.
	Options.Brightness = 0x80;
	Options.Contrast = 0x80;
	Options.Color = 0x80;
	Options.Tint = 0x80;
	GameToPlay = GAME_NORMAL;
	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	AllSurfaces.SurfacesRestored = 0;
	InMainLoop = false;
}

extern "C" void CNC_VisuDlg_TD_Push_Input(int key)
{
	InputQueue[InputTail++ % 32] = key;
}

extern "C" void CNC_VisuDlg_TD_Set_GameType(int game_type)
{
	GameToPlay = (GameType)game_type;
}

extern "C" void CNC_VisuDlg_TD_Set_Screen(int width, int height)
{
	SeenBuff.Width = width;
	SeenBuff.Height = height;
}
