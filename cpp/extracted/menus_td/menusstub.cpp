// The behaviour `Main_Menu`'s closure carries -- recorders, not a screen.
//
// `TIBERIANDAWN/MENUS.CPP`'s live definition is the main-menu dialog's
// arithmetic: eight text buttons, their tail links, the current-button
// turn-on/turn-off bookkeeping, the title/dialog paint (twice after a DirectDraw
// restore) and the input switch. Everything it calls that is not that
// arithmetic is recorded here (C++ side) or in `rust/cnc_menus_td` (Rust side).
//
// The record layout is repeated verbatim in `cpp/harness/menus_td_diff.cpp` and
// `rust/cnc_menus_td/src/lib.rs`.
#include "menus.h"

#include <string.h>

struct CNC_Menus_Fancy {
	int kind;       // 0 = text id, 1 = format string
	int id;
	char text[32];
	int version;
	int x;
	int y;
	int fore;
	int back;
	int flags;
};

struct CNC_Menus_AddTail {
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

struct CNC_Menus_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_Menus_Record {
	int LogicPageSets;
	int LastLogicPage;
	int KeyboardClears;

	int TitleCalls;
	char TitleName[32];
	int BlitCalls;

	int BoxCalls;
	int Box[4];

	int CaptionCalls;
	int Caption[4];

	int FancyCalls;
	CNC_Menus_Fancy Fancy[8];

	int HideMouse;
	int ShowMouse;
	int CallBacks;

	int DdeQueries;
	int DdeResult;

	int MapRedraws;
	int MapForced;

	int MouseStateQueries;

	int TurnCalls;
	int TurnID[16];
	int TurnOn[16];

	int FlagRedrawCalls;
	int FlagRedrawID[32];

	int AddTailCalls;
	CNC_Menus_AddTail AddTail[8];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Menus_Visit Visit[16];

