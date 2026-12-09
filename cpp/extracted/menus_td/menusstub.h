// The closure `TIBERIANDAWN/MENUS.CPP` needs from the object model.
//
// Measured: 165 own live lines, class set `['ControlClass',
// 'TextButtonClass']`. With `SCENARIO_EDITOR` undefined the editor menu block
// (`Setup_Menu`/`Check_Menu`/`Do_Menu`) is compiled out; the only live
// definition is `Main_Menu`. Everything it touches beyond the button list is
// declared here and recorded by `menusstub.cpp` (C++) and
// `rust/cnc_menus_td` (Rust):
//
//   * `GadgetClass` with `LinkClass` flattened into it: `Next`/`Prev`,
//     `Get_Next`, `Add_Tail` (`LINK.CPP:338-355`) and the shipped
//     `Flag_To_Redraw`/`Draw_All`/`Draw_Me` gate (`GADGET.CPP`). `Input` is
//     the scripted key source.
//   * `ControlClass` (`CONTROL.CPP`: `GadgetClass(...)` + `ID` + `Peer`) and
//     `ToggleClass` (`TOGGLE.CPP:62-67`, plus `Turn_On`/`Turn_Off`:
//     `IsOn = true/false; Flag_To_Redraw();`).
//   * `TextButtonClass`'s int-text constructor (`TEXTBTN.CPP:140-158`) --
//     `ToggleClass(id, x, y, w, h)`, `Set_Text(int)` and the `-1` measurement.
//     `Main_Menu` always passes explicit widths and heights, so the metric
//     shims are never consumed here, but they are carried so the constructor
//     body is the shipped one.
//   * the display and title layer (`Set_Logic_Page`, `Load_Title_Screen`,
//     `Blit_Hid_Page_To_Seen_Buff`, `Dialog_Box`, `Draw_Caption`,
//     `Hide_Mouse`, `Show_Mouse`, `Get_Mouse_State`, `Fancy_Text_Print`,
//     `Call_Back`, `Version_Number`), `Keyboard::Clear()`, `Expansion_Present`,
//     `DDEServer.Get_MPlayer_Game_Info()`, `Map.Flag_To_Redraw` and
//     `AllSurfaces.SurfacesRestored`.
//
// Shipped values, from the Tiberian Dawn headers: `TXT_NONE` 0, `TXT_START_NEW_GAME`
// 25, `TXT_INTRO` 26, `TXT_LOAD_MISSION` 53, `TXT_EXIT_GAME` 64,
// `TXT_MULTIPLAYER_GAME` 210, `TXT_NEW_MISSIONS` 711, `TXT_INTERNET` 732,
// `TXT_BONUS_MISSIONS` 749 (`CONQUER.H`); `TPF_6POINT` 1, `TPF_8POINT` 2,
// `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x10, `TPF_DROPSHADOW` 0x20,
// `TPF_FULLSHADOW` 0x40, `TPF_CENTER` 0x100, `TPF_RIGHT` 0x200,
// `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1896-1914`); `TBLACK` 0, `GREEN` 3,
// `GREY` 13 (`WIN32LIB/WWSTD.H:201-216`, `COMPAT.H:141` `DKGREY` = `GREY`);
// `KN_UP` 0x1026, `KN_DOWN` 0x1028, `KN_RETURN` 0x100D (`WIN32LIB/KEYBOARD.H`
// `KA_*` = the VK code | `WWKEY_VK_BIT` 0x1000), `KN_BUTTON` 0x8000.
//
// `CNC_Kind`/`CNC_ID` are observability fields, not shipped state.
#ifndef MENUSSTUB_H
#define MENUSSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define TRUE 1
#define FALSE 0

// `DEFINES.H:65,73` under the shipped define set (no `DEMO`): the new menu and
// the bonus-mission button are compiled in, and `SCENARIO_EDITOR`,
// `VIRGIN_CHEAT_KEYS` and `DEMO` are not.
#define NEWMENU
#define BONUS_MISSIONS

typedef int KeyNumType;
#define KN_UP     0x1026
#define KN_DOWN   0x1028
#define KN_RETURN 0x100D
#define KN_BUTTON 0x8000

#define CNC_RESTORE_SURFACES_KEY 0x5EED

typedef unsigned short TextPrintType;
#define TPF_6POINT      0x0001
#define TPF_8POINT      0x0002
#define TPF_6PT_GRAD    0x0006
#define TPF_NOSHADOW    0x0010
#define TPF_DROPSHADOW  0x0020
#define TPF_FULLSHADOW  0x0040
#define TPF_CENTER      0x0100
#define TPF_RIGHT       0x0200
#define TPF_USE_GRAD_PAL 0x4000

