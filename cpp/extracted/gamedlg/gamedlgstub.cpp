// The behaviour the game-controls dialog's closure carries -- recorders, not
// a screen.
//
// `TIBERIANDAWN/GAMEDLG.CPP` is the dialog's arithmetic: the 232x141 (or
// 464x282 at 640x400) window, the five gadget positions, the slider values
// derived from `Options`, the redraw pass (including the
// `AllSurfaces.SurfacesRestored` redraw) and the input switch. Everything it
// calls that is not that arithmetic is recorded here (C++ side) or in
// `rust/cnc_gamedlg_td` (Rust side), so the differential harness compares the
// two without a display:
//
//   * the window layer (`Dialog_Box`, `Draw_Caption`, `Hide_Mouse`,
//     `Show_Mouse`, `Set_Logic_Page`);
//   * the scripted key source the shipped `GadgetClass::Input` is replaced by;
//   * the game callback pair (`Call_Back`, `Main_Loop`);
//   * the text printer and lookup, with the fixed font metric;
//   * `Options.Save_Settings`, the `GAMESPEED` event queue and the three
//     dialog launches.
//
// The record layout is repeated verbatim in `cpp/harness/gamedlg_td_diff.cpp`
// and `rust/cnc_gamedlg_td/src/lib.rs`.
#include "gamedlg.h"

#include <string.h>

struct CNC_Gamedlg_AddTail {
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

struct CNC_Gamedlg_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Gamedlg_Fancy {
	int text;
	int x;
	int y;
	int fore;
	int back;
	int flag;
};

struct CNC_Gamedlg_Slider {
	int op;
	int id;
	int value;
	int cur;
	int max;
	int thumb;
	int thumb_size;
	int thumb_start;
};

struct CNC_Gamedlg_Record {
	int LogicPageSets;
	int CallBacks;
	int MainLoopCalls;

	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX;
	int BoxY;
	int BoxW;
	int BoxH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int FancyCalls;
	CNC_Gamedlg_Fancy Fancy[16];

	int InputCalls;
	int InputKeys[16];

	int AddTailCalls;
	CNC_Gamedlg_AddTail AddTail[8];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Gamedlg_Visit Visit[16];

	int TurnOnCalls;
	int TurnOnID[8];

	int TurnOffCalls;
	int TurnOffID[8];

	int SliderCalls;
	CNC_Gamedlg_Slider Slider[16];

	int EventCalls;
	int EventType[4];
	int EventValue[4];

	int SaveCalls;
	int SaveGameSpeed[4];

	int VisualCalls;
	int SoundCalls;

	int MessageBoxCalls;
	int MessageBoxHash;

	int MapFlagCalls;
	int MapFlagComplete[8];
	int MapRenderCalls;
};

static CNC_Gamedlg_Record Record;
static int InputQueue[16];
static int InputHead;
static int InputTail;
static int MainLoopResult;

/* `WWSTD.H`'s display surface, `WIN32LIB/MISC.H`'s monitor, and the two
** `Options` settings the dialog reads (`OPTIONS.H:78-80`). */
GraphicViewPortClass SeenBuff = {320, 200};
SurfaceMonitorClass AllSurfaces;
OptionsClass Options;
EventQueueClass OutList;
GameType GameToPlay;
int SoundType;
SessionClass Session;
MouseClass Map;

/* The fixed metric shims: 6 pixels per character, an 8 pixel font with 2
** pixels of vertical spacing. They exist so the dialog's own width/position
** formulas are deterministic; the formulas are what the harness pins. */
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
		case TXT_SOUND_CONTROLS:
			return("Sound Controls");
		case TXT_VISUAL_CONTROLS:
			return("Visual Controls");
		case TXT_SPEED:
			return("Game Speed:");
		case TXT_SCROLLRATE:
			return("Scroll Rate:");
		case TXT_OPTIONS_MENU:
			return("Options Menu");
		case TXT_FASTER:
			return("Faster");
		case TXT_SLOWER:
			return("Slower");
		case TXT_NO_SOUND_CARD:
			return("No Sound Card Detected");
		default:
			return("#");
	}
}

