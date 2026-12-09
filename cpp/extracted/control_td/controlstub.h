// The closure `control.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/CONTROL.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is **35 own live lines** -- the
// constructor, `Action`, `Make_Peer`, `Get_ID` and `Draw_Me` -- and the two
// `*Class` names it reaches are `ControlClass` (the module) and its base
// `GadgetClass`. The base is de-virtualised here the way `checkboxstub.h`
// de-virtualises `ToggleClass` for the sibling checkbox:
//
//   * `GadgetClass`'s constructor is `GADGET.CPP:101-117`, body verbatim.
//   * `GadgetClass::Action` is `GADGET.CPP:351-365`, body verbatim.
//   * `GadgetClass::Draw_Me` is `GADGET.CPP:383-391`, body verbatim.
//   * `GadgetClass::Sticky_Process` is `GADGET.CPP:691-700` and `StuckOn` is
//     the shipped class-static (`GADGET.CPP:64`), body verbatim; defined in
//     `controlstub.cpp`, the second translated TU.
//   * `GadgetClass::Get_ID` is the shipped inline that answers 0
//     (`GADGET.H:134`); `ControlClass::Get_ID` overrides it with the ID.
//   * `GadgetClass::Peer_To_Peer` is the shipped empty base
//     (`GADGET.H:135`). The module is the class that *calls* it through the
//     `Peer` link, so the stub records each notification instead of leaving
//     it empty; the arithmetic above it stays the module's own.
//   * The shipped one-bit fields (`IsToRepaint`, `IsSticky`, `IsDisabled`) are
//     plain `unsigned` here: every one is read and written as a boolean in the
//     reached code, so the bit packing is not observable, and the translator
//     emits full-width fields anyway.
//
// The constants that are not transcribed from a header body:
//
//   * `KeyNumType` is `COMPAT.H:41`'s `#define KeyNumType int`.
//   * `LEFTPRESS`/`RIGHTPRESS` are `GADGET.H:100,104` (0x0001, 0x0010);
//     `LEFTRELEASE` is the sticky mask's second bit (0x0004);
//     `KN_NONE`/`KN_BUTTON` are `WIN32LIB/KEYBOARD.H:530,655` (0 and
//     `WWKEY_BTN_BIT` = 0x8000). They are macros here, which expand at the use
//     site exactly as the enumerators do. The values are asserted by
//     `tools/prepare_control_td.py` and by the differential harness.
#ifndef CONTROLSTUB_H
#define CONTROLSTUB_H

#include <stdint.h>

/* `COMPAT.H:41`: `#define KeyNumType int`. */
typedef int KeyNumType;

/* `GADGET.H:100-104`'s `FlagEnum`, the bits this unit names or passes. */
#define LEFTPRESS   0x0001
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `WIN32LIB/KEYBOARD.H:530,655`. */
#define KN_NONE   0
#define KN_BUTTON 0x8000

class ControlClass;

/* `GADGET.H:96`'s base, flattened to the closure. The virtuals this unit
** reaches are transcribed as ordinary members; the translator flattens this
** base into `ControlClass`, and the module only calls them qualified or
** through the recorded `Peer` link. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);

		virtual void Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from);
		virtual unsigned Get_ID(void) const;
		virtual int Draw_Me(int forced=false);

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
		static GadgetClass *StuckOn;

	protected:
		virtual void Sticky_Process(unsigned flags);
		virtual int Action(unsigned flags, KeyNumType &key);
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

/* `GADGET.H:134`'s inline: the base has no ID. */
inline unsigned GadgetClass::Get_ID(void) const
{
	return(0);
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

/* `GADGET.CPP:383-391`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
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

/* `GADGET.H:135`'s empty base, recording the notification the module sends
** through `Peer`; defined in `controlstub.cpp`. */
void CNC_Control_Peer_Notify(unsigned flags, int key, unsigned from_id);

/* `CONTROL.H:54`'s `ControlClass` is the module's own header; the base
** `Peer_To_Peer` body lives in `controlstub.cpp`, where `ControlClass` is
** complete. */

#endif
