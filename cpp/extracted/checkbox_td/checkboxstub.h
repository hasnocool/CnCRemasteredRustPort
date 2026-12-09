// The closure `checkbox.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/CHECKBOX.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 15 own live lines, and its only
// live body is `CheckBoxClass::Draw_Me`. The two `*Class` names it reaches are
// `CheckBoxClass` (the module) and `ToggleClass` (its base).
//
// The base is de-virtualised here, the way `txtlabelstub.h` de-virtualises
// `GadgetClass` for the sibling text label:
//
//   * `ToggleClass`'s constructor is `CONTROL.CPP:70-74` +
//     `GADGET.CPP:101-117` + `TOGGLE.CPP:62-67`, with the `Peer` pointer left
//     out because this unit never sets it, so the shipped
//     `ControlClass::Draw_Me` reduces to `GadgetClass::Draw_Me`.
//   * `ToggleClass::Draw_Me` is the same reduction, body verbatim from
//     `GADGET.CPP:383-391`.
//   * The shipped one-bit fields (`IsPressed`, `IsOn`, `IsToggleType`,
//     `IsToRepaint`, `IsSticky`, `IsDisabled`) are plain `unsigned` here: every
//     one is read and written as a boolean in the reached code, so the bit
//     packing is not observable, and the translator emits full-width fields
//     anyway.
//
// The drawing surface is not this unit's arithmetic -- it is the display and
// dialog layer the checkbox paints through. `Hide_Mouse`/`Show_Mouse` are
// `WIN32LIB/MOUSE.H:114-117`; `Draw_Box` is `FUNCTION.H:445`; `LogicPage` is
// `WIN32LIB/DRAWBUFF.H:62`'s `GraphicViewPortClass *`, whose `Fill_Rect` and
// `Draw_Line` are `WIN32LIB/GBUFFER.H:298,300`. They are declared here and
// defined in `checkboxstub.cpp` as recorders, so the differential harness sees
// the painted calls without a screen.
//
// The shipped values are pinned:
//
//   * `BOXSTYLE_GREEN_DOWN` is the seventh `BoxStyleEnum` enumerator
//     (`DEFINES.H:1758-1773`), so 6.
//   * `DKGREY` is `COMPAT.H:141`'s `GREY`; `BLACK` is `WWSTD.H:203-219`'s
//     twelfth enumerator. `GREY` is 13 and `BLACK` is 12.
#ifndef CHECKBOXSTUB_H
#define CHECKBOXSTUB_H

#include <stdint.h>

/* `DEFINES.H:1758`'s `BoxStyleEnum`, narrowed to the value this unit passes. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_BLUE_UP = 2,
	BOXSTYLE_DIS_DOWN = 3,
	BOXSTYLE_DIS_RAISED = 4,
	BOXSTYLE_RAISED_ARROW = 5,
	BOXSTYLE_GREEN_DOWN = 6,
	BOXSTYLE_GREEN_RAISED = 7,
	BOXSTYLE_GREEN_DIS_DOWN = 8,
	BOXSTYLE_GREEN_DIS_RAISED = 9,
	BOXSTYLE_GREEN_BOX = 10,
	BOXSTYLE_GREEN_BORDER = 11,
	BOXSTYLE_COUNT = 12
};

/* `WWSTD.H`'s `ColorType`; `COMPAT.H:141` maps `DKGREY` onto `GREY`. */
#define BLACK  12
#define DKGREY 13

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the two calls the
** checkbox makes. The bodies live in `checkboxstub.cpp` as recorders. */
class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62`. */
extern GraphicViewPortClass *LogicPage;

/* `WIN32LIB/MOUSE.H:114-117` and `FUNCTION.H:445`, declared only. */
void Hide_Mouse(void);
void Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);

/* `TOGGLE.H:46`'s base, flattened to the closure. */
class ToggleClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);
		virtual int Draw_Me(int forced=false);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;

		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
};

/* `CONTROL.CPP:70-74` (ID and a null `Peer`) + `GADGET.CPP:101-117` +
** `TOGGLE.CPP:62-67`; the checkbox's own constructor passes `7, 7` and the
** sticky left-button pair. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h)
{
	(void)id;
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = 0x0001 | 0x0004;
	IsToRepaint = false;
	IsSticky = true;
	IsDisabled = false;

	if (IsSticky) {
		Flags |= 0x0001 | 0x0004;
	}

	IsPressed = false;
	IsOn = false;
	IsToggleType = false;
}

/* `GADGET.CPP:383-391` -- what `ControlClass::Draw_Me` reduces to when `Peer`
** is null. */
inline int ToggleClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

#endif
