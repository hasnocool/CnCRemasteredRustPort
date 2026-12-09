// The closure `shapebtn.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/SHAPEBTN.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 47 own live lines, and its class set
// is `ShapeButtonClass` (the module), `ToggleClass` (its direct base) and
// `ControlClass` (the base whose `Draw_Me` the module calls by name).
//
// The bases are de-virtualised here, the way `checkboxstub.h` and
// `txtlabelstub.h` de-virtualise the sibling controls:
//
//   * `GadgetClass` is `GADGET.CPP:101-117`'s constructor and `:423-430`'s
//     `Draw_Me` flag gate, body verbatim.
//   * `ControlClass` is `CONTROL.CPP:70-74`'s constructor (`ID` set, `Peer`
//     null) and `:217-223`'s `Draw_Me`, which with a null `Peer` reduces to
//     `GadgetClass::Draw_Me`.
//   * `ToggleClass` is `TOGGLE.CPP:62-67`'s constructor over
//     `ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)`.
//   * The shipped one-bit fields are plain `unsigned` here. Every one is read
//     and written as a boolean in the reached code, so the bit packing is not
//     observable, and the translator emits full-width fields anyway.
//
// The drawing surface is not this unit's arithmetic -- it is the display and
// shape layers the button paints through. `Conditional_Hide_Mouse` /
// `Conditional_Show_Mouse` are `WIN32LIB/MOUSE.H:116-117`; `CC_Draw_Shape` is
// `FUNCTION.H:547`; `Get_Build_Frame_Width` / `Get_Build_Frame_Height` are
// `2KEYFRAM.CPP:543-...`, which read the `KeyFrameHeaderType` width/height at
// byte offsets 6 and 8. They are declared here and defined in
// `shapebtnstub.cpp` as recorders, so the differential harness sees the calls
// without a screen.
//
// The shipped values are pinned:
//
//   * `WINDOW_MAIN` is the first `WindowNumberType` enumerator
//     (`DEFINES.H:3016`), so 0.
//   * `SHAPE_NORMAL` is `WIN32LIB/SHAPE.H:65`, 0x0000.
//   * `UP_SHAPE`, `DOWN_SHAPE`, `DISABLED_SHAPE` are the module header's
//     enumerators, 0, 1 and 2.
#ifndef SHAPEBTNSTUB_H
#define SHAPEBTNSTUB_H

#include <stdint.h>

/* `DEFINES.H:3015`'s `WindowNumberType`, narrowed to the value this unit passes. */
enum WindowNumberType {
	WINDOW_MAIN = 0
};

/* `WIN32LIB/SHAPE.H:63`'s `ShapeFlags_Type`, narrowed to the value passed. */
enum ShapeFlags_Type {
	SHAPE_NORMAL = 0x0000
};

/* `WIN32LIB/GBUFFER.H`'s display surface, narrowed to identity only. The
** module compares `LogicPage` with `&SeenBuff` and never calls a member. */
class GraphicViewPortClass {
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H:127`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117` and `FUNCTION.H:547`, declared only. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags);

/* `FUNCTION.H:721-722`; `2KEYFRAM.CPP:543` reads the keyframe header. */
unsigned short Get_Build_Frame_Width(void const * dataptr);
unsigned short Get_Build_Frame_Height(void const * dataptr);

/* `GADGET.H:96`'s base, narrowed to the closure. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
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
		Flags |= 0x0001 | 0x0004;
	}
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

/* `CONTROL.H:55`'s base, narrowed to the closure. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=0x0001|0x0004, int sticky=false);
		virtual int Draw_Me(int forced=false);

		unsigned ID;
};

/* `CONTROL.CPP:70-74`; `Peer` is null and omitted, since nothing here sets it. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) : GadgetClass(x, y, w, h, flags, sticky)
{
	ID = id;
}

/* `CONTROL.CPP:217-223` with a null `Peer`, body verbatim otherwise. */
inline int ControlClass::Draw_Me(int forced)
{
	return(GadgetClass::Draw_Me(forced));
}

/* `TOGGLE.H:46`'s base, narrowed to the closure. */
class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

/* `TOGGLE.CPP:62-67`, body verbatim. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, 0x0001|0x0004, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
}

#endif
