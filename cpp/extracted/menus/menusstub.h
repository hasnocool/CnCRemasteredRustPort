#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `REDALERT/MENUS.CPP` needs from the object model.
//
// The unit is the Red Alert menu system: `Select_To_Entry`, `Flash_Line`,
// `Coordinates_In_Region`, `Setup_Menu`, `Check_Menu`, `Do_Menu` and
// `Main_Menu`. The shipped source includes `function.h`, the umbrella that
// pulls in the whole object model; this stub supplies exactly the names its
// live lines reach, de-virtualised where the shipped classes are virtual.
//
// The gadget hierarchy and its recorders are the ones `gamedlgstub.h` uses:
// `GadgetClass` with `LinkClass` flattened (`Next`/`Prev`, `Get_Next`,
// `Add_Tail` from `LINK.CPP:338-355`), the shipped constructor
// (`GADGET.CPP:101-117`), `Draw_All`/`Draw_Me`/`Flag_To_Redraw`;
// `ControlClass` (`CONTROL.CPP:70-74`); `ToggleClass` with `Turn_On`/
// `Turn_Off` (`TOGGLE.CPP:62-67,86-112`); `TextButtonClass`
// (`TEXTBTN.CPP:140-259`). `GadgetClass::Input` and the keyboard are scripted
// sources so the module's own switches are what the harness observes.
//
// The menu tables (`MenuList[][8]`, `WindowList[][9]`), the absolute origin
// (`WinX`/`WinY`), the fixed font metrics, the window layer, the text
// printers, the CD probe, the option/theme/palette/random globals and the DDE
// probe are recorders; they are defined in `menusstub.cpp`, which is
// translated alongside the module and compiled by the C++ half of the
// differential harness.
//
// Values pinned from the Red Alert headers under the shipped `WIN32` defines:
// `RESFACTOR` 2 (`DEFINES.H:222`); `WINDOW_MAIN` 0, `WINDOW_MENU` 2
// (`DEFINES.H:3013-3023`); `BOXSTYLE_RAISED` 1 (`DEFINES.H:2650-2657`);
// `MENUX..HILITE` 0..6 (`COMPAT.H:76-86`); `WINDOWX..WINDOWHEIGHT` 0..3
// (`WIN32LIB/WW_WIN.H:60-70`); `TPF_8POINT` 0x0002, `TPF_6PT_GRAD` 0x0006,
// `TPF_EFNT` 0x0009, `TPF_NOSHADOW` 0x0010, `TPF_DROPSHADOW` 0x0020,
// `TPF_CENTER` 0x0100, `TPF_RIGHT` 0x0200, `TPF_USE_GRAD_PAL` 0x4000
// (`DEFINES.H:2856-2875`), `TPF_BUTTON` 0x0116 (`DEFINES.H:2893`); `TBLACK` 0
// (`WWSTD.H:202-219`); `TXT_NONE` 0, `TXT_START_NEW_GAME` 17, `TXT_INTRO` 18,
// `TXT_LOAD_MISSION` 35, `TXT_EXIT_GAME` 46, `TXT_MULTIPLAYER_GAME` 154,
// `TXT_NEW_MISSIONS` 362, `TXT_INTERNET` 479 (`CONQUER.H`); `THEME_INTRO` 21
// (`DEFINES.H:862-888`); `KN_ESC` 0x101B, `KN_RETURN` 0x100D, `KN_UP` 0x1026,
// `KN_DOWN` 0x1028, `KN_HOME` 0x1024, `KN_END` 0x1023, `KN_PGUP` 0x1021,
// `KN_PGDN` 0x1022, `KN_SPACE` 0x1020, `KN_CENTER` 0x100C, `KN_BACKSPACE`
// 0x1008, `KN_LMOUSE` 0x1001, `KN_RMOUSE` 0x1002, `KN_LSHIFT`/`KN_RSHIFT`
// 0x1010, `KN_BUTTON` 0x8000 (`KEY.H:534-649`); the shift/alt/ctrl mask bits
// are 0x100/0x400/0x200 (`KEY.H:55-63`).
#ifndef MENUSSTUB_H
#define MENUSSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <ctype.h>

#define RESFACTOR 2
#define TRUE 1
#define FALSE 0
#define PRIVATE static

typedef int KeyNumType;
typedef int KeyASCIIType;

