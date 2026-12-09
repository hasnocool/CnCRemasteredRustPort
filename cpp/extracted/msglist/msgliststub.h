// The closure `REDALERT/MSGLIST.CPP` needs from the object model.
//
// The unit is the multiplayer message list: a `GadgetClass` list of
// `TextLabelClass` labels, the edit line, the duplicate/segment merge in
// `Add_Message`, the timeout sweep in `Manage`, and the key handling in
// `Input`. Its measured `*Class` set is `GadgetClass`, `MessageListClass`,
// `TextLabelClass`, `KeyboardClass` and the remap table.
//
// What is supplied here:
//
//   * `GadgetClass` -- the list node, the redraw flag gate, and the focus
//     pair. The shipped `LinkClass` list (doubly linked, `Add_Tail`, `Remove`
//     returning the new head) is folded into the class, body for body from
//     `LINK.CPP`, because the unit walks and removes nodes through
//     `GadgetClass *`.
//   * `TextLabelClass` -- the label the list stores, with the shipped fields
//     (`TXTLABEL.H:39`). `Draw_Me` prints through the two renderers; the
//     base's `Draw_All` walks the list, and the shipped virtual call is routed
//     through `cnc_draw_one`, which is the one node type this closure holds.
//   * `TickCount` -- the `TTimerClass<SystemTimerClass>` conversion the
//     timeout arithmetic reads (`EXTERNS.H:303`), pinned to its Win32 32-bit
//     `unsigned long` value.
//   * `Keyboard->To_ASCII` -- the key-num to ASCII conversion, as the identity
//     on the low byte (that is all the unit's filtering reads).
//   * `ColorRemaps` / `RemapControlType` -- the remap table the label stores
//     a pointer into (`DEFINES.H:3498`).
//   * `Simple_Text_Print` / `Fancy_Text_Print` / `Conquer_Clip_Text_Print` /
//     `String_Pixel_Width` / `Hide_Mouse` / `Show_Mouse` -- the display layer,
//     recorded in `msgliststub.cpp` rather than painted.
//   * `On_Message` -- the remastered UI hook the live `Add_Message` calls
//     (`MSGLIST.CPP:441`), recorded so the harness can compare it.
//   * the `DEFINES.H` colour, key and tick constants the unit tests.
//
// Widths: `TextPrintType` is 16 bits, `PlayerColorType` the shipped `char`
// enum, `UserData1`/`UserData2` the shipped `unsigned long` pinned to 32.
#ifndef MSGLISTSTUB_H
#define MSGLISTSTUB_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

/* `CONQUER.H:16` and `WWSTD.H`'s first colour. */
#define TXT_NONE	0
#define TBLACK	0

/* `DEFINES.H:1894`'s `TextPrintType` is `unsigned short`. */
typedef unsigned short TextPrintType;

/* `DEFINES.H:1226`'s `PlayerColorType`, a `char` enum. */
#define PCOLOR_NONE		(-1)
#define PCOLOR_GOLD		0
#define PCOLOR_LTBLUE		1
#define PCOLOR_RED		2
#define PCOLOR_GREEN		3
#define PCOLOR_ORANGE		4
#define PCOLOR_BLUE		5
#define PCOLOR_GREY		6
#define PCOLOR_BROWN		7
#define PCOLOR_TYPE		8
#define PCOLOR_REALLY_BLUE	9
#define PCOLOR_DIALOG_BLUE	10
#define PCOLOR_COUNT		11
typedef int PlayerColorType;

/* `DEFINES.H:3498`'s remap table. Only the first byte is observed. */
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

extern RemapControlType ColorRemaps[PCOLOR_COUNT];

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

/* `DEFINES.H:3123`. */
#define TICKS_PER_SECOND	15
#define TICKS_PER_MINUTE	(TICKS_PER_SECOND * 60)

/* `JSHELL.H:43`: the conversion the input filter reads. */
class KeyboardClass {
	public:
		KeyASCIIType To_ASCII(KeyNumType key) { return (KeyASCIIType)(key & 0x00FF); }
};
extern KeyboardClass KeyboardInstance;
#define Keyboard (&KeyboardInstance)

/* `EXTERNS.H:303`'s timer conversion, pinned to the Win32 32-bit value. */
extern uint32_t TickCount;

/* `WIN32LIB/DRAWBUFF.H:62` and `EXTERNS.H:127`: the mouse-hide gate. */
class GraphicViewPortClass { public: int Dummy; };
extern GraphicViewPortClass * LogicPage;
extern GraphicViewPortClass SeenBuff;

class GadgetClass;

/* The one node type this closure holds; defined in `msgliststub.cpp`. */
int cnc_draw_one(GadgetClass * gadget, int forced);

/* `GADGET.H:96` with the `LINK.H` list folded in, bodies from `LINK.CPP`. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS    = 0x0001,
			LEFTHELD     = 0x0002,
			LEFTRELEASE  = 0x0004,
			LEFTUP       = 0x0008,
			RIGHTPRESS   = 0x0010,
			RIGHTHELD    = 0x0020,
			RIGHTRELEASE = 0x0040,
			RIGHTUP      = 0x0080,
			KEYBOARD     = 0x0100
		} FlagEnum;

		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		GadgetClass(void) : Next(0), Prev(0), X(0), Y(0), Width(0), Height(0),
			Flags(0), IsToRepaint(0), IsSticky(0), IsDisabled(0) {}

		GadgetClass * Get_Next(void) const { return (Next); }
		GadgetClass * Get_Prev(void) const { return (Prev); }
		GadgetClass & Head_Of_List(void) {
			GadgetClass * link = this;
			while (link->Prev) {
				link = link->Prev;
				if (link == this) break;
			}
			return (*link);
		}
		GadgetClass & Tail_Of_List(void) {
			GadgetClass * link = this;
			while (link->Next) {
				link = link->Next;
				if (link == this) break;
			}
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
		void Flag_To_Redraw(void) { IsToRepaint = true; }
		void Set_Focus(void) {
			if (Focused) {
				Focused->Flag_To_Redraw();
				Focused->Clear_Focus();
			}
			Flags |= KEYBOARD;
			Focused = this;
		}
		void Clear_Focus(void) {
			if (Focused == this) {
				Flags &= ~KEYBOARD;
				Focused = 0;
			}
		}
		bool Has_Focus(void) { return (this == Focused); }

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

		static GadgetClass * Focused;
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
		TextLabelClass(char *txt, int x, int y, RemapControlType * color,
			TextPrintType style);
		virtual int Draw_Me(int forced=false);
		virtual void Set_Text(char *txt) {Text = txt;}

		uint32_t UserData1;
		uint32_t UserData2;
		TextPrintType Style;
		char * Text;
		RemapControlType * Color;
		int PixWidth;
};

/* The display and remastered-UI recorder, filled by `msgliststub.cpp`. */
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
	int OnMessageCalls;
	float OnMessageTimeout;
	long long OnMessageId;
	char OnMessageText[256];
};

extern "C" CNC_Msg_Record const * CNC_Msg_Record_Get(void);
extern "C" void CNC_Msg_Record_Reset(void);

/* `FUNCTION.H:597-603`, as the calls the label and the edit line make. */
void Simple_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag);
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, int width);
void Fancy_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...);
void Fancy_Text_Print(int text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, ...);
unsigned int String_Pixel_Width(char const * string);

/* `MOUSE.H`. */
void Hide_Mouse(void);
void Show_Mouse(void);

/* `MSGLIST.CPP:299`: the remastered UI hook. */
void On_Message(char const * message, float timeout_seconds, long long message_id);

#endif
