// The closure `slider.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/SLIDER.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 150 own live lines, and the three
// `*Class` names it reaches are `SliderClass` (the module), `GaugeClass` (its
// base) and `ShapeButtonClass` (the two peer buttons the constructor allocates).
//
// The bases are de-virtualised here, the way `checkboxstub.h` de-virtualises
// `ToggleClass` and `dial8stub.h` de-virtualises `ControlClass`:
//
//   * `GaugeClass` carries the shipped `GadgetClass` + `ControlClass` +
//     `GaugeClass` state and the reached bodies verbatim: the constructor
//     (`CONTROL.CPP:70-76` + `GADGET.CPP:109-117` + `GAUGE.CPP:59-70`),
//     `Set_Maximum`, `Set_Value`, `Pixel_To_Value`, `Value_To_Pixel`,
//     `Draw_Me`, `Action`, `Draw_Thumb`, `Flag_To_Redraw`, `Sticky_Process`
//     and `GadgetClass::Action`. `Peer` is omitted because no slider in this
//     unit ever sets it, so `ControlClass::Draw_Me`/`Action` reduce to the
//     gadget flag gate / sticky process.
//   * `ShapeButtonClass` is the two peer buttons' reached surface: the shipped
//     constructor initialisation (`SHAPEBTN.CPP:85-92`), `Make_Peer`, `Add`
//     and `Flag_To_Redraw`. Their bodies record the call, because the
//     help/list/dialog chain behind them is UI state outside this unit.
//   * `fixed` is `FIXED.H`'s point number narrowed to the one spelling
//     `Recalc_Thumb` uses, `length * fixed(Thumb, MaxValue)`.
//
// The display layer is not this unit's arithmetic. `LogicPage`/`SeenBuff`,
// `Conditional_Hide_Mouse`/`Conditional_Show_Mouse` and `Draw_Box` are the
// display and dialog layer the slider paints through; they are declared here
// and defined in `sliderstub.cpp` as recorders, so the differential harness
// sees the painted calls without a screen.
//
// The shipped values are pinned:
//
//   * `BOXSTYLE_DOWN` is the first `BoxStyleEnum` enumerator, so 0;
//     `BOXSTYLE_RAISED` is 1 (`DEFINES.H:1758-1773`).
//   * `LEFTPRESS` is 0x0001, `LEFTHELD` 0x0002, `LEFTRELEASE` 0x0004
//     (`GADGET.H:108-118`); `KN_NONE` is 0 and `KN_BUTTON` 0x8000
//     (`KEY.H:535,649`).
//   * the shipped gauge maximum starts at 255 and the value at 0
//     (`GAUGE.CPP:59-70`); the constructor's `Set_Thumb_Size(1)` then
//     `Recalc_Thumb()` and `IsColorized = 0` (`SLIDER.CPP:72-96`).
#ifndef SLIDERSTUB_H
#define SLIDERSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `KEY.H:534-650`'s `KeyNumType`; the whole enum is an `int` on the shipped
** target. Only the two values this unit writes are carried. */
typedef enum KeyNumType {
	KN_NONE = 0,
	KN_BUTTON = 0x8000
} KeyNumType;

/* `GADGET.H:108-118`'s event bits, narrowed to the three this unit tests. */
enum {
	LEFTPRESS   = 0x0001,
	LEFTHELD    = 0x0002,
	LEFTRELEASE = 0x0004
};

/* `DEFINES.H:1758`'s `BoxStyleEnum`, narrowed to the two styles this unit
** passes. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1
};

/* `DEFINES.H:3498`'s colour scheme, narrowed to the one member the gauge
** reads. Kept as a struct so `Get_Color_Scheme()` has the shipped pointer
** type; the slider itself sets `IsColorized = 0`. */
typedef struct RemapControlType {
	int Bright;
} RemapControlType;

