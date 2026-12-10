// The closure `REDALERT/SPECIAL.CPP` needs from the object model.
//
// The shipped unit includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`:
// 187 own live lines, and the `*Class` set is `EditClass`, `GadgetClass`,
// `PWEditClass`, `SliderClass`, `SpecialClass` and `TextButtonClass`.
//
// `Special_Dialog` itself is inside `#if (0)//PG`, so the live unit is:
//
//   * `SpecialClass::Init` -- the twelve flag assignments;
//   * `PWEditClass` / `PWEditClass::Draw_Text` -- the password-obscured edit
//     control;
//   * `Fetch_Password` -- the password prompt: the button list, the window
//     layer, the input switch and the static buffer;
//   * `Fetch_Difficulty` -- the difficulty slider prompt: the button list, the
//     slider value and the window layer.
//
// The gadget/control/edit surface is supplied here as a de-virtualised closure,
// the way `special_td` supplies its checkbox list:
//
//   * `GadgetClass` with the reached `LinkClass` list operations, the draw gate,
//     the scripted `Input`, `Set_Focus`/`Clear_Focus`/`Has_Focus`, and
//     `Get_Color_Scheme`;
//   * `ControlClass` (`CONTROL.CPP:71-76`) and `ToggleClass`
//     (`TOGGLE.CPP:62-68`);
//   * `TextButtonClass`'s int-text constructor (`TEXTBTN.CPP:140-158`) and a
//     recorder `Draw_Me`;
//   * `EditClass`'s constructor, `Set_Text`, `Set_Focus` and `Draw_Me`
//     (`EDIT.CPP:80-200,144-152,168-200,465-472`);
//   * `GaugeClass`/`SliderClass`'s value surface (`GAUGE.CPP:59-125`,
//     `SLIDER.CPP:63-120,134-188`), with the thumb geometry omitted because the
//     unit only reads `Get_Value()`.
//
// The window/display/font layers are recorders in `specialstub.cpp`; the
// differential harness drives both halves without a screen.
//
// Shipped values pinned here, from the Red Alert headers:
// `TXT_OK` 37, `TXT_CANCEL` 27, `TXT_NONE` 0, `TXT_DIFFICULTY` 472,
// `TXT_HARD` 470, `TXT_EASY` 469, `TXT_NORMAL` 471 (`CONQUER.H`);
// `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100,
// `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR` 0x2000,
// `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:2860-2875`); `TPF_BUTTON`
// 0x0116 (`DEFINES.H:2893`); `KN_RETURN` 0x0D, `KN_ESC` 0x1B,
// `KN_BUTTON` 0x8000, `BUTTON_FLAG` 0x8000; `LEFTPRESS` 1,
// `LEFTRELEASE` 4, `RIGHTPRESS` 0x10, `KEYBOARD` 0x100 (`GADGET.H:101-110`);
// `TBLACK` 0 (`WIN32LIB/wwstd.h`); `RESFACTOR` 2 (`DEFINES.H:222`);
// `PCOLOR_GREY` 6, `PCOLOR_DIALOG_BLUE` 10, `PCOLOR_COUNT` 11
// (`DEFINES.H:1227-1241`); `BOXSTYLE_BOX` 4 (`DEFINES.H:2651-2658`).
#ifndef SPECIALSTUB_H
#define SPECIALSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* The stub's boolean spellings, as the shipped unit uses them. */
#define TRUE 1
#define FALSE 0

#ifndef max
#define max(a,b) (((a) > (b)) ? (a) : (b))
#endif

/* `DEFINES.H:222`. */
#define RESFACTOR 2

/* `DEFINES.H:1894-1915`'s `TextPrintType` (`unsigned short`). */
typedef unsigned short TextPrintType;

/* `DEFINES.H:2860-2875`, the bits this unit tests or sets. */
enum {
	TPF_6PT_GRAD = 0x0006,
	TPF_NOSHADOW = 0x0010,
	TPF_DROPSHADOW = 0x0020,
	TPF_CENTER = 0x0100,
	TPF_RIGHT = 0x0200,
	TPF_MEDIUM_COLOR = 0x1000,
	TPF_BRIGHT_COLOR = 0x2000,
	TPF_USE_GRAD_PAL = 0x4000
};

