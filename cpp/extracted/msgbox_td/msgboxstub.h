#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `TIBERIANDAWN/MSGBOX.CPP` needs from the object model -- the
// Tiberian Dawn copy.
//
// `TIBERIANDAWN/MSGBOX.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model (and `msgbox.h`, which includes `jshell.h`). Measured:
// the unit is 211 own live lines -- `CCMessageBox::Process(const char *)` plus
// the two delegating overloads -- and the `*Class` names it reaches are
// `CCMessageBox` (the module), `TextButtonClass` (the buttons),
// `ControlClass`/`ToggleClass`/`GadgetClass` (its bases), `GraphicBufferClass`
// (the saved screen) and `CountDownTimerClass` (the no-button delay).
//
// The gadget bases are de-virtualised here with `LinkClass` flattened into
// `GadgetClass`, the way `confdlgstub.h` does for the confirmation dialog:
//
//   * `GadgetClass` -- the constructor, `Add` (`LINK.CPP:280-305`),
//     `Draw_All` (`GADGET.CPP`), the scripted `Input` source in place of the
//     game input loop, `Draw_Me`, `Flag_To_Redraw` and `Sticky_Process`,
//     bodies verbatim where they are this unit's path.
//   * `ControlClass` -- the constructor and `Action` (`CONTROL.CPP:107-131`).
//   * `ToggleClass` -- the constructor and `Turn_On`/`Turn_Off`
//     (`TOGGLE.CPP:62-68,86-112`), bodies verbatim.
//   * `TextButtonClass` -- the string constructor and `Draw_Me`
//     (`TEXTBTN.CPP:65-83`), reduced to its state.
//
// The display, the screen save and the timer are not this unit's arithmetic:
// `GraphicBufferClass`, `Dialog_Box`, `Draw_Caption`, `Fancy_Text_Print`,
// `Format_Window_String`, `Set_Logic_Page`, `Hide_Mouse`, `Show_Mouse`,
// `Call_Back`, `Keyboard::Clear`, `Buffer_To_Page` and `CountDownTimerClass`
// are declared here and defined in `msgboxstub.cpp`, which is the second
// translated TU.
//
// The shipped values are read off the Tiberian Dawn headers:
//
//   * `TXT_NONE` 0, `TXT_OK` 37 (`CONQUER.H:16,53`);
//   * `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100,
//     `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1901,1906,1910,1914`);
//   * `KN_LEFT` 0x1004, `KN_RIGHT` 0x1006, `KN_RETURN` 0x100D,
//     `KN_ESC` 0x101B (`WIN32LIB/KEYBOARD.H`);
//   * `CC_GREEN` 3 (`DEFINES.H:2810`, `GREEN` in `WWSTD.H`);
//   * `TICKS_PER_SECOND` 15 (`DEFINES.H:2146`).
#ifndef MSGBOXSTUB_H
#define MSGBOXSTUB_H

#include <ctype.h>
#include <stdint.h>
#include <string.h>

/* `COMPAT.H`: the shipped boolean spellings. */
#define TRUE 1
#define FALSE 0
typedef int BOOL;

/* `COMPAT.H:41`: `#define KeyNumType int`. */
typedef int KeyNumType;

/* `WIN32LIB/KEYBOARD.H:530,655`. */
#define KN_NONE   0x0000
#define KN_LEFT   0x1004
#define KN_RIGHT  0x1006
#define KN_ESC    0x101B
#define KN_RETURN 0x100D
#define KN_BUTTON 0x8000

/* `GADGET.H:100-104`'s `FlagEnum`, the bits this unit passes. */
#define LEFTPRESS   0x0001
#define LEFTHELD    0x0002
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `DEFINES.H:1895-1914`'s `TextPrintType`, narrowed to the flags named. */
typedef unsigned short TextPrintType;
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_CENTER       0x0100
#define TPF_USE_GRAD_PAL 0x4000

/* `CONQUER.H:16,53`. */
#define TXT_NONE 0
#define TXT_OK   37

char const * Text_String(int text);

/* The shipped two-argument extremum (`DEFINES.H`). */
#define MAX(a,b) (((a) > (b)) ? (a) : (b))

/* `DEFINES.H:2810` (`GREEN` is `WWSTD.H`'s 3). */
#define CC_GREEN 3
#define TBLACK   0

/* `DEFINES.H:2146`: the countdown length is `TICKS_PER_SECOND * 4`. */
#define TICKS_PER_SECOND 15

/* `WIN32LIB/TIMER.H:59-62`: the two base timers, narrowed to `BT_SYSTEM`. */
enum BaseTimerEnum {
	BT_SYSTEM = 0,
	BT_USER = 1
};

/* `BIGCHECK.H`'s screen slot; only the restore flag is read. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern SurfaceMonitorClass AllSurfaces;

/* `WIN32LIB/GBUFFER.H:229`'s buffer, narrowed to the calls this unit makes:
** the saved-screen `Blit`, `To_Buffer`, `Lock`/`Unlock` and the size. The
** bodies live in `msgboxstub.cpp`. */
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

