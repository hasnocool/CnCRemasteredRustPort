// The closure `REDALERT/MSGBOX.CPP` needs from the object model -- the Red
// Alert copy.
//
// `REDALERT/MSGBOX.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model, and `msgbox.h` includes `jshell.h`. Measured: the unit is
// 232 own live lines -- `WWMessageBox::Process(const char *)` plus the two
// delegating overloads -- and the `*Class` names it reaches are
// `WWMessageBox` (the module), `TextButtonClass` (the buttons),
// `ControlClass`/`ToggleClass`/`GadgetClass` (its bases), `GraphicBufferClass`
// (the saved screen) and `GadgetClass::Get_Color_Scheme`.
//
// The gadget bases are de-virtualised here with `LinkClass` flattened into
// `GadgetClass`, the way `confdlgstub.h` does for the confirmation dialog:
//
//   * `GadgetClass` -- the constructor, `Add` (`LINK.CPP`), `Draw_All`
//     (`GADGET.CPP:448-456`), `Extract_Gadget` (`GADGET.CPP:681-694`), the
//     scripted `Input` source in place of the game input loop, `Draw_Me`,
//     `Flag_To_Redraw`, `Sticky_Process` and the static color scheme
//     (`GADGET.H:157-158`).
//   * `ControlClass` -- the constructor and `Action` (`CONTROL.CPP:122-146`).
//   * `ToggleClass` -- the constructor and `Turn_On`/`Turn_Off`
//     (`TOGGLE.CPP:62-68,86-112`), bodies verbatim.
//   * `TextButtonClass` -- the string constructor and `Draw_Me`
//     (`TEXTBTN.CPP:72-91`), reduced to its state.
//
// The shipped values this unit names, read off the Red Alert headers:
//
//   * `RESFACTOR` 2 under `WIN32` (`DEFINES.H:220-225`);
//   * `TXT_NONE` 0, `TXT_OK` 23 (`CONQUER.H:16,39`);
//   * `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100,
//     `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:2860-2875`), `TPF_TEXT` 0x0016
//     and `TPF_BUTTON` 0x0116 (`DEFINES.H:2893,2895`);
//   * `KN_LEFT` 0x1004, `KN_RIGHT` 0x1006, `KN_RETURN` 0x100D,
//     `KN_ESC` 0x101B (`WIN32LIB/KEYBOARD.H`);
//   * `TBLACK` 0 (`WIN32LIB/WWSTD.H`).
//
// The display, the screen save and the keyboard are not this unit's
// arithmetic: `GraphicBufferClass`, `Dialog_Box`, `Draw_Caption`,
// `Fancy_Text_Print`, `Format_Window_String`, `Set_Logic_Page`, `Hide_Mouse`,
// `Show_Mouse`, `Call_Back`, `Keyboard`, `Buffer_To_Page` and the color scheme
// are declared here and defined in `msgboxstub.cpp`, which is the second
// translated TU.
#ifndef MSGBOXSTUB_H
#define MSGBOXSTUB_H

#include <ctype.h>
#include <stdint.h>
#include <string.h>

/* `COMPAT.H`: the shipped boolean spellings. */
#define TRUE 1
#define FALSE 0
typedef int BOOL;

/* `DEFINES.H:220-225`: the Win32 resolution factor. */
#define RESFACTOR 2

/* `COMPAT.H:41`: `#define KeyNumType int`. */
typedef int KeyNumType;

/* `WIN32LIB/KEYBOARD.H:530,655`. */
#define KN_NONE   0x0000
#define KN_LEFT   0x1004
#define KN_RIGHT  0x1006
#define KN_ESC    0x101B
#define KN_RETURN 0x100D
#define KN_BUTTON 0x8000

