// The closure `descdlg.cpp` needs from the object model.
//
// `TIBERIANDAWN/DESCDLG.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model, plus its own `descdlg.h`. Measured: the unit is 68
// own live lines, and its only definition is `DescriptionClass::Process`.
//
// The dialog itself is plain: `DESCDLG.H:36-50` declares a class with no base,
// no fields and one member. Everything the live lines touch is the gadget list
// and the window layer around it. This stub supplies exactly that closure,
// de-virtualised the way the sibling `descdlg` stub does for Red Alert:
//
//   * `LinkClass` is flattened into `GadgetClass`: only `Next`/`Prev`,
//     `Get_Next` and `Add_Tail` are reached. `Add_Tail`'s body is
//     `LINK.CPP:338-355` verbatim (append *this* after the argument's tail).
//   * `GadgetClass`'s five-argument constructor is `GADGET.CPP` verbatim.
//     `Draw_Me` is `GADGET.CPP`'s flag gate verbatim; the dialog never draws a
//     specific gadget, it only forces the list (`Draw_All` verbatim,
//     non-virtual because every gadget in this closure shares the gate).
//     `Input` is replaced by a scripted key source (`CNC_Next_Input`) so the
//     switch in `Process` is observable.
//   * `ControlClass` is `CONTROL.CPP` (`GadgetClass(...)` + `ID` + `Peer`).
//   * `ToggleClass` is `TOGGLE.CPP:62-67` (`ControlClass(id, x, y, w, h,
//     LEFTPRESS|LEFTRELEASE, true)` + the three boolean flags).
//   * `TextButtonClass`'s int-text constructor is `TEXTBTN.CPP:140-158`
//     (`ToggleClass(id, x, y, w, h)`, `Set_Text(int)`, and the `-1` width
//     measurement). The measurement's inputs (`String_Pixel_Width`,
//     `FontHeight`, `FontYSpacing`) are not this unit's arithmetic; they are
//     declared here and supplied by the differential harness as fixed metric
//     shims, so `optionsbtn.Width` -- which the dialog's own formulas consume
//     -- is deterministic without a font.
//   * `EditClass`'s constructor is `EDIT.CPP:80-109`
//     (`ControlClass(id, x, y, w, h, LEFTPRESS)` + `Color = CC_GREEN` +
//     `Set_Text`). The dialog passes `w = EDIT_W = 180` explicitly, so the
//     edit's width is the shipped constant; its height is the shipped
//     `FontHeight + 2` (-1 branch).
//   * `strtrim` is `READLINE.CPP:29-55` (`strtrimcpp`, the body the shipped
//     `strtrim` declares in `READLINE.H:20`).
//
// The window layer, the font measurements, the text lookup and
// `AllSurfaces.SurfacesRestored` are declared, not supplied by the game:
// `Set_Window`, `Set_Logic_Page`, `Window_Hide_Mouse`, `Window_Box`,
// `Draw_Caption`, `Window_Show_Mouse` and `Call_Back` are recorders in
// `descdlgstub.cpp` for the C++ side and `rust/cnc_descdlg_td` for Rust.
//
// `CNC_Kind`/`CNC_ID` are observability fields, not shipped state: they label
// each gadget in the differential record so the two sides can be compared
// without sharing addresses.
//
// Shipped values pinned here, from the **Tiberian Dawn** headers (they differ
// from Red Alert): `WindowNumberType`'s `WINDOW_EDITOR` is 5
// (`DEFINES.H:2055-2068`); `BOXSTYLE_GREEN_BORDER` is 11
// (`DEFINES.H:1758-1773`); `TXT_OK` is 37, `TXT_CANCEL` 27 and
// `TXT_MISSION_DESCRIPTION` 217 (`CONQUER.H:43,53,233`); `TPF_6PT_GRAD` is 6
// (`DEFINES.H:1901`); `KN_RETURN = VK_RETURN|WWKEY_VK_BIT` is 0x100D,
// `KN_ESC = VK_ESCAPE|WWKEY_VK_BIT` is 0x101B and `KN_BUTTON` is 0x8000
// (`WIN32LIB/KEYBOARD.H:35-46,575,615,655`); `LEFTPRESS` is 1 and
// `RIGHTPRESS` 0x10 (`GADGET.H:100,104`).
#ifndef DESCDLGSTUB_H
#define DESCDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

// The stub's boolean spellings, as the shipped unit uses them.
#define TRUE 1
#define FALSE 0

