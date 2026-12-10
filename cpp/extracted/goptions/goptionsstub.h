// The closure `REDALERT/GOPTIONS.CPP` needs from the object model.
//
// `REDALERT/GOPTIONS.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model, plus the dialog headers. Measured with
// `tools/measure_units.py --defines shipped`: the unit is 288 own live lines;
// the `*Class` set reaching it is `GameOptionsClass` (the module),
// `OptionsClass` (its base, reached only for `Save_Settings`), `TextButtonClass`,
// `GadgetClass`, `ControlClass`, `HouseClass`, `LoadOptionsClass`,
// `GameControlsClass`, `TabClass` and `EventClass`. The shipped release
// defines (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;
// REDALERT_EXPORTS`) leave `FIXIT_VERSION_3` and `FIXIT_MULTI_SAVE` undefined,
// so the stalemate/draw branches are not in this closure.
//
// Everything the live lines touch outside the dialog's own arithmetic is
// supplied here, de-virtualised the way `descdlgstub.h` does for the sibling
// description dialog:
//
//   * `LinkClass` is flattened into `GadgetClass`: only `Next`/`Prev`,
//     `Get_Next`/`Get_Prev`, `Add_Tail`, `Draw_All`, `Delete_List` and the
//     scripted `Input` are reached. `Add_Tail` is `LINK.CPP:338-355`;
//     `Draw_All` is `GADGET.CPP:448-458`; `Delete_List` is `GADGET.CPP:345-373`
//     (recorded here, and on the Rust side recorded without the free -- the
//     translation leaks its `new` allocations, so there is nothing to free).
//   * `ControlClass` is `CONTROL.CPP:71-78`; `ToggleClass` is
//     `TOGGLE.CPP:62-67` with `Turn_On`/`Turn_Off` (`:86-113`);
//     `TextButtonClass`'s int-text constructor is `TEXTBTN.CPP:140-158` with
//     `Set_Text` (`:254-259` + `:223-233`), as in `descdlgstub.h`. The font
//     measurements are fixed shims (6 px per character, font 8+2), so button
//     widths -- which the dialog's own formulas consume -- are deterministic.
//   * `OptionsClass` is narrowed to the reached surface: the constructor and
//     `Save_Settings` (a recorder). The palette/volume fields are outside
//     this unit's arithmetic.
//   * The session/scenario/palette/theme/map globals are scripted inputs and
//     recorders in `goptionsstub.cpp` (and the crate): `Session` (type +
//     player list), `HouseClass::As_Pointer` (defeated flags by player id),
//     `Scen`, `SeenBuff`/`HidPage`, `Map`, the three palettes, `Theme`,
//     `OutList`, `AllSurfaces`, `Keyboard` and the `RESFACTOR` multiplier
//     (`DEFINES.H:222`: 2 under the shipped `WIN32` define).
//   * The sub-dialogs are scripted recorders: `LoadOptionsClass::Process`,
//     `GameControlsClass::Process`, `WWMessageBox::Process`,
//     `Surrender_Dialog`, `Restate_Mission`, `Play_Movie`, `Queue_Exit`,
//     `Call_Back`, `Main_Loop`.
//
// `CNC_Kind`/`CNC_ID` are observability fields, not shipped state: they label
// each gadget in the differential record so the two sides can be compared
// without sharing addresses.
//
// Shipped values pinned here (asserted by `tools/prepare_goptions.py` and the
// harness): `BUTTON_LOAD` 1 .. `BUTTON_RESTATE` 7, `BUTTON_COUNT` 8
// (`GOPTIONS.H:38-50`, no `FIXIT_VERSION_3`); `OPTION_WIDTH` 224,
// `OPTION_HEIGHT` 100 (`GOPTIONS.H:53-54`); `GAME_NORMAL` 0, `GAME_INTERNET` 4,
// `GAME_SKIRMISH` 5 (`SESSION.H:118-124`); `RESFACTOR` 2 (`DEFINES.H:222`);
// `WINDOW_EDITOR` 5 (`DEFINES.H:3021`); `TPF_BUTTON` 0x0116 and `TPF_TEXT`
// 0x0016 (`DEFINES.H:2893-2895`); `KN_ESC` 0x1B, `KN_RETURN` 0x0D, `KN_UP` 0x26,
// `KN_DOWN` 0x28, `KN_BUTTON` 0x8000 (`KEY.H:557,563,623,636,649`);
// `LEFTPRESS` 1, `LEFTRELEASE` 4, `RIGHTPRESS` 0x10 (`GADGET.H:102-110`);
// `TXT_LOAD_MISSION` 35, `TXT_SAVE_MISSION` 36, `TXT_DELETE_MISSION` 37,
// `TXT_GAME_CONTROLS` 41, `TXT_RESUME_MISSION` 43, `TXT_QUIT_MISSION` 45,
// `TXT_OPTIONS` 47, `TXT_CONFIRM_EXIT` 159, `TXT_RESTATE_MISSION` 293,
// `TXT_VIDEO` 299, `TXT_SURRENDER` 312, `TXT_RESIGN` 327, `TXT_ABORT` 354,
// `TXT_RESTART` 355, `TXT_NONE` 0 (`CONQUER.H`); `THEME_PICK_ANOTHER` -2
// (`DEFINES.H:863`); `EventClass::DESTRUCT` 6, `EventClass::SAVEGAME` 26
// (`EVENT.H:61,88`); `LoadOptionsClass::LOAD` 1, `SAVE` 2, `WWDELETE` 3
// (`LOADDLG.H:52-58`); `TBLACK` 0 (`WWSTD.H`, first `ColorType` enumerator).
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
#define KN_ESC     0x1B
#define KN_RETURN  0x0D
#define KN_UP      0x26
#define KN_DOWN    0x28
#define KN_BUTTON  0x8000

