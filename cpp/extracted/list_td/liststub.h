// The closure `TIBERIANDAWN/LIST.CPP` needs from the object model -- the
// Tiberian Dawn copy.
//
// `TIBERIANDAWN/LIST.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. The unit is the TD `ListClass`: unlike its Red
// Alert twin it has no copy constructor, no `Set_Position`, no
// `Remove_Item(int)` (the text overload deletes by pointer), no
// `Set_Selected_Index(char const *)` and no `Flag_To_Redraw` override; its
// constructor calls `Fancy_Text_Print` live, `Draw_Me` draws
// `BOXSTYLE_GREEN_BOX`, `Set_View_Index` bounds against
// `List.Count() - LineCount` with no `max(0, ...)` clamp,
// `Set_Selected_Index(int)` keeps the old selection out of range,
// `Current_Item`/`Current_Index` are non-const and `Current_Item` indexes
// `List[SelectedIndex]` unguarded, and `Draw_Entry` branches on
// `TPF_6PT_GRAD` (green gradient colours `CC_GREEN`/`CC_GREEN_SHADOW`,
// else `BLUE`/`WHITE`).
//
// The bases are de-virtualised here, the way `chekliststub.h` de-virtualises
// `ListClass` for the check list and `gadgetstub.h` carries `LinkClass`:
//
//   * `LinkClass` (`LINK.CPP`): constructors, `Get_Next`/`Get_Prev`,
//     `Head_Of_List`/`Tail_Of_List`, `Add`, `Add_Head`, `Add_Tail`, `Remove`,
//     bodies verbatim.
//   * `GadgetClass` (`GADGET.CPP`): constructor, copy constructor, `Action`,
//     `Draw_Me`, `Flag_To_Redraw`, `Sticky_Process`, `Set_Position`,
//     `Get_Next`/`Get_Prev`, `Remove` (with `Clear_Focus`), the focus trio
//     and the `Get_Color_Scheme` static. The shipped destructor's
//     focus/stuck cleanup is not reproduced: no caller in this unit sets
//     focus or sticks a gadget.
//   * `ControlClass` (`CONTROL.CPP`): constructor, copy constructor,
//     `Action` (including the `Peer` notification; `Peer` is null on every
//     `ListClass` this unit builds), `Make_Peer`, `Get_ID`, `Draw_Me`.
//   * `ToggleClass` (`TOGGLE.CPP`): the `ShapeButtonClass` base.
//   * `ShapeButtonClass` (`SHAPEBTN.CPP`): the `(id, shape, x, y)`
//     constructor and `Set_Shape`; width/height come from
//     `Get_Build_Frame_Width`/`Get_Build_Frame_Height`, supplied by the
//     stub TU as recorders over settable inputs.
//   * `GaugeClass` (`GAUGE.CPP`): constructor (`Set_Maximum(255)`,
//     `Set_Value(0)`), `Set_Maximum`, `Set_Value`.
//   * `SliderClass` (`SLIDER.CPP`): constructor (the `belong_to_list=true`
//     path `LIST.CPP` takes), `Set_Maximum`, `Set_Thumb_Size`, `Set_Value`,
//     `Recalc_Thumb` (shipped `fixed` arithmetic spelled out), `Bump`,
//     `Step`.
//   * `DynamicVectorClass<char const *>` (`VECTOR.H`), narrowed to the
//     reached surface: `Add`, `Delete(int)`, `Delete(T const &)` (the TD
//     `Remove_Item` deletes by pointer), `Count`, `ID`, both `operator[]`.
//     Storage is bounded at 64 slots, zero-initialised so the unguarded
//     TD `Current_Item` reads a deterministic null on an empty list. The
//     shipped one-bit fields are plain `unsigned`.
//
// The display layer is not this unit's arithmetic. `Draw_Box`,
// `LogicPage`'s `Fill_Rect`, `Conditional_Hide_Mouse`/
// `Conditional_Show_Mouse`, `Conquer_Clip_Text_Print` and
// `Fancy_Text_Print` (`FUNCTION.H`), `Get_Mouse_Y`, the font globals
// `FontHeight`/`FontYSpacing` and `Get_Build_Frame_Width`/
// `Get_Build_Frame_Height` are declared here and defined in `liststub.cpp`
// as recorders. `Text_String` and the libc `stricmp` are supplied by the
// stub TU.
//
// The shipped values are pinned:
//   * `LEFTPRESS` = 0x0001, `LEFTHELD` = 0x0002, `LEFTRELEASE` = 0x0004,
//     `RIGHTPRESS` = 0x0010, `KEYBOARD` = 0x0100 (`GADGET.H`).
//   * `KN_NONE` = 0, `KN_UP` = `VK_UP` = 0x26, `KN_DOWN` = `VK_DOWN` = 0x28
//     and `KN_BUTTON` = `WWKEY_BTN_BIT` = 0x8000.
//   * `TPF_6PT_GRAD` = 0x0006, `TPF_MEDIUM_COLOR` = 0x1000,
//     `TPF_BRIGHT_COLOR` = 0x2000 and `TPF_USE_GRAD_PAL` = 0x4000
//     (`DEFINES.H` TextPrintType).
//   * `BOXSTYLE_GREEN_BOX` = 10 (`DEFINES.H` BoxStyleEnum, eleventh
//     enumerator).
//   * `TBLACK` = 0, `GREEN` = 3, `BLUE` = 11, `WHITE` = 15 (`WWSTD.H`
//     ColorType); `CC_GREEN` = `GREEN`, `CC_GREEN_SHADOW` = 140
//     (`DEFINES.H`).
//   * `TXT_NONE` = 0 (`CONQUER.H`).
//   * `MIN`/`MAX` are the `WWSTD.H` templates.
#ifndef LISTSTUB_H
#define LISTSTUB_H

