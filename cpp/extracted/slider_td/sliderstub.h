// The closure `slider.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/SLIDER.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 150 own live lines -- the
// constructor, the destructor, `Set_Maximum`, `Set_Thumb_Size`, `Set_Value`,
// `Recalc_Thumb`, `Action`, `Bump`, `Step`, `Draw_Thumb`, `Draw_Me` and
// `Peer_To_Peer` -- and the `*Class` names it reaches are `SliderClass` (the
// module), `GaugeClass` (its base), `ControlClass` and `ShapeButtonClass`
// (base and peer gadgets), and `MixFileClass` (the shape-file lookup).
//
// The bases are de-virtualised here, the way `shapebtnstub.h` de-virtualises
// `ControlClass` and `checkboxstub.h` does `ToggleClass`:
//
//   * `GadgetClass` -- the constructor (`GADGET.CPP:101-117`), `Action`
//     (`GADGET.CPP:351-365`), `Draw_Me` (`GADGET.CPP:383-391`),
//     `Flag_To_Redraw` (`GADGET.CPP:668-671`) and `Sticky_Process`
//     (`GADGET.CPP:691-700`), bodies verbatim. `StuckOn` is the shipped
//     class-static (`GADGET.CPP:64`), defined in `sliderstub.cpp`.
//   * `ControlClass` -- the constructor (`CONTROL.CPP:70-74`), `Make_Peer`
//     (`CONTROL.CPP:145-148`) and `Action` (`CONTROL.CPP:107-131`), bodies
//     verbatim. The slider never calls `Make_Peer` on itself, so the shipped
//     `ControlClass::Draw_Me` reduces to the gadget flag gate; the `Peer`
//     pointer is kept because `Make_Peer` writes it on the two shape buttons.
//   * `GaugeClass` -- the constructor, `Set_Maximum`, `Set_Value`, `Draw_Me`,
//     `Action`, `Draw_Thumb`, `Pixel_To_Value` and `Value_To_Pixel`
//     (`GAUGE.CPP:63-437`), bodies verbatim. `Thumb_Pixels` is the shipped
//     inline (`GAUGE.H:54-56`); the slider overrides it in `slider.h`. The one
//     bit fields the shipped header packs are plain `unsigned` here: every one
//     is read and written as a boolean in the reached code.
//
// The two positive constants the shipped headers do not spell as header
// bodies:
//
//   * `BOXSTYLE_GREEN_DOWN`/`BOXSTYLE_GREEN_RAISED` are the seventh and eighth
//     `BoxStyleEnum` enumerators (`DEFINES.H:1758-1773`), 6 and 7.
//   * `CC_BRIGHT_GREEN` is `DEFINES.H:2818`'s 167; `GaugeClass::Draw_Me` names
//     it even though the slider clears `IsColorized` in its constructor.
//
// The pixel arithmetic is `COORDA.ASM`'s, statement for statement:
// `Cardinal_To_Fixed` is `(cardinal << 8) / base`, 0xFFFF when `base` is zero;
// `Fixed_To_Cardinal` is `(base * fixed + 0x80) >> 8`, 0xFFFF when the high
// byte of the product is set (`COORDA.ASM:71-118`).
//
// The display and input surface is not this unit's arithmetic. `LogicPage`,
// `SeenBuff`, `Conditional_Hide_Mouse`, `Conditional_Show_Mouse`, `Draw_Box`,
// `GraphicViewPortClass::Fill_Rect`, `Get_Mouse_X`/`Get_Mouse_Y`,
// `MixFileClass::Retrieve` and the shape-button list wiring are declared here
// and defined in `sliderstub.cpp`, which is the second translated TU, so the
// Rust side owns the same state and the differential harness sees every call
// without a screen.
#ifndef SLIDERSTUB_H
#define SLIDERSTUB_H

#include <stdint.h>

/* `COMPAT.H:41`: `#define KeyNumType int`. */
typedef int KeyNumType;

/* `GADGET.H:100-104`'s `FlagEnum`, the bits this unit names or passes. */
#define LEFTPRESS   0x0001
#define LEFTHELD    0x0002
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `WIN32LIB/KEYBOARD.H:530,655`. */
#define KN_NONE   0
#define KN_BUTTON 0x8000

/* The shipped two-argument extrema (`DEFINES.H`). */
#define MIN(a,b) (((a) < (b)) ? (a) : (b))
#define MAX(a,b) (((a) > (b)) ? (a) : (b))

/* `DEFINES.H:1758-1773`'s `BoxStyleEnum`, narrowed to the two this unit passes. */
enum BoxStyleEnum {
	BOXSTYLE_GREEN_DOWN = 6,
	BOXSTYLE_GREEN_RAISED = 7
};

