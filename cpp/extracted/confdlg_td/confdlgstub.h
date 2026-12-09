// The closure `TIBERIANDAWN/CONFDLG.CPP` needs from the object model.
//
// The live body is `ConfirmationClass::Process(int)` ->
// `return(Process(Text_String(text)))` (`CONFDLG.CPP:41-45`) and the full
// `ConfirmationClass::Process(char const *)` confirmation dialog
// (`CONFDLG.CPP:47-243`): `Format_Window_String`, `Dialog_Box`/`Draw_Caption`,
// `TextButtonClass` buttons via `Add_Tail`, the
// `KN_LEFT`/`KN_RIGHT`/`KN_ESC`/`KN_RETURN` switch and the scripted `Input`
// loop. `function.h` is routed at `confdlg.h`, which includes this stub
// right after its guard, so the gadget hierarchy never enters the
// translation.
//
// The gadget bodies are written inline here (the `descdlg_td` shape), so
// cpp2rust translates the constructors, `Add_Tail`, `Draw_All`, `Draw_Me`
// and `Input`; the recorders they call are defined in `confdlgstub.cpp` (C++)
// or in `rust/cnc_confdlg_td` (Rust), and the differential recorders carry the
// window layer, the text formatter, the fixed font metrics and the scripted
// key source.

#ifndef CONFDLGSTUB_H
#define CONFDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

// The stub's boolean spellings, as the shipped unit uses them.
#define TRUE 1
#define FALSE 0

// `COMPAT.H:41`, `WIN32LIB/KEYBOARD.H:35-46,575,615,655`.
typedef int KeyNumType;
#define KN_NONE   0x0000
#define KN_LEFT   0x1004
#define KN_RIGHT  0x1006
#define KN_ESC    0x101B
#define KN_RETURN 0x100D
#define KN_BUTTON 0x8000

// The sentinel the scripted key source consumes to simulate a DirectDraw
// surface restore between two input passes. It is never returned to `Process`;
// the source sets `AllSurfaces.SurfacesRestored` and returns an unknown key.
#define CNC_RESTORE_SURFACES_KEY 0x5EED

// `DEFINES.H:1901,1906,1910`.
typedef unsigned short TextPrintType;
#define TPF_CENTER   0x0100
#define TPF_NOSHADOW 0x0010
#define TPF_6PT_GRAD 0x0006
#define TPF_USE_GRAD_PAL 0x0200

// `CONQUER.H` — the confirmation dialog's strings.
#define TXT_NONE               0
#define TXT_YES                1
#define TXT_NO                 2
#define TXT_CONFIRMATION       217

// `DEFINES.H:1758-1773`, the Tiberian Dawn set.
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

// The shipped colour the text pass uses (`DEFINES.H` ColorType `GREEN`).
#define CC_GREEN 3

// `DEFINES.H:2055-2068`, sixth enumerator.
#define WINDOW_EDITOR 5

// The shipped game-mode enum's first value (`COMPAT.H` / `CONFCTLW.H`).
#define GAME_NORMAL 0
extern int GameToPlay;

// `WWSTD.H` colors.
#define TBLACK 0
#define TWHITE 1
#define TRED   2

// `WIN32LIB/MISC.H`'s viewport, as the module uses it.
struct GraphicViewPortClass {
	int Width;
	int Height;
	int Get_Width(void) { return Width; }
	int Get_Height(void) { return Height; }
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass * LogicPage;

// `WIN32LIB/MISC.H:105-127`.
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern SurfaceMonitorClass AllSurfaces;

// The font measurements the button widths are computed from. They are not
// this unit's arithmetic; the harness supplies fixed shims.
int String_Pixel_Width(char const * text);
int Char_Pixel_Width(char c);
extern int FontHeight;
extern int FontYSpacing;
extern int FontXSpacing;

// The text resource lookup `Text_String(int)` performs.
char const * Text_String(int text);

// The window/display/format layer: declared here, recorded by the two sides.
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Fancy_Text_Print(char const * text, int x, int y, int fore, int back,
	TextPrintType flags);
void Fancy_Text_Print(int text, int x, int y, int fore, int back,
	TextPrintType flags);
void Format_Window_String(char * text, int maxw, int &w, int &h);
void Set_Logic_Page(GraphicViewPortClass & page);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
int Main_Loop(void);
#define MAX(a, b) (((a) > (b)) ? (a) : (b))

// The differential recorders (`confdlgstub.cpp` for C++, the crate for Rust).
void CNC_Record_SetWindow(int window, int x, int y, int w, int h);
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_MainLoop(int done);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_Box(int window, int style);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_TextPrint(int which, int x, int y, int fore, int back);
void CNC_Record_FormatWindowString(char const * text, int maxw);
void CNC_Record_Input(int key);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_EditFocus(int id);
void CNC_Record_TurnOn(int id);
void CNC_Record_TurnOff(int id);
void CNC_Record_FlagToRedraw(int id);
KeyNumType CNC_Next_Input(void);

// The gadget list and its control bases, flattened to the closure.
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004,
			RIGHTPRESS  = 0x0010
		} FlagEnum;

		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);

		// `LINK.CPP:338-355` (LinkClass, flattened here).
		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Get_Next(void) const { return Next; }

		// `GADGET.CPP`'s `Draw_All`.
		void Draw_All(bool forced=true);
		// The scripted key source stands in for the shipped input loop.
		KeyNumType Input(void);
		// `GADGET.CPP`'s draw gate; every gadget here shares it.
		virtual int Draw_Me(int forced=false);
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
		void Turn_On(void);
		void Turn_Off(void);

	protected:
		unsigned IsBlackBorder;
		char const * String;
		TextPrintType PrintFlags;
};

// `GADGET.CPP`, body verbatim.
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

inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != -1) {
		Set_Text(Text_String(text), resize);
	}
}

// `TOGGLE.CPP:118-132`, without the renderer.
inline void TextButtonClass::Turn_On(void)
{
	IsOn = TRUE;
	IsPressed = FALSE;
	CNC_Record_TurnOn((int)CNC_ID);
}

inline void TextButtonClass::Turn_Off(void)
{
	IsOn = FALSE;
	IsPressed = FALSE;
	CNC_Record_TurnOff((int)CNC_ID);
}

#endif