/* `DEFINES.H:2893`. */
#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)

/* `WIN32LIB/wwstd.h`'s `ColorType`. */
#define TBLACK 0

/* `CONQUER.H`, the text ids this unit uses. */
#define TXT_NONE                 0
#define TXT_CANCEL               27
#define TXT_OK                   37
#define TXT_EASY                 469
#define TXT_HARD                 470
#define TXT_NORMAL               471
#define TXT_DIFFICULTY           472

/* `GADGET.H:99-110`'s `FlagEnum`, narrowed to the flags this unit reaches. */
enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010,
	KEYBOARD = 0x0100
};

/* `COMPAT.H:41`'s `KeyNumType` is an `int`. */
typedef int KeyNumType;
#define KN_NONE   0
#define KN_RETURN 0x0D
#define KN_ESC    0x1B
#define KN_BUTTON 0x8000

/* `MAPEDIT.H:163`. */
#define BUTTON_FLAG 0x8000

/* `DEFINES.H:2651-2658`. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_DIS_DOWN = 2,
	BOXSTYLE_DIS_RAISED = 3,
	BOXSTYLE_BOX = 4,
	BOXSTYLE_BORDER = 5,
	BOXSTYLE_COUNT = 6
};

/* `DEFINES.H:3498-3512`. */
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

/* `DEFINES.H:1227-1241`. */
enum PlayerColorType {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD = 0,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,
	PCOLOR_COUNT,
	PCOLOR_FIRST = 0,
	PCOLOR_LAST = PCOLOR_COUNT - 1
};

/* `DEFINES.H:1901-1915`'s `EditClass::EditStyle`. */
typedef enum EditStyle {
	ALPHA = 0x0001,
	NUMERIC = 0x0002,
	MISC = 0x0004,
	UPPERCASE = 0x0008,
	ALPHANUMERIC = (int)ALPHA|(int)NUMERIC|(int)MISC
} EditStyle;

inline EditStyle operator|(EditStyle a, EditStyle b)
{
	return static_cast<EditStyle>(static_cast<int>(a) | static_cast<int>(b));
}

/* The sentinel the scripted key source consumes to simulate a DirectDraw
** surface restore between two input passes. */
#define CNC_RESTORE_SURFACES_KEY 0x5EED

/* The differential event kinds. The layouts are repeated verbatim in
** `specialstub.cpp` and `rust/cnc_special/src/lib.rs`. */
enum CNC_Special_EventKind {
	CNC_EV_FILE_QUERY = 1,
	CNC_EV_GADGET = 3,
	CNC_EV_LINK = 4,
	CNC_EV_DRAW_ALL = 6,
	CNC_EV_VISIT = 7,
	CNC_EV_PRINT = 8,
	CNC_EV_WINDOW = 10,
	CNC_EV_INPUT = 11,
	CNC_EV_TEXT_STRING = 12,
	CNC_EV_INIT = 13,
	CNC_EV_FORMAT = 14,
	CNC_EV_SLIDER = 15
};

struct CNC_Special_Event {
	int Kind;
	int A;
	int B;
	int C;
	int D;
	int E;
	int F;
	int G;
	int H;
	int TextLength;
	char Text[192];
};

struct CNC_Special_Record {
	int Count;
	CNC_Special_Event Event[1024];
};

void CNC_Special_Push(int kind, int a, int b, int c, int d, int e, int f,
	int g, int h, void const *data, int length);

extern "C" const CNC_Special_Record *CNC_Special_Record_Get(void);
extern "C" void CNC_Special_Record_Reset(void);

/* The scripted inputs. */
KeyNumType CNC_Next_Input(void);
int CNC_Special_Font_Height(void);
int CNC_Special_Font_YSpacing(void);
int CNC_Special_Font_XSpacing(void);
int CNC_Special_Grad_Font(void);
int CNC_Special_Fine_Difficulty(void);
char const *Text_String(int text);
int String_Pixel_Width(char const *text);
int Char_Pixel_Width(char c);
void Format_Window_String(char *string, int maxlinelen, int &width, int &height);