/* `DEFINES.H:2818`'s `CC_BRIGHT_GREEN`; the reduced gauge path names it. */
#define CC_BRIGHT_GREEN 167

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the one call the
** reduced gauge path makes. The body lives in `sliderstub.cpp`. */
class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `EXTERNS.H:361`'s `LogicPage` pointer and the `SeenBuff` page it may point
** at; `sliderstub.cpp` defines both, and the harness compares their addresses. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117`. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

/* `FUNCTION.H:445`. */
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);

/* `JSHELL.H:188`'s clamped ordering; the `Bound` body is the shipped compare
** sequence, including its min/max swap. */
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

/* `COORDA.ASM:71-91`, statement for statement. */
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) {
		return (0xFFFFu);
	}
	return ((cardinal << 8) / base);
}

/* `COORDA.ASM:94-118`, statement for statement. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

class ShapeButtonClass;
class ControlClass;

/* `LINK.CPP`'s list wiring and `GADGET.CPP:101-117`'s constructor; the list
** machinery itself is not observable here, so `Add` is a recorder in
** `sliderstub.cpp`. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		virtual ~GadgetClass(void) {}

		virtual void Flag_To_Redraw(void);
		virtual int Draw_Me(int forced=false);
		virtual void Add(ControlClass & object);

		/* `GADGET.H:146-149`: absolute screen coordinates. */
		int X;
		int Y;
		int Width;
		int Height;

		/* `GADGET.H:220-223`: the recognised event bits. */
		unsigned Flags;

		/* `GADGET.H:203,214,228,247`: the shipped one-bit flags, full width. */
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		/* `GADGET.CPP:64`: the gadget the input system is stuck on. */
		static GadgetClass *StuckOn;

	protected:
		virtual void Sticky_Process(unsigned flags);
		virtual int Action(unsigned flags, KeyNumType & key);
};

/* `GADGET.CPP:101-117`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)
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
}

/* `GADGET.CPP:668-671`, body verbatim. */
inline void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `GADGET.CPP:383-391`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `GADGET.CPP:351-365`, body verbatim. */
inline int GadgetClass::Action(unsigned flags, KeyNumType &)
{
	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

/* `GADGET.CPP:691-700`, body verbatim. */
inline void GadgetClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `CONTROL.H:54`'s base, flattened to the closure. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		virtual void Make_Peer(GadgetClass & gadget);
		virtual int Draw_Me(int forced=false);

		unsigned ID;

	protected:
		virtual int Action(unsigned flags, KeyNumType & key);

		GadgetClass * Peer;
};

/* `CONTROL.CPP:70-74` + `GADGET.CPP:101-117`, body verbatim. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
	: GadgetClass(x, y, w, h, flags, sticky)
{
	ID = id;
	Peer = 0;
}

/* `CONTROL.CPP:193-199` with the slider's own `Peer` null (this unit never
** calls `Make_Peer` on the slider itself), reducing to the flag gate. */
inline int ControlClass::Draw_Me(int forced)
{
	return(GadgetClass::Draw_Me(forced));
}

/* `CONTROL.CPP:145-148`, body verbatim, plus the recorder `sliderstub.cpp`
** reads so the differential harness can observe the peer assignment. */
void CNC_Slider_Make_Peer(unsigned id, int x);

inline void ControlClass::Make_Peer(GadgetClass & gadget)
{
	Peer = &gadget;
	CNC_Slider_Make_Peer(ID, X);
}

/* `CONTROL.CPP:107-131` with the slider's own `Peer` null and
** `GADGET.CPP:351-365` inlined: the pseudo-key assignment, then the repaint
** flag and the sticky bookkeeping. */
inline int ControlClass::Action(unsigned flags, KeyNumType & key)
{
	if (flags) {
		if (ID) {
			key = (KeyNumType)(ID | KN_BUTTON);
		} else {
			key = KN_NONE;
		}
	}

	return(GadgetClass::Action(flags, key));
}

/* `GAUGE.H:38-81`'s base, flattened to the closure. */
class GaugeClass : public ControlClass {
	public:
		GaugeClass(unsigned id, int x, int y, int w, int h);

		virtual int Draw_Me(int forced=false);
		virtual int Set_Maximum(int value);
		virtual int Set_Value(int value);
		virtual int Get_Value(void) const {return (CurValue);};

		virtual int Thumb_Pixels(void) { return (8);}

		unsigned IsColorized;

	protected:
		unsigned HasThumb;
		unsigned IsHorizontal;
		int MaxValue;
		int CurValue;
		int ClickDiff;

		virtual void Draw_Thumb(void);
		virtual int Action(unsigned flags, KeyNumType &key);
		virtual int Pixel_To_Value(int pixel);
		virtual int Value_To_Pixel(int value);
};

/* `GAUGE.CPP:63-75`, body verbatim. */
inline GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h)
	: ControlClass(id, x, y, w, h, LEFTHELD|LEFTPRESS|LEFTRELEASE, true)
{
	Set_Maximum(255);
	Set_Value(0);

	HasThumb = true;
	IsHorizontal = (w > h);
	IsColorized = true;

	ClickDiff = 0;
}

/* `GAUGE.CPP:90-101`, body verbatim. */
inline int GaugeClass::Set_Maximum(int value)
{
	if (value != MaxValue) {
		MaxValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

/* `GAUGE.CPP:124-137`, body verbatim. */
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

/* `GAUGE.CPP:156-177`, body verbatim. */
inline int GaugeClass::Pixel_To_Value(int pixel)
{
	int maximum;

	if (IsHorizontal) {
		pixel -= X+1;
		maximum = Width;
	} else {
		pixel -= Y+1;
		maximum = Height;
	}
	maximum -= 2;
	pixel = Bound(pixel, 0, maximum);
	return(Fixed_To_Cardinal(MaxValue, Cardinal_To_Fixed(maximum, pixel)));
}

/* `GAUGE.CPP:196-217`, body verbatim. */
inline int GaugeClass::Value_To_Pixel(int value)
{
	int maximum;
	int start;
	if (IsHorizontal) {
		maximum = Width;
		start = X;
	} else {
		maximum = Height;
		start = Y;
	}
	maximum -= 2;
	return(start + Fixed_To_Cardinal(maximum, Cardinal_To_Fixed(MaxValue, value)));
}

/* `GAUGE.CPP:238-289`, body verbatim. */
inline int GaugeClass::Draw_Me(int forced)
{
	if (ControlClass::Draw_Me(forced)) {

		if (LogicPage == &SeenBuff) {
			Conditional_Hide_Mouse(X, Y, X+Width, Y+Height);
		}

		Draw_Box (X, Y, Width, Height, BOXSTYLE_GREEN_DOWN, true);

		if (IsColorized) {
			int middle = Value_To_Pixel(CurValue);
			int color = CC_BRIGHT_GREEN;
			if (IsHorizontal) {
				if (middle >= (X + 1))
					LogicPage->Fill_Rect(X+1, Y+1, middle, Y+Height-2, color);
			} else {
				if (middle >= (Y + 1))
					LogicPage->Fill_Rect(X+1, Y+1, X+Width-2, middle, color);
			}
		}

		if (HasThumb)
			Draw_Thumb();

		if (LogicPage == &SeenBuff) {
			Conditional_Show_Mouse();
		}
		return(true);
	}
	return(false);
}

/* `GAUGE.CPP:300-408`, body verbatim. */
inline int GaugeClass::Action(unsigned flags, KeyNumType &key)
{
	if (!HasThumb) {
		key = KN_NONE;
		return(true);
	}

	Sticky_Process(flags);

	if ((flags & LEFTPRESS) || ((flags & LEFTHELD) && StuckOn == this)) {

		if (flags & LEFTPRESS) {
			int curpix = Value_To_Pixel(CurValue);
			int clickpix = (IsHorizontal ? Get_Mouse_X() : Get_Mouse_Y());

			if ( (clickpix > curpix) && (clickpix - curpix) < Thumb_Pixels()) {
				ClickDiff = (clickpix - curpix);
			} else {
				ClickDiff = 0;
			}

			int testval = Pixel_To_Value(IsHorizontal ?
				Get_Mouse_X() - ClickDiff : Get_Mouse_Y() - ClickDiff);

			while (testval < CurValue && ClickDiff > 0) {
				ClickDiff--;
				testval = Pixel_To_Value(IsHorizontal ?
				Get_Mouse_X() - ClickDiff : Get_Mouse_Y() - ClickDiff);
			}
		}

		if (!Set_Value(Pixel_To_Value(IsHorizontal ?
			Get_Mouse_X() - ClickDiff : Get_Mouse_Y() - ClickDiff))) {

			flags &= ~(LEFTHELD|LEFTRELEASE|LEFTPRESS);
			ControlClass::Action(0,key);
			key = KN_NONE;
			return(true);
		}

	} else {
		flags &= ~LEFTHELD;
	}
	return(ControlClass::Action(flags, key));
}

/* `GAUGE.CPP:423-437`, body verbatim. */
inline void GaugeClass::Draw_Thumb(void)
{
	int x = Value_To_Pixel(CurValue);

	if ((x + 4) > Value_To_Pixel(MaxValue)) {
		x = Value_To_Pixel(MaxValue) - 2;
	}

	if (IsHorizontal) {
		Draw_Box(x, Y, 4, Height, BOXSTYLE_GREEN_RAISED, true);
	} else {
		Draw_Box(X, x, Width, 4,  BOXSTYLE_GREEN_RAISED, true);
	}
}

/* `SHAPEBTN.H:40-58`, the slice the slider composes its plus/minus peers from.
** The shape-file lookup is inherited from the slider's own header body; the
** constructor records the creation so the harness can see the geometry. */
void CNC_Slider_Gadget_Built(unsigned id, void const * shape, int x, int y);

class ShapeButtonClass : public ControlClass {
	public:
		ShapeButtonClass(unsigned id, void const * shape, int x, int y);
		virtual ~ShapeButtonClass(void) {}

		void const * ShapeData;
};

inline ShapeButtonClass::ShapeButtonClass(unsigned id, void const * shape, int x, int y)
	: ControlClass(id, x, y, 0, 0, LEFTPRESS|LEFTRELEASE, true)
{
	ShapeData = shape;
	CNC_Slider_Gadget_Built(id, shape, x, y);
}

/* `MIXFILE.H`'s shape-file lookup, narrowed to the name-to-pointer call this
** unit makes; the body lives in `sliderstub.cpp`. */
class MixFileClass {
	public:
		static void const * Retrieve(char const * name);
};

#endif
