// The behaviour the options dialog's closure carries -- recorders, not a screen.
//
// `TIBERIANDAWN/GOPTIONS.CPP` is the dialog's arithmetic: the button table
// filtering, the gadget list it builds, the redraw pass (including the
// version line and its own `Draw_Caption` filigree), and the input switch.
// Everything it calls that is not that arithmetic lives here as a recorder
// (C++ side) or in `rust/cnc_goptions_td` (Rust side), so the differential
// harness can compare both without a display: the window layer, the scripted
// input source, the game/scenario inputs, the sub-dialogs, the palette
// memset/set calls and the shape/line display calls. `memset` reaches the
// module through the `CNC_GOptions_Memset` macro `tools/prepare_goptions_td.py`
// plants in `goptions.cpp`, so both sides record it the same way.
//
// The record layout is repeated verbatim in `cpp/harness/goptions_td_diff.cpp`
// and `rust/cnc_goptions_td/src/lib.rs`.
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#include "goptions.h"

static CNC_GOptions_Record Record;

static int InputQueue[32];
static int InputHead;
static int InputTail;
static int MainLoopResult;
static int LoadResult;
static int RestateResult;
static int SurrenderResult;
static int MessageBoxResult;
static int ConfirmationResult;
static int FileAvailableResult;
static int VersionNumberResult;
static int SeenW = 320;
static int SeenH = 200;
static unsigned char TheBlackPalette[768];
static char TheOptionsShape[16];
static char TextBuffers[16][64];
static int TextBufferNext;

GraphicViewPortClass SeenBuff;
GraphicViewPortClass HiddenPage;
static GraphicViewPortClass ThePage;
GraphicViewPortClass *LogicPage = &ThePage;
MapClass Map;
ThemeClass Theme;
EventListClass OutList;
bool BreakoutAllowed;
bool PlayerRestarts;
int GameToPlay;
AllSurfacesClass AllSurfaces;
int WindowList[16][8];
char *ScenarioName;
char BriefMovie[64];
char ActionMovie[64];
char VersionText[16];
unsigned char *BlackPalette = TheBlackPalette;

int FontHeight = 8;
int FontYSpacing = 2;

int GraphicViewPortClass::Get_Width(void) { return SeenW; }
int GraphicViewPortClass::Get_Height(void) { return SeenH; }

void GraphicViewPortClass::Clear(void)
{
	if (this == &HiddenPage) {
		Record.HiddenClearCalls++;
	}
}

void GraphicViewPortClass::Draw_Line(int x0, int y0, int x1, int y1, int color)
{
	Record.DrawLineCalls++;
	Record.DrawLineX0 = x0;
	Record.DrawLineY0 = y0;
	Record.DrawLineX1 = x1;
	Record.DrawLineY1 = y1;
	Record.DrawLineColor = color;
}

void Keyboard::Clear(void)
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

