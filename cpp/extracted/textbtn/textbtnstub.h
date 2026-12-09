// The closure `textbtn.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/TEXTBTN.CPP` is 102 own live lines: `TextButtonClass`'s three
// constructors, `Draw_Me`, both `Set_Text` overloads, `Draw_Background` and
// `Draw_Text`. It includes `function.h`, the umbrella that pulls in the whole
// object model. The `*Class` set measured in the unit's own live lines is
// `TextButtonClass` (the module), `ToggleClass` (its direct base),
// `ControlClass` (whose `Draw_Me` the module calls by name) and
// `GadgetClass` (`Get_Color_Scheme` and the redraw gate).
//
// The bases are de-virtualised here, the way `shapebtnstub.h` and
// `checkboxstub.h` de-virtualise the sibling controls:
//
//   * `GadgetClass` is `GADGET.CPP:109-117`'s constructor, `:423-431`'s
//     `Draw_Me` flag gate and `GADGET.H:157`'s `Get_Color_Scheme`, body
//     verbatim.
//   * `ControlClass` is `CONTROL.CPP:70-74`'s constructor (`ID` set, `Peer`
//     null) and `:217-223`'s `Draw_Me`, which with a null `Peer` reduces to
//     `GadgetClass::Draw_Me`. The unit calls `ControlClass::Draw_Me` by name.
//   * `ToggleClass` is `TOGGLE.CPP:62-67`'s constructor over
//     `ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true)` and its
//     three one-bit state fields.
//   * The shipped one-bit fields are plain `unsigned` here. Every one is read
//     and written as a boolean in the reached code, so the bit packing is not
//     observable, and the translator emits full-width fields anyway.
//
// The drawing surface is not this unit's arithmetic -- it is the display,
// font and dialog layer the button paints through. `Conditional_Hide_Mouse` /
// `Conditional_Show_Mouse` are `WIN32LIB/MOUSE.H:116-117`; `Draw_Box` is
// `FUNCTION.H:598`; `LogicPage` is `WIN32LIB/DRAWBUFF.H:62`'s
// `GraphicViewPortClass *`, whose `Draw_Rect` is `WIN32LIB/GBUFFER.H:298`;
// `String_Pixel_Width` / `FontYSpacing` / `FontHeight` are
// `WIN32LIB/FONT.H:71,104,106`; `Fancy_Text_Print` is `FUNCTION.H:601`;
// `Text_String` is `INLINE.H:921`. They are declared here and defined in
// `textbtnstub.cpp` as recorders, so the differential harness sees the calls
// without a screen.
//
// The shipped values are pinned:
//
//   * `TPF_8POINT` 0x0002, `TPF_CENTER` 0x0100, `TPF_MEDIUM_COLOR` 0x1000,
//     `TPF_BRIGHT_COLOR` 0x2000 and `TPF_USE_GRAD_PAL` 0x4000, from
//     `DEFINES.H:2853-2876`. `TextPrintType` is the shipped `unsigned short`.
//   * `BOXSTYLE_DOWN` 0, `BOXSTYLE_RAISED` 1, `BOXSTYLE_DIS_RAISED` 3, from
//     `DEFINES.H:2650-2658` (`WOLAPI_INTEGRATION` is not defined, so the
//     disabled branch is `BOXSTYLE_DIS_RAISED`).
//   * `TBLACK` 0 and `BLACK` 12, from `TIBERIANDAWN/WIN32LIB/WWSTD.H:203,215`
//     (`ColorType` is the shared `WWSTD.H` enum).
//   * `TXT_NONE` 0, from `CONQUER.H:16`.
#ifndef TEXTBTNSTUB_H
#define TEXTBTNSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:2853`'s `TextPrintType`, the five bits this unit stores or
** tests. */
typedef unsigned short TextPrintType;
enum {
	TPF_8POINT        = 0x0002,
	TPF_CENTER        = 0x0100,
	TPF_MEDIUM_COLOR  = 0x1000,
	TPF_BRIGHT_COLOR  = 0x2000,
	TPF_USE_GRAD_PAL  = 0x4000
};

/* `DEFINES.H:2650`'s `BoxStyleEnum`; `WOLAPI_INTEGRATION` is not defined, so
** the disabled branch selects `BOXSTYLE_DIS_RAISED` = 3. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_DIS_DOWN = 2,
	BOXSTYLE_DIS_RAISED = 3,
	BOXSTYLE_BOX = 4,
	BOXSTYLE_BORDER = 5,
	BOXSTYLE_COUNT = 6
};

/* `WWSTD.H:203-219`'s `ColorType`, the two entries this unit passes. */
enum ColorType {
	TBLACK = 0,
	BLACK = 12
};

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `DEFINES.H:3498`'s colour scheme, widths preserved. The button only stores
** and forwards a pointer, so nothing here dereferences it. */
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

/* `WIN32LIB/GBUFFER.H`'s display surface, narrowed to the member reached. */
class GraphicViewPortClass {
	public:
		void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H:127`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117` and `FUNCTION.H:598`, declared only. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);

/* `WIN32LIB/FONT.H:71`, `:104`, `:106`. `FontHeight` is the shipped `char`. */
unsigned int String_Pixel_Width(char const *string);
extern int FontYSpacing;
extern char FontHeight;

/* `FUNCTION.H:601`. */
void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...);

/* `INLINE.H:921`. The shipped body reads a string table; the stub supplies a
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

		static RemapControlType * Get_Color_Scheme(void)
			{return(ColorScheme);}

		int X;
		int Y;
		int Width;
		int Height;

		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;
		unsigned Flags;

		static RemapControlType * ColorScheme;
};

/* `GADGET.CPP:109-117`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky)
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

/* `GADGET.CPP:423-431`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* `GADGET.CPP:713-716`, body verbatim. */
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
