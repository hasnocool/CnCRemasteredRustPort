// The behaviour the options dialog's closure carries -- recorders, not a screen.
//
// `GOPTIONS.CPP` is the dialog's arithmetic: the button table filtering, the
// gadget list it builds, the redraw pass, and the input switch. Everything it
// calls that is not that arithmetic lives here as a recorder (C++ side) or in
// `rust/cnc_goptions` (Rust side), so the differential harness can compare
// both without a display: the window layer, the scripted input source, the
// session/scenario inputs, the sub-dialogs and the palette/theme/map calls.
//
// The record layout is repeated verbatim in `cpp/harness/goptions_diff.cpp`
// and `rust/cnc_goptions/src/lib.rs`.
#include "goptions.h"

#include <stdio.h>
#include <string.h>

static CNC_GOptions_Record Record;

static int InputQueue[32];
static int InputHead;
static int InputTail;
static int MainLoopResult;
static int LoadResult;
static int RestateResult;
static int SurrenderResult;
static int MessageBoxResult;
static int SeenW = 320;
static int SeenH = 200;
static int DefeatedById[64];
static HouseClass Houses[64];
static HouseClass FarHouse;
static char TextBuffers[16][64];
static int TextBufferNext;

GraphicViewPortClass SeenBuff;
GraphicViewPortClass HidPage;
MapClass Map;
PaletteClass BlackPalette;
PaletteClass WhitePalette;
PaletteClass GamePalette;
ThemeClass Theme;
SessionClass Session;
ScenarioClass Scen;
AllSurfacesClass AllSurfaces;
EventListClass OutList;
bool BreakoutAllowed;
bool PlayerRestarts;

static KeyboardClass TheKeyboard;
KeyboardClass *Keyboard = &TheKeyboard;

static RemapControlType TheScheme;
RemapControlType *GadgetClass::ColorScheme = &TheScheme;

int FontHeight = 8;
int FontYSpacing = 2;

int GraphicViewPortClass::Get_Width(void) { return SeenW; }
int GraphicViewPortClass::Get_Height(void) { return SeenH; }

void GraphicViewPortClass::Clear(void)
{
	if (this == &HidPage) {
		Record.HidClearCalls++;
	}
}

void KeyboardClass::Clear(void)
{
	Record.KeyboardClearCalls++;
}

void MapClass::Flag_To_Redraw(bool forced)
{
	Record.MapRedrawCalls++;
	Record.MapRedrawLast = forced ? 1 : 0;
}

void MapClass::Render(void)
{
	Record.MapRenderCalls++;
}

void PaletteClass::Adjust(int intensity)
{
	Record.PaletteAdjustCalls++;
	if (Record.PaletteAdjustCalls <= 8) {
		Record.PaletteAdjustArgs[Record.PaletteAdjustCalls - 1] = intensity;
		Record.PaletteAdjustWithPal[Record.PaletteAdjustCalls - 1] = 0;
	}
}

void PaletteClass::Adjust(int intensity, PaletteClass const & pal)
{
	(void)pal;
	Record.PaletteAdjustCalls++;
	if (Record.PaletteAdjustCalls <= 8) {
		Record.PaletteAdjustArgs[Record.PaletteAdjustCalls - 1] = intensity;
		Record.PaletteAdjustWithPal[Record.PaletteAdjustCalls - 1] = 1;
	}
}

void PaletteClass::Set(void)
{
	int which = (this == &BlackPalette) ? 0 : (this == &WhitePalette) ? 1 : 2;
	Record.PaletteSetCalls++;
	if (Record.PaletteSetCalls <= 8) {
		Record.PaletteSetWhich[Record.PaletteSetCalls - 1] = which;
	}
}

void ThemeClass::Queue_Song(int song)
{
	Record.ThemeSongCalls++;
	Record.ThemeSongLast = song;
}

HouseClass *HouseClass::As_Pointer(int id)
{
	if (id < 0 || id >= 64) {
		return &FarHouse;
	}
	Houses[id].IsDefeated = DefeatedById[id];
	return &Houses[id];
}