/* `KEY.H:55-63,534-649`. */
#define WWKEY_SHIFT_BIT 0x0100
#define WWKEY_CTRL_BIT  0x0200
#define WWKEY_ALT_BIT   0x0400
#define KN_NONE     0x0000
#define KN_BACKSPACE 0x1008
#define KN_CENTER   0x100C
#define KN_RETURN   0x100D
#define KN_ESC      0x101B
#define KN_SPACE    0x1020
#define KN_PGUP     0x1021
#define KN_PGDN     0x1022
#define KN_END      0x1023
#define KN_HOME     0x1024
#define KN_UP       0x1026
#define KN_DOWN     0x1028
#define KN_LMOUSE   0x1001
#define KN_RMOUSE   0x1002
#define KN_LSHIFT   0x1010
#define KN_RSHIFT   0x1010
#define KN_BUTTON   0x8000

/* `GADGET.H:100-104`. */
#define LEFTPRESS   0x0001
#define LEFTHELD    0x0002
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `DEFINES.H:2856-2893`. */
typedef unsigned short TextPrintType;
#define TPF_8POINT       0x0002
#define TPF_6PT_GRAD     0x0006
#define TPF_EFNT         0x0009
#define TPF_NOSHADOW     0x0010
#define TPF_DROPSHADOW   0x0020
#define TPF_CENTER       0x0100
#define TPF_RIGHT        0x0200
#define TPF_USE_GRAD_PAL 0x4000
#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)

/* `CONQUER.H`. */
#define TXT_NONE             0
#define TXT_START_NEW_GAME   17
#define TXT_INTRO            18
#define TXT_LOAD_MISSION     35
#define TXT_EXIT_GAME        46
#define TXT_MULTIPLAYER_GAME 154
#define TXT_NEW_MISSIONS     362
#define TXT_INTERNET         479

/* `WWSTD.H:202-219`. */
#define TBLACK 0

/* `DEFINES.H:862-888`. */
#define THEME_INTRO 21

/* `DEFINES.H:2650-2657`. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_DIS_DOWN = 2,
	BOXSTYLE_DIS_RAISED = 3,
	BOXSTYLE_BOX = 4,
	BOXSTYLE_BORDER = 5,
	BOXSTYLE_COUNT = 6
};

/* `DEFINES.H:3013-3023`. */
typedef int WindowNumberType;
#define WINDOW_MAIN 0
#define WINDOW_MENU 2

/* `COMPAT.H:76-86`. */
enum MenuIndexType {
	MENUX,
	MENUY,
	ITEMWIDTH,
	ITEMSHIGH,
	MSELECTED,
	NORMCOL,
	HILITE,
	MENUPADDING = 0x1000
};

/* `WIN32LIB/WW_WIN.H:60-70`. */
enum WindowIndexType {
	WINDOWX,
	WINDOWY,
	WINDOWWIDTH,
	WINDOWHEIGHT,
	WINDOWFCOL,
	WINDOWBCOL,
	WINDOWCURSORX,
	WINDOWCURSORY,
	WINDOWPADDING = 0x1000
};

/* `DEFINES.H:3498-3501`'s remap scheme, narrowed to the field `Get_Color_
** Scheme` hands the text printer (`GADGET.CPP:83-84`, `Color` 0). */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
} RemapControlType;

/* `FIXED.H:81`: the volume type, enough for `fixed(4,10)`. */
struct fixed {
	int Value;
	fixed(int value = 0) { Value = value; }
	fixed(int numerator, int denominator)
	{
		Value = denominator ? (numerator << 8) / denominator : 0;
	}
	operator int() const { return (Value); }
};

/* `WWSTD.H`'s boolean spellings used by the types below. */
typedef int BOOL;

struct SYSTEMTIME {
	unsigned short wMilliseconds;
};

/* `WIN32LIB/GBUFFER.H:520-545`, narrowed to the width accessor and the blit
** the menu performs between the hidden and seen pages. */
struct GraphicViewPortClass {
	int Width;
	int Height;
	int Get_Width(void) { return (Width); }
	int Get_Height(void) { return (Height); }
	void Blit(GraphicViewPortClass & source);
};

/* `WIN32LIB/MISC.H:105-127`. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

/* `EXTERNS.H:125`'s `MouseClass Map`, narrowed to the redraw flag. */
class MouseClass {
	public:
		void Flag_To_Redraw(bool complete=false);
};

/* `EXTERNS.H:200`/`THEME.H:38`: the one member the menu calls. */
class ThemeClass {
	public:
		int Play_Song(int index);
};

