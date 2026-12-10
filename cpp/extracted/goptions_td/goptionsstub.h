// The closure `TIBERIANDAWN/GOPTIONS.CPP` needs from the object model.
//
// `TIBERIANDAWN/GOPTIONS.CPP` includes `function.h`, the umbrella that pulls
// in the whole object model, plus the dialog headers. Measured with
// `tools/measure_units.py --defines shipped`: the unit is 341 own live lines
// (`Process`, `Adjust_Variables_For_Resolution` and the module's own
// `Draw_Caption`); the `*Class` set reaching it is `GameOptionsClass` (the
// module), `OptionsClass` (its base -- the Tiberian Dawn `Process` comments
// out the `Save_Settings` call, so only the constructor is reached),
// `TextButtonClass`, `GadgetClass`, `ControlClass`, `LoadOptionsClass`,
// `GameControlsClass`, `TabClass`, `EventClass`, `CCFileClass`,
// `MixFileClass`, `ConfirmationClass` and `CCMessageBox`. Everything else
// the live lines touch is the gadget list and the window layer around it,
// supplied here de-virtualised the way `descdlgstub.h` does for the sibling
// description dialog:
//
//   * `LinkClass` is flattened into `GadgetClass` (`Add_Tail` is
//     `LINK.CPP:338-355`; `Draw_All` is `GADGET.CPP:448-458`; `Delete_List`
//     is `GADGET.CPP:345-373`, recorded here and on the Rust side recorded
//     without the free -- the translation leaks its `new` allocations).
//   * `ControlClass` is `CONTROL.CPP:71-75`; `ToggleClass` is
//     `TOGGLE.CPP:62-67` with `Turn_On`/`Turn_Off`; `TextButtonClass`'s
//     int-text constructor is `TEXTBTN.CPP:140-158` with `Set_Text`, as in
//     `descdlgstub.h`. The font measurements are fixed shims (6 px per
//     character, font 8+2), so button widths are deterministic.
//   * `OptionsClass` is narrowed to the empty constructor this unit reaches.
//   * The session/scenario inputs are scripted globals in
//     `goptionsstub.cpp` (and the crate): `GameToPlay`, `SeenBuff`/
//     `HiddenPage`, `Map`, `Theme`, `OutList`, `AllSurfaces`, `WindowList`,
//     `ScenarioName`, `BriefMovie`, `ActionMovie`, `VersionText` and the
//     `BlackPalette` byte buffer. The sub-dialogs are scripted recorders:
//     `LoadOptionsClass::Process`, `GameControlsClass::Process`,
//     `CCMessageBox::Process`, `ConfirmationClass::Process`,
//     `Surrender_Dialog`, `Restate_Mission`, `Play_Movie`, `Queue_Exit`,
//     `Call_Back`, `Main_Loop`, `Version_Number`, `Set_Palette`.
//   * `Draw_Caption`'s display closure (`CC_Draw_Shape`,
//     `MixFileClass::Retrieve`, `LogicPage->Draw_Line`) is recorded the same
//     way; the caption's own filigree switch is the module's arithmetic.
//
// `CNC_Kind`/`CNC_ID` are observability fields, not shipped state.
//
// Shipped values pinned here (asserted by `tools/prepare_goptions_td.py` and
// the harness): `BUTTON_LOAD` 1 .. `BUTTON_RESTATE` 7, `BUTTON_COUNT` 8
// (`GOPTIONS.H:38-49`); `GAME_NORMAL` 0, `GAME_INTERNET` 4 (`SESSION.H:116-121`);
// `WINDOW_MAIN` 0, `WINDOW_EDITOR` 5 (`DEFINES.H:2056-2064`); `WINDOWX` 0,
// `WINDOWY` 1, `WINDOWWIDTH` 2, `WINDOWHEIGHT` 3 (`WW_WIN.H:60-64`);
// `BOXSTYLE_GREEN_BORDER` 11 (`DEFINES.H:1759-1771`); `OPTION_NONE` -1,
// `OPTION_DIALOG` 0, `OPTION_CONTROLS` 2, `OPTION_DELETE` 4, `OPTION_SERIAL`
// 6, `OPTION_PHONE` 8, `OPTION_VISUAL` 10, `OPTION_NETWORK` 12,
// `OPTION_JOIN_NETWORK` 14, `OPTION_SOUND` 16 (`DEFINES.H:2831-2840`);
// `SHAPE_CENTER` 0x20 (`SHAPE.H:72`); `CC_GREEN` = `GREEN` 3, `DKGREY` =
// `GREY` 13 (`DEFINES.H:2810`, `COMPAT.H:141`, `WWSTD.H:206-218`);
// `TPF_6POINT` 0x0002, `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010,
// `TPF_CENTER` 0x0100, `TPF_RIGHT` 0x0200, `TPF_USE_GRAD_PAL` 0x4000
// (`DEFINES.H:1896-1914`); `KN_ESC` 0x101B, `KN_RETURN` 0x100D, `KN_UP`
// 0x1026, `KN_DOWN` 0x1028, `KN_BUTTON` 0x8000 (`KEYBOARD.H` KA values with
// `WWKEY_VK_BIT` 0x1000); `LEFTPRESS` 1, `RIGHTPRESS` 0x10 (`GADGET.H`);
// `TXT_LOAD_MISSION` 53, `TXT_SAVE_MISSION` 54, `TXT_DELETE_MISSION` 55,
// `TXT_GAME_CONTROLS` 59, `TXT_RESUME_MISSION` 61, `TXT_QUIT_MISSION` 63,
// `TXT_OPTIONS` 65, `TXT_CONFIRM_EXIT` 216, `TXT_CANCEL` 27, `TXT_RESTATE_MISSION`
// 636, `TXT_VIDEO` 642, `TXT_RESIGN` 677, `TXT_ABORT` 704, `TXT_RESTART` 705,
// `TXT_NONE` 0, and the `Draw_Caption` case texts (`CONQUER.H`);
// `THEME_PICK_ANOTHER` -2 (`DEFINES.H:350`); `EventClass::DESTRUCT` 5
// (`EVENT.H:58`); `LoadOptionsClass::LOAD` 1, `SAVE` 2, `WWDELETE` 3
// (`LOADDLG.H:52-58`); `TBLACK` 0.
#ifndef GOPTIONSSTUB_H
#define GOPTIONSSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef NULL
#define NULL 0
#endif

