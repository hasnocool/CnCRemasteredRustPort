// The closure `visudlg.cpp` needs from the object model.
//
// `REDALERT/VISUDLG.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model, plus its own `visudlg.h`. Measured: the unit is 248 own
// live lines and its only definition is `VisualControlsClass::Process`
// (`VISUDLG.CPP:56-413`). The class is plain (`VISUDLG.H:39-70`): a private
// enum of geometry constants, no base and no fields.
//
// Everything the live lines touch is the gadget list, the slider gauge it
// builds and the options store it reads and writes. This stub supplies exactly
// that closure, de-virtualised the way `descdlgstub.h` de-virtualises the same
// gadget family:
//
//   * `LinkClass` is flattened into `GadgetClass`: only `Next`/`Prev`,
//     `Get_Next` and `Add_Tail` are reached. `Add_Tail`'s body is
//     `LINK.CPP:338-355` verbatim (append *this* after the argument's tail).
//   * `GadgetClass`'s five-argument constructor is `GADGET.CPP:101-117`
//     verbatim. `Draw_Me` is `GADGET.CPP:423-431` verbatim (the flag gate);
//     `Draw_All` is `GADGET.CPP:448-458` verbatim; `Input` is not this unit's
//     arithmetic, so the closure drives a scripted key source
//     (`CNC_Next_Input`) and records the key it returns.
//   * `ControlClass` is `CONTROL.CPP:71-75` (`GadgetClass(...)` + `ID`).
//   * `ToggleClass` is `TOGGLE.CPP:62-67` (`ControlClass(id, x, y, w, h,
//     LEFTPRESS|LEFTRELEASE, true)` + the three boolean flags), with
//     `Turn_On`/`Turn_Off` at `TOGGLE.CPP:86-92,108-114`.
//   * `TextButtonClass`'s int-text constructor is `TEXTBTN.CPP:140-158`
//     (`ToggleClass(id, x, y, w, h)`, `Set_Text(int)` and the `-1` width
//     measurement; both dialog buttons pass an explicit width, so the
//     measurement is a fixture here).
//   * `GaugeClass` is `GAUGE.CPP:62-76` (`ControlClass(id, x, y, w, h,
//     LEFTHELD|LEFTPRESS|LEFTRELEASE, true)`, maximum 255, value 0,
//     horizontal when `w > h`) with `Set_Maximum`/`Set_Value` at
//     `GAUGE.CPP:129-160`.
//   * `SliderClass` is `SLIDER.CPP:63-93` (`GaugeClass(id, x, y, w, h)`,
//     thumb size 1, `Recalc_Thumb`, one colour), with `Set_Thumb_Size`,
//     `Set_Value`, `Bump` and `Recalc_Thumb` from `SLIDER.CPP:157-316`
//     verbatim. `BelongToList` is true for all four dialog sliders, so the
//     shipped plus/minus `ShapeButtonClass` allocation is not reached.
//   * `fixed` is `FIXED.H`/`FIXED.CPP`, narrowed to the members the unit
//     uses: the `(int,int)` and `(int)` constructors, the copy constructor,
//     `operator unsigned`, the in-place and binary operators, and the
//     `_1_2`/`_1_4` constants. The `(int,int)` body is `FIXED.CPP:56-63`
//     verbatim; the operator bodies are `FIXED.H:120-136` verbatim.
//   * `OptionsClass`'s four getters and four setters are `OPTIONS.CPP:315-430`
//     verbatim, with `Adjust_Palette` (a palette rebuild the differential
//     cannot observe) reduced to a recorder no-op. The initial values are
//     `fixed::_1_2` (`OPTIONS.CPP:100-103`).
//   * `Session.Type` is `SESSION.H:118-127,519` with the shipped
//     `GAME_NORMAL`/`GAME_SKIRMISH` enumerators; `Main_Loop` is declared in
//     `FUNCTION.H:536` and `Call_Back` in `FUNCTION.H:540`. Both are scripted
//     here: the loop callback records, the main loop reports "continue".
//
// Shipped values pinned here: `RESFACTOR` is 1 on the non-WIN32 branch
// (`DEFINES.H:225`, the extraction compiles without `WIN32`, so the unit's
// `#ifdef WIN32` block is not part of this closure); `TBLACK` is the first
// `ColorType` enumerator (`WIN32LIB/wwstd.h:321-322`), so 0; `TPF_6PT_GRAD` 6,
// `TPF_NOSHADOW` 0x10, `TPF_TEXT` 22, `TPF_RIGHT` 0x200,
// `TPF_BRIGHT_COLOR` 0x2000, `TPF_CENTER` 0x0100 and
// `TPF_BUTTON = TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW` = 0x0116
// (`DEFINES.H:2860-2895`); `TXT_OK` 23, `TXT_VISUAL_CONTROLS` 44,
// `TXT_BRIGHTNESS` 51, `TXT_TINT` 54, `TXT_CONTRAST` 55, `TXT_COLOR` 58 and
// `TXT_RESET_MENU` 158 (`CONQUER.H:39,60,67,70,71,74,174`); `KN_ESC` 0x1B,
// `KN_RETURN` 0x0D, `KN_LEFT` 0x25, `KN_UP` 0x26, `KN_RIGHT` 0x27,
// `KN_DOWN` 0x28 and `KN_BUTTON` 0x8000 (`KEY.H:137,151,161-164,649`).
//
// `SeenBuff` is `GraphicBufferClass(320, 200)` (`GLOBALS.CPP:741`); its two
// dimensions are all the unit reads. `CNC_Kind`/`CNC_ID` are observability
// fields, not shipped state, so each gadget can be labelled in the record.
//
// The recorders are the differential surface: `visudlgstub.cpp` supplies them
// for the C++ side and `rust/cnc_visudlg` for the Rust side.
#ifndef VISUDLGSTUB_H
#define VISUDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