/* `PALETTEC.H:45`: the one member the menu calls. */
class PaletteClass {
	public:
		void Set(void);
};

/* `RNDSTRAW.H:47`: the one member the menu calls. */
class RandomStraw {
	public:
		void Seed_Byte(char seed);
};

/* `OPTIONS.H:38-83`, narrowed to the score-volume setting the menu reads,
** writes and restores. */
class OptionsClass {
	public:
		fixed ScoreVolume;
		void Set_Score_Volume(fixed volume, bool feedback);
};

/* `EXTERNS.H:160`'s keyboard, narrowed to the members `Check_Menu` reaches. */
class KeyboardClass {
	public:
		int MouseQX;
		int MouseQY;
		int Check(void);
		KeyNumType Get(void);
		KeyASCIIType To_ASCII(KeyNumType key);
		void Clear(void);
		int Down(KeyNumType key);
};

extern KeyboardClass *Keyboard;

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern GraphicViewPortClass SeenPage;
extern SurfaceMonitorClass AllSurfaces;
extern MouseClass Map;
extern ThemeClass Theme;
extern PaletteClass CCPalette;
extern RandomStraw CryptRandom;
extern OptionsClass Options;

/* `EXTERNS.H:303,419`; the menu reads TickCount as the loop start. */
extern cnc_ulong TickCount;
extern int RequiredCD;
extern int RunningAsDLL;
extern bool AntsEnabled;
extern int UnknownKey;

/* `EXTERNS.H:413`, `WIN32LIB/WW_WIN.H:72`; the menu tables and origin. */
extern int MenuList[][8];
extern int WindowList[][9];
extern unsigned int WinX;
extern unsigned int WinY;
extern int FontWidth;
extern int FontHeight;
extern int FontYSpacing;

/* The window, display and callback layer. */
void Set_Logic_Page(GraphicViewPortClass & page);
void Hide_Mouse(void);
void Show_Mouse(void);
void Delay(int ticks);
void Call_Back(void);
int Change_Window(int windnum);
void Window_Box(int windnum, BoxStyleEnum style);
void Load_Title_Page(bool visible=false);
void GetSystemTime(SYSTEMTIME * time);
char const * Version_Name(void);
bool Force_CD_Available(int cd);
bool Expansion_CS_Present(void);

/* `FUNCTION.H`'s text printers, narrowed to the two call shapes the unit makes. */
void Plain_Text_Print(char const * text, int x, int y, unsigned fore,
	unsigned back, TextPrintType flag);
void Fancy_Text_Print(char const * text, int x, int y,
	RemapControlType * fore, unsigned back, TextPrintType flag);
void Fancy_Text_Print(char const * text, int x, int y,
	RemapControlType * fore, unsigned back, TextPrintType flag,
	char const * argument);

int String_Pixel_Width(char const * text);
char const * Text_String(int text);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

/* The DDE probe `Main_Menu` makes under `WIN32`; the DDE layer is not in the
** closure, and the harness scripts the answer. */
class DDEServerClass {
	public:
		char * Get_MPlayer_Game_Info(void);
};
extern DDEServerClass DDEServer;

/* `DEFINES.H`'s extrema. */
#define MIN(a,b) (((a) < (b)) ? (a) : (b))
#define MAX(a,b) (((a) > (b)) ? (a) : (b))
#ifndef max
#define max(a,b) (((a) > (b)) ? (a) : (b))
#endif

/* `KEY.H:534`'s literal ASCII path: the stub's `To_ASCII` is the scripted
** source, and the comparison in `Check_Menu` is byte-wise. */
inline int cnc_toupper(int c)
{
	return ((c >= 'a' && c <= 'z') ? (c - ('a' - 'A')) : c);
}
#define toupper(c) cnc_toupper((c))

/* -------------------------------------------------------------------------
** Recorders. `menusstub.cpp` defines them; the record layout is repeated in
** `rust/cnc_menus/src/lib.rs` and `cpp/harness/menus_diff.cpp`.
** ---------------------------------------------------------------------- */

struct CNC_Menus_Plain {
	int ch;
	int x;
	int y;
	int fore;
	int back;
	int flag;
};

struct CNC_Menus_Fancy {
	int text;
	int x;
	int y;
	int color;
	int back;
	int flag;
};

struct CNC_Menus_Toggle {
	int on;
	int id;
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
	int CallBacks;
	int HideMouse;
	int ShowMouse;
	int Delays;
	int BlitCalls;
	int LoadTitle;
	int PaletteSets;
	int MapFlagCalls;
	int StringWidthCalls;

