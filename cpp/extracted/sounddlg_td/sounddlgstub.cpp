// The behaviour the sound-controls dialog's closure carries -- recorders,
// not a screen.
//
// `TIBERIANDAWN/SOUNDDLG.CPP` is the dialog's arithmetic: the `Init`
// layout fields, the gadget list `Process` builds (list box, return button,
// two shape buttons, two toggles, two sliders, the two click catchers), the
// theme loop that fills the list box, the redraw pass, the input switch and
// the save/cleanup epilogue. Everything it calls that is not that arithmetic
// is recorded here (C++ side) or in `rust/cnc_sounddlg_td` (Rust side), so
// the differential harness compares the two without a display:
//
//   * the window layer (`Dialog_Box`, `Draw_Caption`, `Hide_Mouse`,
//     `Show_Mouse`, `Set_Logic_Page`);
//   * the scripted key source the shipped `GadgetClass::Input` is replaced
//     by;
//   * the game callback pair (`Call_Back`, `Main_Loop`);
//   * the text printer, the clipped printer `Draw_Entry` reaches, the text
//     lookup and the fixed font metric;
//   * `OptionsClass`'s four settings, its `Save_Settings`, the score-volume
//     setter and the feedback bleep;
//   * the theme fixture tables (`Max_Themes` 37, allowed at 0/2/3, lengths
//     `100 + 37 * index`, the three names, the current score) and the
//     `Queue_Song`/`Stop` recorders;
//   * `MixFileClass::Retrieve`/`Hires_Retrieve` with the shape fixtures
//     `Get_Build_Frame_Width`/`Height` read.
//
// The record layout is repeated verbatim in `cpp/harness/sounddlg_td_diff.cpp`
// and `rust/cnc_sounddlg_td/src/lib.rs`.
#include "sounddlg.h"

#include <string.h>

struct CNC_Sounddlg_AddTail {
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

struct CNC_Sounddlg_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Sounddlg_Fancy {
	int text;
	int x;
	int y;
	int fore;
	int back;
	int flag;
};

struct CNC_Sounddlg_Clip {
	int hash;
	int x;
	int y;
	int fore;
	int back;
	int flag;
	int width;
};

struct CNC_Sounddlg_Fill {
	int sx;
	int sy;
	int dx;
	int dy;
	int color;
};

struct CNC_Sounddlg_Slider {
	int op;
	int id;
	int value;
	int cur;
	int max;
	int thumb;
	int thumb_size;
	int thumb_start;
};

struct CNC_Sounddlg_AddItem {
	int id;
	int count;
	int index;
};

struct CNC_Sounddlg_Record {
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
	CNC_Sounddlg_Fancy Fancy[16];

	int ClipPrintCalls;
	CNC_Sounddlg_Clip Clip[16];

	int FillRectCalls;
	CNC_Sounddlg_Fill Fill[16];

	int InputCalls;
	int InputKeys[16];

	int AddTailCalls;
	CNC_Sounddlg_AddTail AddTail[12];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Sounddlg_Visit Visit[16];

	int TurnOnCalls;
	int TurnOnID[8];

	int TurnOffCalls;
	int TurnOffID[8];

	int SliderCalls;
	CNC_Sounddlg_Slider Slider[16];

	int AddItemCalls;
	CNC_Sounddlg_AddItem AddItem[8];

	int SetSelectedCalls;
	int SetSelectedIndex[4];
	int SetSelectedCount[4];

	int SetTabsCalls;
	int SetTabs[4][3];

	int RemoveCalls;
	int RemoveCount[4];

	int ThemeQueueCalls;
	int ThemeQueueSong[8];
	int ThemeStopCalls;

	int ScoreVolCalls;
	int ScoreVolValue[4];

	int SoundVolCalls;
	int SoundVolValue[4];
	int SoundVolFeedback[4];

	int ShuffleSets;
	int RepeatSets;

	int SaveCalls;

	int RetrieveCalls;
	int RetrieveHired[8];
	int RetrieveHash[8];

	int HiresCalls;
	int HiresHash[4];

	int ShapeExtentsCalls;
	int ShapeW[8];
	int ShapeH[8];