#define TXT_NONE              0
#define TXT_START_NEW_GAME    25
#define TXT_INTRO             26
#define TXT_LOAD_MISSION      53
#define TXT_EXIT_GAME         64
#define TXT_MULTIPLAYER_GAME  210
#define TXT_NEW_MISSIONS      711
#define TXT_INTERNET          732
#define TXT_BONUS_MISSIONS    749

// `WIN32LIB/WWSTD.H:201-216` ColorType order, and `COMPAT.H:141`.
#define TBLACK 0
#define CC_GREEN 3
#define DKGREY 13

struct GraphicViewPortClass {
	int Width;
	int Height;
	int Get_Width(void) { return Width; }
	int Get_Height(void) { return Height; }
};

// `WIN32LIB/MISC.H:105-127`.
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern SurfaceMonitorClass AllSurfaces;
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass HidPage;
extern int Palette;
extern int RunningAsDLL;
extern int ScreenWidth;
extern char const * VersionText;

struct KeyboardClass {
	static void Clear(void);
};
typedef KeyboardClass Keyboard;

struct DDEServerClass {
	int Get_MPlayer_Game_Info(void);
};
extern DDEServerClass DDEServer;

struct MapClass {
	void Flag_To_Redraw(bool forced=true);
};
extern MapClass Map;

int Expansion_Present(void);
void Set_Logic_Page(GraphicViewPortClass & page);
void Hide_Mouse(void);
void Show_Mouse(void);
int Get_Mouse_State(void);
void Fancy_Text_Print(int text, int x, int y, unsigned fore, unsigned back,
	int flag);
void Fancy_Text_Print(char const * format, int x, int y, unsigned fore,
	unsigned back, int flag, int version, char const * text);
void Load_Title_Screen(char const * name, GraphicViewPortClass * page,
	int & palette);
void Blit_Hid_Page_To_Seen_Buff(void);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Call_Back(void);
int Version_Number(void);
char const * Text_String(int text);
int String_Pixel_Width(char const * text);
int Char_Pixel_Width(char c);
extern int FontHeight;
extern int FontYSpacing;
extern int FontXSpacing;

// The recorders (`menusstub.cpp` for C++, the crate for Rust).
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_Turn(int id, int on);
void CNC_Record_FlagRedraw(int id);
void CNC_Record_Input(int key);
void CNC_Record_LogicPage(int page);
void CNC_Record_KeyboardClear(void);
void CNC_Record_Title(char const * name);
void CNC_Record_Blit(void);
void CNC_Record_Box(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_Fancy(int kind, int id, char const * text, int x, int y,
	int fore, int back, int flags, int version);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_CallBack(void);
void CNC_Record_Dde(void);
void CNC_Record_MapRedraw(int forced);
void CNC_Record_MouseState(void);
KeyNumType CNC_Next_Input(void);

// The eight menu buttons and their list base. `FlagEnum`/`Add_Tail` bodies are
// `GADGET.H`/`LINK.CPP`; `Draw_All`/`Draw_Me` are `GADGET.CPP`.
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

		void Draw_All(bool forced=true);
		KeyNumType Input(void);
		virtual int Draw_Me(int forced=false);
		void Flag_To_Redraw(void) {
			IsToRepaint = true;
			CNC_Record_FlagRedraw((int)CNC_ID);
		}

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

	protected:
		GadgetClass * Peer;
};

class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		// `TOGGLE.CPP:86-111`.
		void Turn_On(void) {
			IsOn = true;
			Flag_To_Redraw();
			CNC_Record_Turn((int)CNC_ID, 1);
		}
		void Turn_Off(void) {
			IsOn = false;
			Flag_To_Redraw();
			CNC_Record_Turn((int)CNC_ID, 0);
		}

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		void Set_Text(int text, bool resize=false);
		void Set_Text(char const * text, bool resize=false);

	protected:
		unsigned IsBlackBorder;
		char const * String;
		TextPrintType PrintFlags;
};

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

// `LINK.CPP:338-355`.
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

// `GADGET.CPP`'s `Draw_All`, body verbatim over the flattened `Get_Next`.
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

inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return(key);
}

// `CONTROL.CPP:71-75`.
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
	CNC_Kind = 1;
	CNC_ID = id;
}

// `TOGGLE.CPP:62-67`.
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
	CNC_Kind = 2;
}

// `TEXTBTN.CPP:140-158`.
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

// `TEXTBTN.CPP:223-233`, without the renderer.
inline void TextButtonClass::Set_Text(char const * text, bool resize)
{
	String = text;
	Flag_To_Redraw();
	if (resize && String) {
		Width = String_Pixel_Width(String)+8;
		Height = FontHeight + FontYSpacing + 2;
	}
}

// `TEXTBTN.CPP:254-259`.
inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != -1) {
		Set_Text(Text_String(text), resize);
	}
}

#endif