	int PlainCalls;
	CNC_Menus_Plain Plain[64];

	int FancyCalls;
	CNC_Menus_Fancy Fancy[16];

	int ChangeWindowCalls;
	int ChangeWindow[8];

	int BoxCalls;
	int BoxWindow[8];
	int BoxStyle[8];

	int ThemeCalls;
	int ThemeSong[8];

	int CryptCalls;
	int CryptSeed[8];

	int ScoreVolumeSets;
	int ScoreVolumeValue;

	int ForceCDCalls;
	int ForceCDArg;

	int InputCalls;
	int InputKeys[32];

	int KeyboardChecks;
	int KeyboardGets;
	int KeyboardClears;
	int KeyboardDownds;
	int KeyboardAscii;

	int AddTailCalls;
	CNC_Menus_AddTail AddTail[16];

	int DrawAllCalls;
	int DrawAllForced[8];
	int DrawAllVisits[8];

	int VisitCalls;
	CNC_Menus_Visit Visit[32];

	int ToggleCalls;
	CNC_Menus_Toggle Toggle[32];

	int TextCalls;
	int TextID[32];

	int DdeCalls;
	int Expansions;
	int MouseX;
	int MouseY;
};

/* The recorders the inline shipped bodies call; `menusstub.cpp` defines them. */
void CNC_Record_Toggle(int on, unsigned id);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_Plain(int ch, int x, int y, unsigned fore, unsigned back,
	unsigned flag);
void CNC_Record_Fancy(int text, int x, int y, int color, unsigned back,
	unsigned flag);
void CNC_Record_Text(int id);
void CNC_Record_Input(int key);
int CNC_Next_Input(void);

/* The stub's controls: the C++ half and the translated half each own one
** record, and the harness drives both through the same calls. */
void CNC_Menus_Record_Reset(void);
const CNC_Menus_Record *CNC_Menus_Record_Get(void);
void CNC_Menus_Push_Input(int key);
void CNC_Menus_Set_Mouse(int x, int y);
void CNC_Menus_Set_Expansions(int on);
void CNC_Menus_Set_Running_As_DLL(int on);
void CNC_Menus_Set_Required_CD(int cd);
void CNC_Menus_Set_Options_Volume(int volume);

/* The gadget list and its control bases, flattened to the closure. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);

		GadgetClass & Add_Tail(GadgetClass & object);
		static RemapControlType * Get_Color_Scheme(void);
		GadgetClass * Get_Next(void) const { return Next; }

		void Draw_All(bool forced=true);
		KeyNumType Input(void);
		int Draw_Me(int forced=false);
		void Flag_To_Redraw(void) { IsToRepaint = true; }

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

inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = flags;
	IsToRepaint = false;
	IsSticky = sticky;
	IsDisabled = false;

	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}

	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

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
	return (*this);
}

inline void GadgetClass::Draw_All(bool forced)
{
	GadgetClass * gadget = this;
	while (gadget != NULL) {
		gadget->Draw_Me(forced);
		gadget = gadget->Get_Next();
	}
}

inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return (true);
	}
	return (false);
}

inline KeyNumType GadgetClass::Input(void)
{
	return (CNC_Next_Input());
}

class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		unsigned ID;

	protected:
		GadgetClass * Peer;
};

inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
	CNC_Kind = 1;
	CNC_ID = id;
}

class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		void Turn_On(void);
		void Turn_Off(void);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
	CNC_Kind = 2;
}

inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	Flag_To_Redraw();
	CNC_Record_Toggle(1, (unsigned)CNC_ID);
}

inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	Flag_To_Redraw();
	CNC_Record_Toggle(0, (unsigned)CNC_ID);
}

class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		void Set_Text(int text, bool resize=false);
		void Set_Text(char const * text, bool resize=false);

		unsigned IsBlackBorder;
		char const * String;
		TextPrintType PrintFlags;
};

inline TextButtonClass::TextButtonClass(unsigned id, int text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	IsBlackBorder(blackborder),
	String(0)
{
	PrintFlags = style;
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
}

inline void TextButtonClass::Set_Text(char const * text, bool resize)
{
	String = text;
	Flag_To_Redraw();
	if (resize && String) {
		Width = String_Pixel_Width(String)+8;
		Height = FontHeight + FontYSpacing + 2;
	}
}

inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != TXT_NONE) {
		Set_Text(Text_String(text), resize);
	}
}

#endif