	int SoundEffectCalls;
	int SoundEffectVoc[4];
};

static CNC_Sounddlg_Record Record;
static int InputQueue[16];
static int InputHead;
static int InputTail;
static int MainLoopResult;

/* `WWSTD.H`'s display surface, `WIN32LIB/MISC.H`'s monitor, and the `Options`
** settings the dialog reads (`OPTIONS.H:82-89`). */
GraphicViewPortClass SeenBuff = {320, 200};
SurfaceMonitorClass AllSurfaces;
OptionsClass Options;
ThemeClass Theme;
GraphicViewPortClass *LogicPage = &SeenBuff;
GameType GameToPlay;

/* The fixed metric shims: 6 pixels per character, an 8 pixel font with 2
** pixels of vertical spacing. They exist so the dialog's own height formula
** and the list's `LineHeight` are deterministic; the formulas are what the
** harness pins. */
int FontHeight = 8;
int FontYSpacing = 2;

/* The theme fixture tables: `Max_Themes()` is `THEME_COUNT` 37
** (`DEFINES.H:349-391`), themes 0, 2 and 3 are allowed, each theme's length
** is `100 + 37 * index` seconds, and the current score is a reset input. */
static int ThemeScore;
static unsigned char const ThemeAllowed[THEME_COUNT] = {
	1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
	0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
};

static int Theme_Length(int index)
{
	return 100 + 37 * index;
}

static char const * const ThemeNames[5] = {
	"Alpha",
	"#",
	"Charlie",
	"Delta",
	"#"
};

static char const * Theme_Name(int index)
{
	if (index >= 0 && index < 5) {
		return ThemeNames[index];
	}
	return "#";
}

/* The shape fixtures. The first two shorts are the extents
** `Get_Build_Frame_Width`/`Height` read; the dialog asks for the stop/play
** shapes through `MixFileClass::Retrieve` and the list's scroll shapes
** through `Hires_Retrieve`. */
static unsigned char const ShapeBtnUp[16] = {9, 0, 7, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static unsigned char const ShapeBtnDn[16] = {9, 0, 7, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2};
static unsigned char const ShapeBtnStop[16] = {20, 0, 10, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3};
static unsigned char const ShapeBtnStopH[16] = {40, 0, 20, 0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4};
static unsigned char const ShapeBtnPlay[16] = {22, 0, 11, 0, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5};
static unsigned char const ShapeBtnPlayH[16] = {44, 0, 22, 0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6};

unsigned short Get_Build_Frame_Width(void const * dataptr)
{
	unsigned short value;
	memcpy(&value, dataptr, sizeof(value));
	return value;
}

unsigned short Get_Build_Frame_Height(void const * dataptr)
{
	unsigned short value;
	memcpy((char *)&value, (char const *)dataptr + 2, sizeof(value));
	return value;
}

int String_Pixel_Width(char const * text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

char const * Text_String(int text)
{
	switch (text) {
		case TXT_SOUND_CONTROLS:
			return("Sound Controls");
		case TXT_OPTIONS_MENU:
			return("Options Menu");
		case TXT_SHUFFLE:
			return("Shuffle");
		case TXT_REPEAT:
			return("Repeat");
		case TXT_MUSIC_VOLUME:
			return("Music volume:");
		case TXT_SOUND_VOLUME:
			return("Sound volume:");
		case TXT_ON:
			return("On");
		case TXT_OFF:
			return("Off");
		default:
			return("#");
	}
}

/* FNV-1a, 32-bit: a stable identity for text without comparing pointers
** across the two binaries. */
static int Text_Hash(char const * text)
{
	unsigned hash = 2166136261u;
	if (text) {
		while (*text) {
			hash ^= (unsigned char)*text++;
			hash *= 16777619u;
		}
	}
	return((int)hash);
}

/* `WIN32LIB/AUDIO.H:136`'s score-volume setter, recorded. */
int Set_Score_Vol(int volume)
{
	if (Record.ScoreVolCalls < 4) {
		Record.ScoreVolValue[Record.ScoreVolCalls] = volume;
	}
	Record.ScoreVolCalls++;
	return(volume);
}

/* `FUNCTION.H:323`'s feedback bleep, recorded. */
int Sound_Effect(VocType voc, void *)
{
	if (Record.SoundEffectCalls < 4) {
		Record.SoundEffectVoc[Record.SoundEffectCalls] = voc;
	}
	Record.SoundEffectCalls++;
	return(1);
}

/* ---- ThemeClass's fixture members ---- */

int ThemeClass::Track_Length(ThemeType index)
{
	return Theme_Length((int)index);
}

char const * ThemeClass::Full_Name(ThemeType index) const
{
	return Theme_Name((int)index);
}

bool ThemeClass::Is_Allowed(ThemeType index) const
{
	if (index < 0 || index >= THEME_COUNT) {
		return(false);
	}
	return(ThemeAllowed[index] != 0);
}

void ThemeClass::Queue_Song(ThemeType index)
{
	CNC_Record_Theme(1, (int)index);
}

void ThemeClass::Stop(void)
{
	ThemeScore = -1;
	CNC_Record_Theme(0, THEME_NONE);
}

/* `MIXFILE.H:55`, recorded, returning the fixture. */
void const * MixFileClass::Retrieve(char const * filename)
{
	void const * shape = NULL;
	if (strcmp(filename, "BTN-ST.SHP") == 0) {
		shape = ShapeBtnStop;
	} else if (strcmp(filename, "BTN-STH.SHP") == 0) {
		shape = ShapeBtnStopH;
	} else if (strcmp(filename, "BTN-PL.SHP") == 0) {
		shape = ShapeBtnPlay;
	} else if (strcmp(filename, "BTN-PLH.SHP") == 0) {
		shape = ShapeBtnPlayH;
	}
	CNC_Record_Retrieve(0, Text_Hash(filename), shape);
	return(shape);
}

/* `FUNCTION.H:385`, recorded, returning the fixture. */
void const * Hires_Retrieve(char * name)
{
	void const * shape = NULL;
	if (strcmp(name, "BTN-UP.SHP") == 0) {
		shape = ShapeBtnUp;
	} else if (strcmp(name, "BTN-DN.SHP") == 0) {
		shape = ShapeBtnDn;
	}
	if (Record.HiresCalls < 4) {
		Record.HiresHash[Record.HiresCalls] = Text_Hash(name);
	}
	Record.HiresCalls++;
	return(shape);
}

/* ---- recorders ---- */

void CNC_Record_Save_Settings(void)
{
	Record.SaveCalls++;
}

void CNC_Record_Theme(int op, int song)
{
	if (op == 1) {
		if (Record.ThemeQueueCalls < 8) {
			Record.ThemeQueueSong[Record.ThemeQueueCalls] = song;
		}
		Record.ThemeQueueCalls++;
	} else {
		Record.ThemeStopCalls++;
	}
}

void CNC_Record_Retrieve(int hired, int name_hash, void const * shape)
{
	(void)shape;
	if (Record.RetrieveCalls < 8) {
		Record.RetrieveHired[Record.RetrieveCalls] = hired;
		Record.RetrieveHash[Record.RetrieveCalls] = name_hash;
	}
	Record.RetrieveCalls++;
}

void CNC_Record_ShapeExtents(int width, int height)
{
	if (Record.ShapeExtentsCalls < 8) {
		Record.ShapeW[Record.ShapeExtentsCalls] = width;
		Record.ShapeH[Record.ShapeExtentsCalls] = height;
	}
	Record.ShapeExtentsCalls++;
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
	Record.MainLoopCalls++;
}

void CNC_Record_Fancy(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, unsigned flag)
{
	if (Record.FancyCalls < 16) {
		CNC_Sounddlg_Fancy * entry = &Record.Fancy[Record.FancyCalls];
		entry->text = text;
		entry->x = (int)x;
		entry->y = (int)y;
		entry->fore = (int)fore;
		entry->back = (int)back;
		entry->flag = (int)flag;
	}
	Record.FancyCalls++;
}

void CNC_Record_ClipPrint(int text_hash, unsigned x, unsigned y,
	unsigned fore, unsigned back, unsigned flag, unsigned width)
{
	if (Record.ClipPrintCalls < 16) {
		CNC_Sounddlg_Clip * entry = &Record.Clip[Record.ClipPrintCalls];
		entry->hash = text_hash;
		entry->x = (int)x;
		entry->y = (int)y;
		entry->fore = (int)fore;
		entry->back = (int)back;
		entry->flag = (int)flag;
		entry->width = (int)width;
	}
	Record.ClipPrintCalls++;
}

void CNC_Record_FillRect(int sx, int sy, int dx, int dy, unsigned color)
{
	if (Record.FillRectCalls < 16) {
		CNC_Sounddlg_Fill * entry = &Record.Fill[Record.FillRectCalls];
		entry->sx = sx;
		entry->sy = sy;
		entry->dx = dx;
		entry->dy = dy;
		entry->color = (int)color;
	}
	Record.FillRectCalls++;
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
		CNC_Sounddlg_Slider * entry = &Record.Slider[Record.SliderCalls];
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
	if (Record.AddTailCalls < 12) {
		CNC_Sounddlg_AddTail * entry = &Record.AddTail[Record.AddTailCalls];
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
		CNC_Sounddlg_Visit * entry = &Record.Visit[Record.VisitCalls];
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

void CNC_Record_AddItem(int id, int count, int index)
{
	if (Record.AddItemCalls < 8) {
		CNC_Sounddlg_AddItem * entry = &Record.AddItem[Record.AddItemCalls];
		entry->id = id;
		entry->count = count;
		entry->index = index;
	}
	Record.AddItemCalls++;
}

void CNC_Record_SetSelectedIndex(int index, int count)
{
	if (Record.SetSelectedCalls < 4) {
		Record.SetSelectedIndex[Record.SetSelectedCalls] = index;
		Record.SetSelectedCount[Record.SetSelectedCalls] = count;
	}
	Record.SetSelectedCalls++;
}

void CNC_Record_SetTabs(int a, int b, int c)
{
	if (Record.SetTabsCalls < 4) {
		Record.SetTabs[Record.SetTabsCalls][0] = a;
		Record.SetTabs[Record.SetTabsCalls][1] = b;
		Record.SetTabs[Record.SetTabsCalls][2] = c;
	}
	Record.SetTabsCalls++;
}

void CNC_Record_RemoveItem(int count)
{
	if (Record.RemoveCalls < 4) {
		Record.RemoveCount[Record.RemoveCalls] = count;
	}
	Record.RemoveCalls++;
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

/* The window layer. */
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

/* `FUNCTION.H:444`, recorded with a text hash. */
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width,
	int const * tabs)
{
	(void)tabs;
	CNC_Record_ClipPrint(Text_Hash(text), x, y, fore, back, (unsigned)flag,
		width);
}

/* `GBUFFER.H`'s `Fill_Rect`, recorded. */
void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	CNC_Record_FillRect(sx, sy, dx, dy, color);
}

/* `LIST.CPP:681-701`, the base definition; the module's `MusicListClass`
** override is the one virtual dispatch picks. */
void ListClass::Draw_Entry(int index, int x, int y, int width, int selected)
{
	if (TextFlags & TPF_6PT_GRAD) {
		TextPrintType flags = TextFlags;

		if (selected) {
			flags = flags | TPF_BRIGHT_COLOR;
			LogicPage->Fill_Rect (x, y, x + width - 1, y + LineHeight - 1, CC_GREEN_SHADOW);
		} else {
			if (!(flags & TPF_USE_GRAD_PAL)) {
				flags = flags | TPF_MEDIUM_COLOR;
			}
		}

		Conquer_Clip_Text_Print(List[index], x, y, CC_GREEN, TBLACK, flags, width, Tabs);

	} else {
		Conquer_Clip_Text_Print(List[index], x, y, (selected ? BLUE : WHITE), TBLACK, TextFlags, width, Tabs);
	}
}

extern "C" const CNC_Sounddlg_Record *CNC_Sounddlg_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Sounddlg_Record_Reset(int game_to_play,
	int main_loop_result, int seen_width, int seen_height, int score_volume,
	int volume, int shuffle, int repeat, int theme_score)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
	AllSurfaces.SurfacesRestored = FALSE;
	SeenBuff.Width = seen_width;
	SeenBuff.Height = seen_height;
	GameToPlay = game_to_play;
	Options.ScoreVolume = (unsigned char)score_volume;
	Options.Volume = (unsigned char)volume;
	Options.IsScoreShuffle = shuffle ? 1u : 0u;
	Options.IsScoreRepeat = repeat ? 1u : 0u;
	Options.IsScoreShuffle = shuffle ? 1u : 0u;
	ThemeScore = theme_score;
	Theme.Score = (ThemeType)ThemeScore;
	MainLoopResult = main_loop_result;
}

extern "C" void CNC_Sounddlg_Push_Input(int key)
{
	InputQueue[InputTail++ % 16] = key;
}