void EventListClass::Add(EventClass const & ev)
{
	Record.OutListAddCalls++;
	if (Record.OutListAddCalls <= 8) {
		Record.OutListKinds[Record.OutListAddCalls - 1] = ev.Type;
	}
}

int LoadOptionsClass::Process(void)
{
	CNC_Record_LoadProcess(Mode, LoadResult);
	return LoadResult;
}

void GameControlsClass::Process(void)
{
	CNC_Record_GameControls();
}

int WWMessageBox::Process(int text, int b1, int b2, int b3)
{
	CNC_Record_MessageBox(text, b1, b2, b3);
	return MessageBoxResult;
}

void OptionsClass::Save_Settings(void)
{
	CNC_Record_SaveSettings();
}

void TabClass::Hilite_Tab(int tab)
{
	CNC_Record_HiliteTab(tab);
}

void Set_Logic_Page(GraphicViewPortClass & page)
{
	(void)page;
	CNC_Record_SetLogicPage();
}

void Set_Window(int window, int x, int y, int w, int h)
{
	CNC_Record_SetWindow(window, x, y, w, h);
}

void Hide_Mouse(void) { CNC_Record_HideMouse(); }
void Show_Mouse(void) { CNC_Record_ShowMouse(); }

void Dialog_Box(int x, int y, int w, int h)
{
	CNC_Record_DialogBox(x, y, w, h);
}

void Draw_Caption(int id, int x, int y, int w)
{
	CNC_Record_Caption(id, x, y, w);
}

void Fancy_Text_Print(int text, int x, int y, RemapControlType * fore,
	unsigned back, TextPrintType flag)
{
	CNC_Record_Fancy(text, x, y, fore == GadgetClass::ColorScheme ? 1 : 0,
		(int)back, (int)flag);
}

void Call_Back(void) { CNC_Record_CallBack(); }

int Main_Loop(void) { return CNC_Record_MainLoop(); }

int Restate_Mission(char * scen_name, int text1, int text2)
{
	CNC_Record_Restate(scen_name == Scen.ScenarioName ? 1 : 0, text1, text2);
	return RestateResult;
}

void Play_Movie(char * movie)
{
	CNC_Record_PlayMovie(movie == Scen.BriefMovie ? 1 : 0);
}

int Surrender_Dialog(int text)
{
	CNC_Record_Surrender(text);
	return SurrenderResult;
}

void Queue_Exit(void) { CNC_Record_QueueExit(); }

int String_Pixel_Width(char const * text)
{
	return text ? (int)(6 * strlen(text)) : 0;
}

char const * Text_String(int text)
{
	char * buffer = TextBuffers[TextBufferNext];
	TextBufferNext = (TextBufferNext + 1) & 15;
	snprintf(buffer, sizeof(TextBuffers[0]), "txt%d", text);
	return buffer;
}

void CNC_Record_SetLogicPage(void) { Record.SetLogicPageCalls++; }

void CNC_Record_SetWindow(int window, int x, int y, int w, int h)
{
	if (Record.SetWindowCalls == 0) {
		Record.WinID = window;
		Record.WinX = x;
		Record.WinY = y;
		Record.WinW = w;
		Record.WinH = h;
	}
	Record.SetWindowCalls++;
}

void CNC_Record_CallBack(void) { Record.CallBacks++; }

int CNC_Record_MainLoop(void)
{
	Record.MainLoopCalls++;
	Record.MainLoopLast = MainLoopResult;
	return MainLoopResult;
}

void CNC_Record_KeyboardClear(void) { Record.KeyboardClearCalls++; }

void CNC_Record_Fancy(int text, int x, int y, int fore_is_scheme, int back, int flag)
{
	if (Record.FancyCalls == 0) {
		Record.FancyText = text;
		Record.FancyX = x;
		Record.FancyY = y;
		Record.FancyForeIsScheme = fore_is_scheme;
		Record.FancyBack = back;
		Record.FancyFlag = flag;
	}
	Record.FancyCalls++;
}

