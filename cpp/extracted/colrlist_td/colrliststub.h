// The closure `colrlist.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/COLRLIST.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 81 own live lines, and its live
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
//     `GADGET.CPP:101-117`) and `Flag_To_Redraw` (`GADGET.CPP:668-671`). The
//     shipped `Peer` pointer is omitted because this unit never sets or reads
//     it; only `ListClass::Add_Item` raises the redraw flag.
//   * `ListClass`: the constructor's reached field initialisation
//     (`LIST.CPP:79-112`; the up/down/slider gadgets it also constructs are
//     display machinery this unit never observes, so their geometry-only
//     construction is omitted and `LineHeight` is taken from the font-derived
//     closure input), `Add_Item(char const *)` (`LIST.CPP:139-163`, with the
//     scroll-bar creation left out because `IsScrollActive` never becomes true
//     in this closure), `Add_Item(int)` (`LIST.CPP:177-183`, forwarding through
//     `Text_String`), `Remove_Item(char const *)` (`LIST.CPP:198-239`, with the
//     slider calls left out for the same reason) and `Flag_To_Redraw`
//     (`GADGET.CPP:668-671`).
//   * The `List` container is the shipped `DynamicVectorClass<char const *>`
//     wall (`LIST.H:112`); the module also holds its own
//     `DynamicVectorClass<char>` `Colors` (`COLRLIST.H:72`). Both use the same
//     shipped template surface: `Add` (`VECTOR.H:857-884`), `Delete`
//     (`VECTOR.H:973-993`), `Clear` (`VECTOR.H:134`), `Count` (`VECTOR.H:137`),
//     `ID` (`VECTOR.H:830-837`) and both `operator[]` accessors
//     (`VECTOR.H:85-86`). The shipped growth machinery is bounded here at 64
//     slots; capacity is not observable in this unit's arithmetic.
//   * The shipped one-bit field this unit can reach, `IsScrollActive`, is a
//     plain `unsigned`: only its boolean value is observable, and the
//     translator emits full-width fields anyway.
//
// The display layer is not this unit's arithmetic. `Conquer_Clip_Text_Print`
// (`FUNCTION.H:444`) and `LogicPage`'s `Draw_Rect` / `Fill_Rect`
// (`WIN32LIB/GBUFFER.H:298-299`) are declared here and defined in
// `colrliststub.cpp` as recorders, so the differential harness sees the calls
// without a screen. `CNC_ColorList_LineHeight` is the font-derived line height
// the shipped constructor computes as `FontHeight+FontYSpacing-1`; the stub
// takes the already-derived value as an input because font state is display
// state. `Text_String` (`FUNCTION.H:774`) is the text-resource lookup the
// integer `Add_Item` forwards through; it is supplied by the harness.
//
// The shipped values are pinned:
//
//   * `TBLACK` is the first `ColorType` enumerator (`WIN32LIB/WWSTD.H:203`), 0;
//     `BLACK` is the twelfth, 12; `LTGREY` is the fourteenth, 14; `WHITE` is
//     the sixteenth, 15 (`WWSTD.H:203-220`).
//   * `TPF_6PT_GRAD` = 0x0006 and `TPF_BRIGHT_COLOR` = 0x2000 are the shipped
//     `TextPrintType` bits (`DEFINES.H:1901,1913`).
//   * `LEFTPRESS` = 0x0001, `LEFTRELEASE` = 0x0004 and `KEYBOARD` = 0x0100 are
//     the first, third and ninth `GadgetClass::FlagEnum` enumerators
//     (`GADGET.H:99-108`).
//   * `TXT_NONE` = 0 (`CONQUER.H:16`); `SELECT_NONE`..`SELECT_INVERT` are the
//     module's own enumerators, 0..4.
#ifndef COLRLISTSTUB_H
#define COLRLISTSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `DEFINES.H:1894-1915`'s `TextPrintType` (`unsigned short`); the list stores
** and forwards it. */
typedef unsigned short TextPrintType;

/* `DEFINES.H:1901,1913`, the two shipped bits this unit tests or sets. */
enum {
	TPF_6PT_GRAD = 0x0006,
	TPF_BRIGHT_COLOR = 0x2000
};

/* `WIN32LIB/WWSTD.H:203-220`'s `ColorType`, the values this unit passes. */
#define TBLACK 0
#define BLACK 12
#define LTGREY 14
#define WHITE 15

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `GADGET.H:99-108`'s `FlagEnum`, narrowed to the flags this unit reaches. */
enum {
	LEFTPRESS = 0x0001,
	LEFTRELEASE = 0x0004,
	KEYBOARD = 0x0100
};

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the two calls the
** list makes. The bodies live in `colrliststub.cpp` as recorders. */
class GraphicViewPortClass {
	public:
		void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H:127`. */
extern GraphicViewPortClass *LogicPage;

/* `FUNCTION.H:444`, the text-print entry the list draws through. */
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width,
	int const * tabs);

/* `FUNCTION.H:774`'s text-resource lookup, supplied by the harness. */
char const * Text_String(int string);

/* The font-derived line height (`LIST.CPP:105-106`), taken as an input. */
extern int CNC_ColorList_LineHeight;

/* `VECTOR.H:72-176`'s `VectorClass<T>`/`DynamicVectorClass<T>`, narrowed to
** the reached surface. The storage is the list's own; the shipped EMS manager
** is display state this unit never observes, and the growth step is bounded
** at 64 slots because capacity is not part of this unit's arithmetic. */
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

		int Delete(T const & object)
		{
			int index = ID(object);
			if (index != -1) {
				return(Delete(index));
			}
			return(false);
		}

		int Delete(int index)
		{
			if (index < ActiveCount) {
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

		T & operator[](unsigned index) { return(Items[index]); }
		T const & operator[](unsigned index) const { return(Items[index]); }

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

/* `GADGET.CPP:668-671`, body verbatim. */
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

/* `LIST.CPP:139-163`, with the scroll-bar creation the closure never reaches
** (the stub keeps `IsScrollActive` false) left out. */
inline int ListClass::Add_Item(char const * text)
{
	if (text) {
		List.Add(text);
		Flag_To_Redraw();
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:177-183`, body verbatim. */
inline int ListClass::Add_Item(int text)
{
	if (text != TXT_NONE) {
		Add_Item(Text_String(text));
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:198-239`, with the slider calls left out because `IsScrollActive`
** never becomes true in this closure. */
inline void ListClass::Remove_Item(char const * text)
{
	if (text) {
		List.Delete(text);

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

/* `GADGET.CPP:668-671`, body verbatim. */
inline void ListClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

#endif
