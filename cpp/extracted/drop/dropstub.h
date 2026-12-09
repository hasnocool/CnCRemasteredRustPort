// The closure `drop.cpp` needs from the object model.
//
// `REDALERT/DROP.CPP` is 145 own live lines: the `DropListClass` constructor,
// `Zap`, `Add`/`Add_Tail`/`Add_Head`, `Remove`, `Add_Item`, `Current_Item`,
// `Current_Index`, both `Set_Selected_Index` overloads, `Clear_Focus`,
// `Peer_To_Peer`, `Expand`, `Collapse`, `operator=`, the copy constructor and
// `Set_Position`. It includes `function.h`, the umbrella that pulls in the
// whole object model, plus `drop.h`.
//
// Measured class set: `['ControlClass', 'DropListClass', 'EditClass',
// 'LinkClass']`. All three bases are de-virtualised here, and the deeper
// `GadgetClass`, `ToggleClass`, `ShapeButtonClass`, `ListClass`,
// `GaugeClass` and `SliderClass` chain is flattened onto the members this unit
// actually reaches:
//
//   * `LinkClass` -- the intrusive doubly-linked list the gadget add/remove
//     calls splice (`LINK.CPP:81-420`, body verbatim).
//   * `GadgetClass` -- constructor (`GADGET.CPP:101-117`), copy constructor
//     (`GADGET.CPP:134-144`), `Flag_To_Redraw` (`GADGET.CPP:713-716`),
//     `Set_Position` (`GADGET.CPP:864-868`) and `Remove`
//     (`GADGET.CPP:281-285`); the focus guard is the shipped static
//     (`GADGET.CPP:790-796,763-774,814-817`).
//   * `ControlClass` -- constructor/copy constructor and `Make_Peer`
//     (`CONTROL.CPP:70-75,96-99,166-169`). `Action`/`Draw_Me` are not reached
//     by this unit's own bodies and are not declared.
//   * `EditClass` -- constructor (`EDIT.CPP:80-106`), destructor
//     (`EDIT.CPP:122-127`) and `Set_Text` (`EDIT.CPP:144-150`). The shipped
//     `w == -1 || h == -1` auto-size branch is display measurement this unit
//     never reaches: every `DropListClass` construction passes explicit
//     `w` and `h` (the shipped constructor argument list), so it is omitted.
//   * `ToggleClass` -- constructor only (`TOGGLE.CPP:62-67`); `ShapeButtonClass`
//     derives it (`SHAPEBTN.H:40`).
//   * `ShapeButtonClass` -- both constructors and `Set_Shape`
//     (`SHAPEBTN.CPP:55-58,85-92,109-116`), reached by the `DropButton`
//     member; `Get_Shape_Data` is the shipped inline (`SHAPEBTN.H:47`).
//   * `GaugeClass`/`SliderClass` -- only the reached slice of the list's
//     scroll gadget: the constructors, `Set_Maximum`, `Set_Thumb_Size`,
//     `Set_Value`, `Step` and `Get_Value` (`GAUGE.CPP:59-67,90-125`,
//     `SLIDER.CPP:63-90,134-185,305-317`). `Recalc_Thumb` keeps the shipped
//     pixel arithmetic (`SLIDER.CPP:202-212`) without the fixed-point helper,
//     because the thumb pixels are display state this unit never reads.
//   * `ListClass` -- constructor/copy constructor (`LIST.CPP:79-130`),
//     `Add_Item` (`LIST.CPP:170-197`), `Current_Item`/`Current_Index`/
//     `Get_Item` (`LIST.CPP:464-475,490-523`), `Set_Selected_Index(int)`
//     (`LIST.CPP:907-920`), `Flag_To_Redraw` (`LIST.CPP:936-944`),
//     `Set_Position` (`LIST.CPP:132-142`), `Add`/`Add_Tail`/`Add_Head`
//     (`LIST.CPP:769-850`), `Remove` (`LIST.CPP:863-878`),
//     `Add_Scroll_Bar`/`Remove_Scroll_Bar` (`LIST.CPP:605-655,673-688`),
//     `Count` (`LIST.H:67`) and the `DynamicVectorClass<char const *>`
//     surface it uses: `Add`, `Count`, `operator[]` (`LIST.H:116`).
//
// The shipped one-bit fields (`IsDropped`, `IsScrollActive`, `IsToRepaint`,
// `IsSticky`, `IsDisabled`, the `ToggleClass` bits) are plain `unsigned` here:
// every reached read/write treats them as a boolean, and the translator emits
// full-width fields anyway.
//
// Display/input state is not this unit's arithmetic. `FontHeight` and
// `FontYSpacing` are the font globals `Fancy_Text_Print` would set; the
// differential harness supplies them directly and records the one
// `Fancy_Text_Print("", 0, 0, 0, 0, flags)` call the constructor makes.
// `Get_Build_Frame_Width`/`Height` are the shipped header readers
// (`2KEYFRAM.CPP:543-573`), transcribed over the shipped
// `KeyFrameHeaderType` (`2KEYFRAM.CPP:45-54`), so both sides read the same
// shape header bytes.
//
// The shipped values are pinned:
//
//   * `LEFTPRESS` = 0x0001, `LEFTHELD` = 0x0002, `LEFTRELEASE` = 0x0004,
//     `RIGHTPRESS` = 0x0010 and `KEYBOARD` = 0x0100 are the first, second,
//     third, fifth and ninth `GadgetClass::FlagEnum` enumerators
//     (`GADGET.H:101-111`).
//   * `KN_BUTTON` = `WWKEY_BTN_BIT` = 0x8000 (`WIN32LIB/KEYBOARD.H:655`).
//   * `ALPHANUMERIC` = `ALPHA|NUMERIC|MISC` = 0x0007 (`EDIT.H:41-46`).
//   * `TPF_CENTER` = 0x0100 (`DEFINES.H:2871`).
//   * `RESFACTOR` = 2 under `WIN32` (`DEFINES.H:220-227`), so the shipped
//     `9*RESFACTOR` is 18.
#ifndef DROPSTUB_H
#define DROPSTUB_H