/* `FUNCTION.H`'s save/restore helpers. */
void Buffer_To_Page(int x, int y, int w, int h, void * buffer,
	GraphicBufferClass * page);

/* `WIN32LIB/MOUSE.H`. */
void Hide_Mouse(void);
void Show_Mouse(void);

/* `FUNCTION.H`'s window layer and text. */
void Set_Logic_Page(GraphicBufferClass & page);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Fancy_Text_Print(int text, int x, int y, int fore, int back,
	TextPrintType flags);
void Fancy_Text_Print(char const * text, int x, int y, int fore, int back,
	TextPrintType flags);
void Format_Window_String(char * text, int maxw, int & w, int & h);
void Call_Back(void);

/* `WIN32LIB/KEYBOARD.H`'s key flush, the shipped `Keyboard::Clear()`. */
class Keyboard {
	public:
		static void Clear(void);
};

/* `WIN32LIB/TIMER.H:97-121`'s countdown, reduced to the calls this unit makes.
** The clock is the harness's tick counter, not the unit's arithmetic. */
class CountDownTimerClass {
	public:
		CountDownTimerClass(BaseTimerEnum timer, long long set, int on = FALSE);
		CountDownTimerClass(BaseTimerEnum timer = BT_SYSTEM, int on = FALSE);

		cnc_long Set(cnc_long set, BOOL start = TRUE);
		cnc_long Start(void);
		cnc_long Time(void);

	protected:
		cnc_long DelayTime;
		cnc_long Accumulated;
};

/* `FUNCTION.H`'s font measurements, read off `WWSTD.CPP`'s fixed shim. */
extern int FontHeight;
extern int FontYSpacing;
extern int FontXSpacing;

int String_Pixel_Width(char const * text);

/* The differential recorders (`msgboxstub.cpp` for C++, the crate for Rust). */
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_TextPrint(int which, int x, int y, int fore, int back);
void CNC_Record_FormatWindowString(char const * text, int maxw);
void CNC_Record_Input(int key);
void CNC_Record_Add(int this_id, int list_id);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew);
void CNC_Record_TurnOn(int id);
void CNC_Record_TurnOff(int id);
void CNC_Record_KeyboardClear(void);
void CNC_Record_Blit(int from, int to);
void CNC_Record_BufferSave(int x, int y, int w, int h);
void CNC_Record_BufferRestore(int x, int y, int w, int h);
KeyNumType CNC_Next_Input(void);

/* `LINK.H`'s list node and `GADGET.CPP:101-117`'s constructor, flattened. */
class ControlClass;

class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky = false);

		/* `LINK.CPP:280-305`, body verbatim.
		** `GADGET.CPP`'s list walk. */
		GadgetClass & Add(GadgetClass & list);
		void Draw_All(bool forced = true);
		/* The scripted key source stands in for the shipped input loop. */
		KeyNumType Input(void);
		GadgetClass * Get_Next(void) const { return Next; }
		virtual void Flag_To_Redraw(void);
		virtual int Draw_Me(int forced = false);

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

/* `LINK.CPP:44-55`'s constructor, body verbatim. */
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

/* `LINK.CPP:280-305`, body verbatim, with the head returned by `Add`. */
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

/* `GADGET.CPP`'s `Draw_All`: visit every gadget in list order. */
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Record_DrawAll(forced);

	GadgetClass * gadget = this;

	while (gadget != 0) {
		int redrew = gadget->Draw_Me(forced ? 1 : 0);
		CNC_Record_DrawVisit((int)gadget->CNC_Kind, (int)gadget->CNC_ID,
			gadget->X, gadget->Y, gadget->Width, gadget->Height, redrew);
		gadget = gadget->Get_Next();
	}
}

/* The shipped `GadgetClass::Input` loop is replaced by a scripted source: the
** list is probed through `Draw_Me` exactly as the harness drives it, and the
** key comes from the harness's queue. */
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return (key);
}

/* `GADGET.CPP:383-391`, body verbatim. */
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

/* `TEXTBTN.CPP:65-83`, reduced to the state (the shipped `-1` resize path is
** never taken: `Process` always passes a width). */
inline TextButtonClass::TextButtonClass(unsigned id, char const * text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	IsBlackBorder(blackborder),
	String(text)
{
	PrintFlags = style;

	if (w == -1 || h == -1) {
		Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, PrintFlags);
		if (w == -1) {
			Width = String_Pixel_Width(String) + 8;
		}
		if (h == -1) {
			Height = FontHeight + FontYSpacing + 2;
		}
	}

	CNC_Kind = 3;
}

/* `TEXTBTN.CPP`'s `Draw_Me`, reduced to the flag gate the dialog needs. */
inline int TextButtonClass::Draw_Me(int forced)
{
	return (GadgetClass::Draw_Me(forced));
}

#endif
