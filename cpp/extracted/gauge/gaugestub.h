// The closure `REDALERT/GAUGE.CPP` needs from the object model -- the Red
// Alert copy.
//
// `REDALERT/GAUGE.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 204 own live lines -- the two
// constructors, `Set_Maximum`, `Set_Value`, `Pixel_To_Value`,
// `Value_To_Pixel`, `Draw_Me`, `Action`, `Draw_Thumb`, `Set_Red_Limit` and
// `Set_Yellow_Limit` -- and the `*Class` names it reaches are `GaugeClass` and
// `TriColorGaugeClass` (the module), `ControlClass` (its base) and
// `GadgetClass` (the control base).
//
// The bases are de-virtualised here, the way `sliderstub.h` does for the
// slider:
//
//   * `GadgetClass` -- the constructor (`GADGET.CPP`), `Action`,
//     `Draw_Me`, `Flag_To_Redraw`, `Sticky_Process` and the static color
//     scheme accessor (`GADGET.H:157-158`), bodies verbatim. `StuckOn`
//     (`GADGET.CPP:64`) and `ColorScheme` are the shipped class-statics,
//     defined in `gaugestub.cpp`.
//   * `ControlClass` -- the constructor, `Draw_Me` and `Action`, bodies
//     verbatim. The gauge never calls `Make_Peer` on itself, so the `Peer`
//     pointer is always null and both bodies reduce to their shipped
//     null-`Peer` path.
//   * `GaugeClass`/`TriColorGaugeClass` are the module itself and are declared
//     by `gauge.h`, not here.
//
// The shipped values this unit names, read off the Red Alert headers:
//
//   * `BOXSTYLE_DOWN` is the first `BoxStyleEnum` enumerator, 0, and
//     `BOXSTYLE_RAISED` the second, 1 (`DEFINES.H:2650-2659`);
//   * `PINK` 6, `YELLOW` 5, `GREEN` 3 (`WIN32LIB/WWSTD.H:320-335`).
//
// The pixel arithmetic is `FIXED.H`'s, the shipped class itself: the
// numerator/denominator constructor is `(numerator << 16) / denominator` and
// the conversion to `unsigned` rounds with `+ PRECISION/2`, so
// `max * fixed(pixel, maximum)` reproduces `FIXED.CPP:56-63` exactly.
//
// The display and input surface is not this unit's arithmetic. `LogicPage`,
// `SeenBuff`, `Conditional_Hide_Mouse`, `Conditional_Show_Mouse`, `Draw_Box`,
// `GraphicViewPortClass::Fill_Rect` and `Get_Mouse_X`/`Get_Mouse_Y` are
// declared here and defined in `gaugestub.cpp`, which is the second translated
// TU.
#ifndef GAUGESTUB_H
#define GAUGESTUB_H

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

/* `DEFINES.H:2650-2659`'s `BoxStyleEnum`, narrowed to the two this unit passes. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1
};

/* `WIN32LIB/WWSTD.H:320-335`'s `ColorType`, the three the tri-color path
** names (`GREEN` 3, `YELLOW` 5, `PINK` 6). */
enum ColorType {
	GREEN = 3,
	YELLOW = 5,
	PINK = 6
};

/* `DEFINES.H:3498-3512`'s `RemapControlType`, narrowed to the one field the
** gauge reads. `gaugestub.cpp` owns the active scheme. */
struct RemapControlType {
	unsigned char Bright;
};

/* `FIXED.H:79-176`, narrowed to the members `gauge.cpp` reaches: the
** numerator/denominator constructor, the integer constructor, the conversion
** to `unsigned`, and `int * fixed`. `PRECISION` is the shipped 1 << 16. */
class fixed
{
	static constexpr unsigned int PRECISION = 1 << 16;

	public:
		fixed(void) : Raw(0) {}

		fixed(int value) : Raw((unsigned int)value << 16) {}

		/* `FIXED.CPP:56-63`, body verbatim. */
		fixed(int numerator, int denominator)
		{
			if (denominator == 0) {
				Raw = 0U;
			} else {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION)
				                     / denominator);
			}
		}

		operator unsigned(void) const
		{
			return (unsigned)(((unsigned long long)Raw + (PRECISION >> 1)) / PRECISION);
		}

		const fixed operator * (fixed const & rvalue) const
		{
			fixed result;
			result.Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw)
			                            / PRECISION);
			return (result);
		}

		friend int operator * (int lvalue, fixed const & rvalue)
		{
			return ((int)(unsigned)(fixed(lvalue) * rvalue));
		}

	private:
		unsigned int Raw;
};

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the one call the
** gauge makes. The body lives in `gaugestub.cpp`. */
class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `EXTERNS.H`'s `LogicPage` pointer and the `SeenBuff` page it may point at;
** `gaugestub.cpp` defines both, and the harness compares their addresses. */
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

class ControlClass;

/* `GADGET.CPP:101-117`'s constructor; the list machinery is not observable
** here, so `Add` is omitted. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		virtual ~GadgetClass(void) {}

		virtual void Flag_To_Redraw(void);
		virtual int Draw_Me(int forced=false);

		/* `GADGET.H:157-158`: the application's remap scheme. */
		static RemapControlType * Get_Color_Scheme(void) { return (ColorScheme); }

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

		/* `GADGET.H:245`: the active color scheme. */
		static RemapControlType *ColorScheme;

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

/* `GADGET.CPP:423-430`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `GADGET.CPP:391-404`, body verbatim. */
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

/* `CONTROL.CPP:217-222` with the gauge's own `Peer` null (this unit never
** calls `Make_Peer` on the gauge itself), reducing to the flag gate. */
inline int ControlClass::Draw_Me(int forced)
{
	return(GadgetClass::Draw_Me(forced));
}

/* `CONTROL.CPP:122-146` with the gauge's own `Peer` null: the pseudo-key
** assignment, then the repaint flag and the sticky bookkeeping. */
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

#endif
