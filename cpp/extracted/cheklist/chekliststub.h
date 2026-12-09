// The closure `REDALERT/CHEKLIST.CPP` needs from the object model -- the Red
// Alert copy.
//
// `REDALERT/CHEKLIST.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 110 own live lines; the
// `*Class` set is `CheckListClass` (the module), `ListClass` (its concrete
// base) and `GadgetClass` (whose static `Get_Color_Scheme` the module's
// `Draw_Entry` reads).
//
// The base is de-virtualised here, the way `colrliststub.h` de-virtualises
// `ListClass` for the Red Alert colour list and `chekliststub.h` does for the
// Tiberian Dawn check-mark list:
//
//   * `CheckObject` is the module's own header class, left in `cheklist.h`.
//   * `ControlClass` (with `GadgetClass`'s reached members flattened in):
//     the constructor (`CONTROL.CPP:71-78` + `GADGET.CPP`'s field init),
//     `Action` (`CONTROL.CPP:122-141` with the shipped null-`Peer` path,
//     ending in `GADGET.CPP`'s `Action` + `Sticky_Process`) and
//     `Flag_To_Redraw` (`GADGET.CPP:713-716`). The shipped `Peer` pointer is
//     omitted because this unit never sets or reads it, so
//     `ControlClass::Action` reduces to its null-`Peer` path, transcribed.
//     `GadgetClass::Get_Color_Scheme` (`GADGET.H:157-158` + the
//     `GADGET.CPP:84` static) is supplied as a settable scheme pointer.
//   * `ListClass` (`LIST.H:56`): the constructor's reached field
//     initialisation (`LIST.CPP:96-127`; the up/down/slider gadget
//     construction is display machinery this unit never observes, so it is
//     omitted and the font-derived `LineHeight` is taken from the closure
//     input), `Action` (`LIST.CPP:299-339`), `Add_Item(char const *)`
//     (`LIST.CPP:173-195`, with the scroll-bar creation left out because
//     `IsScrollActive` never becomes true in this closure),
//     `Add_Item(int)` (`LIST.CPP:211-217`, forwarding through
//     `Text_String`), `Remove_Item(int)` (`LIST.CPP:220-261`, slider calls
//     left out for the same reason), `Remove_Item(char const *)`
//     (`LIST.CPP:279-284`), `Count` (`LIST.H:67`), `Current_Item`
//     (`LIST.CPP:488-494`), `Get_Item` (`LIST.CPP:464-472`),
//     `Set_Selected_Index` overloads (`LIST.CPP:907-922` and `:959-968`),
//     `Step_Selected_Index` (`LIST.CPP:939-944`), `Set_View_Index`
//     (`LIST.CPP:575-589`) and `Flag_To_Redraw` (`LIST.CPP:947-954`, which
//     reduces to the base flag when `IsScrollActive` is false). The `List`
//     container is the shipped `DynamicVectorClass<char const *>` wall
//     (`LIST.H:112`), narrowed to the surface this unit reaches: `Add`,
//     `Delete`, `Count`, `ID` and both `operator[]` accessors, with the
//     growth machinery bounded at 64 slots because capacity is not part of
//     this unit's arithmetic.
//   * The shipped one-bit field this unit can reach, `IsScrollActive`, is a
//     plain `unsigned`: only its boolean value is observable, and the
//     translator emits full-width fields anyway.
//
// The display layer is not this unit's arithmetic. `Conquer_Clip_Text_Print`
// (`FUNCTION.H:597`), `LogicPage`'s `Fill_Rect`
// (`WIN32LIB/GBUFFER.H:299`), `Get_Mouse_Y` (`WIN32LIB/MOUSE.H:121`) and the
// font-derived line height are declared here and defined in
// `chekliststub.cpp` as recorders, so the differential harness observes the
// calls without a screen. `Text_String` (`INLINE.H`'s resource lookup) and
// the libc helpers the module reaches (`stricmp`, `sprintf`) are supplied by
// the stub TU.
//
// The shipped values are pinned:
//
//   * `CHECK_CHAR` = '\3' and `UNCHECK_CHAR` = ' ' (`CHEKLIST.H:69-70`).
//   * `LEFTPRESS` = 0x0001, `LEFTRELEASE` = 0x0004 and `KEYBOARD` = 0x0100
//     are the first, third and ninth `GadgetClass::FlagEnum` enumerators
//     (`GADGET.H:100-110`).
//   * `KN_NONE` = 0, `KN_UP` = `VK_UP` = 0x26, `KN_DOWN` = `VK_DOWN` = 0x28
//     and `KN_BUTTON` = `WWKEY_BTN_BIT` = 0x8000
//     (`WIN32LIB/KEYBOARD.H:528-643,156,158` -- the Red Alert `KeyNumType`
//     uses the plain `VK_*` values, unlike Tiberian Dawn's
//     `VK|WWKEY_VK_BIT`).
//   * `TPF_MEDIUM_COLOR` = 0x1000, `TPF_BRIGHT_COLOR` = 0x2000 and
//     `TPF_USE_GRAD_PAL` = 0x4000 (`DEFINES.H:2873-2875`).
//   * `TBLACK` is the first `ColorType` enumerator (`WIN32LIB/WWSTD.H:322`).
//   * `TXT_NONE` = 0 (`CONQUER.H:16`).
#ifndef CHEKLISTSTUB_H
#define CHEKLISTSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:2853`'s `TextPrintType` (`unsigned short`); the list stores and
** forwards it. */
typedef unsigned short TextPrintType;

