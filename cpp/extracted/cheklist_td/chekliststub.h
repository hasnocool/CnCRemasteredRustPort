// The closure `cheklist.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/CHEKLIST.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 35 own live lines and its live
// bodies are the constructor, `Check_Item`, `Is_Checked` and `Action`. The two
// `*Class` names it reaches are `CheckListClass` (the module) and `ListClass`
// (its concrete base).
//
// The base is de-virtualised here, the way `checkboxstub.h` de-virtualises
// `ToggleClass` and `togglestub.h` de-virtualises `ControlClass`:
//
//   * `ControlClass`/`GadgetClass`: the constructor (`CONTROL.CPP:70-75` +
//     `GADGET.CPP:101-117`), `Action` (`CONTROL.CPP:102-127` ending in
//     `GADGET.CPP:391-405`), `Flag_To_Redraw` (`GADGET.CPP:713-716`) and
//     `Sticky_Process` (`GADGET.CPP:736-743`). The shipped `Peer` pointer is
//     omitted because this unit never sets or reads it, so
//     `ControlClass::Action` reduces to its null-`Peer` path, transcribed.
//   * `ListClass`: the constructor's reached field initialisation
//     (`LIST.CPP:79-112`), `Action` (`LIST.CPP:253-306`),
//     `Set_Selected_Index` (`LIST.CPP:858-871`), `Step_Selected_Index`
//     (`LIST.CPP:888-894`) and `Set_View_Index` (`LIST.CPP:517-534`). The
//     `List` container is the shipped `DynamicVectorClass<char const *>` wall
//     (`LIST.H:112`), narrowed to the surface this unit reaches: `Add`, `Count`
//     and `operator[]`. The constructor's up/down/slider gadgets are created
//     and positioned by the shipped body but never reached by this unit, so
//     their geometry-only construction is omitted; the `LineHeight` they do not
//     affect is set below.
//   * The shipped one-bit field this unit can reach, `IsScrollActive`, is a
//     plain `unsigned`: only its boolean value is observable, and the translator
//     emits full-width fields anyway.
//
// The display layer is not this unit's arithmetic. `Get_Mouse_Y` is
// `WIN32LIB/MOUSE.H:121`; `Bound` is `JSHELL.H:135`'s shipped clamp; both are
// declared here and defined in `chekliststub.cpp`, so the differential harness
// supplies their inputs without a screen. `CNC_ChekList_LineHeight` is the
// font-derived line height the shipped constructor computes as
// `FontHeight+FontYSpacing-1` after `Fancy_Text_Print`; the stub takes the
// already-derived value as an input because the font state is display state.
//
// The shipped values are pinned:
//
//   * `LEFTPRESS` = 0x0001, `LEFTRELEASE` = 0x0004 and `KEYBOARD` = 0x0100 are
//     the first, third and ninth `GadgetClass::FlagEnum` enumerators
//     (`GADGET.H:99-108`).
//   * `KN_NONE` = 0, `KN_UP` = `KA_UP` = `VK_UP | WWKEY_VK_BIT` = 0x1026,
//     `KN_DOWN` = `KA_DOWN` = 0x1028, and `KN_BUTTON` = `WWKEY_BTN_BIT` = 0x8000
//     (`WIN32LIB/KEYBOARD.H:38-45,156,158,503,495,529,597,599,655`).
//   * `CHECK_CHAR` = '\3' and `UNCHECK_CHAR` = ' ' (`CHEKLIST.H:66-67`).
#ifndef CHEKLISTSTUB_H
#define CHEKLISTSTUB_H

#include <stdint.h>

/* `DEFINES.H`'s `TextPrintType` (`unsigned short`); the list stores and
** forwards it. */
typedef unsigned short TextPrintType;

/* `GADGET.H:99-108`'s `FlagEnum`, narrowed to the flags this unit uses. */
enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010,
	KEYBOARD = 0x0100
};

/* `WIN32LIB/KEYBOARD.H:529,597,599,655`'s `KeyNumType`, narrowed to the values
** the list's action reads or writes. */
enum KeyNumType {
	KN_NONE = 0,
	KN_UP = 0x1026,
	KN_DOWN = 0x1028,
	KN_BUTTON = 0x8000
};

/* `WIN32LIB/MOUSE.H:121` and `JSHELL.H:135`, declared only; the closure's
** inputs and clamp are supplied by `chekliststub.cpp`. */
int Get_Mouse_Y(void);
int Bound(int original, int min, int max);

/* The font-derived line height (`LIST.CPP:105-106`), taken as an input. */
extern int CNC_ChekList_LineHeight;

/* `WWSTD.H:81-83`, body verbatim. */
#ifdef MIN
#undef MIN
#endif
template<class T> T MIN(T a, T b)
{
	return (b < a) ? b : a;
};