/* `FIXED.H`'s point number, narrowed to the one spelling `Recalc_Thumb`
** uses. The storage and every reached body are the shipped ones. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		/* The default constructor must not touch the data members. */
		fixed(void) {}

		fixed(fixed const & rvalue) {Raw = rvalue.Raw;}

		/* `FIXED.CPP:56-63`, body verbatim. */
		fixed(int numerator, int denominator) :
			Raw(denominator == 0 ? 0U
				: (unsigned int)(((unsigned long long)numerator * PRECISION)
				                 / denominator)) {}

		/* `FIXED.H:96`: `Fraction = 0`, `Whole = (unsigned short)value`. */
		fixed(int value) :
			Raw(((unsigned int)(unsigned short)value) << 16) {}

		/* `FIXED.H`'s conversion, body verbatim: round to nearest. */
		operator unsigned int (void) const
		{
			return (unsigned int)(((unsigned long long)Raw + (PRECISION >> 1))
			                      / PRECISION);
		}

		/* `FIXED.H`'s in-place and binary products, bodies verbatim. */
		fixed & operator *= (fixed const & rvalue)
		{
			Raw = (unsigned int)(((unsigned long long)Raw * rvalue.Raw) / PRECISION);
			return (*this);
		}

		const fixed operator * (fixed const & rvalue) const
		{
			return (fixed(*this) *= rvalue);
		}

		/* `FIXED.H:163`, the shipped friend: `fixed(lvalue) * rvalue`. */
		friend const int operator * (int lvalue, fixed const & rvalue)
		{
			return (fixed(lvalue) * rvalue);
		}

	private:
		unsigned int Raw;
};

/* `JSHELL.H:142-162`'s shipped min/max and `:135`'s `Bound`. */
inline int min(int value1, int value2)
{
	if (value1 < value2) {
		return (value1);
	}
	return (value2);
}

inline int max(int value1, int value2)
{
	if (value1 > value2) {
		return (value1);
	}
	return (value2);
}

inline int Bound(int original, int minval, int maxval)
{
	if (original < minval) {
		original = minval;
	}
	if (original > maxval) {
		original = maxval;
	}
	return (original);
}

/* `EXTERNS.H:62`'s `MFCD` (a `MixFileClass<CCFileClass>`) narrowed to the one
** static the constructor names. The token is the FNV-1a hash of the filename
** forced odd, so it can never be null and is never dereferenced. */
class MFCD
{
	public:
		static void const * Retrieve(char const * filename)
		{
			unsigned int hash = 2166136261U;
			while (*filename) {
				hash ^= (unsigned char)*filename;
				hash *= 16777619U;
				filename++;
			}
			return (void const *)(size_t)(hash | 1U);
		}
};

/* `WIN32LIB/GBUFFER.H:298`'s display surface, narrowed to the one call the
** gauge body makes. The body lives in `sliderstub.cpp` as a recorder. */
class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` and `EXTERNS.H:127`, both defined in
** `sliderstub.cpp`; the harness binds `LogicPage` to `SeenBuff`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117`, `FUNCTION.H:445` and `:598`, declared only. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

/* The empty control base, kept so `Peer_To_Peer`'s shipped parameter type and
** the shape-button identity comparisons still name a control. The reached
** `ControlClass::Draw_Me` is the shipped gadget flag gate (the slider never
** sets `Peer`), defined after `GaugeClass` because it forwards to the
** flattened state. */
class GaugeClass;

class ControlClass {
	public:
		int Draw_Me(int forced);
};

/* `TOGGLE`/`GADGET`/`CONTROL`/`GAUGE`'s reached state and bodies flattened
** into one class. Field order is the shipped declaration order: gadget
** geometry and flags, control ID, gauge state. */
class GaugeClass : public ControlClass
{
	public:
		GaugeClass(unsigned id, int x, int y, int w, int h);

		/* `GADGET.CPP:391-443`, bodies verbatim. */
		int Gadget_Draw_Me(int forced);
		int Gadget_Action(unsigned flags, KeyNumType & key);
		void Flag_To_Redraw(void);
		void Sticky_Process(unsigned flags);

		/* `CONTROL.CPP:122-142`, body verbatim with the `Peer` branch omitted
		** because a slider never sets one. */
		int Control_Action(unsigned flags, KeyNumType & key);

		/* `GAUGE.CPP`'s reached bodies, verbatim except the two virtual calls
		** (`Set_Value`, `Draw_Thumb`) and `Thumb_Pixels`, which dispatch to the
		** slider when one of its objects is driven. */
		virtual int Draw_Me(int forced=false);
		virtual int Set_Maximum(int value);
		virtual int Set_Value(int value);
		virtual int Get_Value(void) const {return (CurValue);}
		virtual void Use_Thumb(int value) {HasThumb = value ? true : false;}
		virtual int Thumb_Pixels(void) {return 4;}
		virtual void Draw_Thumb(void);
		virtual int Action(unsigned flags, KeyNumType & key);
		int Pixel_To_Value(int pixel);
		int Value_To_Pixel(int value);

		/* `GADGET.H:157-158`. */
		static RemapControlType * Get_Color_Scheme(void) {return (ColorScheme);}

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
		unsigned ID;

		unsigned IsColorized;
		unsigned HasThumb;
		unsigned IsHorizontal;
		int MaxValue;
		int CurValue;
		int ClickDiff;

