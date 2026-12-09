// The closure `txtlabel.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/TXTLABEL.CPP` is 22 own live lines: the constructor and the
// overridden `Draw_Me`. It includes `function.h`, the umbrella that pulls in the
// whole object model, but its live lines reach exactly four names through it:
//
//   * `GadgetClass`, the base it derives from -- the six-argument constructor is
//     the initialiser, and `GadgetClass::Draw_Me` is the flag gate the label
//     overrides. Both are transcribed here from `REDALERT/GADGET.CPP:109-115`
//     and `:423-431`, and the fields the module reads or writes are kept.
//   * `TextPrintType`, `DEFINES.H:2853`'s `unsigned short` bitmap. It is pinned
//     to 16 bits here rather than spelled as the shipped enum, because only its
//     width and its use as a value matter to this unit.
//   * `RemapControlType`, `DEFINES.H:3498`'s colour scheme. The label only
//     stores a pointer to one and forwards it to the renderer, so the struct's
//     field widths are pinned but nothing dereferences it.
//   * `Simple_Text_Print` / `Conquer_Clip_Text_Print`, `FUNCTION.H:597,603`'s
//     two renderers. `Draw_Me` chooses between them on `PixWidth == -1`; the
//     drawing itself is not this unit's arithmetic, so they are declared and
//     the differential harness records the call instead of painting.
//
// `TBLACK` is `WWSTD.H`'s first `ColorType` (0), which is the background both
// calls pass.
//
// Widths: `unsigned` is 4 bytes and `unsigned short` 2 bytes on both the
// shipped Win32 target and this host. The two shipped `unsigned long` fields,
// `UserData1`/`UserData2`, are pinned to 32 bits in `txtlabel.h` rather than
// left as the host's 64-bit `unsigned long`.
#ifndef TXTLABELSTUB_H
#define TXTLABELSTUB_H

#include <stdint.h>

// `DEFINES.H:2853`'s `TextPrintType` is `unsigned short`; the values are the
// shipped `TPF_*` bits and the label only stores and forwards them.
typedef unsigned short TextPrintType;

// `DEFINES.H:3498`'s colour scheme, widths preserved. The label only stores and
// forwards a pointer, so no field is read by this unit.
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char RemapTable[256];
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;

// `WWSTD.H`'s `ColorType`, first entry.
#define TBLACK 0

// The flag bits `GadgetClass`'s constructor and sticky handling use.
#define CNC_LEFTPRESS 0x0001
#define CNC_LEFTRELEASE 0x0004

// `REDALERT/GADGET.H:96`'s base class, narrowed to the closure.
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

// `REDALERT/GADGET.CPP:109-115`, body verbatim.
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

// `REDALERT/GADGET.CPP:423-431`, body verbatim.
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

// `FUNCTION.H:603,597`, the two renderers `Draw_Me` chooses between. They are
// declared, not defined: the differential harness supplies recorders so the
// chosen function and its arguments are observable without a screen.
void Simple_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag);
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, int width);

#endif