/* The script setters the C++ half of the harness drives. */
void CNC_Input_Clear(void);
void CNC_Input_Add(int key);
void CNC_Font_Metrics_Set(int height, int yspacing, int xspacing);
void CNC_Grad_Font_Set(int value);
void CNC_Fine_Difficulty_Set(int value);
void CNC_Surfaces_Restored_Set(int value);
extern "C" void CNC_Special_Reset(void);

/* The `SpecialClass::Init` result, compared field by field by the harness. */
void CNC_Special_Init_Result(int out[12]);

/* The display surface and window layer. */
class GraphicViewPortClass;
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass *LogicPage;
extern RemapControlType CNC_ColorScheme;
extern RemapControlType ColorRemaps[PCOLOR_COUNT];
extern void const *FontPtr;
extern void const *GradFont6Ptr;
extern int FontHeight;
extern int FontYSpacing;
extern int FontXSpacing;

struct SurfaceMonitorClass {
	int SurfacesRestored;
};
extern SurfaceMonitorClass AllSurfaces;

class GraphicViewPortClass {
	public:
		int Width;
		int Height;

		int Get_Width(void) { return Width; }
		int Get_Height(void) { return Height; }
};

void Set_Logic_Page(GraphicViewPortClass &ptr);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Call_Back(void);
void Hide_Mouse(void);
void Show_Mouse(void);
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, bool decorative);
void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag, ...);
void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType *fore,
	unsigned back, TextPrintType flag, ...);
void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType *fore, unsigned back, TextPrintType flag,
	int width = -1, int const *tabs = 0);

/* `RULES.H`'s one reached field. */
class RuleClass {
	public:
		RuleClass(void) : IsFineDifficulty(false) {}
		bool IsFineDifficulty;
};
extern RuleClass Rule;

/* The gadget list and its control bases, flattened to the closure. */
class GadgetClass {
	public:
		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);

		GadgetClass & Add(GadgetClass & object);
		GadgetClass * Get_Next(void) const { return Next; }
		GadgetClass * Head_Of_List(void);

		void Draw_All(bool forced=true);
		virtual int Draw_Me(int forced=false);
		virtual KeyNumType Input(void);
		void Flag_To_Redraw(void) { IsToRepaint = true; }
		virtual void Set_Focus(void);
		virtual void Clear_Focus(void);
		virtual bool Has_Focus(void) { return IsFocused != 0; }

		static RemapControlType *Get_Color_Scheme(void)
			{ return(&CNC_ColorScheme); }

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
		unsigned IsFocused;

		GadgetClass *Next;
		GadgetClass *Prev;

		unsigned CNC_Kind;
};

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
	IsFocused = false;
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
}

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
	IsFocused = false;
	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
}

/* `LINK.CPP:269-306`, body verbatim. */
inline GadgetClass & GadgetClass::Add(GadgetClass & object)
{
	GadgetClass *ptr;

	ptr = object.Next;

	object.Next = this;
	Prev = &object;

	Next = ptr;
	if (ptr) {
		ptr->Prev = this;
	}

	CNC_Special_Push(CNC_EV_LINK, (int)CNC_Kind, (int)object.CNC_Kind, X, Y,
		Width, Height, 0, 0, NULL, 0);

	return(*Head_Of_List());
}

inline GadgetClass * GadgetClass::Head_Of_List(void)
{
	GadgetClass *link = this;
	while (link->Prev) {
		link = link->Prev;
	}
	return(link);
}

/* `GADGET.CPP:448-455`. */
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Special_Push(CNC_EV_DRAW_ALL, forced ? 1 : 0, 0, 0, 0, 0, 0, 0, 0,
		NULL, 0);

	GadgetClass *gadget = this;

	while (gadget != NULL) {
		int redrew = gadget->Draw_Me(forced);
		CNC_Special_Push(CNC_EV_VISIT, (int)gadget->CNC_Kind, 0,
			(int)gadget->X, (int)gadget->Y, (int)gadget->Width,
			(int)gadget->Height, redrew, (int)gadget->IsToRepaint, NULL, 0);
		gadget = gadget->Get_Next();
	}
}

/* `GADGET.CPP:423-431`. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* The scripted key source standing in for the shipped `Input` loop. */
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Special_Push(CNC_EV_INPUT, (int)key, 0, 0, 0, 0, 0, 0, 0, NULL, 0);
	return(key);
}

