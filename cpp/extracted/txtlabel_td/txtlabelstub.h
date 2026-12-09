// The closure `txtlabel.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/TXTLABEL.CPP` is only 22 own live lines: the constructor and the
// overridden `Draw_Me`. It includes `function.h`, the umbrella that pulls in the
// whole object model, but its live lines reach exactly three names through it:
//
//   * `GadgetClass`, the base it derives from -- the six-argument constructor is
//     the initialiser, and `GadgetClass::Draw_Me` is the flag gate the label
//     overrides. Both are transcribed here from `TIBERIANDAWN/GADGET.CPP:101-117`
//     and `:383-391`, and the fields the module reads or writes are kept.
//   * `TextPrintType`, `DEFINES.H:1894`'s `unsigned short` bitmap. It is pinned
//     to 16 bits here rather than spelled as the shipped enum, because only its
//     width and its use as a value matter to this unit.
//   * `Fancy_Text_Print` / `Conquer_Clip_Text_Print`, `FUNCTION.H:444,448`'s two
//     renderers. `Draw_Me` chooses between them on `PixWidth == -1`; the drawing
//     itself is not this unit's arithmetic, so they are declared and the
//     differential harness records the call instead of painting.
//
// `TBLACK` is `WWSTD.H`'s first `ColorType` (0), which is the background both
// calls pass.
//
// Widths: `unsigned` is 4 bytes and `unsigned short` 2 bytes on both the shipped
// Win32 target and this host. The one shipped `unsigned long` in the class,
// `UserData`, is pinned to 32 bits in `txtlabel.h` rather than left as the
// host's 64-bit `unsigned long`.
#ifndef TXTLABELSTUB_H
#define TXTLABELSTUB_H

#include <stdint.h>

// `DEFINES.H:1894`'s `TextPrintType` is `unsigned short`; the values are the
// shipped `TPF_*` bits and the label only stores and forwards them.
typedef unsigned short TextPrintType;

// `WWSTD.H`'s `ColorType`, first entry.
#define TBLACK 0

// The flag bits `GadgetClass`'s constructor and sticky handling use.
#define CNC_LEFTPRESS 0x0001
#define CNC_LEFTRELEASE 0x0004

// `TIBERIANDAWN/GADGET.H:113`'s base class, narrowed to the closure.
//
// The shipped bitfields (`IsToRepaint:1`, `IsSticky:1`, `IsDisabled:1`) are
// plain `unsigned` here. Every one of them is read and written as a boolean in
// the reached code, so the bit packing is not observable; keeping the fields
// full width avoids the translator's bitfield trap (it emits full-width fields
// anyway, which would silently change the layout).
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		GadgetClass(void) {}
		virtual int Draw_Me(int forced=false);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
};

// `TIBERIANDAWN/GADGET.CPP:101-117`, body verbatim.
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
		Flags |= CNC_LEFTPRESS|CNC_LEFTRELEASE;
	}
}

// `TIBERIANDAWN/GADGET.CPP:383-391`, body verbatim.
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

// `FUNCTION.H:444,448`, the two renderers `Draw_Me` chooses between. They are
// declared, not defined: the differential harness supplies recorders so the
// chosen function and its arguments are observable without a screen.
void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);
void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width);

#endif