#include <stddef.h>
#include <string.h>

/* `DEFINES.H:220-227`: the shipped `WIN32` build's resolution factor, so the
** unit's `9*RESFACTOR` is 18. */
#define RESFACTOR 2

typedef unsigned short TextPrintType;

/* `LIST.H:...`'s template list, named by the header's uninstantiated
** `TDropListClass<T>`; the template body is never translated. */
template<class T> class TListClass;

/* `DEFINES.H:2871`'s `TPF_CENTER`, the only text flag the edit base clears. */
enum { TPF_CENTER = 0x0100 };

/* `GADGET.H:101-111`'s `FlagEnum`, narrowed to the flags this unit uses. */
enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010,
	KEYBOARD = 0x0100
};

/* `WIN32LIB/KEYBOARD.H:655`'s `KeyNumType`, narrowed to the value this unit
** writes. */
enum KeyNumType {
	KN_NONE = 0,
	KN_BUTTON = 0x8000
};

/* `JSHELL.H:142-162`'s shipped min/max and `:135`'s `Bound`. */
template<class T> inline T min(T value1, T value2)
{
	if (value1 < value2) {
		return(value1);
	}
	return(value2);
}

template<class T> inline T max(T value1, T value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}

inline int Bound(int original, int minval, int maxval)
{
	if (original < minval) {
		original = minval;
	}
	if (original > maxval) {
		original = maxval;
	}
	return(original);
}

/* The font globals `Fancy_Text_Print` sets in the shipped build; supplied by
** the harness as closure inputs. */
extern int FontHeight;
extern int FontYSpacing;

class RemapControlType;

