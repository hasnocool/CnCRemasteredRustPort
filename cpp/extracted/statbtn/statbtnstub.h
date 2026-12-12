#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `statbtn.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/STATBTN.CPP` is 82 own live lines: `StaticButtonClass`'s two
// constructors, `Draw_Me`, `Set_Text`, `Draw_Background` and `Draw_Text`. It
// includes `function.h`, the umbrella that pulls in the whole object model, but
// its live lines reach exactly this closure:
//
//   * `GadgetClass`, the base it derives from -- the five-argument constructor
//     is the initialiser, `Draw_Me` is the redraw flag gate, `Flag_To_Redraw`
//     sets the flag, and `Get_Color_Scheme` supplies the remap pointer
//     `Draw_Text` forwards. All four are transcribed here from
//     `REDALERT/GADGET.CPP` / `GADGET.H`.
//   * `TextPrintType`, `DEFINES.H:2853`'s `unsigned short` bitmap, narrowed to
//     the three shipped bits this unit tests or stores: `TPF_8POINT` = 0x0002,
//     `TPF_CENTER` = 0x0100, `TPF_RIGHT` = 0x0200.
//   * `Buffer`, `BUFF.H:58`'s pointer/size/ownership holder. `Draw_Background`
//     placement-constructs `Buffer(Width*Height)`, tests `Get_Buffer`, captures
//     the screen through `LogicPage->To_Buffer`, restores through
//     `Buffer_To_Page`, and `Set_Text(resize)` resets it with `Buffer()`.
//   * `GraphicViewPortClass` / `LogicPage` / `SeenBuff`, `DRAWBUFF.H:62` and
//     `EXTERNS.H:127`, whose identity comparison gates the mouse hiding and
//     whose `To_Buffer`/`Lock`/`Unlock` are the capture calls.
//   * `String_Pixel_Width` (`FONT.H:71`), `FontHeight` (`FONT.H:106`, a
//     `char`), `FontYSpacing` (`FONT.H:104`), `Fancy_Text_Print`
//     (`FUNCTION.H:601`), `Buffer_To_Page` (`DRAWBUFF.H:42`) and
//     `Conditional_Hide_Mouse`/`Conditional_Show_Mouse` (`MOUSE.H:116-117`).
//
// The display calls are the display layer's arithmetic, not this unit's. They
// are declared here and defined in `statbtnstub.cpp` as recorders so the
// differential harness can observe what the button asked for without a screen.
// The `Buffer` declarations are likewise backed by the shipped bodies in
// `statbtnstub.cpp`; the Rust side models the same pointer/size contract with
// its own recorders.
//
// Widths: `unsigned` is 4 bytes and `unsigned short` 2 bytes on both the
// shipped Win32 target and this host. `long` is 4 bytes on Win32 and 8 on this
// host, so `Buffer::Size` is pinned to `int32_t` here, as `GadgetClass`'s
// `unsigned` fields are pinned to `uint32_t`.
#ifndef STATBTNSTUB_H
#define STATBTNSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <new>

/* `DEFINES.H:2853`'s `TextPrintType` is `unsigned short`; these are the three
** shipped bits this unit tests or stores. */
typedef unsigned short TextPrintType;
enum {
	TPF_8POINT = 0x0002,
	TPF_CENTER = 0x0100,
	TPF_RIGHT  = 0x0200
};

/* `WWSTD.H`'s `ColorType`, first entry. */
#define TBLACK 0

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

/* `WIN32LIB/GBUFFER.H`'s display surface, narrowed to the members reached. */
class GraphicViewPortClass {
	public:
		cnc_long To_Buffer(int x, int y, int w, int h, void *buff, cnc_long size);
		int Lock(void);
		int Unlock(void);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H:127`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117`. */
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);

/* `BUFF.H:58`'s buffer holder, fields and signatures verbatim. `long Size` is
** pinned to 32 bits: four bytes on Win32, eight on this host. */
class Buffer {
	public:
		Buffer(char * ptr, int32_t size=0);
		Buffer(void * ptr=0, int32_t size=0);
		Buffer(void const * ptr, int32_t size=0);
		Buffer(int32_t size);
		Buffer(Buffer const & buffer);
		~Buffer(void);

		Buffer & operator = (Buffer const & buffer);
		operator void * (void) const {return(BufferPtr);}
		operator char * (void) const {return((char *)BufferPtr);}

		void Reset(void);
		void * Get_Buffer(void) const {return(BufferPtr);}
		int32_t Get_Size(void) const {return(Size);}
		bool Is_Valid(void) const {return(BufferPtr != 0);}

	protected:
		void * BufferPtr;
		int32_t Size;
		bool IsAllocated;
};

/* `WIN32LIB/FONT.H:71`, `:104`, `:106`. `FontHeight` is the shipped `char`. */
unsigned int String_Pixel_Width(char const *string);
extern int FontYSpacing;
extern char FontHeight;

/* `FUNCTION.H:601`. The text is the named first argument. */
void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...);

/* `WIN32LIB/DRAWBUFF.H:42`. */
cnc_long Buffer_To_Page(int x, int y, int w, int h, void *Buffer,
	GraphicViewPortClass &view);

/* `GADGET.H:96`'s base class, narrowed to the closure.
**
** The shipped bitfields (`IsToRepaint:1`, `IsSticky:1`, `IsDisabled:1`) are
** plain `unsigned` here. Every one is read and written as a boolean in the
** reached code, so the bit packing is not observable; keeping the fields full
** width avoids the translator's bitfield trap. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004
		} FlagEnum;

		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);
		GadgetClass(void) {}
		virtual int Draw_Me(int forced=false);
		virtual void Flag_To_Redraw(void);

		static void Set_Color_Scheme(RemapControlType *scheme)
			{ColorScheme = scheme;}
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

#endif
