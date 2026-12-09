// The closure `visudlg.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/VISUDLG.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 264 own live lines, and its
// two definitions are `VisualControlsClass::Init` and
// `VisualControlsClass::Process`. The dialog builds two text buttons, four
// sliders, a catch-all gadget and a background control, then loops over the
// shipped input switch.
//
// The reached classes are `TextButtonClass`, `SliderClass`, `GadgetClass` and
// `ControlClass` -- the four gadget types the dialog constructs or links --
// plus `OptionsClass`, the four visual settings it seeds and stores. The bases
// are de-virtualised here, the way `sliderstub.h` de-virtualises
// `GaugeClass`/`ControlClass` and `descdlgstub.h` de-virtualises
// `TextButtonClass`:
//
//   * `GadgetClass` -- `LinkClass` is flattened into it (only `Next`/`Prev`,
//     `Get_Next` and `Add_Tail` are reached), and the shipped constructor
//     (`GADGET.CPP:101-117`), `Add_Tail` (`LINK.CPP:338-355`), `Draw_All`
//     (`GADGET.CPP:448-458`), `Draw_Me` (`GADGET.CPP:383-391`) and
//     `Flag_To_Redraw` (`GADGET.CPP:668-671`) bodies are verbatim.
//     `Input` is replaced by the scripted key source `CNC_Next_Input`, the
//     same closure the sibling description dialog uses.
//   * `ControlClass` -- the constructor (`CONTROL.CPP:70-74`). `Peer` is not
//     part of the reached closure: the dialog never calls `Make_Peer`, and
//     this reduced `Draw_Me` is the gadget gate. `ControlClass::Draw_Me` is
//     therefore the base gate; no derived gadget in this closure overrides it.
//   * `ToggleClass` -- the constructor (`TOGGLE.CPP:62-67`), `Turn_On`
//     (`:86-92`) and `Turn_Off` (`:108-114`), bodies verbatim.
//   * `TextButtonClass` -- the int-text constructor (`TEXTBTN.CPP:136-158`)
//     and `Set_Text(int)` (`:254-259`), bodies verbatim apart from the
//     `-1` width/height font fixtures. Its `-1` width branch measures the
//     text: `String_Pixel_Width` and the font heights are fixed shims in
//     `visudlgstub.cpp`, so the buttons' `Width` -- which the dialog's own
//     formulas consume -- is deterministic without a font.
//   * `GaugeClass` -- the constructor and `Set_Maximum`/`Set_Value`/`Get_Value`
//     (`GAUGE.CPP:63-160`), bodies verbatim. The shipped one-bit fields are
//     plain `unsigned` here: the reached code reads and writes them as
//     booleans only.
//   * `SliderClass` -- the constructor, `Set_Thumb_Size`, `Set_Value`,
//     `Recalc_Thumb` and `Bump` (`SLIDER.CPP:62-300`), bodies verbatim. The
//     four dialog sliders all take the default `belong_to_list = false`; the
//     shipped constructor would then allocate two `ShapeButtonClass` display
//     peers. That allocation is display state the closure does not carry, so
//     the shipped coordinates of the two shape images are recorded instead
//     (`CNC_Record_SliderShape`) and no gadget is allocated.
//   * `OptionsClass` -- the four settings and the eight accessors
//     (`OPTIONS.CPP:251-419`), bodies verbatim. `Adjust_Palette`'s shipped
//     body is inside `#if (0)` (`OPTIONS.CPP:432-...`), so it is empty; the
//     palette `Set` call is guarded by `InMainLoop`, which is false in the
//     menu this dialog runs in.
//
// Pixel arithmetic is the shipped assembly, transcribed in `sliderstub.h`'s
// style: `Cardinal_To_Fixed` is `(cardinal << 8) / base`, 0xFFFF when `base`
// is zero; `Fixed_To_Cardinal` is `(base * fixed + 0x80) >> 8`, 0xFFFF when
// the high byte of the product is set. `Bound` is `JSHELL.H`'s compare/swap
// sequence.
//
// The display and input surface is not this unit's arithmetic. The window
// layer, the text lookup and `AllSurfaces`/`GameToPlay` are declared here and
// defined in `visudlgstub.cpp` for the C++ side and in `rust/cnc_visudlg_td`
// for Rust, so the differential harness sees every call without a screen.
//
// Shipped values pinned here, from the **Tiberian Dawn** headers: the button
// ids 1..6 and geometry (`VISUDLG.H:41-62`); `TXT_*` (`CONQUER.H:75-95,230`);
// `TPF_*` (`DEFINES.H:1901-1914`); `TBLACK` 0 and `GREEN` 3
// (`WIN32LIB/WWSTD.H:203-216`); `CC_GREEN` (`DEFINES.H:2810`); the key codes
// `VK_*|0x1000` and `KN_BUTTON` 0x8000 (`WIN32LIB/KEYBOARD.H:42,131-158,575,
// 592,597,599,604,637`).
#ifndef VISUDLGSTUB_H
#define VISUDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