void CNC_Record_Save_Settings(int gamespeed)
{
	if (Record.SaveCalls < 4) {
		Record.SaveGameSpeed[Record.SaveCalls] = gamespeed;
	}
	Record.SaveCalls++;
}

void CNC_Record_Event(int type, int value)
{
	if (Record.EventCalls < 4) {
		Record.EventType[Record.EventCalls] = type;
		Record.EventValue[Record.EventCalls] = value;
	}
	Record.EventCalls++;
}

void CNC_Record_Visual(void)
{
	Record.VisualCalls++;
}

void CNC_Record_Sound(void)
{
	Record.SoundCalls++;
}

static int Text_Hash(char const * text)
{
	/* FNV-1a, 32-bit: a stable identity for the message text without
	** comparing pointers across the two binaries. */
	unsigned hash = 2166136261u;
	if (text) {
		while (*text) {
			hash ^= (unsigned char)*text++;
			hash *= 16777619u;
		}
	}
	return((int)hash);
}

void CNC_Record_MessageBox(char const * msg)
{
	if (Record.MessageBoxCalls == 0) {
		Record.MessageBoxHash = Text_Hash(msg);
	}
	Record.MessageBoxCalls++;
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
	Record.MainLoopCalls++;
}

void CNC_Record_HideMouse(void)
{
	Record.HideMouse++;
}

void CNC_Record_ShowMouse(void)
{
	Record.ShowMouse++;
}

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	if (Record.BoxCalls == 0) {
		Record.BoxX = x;
		Record.BoxY = y;
		Record.BoxW = w;
		Record.BoxH = h;
	}
	Record.BoxCalls++;
}

void CNC_Record_Caption(int id, int x, int y, int w)
{
	if (Record.CaptionCalls == 0) {
		Record.CaptionID = id;
		Record.CaptionX = x;
		Record.CaptionY = y;
		Record.CaptionW = w;
	}
	Record.CaptionCalls++;
}

void CNC_Record_Fancy(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, unsigned flag)
{
	if (Record.FancyCalls < 16) {
		CNC_Gamedlg_Fancy * entry = &Record.Fancy[Record.FancyCalls];
		entry->text = text;
		entry->x = (int)x;
		entry->y = (int)y;
		entry->fore = (int)fore;
		entry->back = (int)back;
		entry->flag = (int)flag;
	}
	Record.FancyCalls++;
}

void CNC_Record_Input(int key)
{
	if (Record.InputCalls < 16) {
		Record.InputKeys[Record.InputCalls] = key;
	}
	Record.InputCalls++;
}

void CNC_Record_Toggle(int on, unsigned id)
{
	if (on) {
		if (Record.TurnOnCalls < 8) {
			Record.TurnOnID[Record.TurnOnCalls] = (int)id;
		}
		Record.TurnOnCalls++;
	} else {
		if (Record.TurnOffCalls < 8) {
			Record.TurnOffID[Record.TurnOffCalls] = (int)id;
		}
		Record.TurnOffCalls++;
	}
}

