// The behaviour the dialog's closure carries -- recorders, not a screen.
//
// `TIBERIANDAWN/SOUNDDLG.CPP` is the dialog's arithmetic: the factor-scaled
// geometry, the eleven-gadget list it builds, the theme list it fills, the
// redraw pass and the input switch. Everything it calls that is not that
// arithmetic lives here as a recorder (C++ side) or in `rust/cnc_sounddlg_td`
// (Rust side), so the differential harness can compare both without a display:
//
//   * the window/display layer (`Dialog_Box`, `Draw_Caption`, `Hide_Mouse`,
//     `Show_Mouse`, `Set_Logic_Page`, `Call_Back`, `Main_Loop`);
//   * the text printers (`Fancy_Text_Print`, `Conquer_Clip_Text_Print`) and
//     `Text_String`;
//   * the theme catalogue and the option setters (deterministic shims);
//   * `Hires_Retrieve`/`MixFileClass::Retrieve` and the shape frame
//     measurements (fixed 20x20 closure inputs);
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by.
//
// The record layout is repeated verbatim in `cpp/harness/sounddlg_td_diff.cpp`
// and `rust/cnc_sounddlg_td/src/lib.rs`.
#include "sounddlg.h"

#include <string.h>

struct CNC_SoundDlg_AddTail {
	int this_kind;
	int this_id;
	int this_x;
	int this_y;
	int this_w;
	int this_h;
	int list_kind;
	int list_id;
	int list_x;
	int list_y;
	int list_w;
	int list_h;
};

struct CNC_SoundDlg_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_SoundDlg_Print {
	int text;
	int x;
	int y;
	int fore;
	int back;
	int flag;
};

struct CNC_SoundDlg_Option {
	int op;
	int value;
};

struct CNC_SoundDlg_ThemeCall {
	int op;
	int value;
};

struct CNC_SoundDlg_Item {
	int index;
	char text[96];
};

struct CNC_SoundDlg_Clip {
	int x;
	int y;
	int width;
	unsigned fore;
	unsigned back;
	unsigned flag;
	char text[96];
};

struct CNC_SoundDlg_Fill {
	int x1;
	int y1;
	int x2;
	int y2;
	int color;
};

struct CNC_SoundDlg_Record {
	int ScreenWidth;
	int ScreenHeight;
	int InitCalls;
	int InitFactor;

	int LogicPageSets;
	int CallBacks;
	int MainLoops;
	int HideMouse;
	int ShowMouse;

	int DialogBoxCalls;
	int DialogBox[4];

	int CaptionCalls;
	int Caption[4];

	int FancyCalls;
	CNC_SoundDlg_Print Fancy[8];

	int AddTailCalls;
	CNC_SoundDlg_AddTail AddTail[16];

	int DrawAllCalls;
	int DrawAllForced[4];
	int DrawAllVisits[4];

	int VisitCalls;
	CNC_SoundDlg_Visit Visit[32];

	int InputCalls;
	int InputKeys[16];

	int OptionsCalls;
	CNC_SoundDlg_Option Options[8];

	int ThemeCalls;
	CNC_SoundDlg_ThemeCall Theme[8];

	int ItemCalls;
	CNC_SoundDlg_Item Items[40];

	int TabsCalls;
	int TabCount;
	int Tabs[3];

	int SelectedCalls;
	int Selected[4];

	int FreedItems;

	int ClipCalls;
	CNC_SoundDlg_Clip Clip[8];

	int FillCalls;
	CNC_SoundDlg_Fill Fill[8];
};

static CNC_SoundDlg_Record Record;
static int InputQueue[16];
static int InputHead;
static int InputTail;

/* The display and the surface monitor (`WWSTD.H`, `WIN32LIB/MISC.H`). */
GraphicViewPortClass SeenBuff = {320, 200};
GraphicViewPortClass * LogicPage = 0;
SurfaceMonitorClass AllSurfaces;

GameType GameToPlay = GAME_NORMAL;

OptionsClass Options;
ThemeClass Theme;

/* The fixed metric shims: 6 pixels per character, an 8 pixel font with 2
** pixels of vertical spacing. They exist so the buttons' `-1` measurements are
** deterministic; the dialog's own formulas are what the harness pins. */
int FontHeight = 8;
int FontYSpacing = 2;