/* `WWSTD.H`/`WIN32LIB`'s case-insensitive compare; the crate routes it onto
** the shipped `cnc_strcasecmp`. */
int stricmp(char const * a, char const * b);

/* `FUNCTION.H:601`'s printer, recorded by the harness. */
void Fancy_Text_Print(char const * text, unsigned x, unsigned y, RemapControlType * fore, unsigned back, TextPrintType flag);

/* `2KEYFRAM.CPP:45-54`'s shipped shape header. */
typedef struct {
	unsigned short frames;
	unsigned short x;
	unsigned short y;
	unsigned short width;
	unsigned short height;
	unsigned short largest_frame_size;
	short flags;
} KeyFrameHeaderType;

/* `2KEYFRAM.CPP:543-573`, body verbatim over the shipped header. */
inline unsigned short Get_Build_Frame_Width(void const * dataptr)
{
	if (dataptr) {
		return(((KeyFrameHeaderType const *)dataptr)->width);
	}
	return(0);
}

inline unsigned short Get_Build_Frame_Height(void const * dataptr)
{
	if (dataptr) {
		return(((KeyFrameHeaderType const *)dataptr)->height);
	}
	return(0);
}

/* `LINK.H:41-80`, `LINK.CPP:81-420`, body verbatim. */
class LinkClass {
	public:
		LinkClass(void) : Next(0), Prev(0) {}
		LinkClass(LinkClass const & link);
		virtual ~LinkClass(void);

		LinkClass * Get_Next(void) const { return(Next); }
		LinkClass * Get_Prev(void) const { return(Prev); }

		LinkClass & Add(LinkClass & object);
		LinkClass & Add_Tail(LinkClass & object);
		LinkClass & Add_Head(LinkClass & object);
		LinkClass & Head_Of_List(void);
		LinkClass & Tail_Of_List(void);
		void Zap(void);
		LinkClass * Remove(void);

		LinkClass & operator=(LinkClass const & link);

	private:
		LinkClass * Next;
		LinkClass * Prev;
};

inline LinkClass::LinkClass(LinkClass const & link) :
	Next(0), Prev(0)
{
	Add((LinkClass &)link);
}

inline LinkClass::~LinkClass(void)
{
	Remove();
}

inline void LinkClass::Zap(void)
{
	Next = 0;
	Prev = 0;
}

inline LinkClass & LinkClass::operator = (LinkClass const & link)
{
	if (&link == this) return(*this);

	Remove();
	Add((LinkClass &)link);

	return(*this);
}

inline LinkClass & LinkClass::Head_Of_List(void)
{
	LinkClass * link = this;
	while (link->Prev) {
		link = link->Prev;
		if (link == this) break;
	}
	return(*link);
}

inline LinkClass & LinkClass::Tail_Of_List(void)
{
	LinkClass * link = this;
	while (link->Next) {
		link = link->Next;
		if (link == this) break;
	}
	return(*link);
}

inline LinkClass & LinkClass::Add(LinkClass & list)
{
	LinkClass * ptr;

	ptr = list.Next;
	list.Next = this;
	Prev = &list;
	Next = ptr;
	if (ptr) {
		ptr->Prev = this;
	}
	return(Head_Of_List());
}

inline LinkClass & LinkClass::Add_Head(LinkClass & list)
{
	LinkClass * ptr;

	ptr = &list.Head_Of_List();
	ptr->Prev = this;
	Next = ptr;
	Prev = 0;
	return(*this);
}

inline LinkClass & LinkClass::Add_Tail(LinkClass & list)
{
	LinkClass * ptr;

	ptr = &list.Tail_Of_List();
	ptr->Next = this;
	Prev = ptr;
	Next = 0;
	return(Head_Of_List());
}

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

/* `GADGET.H:96-232`'s reached surface. */
class GadgetClass : public LinkClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		GadgetClass(GadgetClass const & gadget);
		~GadgetClass(void) {}

		void Flag_To_Redraw(void);
		void Set_Position(int x, int y);
		GadgetClass * Remove(void);

		void Set_Focus(void);
		void Clear_Focus(void);
		bool Has_Focus(void);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;

		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		static GadgetClass *Focused;
};

inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky) :
	X(x), Y(y), Width(w), Height(h), IsToRepaint(false), IsSticky(sticky), IsDisabled(false), Flags(flags)
{
	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}
}

inline GadgetClass::GadgetClass(GadgetClass const & gadget) :
	X(gadget.X),
	Y(gadget.Y),
	Width(gadget.Width),
	Height(gadget.Height),
	IsToRepaint(gadget.IsToRepaint),
	IsSticky(gadget.IsSticky),
	IsDisabled(gadget.IsDisabled),
	Flags(gadget.Flags)
{
}

inline void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

inline void GadgetClass::Set_Position(int x, int y)
{
	X = x;
	Y = y;
}

inline void GadgetClass::Set_Focus(void)
{
	if (Focused) {
		Focused->Flag_To_Redraw();
		Focused->Clear_Focus();
	}
	Flags |= KEYBOARD;
	Focused = this;
}

inline void GadgetClass::Clear_Focus(void)
{
	if (Focused == this) {
		Flags &= ~KEYBOARD;
		Focused = 0;
	}
}

inline bool GadgetClass::Has_Focus(void)
{
	return(this == Focused);
}

inline GadgetClass * GadgetClass::Remove(void)
{
	Clear_Focus();
	return((GadgetClass *)LinkClass::Remove());
}

/* `CONTROL.H:55-84`'s reached surface. */
class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);
		ControlClass(ControlClass const & control);

		void Make_Peer(GadgetClass & gadget);

		unsigned ID;

	protected:
		GadgetClass * Peer;
};

inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
}

inline ControlClass::ControlClass(ControlClass const & control) :
	GadgetClass(control),
	ID(control.ID),
	Peer(control.Peer)
{
}

inline void ControlClass::Make_Peer(GadgetClass & gadget)
{
	Peer = &gadget;
}

/* `TOGGLE.H:46-79`, constructor verbatim. */
class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
}

/* `EDIT.H:38-124`'s reached surface. */
class EditClass : public ControlClass {
	public:
		typedef enum EditStyle {
			ALPHA			=0x0001,
			NUMERIC		=0x0002,
			MISC			=0x0004,
			UPPERCASE	=0x0008,
			ALPHANUMERIC=(int)ALPHA|(int)NUMERIC|(int)MISC
		} EditStyle;

		EditClass(int id, char * text, int max_len, TextPrintType flags, int x, int y, int w=-1, int h=-1, EditStyle style=ALPHANUMERIC);
		~EditClass(void);

		void Set_Text(char * text, int max_len);
		char * Get_Text(void) {return(String);};

	protected:
		TextPrintType TextFlags;
		EditStyle EditFlags;
		char *String;
		int MaxLength;
		int Length;
		RemapControlType * Color;

	private:
		int IsReadOnly;
};

inline EditClass::EditClass(int id, char * text, int max_len, TextPrintType flags, int x, int y, int w, int h, EditStyle style) :
	ControlClass (id, x, y, w, h, LEFTPRESS), String(text)
{
	TextFlags = flags & ~(TPF_CENTER);
	EditFlags = style;
	Set_Text(text, max_len);
	Color = 0;

	/* The `w == -1 || h == -1` auto-size branch is not reached: every
	** DropListClass construction passes explicit w and h
	** (`DROP.CPP:39`). */

	IsReadOnly = 0;
}

inline EditClass::~EditClass(void)
{
	if (Has_Focus()) {
		Clear_Focus();
	}
}

inline void EditClass::Set_Text(char * text, int max_len)
{
	String = text;
	MaxLength = max_len-1;
	Length = strlen(String);
	Flag_To_Redraw();
}