typedef int KeyNumType;
typedef unsigned short TextPrintType;

#define KN_NONE    0
#define KN_ESC     0x101B
#define KN_RETURN  0x100D
#define KN_UP      0x1026
#define KN_DOWN    0x1028
#define KN_BUTTON  0x8000

#define TPF_6POINT       0x0002
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_CENTER       0x0100
#define TPF_RIGHT        0x0200
#define TPF_USE_GRAD_PAL 0x4000

#define TXT_NONE                 0
#define TXT_CANCEL               27
#define TXT_LOAD_MISSION         53
#define TXT_SAVE_MISSION         54
#define TXT_DELETE_MISSION       55
#define TXT_GAME_CONTROLS        59
#define TXT_SOUND_CONTROLS       60
#define TXT_RESUME_MISSION       61
#define TXT_VISUAL_CONTROLS      62
#define TXT_QUIT_MISSION         63
#define TXT_OPTIONS              65
#define TXT_CONFIRM_EXIT         216
#define TXT_SELECT_MPLAYER_GAME  250
#define TXT_MODEM_SERIAL         251
#define TXT_JOIN_NETWORK_GAME    254
#define TXT_NETGAME_SETUP        279
#define TXT_SELECT_SERIAL_GAME   303
#define TXT_SETTINGS             307
#define TXT_HOST_SERIAL_GAME     315
#define TXT_JOIN_SERIAL_GAME     318
#define TXT_PHONE_LIST           319
#define TXT_PHONE_LISTING        326
#define TXT_RESTATE_MISSION      636
#define TXT_VIDEO                642
#define TXT_RESIGN               677
#define TXT_ABORT                704
#define TXT_RESTART              705

#define WINDOW_MAIN    0
#define WINDOW_EDITOR  5
#define WINDOWX        0
#define WINDOWY        1
#define WINDOWWIDTH    2
#define WINDOWHEIGHT   3

#define TBLACK 0
#define CC_GREEN 3
#define DKGREY 13
#define SHAPE_CENTER 0x0020
#define THEME_PICK_ANOTHER (-2)

enum {
	GAME_NORMAL = 0,
	GAME_MODEM = 1,
	GAME_NULL_MODEM = 2,
	GAME_IPX = 3,
	GAME_INTERNET = 4
};

enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_BLUE_UP = 2,
	BOXSTYLE_DIS_DOWN = 3,
	BOXSTYLE_DIS_RAISED = 4,
	BOXSTYLE_RAISED_ARROW = 5,
	BOXSTYLE_GREEN_DOWN = 6,
	BOXSTYLE_GREEN_RAISED = 7,
	BOXSTYLE_GREEN_DIS_DOWN = 8,
	BOXSTYLE_GREEN_DIS_RAISED = 9,
	BOXSTYLE_GREEN_BOX = 10,
	BOXSTYLE_GREEN_BORDER = 11,
	BOXSTYLE_COUNT = 12
};

/* `DEFINES.H:2831-2840`'s caption filigree selector. */
typedef enum OptionControlType {
	OPTION_NONE = -1,
	OPTION_DIALOG = 0,
	OPTION_CONTROLS = 2,
	OPTION_DELETE = 4,
	OPTION_SERIAL = 6,
	OPTION_PHONE = 8,
	OPTION_VISUAL = 10,
	OPTION_NETWORK = 12,
	OPTION_JOIN_NETWORK = 14,
	OPTION_SOUND = 16
} OptionControlType;

/* `WWSTD.H`'s `MAX` template, body verbatim. */
template<class T> T MAX(T a, T b)
{
	return (b < a) ? b : a;
};

/* The differential record (one definition per TU, identical tokens). */
struct CNC_GOptions_Button {
	int id;
	int text;
	int style;
	int x;
	int y;
	int w;
	int h;
};