// `KEY.H:534`'s `KeyNumType`, narrowed to the values this unit compares.
typedef int KeyNumType;

// `DEFINES.H:2852`'s `TextPrintType`.
typedef unsigned short TextPrintType;

// `DEFINES.H:222-225`: the non-WIN32 branch, matching the extraction flags.
#define RESFACTOR 1

// `KEY.H:137,151,161-164,563,623,649`.
#define KN_RETURN 0x0D
#define KN_ESC    0x1B
#define KN_LEFT   0x25
#define KN_UP     0x26
#define KN_RIGHT  0x27
#define KN_DOWN   0x28
#define KN_BUTTON 0x8000

// `DEFINES.H:2860-2895`.
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_CENTER       0x0100
#define TPF_RIGHT        0x0200
#define TPF_BRIGHT_COLOR 0x2000
#define TPF_TEXT         (TPF_6PT_GRAD | TPF_NOSHADOW)
#define TPF_BUTTON       (TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW)

// `CONQUER.H:39,60,67,70,71,74,174`.
#define TXT_OK               23
#define TXT_VISUAL_CONTROLS  44
#define TXT_BRIGHTNESS       51
#define TXT_TINT             54
#define TXT_CONTRAST         55
#define TXT_COLOR            58
#define TXT_RESET_MENU       158

// `WIN32LIB/wwstd.h:321-322`.
#define TBLACK 0

// `SESSION.H:118-127`.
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

struct RemapControlType;

// `FIXED.H`/`FIXED.CPP`, narrowed to the members this unit reaches.
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		// The default constructor must not touch the data members in any way.
		fixed(void) {}

		// Copy constructor.
		fixed(fixed const & rvalue) {Raw = rvalue.Raw;}

		// `FIXED.CPP:56-63`, body verbatim.
		fixed(int numerator, int denominator)
		{
			if (denominator == 0) {
				Raw = 0U;
			} else {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION)
				                     / denominator);
			}
		}

		// Conversion constructor to get fixed point from integer.
		fixed(int value) {Raw = (unsigned int)value * PRECISION;}

		// Convert to integer when implicitly required.
		operator unsigned (void) const
		{
			return (unsigned)(((unsigned long long)Raw + (PRECISION >> 1)) / PRECISION);
		}

		// `FIXED.H:120-136`, bodies verbatim.
		fixed & operator *= (fixed const & rvalue)
		{
			Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw) / PRECISION);
			return (*this);
		}
		fixed & operator *= (int rvalue)
		{
			Raw *= (unsigned int)rvalue;
			return (*this);
		}
		fixed & operator /= (fixed const & rvalue)
		{
			if (rvalue.Raw != 0U && rvalue.Raw != PRECISION) {
				Raw = (unsigned int)((((unsigned long long)Raw * PRECISION)
				                      + (PRECISION >> 1)) / rvalue.Raw);
			}
			return (*this);
		}
		fixed & operator += (fixed const & rvalue)
		{
			Raw += rvalue.Raw;
			return (*this);
		}
		fixed & operator -= (fixed const & rvalue)
		{
			Raw -= rvalue.Raw;
			return (*this);
		}

		const fixed operator * (fixed const & rvalue) const {return fixed(*this) *= rvalue;}
		const int operator * (int rvalue) const {return fixed(*this) *= rvalue;}
		const fixed operator / (fixed const & rvalue) const {return fixed(*this) /= rvalue;}
		const fixed operator + (fixed const & rvalue) const {return fixed(*this) += rvalue;}
		const fixed operator - (fixed const & rvalue) const {return fixed(*this) -= rvalue;}

		// Observability only: the raw 16.16 bits, so the record compares the
		// exact shipped arithmetic rather than a rounded whole number.
		unsigned int Raw_Bits(void) const {return Raw;}

		static const fixed _1_2;
		static const fixed _1_4;

	private:
		unsigned int Raw;
};