/* `LIST.H:112`'s `DynamicVectorClass<char const *>`, narrowed to the reached
** surface. The storage is the list's own; the shipped EMS manager is display
** state this unit never observes. */
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) { ActiveCount = 0; }

		int Add(char const * ptr)
		{
			if (ActiveCount < 64) {
				Items[ActiveCount] = ptr;
			}
			return(ActiveCount++);
		}

		int Count(void) const { return(ActiveCount); }

		char const * operator[](int index) const { return(Items[index]); }
		char const * & operator[](int index) { return(Items[index]); }

	private:
		char const * Items[64];
		int ActiveCount;
};

/* `CONTROL.H:55`'s `ControlClass` with `GadgetClass`'s reached members
** flattened in (`LIST.H:56`). */
class ControlClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);
		virtual int Action(unsigned flags, KeyNumType &key);
		virtual void Flag_To_Redraw(void);
		virtual void Sticky_Process(unsigned flags);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;

		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		unsigned ID;

		static ControlClass *StuckOn;
};

/* `CONTROL.CPP:70-75` + `GADGET.CPP:101-117`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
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

	ID = id;
}

/* `GADGET.CPP:713-716`. */
inline void ControlClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `GADGET.CPP:736-743`. */
inline void ControlClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `CONTROL.CPP:102-127` with the shipped null-`Peer` path, ending in
** `GADGET.CPP:391-405`. */
inline int ControlClass::Action(unsigned flags, KeyNumType &key)
{
	if (flags) {
		if (ID) {
			key = (KeyNumType)(ID | KN_BUTTON);
		} else {
			key = KN_NONE;
		}
	}

	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

/* `LIST.H:56`'s `ListClass`, flattened onto the reached `ControlClass`
** surface. */
class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags, void const * up, void const * down);
		virtual int Action(unsigned flags, KeyNumType &key);
		virtual void Set_Selected_Index(int index);
		virtual int Step_Selected_Index(int forward);
		virtual int Set_View_Index(int index);

		TextPrintType TextFlags;
		int const *Tabs;
		DynamicVectorClass List;
		int LineHeight;
		int LineCount;
		unsigned IsScrollActive;
		int SelectedIndex;
		int CurrentTopIndex;
};

/* `LIST.CPP:79-112`, with the font-derived `LineHeight` taken from the closure
** input instead of `Fancy_Text_Print`. */
inline ListClass::ListClass(int id, int x, int y, int w, int h, TextPrintType flags, void const * up, void const * down) :
	ControlClass(id, x, y, w, h, LEFTPRESS | LEFTRELEASE | KEYBOARD, false)
{
	(void)up;
	(void)down;
	TextFlags = flags;
	IsScrollActive = false;
	Tabs = 0;
	SelectedIndex = 0;
	CurrentTopIndex = 0;
	LineHeight = CNC_ChekList_LineHeight;
	LineCount = (h-1) / LineHeight;
}

/* `LIST.CPP:253-306`, body verbatim. */
inline int ListClass::Action(unsigned flags, KeyNumType & key)
{
	if (flags & LEFTRELEASE) {
		key = KN_NONE;
		flags &= (~LEFTRELEASE);
		ControlClass::Action(flags, key);
		return(true);
	} else {

		/*	--------------------------------------------------
		**			Handle keyboard events here.
		*/
		if (flags & KEYBOARD) {

			/*
			**	Process the keyboard character. If indicated, consume this keyboard event
			**	so that the edit gadget ID number is not returned.
			*/
			if (key == KN_UP) {
				Step_Selected_Index(-1);
				key = KN_NONE;
			} else if (key == KN_DOWN) {
				Step_Selected_Index(1);
				key = KN_NONE;
			} else {
				flags &= ~KEYBOARD;
			}

		} else {

			int index = Get_Mouse_Y() - (Y+1);
			index = index / LineHeight;
			SelectedIndex = CurrentTopIndex + index;
			SelectedIndex = MIN(SelectedIndex, List.Count()-1);
		}
	}
	return(ControlClass::Action(flags, key));
}

/* `LIST.CPP:858-871`, body verbatim. */
inline void ListClass::Set_Selected_Index(int index)
{
	if (index < List.Count()) {
		SelectedIndex = index;
		Flag_To_Redraw();
		if (SelectedIndex < CurrentTopIndex) {
			Set_View_Index(SelectedIndex);
		}
		if (SelectedIndex >= CurrentTopIndex+LineCount) {
			Set_View_Index(SelectedIndex-(LineCount-1));
		}
	}
}

/* `LIST.CPP:888-894`, body verbatim. */
inline int ListClass::Step_Selected_Index(int step)
{
	int old = SelectedIndex;

	Set_Selected_Index(old + step);
	return(old);
}

/* `LIST.CPP:517-534`, body verbatim. */
inline int ListClass::Set_View_Index(int index)
{
	index = Bound(index, 0, List.Count() - LineCount);
	if (index != CurrentTopIndex) {
		CurrentTopIndex = index;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

#endif