// The stub's boolean spellings, as the shipped unit uses them.
#define TRUE 1
#define FALSE 0

// `COMPAT.H:41`'s `KeyNumType`.
typedef int KeyNumType;

// `DEFINES.H:1898`'s `TextPrintType`.
typedef unsigned short TextPrintType;

// `WIN32LIB/KEYBOARD.H:42,131-158,575,592,597,599,604,637`.
#define KN_NONE   0
#define KN_RETURN 0x100D
#define KN_ESC    0x101B
#define KN_LEFT   0x1025
#define KN_UP     0x1026
#define KN_RIGHT  0x1027
#define KN_DOWN   0x1028
#define KN_BUTTON 0x8000

// `DEFINES.H:1901,1906,1911,1913,1914`.
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_RIGHT        0x0200
#define TPF_BRIGHT_COLOR 0x2000
#define TPF_USE_GRAD_PAL 0x4000

// `CONQUER.H:75,78,88,91,92,95,230`.
#define TXT_GAME_CONTROLS    59
#define TXT_VISUAL_CONTROLS  62
#define TXT_BRIGHTNESS       72
#define TXT_TINT             75
#define TXT_CONTRAST         76
#define TXT_COLOR            79
#define TXT_RESET_MENU      214

// `WIN32LIB/WWSTD.H:203-216`: `TBLACK` is the first enumerator and `GREEN`
// the fourth; `DEFINES.H:2810` names `CC_GREEN` as `GREEN`.
#define TBLACK   0
#define CC_GREEN 3

// `DEFINES.H:1758-1773`'s `BoxStyleEnum`, the Tiberian Dawn set.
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

// `SESSION.H:113-125`'s game-type enum, trimmed to the value the dialog
// compares (`GAME_NORMAL`) and the multiplayer values the harness scripts.
enum GameType {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_SKIRMISH,
	GAME_TEN,
	GAME_MPATH,
	GAME_GLYPHX_MULTIPLAYER
};

// The shipped two-argument extrema (`DEFINES.H`).
#define MIN(a,b) (((a) < (b)) ? (a) : (b))
#define MAX(a,b) (((a) > (b)) ? (a) : (b))

// The differential recorders (`visudlgstub.cpp` for C++, the crate for Rust).
void CNC_Record_LogicPage(int width, int height);
void CNC_Record_CallBack(void);
void CNC_Record_MainLoop(void);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_FancyText(int id, int x, int y, int fore, int back, int flags);
void CNC_Record_Input(int key);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_Option(int op, int value);
void CNC_Record_SliderCreate(int id, int x, int y, int w, int h, int belong);
void CNC_Record_SliderShape(int id, int plus_x, int plus_y, int minus_x,
	int minus_y);