/* `GADGET.H`'s `FlagEnum`, the bits this unit passes. */
#define LEFTPRESS   0x0001
#define LEFTHELD    0x0002
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `DEFINES.H:2860-2875`'s `TextPrintType`, narrowed to the flags named. */
typedef unsigned short TextPrintType;
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_CENTER       0x0100
#define TPF_USE_GRAD_PAL 0x4000
#define TPF_TEXT   (TPF_6PT_GRAD|TPF_NOSHADOW)
#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)

/* `CONQUER.H:16,39`. */
#define TXT_NONE 0
#define TXT_OK   23

/* `WIN32LIB/WWSTD.H`. */
#define TBLACK 0

/* The shipped two-argument extremum (`DEFINES.H` / `WWSTD.H`). */
#define max(a,b) (((a) > (b)) ? (a) : (b))
#define MAX(a,b) (((a) > (b)) ? (a) : (b))

/* `DEFINES.H:3498-3512`'s `RemapControlType`, narrowed to the one field the
** dialog reads. `msgboxstub.cpp` owns the active scheme. */
struct RemapControlType {
	unsigned char Bright;
};

/* The shipped screen slot; only the restore flag is read. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern SurfaceMonitorClass AllSurfaces;

/* `WIN32LIB/GBUFFER.H`'s buffer, narrowed to the calls this unit makes. */
class GraphicBufferClass {
	public:
		GraphicBufferClass(void) {}
		GraphicBufferClass(int width, int height, void * buffer);
		int Get_Width(void);
		int Get_Height(void);
		void Blit(GraphicBufferClass & dest);
		void To_Buffer(int x, int y, int w, int h, void * buffer, int size);
		int Lock(void);
		void Unlock(void);
};

extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass VisiblePage;

void Buffer_To_Page(int x, int y, int w, int h, void * buffer,
	GraphicBufferClass * page);

void Hide_Mouse(void);
void Show_Mouse(void);

void Set_Logic_Page(GraphicBufferClass & page);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Fancy_Text_Print(char const * text, int x, int y,
	RemapControlType * fore, int back, TextPrintType flags);
int Format_Window_String(char * text, int maxw, int & w, int & h);
void Call_Back(void);

/* `WIN32LIB/KEYBOARD.H`'s key flush, the shipped `Keyboard->Clear()`.
** `EXTERNS.H:160` declares the global pointer. */
class KeyboardClass {
	public:
		void Clear(void);
};

extern KeyboardClass * Keyboard;

/* `FUNCTION.H`'s font measurements. */
extern int FontHeight;
extern int FontYSpacing;
extern int FontXSpacing;

int String_Pixel_Width(char const * text);

char const * Text_String(int text);

/* The differential recorders (`msgboxstub.cpp` for C++, the crate for Rust). */
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_TextPrint(int which, int x, int y);
void CNC_Record_FormatWindowString(int maxw, int lines, int w, int h);
void CNC_Record_Input(int key);
void CNC_Record_Add(int this_id, int list_id);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int id, int x, int y, int w, int h, int redrew,
	int pressed);
void CNC_Record_TurnOn(int id);
void CNC_Record_TurnOff(int id);
void CNC_Record_Extract(int id, int found);
void CNC_Record_KeyboardClear(void);
void CNC_Record_Blit(int from, int to);
void CNC_Record_BufferSave(int x, int y, int w, int h);
void CNC_Record_BufferRestore(int x, int y, int w, int h);
KeyNumType CNC_Next_Input(void);

/* `LINK.H`'s list node and `GADGET.CPP`'s constructor, flattened. */
class ControlClass;

class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky = false);

		GadgetClass & Add(GadgetClass & list);
		void Draw_All(bool forced = true);
		ControlClass * Extract_Gadget(unsigned id);
		KeyNumType Input(void);
		GadgetClass * Get_Next(void) const { return Next; }
		virtual void Flag_To_Redraw(void);
		virtual int Draw_Me(int forced = false);

		static RemapControlType * Get_Color_Scheme(void) { return (ColorScheme); }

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

		static GadgetClass * StuckOn;
		static RemapControlType * ColorScheme;
};

