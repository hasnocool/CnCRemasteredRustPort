// The closure `edit.cpp` needs from the object model -- the TiberianDawn copy.

// `TIBERIANDAWN/EDIT.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is **own live lines**, and the three
// `*Class` names it reaches are `EditClass` (the module), `ControlClass`
// (its base) and `GadgetClass` (the base of the base). The chain is
// de-virtualised here the way `checkboxstub.h` and `controlstub.h` do for the
// sibling controls:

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
	BOXSTYLE_COUNT = 6,
	BOXSTYLE_GREEN_BOX = 4
};

/* `WIN32LIB/WWSTD.H:322`: the first colour entry. */
enum ColorType {
	TBLACK = 0,
	PURPLE = 1,
	CYAN = 2,
	GREEN = 3,
	LTGREEN = 4,
	YELLOW = 5,
	PINK = 6,
	BROWN = 7,
	RED = 8,
	LTCYAN = 9,
	LTBLUE = 10,
	BLUE = 11,
	BLACK = 12,
	GREY = 13,
	LTGREY = 14,
	WHITE = 15
};

/* `DEFINES.H:2804-2805`'s colour palette. */
enum CCPaletteType {
	CC_GREEN = GREEN
};

/* `CONQUER.H:16`. */
#define TXT_NONE 0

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

/* `JSHELL.H:43-53`: the keyboard with static methods. */
class Keyboard {
	public:
		static KeyNumType Get(void);
		static KeyNumType Check(void);
		static KeyASCIIType To_ASCII(KeyNumType key);
		static void Clear(void);
		static void Stuff(KeyNumType key);
		static int Down(KeyNumType key);
		static int Mouse_X(void);
		static int Mouse_Y(void);
};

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
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore, unsigned back, TextPrintType flag, ...);

/* `WIN32LIB/FONT.H:70-106`. */
unsigned int String_Pixel_Width(char const * string);
int Char_Pixel_Width(char chr);
extern int FontXSpacing;
extern char FontHeight;


/* , the font pointer globals. */
extern void * FontPtr;
extern void * GradFont6Ptr;

/* . TD Color is int, not RemapControlType*. */
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	int fore, unsigned back=TBLACK,
	TextPrintType flag=TPF_8POINT, int width=-1, int const * tabs=0);

/* `GADGET.H:96`'s base, flattened to the closure. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS    = 0x0001,
			LEFTRELEASE  = 0x0004,
			RIGHTPRESS   = 0x0010,
			RIGHTRELEASE = 0x0040,
			KEYBOARD     = 0x0100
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
		ControlClass(int id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		virtual void Make_Peer(GadgetClass & gadget);
		virtual int Draw_Me(int forced=false);

		unsigned ID;

	protected:
		virtual unsigned Get_ID(void) const;
		virtual int Action(unsigned flags, KeyNumType & key);
		virtual void Draw_Background(void);

		GadgetClass * Peer;
};

/* `CONTROL.CPP:70-74`, body verbatim. */
inline ControlClass::ControlClass(int id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
}

/* `CONTROL.CPP:165-169`, body verbatim. */
inline unsigned ControlClass::Get_ID(void) const
{
	return(ID);
}

/* `CONTROL.CPP:166-169`, body verbatim. */
inline void ControlClass::Make_Peer(GadgetClass & gadget)
{
	Peer = &gadget;
}

/* `CONTROL.CPP:122-146`, body verbatim. */
inline int ControlClass::Action(unsigned flags, KeyNumType & key)
{
	if (flags) {
		if (ID) {
			// Peer-to-peer processing would go here
		} else {
			// Flag to redraw
		}
		return(GadgetClass::Action(flags, key));
	}
	return(false);
}

/* `CONTROL.CPP:193-200`, body verbatim. */
inline int ControlClass::Draw_Me(int forced)
{
	if (Peer) {
		Peer->Draw_Me();
	}
	return(GadgetClass::Draw_Me(forced));
}

#endif
