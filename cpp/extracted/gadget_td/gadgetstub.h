// The closure `TIBERIANDAWN/GADGET.CPP` needs from the object model.
//
// The unit is the gadget system itself: `GadgetClass`'s constructor, the
// click/redraw/input methods, the focus and sticky bookkeeping and the list
// sweeps (`GADGET.CPP`). Its base `LinkClass` (`LINK.CPP`) is supplied here
// with the shipped bodies verbatim, and the input layer (`Keyboard`,
// `_Kbd`, the mouse position) is a scripted source: the recorders are defined
// in `gadgetstub.cpp` (C++) and in `rust/cnc_gadget_td` (Rust), so the
// differential harness can drive both sides with the same key stream.
//
// `gadget.h` includes `link.h`; `tools/prepare_gadget_td.py` routes that
// include at this stub, so `link.h` and the rest of the object model never
// enter the translation.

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

// `WIN32LIB/KEYBOARD.H:38-44,530,587-588,654-655`: the shipped Windows key
// values. `KN_LMOUSE` is `KA_LMOUSE` = `VK_LBUTTON | WWKEY_VK_BIT` = 0x1001,
// which is why `Input` masks with 0x10FF.
#define KN_NONE     0x0000
#define KN_LMOUSE   0x1001
#define KN_RMOUSE   0x1002
#define KN_RLSE_BIT 0x0800
#define KN_BUTTON   0x8000

// The scripted key source (`gadgetstub.cpp` for C++, the crate for Rust).
KeyNumType CNC_Keyboard_Get(void);
KeyNumType CNC_Keyboard_Check(void);
int CNC_Keyboard_Down(KeyNumType key);

// `JSHELL.H:43-54`: the keyboard interface class, narrowed to the three
// queries this unit makes. The bodies call the scripted key source.
class Keyboard {
	public:
		static KeyNumType Get(void) {return (KeyNumType)CNC_Keyboard_Get();};
		static KeyNumType Check(void) {return (KeyNumType)CNC_Keyboard_Check();};
		static int Down(KeyNumType key) {return CNC_Keyboard_Down(key);};
};

// `WIN32LIB/KEYBOARD.H`'s queue position the click uses, and the live mouse
// position for every other event.
class KeyboardState {
	public:
		int MouseQX;
		int MouseQY;
};

extern KeyboardState * _Kbd;
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

// `LINK.CPP`'s linked-list base, body verbatim. `Next`/`Prev` are the two
// pointers the gadget list walks; the translator flattens them into
// `GadgetClass`, and the patch rebinds the qualified base calls.
class LinkClass {
	public:
		LinkClass(void);
		LinkClass * Get_Next(void) const;
		LinkClass * Get_Prev(void) const;
		LinkClass const & Head_Of_List(void) const;
		LinkClass & Head_Of_List(void);
		LinkClass const & Tail_Of_List(void) const;
		LinkClass & Tail_Of_List(void);
		LinkClass * Remove(void);
		LinkClass & Add_Tail(LinkClass & list);

	private:
		LinkClass * Next;
		LinkClass * Prev;
};

// `LINK.CPP:67-71`, body verbatim.
inline LinkClass::LinkClass(void)
{
	Next = 0;
	Prev = 0;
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

// `LINK.CPP:338-355`, body verbatim.
inline LinkClass & LinkClass::Add_Tail(LinkClass & list)
{
	LinkClass *ptr;

	/*
	**	Get head of given list.
	*/
	ptr = &list.Tail_Of_List();

	/*
	**	Link myself in front of it.
	*/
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