// The differential recorders (`visudlgstub.cpp` for C++, the crate for Rust).
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_MainLoop(void);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_FancyText(int id, int x, int y, int back, int flags);
void CNC_Record_Input(int key);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_Option(int op, unsigned int raw);
void CNC_Record_SliderCreate(int id, int x, int y, int w, int h, int belong);
void CNC_Record_SliderThumb(int id, int thumb, int thumb_size);
void CNC_Record_SliderValue(int id, int value, int changed);
void CNC_Record_SliderBump(int id, int up, int changed, int value);
void CNC_Record_TextButton(int id, int text, int style, int x, int y, int w,
	int h);
void CNC_Record_Toggle(int id, int is_on);
void CNC_Record_FlagToRedraw(int kind, int id);

// The palette the shipped `Adjust_Palette` rebuilds; a rebuild is not this
// unit's arithmetic, so `Set` is a no-op here and the call is not recorded.
class PaletteClass
{
	public:
		void Set(void) {}
};

extern PaletteClass OriginalPalette;
extern PaletteClass InGamePalette;

// `OPTIONS.H:50-90`, narrowed to the four settings this unit touches.
class OptionsClass
{
	public:
		OptionsClass(void)
			: Brightness(fixed::_1_2)
			, Tint(fixed::_1_2)
			, Saturation(fixed::_1_2)
			, Contrast(fixed::_1_2)
		{}

		// `OPTIONS.CPP:315-430`, bodies verbatim apart from the recorder.
		void Set_Brightness(fixed brightness)
		{
			Brightness = fixed::_1_4 + (fixed::_1_2 * brightness);
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Saturation,
				Tint, Contrast);
			InGamePalette.Set();
			CNC_Record_Option(4, Brightness.Raw_Bits());
		}
		fixed Get_Brightness(void) const
		{
			fixed value = (Brightness - fixed::_1_4) / fixed::_1_2;
			CNC_Record_Option(0, value.Raw_Bits());
			return(value);
		}
		void Set_Saturation(fixed color)
		{
			Saturation = color;
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Saturation,
				Tint, Contrast);
			InGamePalette.Set();
			CNC_Record_Option(5, Saturation.Raw_Bits());
		}
		fixed Get_Saturation(void) const
		{
			CNC_Record_Option(1, Saturation.Raw_Bits());
			return(Saturation);
		}
		void Set_Contrast(fixed contrast)
		{
			Contrast = fixed::_1_4 + (fixed::_1_2 * contrast);
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Saturation,
				Tint, Contrast);
			InGamePalette.Set();
			CNC_Record_Option(6, Contrast.Raw_Bits());
		}
		fixed Get_Contrast(void) const
		{
			fixed value = (Contrast - fixed::_1_4) / fixed::_1_2;
			CNC_Record_Option(2, value.Raw_Bits());
			return(value);
		}
		void Set_Tint(fixed tint)
		{
			Tint = tint;
			Adjust_Palette(OriginalPalette, InGamePalette, Brightness, Saturation,
				Tint, Contrast);
			InGamePalette.Set();
			CNC_Record_Option(7, Tint.Raw_Bits());
		}
		fixed Get_Tint(void) const
		{
			CNC_Record_Option(3, Tint.Raw_Bits());
			return(Tint);
		}

		fixed Brightness;
		fixed Tint;
		fixed Saturation;
		fixed Contrast;

	private:
		void Adjust_Palette(PaletteClass const &, PaletteClass &, fixed, fixed,
			fixed, fixed) const {}
};

extern OptionsClass Options;

// `SESSION.H:519`'s `SessionClass`, narrowed to the one field the unit reads.
class SessionClass
{
	public:
		SessionClass(void) : Type(GAME_NORMAL) {}

		GameType Type;
};

extern SessionClass Session;

// `GLOBALS.CPP:741`: `SeenBuff(320, 200)`. Only the two dimensions are read.
class GraphicViewPortClass
{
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

extern GraphicViewPortClass SeenBuff;

// The window and display layer: declared here, recorded by the two sides.
void Set_Logic_Page(GraphicViewPortClass & page);
void Hide_Mouse(void);
void Show_Mouse(void);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Fancy_Text_Print(int text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag);

// The font measurements the `TextButtonClass` `-1` width branch uses; both
// dialog buttons pass an explicit width, so this is a compile fixture.
int String_Pixel_Width(char const * text);
extern int FontHeight;
extern int FontYSpacing;

// The text resource lookup `TextButtonClass::Set_Text(int)` performs.
char const * Text_String(int text);

// `FUNCTION.H:536,540`, scripted for the closure.
bool Main_Loop(void);
void Call_Back(void);

// The scripted key source that stands in for `GadgetClass::Input`.
KeyNumType CNC_Next_Input(void);



// The gadget list and its control bases, flattened to the closure.
class GadgetClass
{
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
		// `GADGET.CPP:423-431`.
		int Draw_Me(int forced=false);
		// `GADGET.CPP:713-716`.
		void Flag_To_Redraw(void);
		static RemapControlType * Get_Color_Scheme(void) {return ColorScheme;}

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