void CNC_Record_HidClear(void) { Record.HidClearCalls++; }
void CNC_Record_MapRedraw(int forced)
{
	Record.MapRedrawCalls++;
	Record.MapRedrawLast = forced;
}
void CNC_Record_MapRender(void) { Record.MapRenderCalls++; }

void CNC_Record_DialogBox(int x, int y, int w, int h)
{
	if (Record.DialogBoxCalls == 0) {
		Record.DialogX = x;
		Record.DialogY = y;
		Record.DialogW = w;
		Record.DialogH = h;
	}
	Record.DialogBoxCalls++;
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

void CNC_Record_HideMouse(void) { Record.HideMouseCalls++; }
void CNC_Record_ShowMouse(void) { Record.ShowMouseCalls++; }

void CNC_Record_HiliteTab(int id)
{
	Record.HiliteTabCalls++;
	Record.HiliteTabID = id;
}

void CNC_Record_SurfacesSeen(void) { Record.SurfacesRestoredSeen++; }

void CNC_Record_Button(int id, int text, int style, int x, int y, int w, int h)
{
	if (Record.ButtonCreations < 8) {
		CNC_GOptions_Button * b = &Record.Buttons[Record.ButtonCreations];
		b->id = id;
		b->text = text;
		b->style = style;
		b->x = x;
		b->y = y;
		b->w = w;
		b->h = h;
	}
	Record.ButtonCreations++;
}

void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h)
{
	if (Record.AddTailCalls < 16) {
		CNC_GOptions_AddTail * r = &Record.AddTail[Record.AddTailCalls];
		r->this_kind = this_kind;
		r->this_id = this_id;
		r->this_x = this_x;
		r->this_y = this_y;
		r->this_w = this_w;
		r->this_h = this_h;
		r->list_kind = list_kind;
		r->list_id = list_id;
		r->list_x = list_x;
		r->list_y = list_y;
		r->list_w = list_w;
		r->list_h = list_h;
	}
	Record.AddTailCalls++;
}

void CNC_Record_DrawAll(int forced)
{
	if (Record.DrawAllCalls < 8) {
		Record.DrawAllForced[Record.DrawAllCalls] = forced;
	}
	Record.DrawAllCalls++;
}