class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags = LEFTPRESS|RIGHTPRESS, int sticky = false);

		unsigned ID;

	protected:
		GadgetClass * Peer;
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
		TextButtonClass(unsigned id, char const * text, TextPrintType style,
			int x, int y, int w = -1, int h = -1, int blackborder = false);

		int Draw_Me(int forced = false);

		unsigned IsBlackBorder;
		char const * String;
		TextPrintType PrintFlags;
};

/* `LINK.CPP`'s constructor, body verbatim. */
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

	Next = 0;
	Prev = 0;
	CNC_Kind = 0;
	CNC_ID = 0;
}

/* `LINK.CPP`'s `Add`, body verbatim, with the head returned. */
inline GadgetClass & GadgetClass::Add(GadgetClass & list)
{
	CNC_Record_Add((int)CNC_ID, (int)list.CNC_ID);

	GadgetClass * ptr = list.Next;

	list.Next = this;
	Prev = &list;

	Next = ptr;
	if (ptr) {
		ptr->Prev = this;
	}

	GadgetClass * link = this;

	while (link->Prev) {
		link = link->Prev;
	}

	return (*link);
}

/* `GADGET.CPP:448-456`, body verbatim, plus the visit record. */
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Record_DrawAll(forced);

	GadgetClass * gadget = this;

	while (gadget != 0) {
		int redrew = gadget->Draw_Me(forced ? 1 : 0);
		/* The shipped walk only draws; the pressed state of a control is
		** read by the dialog, not here. */
		CNC_Record_DrawVisit((int)gadget->CNC_ID, gadget->X, gadget->Y,
			gadget->Width, gadget->Height, redrew, 0);
		gadget = gadget->Get_Next();
	}
}

/* `GADGET.CPP:681-694` with the shipped `Get_ID` virtual mirrored by `CNC_ID`
** (the control constructor sets it), and the lookup recorded. */
inline ControlClass * GadgetClass::Extract_Gadget(unsigned id)
{
	GadgetClass * g = this;

	if (id != 0) {
		while (g != 0) {
			if (g->CNC_ID == id) {
				CNC_Record_Extract((int)id, 1);
				return ((ControlClass *)g);
			}
			g = g->Get_Next();
		}
	}
	CNC_Record_Extract((int)id, 0);
	return (0);
}

/* The shipped `GadgetClass::Input` loop is replaced by a scripted source. */
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return (key);
}

/* `GADGET.CPP`'s draw gate, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return (true);
	}
	return (false);
}

/* `CONTROL.CPP:70-74`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
	CNC_Kind = 1;
	CNC_ID = id;
}

/* `TOGGLE.CPP:62-68`, body verbatim. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
	CNC_Kind = 2;
}

/* `TOGGLE.CPP:86-90`, body verbatim. */
inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	Flag_To_Redraw();
	CNC_Record_TurnOn((int)CNC_ID);
}

/* `TOGGLE.CPP:108-112`, body verbatim. */
inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	Flag_To_Redraw();
	CNC_Record_TurnOff((int)CNC_ID);
}

/* `TEXTBTN.CPP:72-91`, reduced to the state (the render call is the shipped
** comment, and `Process` always passes a width except for the third button). */
inline TextButtonClass::TextButtonClass(unsigned id, char const * text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	IsBlackBorder(blackborder),
	String(text)
{
	PrintFlags = style;

	if (w == -1 || h == -1) {
		if (w == -1) {
			Width = String_Pixel_Width(String) + 8;
		}
		if (h == -1) {
			Height = FontHeight + FontYSpacing + 2;
		}
	}

	CNC_Kind = 3;
}

/* `TEXTBTN.CPP`'s `Draw_Me`, reduced to the flag gate. */
inline int TextButtonClass::Draw_Me(int forced)
{
	return (GadgetClass::Draw_Me(forced));
}

#endif