/* `SHAPEBTN.H:40-64` and `SHAPEBTN.CPP:55-116`. */
class ShapeButtonClass : public ToggleClass {
	public:
		ShapeButtonClass(void);
		ShapeButtonClass(unsigned id, void const * shapes, int x, int y);

		void Set_Shape(void const * data);
		void const * Get_Shape_Data(void) {return(ShapeData);};

		enum ShapeButtonClassEnums {
			UP_SHAPE,
			DOWN_SHAPE,
			DISABLED_SHAPE
		};

		unsigned ReflectButtonState;

	protected:
		void const * ShapeData;
};

inline ShapeButtonClass::ShapeButtonClass(void) :
	ToggleClass(0, 0, 0, 0, 0),
	ReflectButtonState(false)
{
}

inline ShapeButtonClass::ShapeButtonClass(unsigned id, void const * shape, int x, int y) :
	ToggleClass(id, x, y, 0, 0),
	ReflectButtonState(false)
{
	Set_Shape(shape);
}

inline void ShapeButtonClass::Set_Shape(void const * data)
{
	ShapeData = data;
	if (ShapeData) {
		Width = Get_Build_Frame_Width(ShapeData);
		Height = Get_Build_Frame_Height(ShapeData);
	}
}

/* `GAUGE.H:38-81`, reached slice. */
class GaugeClass : public ControlClass {
	public:
		GaugeClass(unsigned id, int x, int y, int w, int h);

		int Set_Maximum(int value);
		int Set_Value(int value);
		int Get_Value(void) const {return (CurValue);};

		unsigned IsColorized;

	protected:
		unsigned HasThumb;
		unsigned IsHorizontal;
		int MaxValue;
		int CurValue;
		int ClickDiff;
};

inline GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTHELD|LEFTPRESS|LEFTRELEASE, true)
{
	Set_Maximum(255);
	Set_Value(0);

	HasThumb = true;
	IsHorizontal = (w > h);
	IsColorized = true;

	ClickDiff = 0;
}