// `WIN32LIB/KEYBOARD.H:35-46,575,615,655`; `KeyNumType` is `int`
// (`COMPAT.H:41`).
typedef int KeyNumType;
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

// `CONQUER.H:43,53,233`.
#define TXT_CANCEL              27
#define TXT_OK                  37
#define TXT_MISSION_DESCRIPTION 217

// `DEFINES.H:2055-2068`, sixth enumerator.
#define WINDOW_EDITOR 5

// The viewport's shipped `Get_Width`/`Get_Height` (`GBUFFER.H:520-545`) read
// the viewport's own size; the dialog asks `SeenBuff` for the display size.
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

// The color the edit's constructor passes to `Set_Color`
// (`WWSTD.H:201-216` ColorType `GREEN`, `DEFINES.H:2810`).
#define CC_GREEN 3

// The window and display layer: declared here, recorded by the two sides.
void Set_Window(int window, int x, int y, int w, int h);
void Set_Logic_Page(GraphicViewPortClass & page);
void Window_Hide_Mouse(int window);
void Window_Box(int window, BoxStyleEnum style);
void Draw_Caption(int id, int x, int y, int w);
void Window_Show_Mouse(void);
void Call_Back(void);
void strtrim(char * buffer);

// The font measurements `TextButtonClass`/`EditClass`'s `-1` branches use.
// They are not this unit's arithmetic; the harness supplies fixed shims.
int String_Pixel_Width(char const * text);
int Char_Pixel_Width(char c);
extern int FontHeight;
extern int FontYSpacing;
extern int FontXSpacing;

// The text resource lookup `TextButtonClass::Set_Text(int)` performs.
char const * Text_String(int text);

// `WWSTD.H`'s display surface globals, as the module uses them.
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass * LogicPage;

// The differential recorders (`descdlgstub.cpp` for C++, the crate for Rust).
void CNC_Record_SetWindow(int window, int x, int y, int w, int h);
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_Box(int window, int style);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_Input(int key);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_EditFocus(int id);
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

	protected:
		unsigned IsBlackBorder;
		char const * String;
		TextPrintType PrintFlags;
};

class EditClass : public ControlClass {
	public:
		typedef enum EditStyle {
			ALPHA = 0x0001,
			NUMERIC = 0x0002,
			MISC = 0x0004,
			UPPERCASE = 0x0008,
			ALPHANUMERIC = ALPHA|NUMERIC|MISC
		} EditStyle;

		EditClass(int id, char * text, int max_len, TextPrintType flags,
			int x, int y, int w=-1, int h=-1,
			EditStyle style=ALPHANUMERIC);

		void Set_Focus(void);
		void Set_Text(char * text, int max_len);

	protected:
		TextPrintType TextFlags;
		EditStyle EditFlags;
		char * String;
		int MaxLength;
		int Length;
		int Color;

	private:
		int IsReadOnly;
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

// `LINK.CPP:338-355`, with the recorder taking the snapshot a pointer compare
// would otherwise have to supply.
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

// `TEXTBTN.CPP:223-233`, without the renderer: only the text pointer, the
// redraw flag and the `-1` measurement are this closure's behaviour.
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

// `EDIT.CPP:80-109`; `RIGHTPRESS` is not part of the edit's flags, and the
// default style is `ALPHANUMERIC` = 7.
inline EditClass::EditClass(int id, char * text, int max_len,
	TextPrintType flags, int x, int y, int w, int h, EditStyle style) :
	ControlClass(id, x, y, w, h, LEFTPRESS),
	TextFlags(flags),
	EditFlags(style),
	String(text),
	Color(CC_GREEN)
{
	Set_Text(text, max_len);

	if (w == -1 || h == -1) {
		if (h == -1) {
			Height = FontHeight+2;
		}
		if (w == -1) {
			if (strlen(String) > 0) {
				Width = String_Pixel_Width(String) + 6;
			} else {
				Width = ((Char_Pixel_Width('X')+FontXSpacing) * (MaxLength+1)) + 2;
			}
		}
	}

	IsReadOnly = 0;
	CNC_Kind = 4;
}

// `GADGET.CPP`'s focus bookkeeping is global gadget state the closure does not
// carry, so only the observable call is recorded.
inline void EditClass::Set_Focus(void)
{
	CNC_Record_EditFocus((int)CNC_ID);
}

// `EDIT.CPP:127-133`.
inline void EditClass::Set_Text(char * text, int max_len)
{
	String = text;
	MaxLength = max_len-1;
	Length = strlen(String);
	Flag_To_Redraw();
}

#endif