/* `GADGET.CPP:763-771` / `:775-790`, narrowed to one focused gadget. */
inline void GadgetClass::Set_Focus(void)
{
	Flags |= KEYBOARD;
	IsFocused = true;
}

inline void GadgetClass::Clear_Focus(void)
{
	Flags &= ~KEYBOARD;
	IsFocused = false;
}

/* `CONTROL.H:55`. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		unsigned ID;
};

/* `CONTROL.CPP:71-76`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = flags;
	IsToRepaint = false;
	IsSticky = sticky;
	IsDisabled = false;
	IsFocused = false;
	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}
	ID = id;
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 1;
}

/* `TOGGLE.H`. */
class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

/* `TOGGLE.CPP:62-68`. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
}

/* `TEXTBTN.H`. */
class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(void) : ToggleClass(0, 0, 0, 0, 0) {}
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		virtual int Draw_Me(int forced=false);
		void Set_Text(int text, bool resize=false);

		char const *String;
		TextPrintType PrintFlags;
		unsigned IsBlackBorder;
		int TextID;
};

/* `TEXTBTN.CPP:140-158`. */
inline TextButtonClass::TextButtonClass(unsigned id, int text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	String(0),
	IsBlackBorder(blackborder)
{
	PrintFlags = style;
	Set_Text(text);

	if (w == -1 || h == -1) {
		if (w == -1) {
			Width = String_Pixel_Width(String)+8;
		}
		if (h == -1) {
			Height = CNC_Special_Font_Height()+CNC_Special_Font_YSpacing()+2;
		}
	}

	CNC_Kind = 3;
	CNC_Special_Push(CNC_EV_GADGET, 3, (int)ID, X, Y, Width, Height, text, 0,
		NULL, 0);
}

/* `TEXTBTN.CPP:254-259`. */
inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != TXT_NONE) {
		TextID = text;
		String = Text_String(text);
		Flag_To_Redraw();
		if (resize && String) {
			Width = String_Pixel_Width(String)+8;
			Height = CNC_Special_Font_Height()+CNC_Special_Font_YSpacing()+2;
		}
	}
}

/* `TEXTBTN.CPP`'s draw gate; the paint is a recorder. */
inline int TextButtonClass::Draw_Me(int forced)
{
	if (GadgetClass::Draw_Me(forced)) {
		return(true);
	}
	return(false);
}

/* `EDIT.H`'s reached surface. */
class EditClass : public ControlClass {
	public:
		EditClass(int id, char *text, int max_len, TextPrintType flags,
			int x, int y, int w=-1, int h=-1, EditStyle style=ALPHANUMERIC);

		virtual void Set_Focus(void);
		virtual int Draw_Me(int forced);
		virtual void Set_Text(char *text, int max_len);
		char *Get_Text(void) { return String; }
		void Set_Color(RemapControlType *color) { Color = color; }

	protected:
		TextPrintType TextFlags;
		EditStyle EditFlags;
		char *String;
		int MaxLength;
		int Length;
		RemapControlType *Color;

		virtual void Draw_Background(void);
		virtual void Draw_Text(char const *text);
};

/* `EDIT.CPP:80-107`. */
inline EditClass::EditClass(int id, char *text, int max_len,
	TextPrintType flags, int x, int y, int w, int h, EditStyle style) :
	ControlClass(id, x, y, w, h, LEFTPRESS)
{
	String = text;
	TextFlags = (TextPrintType)(flags & ~(TPF_CENTER));
	EditFlags = style;
	Set_Text(text, max_len);
	Color = GadgetClass::Get_Color_Scheme();

	if (w == -1 || h == -1) {
		if (h == -1) {
			Height = CNC_Special_Font_Height()+1;
		}
		if (w == -1) {
			if (strlen(String) > 0) {
				Width = String_Pixel_Width(String) + 6;
			} else {
				Width = ((Char_Pixel_Width('X')+CNC_Special_Font_XSpacing())
					* (MaxLength+1)) + 2;
			}
		}
	}

	CNC_Kind = 6;
	CNC_Special_Push(CNC_EV_GADGET, 6, (int)ID, X, Y, Width, Height,
		(int)TextFlags, MaxLength, NULL, 0);
}