void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint)
{
	if (Record.VisitCalls < 32) {
		CNC_GOptions_Visit * v = &Record.Visits[Record.VisitCalls];
		v->kind = kind;
		v->id = id;
		v->x = x;
		v->y = y;
		v->w = w;
		v->h = h;
		v->redrew = redrew;
		v->repaint = repaint;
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

void CNC_Record_TurnOn(int id)
{
	if (Record.TurnOnCalls < 16) {
		Record.TurnOnIDs[Record.TurnOnCalls] = id;
	}
	Record.TurnOnCalls++;
}

void CNC_Record_TurnOff(int id)
{
	if (Record.TurnOffCalls < 16) {
		Record.TurnOffIDs[Record.TurnOffCalls] = id;
	}
	Record.TurnOffCalls++;
}

void CNC_Record_DeleteList(int * kinds, int * ids, int count)
{
	Record.DeleteListCalls++;
	Record.DeleteListCount = count;
	for (int i = 0; i < count && i < 16; i++) {
		Record.DeleteListKinds[i] = kinds[i];
		Record.DeleteListIDs[i] = ids[i];
	}
}

void CNC_Record_LoadProcess(int mode, int result)
{
	if (Record.LoadProcessCalls < 8) {
		Record.LoadModes[Record.LoadProcessCalls] = mode;
		Record.LoadResults[Record.LoadProcessCalls] = result;
	}
	Record.LoadProcessCalls++;
}

void CNC_Record_GameControls(void) { Record.GameControlsCalls++; }

void CNC_Record_Restate(int scen_is_set, int text1, int text2)
{
	Record.RestateCalls++;
	Record.RestateScenIsSet = scen_is_set;
	Record.RestateText1 = text1;
	Record.RestateText2 = text2;
}

void CNC_Record_PlayMovie(int arg_is_brief)
{
	Record.PlayMovieCalls++;
	Record.PlayMovieArgIsBrief = arg_is_brief;
}

void CNC_Record_PaletteAdjust(int arg, int with_pal)
{
	Record.PaletteAdjustCalls++;
	if (Record.PaletteAdjustCalls <= 8) {
		Record.PaletteAdjustArgs[Record.PaletteAdjustCalls - 1] = arg;
		Record.PaletteAdjustWithPal[Record.PaletteAdjustCalls - 1] = with_pal;
	}
}

void CNC_Record_PaletteSet(int which)
{
	Record.PaletteSetCalls++;
	if (Record.PaletteSetCalls <= 8) {
		Record.PaletteSetWhich[Record.PaletteSetCalls - 1] = which;
	}
}

void CNC_Record_ThemeSong(int song)
{
	Record.ThemeSongCalls++;
	Record.ThemeSongLast = song;
}

void CNC_Record_Surrender(int arg)
{
	Record.SurrenderCalls++;
	if (Record.SurrenderCalls <= 8) {
		Record.SurrenderArgs[Record.SurrenderCalls - 1] = arg;
	}
}

void CNC_Record_MessageBox(int a0, int a1, int a2, int a3)
{
	Record.MessageBoxCalls++;
	Record.MBArgs0 = a0;
	Record.MBArgs1 = a1;
	Record.MBArgs2 = a2;
	Record.MBArgs3 = a3;
}

void CNC_Record_QueueExit(void) { Record.QueueExitCalls++; }
void CNC_Record_SaveSettings(void) { Record.SaveSettingsCalls++; }

void CNC_Record_OutListAdd(int kind)
{
	Record.OutListAddCalls++;
	if (Record.OutListAddCalls <= 8) {
		Record.OutListKinds[Record.OutListAddCalls - 1] = kind;
	}
}

KeyNumType CNC_Next_Input(void)
{
	if (InputHead < InputTail) {
		return InputQueue[InputHead++];
	}
	return KN_ESC;
}

extern "C" void CNC_GOptions_Input_Push(int key)
{
	if (InputTail < 32) {
		InputQueue[InputTail++] = key;
	}
}

extern "C" void CNC_GOptions_MainLoop_Set(int result) { MainLoopResult = result; }
extern "C" void CNC_GOptions_LoadResult_Set(int result) { LoadResult = result; }
extern "C" void CNC_GOptions_Restate_Set(int result) { RestateResult = result; }
extern "C" void CNC_GOptions_Surrender_Set(int result) { SurrenderResult = result; }
extern "C" void CNC_GOptions_MessageBox_Set(int result) { MessageBoxResult = result; }
extern "C" void CNC_GOptions_Session_Set(int type) { Session.Type = type; }

extern "C" void CNC_GOptions_Players_Set(int count)
{
	Session.Players.N = count;
}

extern "C" void CNC_GOptions_Player_Set(int index, int id, int defeated)
{
	if (index >= 0 && index < 8) {
		Session.Players.Items[index].Player.ID = id;
	}
	if (id >= 0 && id < 64) {
		DefeatedById[id] = defeated;
	}
}

extern "C" void CNC_GOptions_Scen_Set(const char * scenario, const char * brief)
{
	Scen.ScenarioName = (char *)scenario;
	Scen.BriefMovie = (char *)brief;
}

extern "C" void CNC_GOptions_Seen_Set(int width, int height)
{
	SeenW = width;
	SeenH = height;
}

extern "C" void CNC_GOptions_Surfaces_Set(int restored)
{
	AllSurfaces.SurfacesRestored = restored != 0;
}

extern "C" void CNC_GOptions_Flags_Set(int breakout, int restarts)
{
	BreakoutAllowed = breakout != 0;
	PlayerRestarts = restarts != 0;
}

extern "C" int CNC_GOptions_Breakout_Get(void) { return BreakoutAllowed ? 1 : 0; }
extern "C" int CNC_GOptions_Restarts_Get(void) { return PlayerRestarts ? 1 : 0; }

extern "C" const CNC_GOptions_Record *CNC_GOptions_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_GOptions_Record_Reset(void)
{
	memset(&Record, 0, sizeof(Record));
	InputHead = 0;
	InputTail = 0;
}