#define TPF_CENTER     0x0100
#define TPF_RIGHT      0x0200
#define TPF_NOSHADOW   0x0010
#define TPF_6PT_GRAD   0x0006
#define TPF_EFNT       0x0009
#define TPF_BUTTON     (TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW)
#define TPF_TEXT       (TPF_6PT_GRAD | TPF_NOSHADOW)

#define TXT_NONE            0
#define TXT_CANCEL          19
#define TXT_LOAD_MISSION    35
#define TXT_SAVE_MISSION    36
#define TXT_DELETE_MISSION  37
#define TXT_GAME_CONTROLS   41
#define TXT_RESUME_MISSION  43
#define TXT_QUIT_MISSION    45
#define TXT_OPTIONS         47
#define TXT_CONFIRM_EXIT    159
#define TXT_RESTATE_MISSION 293
#define TXT_VIDEO           299
#define TXT_SURRENDER       312
#define TXT_RESIGN          327
#define TXT_ABORT           354
#define TXT_RESTART         355

#define WINDOW_EDITOR 5
#define TBLACK 0
#define THEME_PICK_ANOTHER (-2)

/*
** The shipped release build defines `WIN32` (see the header comment
** above: `TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;
** REDALERT_EXPORTS`), and `tools/prepare_goptions.py` /
** `tools/regen_goptions.sh` both compile with it. The harness line in
** `cpp/harness/run.sh` passes only `-DTRUE_FALSE_DEFINED`, so define
** the shipped value here to keep the extraction self-contained:
** `RESFACTOR` is 2, the `AllSurfaces.SurfacesRestored` redraw branch
** (`GOPTIONS.CPP` `#ifdef WIN32`) is live, and the version-string
** branch (`#ifndef WIN32`, whose `Version_Name()` and
** `Fancy_Text_Print("%s...")` calls are outside this closure) is dead,
** exactly as in the shipped `WIN32` build.
*/
#ifndef WIN32
#define WIN32 1
#endif

#ifdef WIN32
#define RESFACTOR 2
#else
#define RESFACTOR 1
#endif

#define ARRAY_SIZE(x) (sizeof(x) / sizeof((x)[0]))

enum {
	GAME_NORMAL = 0,
	GAME_MODEM = 1,
	GAME_NULL_MODEM = 2,
	GAME_IPX = 3,
	GAME_INTERNET = 4,
	GAME_SKIRMISH = 5
};

/* `DEFINES.H:3498-3512`'s colour scheme, fields and widths verbatim. */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char RemapTable[256];
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;

/* `JSHELL.H:152-158`: the shipped `max` template, verbatim. */
template<class T> inline T max(T value1, T value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}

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
	int FancyForeIsScheme;
	int FancyBack;
	int FancyFlag;
	int HidClearCalls;
	int MapRedrawCalls;
	int MapRedrawLast;
	int MapRenderCalls;
	int DialogBoxCalls;
	int DialogX;
	int DialogY;
	int DialogW;
	int DialogH;
	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;
	int HideMouseCalls;
	int ShowMouseCalls;
	int HiliteTabCalls;
	int HiliteTabID;
	int SurfacesRestoredSeen;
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
	int PlayMovieCalls;
	int PlayMovieArgIsBrief;
	int PaletteAdjustCalls;
	int PaletteAdjustArgs[8];
	int PaletteAdjustWithPal[8];
	int PaletteSetCalls;
	int PaletteSetWhich[8];
	int ThemeSongCalls;
	int ThemeSongLast;
	int SurrenderCalls;
	int SurrenderArgs[8];
	int MessageBoxCalls;
	int MBArgs0;
	int MBArgs1;
	int MBArgs2;
	int MBArgs3;
	int QueueExitCalls;
	int SaveSettingsCalls;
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
extern "C" void CNC_GOptions_Session_Set(int type);
extern "C" void CNC_GOptions_Players_Set(int count);
extern "C" void CNC_GOptions_Player_Set(int index, int id, int defeated);
extern "C" void CNC_GOptions_Scen_Set(const char * scenario, const char * brief);
extern "C" void CNC_GOptions_Seen_Set(int width, int height);
extern "C" void CNC_GOptions_Surfaces_Set(int restored);
extern "C" void CNC_GOptions_Flags_Set(int breakout, int restarts);
extern "C" int CNC_GOptions_Breakout_Get(void);
extern "C" int CNC_GOptions_Restarts_Get(void);