struct CNC_GOptions_AddTail {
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

struct CNC_GOptions_Visit {
	int kind;
	int id;
	int x;
	int y;
	int w;
	int h;
	int redrew;
	int repaint;
};

struct CNC_GOptions_ShapeCall {
	int frame;
	int x;
	int y;
	int window;
	int flags;
	int shape_is_options;
};

struct CNC_GOptions_Record {
	int SetLogicPageCalls;
	int SetWindowCalls;
	int WinID;
	int WinX;
	int WinY;
	int WinW;
	int WinH;
	int CallBacks;
	int MainLoopCalls;
	int MainLoopLast;
	int KeyboardClearCalls;
	int FancyCalls;
	int FancyText;
	int FancyX;
	int FancyY;
	int FancyFore;
	int FancyBack;
	int FancyFlag;
	int FancyVersionCalls;
	int FancyVersionX;
	int FancyVersionY;
	int FancyVersionFore;
	int FancyVersionBack;
	int FancyVersionFlag;
	int FancyVersionScenIsSet;
	int FancyVersionNumber;
	int FancyVersionTextIsSet;
	int HiddenClearCalls;
	int MapRedrawCalls;
	int MapRedrawLast;
	int MapRenderCalls;
	int WindowBoxCalls;
	int WindowBoxWindow;
	int WindowBoxStyle;
	int ShapeCalls;
	CNC_GOptions_ShapeCall Shapes[4];
	int DrawLineCalls;
	int DrawLineX0;
	int DrawLineY0;
	int DrawLineX1;
	int DrawLineY1;
	int DrawLineColor;
	int MixRetrieveCalls;
	int MixLastIsOptions;
	int HideMouseCalls;
	int ShowMouseCalls;
	int HiliteTabCalls;
	int HiliteTabID;
	int ButtonCreations;
	CNC_GOptions_Button Buttons[8];
	int AddTailCalls;
	CNC_GOptions_AddTail AddTail[16];
	int DrawAllCalls;
	int DrawAllForced[8];
	int VisitCalls;
	CNC_GOptions_Visit Visits[32];
	int InputCalls;
	int InputKeys[16];
	int TurnOnCalls;
	int TurnOnIDs[16];
	int TurnOffCalls;
	int TurnOffIDs[16];
	int DeleteListCalls;
	int DeleteListCount;
	int DeleteListKinds[16];
	int DeleteListIDs[16];
	int LoadProcessCalls;
	int LoadModes[8];
	int LoadResults[8];
	int GameControlsCalls;
	int RestateCalls;
	int RestateScenIsSet;
	int RestateText1;
	int RestateText2;
	int SprintfCalls;
	int SprintfArgIsBrief;
	int FileAvailableCalls;
	int FileCheckIsBriefVQA;
	int FileAvailableResult;
	int PlayMovieCalls;
	int PlayMovieWhich[4];
	int MemsetCalls;
	int MemsetVals[4];
	int MemsetNs[4];
	int SetPaletteCalls;
	int ThemeSongCalls;
	int ThemeSongLast;
	int SurrenderCalls;
	int MessageBoxCalls;
	int MBArgs0;
	int MBArgs1;
	int MBArgs2;
	int MBArgs3;
	int ConfirmationCalls;
	int ConfirmationArg;
	int QueueExitCalls;
	int OutListAddCalls;
	int OutListKinds[8];
};

extern "C" const CNC_GOptions_Record *CNC_GOptions_Record_Get(void);
extern "C" void CNC_GOptions_Record_Reset(void);
extern "C" void CNC_GOptions_Input_Push(int key);
extern "C" void CNC_GOptions_MainLoop_Set(int result);
extern "C" void CNC_GOptions_LoadResult_Set(int result);
extern "C" void CNC_GOptions_Restate_Set(int result);
extern "C" void CNC_GOptions_Surrender_Set(int result);
extern "C" void CNC_GOptions_MessageBox_Set(int result);
extern "C" void CNC_GOptions_Confirmation_Set(int result);
extern "C" void CNC_GOptions_FileAvailable_Set(int result);
extern "C" void CNC_GOptions_VersionNumber_Set(int result);
extern "C" void CNC_GOptions_Game_Set(int type);
extern "C" void CNC_GOptions_Players_Set(int count);
extern "C" void CNC_GOptions_Scen_Set(const char * scenario, const char * brief,
	const char * action, const char * version_text);
extern "C" void CNC_GOptions_Seen_Set(int width, int height);
extern "C" void CNC_GOptions_Window_Set(int window, int x, int y, int w, int h);
extern "C" void CNC_GOptions_Surfaces_Set(int restored);
extern "C" void CNC_GOptions_Flags_Set(int breakout, int restarts);
extern "C" int CNC_GOptions_Breakout_Get(void);
extern "C" int CNC_GOptions_Restarts_Get(void);

void CNC_Record_SetLogicPage(void);
void CNC_Record_SetWindow(int window, int x, int y, int w, int h);
void CNC_Record_CallBack(void);
int CNC_Record_MainLoop(void);
void CNC_Record_KeyboardClear(void);
void CNC_Record_Fancy(int text, int x, int y, int fore, int back, int flag);
void CNC_Record_FancyVersion(int x, int y, int fore, int back, int flag,
	int scen_is_set, int version_number, int text_is_set);
void CNC_Record_HiddenClear(void);
void CNC_Record_MapRedraw(int forced);
void CNC_Record_MapRender(void);
void CNC_Record_WindowBox(int window, int style);
void CNC_Record_Shape(int frame, int x, int y, int window, int flags, int shape_is_options);
void CNC_Record_DrawLine(int x0, int y0, int x1, int y1, int color);
void CNC_Record_MixRetrieve(int is_options);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_HiliteTab(int id);
void CNC_Record_Button(int id, int text, int style, int x, int y, int w, int h);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_Input(int key);
void CNC_Record_TurnOn(int id);
void CNC_Record_TurnOff(int id);
void CNC_Record_DeleteList(int * kinds, int * ids, int count);
void CNC_Record_LoadProcess(int mode, int result);
void CNC_Record_GameControls(void);
void CNC_Record_Restate(int scen_is_set, int text1, int text2);
void CNC_Record_Sprintf(int arg_is_brief);
void CNC_Record_FileAvailable(int is_brief_vqa, int result);
void CNC_Record_PlayMovie(int which);
void CNC_Record_Memset(int value, int n);
void CNC_Record_SetPalette(void);
void CNC_Record_ThemeSong(int song);
void CNC_Record_Surrender(void);
void CNC_Record_MessageBox(int a0, int a1, int a2, int a3);
void CNC_Record_Confirmation(int arg);
void CNC_Record_QueueExit(void);
void CNC_Record_OutListAdd(int kind);
KeyNumType CNC_Next_Input(void);

/* The window/display globals, as the module uses them. */
class GraphicViewPortClass {
	public:
		int Get_Width(void);
		int Get_Height(void);
		void Clear(void);
		void Draw_Line(int x0, int y0, int x1, int y1, int color);
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HiddenPage;
extern GraphicViewPortClass *LogicPage;

class Keyboard {
	public:
		static void Clear(void);
};

class MapClass {
	public:
		void Flag_To_Redraw(bool forced);
		void Render(void);
};

extern MapClass Map;

class ThemeClass {
	public:
		void Queue_Song(int song);
};

extern ThemeClass Theme;

extern int WindowList[][8];
extern char *ScenarioName;
extern char BriefMovie[64];
extern char ActionMovie[64];
extern char VersionText[16];
extern unsigned char *BlackPalette;

class AllSurfacesClass {
	public:
		bool SurfacesRestored;
};

extern AllSurfacesClass AllSurfaces;

extern bool BreakoutAllowed;
extern bool PlayerRestarts;
extern int GameToPlay;

/* The window and display layer: declared here, recorded by the two sides. */
void Set_Logic_Page(GraphicViewPortClass & page);
void Set_Window(int window, int x, int y, int w, int h);
void Window_Box(int window, BoxStyleEnum style);
void Hide_Mouse(void);
void Show_Mouse(void);
void Fancy_Text_Print(int text, int x, int y, int fore,
	unsigned back, int flag);
int Fancy_Text_Print(const char * fmt, int x, int y, int fore,
	unsigned back, int flag, ...);
void Draw_Caption(int text, int x, int y, int w);
void CC_Draw_Shape(void const * shape, int frame, int x, int y,
	int window, int flags);
void Call_Back(void);
int Main_Loop(void);
int Restate_Mission(char * scen_name, int text1, int text2);
void Play_Movie(char * movie);
int Surrender_Dialog(void);
void Queue_Exit(void);
void Set_Palette(unsigned char * pal);
int Version_Number(void);
extern "C" int sprintf(char * buffer, const char * fmt, ...);
void *CNC_GOptions_Memset(void * dest, int value, size_t n);

class MixFileClass {
	public:
		static void const * Retrieve(char const * filename);
};

class CCFileClass {
	public:
		CCFileClass(char * name);
		int Is_Available(void);
		char * CNC_Name;
};

/* The font measurements `TextButtonClass`'s `-1` branch uses. */
int String_Pixel_Width(char const * text);
extern int FontHeight;
extern int FontYSpacing;

char const * Text_String(int text);

class TabClass {
	public:
		static void Hilite_Tab(int tab);
};

class EventClass {
	public:
		typedef enum EventType {
			EMPTY = 0,
			ALLY,
			MEGAMISSION,
			IDLE,
			SCATTER,
			DESTRUCT,
			DEPLOY,
			PLACE,
			OPTIONS,
			GAMESPEED,
			PRODUCE,
			SUSPEND,
			ABANDON,
			PRIMARY,
			SPECIAL_PLACE,
			EXIT,
			ANIMATION,
			REPAIR,
			SELL,
			SELLCELL,
			SPECIAL,
			FRAMESYNC,
			MESSAGE,
			RESPONSE_TIME,
			FRAMEINFO,
			SAVEGAME,
			ARCHIVE,
			ADDPLAYER
		} EventType;

