// The closure `edit.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/EDIT.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is **155 own live lines**, and the
// three `*Class` names it reaches are `EditClass` (the module), `ControlClass`
// (its base) and `GadgetClass` (the base of the base). The chain is
// de-virtualised here the way `checkboxstub.h` and `controlstub.h` do for the
// sibling controls:
//
//   * `GadgetClass` is `GADGET.CPP:109-117`'s constructor, `:391-403`'s
//     `Action`, `:423-432`'s `Draw_Me`, `:713-716`'s `Flag_To_Redraw`,
//     `:736-745`'s `Sticky_Process`, `:763-779`'s `Set_Focus`,
//     `:794-801`'s `Clear_Focus` and `:818-823`'s `Has_Focus`, body verbatim;
//     `Get_Color_Scheme` is the inline `GADGET.H:157-158`.
//   * `ControlClass` is `CONTROL.CPP:70-74`'s constructor, `:122-146`'s
//     `Action` and `:217-223`'s `Draw_Me`, body verbatim. `Peer_To_Peer` is the
//     shipped empty base (`GADGET.H:138`).
//   * The shipped one-bit fields are plain `unsigned` here: every one is read
//     and written as a boolean in the reached code, so the bit packing is not
//     observable.
//
// The drawing, font and keyboard surfaces are seams, declared here and defined
// in `editstub.cpp` as recorders:
//
//   * `LogicPage` is `WIN32LIB/DRAWBUFF.H:62`; `Conditional_Hide_Mouse` /
//     `Conditional_Show_Mouse` are `WIN32LIB/MOUSE.H:116-117`; `Draw_Box` is
//     `FUNCTION.H:598`; `Conquer_Clip_Text_Print` is `FUNCTION.H:597`;
//     `String_Pixel_Width` / `Char_Pixel_Width` / `FontHeight` / `FontXSpacing`
//     are `WIN32LIB/FONT.H:70-106`.
//   * `Keyboard->To_ASCII` is `JSHELL.H:91`, whose Win32 body asks Windows for
//     the translation. The harness knob stands in for the OS input queue, the
//     same seam `connectstub.h` uses for `TickCount`.
//
// The shipped values are pinned:
//
//   * `KN_NONE` 0, `KN_BUTTON` 0x8000, `KN_ESC`/`KA_ESC` 0x101B,
//     `KN_RETURN`/`KA_RETURN` 0x100D, `KN_BACKSPACE`/`KA_BACKSPACE` 0x1008,
//     `WWKEY_VK_BIT` 0x1000 (`WIN32LIB/KEYBOARD.H:42,486-489,530,545,575,615`).
//   * `TPF_CENTER` 0x0100 and `TPF_BRIGHT_COLOR` 0x2000 (`DEFINES.H:2871,2874`).
//   * `BOXSTYLE_BOX` 4 (`DEFINES.H:2655`), `TBLACK` 0 (`WIN32LIB/WWSTD.H:322`).
#ifndef EDITSTUB_H
#define EDITSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <ctype.h>

/* `WIN32LIB/KEYBOARD.H:40-46`: the key bits this unit names. */
#define WWKEY_VK_BIT 0x1000

/* `KEY.H:386-...`'s `KeyASCIIType`, the three values `Handle_Key` switches on.
** `KA_*` values are the shipped `VK_* | WWKEY_VK_BIT` spellings. */
typedef enum KeyASCIIType {
	KA_ESC       = 0x1B | 0x1000,
	KA_RETURN    = 0x0D | 0x1000,
	KA_BACKSPACE = 0x08 | 0x1000
} KeyASCIIType;

/* `KEY.H:534-655`'s `KeyNumType`, the values the edit unit compares. */
typedef enum KeyNumType {
	KN_NONE      = 0,
	KN_BUTTON    = 0x8000,
	KN_ESC       = 0x1B | 0x1000,
	KN_RETURN    = 0x0D | 0x1000,
	KN_BACKSPACE = 0x08 | 0x1000
} KeyNumType;

/* `DEFINES.H:2853`'s `TextPrintType`, the bits this unit stores or tests. */
typedef unsigned short TextPrintType;
enum {
	TPF_8POINT       = 0x0002,
	TPF_CENTER       = 0x0100,
	TPF_BRIGHT_COLOR = 0x2000
};