		/* `GADGET.CPP:65`: the sticky gadget, owned by the untranslated
		** `sliderstub.cpp` on the C++ side. */
		static GaugeClass * StuckOn;
		static RemapControlType * ColorScheme;
};

/* `CONTROL.CPP:217-224` + `GADGET.CPP:423-431`, bodies verbatim; `Peer` is
** null for every slider, so only the flag gate remains. */
inline int ControlClass::Draw_Me(int forced)
{
	return (static_cast<GaugeClass *>(this)->Gadget_Draw_Me(forced));
}

/* `CONTROL.CPP:70-76` + `GADGET.CPP:109-117` + `GAUGE.CPP:59-70`, bodies
** verbatim. The sticky pair is already in the passed flags. */
inline GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = LEFTHELD|LEFTPRESS|LEFTRELEASE;
	IsToRepaint = false;
	IsSticky = true;
	IsDisabled = false;

	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}

	ID = id;

	Set_Maximum(255);
	Set_Value(0);

	HasThumb = true;
	IsHorizontal = (w > h);
	IsColorized = true;
	ClickDiff = 0;
}

/* `GADGET.CPP:423-431`, body verbatim. */
inline int GaugeClass::Gadget_Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return (true);
	}
	return (false);
}

/* `GADGET.CPP:391-403`, body verbatim. */
inline int GaugeClass::Gadget_Action(unsigned flags, KeyNumType &)
{
	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return (true);
	}
	return (false);
}

/* `GADGET.CPP:713-716`, body verbatim. */
inline void GaugeClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `GADGET.CPP:736-743`, body verbatim. */
inline void GaugeClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `CONTROL.CPP:122-142` with `GadgetClass::Action` (`GADGET.CPP:391-403`)
** flattened in; the `Peer` branch is omitted because a slider never sets
** one. */
inline int GaugeClass::Control_Action(unsigned flags, KeyNumType & key)
{
	if (flags) {
		if (ID) {
			key = (KeyNumType)(ID | KN_BUTTON);
		} else {
			key = KN_NONE;
		}
	}

	return (Gadget_Action(flags, key));
}

/* `GAUGE.CPP:90-97`, body verbatim. */
inline int GaugeClass::Set_Maximum(int value)
{
	if (value != MaxValue) {
		MaxValue = value;
		Flag_To_Redraw();
		return (true);
	}
	return (false);
}

/* `GAUGE.CPP:117-127`, body verbatim. */
inline int GaugeClass::Set_Value(int value)
{
	value = Bound(value, 0, MaxValue);
	if (value != CurValue) {
		CurValue = value;
		Flag_To_Redraw();
		return (true);
	}
	return (false);
}

/* `GAUGE.CPP:148-166`, body verbatim. */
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
	return (MaxValue * fixed(pixel, maximum));
}

/* `GAUGE.CPP:181-198`, body verbatim. */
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
	return (start + maximum * fixed(value, MaxValue));
}

/* `GAUGE.CPP:208-245`, body verbatim; `ControlClass::Draw_Me` is the null-
** peer reduction above, and the virtual `Draw_Thumb` dispatches to the
** slider's own. */
inline int GaugeClass::Draw_Me(int forced)
{
	if (ControlClass::Draw_Me(forced)) {

		/*
		**	Hide the mouse
		*/
		if (LogicPage == &SeenBuff) {
			Conditional_Hide_Mouse(X, Y, X+Width, Y+Height);
		}

		/*
		**	Draw the body & set text color
		*/
		Draw_Box (X, Y, Width, Height, BOXSTYLE_DOWN, true);

		/*
		**	Colourize the inside of the gauge if indicated.
		*/
		if (IsColorized) {
			int middle = Value_To_Pixel(CurValue);
			int color = Get_Color_Scheme()->Bright;
			if (IsHorizontal) {
				if (middle >= (X + 1))
					LogicPage->Fill_Rect(X+1, Y+1, middle, Y+Height-2, color);
			} else {
				if (middle >= (Y + 1))
					LogicPage->Fill_Rect(X+1, Y+1, X+Width-2, middle, color);
			}
		}

		if (HasThumb) {
			Draw_Thumb();
		}

		/*
		**	Display the mouse
		*/
		if (LogicPage == &SeenBuff) {
			Conditional_Show_Mouse();
		}
		return (true);
	}
	return (false);
}