#include <stdint.h>
#include <stddef.h>

typedef unsigned short TextPrintType;

enum {
	TPF_6PT_GRAD = 0x0006,
	TPF_MEDIUM_COLOR = 0x1000,
	TPF_BRIGHT_COLOR = 0x2000,
	TPF_USE_GRAD_PAL = 0x4000
};

#define TBLACK 0
#define TXT_NONE 0
#define GREEN 3
#define BLUE 11
#define WHITE 15
#define CC_GREEN GREEN
#define CC_GREEN_SHADOW 140

enum {
	LEFTPRESS = 0x0001,
	LEFTHELD = 0x0002,
	LEFTRELEASE = 0x0004,
	RIGHTPRESS = 0x0010,
	KEYBOARD = 0x0100
};

enum KeyNumType {
	KN_NONE = 0,
	KN_UP = 0x26,
	KN_DOWN = 0x28,
	KN_BUTTON = 0x8000
};

typedef enum BoxStyleEnum : unsigned char {
	BOXSTYLE_DOWN,
	BOXSTYLE_RAISED,
	BOXSTYLE_BLUE_UP,
	BOXSTYLE_DIS_DOWN,
	BOXSTYLE_DIS_RAISED,
	BOXSTYLE_RAISED_ARROW,
	BOXSTYLE_GREEN_DOWN,
	BOXSTYLE_GREEN_RAISED,
	BOXSTYLE_GREEN_DIS_DOWN,
	BOXSTYLE_GREEN_DIS_RAISED,
	BOXSTYLE_GREEN_BOX,
	BOXSTYLE_GREEN_BORDER,
	BOXSTYLE_COUNT
} BoxStyleEnum;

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

class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag,
	int width, int const * tabs);
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum style, int filled);
void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);
void Conditional_Show_Mouse(void);
int Get_Mouse_Y(void);
char const * Text_String(int string);
unsigned short Get_Build_Frame_Width(void const * dataptr);
unsigned short Get_Build_Frame_Height(void const * dataptr);

extern char FontHeight;
extern "C" int FontYSpacing;

int Bound(int original, int min, int max);

#ifdef MIN
#undef MIN
#endif
template<class T> inline T min(T value1, T value2)
{
	return (value1 < value2) ? value1 : value2;
}

template<class T> inline T max(T value1, T value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}

template<class T> inline T MIN(T a, T b)
{
	return (a < b) ? a : b;
}

template<class T> inline T MAX(T a, T b)
{
	if (a > b) {
		return(a);
	}
	return(b);
}

int stricmp(char const * first, char const * second);

/* The recorder the stub TU and the harness share (one definition per TU,
** identical tokens). */
struct CNC_List_Record {
	int PrintCalls;
	int PrintX;
	int PrintY;
	unsigned PrintForeShadow;
	int PrintForeIsScheme;
	unsigned PrintBack;
	unsigned short PrintFlag;
	int PrintWidth;
	int PrintTabsIsNull;
	char PrintText[128];
	int FillCalls;
	int FillX0;
	int FillY0;
	int FillX1;
	int FillY1;
	int FillColor;
	int DrawBoxCalls;
	int DrawBoxX;
	int DrawBoxY;
	int DrawBoxW;
	int DrawBoxH;
	int DrawBoxStyle;
	int DrawBoxFilled;
	int HideCalls;
	int HideX0;
	int HideY0;
	int HideX1;
	int HideY1;
	int ShowCalls;
	int FrameWidthCalls;
	int FrameHeightCalls;
	int TextStringCalls;
	int LastTextStringArg;
	int FancyCalls;
	int FancyTextArg;
	int FancyX;
	int FancyY;
	unsigned FancyFore;
	unsigned FancyBack;
	unsigned short FancyFlag;
};