		EventClass(EventType type = EMPTY) { Type = type; }
		int Type;
};

class EventListClass {
	public:
		void Add(EventClass const & ev);
};

extern EventListClass OutList;

class LoadOptionsClass {
	public:
		typedef enum OperationModeEnum {
			NONE = 0,
			LOAD,
			SAVE,
			WWDELETE
		} OperationModeEnum;

		LoadOptionsClass(OperationModeEnum style = NONE) { Mode = style; }
		int Process(void);
		int Mode;
};

class GameControlsClass {
	public:
		void Process(void);
};

class CCMessageBox {
	public:
		int Process(int text, int b1, int b2, int b3);
};

class ConfirmationClass {
	public:
		int Process(int text);
};

/* `OPTIONS.H`'s base, narrowed to the reached surface (the Tiberian Dawn
** `Process` comments out its `Save_Settings` call). */
class OptionsClass {
	public:
		OptionsClass(void) {}
};

/* The gadget list and its control bases, flattened to the closure. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004,
			RIGHTPRESS  = 0x0010
		} FlagEnum;

		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);

		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Get_Next(void) const { return Next; }
		GadgetClass * Get_Prev(void) const { return Prev; }

		void Draw_All(bool forced=true);
		KeyNumType Input(void);
		void Delete_List(void);
		virtual int Draw_Me(int forced=false);
		void Flag_To_Redraw(void) { IsToRepaint = true; }
		void Clear_Focus(void) {}

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		GadgetClass * Next;
		GadgetClass * Prev;

		unsigned CNC_Kind;
		unsigned CNC_ID;
};

class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		unsigned ID;
};

class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		void Turn_On(void);
		void Turn_Off(void);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		void Set_Text(int text, bool resize=false);

		char const * String;
		unsigned PrintFlags;
		unsigned IsBlackBorder;
};

/* `GADGET.CPP:101-117`, body verbatim (plus the flattened link init). */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	IsToRepaint = false;
	IsSticky = sticky;
	IsDisabled = false;
	Flags = flags;

	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}

	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

inline GadgetClass::GadgetClass(void)
{
	X = 0;
	Y = 0;
	Width = 0;
	Height = 0;
	Flags = 0;
	IsToRepaint = false;
	IsSticky = false;
	IsDisabled = false;
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

/* `LINK.CPP:338-355`, with the recorder taking the snapshot. */
inline GadgetClass & GadgetClass::Add_Tail(GadgetClass & object)
{
	CNC_Record_AddTail((int)CNC_Kind, (int)CNC_ID, X, Y, Width, Height,
		(int)object.CNC_Kind, (int)object.CNC_ID, object.X, object.Y,
		object.Width, object.Height);

	GadgetClass * ptr = &object;

	while (ptr->Next) {
		ptr = ptr->Next;
	}

	ptr->Next = this;
	Prev = ptr;
	Next = NULL;

	GadgetClass * link = this;

	while (link->Prev) {
		link = link->Prev;
	}

	return(*link);
}

/* `GADGET.CPP:448-458`, body verbatim over the flattened `Get_Next`. */
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Record_DrawAll(forced);

	GadgetClass * gadget = this;

	while (gadget != NULL) {
		int redrew = gadget->Draw_Me(forced);
		CNC_Record_DrawVisit((int)gadget->CNC_Kind, (int)gadget->CNC_ID,
			gadget->X, gadget->Y, gadget->Width, gadget->Height, redrew,
			(int)gadget->IsToRepaint);
		gadget = gadget->Get_Next();
	}
}

/* `GADGET.CPP:423-431`; every gadget in this closure shares the gate. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* The scripted key source stands in for the shipped input loop. */
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return(key);
}

