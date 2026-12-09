// The closure `toggle.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/TOGGLE.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is **53 own live lines** -- the
// constructor, `Turn_On`, `Turn_Off` and the overridden `Action` -- and the only
// `*Class` names it reaches are `ToggleClass` (the module) and `ControlClass`
// (its base). The base is de-virtualised here the way `checkboxstub.h`
// de-virtualises `ToggleClass` for the sibling checkbox:
//
//   * `ControlClass`'s constructor is `CONTROL.CPP:70-74` + `GADGET.CPP:101-117`,
//     body verbatim. The shipped `Peer` pointer is omitted because this unit
//     never sets it -- the constructor nulls it and nothing calls `Make_Peer` --
//     so the `Peer->Peer_To_Peer` branch of `ControlClass::Action` is
//     unreachable and reduced away.
//   * `ControlClass::Action` is `CONTROL.CPP:107-131` with the `Peer` branch
//     gone and `GadgetClass::Action` (`GADGET.CPP:351-365`) inlined: the
//     flags/ID pseudo-key assignment followed by the repaint flag and
//     `Sticky_Process`.
//   * `GadgetClass::Flag_To_Redraw` (`GADGET.CPP:668-671`) and
//     `GadgetClass::Sticky_Process` (`GADGET.CPP:691-700`) are body-verbatim;
//     `StuckOn` is the shipped class-static (`GADGET.CPP:64`) and is defined in
//     `togglestub.cpp`, the second translated TU.
//   * The shipped one-bit fields (`IsToRepaint`, `IsSticky`, `IsDisabled`, and
//     the module's own `IsPressed`, `IsOn`, `IsToggleType`) are plain `unsigned`
//     here: every one is read and written as a boolean in the reached code, so
//     the bit packing is not observable, and the translator emits full-width
//     fields anyway.
//
// The two constants that are *not* transcribed from a header body:
//
//   * `KeyNumType` is `COMPAT.H:41`'s `#define KeyNumType int`; spelled as a
//     typedef so the reference in `Action` keeps its shape.
//   * `LEFTPRESS`/`LEFTRELEASE` are `GADGET.H:105-110`'s first and third
//     `FlagEnum` bits (0x0001, 0x0004); `KN_NONE`/`KN_BUTTON` are
//     `WIN32LIB/KEYBOARD.H:530,655` (0 and `WWKEY_BTN_BIT` = 0x8000). They are
//     macros here, which expand at the use site exactly as the enumerators do
//     and keep the translator from renaming an anonymous enum per TU. The
//     values are asserted by `tools/prepare_toggle_td.py` and by the harness.
//
// `Get_Mouse_X`/`Get_Mouse_Y` are `WIN32LIB/MOUSE.H`'s cursor queries; the
// module's forced-call path tests the cursor against the gadget region. They
// read two globals defined in `togglestub.cpp` so the differential harness can
// place the pointer.
#ifndef TOGGLESTUB_H
#define TOGGLESTUB_H

#include <stdint.h>

/* `COMPAT.H:41`: `#define KeyNumType int`. */
typedef int KeyNumType;

/* `GADGET.H:105-110`'s `FlagEnum`, the two bits this unit recognises. */
#define LEFTPRESS   0x0001
#define LEFTRELEASE 0x0004

/* `WIN32LIB/KEYBOARD.H:530,655`. */
#define KN_NONE   0
#define KN_BUTTON 0x8000

/* `CONTROL.H:54`'s base, flattened to the closure. */
class ControlClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky);
		virtual void Flag_To_Redraw(void);

		/*
		**	`CONTROL.H:71`'s ID. `CONTROL.H`'s `Peer` is omitted: this unit never
		**	sets it, so its branch in `Action` is unreachable.
		*/
		unsigned ID;

		/* `GADGET.H:146-149`: absolute screen coordinates. */
		int X;
		int Y;
		int Width;
		int Height;

		/* `GADGET.H:220-223`: the recognised event bits. */
		unsigned Flags;

		/* `GADGET.H:203,214,228`: the shipped one-bit flags, full width here. */
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		/* `GADGET.H:181`: the gadget the input system is stuck on. */
		static ControlClass *StuckOn;

	protected:
		virtual void Sticky_Process(unsigned flags);
		virtual int Action(unsigned flags, KeyNumType &key);
};

/* `CONTROL.CPP:70-74` (ID) + `GADGET.CPP:101-117`, body verbatim; `Peer` is
** omitted because this unit never sets it. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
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

	ID = id;
}

/* `GADGET.CPP:668-671`, body verbatim. */
inline void ControlClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `GADGET.CPP:691-700`, body verbatim. */
inline void ControlClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `CONTROL.CPP:107-131` with the `Peer` branch reduced away and
** `GADGET.CPP:351-365` inlined -- the pseudo-key assignment, then the repaint
** flag and the sticky bookkeeping. */
inline int ControlClass::Action(unsigned flags, KeyNumType &key)
{
	if (flags) {
		if (ID) {
			key = (KeyNumType)(ID | KN_BUTTON);
		} else {
			key = KN_NONE;
		}

		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

/* `WIN32LIB/MOUSE.H:114-117`, declared only; defined in `togglestub.cpp`. */
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

#endif