void CNC_Record_SliderThumb(int id, int thumb, int thumb_size);
void CNC_Record_SliderValue(int id, int value, int changed);
void CNC_Record_SliderBump(int id, int up, int changed, int value);
void CNC_Record_TextButton(int id, int text, int style, int x, int y, int w,
	int h);
void CNC_Record_Toggle(int id, int is_on);
void CNC_Record_FlagToRedraw(int kind, int id);

// `WIN32LIB/GBUFFER.H:229`'s viewport, narrowed to the two dimensions the
// dialog reads.
class GraphicViewPortClass {
	public:
		GraphicViewPortClass(void) : Width(0), Height(0) {}
		GraphicViewPortClass(int width, int height)
			: Width(width)
			, Height(height)
		{}

		int Get_Width(void) const {return Width;}
		int Get_Height(void) const {return Height;}

		int Width;
		int Height;
};

// `WIN32LIB/MISC.H:105-127`'s surface monitor, narrowed to the one flag.
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern GraphicViewPortClass SeenBuff;
extern SurfaceMonitorClass AllSurfaces;

// `EXTERNS.H:216` and `GLOBALS.CPP:449`.
extern GameType GameToPlay;

// The palette pointers the options store hands to the (empty)
// `Adjust_Palette` body and to `Set_Palette` (`EXTERNS.H:191,200`); only their
// identity matters here.
extern unsigned char * OriginalPalette;
extern unsigned char * InGamePalette;
extern bool InMainLoop;
void Set_Palette(void * palette);

// `COORDA.ASM:71-91`, statement for statement.
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) {
		return (0xFFFFu);
	}
	return ((cardinal << 8) / base);
}

// `COORDA.ASM:94-118`, statement for statement.
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

// `JSHELL.H:188`'s clamped ordering; the `Bound` body is the shipped compare
// sequence, including its min/max swap.
inline int Bound(int original, int minval, int maxval)
{
	if (minval >= maxval) {
		int temp = minval;
		minval = maxval;
		maxval = temp;
	}
	if (original < minval) {
		return (minval);
	}
	if (original > maxval) {
		return (maxval);
	}
	return (original);
}

// `OPTIONS.CPP:251-419`, bodies verbatim apart from the recorders and the
// empty `Adjust_Palette`. The constructor is `OPTIONS.CPP`'s: every visual
// setting starts at 0x80.
class OptionsClass {
	public:
		OptionsClass(void)
			: Brightness(0x80)
			, Contrast(0x80)
			, Color(0x80)
			, Tint(0x80)
		{}

		void Set_Brightness(int brightness)
		{
			Brightness = 0x40 + Fixed_To_Cardinal(0x80, brightness);
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Color,
				Tint, Contrast);
			if (InMainLoop) {
				Set_Palette(InGamePalette);
			}
			CNC_Record_Option(4, Brightness);
		}
		int Get_Brightness(void) const
		{
			int value = Cardinal_To_Fixed(0x80, Brightness-0x40);
			CNC_Record_Option(0, value);
			return(value);
		}
		void Set_Color(int color)
		{
			Color = color;
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Color,
				Tint, Contrast);
			if (InMainLoop) {
				Set_Palette(InGamePalette);
			}
			CNC_Record_Option(5, Color);
		}
		int Get_Color(void) const
		{
			CNC_Record_Option(1, Color);
			return(Color);
		}
		void Set_Contrast(int contrast)
		{
			Contrast = 0x40 + Fixed_To_Cardinal(0x80, contrast);
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Color,
				Tint, Contrast);
			if (InMainLoop) {
				Set_Palette(InGamePalette);
			}
			CNC_Record_Option(6, Contrast);
		}
		int Get_Contrast(void) const
		{
			int value = Cardinal_To_Fixed(0x80, Contrast-0x40);
			CNC_Record_Option(2, value);
			return(value);
		}
		void Set_Tint(int tint)
		{
			Tint = tint;
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Color,
				Tint, Contrast);
			if (InMainLoop) {
				Set_Palette(InGamePalette);
			}
			CNC_Record_Option(7, Tint);
		}
		int Get_Tint(void) const
		{
			CNC_Record_Option(3, Tint);
			return(Tint);
		}

		unsigned char Brightness;
		unsigned char Volume;
		unsigned char ScoreVolume;
		unsigned char Contrast;
		unsigned char Color;
		unsigned char Tint;

	private:
		// `OPTIONS.CPP:432`: the shipped body is inside `#if (0)`, so the
		// function does nothing.
		void Adjust_Palette(void * oldpal, void * newpal,
			unsigned char brightness, unsigned char color, unsigned char tint,
			unsigned char contrast) const
		{
			(void)oldpal; (void)newpal; (void)brightness; (void)color;
			(void)tint; (void)contrast;
		}
};

