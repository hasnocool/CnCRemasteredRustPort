// The closure `REDALERT/GADGET.CPP` needs from the object model.
//
// The unit is the gadget system itself: `GadgetClass`'s constructors, the
// click/redraw/input methods, the focus and sticky bookkeeping, the list
// sweeps and the colour scheme (`GADGET.CPP`). Its base `LinkClass`
// (`LINK.CPP`) is supplied here with the shipped bodies verbatim; the input
// layer is the Red Alert `KeyboardClass` pointer, reduced to the scripted key
// queue and the mouse positions, so the differential harness can drive both
// sides with the same stream.
//
// `gadget.h` includes `link.h`; `tools/prepare_gadget.py` routes that include
// at this stub, so `link.h` and the rest of the object model never enter the
// translation. The Red Alert build this extraction compiles is the
// non-`WIN32` one the prepared headers carry, so `KeyNumType`'s mouse keys are
// the plain `VK_LBUTTON`/`VK_RBUTTON` values (`KEYBOARD.H:518-519`) and
// `Input` masks them with 0xFF.

#ifndef GADGETSTUB_H
#define GADGETSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

// The stub's boolean spellings, as the shipped unit uses them.
#define TRUE 1
#define FALSE 0
#ifndef NULL
#define NULL 0
#endif

// `COMPAT.H:41`: `#define KeyNumType int`.
typedef int KeyNumType;

// `KEYBOARD.H:518-519,641-642`: the non-Win32 spellings. `KN_LMOUSE` is
// `KA_LMOUSE` = `VK_LBUTTON` = 0x01, which is why `Input` masks with 0xFF.
#define KN_NONE     0x00
#define KN_LMOUSE   0x01
#define KN_RMOUSE   0x02
#define KN_RLSE_BIT 0x0800
#define KN_BUTTON   0x8000

// A shipped constructor marker the Red Alert headers take but this unit's
// live lines never read.
class NoInitClass {};

// The scripted key source and the mouse position. Declared here, defined in
// `gadgetstub.cpp` (C++) and the crate (Rust).
KeyNumType CNC_Keyboard_Check(void);
KeyNumType CNC_Keyboard_Get(void);
int CNC_Keyboard_Down(KeyNumType key);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

// `EXTERNS.H:160`'s `KeyboardClass *Keyboard`, made a live global so the
// translation has an object to call the interface members on. The bodies are
// the scripted source.
class KeyboardClass {
	public:
		KeyNumType Check(void);
		KeyNumType Get(void);
		int Down(KeyNumType key);

		int MouseQX;
		int MouseQY;
};

extern KeyboardClass CNC_Keyboard_Instance;
#define Keyboard (&CNC_Keyboard_Instance)

// `DEFINES.H:3498-3509`: the colour scheme the module's static carries.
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

// `LINK.CPP`'s linked-list base, body verbatim. `Next`/`Prev` are the two
// pointers the gadget list walks; the translator flattens them into
// `GadgetClass`, and the patch rebinds the qualified base calls.
class LinkClass {
	public:
		LinkClass(void);
		LinkClass(LinkClass const & link);
		LinkClass(NoInitClass const &) {};

		LinkClass * Get_Next(void) const;
		LinkClass * Get_Prev(void) const;
		LinkClass const & Head_Of_List(void) const;
		LinkClass & Head_Of_List(void);
		LinkClass const & Tail_Of_List(void) const;
		LinkClass & Tail_Of_List(void);
		LinkClass & Add(LinkClass & list);
		LinkClass * Remove(void);
		LinkClass & Add_Tail(LinkClass & list);

	private:
		LinkClass * Next;
		LinkClass * Prev;
};

// `LINK.CPP:67-77`, body verbatim.
inline LinkClass::LinkClass(void) :
	Next(0), Prev(0)
{
}

// `LINK.CPP:52-62`, body verbatim.
inline LinkClass::LinkClass(LinkClass const & link) :
	Next(0), Prev(0)
{
	Add((LinkClass &)link);
}

// `LINK.CPP:186-189`, body verbatim.
inline LinkClass * LinkClass::Get_Next(void) const
{
	return(Next);
}

// `LINK.CPP:203-206`, body verbatim.
inline LinkClass * LinkClass::Get_Prev(void) const
{
	return(Prev);
}

// `LINK.CPP:230-239`, body verbatim.
inline LinkClass const & LinkClass::Head_Of_List(void) const
{
	LinkClass const * link = this;
	while (link->Prev) {
		link = link->Prev;
		if (link == this) break;		// Safety check
	}
	return(*link);
}

inline LinkClass & LinkClass::Head_Of_List(void)
{
	return (LinkClass &)(((LinkClass const *)this)->Head_Of_List());
}

// `LINK.CPP:256-265`, body verbatim.
inline LinkClass const & LinkClass::Tail_Of_List(void) const
{
	LinkClass const * link = this;
	while (link->Next) {
		link = link->Next;
		if (link == this) break;		// Safety check
	}
	return(*link);
}

inline LinkClass & LinkClass::Tail_Of_List(void)
{
	return (LinkClass &)(((LinkClass const *)this)->Tail_Of_List());
}

// `LINK.CPP:290-320`, body verbatim.
inline LinkClass & LinkClass::Add(LinkClass & list)
{
	LinkClass *ptr;

	ptr = list.Next;
	list.Next = this;
	Prev = &list;
	Next = ptr;
	if (ptr) {
		ptr->Prev = this;
	}

	return(Head_Of_List());
}

// `LINK.CPP:338-355`, body verbatim.
inline LinkClass & LinkClass::Add_Tail(LinkClass & list)
{
	LinkClass *ptr;

	ptr = &list.Tail_Of_List();
	ptr->Next = this;
	Prev = ptr;
	Next = NULL;

	return(Head_Of_List());
}

// `LINK.CPP:390-411`, body verbatim.
inline LinkClass * LinkClass::Remove(void)
{
	LinkClass * head = &Head_Of_List();
	LinkClass * tail = &Tail_Of_List();

	if (Prev) {
		Prev->Next = Next;
	}
	if (Next) {
		Next->Prev = Prev;
	}
	Prev = 0;
	Next = 0;

	if (head==this) {
		if (tail==this) {
			return(0);
		}
		return(&tail->Head_Of_List());
	}
	return(head);
}

#endif