/* `GAUGE.CPP:271-347`, body verbatim; `ControlClass::Action` is the null-peer
** reduction above. */
inline int GaugeClass::Action(unsigned flags, KeyNumType & key)
{
	/*
	** If there's no thumb on this gauge, it's a display-only device.
	*/
	if (!HasThumb) {
		return (false);
	}

	/*
	**	We might end up clearing the event bits. Make sure that the sticky
	**	process is properly updated anyway.
	*/
	Sticky_Process(flags);

	/*
	**	If the thumb is currently being "dragged around", then update the slider
	**	position according to the mouse position. In all other cases, ignore the
	**	button being held down.
	*/
	if ((flags & LEFTPRESS) || ((flags & LEFTHELD) && StuckOn == this)) {

		/*
		** Compute the difference between where we clicked, and the edge of
		** the thumb (only if we clicked on the thumb.)
		*/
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

			/*
			** Correct for round-down errors in Pixel_To_Value() and
			** Value_To_Pixel(); make ClickDiff exactly right so that
			** at this point, Get_Mouse_n() - ClickDiff converts to
			** CurValue.
			*/
			while (testval < CurValue && ClickDiff > 0) {
				ClickDiff--;
				testval = Pixel_To_Value(IsHorizontal ?
				Get_Mouse_X() - ClickDiff : Get_Mouse_Y() - ClickDiff);
			}
		}

		/*
		**	If no change occurred in the gauge, just call Control's Action routine,
		** but turn off the flags so it won't fill in 'key' with the button ID.
		** Thus, no button ID will be returned by Input.
		*/
		if (!Set_Value(Pixel_To_Value(IsHorizontal ?
			Get_Mouse_X() - ClickDiff : Get_Mouse_Y() - ClickDiff))) {

			flags &= ~(LEFTHELD|LEFTRELEASE|LEFTPRESS);
			Control_Action(0, key);
			key = KN_NONE;
			return (true);
		}

	} else {

		/*
		**	Ignore the left mouse button being held down if this gauge is not
		**	currently in "sticky" mode. This allows processing of the LEFTPRESS
		**	by any derived classes such that this gauge can be more closely
		**	controlled.
		*/
		flags &= ~LEFTHELD;
	}
	return (Control_Action(flags, key));
}

/* `GAUGE.CPP:361-378`, body verbatim. */
inline void GaugeClass::Draw_Thumb(void)
{
	int x = Value_To_Pixel(CurValue);

	if ((x + 4) > Value_To_Pixel(MaxValue)) {
		x = Value_To_Pixel(MaxValue) - 2;
	}

	if (x < X) {
		x = X;
	}

	if (IsHorizontal) {
		Draw_Box(x, Y, 4, Height, BOXSTYLE_RAISED, true);
	} else {
		Draw_Box(X, x, Width, 4, BOXSTYLE_RAISED, true);
	}
}

/* `SHAPEBTN.H:40-72`'s base, narrowed to the two peer buttons' reached
** surface: the constructor initialisation (`SHAPEBTN.CPP:85-92`), the peer
** link, the list add and the repaint flag. The bodies record their calls in
** `sliderstub.cpp` because the dialog/list chain behind them is outside this
** unit. */
class ShapeButtonClass : public ControlClass
{
	public:
		ShapeButtonClass(unsigned id, void const * shape, int x, int y);
		void Make_Peer(ControlClass & gadget);
		ShapeButtonClass & Add(ControlClass & list);
		void Flag_To_Redraw(void);

		unsigned ID;
		int X;
		int Y;
		int Width;
		int Height;
		void const * ShapeData;

		int PeerCount;
		int AddCount;
		int RedrawCount;
};

/* `SHAPEBTN.CPP:85-92`: the base `ToggleClass(id, x, y, 0, 0)` state plus
** `Set_Shape`, whose frame-size query is outside this unit; the shape pointer
** is carried so the harness can compare it. */
inline ShapeButtonClass::ShapeButtonClass(unsigned id, void const * shape, int x, int y)
{
	ID = id;
	X = x;
	Y = y;
	Width = 0;
	Height = 0;
	ShapeData = shape;
	PeerCount = 0;
	AddCount = 0;
	RedrawCount = 0;
}

/* `CONTROL.CPP:155-160`: record the peer link. */
inline void ShapeButtonClass::Make_Peer(ControlClass &)
{
	PeerCount++;
}

/* `LINK.CPP:265-280`: record the list insertion. */
inline ShapeButtonClass & ShapeButtonClass::Add(ControlClass &)
{
	AddCount++;
	return (*this);
}

/* `GADGET.CPP:713-716`: record the repaint flag. */
inline void ShapeButtonClass::Flag_To_Redraw(void)
{
	RedrawCount++;
}

#endif
