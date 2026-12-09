// The closure `textbtn.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/TEXTBTN.CPP` is 137 own live lines: `TextButtonClass`'s three
// constructors, `Draw_Me`, both `Set_Text` overloads, `Draw_Background` and
// `Draw_Text`. It includes `function.h`, the umbrella that pulls in the whole
// object model. The `*Class` set measured in the unit's own live lines is
// `TextButtonClass` (the module), `ToggleClass` (its direct base),
// `ControlClass` (whose `Draw_Me` the module calls by name) and
// `GadgetClass` (the redraw gate).
//
// The bases are de-virtualised here, the way `shapebtnstub.h` and
// `checkboxstub.h` de-virtualise the sibling controls:
//
//   * `GadgetClass` is `GADGET.CPP:101-117`'s constructor, `:383-391`'s
//     `Draw_Me` flag gate and `:668-671`'s `Flag_To_Redraw`, body verbatim.
//   * `ControlClass` is `CONTROL.CPP:70-75`'s constructor (`ID` set, `Peer`
//     null) and its `Draw_Me`, which with a null `Peer` reduces to
//     `GadgetClass::Draw_Me`. The unit calls `ControlClass::Draw_Me` by name.
//   * `ToggleClass` is `TOGGLE.CPP:62-68`'s constructor over
//     `ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)` and its
//     three one-bit state fields.
//   * The shipped one-bit fields are plain `unsigned` here. Every one is read
//     and written as a boolean in the reached code, so the bit packing is not
//     observable, and the translator emits full-width fields anyway.
//
// The drawing surface is not this unit's arithmetic -- it is the display,
// font and dialog layer the button paints through. `Conditional_Hide_Mouse` /
// `Conditional_Show_Mouse` are `WIN32LIB/MOUSE.H`; `Draw_Box` is
// `FUNCTION.H:445`; `LogicPage` is `WIN32LIB/DRAWBUFF.H:62`'s
// `GraphicViewPortClass *`, whose `Draw_Rect` is the display buffer's;
// `String_Pixel_Width` / `FontYSpacing` / `FontHeight` are
// `WIN32LIB/FONT.H`; `Fancy_Text_Print` is `FUNCTION.H:448` (its `fore` is
// the shipped colour index, an `unsigned`, not a scheme pointer);
// `Text_String` is `INLINE.H`. They are declared here and defined in
// `textbtnstub.cpp` as recorders, so the differential harness sees the calls
// without a screen.
//
// The shipped values are pinned:
//
//   * `TPF_8POINT` 0x0002, `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010,
//     `TPF_CENTER` 0x0100, `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR`
//     0x2000 and `TPF_USE_GRAD_PAL` 0x4000, from `DEFINES.H:1893-1915`.
//     `TextPrintType` is the shipped `unsigned short`.
//   * `BOXSTYLE_DOWN` 0, `BOXSTYLE_RAISED` 1, `BOXSTYLE_DIS_RAISED` 4,
//     `BOXSTYLE_GREEN_DOWN` 6, `BOXSTYLE_GREEN_RAISED` 7 and
//     `BOXSTYLE_GREEN_DIS_RAISED` 9, from `DEFINES.H:1758-1773` (this game's
//     enum has twelve entries, not Red Alert's six).
//   * `TBLACK` 0, `GREEN` 3, `RED` 8, `BLACK` 12, `GREY` 13, `LTGREY` 14 and
//     `WHITE` 15, from `TIBERIANDAWN/WIN32LIB/WWSTD.H:203-219`; `DKGREY` is
//     `COMPAT.H:141`'s alias of `GREY`, and `CC_GREEN` is
//     `DEFINES.H:2810`'s alias of `GREEN`.
//   * `TXT_NONE` 0, from `CONQUER.H:16`.
#ifndef TEXTBTNSTUB_H
#define TEXTBTNSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:1893`'s `TextPrintType`, the bits this unit stores or tests. */
typedef unsigned short TextPrintType;
enum {
	TPF_8POINT        = 0x0002,
	TPF_6PT_GRAD      = 0x0006,
	TPF_NOSHADOW      = 0x0010,
	TPF_CENTER        = 0x0100,
	TPF_MEDIUM_COLOR  = 0x1000,
	TPF_BRIGHT_COLOR  = 0x2000,
	TPF_USE_GRAD_PAL  = 0x4000
};

/* `DEFINES.H:1758`'s `BoxStyleEnum`, all twelve entries. */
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

/* `WWSTD.H:203-219`'s `ColorType`, the entries this unit passes. */
enum ColorType {
	TBLACK = 0,
	GREEN = 3,
	RED = 8,
	BLACK = 12,
	GREY = 13,
	LTGREY = 14,
	WHITE = 15
};

/* `COMPAT.H:141` maps `DKGREY` onto `GREY`. */
#define DKGREY GREY

/* `DEFINES.H:2810`'s control colour. */
#define CC_GREEN GREEN

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `WIN32LIB/GBUFFER.H`'s display surface, narrowed to the member reached. */
class GraphicViewPortClass {
	public:
		void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H` and `FUNCTION.H:445`, declared only. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);

/* `WIN32LIB/FONT.H`. `FontHeight` is the shipped `char`. */
unsigned int String_Pixel_Width(char const *string);
extern int FontYSpacing;
extern char FontHeight;

/* `FUNCTION.H:448`. */
void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, ...);

/* `INLINE.H`. The shipped body reads a string table; the stub supplies a
** deterministic per-id string and records the requested id. */
char const * Text_String(int string);

/* `GADGET.H:96`'s base, narrowed to the closure. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004
		} FlagEnum;

		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);
		virtual int Draw_Me(int forced=false);
		virtual void Flag_To_Redraw(void);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
		unsigned Flags;
};

/* `GADGET.CPP:101-117`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky)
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

/* `GADGET.CPP:383-391`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `GADGET.CPP:668-671`, body verbatim. */
inline void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `CONTROL.H:53`'s base, narrowed to the closure. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=0x0001|0x0004, int sticky=false);
		virtual int Draw_Me(int forced=false);

		unsigned ID;
};

/* `CONTROL.CPP:70-75`; `Peer` is null and omitted, since nothing here sets
** it. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) : GadgetClass(x, y, w, h, flags, sticky)
{
	ID = id;
}

/* `CONTROL.CPP`'s `Draw_Me` with a null `Peer`, body verbatim otherwise. */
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

/* `TOGGLE.CPP:62-68`, body verbatim. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, 0x0001|0x0004, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
}

#endif