extern OptionsClass Options;

// The window and display layer: declared here, recorded by the two sides.
void Set_Logic_Page(GraphicViewPortClass & page);
void Hide_Mouse(void);
void Show_Mouse(void);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);
bool Main_Loop(void);
void Call_Back(void);

// The font measurements the `TextButtonClass` `-1` branches use; both dialog
// buttons are measured through them.
int String_Pixel_Width(char const * text);
extern int FontHeight;
extern int FontYSpacing;

// The text resource lookup `TextButtonClass::Set_Text(int)` performs.
char const * Text_String(int text);

// The scripted key source that stands in for `GadgetClass::Input`.
KeyNumType CNC_Next_Input(void);

// The gadget list and its control bases, flattened to the closure.
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTHELD    = 0x0002,
			LEFTRELEASE = 0x0004,
			RIGHTPRESS  = 0x0010
		} FlagEnum;

		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);

		// `LINK.CPP:338-355` (LinkClass, flattened here).
		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Get_Next(void) const {return Next;}

		// `GADGET.CPP:448-458`.
		void Draw_All(bool forced=true);
		// The scripted key source stands in for the shipped input loop.
		KeyNumType Input(void);
		// `GADGET.CPP:383-391`.
		int Draw_Me(int forced=false);
		// `GADGET.CPP:668-671`.
		void Flag_To_Redraw(void);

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

		// `TOGGLE.CPP:86-92,108-114`.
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

		void Set_Text(int text);

		char const * String;
		unsigned PrintFlags;
		unsigned IsBlackBorder;
};

class GaugeClass : public ControlClass {
	public:
		GaugeClass(unsigned id, int x, int y, int w, int h);

		// `GAUGE.CPP:90-137`.
		int Set_Maximum(int value);
		int Set_Value(int value);
		int Get_Value(void) const {return CurValue;}

		unsigned IsColorized;
		unsigned HasThumb;
		unsigned IsHorizontal;
		int MaxValue;
		int CurValue;
		int ClickDiff;
};

class SliderClass : public GaugeClass {
	public:
		SliderClass(unsigned id, int x, int y, int w, int h,
			int belong_to_list=false);

		// `SLIDER.CPP:142-300`, bodies verbatim apart from the recorders.
		void Set_Thumb_Size(int value);
		int Set_Value(int value);
		int Bump(int up);

		unsigned BelongToList;
		int Thumb;
		int ThumbSize;
		int ThumbStart;

	private:
		void Recalc_Thumb(void);
};

// `GADGET.CPP:101-117`, body verbatim.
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

// `GADGET.CPP:448-458`, body verbatim over the flattened `Get_Next`.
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

inline void GadgetClass::Flag_To_Redraw(void)
{
	CNC_Record_FlagToRedraw((int)CNC_Kind, (int)CNC_ID);
	IsToRepaint = true;
}

// `CONTROL.CPP:70-74`.
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id)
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
	CNC_ID = id;
}

// `TOGGLE.CPP:86-92`.
inline void ToggleClass::Turn_On(void)
{
	CNC_Record_Toggle((int)CNC_ID, 1);
	IsOn = true;
	Flag_To_Redraw();
}