/* `DEFINES.H:2873-2875`, the shipped bits this unit tests or sets. */
enum {
	TPF_MEDIUM_COLOR = 0x1000,
	TPF_BRIGHT_COLOR = 0x2000,
	TPF_USE_GRAD_PAL = 0x4000
};

/* `WIN32LIB/WWSTD.H:322`, first `ColorType` enumerator. */
#define TBLACK 0

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `GADGET.H:100-110`'s `FlagEnum`, narrowed to the flags this unit reaches. */
enum {
	LEFTPRESS = 0x0001,
	LEFTRELEASE = 0x0004,
	KEYBOARD = 0x0100
};

/* `WIN32LIB/KEYBOARD.H:528-643`'s `KeyNumType`, narrowed to the values the
** list's action reads or writes; the Red Alert enumerators are the plain
** `VK_*` values (`KEYBOARD.H:156,158`). */
enum KeyNumType {
	KN_NONE = 0,
	KN_UP = 0x26,
	KN_DOWN = 0x28,
	KN_BUTTON = 0x8000
};

/* `DEFINES.H:3498-3512`'s colour scheme, fields and widths verbatim. The
** module stores the scheme pointer and reads `Shadow`. */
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

/* `WIN32LIB/GBUFFER.H:228`'s display surface, narrowed to the one call the
** module makes. The body lives in `chekliststub.cpp` as a recorder. */
class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H`. */
extern GraphicViewPortClass *LogicPage;

/* `FUNCTION.H:597`, the text-print entry the list draws through. */
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag,
	int width, int const * tabs);

/* The text-resource lookup the integer `Add_Item` forwards through. */
char const * Text_String(int string);

/* `WIN32LIB/MOUSE.H:121`, declared only; the closure's input is supplied by
** `chekliststub.cpp`. */
int Get_Mouse_Y(void);

/* `JSHELL.H:173-178`: the shipped clamp, no ordering swap. */
int Bound(int original, int min, int max);

/* The font-derived line height (`LIST.CPP:122-124`), taken as an input. */
extern int CNC_ChekList_LineHeight;

/* `JSHELL.H:142-148`: the shipped `min` template, verbatim. */
#ifdef MIN
#undef MIN
#endif
template<class T> inline T min(T value1, T value2)
{
	return (value1 < value2) ? value1 : value2;
}

/* `JSHELL.H:152-158`: the shipped `max` template, verbatim. */
template<class T> inline T max(T value1, T value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}

/* The libc helpers the module reaches, supplied by the stub TU. */
int stricmp(char const * first, char const * second);
int sprintf(char * buffer, char const * format, ...);

/* `VECTOR.H:72-176`'s `DynamicVectorClass<T>`, narrowed to the reached
** surface. The storage is the list's own; the shipped EMS manager is display
** state this unit never observes, and the growth step is bounded at 64 slots
** because capacity is not part of this unit's arithmetic. */
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) { ActiveCount = 0; }

		int Add(T const & object)
		{
			if (ActiveCount >= 64) {
				return(false);
			}
			Items[ActiveCount++] = object;
			return(true);
		}

		int Delete(int index)
		{
			if (index >= 0 && index < ActiveCount) {
				ActiveCount--;
				for (int i = index; i < ActiveCount; i++) {
					Items[i] = Items[i+1];
				}
				return(true);
			}
			return(false);
		}

		int Count(void) const { return(ActiveCount); }

		int ID(T const & object)
		{
			for (int index = 0; index < Count(); index++) {
				if (Items[index] == object) return(index);
			}
			return(-1);
		}

		T & operator[](int index) { return(Items[index]); }
		T const & operator[](int index) const { return(Items[index]); }

	private:
		T Items[64];
		int ActiveCount;
};

/* `GADGET.H:157-158`'s static scheme accessor, on its own class because the
** module spells `GadgetClass::Get_Color_Scheme()`. */
class GadgetClass {
	public:
		static RemapControlType * Get_Color_Scheme(void)
			{ return (ColorScheme); }

		static RemapControlType *ColorScheme;
};

/* `CONTROL.H:55`'s `ControlClass` with the reached `GadgetClass` members
** flattened in (`LIST.H:56`). */
class ControlClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|LEFTRELEASE, int sticky=false);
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

/* `CONTROL.CPP:71-78` + `GADGET.CPP`'s field init. */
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

/* `GADGET.CPP`'s `Sticky_Process`, with the shipped null focus paths. */
inline void ControlClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `CONTROL.CPP:122-141` with the shipped null-`Peer` path, ending in
** `GADGET.CPP`'s `Action`. */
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
		virtual int Add_Item(char const * text);
		virtual int Add_Item(int text);
		virtual void Remove_Item(char const * text);
		virtual void Remove_Item(int index);
		virtual int Count(void) const { return List.Count(); }
		virtual char const * Current_Item(void) const;
		virtual char const * Get_Item(int index) const;
		virtual void Set_Selected_Index(int index);
		virtual void Set_Selected_Index(char const * text);
		virtual int Step_Selected_Index(int step);
		virtual int Set_View_Index(int index);
		virtual void Flag_To_Redraw(void);

		TextPrintType TextFlags;
		int const *Tabs;
		DynamicVectorClass<char const *> List;
		int LineHeight;
		int LineCount;
		unsigned IsScrollActive;
		int SelectedIndex;
		int CurrentTopIndex;
};

/* `LIST.CPP:96-127`, with the font-derived `LineHeight` taken from the
** closure input instead of `Fancy_Text_Print`, and the never-observed
** up/down/slider gadget construction omitted. */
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

/* `LIST.CPP:173-195`, with the scroll-bar creation the closure never reaches
** (the stub keeps `IsScrollActive` false) left out. */
inline int ListClass::Add_Item(char const * text)
{
	if (text) {
		List.Add(text);
		Flag_To_Redraw();
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:211-217`, body verbatim. */
inline int ListClass::Add_Item(int text)
{
	if (text != TXT_NONE) {
		Add_Item(Text_String(text));
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:220-261`, with the slider calls left out because
** `IsScrollActive` never becomes true in this closure. */
inline void ListClass::Remove_Item(int index)
{
	if (index < List.Count()) {
		List.Delete(index);

		/*
		** If we just removed the selected entry, select the previous one
		*/
		if (SelectedIndex >= List.Count()) {
			SelectedIndex--;
			if (SelectedIndex < 0) {
				SelectedIndex = 0;
			}
		}

		/*
		** If we just removed the top-displayed entry, step up one item
		*/
		if (CurrentTopIndex >= List.Count()) {
			CurrentTopIndex--;
			if (CurrentTopIndex < 0)
				CurrentTopIndex = 0;
		}
	}
}

/* `LIST.CPP:279-284`, body verbatim. */
inline void ListClass::Remove_Item(char const * text)
{
	if (text) {
		Remove_Item(List.ID(text));
	}
}

/* `LIST.CPP:464-472`, body verbatim. */
inline char const * ListClass::Get_Item(int index) const
{
	if (List.Count() == 0) {
		return 0;
	}
	index = min(index, List.Count()-1);
	return(List[index]);
}

/* `LIST.CPP:488-494`, body verbatim. */
inline char const * ListClass::Current_Item(void) const
{
	if (List.Count() <= SelectedIndex) {
		return(0);
	}
	return(List[SelectedIndex]);
}

/* `LIST.CPP:575-589`, body verbatim. */
inline int ListClass::Set_View_Index(int index)
{
	index = Bound(index, 0, max(0, List.Count() - LineCount));
	if (index != CurrentTopIndex) {
		CurrentTopIndex = index;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

/* `LIST.CPP:907-922`, body verbatim. */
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
   } else {
   	SelectedIndex = 0;
   }
}

/* `LIST.CPP:939-944`, body verbatim. */
inline int ListClass::Step_Selected_Index(int step)
{
	int old = SelectedIndex;

	Set_Selected_Index(old + step);
	return(old);
}

/* `LIST.CPP:947-954`, reduced to the base flag because `IsScrollActive`
** never becomes true in this closure. */
inline void ListClass::Flag_To_Redraw(void)
{
	ControlClass::Flag_To_Redraw();
}

/* `LIST.CPP:959-968`, body verbatim. */
inline void ListClass::Set_Selected_Index(char const * text)
{
	if (text && List.Count() > 0) {
		for (int index = 0; index < List.Count(); index++) {
			if (stricmp(List[index], text) == 0) {
				Set_Selected_Index(index);
				break;
			}
		}
	}
}

/* `LIST.CPP:299-339`, body verbatim. */
inline int ListClass::Action(unsigned flags, KeyNumType & key)
{
	if (flags & LEFTRELEASE) {
		key = KN_NONE;
		flags &= (~LEFTRELEASE);
		ControlClass::Action(flags, key);
		return(true);
	} else {

		/*
		** Handle keyboard events here.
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
			SelectedIndex = min(SelectedIndex, List.Count()-1);
			if (SelectedIndex == -1) SelectedIndex = 0;
		}
	}
	return(ControlClass::Action(flags, key));
}

#endif