	int InputCalls;
	int InputKeys[8];
};

static CNC_Menus_Record Record;
static int InputQueue[16];
static int InputHead;
static int InputTail;

static int ConfigExpansions;
static int ConfigDdeStart;
static int ConfigMouseState;
static int ConfigRunningAsDLL;
static int ConfigScreenWidth = 320;
static int ConfigVersion;
static char const * ConfigVersionText = "V";

// The display, the hidden page and the surface monitor.
GraphicViewPortClass SeenBuff = {320, 200};
GraphicViewPortClass HidPage = {320, 200};
SurfaceMonitorClass AllSurfaces;
int Palette;
int RunningAsDLL;
int ScreenWidth = 320;
char const * VersionText = "V";
DDEServerClass DDEServer;
MapClass Map;

int FontHeight = 8;
int FontYSpacing = 2;
int FontXSpacing = 1;

int Expansion_Present(void)
{
	return(ConfigExpansions);
}

int DDEServerClass::Get_MPlayer_Game_Info(void)
{
	Record.DdeQueries++;
	Record.DdeResult = ConfigDdeStart;
	return(ConfigDdeStart);
}

void MapClass::Flag_To_Redraw(bool forced)
{
	Record.MapRedraws++;
	Record.MapForced = forced ? 1 : 0;
}

void KeyboardClass::Clear(void)
{
	Record.KeyboardClears++;
}

int Get_Mouse_State(void)
{
	Record.MouseStateQueries++;
	return(ConfigMouseState);
}

void Set_Logic_Page(GraphicViewPortClass & page)
{
	Record.LogicPageSets++;
	Record.LastLogicPage = (&page == &HidPage) ? 0 : 1;
}

void Hide_Mouse(void)
{
	Record.HideMouse++;
}

void Show_Mouse(void)
{
	Record.ShowMouse++;
	if (ConfigMouseState > 0) {
		ConfigMouseState--;
	}
}

void Fancy_Text_Print(int text, int x, int y, unsigned fore, unsigned back,
	int flag)
{
	if (Record.FancyCalls < 8) {
		CNC_Menus_Fancy * entry = &Record.Fancy[Record.FancyCalls];
		entry->kind = 0;
		entry->id = text;
		entry->text[0] = '\0';
		entry->version = 0;
		entry->x = x;
		entry->y = y;
		entry->fore = (int)fore;
		entry->back = (int)back;
		entry->flags = flag;
	}
	Record.FancyCalls++;
}

void Fancy_Text_Print(char const * format, int x, int y, unsigned fore,
	unsigned back, int flag, int version, char const * text)
{
	if (Record.FancyCalls < 8) {
		CNC_Menus_Fancy * entry = &Record.Fancy[Record.FancyCalls];
		entry->kind = 1;
		entry->id = 0;
		strncpy(entry->text, format ? format : "", sizeof(entry->text)-1);
		entry->text[sizeof(entry->text)-1] = '\0';
		entry->version = version;
		entry->x = x;
		entry->y = y;
		entry->fore = (int)fore;
		entry->back = (int)back;
		entry->flags = flag;
	}
	Record.FancyCalls++;
}

void Load_Title_Screen(char const * name, GraphicViewPortClass * page,
	int & palette)
{
	Record.TitleCalls++;
	strncpy(Record.TitleName, name ? name : "", sizeof(Record.TitleName)-1);
	Record.TitleName[sizeof(Record.TitleName)-1] = '\0';
	(void)page;
	(void)palette;
}

void Blit_Hid_Page_To_Seen_Buff(void)
{
	Record.BlitCalls++;
}

void Dialog_Box(int x, int y, int w, int h)
{
	if (Record.BoxCalls == 0) {
		Record.Box[0] = x;
		Record.Box[1] = y;
		Record.Box[2] = w;
		Record.Box[3] = h;
	}
	Record.BoxCalls++;
}

void Draw_Caption(int id, int x, int y, int w)
{
	if (Record.CaptionCalls == 0) {
		Record.Caption[0] = id;
		Record.Caption[1] = x;
		Record.Caption[2] = y;
		Record.Caption[3] = w;
	}
	Record.CaptionCalls++;
}

void Call_Back(void)
{
	Record.CallBacks++;
}

int Version_Number(void)
{
	return(ConfigVersion);
}

char const * Text_String(int text)
{
	switch (text) {
		case TXT_START_NEW_GAME:
			return("Start New Game");
		case TXT_INTRO:
			return("Intro");
		case TXT_LOAD_MISSION:
			return("Load Mission");
		case TXT_EXIT_GAME:
			return("Exit Game");
		case TXT_MULTIPLAYER_GAME:
			return("Multiplayer Game");
		case TXT_NEW_MISSIONS:
			return("New Missions");
		case TXT_INTERNET:
			return("Internet Game");
		case TXT_BONUS_MISSIONS:
			return("Bonus Missions");
		default:
			return("#");
	}
}

int String_Pixel_Width(char const * text)
{
	return(text ? (int)(6 * strlen(text)) : 0);
}

int Char_Pixel_Width(char)
{
	return(6);
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	if (Record.AddTailCalls < 8) {
		CNC_Menus_AddTail * entry = &Record.AddTail[Record.AddTailCalls];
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
		CNC_Menus_Visit * entry = &Record.Visit[Record.VisitCalls];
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

void CNC_Record_Turn(int id, int on)
{
	if (Record.TurnCalls < 16) {
		Record.TurnID[Record.TurnCalls] = id;
		Record.TurnOn[Record.TurnCalls] = on;
	}
	Record.TurnCalls++;
}

void CNC_Record_FlagRedraw(int id)
{
	if (Record.FlagRedrawCalls < 32) {
		Record.FlagRedrawID[Record.FlagRedrawCalls] = id;
	}
	Record.FlagRedrawCalls++;
}

void CNC_Record_Input(int key)
{
	if (Record.InputCalls < 8) {
		Record.InputKeys[Record.InputCalls] = key;
	}
	Record.InputCalls++;
}

void CNC_Record_LogicPage(int page)
{
	(void)page;
}

void CNC_Record_KeyboardClear(void)
{
}

void CNC_Record_Title(char const * name)
{
	(void)name;
}

void CNC_Record_Blit(void)
{
}

void CNC_Record_Box(int x, int y, int w, int h)
{
	(void)x; (void)y; (void)w; (void)h;
}

void CNC_Record_Caption(int id, int x, int y, int w)
{
	(void)id; (void)x; (void)y; (void)w;
}

void CNC_Record_Fancy(int kind, int id, char const * text, int x, int y,
	int fore, int back, int flags, int version)
{
	(void)kind; (void)id; (void)text; (void)x; (void)y; (void)fore; (void)back;
	(void)flags; (void)version;
}

void CNC_Record_HideMouse(void)
{
}

void CNC_Record_ShowMouse(void)
{
}

void CNC_Record_CallBack(void)
{
}

void CNC_Record_Dde(void)
{
}

void CNC_Record_MapRedraw(int forced)
{
	(void)forced;
}

void CNC_Record_MouseState(void)
{
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead == InputTail) {
		return(0);
	}
	KeyNumType key = InputQueue[InputHead++ % 16];

	// The sentinel simulates a DirectDraw restore between two passes; the loop
	// sees the flag, clears it and redraws. `Main_Menu` never sees it.
	if (key == CNC_RESTORE_SURFACES_KEY) {
		AllSurfaces.SurfacesRestored = TRUE;
		return(0x1234);
	}
	return(key);
}

extern "C" const CNC_Menus_Record *CNC_Menus_Record_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Menus_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
	AllSurfaces.SurfacesRestored = FALSE;
	ConfigExpansions = 0;
	ConfigDdeStart = 0;
	ConfigMouseState = 0;
	ConfigRunningAsDLL = 0;
	ConfigScreenWidth = 320;
	ConfigVersion = 0;
	ConfigVersionText = "V";
	RunningAsDLL = 0;
	ScreenWidth = 320;
}

extern "C" void CNC_Menus_Push_Input(int key)
{
	InputQueue[InputTail++ % 16] = key;
}

extern "C" void CNC_Menus_Configure(int expansions, int dde, int mouse_state,
	int running_as_dll, int screen_width, int version, char const * version_text)
{
	ConfigExpansions = expansions;
	ConfigDdeStart = dde;
	ConfigMouseState = mouse_state;
	ConfigRunningAsDLL = running_as_dll;
	RunningAsDLL = running_as_dll;
	ConfigScreenWidth = screen_width;
	ScreenWidth = screen_width;
	ConfigVersion = version;
	ConfigVersionText = version_text;
	VersionText = version_text;
}