int String_Pixel_Width(char const * text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

int Char_Pixel_Width(char)
{
	return(6);
}

char const * Text_String(int text)
{
	switch (text) {
		case TXT_OPTIONS_MENU:
			return("Options Menu");
		case TXT_ON:
			return("On");
		case TXT_OFF:
			return("Off");
		default:
			return("#");
	}
}

/* Closure inputs: the shape/asset lookup answers a non-null token and the
** frame measurement is fixed at 20x20, so the two shape buttons have the same
** deterministic dimensions on both sides. */
void const * Hires_Retrieve(char *)
{
	return((void const *)1);
}

void const * MixFileClass::Retrieve(char const *)
{
	return((void const *)1);
}

int Get_Build_Frame_Width(void const *)
{
	return(20);
}

int Get_Build_Frame_Height(void const *)
{
	return(20);
}

void CNC_Record_FillRect(int x1, int y1, int x2, int y2, int color)
{
	if (Record.FillCalls < 8) {
		CNC_SoundDlg_Fill * entry = &Record.Fill[Record.FillCalls];
		entry->x1 = x1;
		entry->y1 = y1;
		entry->x2 = x2;
		entry->y2 = y2;
		entry->color = color;
	}
	Record.FillCalls++;
}

void CNC_Record_Fancy(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, unsigned flag)
{
	if (Record.FancyCalls < 8) {
		CNC_SoundDlg_Print * entry = &Record.Fancy[Record.FancyCalls];
		entry->text = text;
		entry->x = (int)x;
		entry->y = (int)y;
		entry->fore = (int)fore;
		entry->back = (int)back;
		entry->flag = (int)flag;
	}
	Record.FancyCalls++;
}

void CNC_Record_Clip(int x, int y, int width, unsigned fore, unsigned back,
	unsigned flag, char const * text)
{
	if (Record.ClipCalls < 8) {
		CNC_SoundDlg_Clip * entry = &Record.Clip[Record.ClipCalls];
		entry->x = x;
		entry->y = y;
		entry->width = width;
		entry->fore = fore;
		entry->back = back;
		entry->flag = flag;
		entry->text[0] = 0;
		if (text) {
			strncpy(entry->text, text, sizeof(entry->text)-1);
			entry->text[sizeof(entry->text)-1] = 0;
		}
	}
	Record.ClipCalls++;
}

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	if (Record.DialogBoxCalls == 0) {
		Record.DialogBox[0] = x;
		Record.DialogBox[1] = y;
		Record.DialogBox[2] = w;
		Record.DialogBox[3] = h;
	}
	Record.DialogBoxCalls++;
}

void CNC_Record_Caption(int text, int x, int y, int w)
{
	if (Record.CaptionCalls == 0) {
		Record.Caption[0] = text;
		Record.Caption[1] = x;
		Record.Caption[2] = y;
		Record.Caption[3] = w;
	}
	Record.CaptionCalls++;
}

void CNC_Record_HideMouse(void)
{
	Record.HideMouse++;
}

void CNC_Record_ShowMouse(void)
{
	Record.ShowMouse++;
}

void CNC_Record_LogicPage(void)
{
	Record.LogicPageSets++;
}

void CNC_Record_CallBack(void)
{
	Record.CallBacks++;
}

void CNC_Record_MainLoop(void)
{
	Record.MainLoops++;
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	if (Record.AddTailCalls < 16) {
		CNC_SoundDlg_AddTail * entry = &Record.AddTail[Record.AddTailCalls];
		entry->this_kind = this_kind;
		entry->this_id = this_id;
		entry->this_x = this_x;
		entry->this_y = this_y;
		entry->this_w = this_w;
		entry->this_h = this_h;
		entry->list_kind = list_kind;
		entry->list_id = list_id;
		entry->list_x = list_x;
		entry->list_y = list_y;
		entry->list_w = list_w;
		entry->list_h = list_h;
	}
	Record.AddTailCalls++;
}

void CNC_Record_DrawAll(int forced)
{
	if (Record.DrawAllCalls < 4) {
		Record.DrawAllForced[Record.DrawAllCalls] = forced ? 1 : 0;
		Record.DrawAllVisits[Record.DrawAllCalls] = 0;
	}
	Record.DrawAllCalls++;
}

void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint)
{
	if (Record.VisitCalls < 32) {
		CNC_SoundDlg_Visit * entry = &Record.Visit[Record.VisitCalls];
		entry->kind = kind;
		entry->id = id;
		entry->x = x;
		entry->y = y;
		entry->w = w;
		entry->h = h;
		entry->redrew = redrew;
		entry->repaint = repaint;
	}
	if (Record.DrawAllCalls > 0 && Record.DrawAllCalls <= 4) {
		Record.DrawAllVisits[Record.DrawAllCalls-1]++;
	}
	Record.VisitCalls++;
}

