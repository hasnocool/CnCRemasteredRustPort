// The closure `TIBERIANDAWN/MSGLIST.CPP` needs from the object model.
//
// The unit is the multiplayer message list: a `GadgetClass` list of
// `TextLabelClass` labels, the edit line, the duplicate/segment merge in
// `Add_Message`, the timeout sweep in `Manage`, and the key handling in
// `Input`. Its measured `*Class` set is `GadgetClass`, `MessageListClass`,
// `TextLabelClass` and `TimerClass`.
//
// What is supplied here:
//
//   * `GadgetClass` -- the list node and the redraw flag gate. The shipped
//     `LinkClass` list (doubly linked, `Add_Tail`, `Remove` returning the new
//     head) is folded into the class, body for body from `LINK.CPP`, because
//     the unit walks and removes nodes through `GadgetClass *`.
//   * `TextLabelClass` -- the label the list stores, with the shipped fields.
//     `Draw_Me` prints through the two renderers; the base's `Draw_All` walks
//     the list, and the shipped virtual call is routed through
//     `cnc_draw_one`, which is the one node type this closure holds.
//   * `TimerClass`/`TickCount` -- `Time()` is the tick the timeout arithmetic
//     uses; the harness sets it.
//   * `Keyboard::To_ASCII` -- the key-num to ASCII conversion, as the identity
//     on the low byte (that is all the unit's filtering reads).
//   * `Fancy_Text_Print` / `Conquer_Clip_Text_Print` / `String_Pixel_Width` /
//     `Hide_Mouse` / `Show_Mouse` -- the display layer, recorded in
//     `msgliststub.cpp` rather than painted.
//   * the `DEFINES.H` message constants and the `KeyNumType`/`KeyASCIIType`
//     values the unit tests.
//
// Widths: `TextPrintType`/`CRC` are 16 bits, `Segments` one byte, `UserData`
// the shipped `unsigned long` pinned to 32, and the rest 32-bit.
#ifndef MSGLISTSTUB_H
#define MSGLISTSTUB_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* `DEFINES.H:2555-2568`'s message limits. */
#define COMPAT_MESSAGE_LENGTH	28
#define MAX_MESSAGE_SEGMENTS	3
#define MAX_MESSAGE_LENGTH	(COMPAT_MESSAGE_LENGTH*3)
#define MESSAGE_HEAD_MAGIC_NUMBER	0xFACE
#define MAX_NUM_MESSAGES	10

/* `CONQUER.H:16` and `WIN32LIB/WWSTD.H`'s first colour. */
#define TXT_NONE	0
#define TBLACK	0

/* `DEFINES.H:1894`'s `TextPrintType` is `unsigned short`. */
typedef unsigned short TextPrintType;

/* `COMPAT.H:41` and the `WIN32LIB/KEYBOARD.H` values the unit tests. */
typedef int KeyNumType;
typedef int KeyASCIIType;

#define KN_NONE		0
#define KN_RLSE_BIT	0x0800
#define KN_BUTTON	0x8000
#define WWKEY_VK_BIT	0x1000
#define KN_LMOUSE	0x1001
#define KN_RMOUSE	0x1002
#define KN_RETURN	0x100D
#define KN_BACKSPACE	0x1008
#define KN_ESC		0x101B
#define KA_ESC		0x101B
#define KA_RETURN	0x100D
#define KA_BACKSPACE	0x1008

/* `JSHELL.H:43`: the conversion the input filter reads. */
class Keyboard {
	public:
		static KeyASCIIType To_ASCII(KeyNumType key) { return (KeyASCIIType)(key & 0x00FF); }
};

/* `WIN32LIB/TIMER.H`'s `TimerClass`, narrowed to `Time()`. */
class TimerClass {
	public:
		TimerClass(void) : Value(0) {}
		int Value;
		int Time(void) const { return (Value); }
};

extern TimerClass TickCount;

class GadgetClass;

/* The one node type this closure holds; defined in `msgliststub.cpp`. */
int cnc_draw_one(GadgetClass * gadget, int forced);

/* `GADGET.H:96` with the `LINK.H` list folded in, bodies from `LINK.CPP`. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS    = 0x0001,
			LEFTRELEASE  = 0x0004
		} FlagEnum;

		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		GadgetClass(void) : Next(0), Prev(0), X(0), Y(0), Width(0), Height(0),
			Flags(0), IsToRepaint(0), IsSticky(0), IsDisabled(0) {}

		GadgetClass * Get_Next(void) const { return (Next); }
		GadgetClass * Get_Prev(void) const { return (Prev); }
		GadgetClass & Head_Of_List(void) {
			GadgetClass * link = this;
			while (link->Prev) link = link->Prev;
			return (*link);
		}
		GadgetClass & Tail_Of_List(void) {
			GadgetClass * link = this;
			while (link->Next) link = link->Next;
			return (*link);
		}
		GadgetClass & Add_Tail(GadgetClass & list) {
			GadgetClass * ptr = &list.Tail_Of_List();
			ptr->Next = this;
			Prev = ptr;
			Next = 0;
			return (Head_Of_List());
		}
		GadgetClass * Remove(void) {
			GadgetClass * head = &Head_Of_List();
			GadgetClass * tail = &Tail_Of_List();
			if (Prev) Prev->Next = Next;
			if (Next) Next->Prev = Prev;
			Prev = 0;
			Next = 0;
			if (head == this) {
				if (tail == this) return (0);
				return (&tail->Head_Of_List());
			}
			return (head);
		}
		virtual int Draw_Me(int forced=false);
		void Draw_All(bool forced=true) {
			GadgetClass * gadget = this;
			while (gadget) {
				cnc_draw_one(gadget, forced ? 1 : 0);
				gadget = gadget->Get_Next();
			}
		}

		GadgetClass * Next;
		GadgetClass * Prev;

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
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky) : Next(0), Prev(0)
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
		return (true);
	}
	return (false);
}

/* `TXTLABEL.H:39`'s label. */
class TextLabelClass : public GadgetClass {
	public:
		TextLabelClass(char *txt, int x, int y, int color, TextPrintType style);
		virtual int Draw_Me(int forced=false);
		virtual void Set_Text(char *txt) {Text = txt;}

		uint32_t UserData;
		TextPrintType Style;
		char * Text;
		int Color;
		int PixWidth;
		char Segments;
		unsigned short CRC;
};

/* The display layer, recorded in `msgliststub.cpp`. */
struct CNC_Msg_Record {
	int PrintCalls;
	int PrintKind;
	unsigned PrintX;
	unsigned PrintY;
	unsigned PrintFore;
	unsigned PrintBack;
	unsigned short PrintFlag;
	unsigned PrintWidth;
	char PrintText[128];
	int StringWidthCalls;
	int HideCalls;
	int ShowCalls;
};

extern "C" CNC_Msg_Record const * CNC_Msg_Record_Get(void);
extern "C" void CNC_Msg_Record_Reset(void);

/* `FUNCTION.H:601/444`, as the two calls the label makes. */
void Fancy_Text_Print(char const * text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width);
unsigned int String_Pixel_Width(char const * string);

/* `MOUSE.H`. */
void Hide_Mouse(void);
void Show_Mouse(void);

#endif
