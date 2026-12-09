// The closure `toggle.cpp` needs from the object model.
//
// `REDALERT/TOGGLE.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 55 own live lines and its four
// live bodies are `ToggleClass`'s constructor, `Turn_On`, `Turn_Off` and
// `Action`. The two `*Class` names it reaches are `ToggleClass` (the module)
// and `ControlClass` (its base).
//
// The base is de-virtualised here, the way `checkboxstub.h` de-virtualises
// `ToggleClass` for the sibling checkbox. `ControlClass` derives
// `GadgetClass`; the members this unit uses are flattened into `ControlClass`
// directly:
//
//   * `ControlClass`'s constructor is `CONTROL.CPP:71-76` +
//     `GADGET.CPP:109-115` + `TOGGLE.CPP:62-68`. The `Peer` pointer is kept
//     (it is written null by the constructor and read by `Action`) but this
//     unit never calls `Make_Peer`.
//   * `Action` is `CONTROL.CPP:122-151`, ending in
//     `GadgetClass::Action` (`GADGET.CPP:391-405`).
//   * `Flag_To_Redraw` is `GADGET.CPP:713-716`.
//   * `Sticky_Process` is `GADGET.CPP:736-743`; `StuckOn` is the static
//     `GadgetClass *` (`GADGET.H:222`).
//   * `Draw_Me` is `GADGET.CPP:423-431`; `ToggleClass` does not override it in
//     Red Alert, but it is part of the reached base surface.
//   * The shipped one-bit fields (`IsPressed`, `IsOn`, `IsToggleType`,
//     `IsToRepaint`, `IsSticky`, `IsDisabled`) are plain `unsigned` here:
//     every one is read and written as a boolean in the reached code, so the
//     bit packing is not observable, and the translator emits full-width
//     fields anyway.
//
// The two display/input calls `Get_Mouse_X`/`Get_Mouse_Y` are
// `WIN32LIB/MOUSE.H:120-121`, declared only; `togglestub.cpp` supplies them
// for the C++ differential harness.
//
// The shipped values are pinned:
//
//   * `LEFTPRESS` = 0x0001 and `LEFTRELEASE` = 0x0004 are the first and third
//     `GadgetClass::FlagEnum` enumerators (`GADGET.H:102-107`).
//   * `KN_NONE` = 0 and `KN_BUTTON` = `WWKEY_BTN_BIT` = 0x8000 (`KEY.H:63`,
//     `KEY.H:535,649`).
#ifndef TOGGLESTUB_H
#define TOGGLESTUB_H

#include <stdint.h>

/* `GADGET.H:102-107`'s `FlagEnum`, narrowed to the flags this unit uses. */
enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010
};

/* `KEY.H:534`'s `KeyNumType`, narrowed to the two values this unit writes. */
enum KeyNumType {
	KN_NONE = 0,
	KN_BUTTON = 0x8000
};

/* `WIN32LIB/MOUSE.H:120-121`, declared only. */
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

/* `CONTROL.H:55`'s `ControlClass` with `GadgetClass`'s reached members
** flattened in (`TOGGLE.H:46`). The base methods are non-virtual: this unit
** only calls them qualified from `ToggleClass::Action`, so the shipped
** dispatch is not observable and de-virtualising is what lets the translator
** flatten the base state. */
class ControlClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);
		int Draw_Me(int forced=false);
		void Flag_To_Redraw(void);
		void Sticky_Process(unsigned flags);
		int Action(unsigned flags, KeyNumType &key);
		void Peer_To_Peer(unsigned, KeyNumType &, ControlClass &) {}

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;

		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		unsigned ID;
		ControlClass *Peer;

		static ControlClass *StuckOn;
};

/* `CONTROL.CPP:71-76` + `GADGET.CPP:109-115`; the toggle's constructor passes
** `LEFTPRESS|LEFTRELEASE` and `sticky=true`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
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

	ID = id;
	Peer = 0;
}

/* `GADGET.CPP:713-716`. */
inline void ControlClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `GADGET.CPP:736-743`. */
inline void ControlClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `GADGET.CPP:423-431` -- `ControlClass::Draw_Me` reduces to this when `Peer`
** is null (`CONTROL.CPP:217-223`). */
inline int ControlClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `CONTROL.CPP:122-151` + `GADGET.CPP:391-405` (`GadgetClass::Action`). */
inline int ControlClass::Action(unsigned flags, KeyNumType &key)
{
	if (flags) {
		if (ID) {
			key = (KeyNumType)(ID | KN_BUTTON);
		} else {
			key = KN_NONE;
		}
	}

	if (Peer) {
		Peer->Peer_To_Peer(flags, key, *this);
	}

	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

#endif