void CNC_Record_Slider(int op, unsigned id, int value, int cur, int max,
	int thumb, int thumb_size, int thumb_start)
{
	if (Record.SliderCalls < 16) {
		CNC_Gamedlg_Slider * entry = &Record.Slider[Record.SliderCalls];
		entry->op = op;
		entry->id = (int)id;
		entry->value = value;
		entry->cur = cur;
		entry->max = max;
		entry->thumb = thumb;
		entry->thumb_size = thumb_size;
		entry->thumb_start = thumb_start;
	}
	Record.SliderCalls++;
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	if (Record.AddTailCalls < 8) {
		CNC_Gamedlg_AddTail * entry = &Record.AddTail[Record.AddTailCalls];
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
	if (Record.DrawAllCalls < 8) {
		Record.DrawAllForced[Record.DrawAllCalls] = forced ? 1 : 0;
		Record.DrawAllVisits[Record.DrawAllCalls] = 0;
	}
	Record.DrawAllCalls++;
}

void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint)
{
	if (Record.VisitCalls < 16) {
		CNC_Gamedlg_Visit * entry = &Record.Visit[Record.VisitCalls];
		entry->kind = kind;
		entry->id = id;
		entry->x = x;
		entry->y = y;
		entry->w = w;
		entry->h = h;
		entry->redrew = redrew;
		entry->repaint = repaint;
	}
	if (Record.DrawAllCalls > 0 && Record.DrawAllCalls <= 8) {
		Record.DrawAllVisits[Record.DrawAllCalls-1]++;
	}
	Record.VisitCalls++;
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return(KN_NONE);
	}
	KeyNumType key = InputQueue[InputHead++ % 16];

	/* The sentinel stands in for a DirectDraw restore arriving between two
	** passes; `Process` never sees it. */
	if (key == CNC_RESTORE_SURFACES_KEY) {
		AllSurfaces.SurfacesRestored = TRUE;
		return(0x1234);
	}
	return(key);
}

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Record_DialogBox(x, y, w, h);
}

void Draw_Caption(int id, int x, int y, int w)
{
	CNC_Record_Caption(id, x, y, w);
}

void Hide_Mouse(void)
{
	CNC_Record_HideMouse();
}

void Show_Mouse(void)
{
	CNC_Record_ShowMouse();
}

void Set_Logic_Page(GraphicViewPortClass &)
{
	CNC_Record_LogicPage();
}

void Call_Back(void)
{
	CNC_Record_CallBack();
}

int Main_Loop(void)
{
	CNC_Record_MainLoop();
	return(MainLoopResult);
}

void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag)
{
	CNC_Record_Fancy(text, x, y, fore, back, (unsigned)flag);
}

/* `FUNCTION.H:601-602`'s `RemapControlType *` spelling: the scheme's
** `Color` is the shipped `_GreyScheme = {15}` value, 0. */
void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore,
	unsigned back, TextPrintType flag)
{
	CNC_Record_Fancy(text, x, y, fore ? fore->Color : 0, back, (unsigned)flag);
}

/* `GADGET.CPP:83-84`. */
static RemapControlType GreyScheme = {15};
RemapControlType * GadgetClass::Get_Color_Scheme(void)
{
	return(&GreyScheme);
}

/* `EXTERNS.H:125`'s two reached `Map` members. */
MouseClass::MouseClass(void) {}

void MouseClass::Flag_To_Redraw(bool complete)
{
	int i = Record.MapFlagCalls;
	if (i < 8) {
		Record.MapFlagComplete[i] = complete ? 1 : 0;
	}
	Record.MapFlagCalls++;
}

void MouseClass::Render(void)
{
	Record.MapRenderCalls++;
}

/* `MSGBOX.H:46`'s string form, recorded like the twin's CCMessageBox. */
void WWMessageBox::Process(char const * msg)
{
	CNC_Record_MessageBox(msg);
}

extern "C" const CNC_Gamedlg_Record *CNC_Gamedlg_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Gamedlg_Record_Reset(int game_to_play, int sound_type,
	int gamespeed, int scrollrate, int main_loop_result, int seen_width,
	int seen_height)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
	AllSurfaces.SurfacesRestored = FALSE;
	SeenBuff.Width = seen_width;
	SeenBuff.Height = seen_height;
	GameToPlay = game_to_play;
	SoundType = sound_type;
	Options.GameSpeed = (unsigned int)gamespeed;
	Options.ScrollRate = scrollrate;
	MainLoopResult = main_loop_result;
	Session.Type = 0;
	Record.MapFlagCalls = 0;
	Record.MapRenderCalls = 0;
}

extern "C" void CNC_Gamedlg_Set_Session(int type)
{
	Session.Type = type;
}

extern "C" void CNC_Gamedlg_Push_Input(int key)
{
	InputQueue[InputTail++ % 16] = key;
}