/* `EDIT.CPP:144-152`. */
inline void EditClass::Set_Text(char *text, int max_len)
{
	String = text;
	MaxLength = max_len-1;
	Length = strlen(String);
	Flag_To_Redraw();
}

/* `EDIT.CPP:465-472`. */
inline void EditClass::Set_Focus(void)
{
	Length = 0;
	if (String) {
		Length = strlen(String);
	}
	GadgetClass::Set_Focus();
}

/* `EDIT.CPP:168-200`, body verbatim. */
inline int EditClass::Draw_Me(int forced)
{
	if (ControlClass::Draw_Me(forced)) {
		if (LogicPage == &SeenBuff) {
			Conditional_Hide_Mouse(X, Y, X+Width, Y+Height);
		}

		Draw_Background();
		Draw_Text(String);

		if (LogicPage == &SeenBuff) {
			Conditional_Show_Mouse();
		}
		return(true);
	}
	return(false);
}

/* `EDIT.CPP:319-323`. */
inline void EditClass::Draw_Background(void)
{
	Draw_Box(X, Y, Width, Height, BOXSTYLE_BOX, true);
}

/* `EDIT.CPP:341-359`, the base renderer; the unit's `PWEditClass` override is
** the one this closure instantiates. */
inline void EditClass::Draw_Text(char const *text)
{
	TextPrintType flags;

	if (Has_Focus()) {
		flags = TPF_BRIGHT_COLOR;
	} else {
		flags = (TextPrintType)0;
	}

	Conquer_Clip_Text_Print(text, X+1, Y+1, Color, TBLACK,
		(TextPrintType)(TextFlags | flags), Width-2);
}

/* `GAUGE.H`'s value surface, the only part `Fetch_Difficulty` reads. */
class GaugeClass : public ControlClass {
	public:
		GaugeClass(unsigned id, int x, int y, int w, int h);

		virtual int Set_Maximum(int value);
		virtual int Set_Value(int value);
		virtual int Get_Value(void) const { return CurValue; }

		unsigned IsColorized;
		unsigned HasThumb;
		unsigned IsHorizontal;
		int MaxValue;
		int CurValue;
};

/* `GAUGE.CPP:59-71`. */
inline GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTHELD|LEFTPRESS|LEFTRELEASE, true)
{
	/* The shipped body reads MaxValue/CurValue before writing them; the
	** closure zeroes them so the seam is deterministic (the Rust side's
	** field initialisers do the same). */
	MaxValue = 0;
	CurValue = 0;
	Set_Maximum(255);
	Set_Value(0);
	HasThumb = true;
	IsHorizontal = (w > h);
	IsColorized = true;
	CNC_Kind = 7;
}

/* `GAUGE.CPP:90-100`. */
inline int GaugeClass::Set_Maximum(int value)
{
	if (value != MaxValue) {
		MaxValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

/* `GAUGE.CPP:117-128`. */
inline int GaugeClass::Set_Value(int value)
{
	if (value < 0) value = 0;
	if (value > MaxValue) value = MaxValue;
	if (value != CurValue) {
		CurValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

/* `SLIDER.H`'s value surface. */
class SliderClass : public GaugeClass {
	public:
		SliderClass(unsigned id, int x, int y, int w, int h,
			int belong_to_list=false);

		virtual int Set_Maximum(int value);
		virtual int Set_Value(int value);
};

/* `SLIDER.CPP:63-96`, with the plus/minus gadget construction omitted because
** `Fetch_Difficulty` passes `belong_to_list=true`. */
inline SliderClass::SliderClass(unsigned id, int x, int y, int w, int h,
	int belong_to_list) :
	GaugeClass(id, x, y, w, h)
{
	(void)belong_to_list;
	IsColorized = 0;
	CNC_Special_Push(CNC_EV_SLIDER, (int)ID, X, Y, Width, Height, 0, 0, 0,
		NULL, 0);
}

/* `SLIDER.CPP:134-142`. */
inline int SliderClass::Set_Maximum(int value)
{
	return(GaugeClass::Set_Maximum(value));
}

/* `SLIDER.CPP:178-188`. */
inline int SliderClass::Set_Value(int value)
{
	return(GaugeClass::Set_Value(value));
}

#endif