void CNC_Record_Input(int key)
{
	if (Record.InputCalls < 16) {
		Record.InputKeys[Record.InputCalls] = key;
	}
	Record.InputCalls++;
}

void CNC_Record_Options(int op, int value)
{
	if (Record.OptionsCalls < 8) {
		Record.Options[Record.OptionsCalls].op = op;
		Record.Options[Record.OptionsCalls].value = value;
	}
	Record.OptionsCalls++;
}

void CNC_Record_Theme(int op, int value)
{
	if (Record.ThemeCalls < 8) {
		Record.Theme[Record.ThemeCalls].op = op;
		Record.Theme[Record.ThemeCalls].value = value;
	}
	Record.ThemeCalls++;
}

void CNC_Record_Item(int index, char const * text)
{
	if (Record.ItemCalls < 40) {
		CNC_SoundDlg_Item * entry = &Record.Items[Record.ItemCalls];
		entry->index = index;
		entry->text[0] = 0;
		if (text) {
			strncpy(entry->text, text, sizeof(entry->text)-1);
			entry->text[sizeof(entry->text)-1] = 0;
		}
	}
	Record.ItemCalls++;
}

void CNC_Record_SetTabs(int count, int const * tabs)
{
	Record.TabsCalls++;
	Record.TabCount = count;
	for (int index = 0; index < 3; index++) {
		Record.Tabs[index] = (index < count && tabs) ? tabs[index] : 0;
	}
}

void CNC_Record_SetSelected(int index)
{
	if (Record.SelectedCalls < 4) {
		Record.Selected[Record.SelectedCalls] = index;
	}
	Record.SelectedCalls++;
}

void CNC_Record_Freed(int)
{
	Record.FreedItems++;
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return(0);
	}
	KeyNumType key = InputQueue[InputHead++ % 16];

	/* The sentinel can only come from the scripted source. It stands in for a
	** DirectDraw restore arriving between two passes. `Process` never sees it. */
	if (key == 0x5EED) {
		AllSurfaces.SurfacesRestored = TRUE;
		return(0x1234);
	}
	return(key);
}

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Record_DialogBox(x, y, w, h);
}

void Draw_Caption(int text, int x, int y, int w)
{
	CNC_Record_Caption(text, x, y, w);
}

void Hide_Mouse(void)
{
	CNC_Record_HideMouse();
}

void Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}

GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass & page)
{
	LogicPage = &page;
	CNC_Record_LogicPage();
	return(LogicPage);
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

void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...)
{
	CNC_Record_Fancy(text, x, y, fore, back, flag);
}

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width,
	int const * tabs)
{
	(void)tabs;
	CNC_Record_Clip((int)x, (int)y, (int)width, fore, back, flag, text);
}

extern "C" const CNC_SoundDlg_Record *CNC_SoundDlg_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_SoundDlg_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;

	SeenBuff.Width = 320;
	SeenBuff.Height = 200;
	LogicPage = 0;
	AllSurfaces.SurfacesRestored = FALSE;
	GameToPlay = GAME_NORMAL;

	FontHeight = 8;
	FontYSpacing = 2;

	Options.GameSpeed = 0;
	Options.ScrollRate = 0;
	Options.Brightness = 0;
	Options.Volume = 96;
	Options.ScoreVolume = 96;
	Options.Contrast = 0;
	Options.Color = 0;
	Options.Tint = 0;
	Options.AutoScroll = 0;
	Options.IsScoreRepeat = 0;
	Options.IsScoreShuffle = 0;
	Options.IsDeathAnnounce = 0;
	Options.IsFreeScroll = 0;

	Theme.Score = (ThemeType)3;
	Theme.Pending = THEME_NONE;

	Record.ScreenWidth = SeenBuff.Width;
	Record.ScreenHeight = SeenBuff.Height;
}

extern "C" void CNC_SoundDlg_Set_Screen(int width, int height)
{
	SeenBuff.Width = width;
	SeenBuff.Height = height;
	Record.ScreenWidth = width;
	Record.ScreenHeight = height;
}

extern "C" void CNC_SoundDlg_Set_Options(int score_volume, int volume,
	int shuffle, int repeat)
{
	Options.ScoreVolume = (unsigned char)score_volume;
	Options.Volume = (unsigned char)volume;
	Options.IsScoreShuffle = shuffle;
	Options.IsScoreRepeat = repeat;
}

extern "C" void CNC_SoundDlg_Push_Input(int key)
{
	InputQueue[InputTail++ % 16] = key;
}