extern "C" const CNC_List_Record *CNC_List_Record_Get(void);
extern "C" void CNC_List_Record_Reset(void);
extern "C" void CNC_List_Mouse_Y_Set(int y);
extern "C" void CNC_List_Font_Set(int height, int spacing);
extern "C" void CNC_List_Frame_Set(unsigned short width, unsigned short height);
extern "C" void CNC_List_Scheme_Set(unsigned char shadow);
extern "C" void CNC_List_LogicSeen_Set(int seen);

template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) { ActiveCount = 0; for (int i = 0; i < 64; i++) Items[i] = T(); }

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

		int Delete(T const & object)
		{
			return(Delete(ID(const_cast<T &>(object))));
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

class LinkClass {
	public:
		LinkClass(void);
		LinkClass(LinkClass const & link);

		LinkClass * Get_Next(void) const;
		LinkClass * Get_Prev(void) const;
		LinkClass const & Head_Of_List(void) const;
		LinkClass & Head_Of_List(void);
		LinkClass const & Tail_Of_List(void) const;
		LinkClass & Tail_Of_List(void);
		LinkClass & Add(LinkClass & list);
		LinkClass & Add_Head(LinkClass & list);
		LinkClass & Add_Tail(LinkClass & list);
		LinkClass * Remove(void);

		LinkClass * Next;
		LinkClass * Prev;
};

inline LinkClass::LinkClass(void) :
	Next(0), Prev(0)
{
}

inline LinkClass::LinkClass(LinkClass const & link) :
	Next(0), Prev(0)
{
	Add((LinkClass &)link);
}

inline LinkClass * LinkClass::Get_Next(void) const
{
	return(Next);
}

inline LinkClass * LinkClass::Get_Prev(void) const
{
	return(Prev);
}

inline LinkClass const & LinkClass::Head_Of_List(void) const
{
	LinkClass const * link = this;
	while (link->Prev) {
		link = link->Prev;
		if (link == this) break;
	}
	return(*link);
}

inline LinkClass & LinkClass::Head_Of_List(void)
{
	return (LinkClass &)(((LinkClass const *)this)->Head_Of_List());
}

inline LinkClass const & LinkClass::Tail_Of_List(void) const
{
	LinkClass const * link = this;
	while (link->Next) {
		link = link->Next;
		if (link == this) break;
	}
	return(*link);
}

inline LinkClass & LinkClass::Tail_Of_List(void)
{
	return (LinkClass &)(((LinkClass const *)this)->Tail_Of_List());
}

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

inline LinkClass & LinkClass::Add_Head(LinkClass & list)
{
	LinkClass * ptr;

	ptr = &list.Head_Of_List();

	ptr->Prev = this;
	Next = ptr;
	Prev = NULL;

	return(*this);
}

inline LinkClass & LinkClass::Add_Tail(LinkClass & list)
{
	LinkClass *ptr;

	ptr = &list.Tail_Of_List();
	ptr->Next = this;
	Prev = ptr;
	Next = NULL;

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

class ControlClass;

class GadgetClass : public LinkClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);
		GadgetClass(GadgetClass const & gadget);

		int Action(unsigned flags, KeyNumType &key);
		int Draw_Me(int forced=false);
		void Flag_To_Redraw(void);
		void Sticky_Process(unsigned flags);
		void Set_Position(int x, int y);
		GadgetClass * Get_Next(void) const;
		GadgetClass * Get_Prev(void) const;
		GadgetClass * Remove(void);
		void Set_Focus(void);
		void Clear_Focus(void);
		bool Has_Focus(void);
		void Peer_To_Peer(unsigned flags, KeyNumType & key, ControlClass & whom);

		static RemapControlType * Get_Color_Scheme(void)
			{ return (ColorScheme); }
		static void Set_Color_Scheme(RemapControlType *scheme)
			{ ColorScheme = scheme; }

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		static RemapControlType *ColorScheme;
		static GadgetClass *LastList;
		static GadgetClass *Focused;
		static GadgetClass *StuckOn;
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

inline int GadgetClass::Action(unsigned flags, KeyNumType &)
{
	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

inline void GadgetClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

inline void GadgetClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

inline void GadgetClass::Set_Position(int x, int y)
{
	X = x;
	Y = y;
}

inline GadgetClass * GadgetClass::Get_Next(void) const
{
	return(GadgetClass*)LinkClass::Get_Next();
}

inline GadgetClass * GadgetClass::Get_Prev(void) const
{
	return(GadgetClass*)LinkClass::Get_Prev();
}

inline GadgetClass * GadgetClass::Remove(void)
{
	Clear_Focus();
	return(GadgetClass *)LinkClass::Remove();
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

inline void GadgetClass::Peer_To_Peer(unsigned, KeyNumType &, ControlClass &)
{
}

class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags=LEFTPRESS|LEFTRELEASE, int sticky=false);
		ControlClass(ControlClass const & control);

		int Action(unsigned flags, KeyNumType &key);
		int Draw_Me(int forced=false);
		void Make_Peer(GadgetClass & gadget);
		unsigned Get_ID(void) const;

		unsigned ID;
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

inline int ControlClass::Action(unsigned flags, KeyNumType & key)
{
	if (flags) {
		if (ID) {
			key = (KeyNumType)(ID | KN_BUTTON);
		} else {
			key = KN_NONE;
		}
	}

	if (Peer) {
		Peer->Peer_To_Peer(flags, key, *this);
	}

	return(GadgetClass::Action(flags, key));
}

inline int ControlClass::Draw_Me(int forced)
{
	if (Peer) {
		Peer->Draw_Me();
	}
	return(GadgetClass::Draw_Me(forced));
}

inline void ControlClass::Make_Peer(GadgetClass & gadget)
{
	Peer = &gadget;
}

inline unsigned ControlClass::Get_ID(void) const
{
	return(ID);
}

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

class ShapeButtonClass : public ToggleClass {
	public:
		ShapeButtonClass(unsigned id, void const * shape, int x, int y);
		void Set_Shape(void const * data);

		void const * ShapeData;
		unsigned ReflectButtonState;
};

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

class GaugeClass : public ControlClass {
	public:
		GaugeClass(unsigned id, int x, int y, int w, int h);
		int Set_Maximum(int value);
		int Set_Value(int value);
		int Get_Value(void) const { return(CurValue); }

		unsigned HasThumb;
		unsigned IsHorizontal;
		unsigned IsColorized;
		int ClickDiff;
		int MaxValue;
		int CurValue;
};

inline GaugeClass::GaugeClass(unsigned id, int x, int y, int w, int h)
	: ControlClass(id, x, y, w, h, LEFTHELD|LEFTPRESS|LEFTRELEASE, true)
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

class SliderClass : public GaugeClass {
	public:
		SliderClass(unsigned id, int x, int y, int w, int h, int belong_to_list=false);
		int Set_Maximum(int value);
		void Set_Thumb_Size(int value);
		int Set_Value(int value);
		int Bump(int up);
		int Step(int up);
		int Thumb_Pixels(void) { return (ThumbSize); }

		void Recalc_Thumb(void);

		unsigned BelongToList;
		int Thumb;
		int ThumbSize;
		int ThumbStart;
};

/* The shipped `fixed` arithmetic (`FIXED.H:83,106,111`; `FIXED.CPP`'s
** `(n, d)` constructor), spelled out for `Recalc_Thumb`. */
inline int CNC_Fixed_Ratio(int length, int numerator, int denominator)
{
	unsigned int raw;
	unsigned int product;
	if (denominator == 0) {
		raw = 0U;
	} else {
		raw = (unsigned int)(((unsigned long long)(unsigned int)numerator * 65536ULL) / (unsigned int)denominator);
	}
	product = (unsigned int)(((unsigned long long)(unsigned int)length * raw) / 65536ULL);
	return((int)(((unsigned long long)product + 32768ULL) / 65536ULL));
}

inline SliderClass::SliderClass(unsigned id, int x, int y, int w, int h, int belong_to_list)
	: GaugeClass(id, x, y, w, h)
{
	BelongToList = belong_to_list ? true : false;

	Set_Thumb_Size(1);
	Recalc_Thumb();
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

inline void SliderClass::Recalc_Thumb(void)
{
	int length = IsHorizontal ? Width : Height;
	int size   = CNC_Fixed_Ratio(length, Thumb, MaxValue);
	ThumbSize  = max(size, 4);
	int start  = CNC_Fixed_Ratio(length, CurValue, MaxValue);
	ThumbStart = min(start, length-ThumbSize);
}

inline int SliderClass::Bump(int up)
{
	if (up) {
		return(Set_Value(CurValue - Thumb));
	}
	return(Set_Value(CurValue + Thumb));
}

inline int SliderClass::Step(int up)
{
	if (up) {
		return(Set_Value(CurValue - 1));
	}
	return(Set_Value(CurValue + 1));
}

#endif