// `TOGGLE.CPP:108-114`.
inline void ToggleClass::Turn_Off(void)
{
	CNC_Record_Toggle((int)CNC_ID, 0);
	IsOn = false;
	Flag_To_Redraw();
}

// `TEXTBTN.CPP:136-158`, body verbatim apart from the `-1` font fixtures and
// the construction recorder.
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
	CNC_ID = id;
	CNC_Record_TextButton((int)id, text, (int)style, x, y, Width, Height);
}

// `TEXTBTN.CPP:254-259` (`Set_Text(int)` -> the `char const *` overload).
inline void TextButtonClass::Set_Text(int text)
{
	if (text != 0) {
		String = Text_String(text);
		Flag_To_Redraw();
	}
}

// `GAUGE.CPP:63-75`. The shipped body calls `Set_Maximum(255)` and
// `Set_Value(0)` before the constructor assigns the two fields; the closure
// zeroes them first so the recorder's changed flags do not depend on
// unspecified storage.
inline GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTHELD|LEFTPRESS|LEFTRELEASE, true)
{
	MaxValue = 0;
	CurValue = 0;
	Set_Maximum(255);
	Set_Value(0);

	HasThumb = true;
	IsHorizontal = (w > h);
	IsColorized = true;

	ClickDiff = 0;
}

// `GAUGE.CPP:90-101`.
inline int GaugeClass::Set_Maximum(int value)
{
	if (value != MaxValue) {
		MaxValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

// `GAUGE.CPP:124-137`.
inline int GaugeClass::Set_Value(int value)
{
	value = Bound(value, 0, MaxValue);
	if (value != CurValue) {
		CurValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

// `SLIDER.CPP:62-93`, with the display-only shape peers recorded instead of
// allocated.
inline SliderClass::SliderClass(unsigned id, int x, int y, int w, int h,
	int belong_to_list) :
	GaugeClass(id, x, y, w, h)
{
	CNC_Kind = 5;
	CNC_ID = id;
	CNC_Record_SliderCreate((int)id, x, y, w, h, belong_to_list);

	BelongToList = belong_to_list ? true : false;
	if (!BelongToList) {
		CNC_Record_SliderShape((int)id, X+Width+2, Y, X-6, Y);
	}

	Set_Thumb_Size(1);
	Recalc_Thumb();

	IsColorized = 0;
}

// `SLIDER.CPP:142-149`.
inline void SliderClass::Set_Thumb_Size(int value)
{
	Thumb = MIN(value, MaxValue);
	Thumb = MAX(Thumb, 1);
	Flag_To_Redraw();
	Recalc_Thumb();
	CNC_Record_SliderThumb((int)CNC_ID, Thumb, ThumbSize);
}

// `SLIDER.CPP:163-175`.
inline int SliderClass::Set_Value(int value)
{
	value = MIN(value, MaxValue-Thumb);

	int changed = GaugeClass::Set_Value(value);
	if (changed) {
		Recalc_Thumb();
	}
	CNC_Record_SliderValue((int)CNC_ID, CurValue, changed);
	return(changed);
}

// `SLIDER.CPP:187-196`.
inline void SliderClass::Recalc_Thumb(void)
{
	int length = IsHorizontal ? Width : Height;
	int size = Fixed_To_Cardinal(length, Cardinal_To_Fixed(MaxValue, Thumb));
	ThumbSize = MAX(size, 4);
	int start = Fixed_To_Cardinal(length, Cardinal_To_Fixed(MaxValue, CurValue));
	ThumbStart = MIN(start, length-ThumbSize);
}

// `SLIDER.CPP:275-282`.
inline int SliderClass::Bump(int up)
{
	int changed = up ? Set_Value(CurValue - Thumb) : Set_Value(CurValue + Thumb);
	CNC_Record_SliderBump((int)CNC_ID, up, changed, CurValue);
	return(changed);
}

#endif