/* `GADGET.CPP:345-373`: walk to the head, record the chain, delete all.
** The Rust side records without freeing (its allocations are leaked). */
inline void GadgetClass::Delete_List(void)
{
	GadgetClass * g = this;

	while (g->Get_Prev()) {
		g = g->Get_Prev();
	}

	int kinds[16];
	int ids[16];
	int count = 0;
	GadgetClass * walker = g;
	while (walker) {
		if (count < 16) {
			kinds[count] = (int)walker->CNC_Kind;
			ids[count] = (int)walker->CNC_ID;
		}
		count++;
		walker = walker->Get_Next();
	}
	CNC_Record_DeleteList(kinds, ids, count);

	while (g) {
		GadgetClass * temp = g;
		g = g->Get_Next();
		delete temp;
	}
}

/* `CONTROL.CPP:71-75`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id)
{
	CNC_Kind = 1;
	CNC_ID = id;
}

/* `TOGGLE.CPP:62-67`. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
	CNC_Kind = 2;
}

/* `TOGGLE.CPP:86-92`, with the turn recorded. */
inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	CNC_Record_TurnOn((int)CNC_ID);
	Flag_To_Redraw();
}

/* `TOGGLE.CPP:108-114`, with the turn recorded. */
inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	CNC_Record_TurnOff((int)CNC_ID);
	Flag_To_Redraw();
}

/* `TEXTBTN.CPP:140-158`, with the creation recorded after sizing. */
inline TextButtonClass::TextButtonClass(unsigned id, int text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	String(0)
{
	PrintFlags = style;
	IsBlackBorder = blackborder;
	Set_Text(text);

	if (w == -1 || h == -1) {
		if (w == -1) {
			Width = String_Pixel_Width(String)+8;
		}
		if (h == -1) {
			Height = FontHeight + FontYSpacing + 2;
		}
	}

	CNC_Kind = 3;
	CNC_Record_Button((int)id, text, (int)style, x, y, Width, Height);
}

/* `TEXTBTN.CPP:254-259` + `TEXTBTN.CPP:223-233`. */
inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != -1) {
		String = Text_String(text);
		Flag_To_Redraw();
		if (resize && String) {
			Width = String_Pixel_Width(String)+8;
			Height = FontHeight + FontYSpacing + 2;
		}
	}
}

#endif