		static RemapControlType * ColorScheme;
};

class ControlClass : public GadgetClass
{
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		unsigned ID;
};

class ToggleClass : public ControlClass
{
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		// `TOGGLE.CPP:86-92,108-114`.
		void Turn_On(void);
		void Turn_Off(void);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

class TextButtonClass : public ToggleClass
{
	public:
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		void Set_Text(int text);

		char const * String;
		unsigned PrintFlags;
		unsigned IsBlackBorder;
};

class GaugeClass : public ControlClass
{
	public:
		GaugeClass(unsigned id, int x, int y, int w, int h);

		// `GAUGE.CPP:129-160`.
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

class SliderClass : public GaugeClass
{
	public:
		SliderClass(unsigned id, int x, int y, int w, int h,
			int belong_to_list=false);

		// `SLIDER.CPP:157-316`, bodies verbatim apart from the recorders.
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

// `CONTROL.CPP:71-75`.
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

// `TEXTBTN.CPP:140-158`, body verbatim apart from the `-1` font fixtures and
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
	if (text != -1) {
		String = Text_String(text);
		Flag_To_Redraw();
	}
}

// `GAUGE.CPP:62-76`.
inline GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTHELD|LEFTPRESS|LEFTRELEASE, true)
{
	// The shipped `GAUGE.CPP:63-64` calls `Set_Maximum(255)`/`Set_Value(0)`
	// before either member is assigned; on the shipped targets the allocation
	// happens to be zeroed. The closure zeroes them explicitly so the
	// recorder's changed flags are deterministic; the resulting state is the
	// shipped maximum 255 and value 0 either way.
	MaxValue = 0;
	CurValue = 0;
	Set_Maximum(255);
	Set_Value(0);

	HasThumb = true;
	IsHorizontal = (w > h);
	IsColorized = true;

	ClickDiff = 0;
}

// `GAUGE.CPP:129-136`.
inline int GaugeClass::Set_Maximum(int value)
{
	if (value != MaxValue) {
		MaxValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

// `GAUGE.CPP:145-160`.
inline int GaugeClass::Set_Value(int value)
{
	value = value < 0 ? 0 : (value > MaxValue ? MaxValue : value);
	if (value != CurValue) {
		CurValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

// `SLIDER.CPP:63-93`.
inline SliderClass::SliderClass(unsigned id, int x, int y, int w, int h,
	int belong_to_list) :
	GaugeClass(id, x, y, w, h)
{
	CNC_Kind = 5;
	CNC_ID = id;
	CNC_Record_SliderCreate((int)id, x, y, w, h, belong_to_list);

	BelongToList = belong_to_list ? true : false;

	// The shipped plus/minus `ShapeButtonClass` allocation is display state
	// that this closure does not carry; all four dialog sliders belong to a
	// list, so the branches are not reached.
	Set_Thumb_Size(1);
	Recalc_Thumb();

	IsColorized = 0;
}

// `SLIDER.CPP:157-163`.
inline void SliderClass::Set_Thumb_Size(int value)
{
	Thumb = value < MaxValue ? value : MaxValue;
	Thumb = Thumb > 1 ? Thumb : 1;
	Flag_To_Redraw();
	Recalc_Thumb();
	CNC_Record_SliderThumb((int)CNC_ID, Thumb, ThumbSize);
}

// `SLIDER.CPP:178-189`.
inline int SliderClass::Set_Value(int value)
{
	value = value < (MaxValue-Thumb) ? value : (MaxValue-Thumb);

	int changed = GaugeClass::Set_Value(value);
	if (changed) {
		Recalc_Thumb();
	}
	CNC_Record_SliderValue((int)CNC_ID, CurValue, changed);
	return(changed);
}

// `SLIDER.CPP:202-213`.
inline void SliderClass::Recalc_Thumb(void)
{
	int length = IsHorizontal ? Width : Height;
	int size = length * fixed(Thumb, MaxValue);
	ThumbSize = size > 4 ? size : 4;
	int start = length * fixed(CurValue, MaxValue);
	ThumbStart = start < (length-ThumbSize) ? start : (length-ThumbSize);
}

// `SLIDER.CPP:292-300`.
inline int SliderClass::Bump(int up)
{
	int changed = up ? Set_Value(CurValue - Thumb) : Set_Value(CurValue + Thumb);
	CNC_Record_SliderBump((int)CNC_ID, up, changed, CurValue);
	return(changed);
}

#endif
