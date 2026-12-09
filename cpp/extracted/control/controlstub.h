// The closure `control.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/CONTROL.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is **41 own live lines** -- the normal
// constructor, the copy constructor, `Action`, `Make_Peer`, `Get_ID` and
// `Draw_Me` -- and the two `*Class` names it reaches are `ControlClass` (the
// module) and its base `GadgetClass`. The base is de-virtualised here the way
// `checkboxstub.h` de-virtualises `ToggleClass` for the sibling checkbox:
//
//   * `GadgetClass`'s constructor is `GADGET.CPP:109-117`, body verbatim.
//   * `GadgetClass`'s copy constructor is `GADGET.CPP:133-145`, body verbatim;
//     `ControlClass`'s copy constructor (`CONTROL.CPP:94-99`) calls it.
//   * `GadgetClass::Action` is `GADGET.CPP:391-403`, body verbatim.
//   * `GadgetClass::Draw_Me` is `GADGET.CPP:423-432`, body verbatim; the
//     module's `Draw_Me` calls it qualified and calls `Peer->Draw_Me()`
//     through the `Peer` link (`CONTROL.CPP:219-222`).
//   * `GadgetClass::Sticky_Process` is `GADGET.CPP:736-745` and `StuckOn` is
//     the shipped class-static (`GADGET.CPP:65`), body verbatim.
//   * `GadgetClass::Get_ID` is the shipped inline that answers 0
//     (`GADGET.H:136`); `ControlClass::Get_ID` overrides it with the ID.
//   * `GadgetClass::Peer_To_Peer` is the shipped empty base
//     (`GADGET.H:138`). The module is the class that *calls* it through the
//     `Peer` link, so the stub records each notification instead of leaving
//     it empty; the arithmetic above it stays the module's own.
//   * `NoInitClass` is `FUNCTION.H:188-192` (also `FTIMER.H:84-88`), the
//     in-place-construction tag `CONTROL.H:58` passes through.
//   * The shipped one-bit fields (`IsToRepaint`, `IsSticky`, `IsDisabled`) are
//     plain `unsigned` here: every one is read and written as a boolean in the
//     reached code, so the bit packing is not observable, and the translator
//     emits full-width fields anyway.
//
// The constants that are not transcribed from a header body:
//
//   * `KeyNumType` is `KEY.H:534-652`'s enum; this closure narrows it to the
//     two enumerators the unit names -- `KN_NONE` = 0 (`KEY.H:535`) and
//     `KN_BUTTON` = `WWKEY_BTN_BIT` = 0x8000 (`KEY.H:649`, `KEY.H:63`).
//   * `LEFTPRESS`/`RIGHTPRESS` are `GADGET.H:102,106` (0x0001, 0x0010);
//     `LEFTRELEASE` is the sticky mask's second bit (0x0004, `GADGET.H:104`).
//     The default flag pair `LEFTPRESS|RIGHTPRESS` is `CONTROL.H:59`'s.
//     The values are asserted by `tools/prepare_control.py` and by the
//     differential harness.
#ifndef CONTROLSTUB_H
#define CONTROLSTUB_H

#include <stdint.h>

/* `KEY.H:534-652`, narrowed to the two enumerators this unit names. */
typedef enum KeyNumType {
	KN_NONE   = 0,
	KN_BUTTON = 0x8000
} KeyNumType;

/* `GADGET.H:102-110`'s `FlagEnum`, the bits this unit names or passes. */
#define LEFTPRESS   0x0001
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `FUNCTION.H:188-192` -- the in-place-construction tag. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

class ControlClass;

/* `GADGET.H:96`'s base, flattened to the closure. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		GadgetClass(GadgetClass const & gadget);
		GadgetClass(NoInitClass const &) {};

		virtual void Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from);
		virtual unsigned Get_ID(void) const {return 0;};
		virtual int Draw_Me(int forced=false);

		/* `GADGET.H:164-167`: absolute screen coordinates. */
		int X;
		int Y;
		int Width;
		int Height;

		/* `GADGET.H:214`: the recognized event bits. */
		unsigned Flags;

		/* `GADGET.H:205,214,232`: the shipped one-bit flags, full width here. */
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		/* `GADGET.H:222`: the gadget the input system is stuck on. */
		static GadgetClass *StuckOn;

	protected:
		virtual void Sticky_Process(unsigned flags);
		virtual int Action(unsigned flags, KeyNumType &key);
};

/* `GADGET.CPP:109-117`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky)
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
}

/* `GADGET.CPP:133-145`, body verbatim. */
inline GadgetClass::GadgetClass(GadgetClass const & gadget)
{
	X = gadget.X;
	Y = gadget.Y;
	Width = gadget.Width;
	Height = gadget.Height;
	IsToRepaint = gadget.IsToRepaint;
	IsSticky = gadget.IsSticky;
	IsDisabled = gadget.IsDisabled;
	Flags = gadget.Flags;
}

/* `GADGET.CPP:391-403`, body verbatim. */
inline int GadgetClass::Action(unsigned flags, KeyNumType &)
{
	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

/* `GADGET.CPP:423-432`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `GADGET.CPP:736-745`, body verbatim. */
inline void GadgetClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `GADGET.H:138`'s empty base, recording the notification the module sends
** through `Peer`; defined in `controlstub.cpp`. */
void CNC_Control_Peer_Notify(unsigned flags, int key, unsigned from_id);

/* `CONTROL.H:55`'s `ControlClass` is the module's own header; the base
** `Peer_To_Peer` body lives in `controlstub.cpp`, where `ControlClass` is
** complete. */

#endif