void ThemeClass::Queue_Song(int song)
{
	Record.ThemeSongCalls++;
	Record.ThemeSongLast = song;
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

int CCMessageBox::Process(int text, int b1, int b2, int b3)
{
	CNC_Record_MessageBox(text, b1, b2, b3);
	return MessageBoxResult;
}

int ConfirmationClass::Process(int text)
{
	CNC_Record_Confirmation(text);
	return ConfirmationResult;
}

void TabClass::Hilite_Tab(int tab)
{
	CNC_Record_HiliteTab(tab);
}

void const *MixFileClass::Retrieve(char const * filename)
{
	CNC_Record_MixRetrieve(
		filename && strcmp(filename, "OPTIONS.SHP") == 0 ? 1 : 0);
	return TheOptionsShape;
}

CCFileClass::CCFileClass(char * name)
{
	CNC_Name = name;
}

int CCFileClass::Is_Available(void)
{
	int is_brief_vqa = 0;
	if (CNC_Name) {
		size_t n = strlen(BriefMovie);
		is_brief_vqa = (strncmp(CNC_Name, BriefMovie, n) == 0 &&
			strcmp(CNC_Name + n, ".VQA") == 0) ? 1 : 0;
	}
	CNC_Record_FileAvailable(is_brief_vqa, FileAvailableResult);
	return FileAvailableResult;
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

void Window_Box(int window, BoxStyleEnum style)
{
	CNC_Record_WindowBox(window, (int)style);
}

void Hide_Mouse(void) { CNC_Record_HideMouse(); }
void Show_Mouse(void) { CNC_Record_ShowMouse(); }

void Fancy_Text_Print(int text, int x, int y, int fore,
	unsigned back, int flag)
{
	CNC_Record_Fancy(text, x, y, fore, (int)back, flag);
}

int Fancy_Text_Print(const char * fmt, int x, int y, int fore,
	unsigned back, int flag, ...)
{
	(void)fmt;
	va_list ap;
	va_start(ap, flag);
	char * scen = va_arg(ap, char *);
	(void)va_arg(ap, int);
	char * vtext = va_arg(ap, char *);
	va_end(ap);
	CNC_Record_FancyVersion(x, y, fore, (int)back, flag,
		scen == ScenarioName ? 1 : 0, VersionNumberResult,
		vtext == VersionText ? 1 : 0);
	return 0;
}

void CC_Draw_Shape(void const * shape, int frame, int x, int y,
	int window, int flags)
{
	CNC_Record_Shape(frame, x, y, window, flags,
		shape == (void const *)TheOptionsShape ? 1 : 0);
}

void Call_Back(void) { CNC_Record_CallBack(); }

int Main_Loop(void) { return CNC_Record_MainLoop(); }

int Restate_Mission(char * scen_name, int text1, int text2)
{
	CNC_Record_Restate(scen_name == ScenarioName ? 1 : 0, text1, text2);
	return RestateResult;
}

void Play_Movie(char * movie)
{
	int which = (movie == BriefMovie) ? 0 : (movie == ActionMovie) ? 1 : 2;
	CNC_Record_PlayMovie(which);
}

int Surrender_Dialog(void)
{
	CNC_Record_Surrender();
	return SurrenderResult;
}

void Queue_Exit(void) { CNC_Record_QueueExit(); }

void Set_Palette(unsigned char * pal)
{
	(void)pal;
	CNC_Record_SetPalette();
}

int Version_Number(void)
{
	return VersionNumberResult;
}

int sprintf(char * buffer, const char * fmt, ...)
{
	(void)fmt;
	va_list ap;
	va_start(ap, fmt);
	char * arg = va_arg(ap, char *);
	va_end(ap);
	CNC_Record_Sprintf(arg == BriefMovie ? 1 : 0);
	if (arg) {
		strcpy(buffer, arg);
		strcat(buffer, ".VQA");
		return (int)strlen(buffer);
	}
	buffer[0] = 0;
	return 0;
}

void *CNC_GOptions_Memset(void * dest, int value, size_t n)
{
	CNC_Record_Memset(value, (int)n);
	return memset(dest, value, n);
}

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

void CNC_Record_Fancy(int text, int x, int y, int fore, int back, int flag)
{
	if (Record.FancyCalls == 0) {
		Record.FancyText = text;
		Record.FancyX = x;
		Record.FancyY = y;
		Record.FancyFore = fore;
		Record.FancyBack = back;
		Record.FancyFlag = flag;
	}
	Record.FancyCalls++;
}

void CNC_Record_FancyVersion(int x, int y, int fore, int back, int flag,
	int scen_is_set, int version_number, int text_is_set)
{
	if (Record.FancyVersionCalls == 0) {
		Record.FancyVersionX = x;
		Record.FancyVersionY = y;
		Record.FancyVersionFore = fore;
		Record.FancyVersionBack = back;
		Record.FancyVersionFlag = flag;
		Record.FancyVersionScenIsSet = scen_is_set;
		Record.FancyVersionNumber = version_number;
		Record.FancyVersionTextIsSet = text_is_set;
	}
	Record.FancyVersionCalls++;
}

void CNC_Record_HiddenClear(void) { Record.HiddenClearCalls++; }

void CNC_Record_MapRedraw(int forced)
{
	Record.MapRedrawCalls++;
	Record.MapRedrawLast = forced;
}
void CNC_Record_MapRender(void) { Record.MapRenderCalls++; }

void CNC_Record_WindowBox(int window, int style)
{
	if (Record.WindowBoxCalls == 0) {
		Record.WindowBoxWindow = window;
		Record.WindowBoxStyle = style;
	}
	Record.WindowBoxCalls++;
}

void CNC_Record_Shape(int frame, int x, int y, int window, int flags,
	int shape_is_options)
{
	if (Record.ShapeCalls < 4) {
		CNC_GOptions_ShapeCall * s = &Record.Shapes[Record.ShapeCalls];
		s->frame = frame;
		s->x = x;
		s->y = y;
		s->window = window;
		s->flags = flags;
		s->shape_is_options = shape_is_options;
	}
	Record.ShapeCalls++;
}

void CNC_Record_DrawLine(int x0, int y0, int x1, int y1, int color)
{
	Record.DrawLineCalls++;
	Record.DrawLineX0 = x0;
	Record.DrawLineY0 = y0;
	Record.DrawLineX1 = x1;
	Record.DrawLineY1 = y1;
	Record.DrawLineColor = color;
}

void CNC_Record_MixRetrieve(int is_options)
{
	Record.MixRetrieveCalls++;
	Record.MixLastIsOptions = is_options;
}

void CNC_Record_HideMouse(void) { Record.HideMouseCalls++; }
void CNC_Record_ShowMouse(void) { Record.ShowMouseCalls++; }

void CNC_Record_HiliteTab(int id)
{
	Record.HiliteTabCalls++;
	Record.HiliteTabID = id;
}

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

void CNC_Record_Sprintf(int arg_is_brief)
{
	Record.SprintfCalls++;
	Record.SprintfArgIsBrief = arg_is_brief;
}

void CNC_Record_FileAvailable(int is_brief_vqa, int result)
{
	Record.FileAvailableCalls++;
	Record.FileCheckIsBriefVQA = is_brief_vqa;
	Record.FileAvailableResult = result;
}

void CNC_Record_PlayMovie(int which)
{
	if (Record.PlayMovieCalls < 4) {
		Record.PlayMovieWhich[Record.PlayMovieCalls] = which;
	}
	Record.PlayMovieCalls++;
}

void CNC_Record_Memset(int value, int n)
{
	if (Record.MemsetCalls < 4) {
		Record.MemsetVals[Record.MemsetCalls] = value;
		Record.MemsetNs[Record.MemsetCalls] = n;
	}
	Record.MemsetCalls++;
}

void CNC_Record_SetPalette(void) { Record.SetPaletteCalls++; }

void CNC_Record_ThemeSong(int song)
{
	Record.ThemeSongCalls++;
	Record.ThemeSongLast = song;
}

void CNC_Record_Surrender(void) { Record.SurrenderCalls++; }

void CNC_Record_MessageBox(int a0, int a1, int a2, int a3)
{
	Record.MessageBoxCalls++;
	Record.MBArgs0 = a0;
	Record.MBArgs1 = a1;
	Record.MBArgs2 = a2;
	Record.MBArgs3 = a3;
}

void CNC_Record_Confirmation(int arg)
{
	Record.ConfirmationCalls++;
	Record.ConfirmationArg = arg;
}

void CNC_Record_QueueExit(void) { Record.QueueExitCalls++; }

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
extern "C" void CNC_GOptions_Confirmation_Set(int result) { ConfirmationResult = result; }
extern "C" void CNC_GOptions_FileAvailable_Set(int result) { FileAvailableResult = result; }
extern "C" void CNC_GOptions_VersionNumber_Set(int result) { VersionNumberResult = result; }
extern "C" void CNC_GOptions_Game_Set(int type) { GameToPlay = type; }
extern "C" void CNC_GOptions_Players_Set(int count) { (void)count; }

extern "C" void CNC_GOptions_Scen_Set(const char * scenario, const char * brief,
	const char * action, const char * version_text)
{
	ScenarioName = (char *)scenario;
	if (brief) {
		strncpy(BriefMovie, brief, sizeof(BriefMovie) - 1);
	}
	if (action) {
		strncpy(ActionMovie, action, sizeof(ActionMovie) - 1);
	}
	if (version_text) {
		strncpy(VersionText, version_text, sizeof(VersionText) - 1);
	}
}

extern "C" void CNC_GOptions_Seen_Set(int width, int height)
{
	SeenW = width;
	SeenH = height;
}

extern "C" void CNC_GOptions_Window_Set(int window, int x, int y, int w, int h)
{
	if (window >= 0 && window < 16) {
		WindowList[window][WINDOWX] = x;
		WindowList[window][WINDOWY] = y;
		WindowList[window][WINDOWWIDTH] = w;
		WindowList[window][WINDOWHEIGHT] = h;
	}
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