/* `DEFINES.H:2650-2658`'s `BoxStyleEnum`. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_DIS_DOWN = 2,
	BOXSTYLE_DIS_RAISED = 3,
	BOXSTYLE_BOX = 4,
	BOXSTYLE_BORDER = 5,
	BOXSTYLE_COUNT = 6
};

/* `WIN32LIB/WWSTD.H:322`: the first colour entry. */
enum ColorType {
	TBLACK = 0
};

/* `DEFINES.H:3498`'s colour scheme, widths preserved. The unit only stores and
** forwards a pointer. */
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

class KeyboardClass;

/* `JSHELL.H:59-99` / `EXTERNS.H:160`: the keyboard the unit reads. */
class KeyboardClass {
	public:
		KeyASCIIType To_ASCII(KeyNumType key);
};

extern KeyboardClass *Keyboard;

/* `WIN32LIB/GBUFFER.H`'s display surface, narrowed to the member reached. */
class GraphicViewPortClass {
	public:
		void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H:127`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117`, `FUNCTION.H:597-598`. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back=TBLACK,
	TextPrintType flag=TPF_8POINT, int width=-1, int const * tabs=0);

/* `WIN32LIB/FONT.H:70-106`. */
unsigned int String_Pixel_Width(char const * string);
int Char_Pixel_Width(char chr);
extern int FontXSpacing;
extern char FontHeight;

/* `GADGET.H:96`'s base, flattened to the closure. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004,
			RIGHTPRESS  = 0x0010,
			KEYBOARD    = 0x0100
		} FlagEnum;

		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);

		virtual void Peer_To_Peer(unsigned, KeyNumType &, class ControlClass &) {};
		virtual unsigned Get_ID(void) const {return 0;};
		virtual void Flag_To_Redraw(void);
		virtual void Set_Focus(void);
		virtual void Clear_Focus(void);
		virtual bool Has_Focus(void);
		virtual int Draw_Me(int forced=false);

		static RemapControlType * Get_Color_Scheme(void)
			{return(ColorScheme);}

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		static GadgetClass * StuckOn;
		static GadgetClass * Focused;
		static RemapControlType * ColorScheme;

	protected:
		virtual void Sticky_Process(unsigned flags);
		virtual int Action(unsigned flags, KeyNumType & key);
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

/* `GADGET.CPP:713-716`, body verbatim. */
inline void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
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

/* `GADGET.CPP:763-779`, body verbatim. */
inline void GadgetClass::Set_Focus(void)
{
	if (Focused) {
		Focused->Flag_To_Redraw();
		Focused->Clear_Focus();
	}
	Flags |= KEYBOARD;
	Focused = this;
}

/* `GADGET.CPP:794-801`, body verbatim. */
inline void GadgetClass::Clear_Focus(void)
{
	if (Focused == this) {
		Flags &= ~KEYBOARD;
		Focused = 0;
	}
}

/* `GADGET.CPP:818-823`, body verbatim. */
inline bool GadgetClass::Has_Focus(void)
{
	return(this == Focused);
}

/* `CONTROL.H:55`'s `ControlClass`, flattened to the closure. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		virtual void Make_Peer(GadgetClass & gadget);
		virtual int Draw_Me(int forced=false);

		unsigned ID;

	protected:
		virtual unsigned Get_ID(void) const;
		virtual int Action(unsigned flags, KeyNumType & key);

		GadgetClass * Peer;
};

/* `CONTROL.CPP:70-74`, body verbatim. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
}

/* `CONTROL.CPP:122-146`, body verbatim. */
inline int ControlClass::Action(unsigned flags, KeyNumType & key)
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

	return(GadgetClass::Action(flags, key));
}

/* `CONTROL.CPP:189-192`, body verbatim. */
inline unsigned ControlClass::Get_ID(void) const
{
	return(ID);
}

/* `CONTROL.CPP:217-223`, body verbatim. */
inline int ControlClass::Draw_Me(int forced)
{
	if (Peer) {
		Peer->Draw_Me();
	}
	return(GadgetClass::Draw_Me(forced));
}

/* `CONTROL.CPP:166-169`, body verbatim. */
inline void ControlClass::Make_Peer(GadgetClass & gadget)
{
	Peer = &gadget;
}

#endif
