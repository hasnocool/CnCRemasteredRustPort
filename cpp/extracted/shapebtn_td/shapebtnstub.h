// The closure `shapebtn.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/SHAPEBTN.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 49 own live lines, and its live
// bodies are the two `ShapeButtonClass` constructors, `Set_Shape` and
// `Draw_Me`. The three `*Class` names it reaches are `ShapeButtonClass` (the
// module), `ToggleClass` (its immediate base) and `ControlClass` (the base
// whose `Draw_Me` the live body calls explicitly).
//
// The bases are de-virtualised here, the way `checkboxstub.h` does for the
// sibling checkbox and `txtlabelstub.h` does for the text label:
//
//   * `ControlClass`'s constructor is `CONTROL.CPP:70-74` + `GADGET.CPP:101-117`:
//     the gadget geometry, the sticky flag handling, and the control `ID`/
//     `Peer` pair. `Peer` is omitted because this unit never sets or reads it,
//     which makes the shipped `ControlClass::Draw_Me` (`CONTROL.CPP:193-199`)
//     reduce to `GadgetClass::Draw_Me` -- the flag gate transcribed below.
//   * `ToggleClass`'s constructor is `TOGGLE.CPP:62-67`: the left press/release
//     pair and the sticky flag, then the three toggle state bits.
//   * The shipped one-bit fields (`IsToRepaint`, `IsSticky`, `IsDisabled`,
//     `IsPressed`, `IsOn`, `IsToggleType`, `ReflectButtonState`) are plain
//     `unsigned` here: every one is read and written as a boolean in the
//     reached code, so the bit packing is not observable. (`ReflectButtonState`
//     itself stays where the shipped header declares it, in `shapebtn.h`.)
//
// The shape-file surface is the display layer this unit paints through, not its
// arithmetic. `Get_Build_Frame_Width`/`Get_Build_Frame_Height` are
// `TIBERIANDAWN/KEYFRAME.CPP:543-570`, bodies verbatim, over
// `KEYFRAME.CPP:46-54`'s `KeyFrameHeaderType`. `CC_Draw_Shape` is
// `FUNCTION.H:360`; `Conditional_Hide_Mouse`/`Conditional_Show_Mouse` are
// `WIN32LIB/MOUSE.H:116-117`; `LogicPage` and `SeenBuff` are
// `EXTERNS.H:361`'s `GraphicViewPortClass` objects, compared by address. They
// are declared here and defined in `shapebtnstub.cpp` as recorders, so the
// differential harness sees the painted calls without a screen.
//
// The shipped values are pinned:
//
//   * `UP_SHAPE`, `DOWN_SHAPE`, `DISABLED_SHAPE` are `SHAPEBTN.H:49-51`'s
//     first, second and third enumerators: 0, 1, 2.
//   * `WINDOW_MAIN` is the first `WindowNumberType` (`DEFINES.H:2056`), 0.
//   * `SHAPE_NORMAL` is `WIN32LIB/SHAPE.H:66`'s first flag, 0.
#ifndef SHAPEBTNSTUB_H
#define SHAPEBTNSTUB_H

#include <stdint.h>

/* `DEFINES.H:2056`'s `WindowNumberType`, narrowed to the value this unit passes. */
enum WindowNumberType {
	WINDOW_MAIN = 0
};

/* `WIN32LIB/SHAPE.H:66`'s `SHAPE_NORMAL`. */
enum ShapeFlags_Type {
	SHAPE_NORMAL = 0
};

/* `GADGET.H:110-118`'s event flags; the toggle passes press|release and sticky. */
#define CNC_LEFTPRESS   0x0001
#define CNC_LEFTRELEASE 0x0004
#define CNC_RIGHTPRESS  0x0010

/* `TIBERIANDAWN/KEYFRAME.CPP:46-54`, verbatim layout. */
typedef struct {
	unsigned short frames;
	unsigned short x;
	unsigned short y;
	unsigned short width;
	unsigned short height;
	unsigned short largest_frame_size;
	short				flags;
} KeyFrameHeaderType;

/* `TIBERIANDAWN/KEYFRAME.CPP:543-550`, body verbatim. */
inline unsigned short Get_Build_Frame_Width(void const *dataptr)
{
	if (dataptr) {
		return(((KeyFrameHeaderType const *)dataptr)->width);
	}
	return(0);
}

/* `TIBERIANDAWN/KEYFRAME.CPP:567-574`, body verbatim. */
inline unsigned short Get_Build_Frame_Height(void const *dataptr)
{
	if (dataptr) {
		return(((KeyFrameHeaderType const *)dataptr)->height);
	}
	return(0);
}

/* `EXTERNS.H:361`'s display surface; only its address is observed here. */
class GraphicViewPortClass {
	public:
};

/* `EXTERNS.H`'s `LogicPage` pointer and the `SeenBuff` page it may point at. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117`, declared only. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);

/* `FUNCTION.H:360`, narrowed to the six arguments this unit passes. */
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags);

/* `CONTROL.H:55`'s base, flattened to the closure. `ID` and `Peer` are omitted
** because this unit neither reads nor writes them; with `Peer` null the shipped
** `ControlClass::Draw_Me` is exactly the gadget flag gate. */
class ControlClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags = CNC_LEFTPRESS|CNC_RIGHTPRESS, int sticky = false);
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

/* `CONTROL.CPP:70-74` (the `ID` assignment and null `Peer` elided) +
** `GADGET.CPP:101-117`, bodies verbatim. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky)
{
	(void)id;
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

/* `CONTROL.CPP:193-199` with a null `Peer` + `GADGET.CPP:383-391`, body
** verbatim from the gadget flag gate. */
inline int ControlClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `TOGGLE.H:46`'s intermediate base, flattened to the closure. */
class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

/* `TOGGLE.CPP:62-67`, body verbatim (the base initialiser is
** `CONTROL.CPP`'s `LEFTPRESS|LEFTRELEASE` + sticky call). */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h)
	: ControlClass(id, x, y, w, h, CNC_LEFTPRESS|CNC_LEFTRELEASE, true)
{
	IsPressed = false;
	IsOn = false;
	IsToggleType = false;
}

#endif
