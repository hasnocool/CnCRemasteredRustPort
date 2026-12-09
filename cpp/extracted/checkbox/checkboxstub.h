// The closure `checkbox.cpp` needs from the object model.
//
// `REDALERT/CHECKBOX.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 25 own live lines and its two live
// bodies are `CheckBoxClass::Draw_Me` and `CheckBoxClass::Action`. The two
// `*Class` names it reaches are `CheckBoxClass` (the module) and `ToggleClass`
// (its base).
//
// The base is de-virtualised here, the way `txtlabelstub.h` de-virtualises
// `GadgetClass` for the sibling text label and `checkboxstub.h` does for the
// Tiberian Dawn twin:
//
//   * `ControlClass` is `TOGGLE.H:46`'s base with `GadgetClass`'s reached
//     members flattened in. Its constructor is `CONTROL.CPP:71-76` +
//     `GADGET.CPP:109-115`, body verbatim.
//   * `ControlClass::Action` is `CONTROL.CPP:122-151`; `Flag_To_Redraw` is
//     `GADGET.CPP:713-716`; `Sticky_Process` is `GADGET.CPP:736-743`;
//     `Draw_Me` is `GADGET.CPP:423-431`.
//   * `ToggleClass`'s constructor is `TOGGLE.CPP:62-68`; `Turn_On`/`Turn_Off`
//     are `TOGGLE.CPP:94-105`; its `Action` override is `TOGGLE.CPP:146-199`.
//   * The shipped one-bit fields (`IsPressed`, `IsOn`, `IsToggleType`,
//     `IsToRepaint`, `IsSticky`, `IsDisabled`) are plain `unsigned` here: every
//     one is read and written as a boolean in the reached code, so the bit
//     packing is not observable, and the translator emits full-width fields
//     anyway.
//
// The drawing surface is not this unit's arithmetic -- it is the display and
// dialog layer the checkbox paints through. `Hide_Mouse`/`Show_Mouse` are
// `WIN32LIB/MOUSE.H:114-117`; `Draw_Box` is `FUNCTION.H:598`; `LogicPage` is
// `WIN32LIB/DRAWBUFF.H:62`'s `GraphicViewPortClass *`, whose `Fill_Rect` is
// `WIN32LIB/GBUFFER.H:299`. They are declared here and defined in
// `checkboxstub.cpp` as recorders, so the differential harness sees the painted
// calls without a screen.
//
// The shipped values are pinned:
//
//   * `BOXSTYLE_DOWN` is the first `BoxStyleEnum` enumerator
//     (`DEFINES.H:2650-2659`), so 0.
//   * `LTGREEN` is the fifth `ColorType` enumerator (`WIN32LIB/wwstd.h:320-339`),
//     so 4; `BLACK` is 12 and `DKGREY` is `COMPAT.H:129`'s `GREY`, 13.
//   * `LEFTPRESS` = 0x0001 and `LEFTRELEASE` = 0x0004 are the first and third
//     `GadgetClass::FlagEnum` enumerators (`GADGET.H:102-107`).
//   * `KN_NONE` = 0 and `KN_BUTTON` = `WWKEY_BTN_BIT` = 0x8000 (`KEY.H:534`,
//     `KEY.H:649`).
#ifndef CHECKBOXSTUB_H
#define CHECKBOXSTUB_H

#include <stdint.h>

/* `DEFINES.H:2650`'s `BoxStyleEnum`, narrowed to the value this unit passes. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_DIS_DOWN = 2,
	BOXSTYLE_DIS_RAISED = 3,
	BOXSTYLE_BOX = 4,
	BOXSTYLE_BORDER = 5,
	BOXSTYLE_COUNT = 6
};

/* `WIN32LIB/wwstd.h`'s `ColorType`; `COMPAT.H:129` maps `DKGREY` onto `GREY`. */
#define LTGREEN  4
#define BLACK  12
#define DKGREY 13

/* `GADGET.H:102-107`'s `FlagEnum`, narrowed to the flags this unit uses. */
enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010,
	KEYBOARD = 0x0100
};

/* `KEY.H:534`'s `KeyNumType`, narrowed to the two values this unit writes. */
enum KeyNumType {
	KN_NONE = 0,
	KN_BUTTON = 0x8000
};

/* `WIN32LIB/GBUFFER.H:299`'s display surface, narrowed to the call the
** checkbox makes. The body lives in `checkboxstub.cpp` as a recorder. */
class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62`. */
extern GraphicViewPortClass *LogicPage;

/* `WIN32LIB/MOUSE.H:114-121` and `FUNCTION.H:598`, declared only. */
void Hide_Mouse(void);
void Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

/* `CONTROL.H:55`'s `ControlClass` with `GadgetClass`'s reached members
** flattened in (`TOGGLE.H:46`). The base methods are non-virtual where this
** unit only calls them qualified, so de-virtualising is what lets the
** translator flatten the base state. */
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

/* `TOGGLE.H:46`'s base, flattened to the closure. `Draw_Me` is the inherited
** `ControlClass` body, named here so the module's qualified base call keeps
** its shape. */
class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);
		void Turn_On(void);
		void Turn_Off(void);
		int Draw_Me(int forced=false);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;

	protected:
		int Action(unsigned flags, KeyNumType &key);
};

/* `TOGGLE.CPP:62-68`, body verbatim. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
}

/* `TOGGLE.CPP:94-99`. */
inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	Flag_To_Redraw();
}

/* `TOGGLE.CPP:111-116`. */
inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	Flag_To_Redraw();
}

/* `GADGET.CPP:423-431`, inherited by `ToggleClass` in Red Alert. */
inline int ToggleClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `TOGGLE.CPP:146-199`, body verbatim. */
inline int ToggleClass::Action(unsigned flags, KeyNumType &key)
{
	/*
	**	If there are no action flag bits set, then this must be a forced call.
	*/
	bool overbutton = ((Get_Mouse_X() - X) < Width && (Get_Mouse_Y() - Y) < Height );
	if (!flags) {
		if (overbutton) {
			if (!IsPressed) {
				IsPressed = true;
				Flag_To_Redraw();
			}
		} else {
			if (IsPressed) {
				IsPressed = false;
				Flag_To_Redraw();
			}
		}
	}

	Sticky_Process(flags);

	if (flags & LEFTPRESS) {
		IsPressed = true;
		Flag_To_Redraw();
		flags &= ~LEFTPRESS;
		ControlClass::Action(flags, key);
		key = KN_NONE;
		return(true);
	}

	if (flags & LEFTRELEASE) {
		if (IsPressed) {
			if (IsToggleType && overbutton) {
				IsOn = (IsOn == false);
			}
			IsPressed = false;
			Flag_To_Redraw();
		} else {
			flags &= ~LEFTRELEASE;
		}
	}

	return(ControlClass::Action(flags, key));
}

#endif