void CNC_Record_SetLogicPage(void);
void CNC_Record_SetWindow(int window, int x, int y, int w, int h);
void CNC_Record_CallBack(void);
int CNC_Record_MainLoop(void);
void CNC_Record_KeyboardClear(void);
void CNC_Record_Fancy(int text, int x, int y, int fore_is_scheme, int back, int flag);
void CNC_Record_HidClear(void);
void CNC_Record_MapRedraw(int forced);
void CNC_Record_MapRender(void);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_HiliteTab(int id);
void CNC_Record_SurfacesSeen(void);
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
void CNC_Record_PlayMovie(int arg_is_brief);
void CNC_Record_PaletteAdjust(int arg, int with_pal);
void CNC_Record_PaletteSet(int which);
void CNC_Record_ThemeSong(int song);
void CNC_Record_Surrender(int arg);
void CNC_Record_MessageBox(int a0, int a1, int a2, int a3);
void CNC_Record_QueueExit(void);
void CNC_Record_SaveSettings(void);
void CNC_Record_OutListAdd(int kind);
KeyNumType CNC_Next_Input(void);

/* The window/display globals, as the module uses them. */
class GraphicViewPortClass {
	public:
		int Get_Width(void);
		int Get_Height(void);
		void Clear(void);
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;

class KeyboardClass {
	public:
		void Clear(void);
};

extern KeyboardClass *Keyboard;

class MapClass {
	public:
		void Flag_To_Redraw(bool forced);
		void Render(void);
};

extern MapClass Map;

class PaletteClass {
	public:
		void Adjust(int intensity);
		void Adjust(int intensity, PaletteClass const & pal);
		void Set(void);
		int CNC_PaletteID;
};

extern PaletteClass BlackPalette;
extern PaletteClass WhitePalette;
extern PaletteClass GamePalette;

class ThemeClass {
	public:
		void Queue_Song(int song);
};

extern ThemeClass Theme;

struct PlayerStub {
	struct PlayerInfo {
		int ID;
	} Player;
};

class PlayerListClass {
	public:
		PlayerListClass(void) { N = 0; }
		int Count(void) { return N; }
		PlayerStub * operator[](int index) { return &Items[index]; }
		PlayerStub Items[8];
		int N;
};

class SessionClass {
	public:
		int Type;
		PlayerListClass Players;
};

extern SessionClass Session;

class HouseClass {
	public:
		int IsDefeated;
		static HouseClass * As_Pointer(int id);
};

struct ScenarioClass {
	char * ScenarioName;
	char * BriefMovie;
};

extern ScenarioClass Scen;

class AllSurfacesClass {
	public:
		bool SurfacesRestored;
};

extern AllSurfacesClass AllSurfaces;

extern bool BreakoutAllowed;
extern bool PlayerRestarts;

/* The window and display layer: declared here, recorded by the two sides. */
void Set_Logic_Page(GraphicViewPortClass & page);
void Set_Window(int window, int x, int y, int w, int h);
void Hide_Mouse(void);
void Show_Mouse(void);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Fancy_Text_Print(int text, int x, int y, RemapControlType * fore,
	unsigned back, TextPrintType flag);
void Call_Back(void);
int Main_Loop(void);
int Restate_Mission(char * scen_name, int text1, int text2);
void Play_Movie(char * movie);
int Surrender_Dialog(int text);
void Queue_Exit(void);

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
			MEGAMISSION_F,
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

class WWMessageBox {
	public:
		int Process(int text, int b1, int b2, int b3);
};

/* `OPTIONS.H`'s base, narrowed to the reached surface. */
class OptionsClass {
	public:
		OptionsClass(void) {}
		void Save_Settings(void);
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

		static RemapControlType * Get_Color_Scheme(void) { return ColorScheme; }
		static RemapControlType * ColorScheme;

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

/* `LINK.CPP:338-355`, with the recorder taking the snapshot a pointer
** compare would otherwise have to supply. */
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
