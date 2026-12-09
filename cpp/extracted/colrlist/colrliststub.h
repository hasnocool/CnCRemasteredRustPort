// The closure `colrlist.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/COLRLIST.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 77 own live lines, and its live
// bodies are the constructor, the destructor, both `Add_Item` overloads,
// `Remove_Item`, `Set_Selected_Style` and `Draw_Entry`. The two `*Class` names
// it reaches are `ColorListClass` (the module) and `ListClass` (its concrete
// base).
//
// The base is de-virtualised here, the way `chekliststub.h` de-virtualises
// `ListClass` for the check-mark list and `checkboxstub.h` de-virtualises
// `ToggleClass`:
//
//   * `ControlClass`: the constructor (`CONTROL.CPP:70-75` +
//     `GADGET.CPP:101-117`) and `Flag_To_Redraw` (`GADGET.CPP:713-716`). The
//     shipped `Peer` pointer is omitted because this unit never sets or reads
//     it; only `ListClass::Add_Item` / `Remove_Item` raise the redraw flag.
//   * `ListClass`: the constructor's reached field initialisation
//     (`LIST.CPP:79-112`; the up/down/slider gadgets it also constructs are
//     display machinery this unit never observes, so their geometry-only
//     construction is omitted and `LineHeight` is taken from the font-derived
//     closure input), `Add_Item(char const *)` (`LIST.CPP:173-199`, with the
//     scroll-bar creation left out because `IsScrollActive` never becomes true
//     in this closure), `Add_Item(int)` (`LIST.CPP:211-217`, forwarding through
//     `Text_String`), both `Remove_Item` overloads (`LIST.CPP:279-285` and
//     `:405-450`, with the slider calls left out for the same reason) and
//     `Flag_To_Redraw` (`GADGET.CPP:713-716`).
//   * The `List` container is the shipped `DynamicVectorClass<char const *>`
//     wall (`LIST.H:112`); the module also holds its own
//     `DynamicVectorClass<RemapControlType *>` `Colors` (`COLRLIST.H:71`).
//     Both use the same shipped template surface: `Add` (`VECTOR.H:539-570`),
//     `Delete` (`VECTOR.H:663-684`), `Clear` (`VECTOR.H:138`), `Count`
//     (`VECTOR.H:150`), `ID` (`VECTOR.H:512-520`) and both `operator[]`
//     accessors (`VECTOR.H:84-85`). The shipped growth machinery is bounded
//     here at 64 slots; capacity is not observable in this unit's arithmetic.
//   * The shipped one-bit field this unit can reach, `IsScrollActive`, is a
//     plain `unsigned`: only its boolean value is observable, and the
//     translator emits full-width fields anyway.
//
// The display layer is not this unit's arithmetic. `Conquer_Clip_Text_Print`
// (`FUNCTION.H:597`) and `LogicPage`'s `Draw_Rect` / `Fill_Rect`
// (`WIN32LIB/GBUFFER.H:298-299`) are declared here and defined in
// `colrliststub.cpp` as recorders, so the differential harness sees the calls
// without a screen. `CNC_ColorList_LineHeight` is the font-derived line height
// the shipped constructor computes as `FontHeight+FontYSpacing-1`; the stub
// takes the already-derived value as an input because font state is display
// state. `Text_String` (`INLINE.H:921`) is the text-resource lookup the integer
// `Add_Item` forwards through; it is supplied by the harness.
//
// The shipped values are pinned:
//
//   * `TBLACK` is the first `ColorType` enumerator (`WIN32LIB/WWSTD.H:322`), 0.
//   * `TPF_6PT_GRAD` = 0x0006 and `TPF_BRIGHT_COLOR` = 0x2000 are the shipped
//     `TextPrintType` bits (`DEFINES.H:2860,2874`).
//   * `LEFTPRESS` = 0x0001, `LEFTRELEASE` = 0x0004 and `KEYBOARD` = 0x0100 are
//     the first, third and ninth `GadgetClass::FlagEnum` enumerators
//     (`GADGET.H:99-108`).
//   * `TXT_NONE` = 0 (`CONQUER.H:16`); `SELECT_NORMAL`..`SELECT_INVERT` are
//     the module's own enumerators, 0..4.
#ifndef COLRLISTSTUB_H
#define COLRLISTSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:2853`'s `TextPrintType` (`unsigned short`); the list stores and
** forwards it. */
typedef unsigned short TextPrintType;

/* `DEFINES.H:2860,2874`, the two shipped bits this unit tests or sets. */
enum {
	TPF_6PT_GRAD = 0x0006,
	TPF_BRIGHT_COLOR = 0x2000
};

/* `WIN32LIB/WWSTD.H:322`, first `ColorType` enumerator. */
#define TBLACK 0

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `GADGET.H:99-108`'s `FlagEnum`, narrowed to the flags this unit reaches. */
enum {
	LEFTPRESS = 0x0001,
	LEFTRELEASE = 0x0004,
	KEYBOARD = 0x0100
};

/* `DEFINES.H:3498`'s colour scheme, fields and widths verbatim. The unit
** stores pointers to it and reads only `Color`. */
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

/* `WIN32LIB/GBUFFER.H:228`'s display surface, narrowed to the two calls the
** list makes. The bodies live in `colrliststub.cpp` as recorders. */
class GraphicViewPortClass {
	public:
		void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H:127`. */
extern GraphicViewPortClass *LogicPage;

/* `FUNCTION.H:597`, the text-print entry the list draws through. */
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag,
	int width, int const * tabs);

/* `INLINE.H:921`'s text-resource lookup, supplied by the harness. */
char const * Text_String(int string);

/* The font-derived line height (`LIST.CPP:107-108`), taken as an input. */
extern int CNC_ColorList_LineHeight;

/* `VECTOR.H:72-176`'s `VectorClass<T>`/`DynamicVectorClass<T>`, narrowed to
** the reached surface. The storage is the list's own; the shipped EMS manager
** is display state this unit never observes, and the growth step is bounded at
** 64 slots because capacity is not part of this unit's arithmetic. */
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

		void Clear(void) { ActiveCount = 0; }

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

/* `CONTROL.H:55`'s `ControlClass` with `GadgetClass`'s reached members
** flattened in (`LIST.H:56`). */
class ControlClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|LEFTRELEASE, int sticky=false);
		virtual void Flag_To_Redraw(void);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;

		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		unsigned ID;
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

/* `GADGET.CPP:713-716`, body verbatim. */
inline void ControlClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `LIST.H:56`'s `ListClass`, flattened onto the reached `ControlClass`
** surface. */
class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags, void const * up, void const * down);
		virtual int Add_Item(char const * text);
		virtual int Add_Item(int text);
		virtual void Remove_Item(char const * text);
		virtual void Remove_Item(int index);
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

/* `LIST.CPP:79-112`, with the font-derived `LineHeight` taken from the closure
** input instead of `Fancy_Text_Print`, and the never-observed up/down/slider
** gadget construction omitted. */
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
	LineHeight = CNC_ColorList_LineHeight;
	LineCount = (h-1) / LineHeight;
}

/* `LIST.CPP:173-199`, with the scroll-bar creation the closure never reaches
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

/* `LIST.CPP:279-285`, body verbatim. */
inline void ListClass::Remove_Item(char const * text)
{
	if (text) {
		Remove_Item(List.ID(text));
	}
}

/* `LIST.CPP:220-261`, with the slider calls left out because `IsScrollActive`
** never becomes true in this closure. */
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

/* `GADGET.CPP:713-716`, body verbatim. */
inline void ListClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

#endif