inline int GaugeClass::Set_Maximum(int value)
{
	if (value != MaxValue) {
		MaxValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

inline int GaugeClass::Set_Value(int value)
{
	value = Bound(value, 0, MaxValue);
	if (value != CurValue) {
		CurValue = value;
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

/* `SLIDER.H:56-105`, reached slice; the plus/minus gadgets belong to a
** non-listbox slider and are never created here (the list passes
** `belong_to_list = true`). */
class SliderClass : public GaugeClass {
	public:
		SliderClass(unsigned id, int x, int y, int w, int h, int belong_to_list=false);

		int Set_Maximum(int value);
		void Set_Thumb_Size(int value);
		int Set_Value(int value);
		int Step(int up);

	protected:
		unsigned BelongToList;
		int Thumb;
		int ThumbSize;
		int ThumbStart;

		void Recalc_Thumb(void);
};

inline SliderClass::SliderClass(unsigned id, int x, int y, int w, int h, int belong_to_list) :
	GaugeClass(id, x, y, w, h)
{
	BelongToList = belong_to_list ? true : false;
	Set_Thumb_Size(1);
	Recalc_Thumb();
	IsColorized = 0;
}

inline int SliderClass::Set_Maximum(int value)
{
	if (GaugeClass::Set_Maximum(value)) {
		Recalc_Thumb();
		return(true);
	}
	return(false);
}

inline void SliderClass::Set_Thumb_Size(int value)
{
	Thumb = min(value, MaxValue);
	Thumb = max(Thumb, 1);
	Flag_To_Redraw();
	Recalc_Thumb();
}

inline int SliderClass::Set_Value(int value)
{
	value = min(value, MaxValue-Thumb);

	if (GaugeClass::Set_Value(value)) {
		Recalc_Thumb();
		return(true);
	}
	return(false);
}

inline int SliderClass::Step(int up)
{
	if (up) {
		return(Set_Value(CurValue - 1));
	}
	return(Set_Value(CurValue + 1));
}

/* `SLIDER.CPP:202-212`'s pixel arithmetic without the fixed-point helper;
** the thumb pixels are display state this unit never reads. */
inline void SliderClass::Recalc_Thumb(void)
{
	int length = IsHorizontal ? Width : Height;
	int size = (MaxValue != 0) ? (length * Thumb) / MaxValue : 0;
	ThumbSize = max(size, 4);
	int start = (MaxValue != 0) ? (length * CurValue) / MaxValue : 0;
	ThumbStart = min(start, length-ThumbSize);
}

/* `LIST.H:112`'s `DynamicVectorClass<char const *>`, narrowed to the reached
** surface. The shipped EMS-backed storage is not observable here. */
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

/* `LIST.H:56-146`'s reached surface. */
class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags, void const * up, void const * down);
		ListClass(ListClass const & list);
		~ListClass(void);

		int Add_Item(char const * text);
		int Count(void) const {return List.Count();};
		int Current_Index(void) const;
		char const * Current_Item(void) const;
		char const * Get_Item(int index) const;
		void Set_Selected_Index(int index);
		int Set_View_Index(int index);
		void Flag_To_Redraw(void);
		void Set_Position(int x, int y);

		LinkClass & Add(LinkClass & object);
		LinkClass & Add_Tail(LinkClass & object);
		LinkClass & Add_Head(LinkClass & object);
		GadgetClass * Remove(void);

		int Add_Scroll_Bar(void);
		int Remove_Scroll_Bar(void);

	protected:
		TextPrintType TextFlags;
		int const *Tabs;
		DynamicVectorClass List;
		int LineHeight;
		int LineCount;
		unsigned IsScrollActive;
		ShapeButtonClass UpGadget;
		ShapeButtonClass DownGadget;
		SliderClass ScrollGadget;
		int SelectedIndex;
		int CurrentTopIndex;
};

inline ListClass::ListClass(int id, int x, int y, int w, int h, TextPrintType flags, void const * up, void const * down) :
	ControlClass(id, x, y, w, h, LEFTPRESS | LEFTRELEASE | KEYBOARD, false),
	UpGadget(0, up, x+w, y),
	DownGadget(0, down, x+w, y+h),
	ScrollGadget(0, x+w, y, 0, h, true)
{
	UpGadget.X -= UpGadget.Width;
	DownGadget.X -= DownGadget.Width;
	DownGadget.Y -= DownGadget.Height;
	ScrollGadget.X -= max(UpGadget.Width, DownGadget.Width);
	ScrollGadget.Y = Y+UpGadget.Height;
	ScrollGadget.Height -= UpGadget.Height + DownGadget.Height;
	ScrollGadget.Width = max(UpGadget.Width, DownGadget.Width);

	TextFlags = flags;
	IsScrollActive = false;
	Tabs = 0;
	SelectedIndex = 0;
	CurrentTopIndex = 0;
	LineHeight = FontHeight+FontYSpacing-1;
	LineCount = (h-1) / LineHeight;
}

inline ListClass::ListClass(ListClass const & list) :
	ControlClass(list),
	TextFlags(list.TextFlags),
	Tabs(list.Tabs),
	List(list.List),
	LineHeight(list.LineHeight),
	LineCount(list.LineCount),
	IsScrollActive(list.IsScrollActive),
	UpGadget(list.UpGadget),
	DownGadget(list.DownGadget),
	ScrollGadget(list.ScrollGadget),
	SelectedIndex(list.SelectedIndex),
	CurrentTopIndex(list.CurrentTopIndex)
{
	UpGadget.Make_Peer(*this);
	DownGadget.Make_Peer(*this);
	ScrollGadget.Make_Peer(*this);
}

inline ListClass::~ListClass(void)
{
	Remove_Scroll_Bar();
}

inline int ListClass::Add_Item(char const * text)
{
	if (text) {
		List.Add(text);
		Flag_To_Redraw();

		if (List.Count() > LineCount) {
			Add_Scroll_Bar();
		}

		if (IsScrollActive) {
			ScrollGadget.Set_Maximum(List.Count());
		}
	}
	return(List.Count() - 1);
}

inline int ListClass::Current_Index(void) const
{
	return(SelectedIndex);
}

inline char const * ListClass::Current_Item(void) const
{
	if (List.Count() <= SelectedIndex) {
		return(0);
	}
	return(List[SelectedIndex]);
}

inline char const * ListClass::Get_Item(int index) const
{
	if (List.Count() == 0) {
		return NULL;
	}
	index = min(index, List.Count()-1);
	return(List[index]);
}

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

inline void ListClass::Flag_To_Redraw(void)
{
	if (IsScrollActive) {
		UpGadget.Flag_To_Redraw();
		DownGadget.Flag_To_Redraw();
		ScrollGadget.Flag_To_Redraw();
	}
	GadgetClass::Flag_To_Redraw();
}

inline void ListClass::Set_Position(int x, int y)
{
	UpGadget.X = x + Width - UpGadget.Width;
	UpGadget.Y = y;
	DownGadget.X = x + Width - DownGadget.Width;
	DownGadget.Y = y + Height - DownGadget.Height;
	ScrollGadget.X = x + Width - max(UpGadget.Width, DownGadget.Width);
	ScrollGadget.Y = y + UpGadget.Height;
	ScrollGadget.Height = Height - (UpGadget.Height + DownGadget.Height);
	ScrollGadget.Width = max(UpGadget.Width, DownGadget.Width);
}

inline LinkClass & ListClass::Add(LinkClass & list)
{
	if (IsScrollActive) {
		ScrollGadget.Add(list);
		DownGadget.Add(list);
		UpGadget.Add(list);
	}
	return(GadgetClass::Add(list));
}

inline LinkClass & ListClass::Add_Head(LinkClass & list)
{
	if (IsScrollActive) {
		ScrollGadget.Add_Head(list);
		DownGadget.Add_Head(list);
		UpGadget.Add_Head(list);
	}
	return(GadgetClass::Add_Head(list));
}

inline LinkClass & ListClass::Add_Tail(LinkClass & list)
{
	GadgetClass::Add_Tail(list);

	if (IsScrollActive) {
		UpGadget.Add_Tail(list);
		DownGadget.Add_Tail(list);
		ScrollGadget.Add_Tail(list);
	}

	return(Head_Of_List());
}

inline GadgetClass * ListClass::Remove(void)
{
	if (IsScrollActive) {
		ScrollGadget.Remove();
		DownGadget.Remove();
		UpGadget.Remove();
	}
	return(GadgetClass::Remove());
}

inline int ListClass::Add_Scroll_Bar(void)
{
	if (!IsScrollActive) {
		IsScrollActive = true;
		Flag_To_Redraw();
		Width -= ScrollGadget.Width;

		UpGadget.Make_Peer(*this);
		DownGadget.Make_Peer(*this);
		ScrollGadget.Make_Peer(*this);

		UpGadget.Add(*this);
		DownGadget.Add(*this);
		ScrollGadget.Add(*this);

		UpGadget.Flag_To_Redraw();
		DownGadget.Flag_To_Redraw();
		ScrollGadget.Flag_To_Redraw();

		ScrollGadget.Set_Maximum(List.Count());
		ScrollGadget.Set_Thumb_Size(LineCount);
		ScrollGadget.Set_Value(CurrentTopIndex);

		return(true);
	}
	return(false);
}

inline int ListClass::Remove_Scroll_Bar(void)
{
	if (IsScrollActive) {
		IsScrollActive = false;
		Width += ScrollGadget.Width;
		ScrollGadget.Remove();
		UpGadget.Remove();
		DownGadget.Remove();
		Flag_To_Redraw();
		return(true);
	}
	return(false);
}

#endif
