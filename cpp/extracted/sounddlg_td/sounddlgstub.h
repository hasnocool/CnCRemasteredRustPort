// The closure `sounddlg.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/SOUNDDLG.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model, plus its own `sounddlg.h`. Measured: the unit is 205
// own live lines; its definitions are `SoundControlsClass::Init`,
// `SoundControlsClass::Process` and `MusicListClass::Draw_Entry`, and the class
// `MusicListClass : ListClass` is declared in the unit itself.
//
// The stub supplies exactly the closure those live lines reach, de-virtualised:
//
//   * `GadgetClass`/`LinkClass`: the shipped constructor (`GADGET.CPP:101-117`)
//     and `Add_Tail` (`LINK.CPP:338-355`), `Draw_All`/`Draw_Me` (`GADGET.CPP`)
//     and the scripted `Input` the dialog's switch observes.
//   * `ControlClass`, `ToggleClass`, `TextButtonClass`, `ShapeButtonClass`,
//     `GaugeClass` and `SliderClass`: their shipped constructors and the state
//     arithmetic the dialog itself uses (`Turn_On/Off`, `Set_Text`,
//     `Set_Maximum`, `Set_Thumb_Size`, `Set_Value`, `Get_Value`). The shape
//     frame dimensions are closure inputs (`Get_Build_Frame_Width/Height`).
//   * `ListClass`: the constructor's reached field initialisation
//     (`LIST.CPP:79-112`) and the item operations the dialog performs
//     (`Add_Item`, `Count`, `Current_Item`, `Get_Item`, `Remove_Item`,
//     `Set_Selected_Index`, `Set_Tabs`). The shipped `DynamicVectorClass`
//     container is narrowed to `Add`/`Delete`/`Count`/`operator[]`; the scroll
//     bar peers are not constructed because the dialog's own code never reads
//     them (the list is short enough that `IsScrollActive` stays false).
//   * `ThemeClass`, `OptionsClass`, `MixFileClass` and `SeenBuff`/`AllSurfaces`:
//     closure state. The theme catalogue and the shape/display data are not
//     this unit's arithmetic; the methods are deterministic shims, recorded so
//     the differential harness can compare both sides, exactly as the fixed
//     font metrics are.
//   * The window layer (`Dialog_Box`, `Draw_Caption`, `Hide_Mouse`,
//     `Show_Mouse`, `Set_Logic_Page`, `Call_Back`, `Main_Loop`), the two text
//     printers and `Text_String` are declared, not supplied by the game: the
//     two TUs record the call instead of painting.
//
// Shipped values pinned here, from the Tiberian Dawn headers (they differ from
// Red Alert):
//
//   * `GadgetClass::FlagEnum`: `LEFTPRESS` 0x0001, `LEFTRELEASE` 0x0004,
//     `RIGHTPRESS` 0x0010, `KEYBOARD` 0x0100 (`GADGET.H:99-108`).
//   * `TextPrintType` is `unsigned short` (`DEFINES.H:1894`);
//     `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010, `TPF_RIGHT` 0x0200,
//     `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR` 0x2000 and
//     `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1901-1914`).
//   * `TBLACK` 0, `GREEN` 3, `BLUE` 11, `WHITE` 15 (`WIN32LIB/WWSTD.H:202-219`);
//     `CC_GREEN` is `GREEN` and `CC_GREEN_SHADOW` 140
//     (`DEFINES.H:2810-2813`).
//   * `TXT_NONE` 0, `TXT_SOUND_CONTROLS` 60, `TXT_OPTIONS_MENU` 182,
//     `TXT_SHUFFLE` 185, `TXT_REPEAT` 186, `TXT_MUSIC_VOLUME` 187,
//     `TXT_SOUND_VOLUME` 188, `TXT_ON` 189, `TXT_OFF` 190 (`CONQUER.H`).
//   * `KN_ESC` 0x101B, `KN_SPACE` 32 and `KN_BUTTON` 0x8000
//     (`WIN32LIB/KEYBOARD.H:394,486,655`).
//
// The 205 own live lines are the arithmetic; everything else here is closure.
#ifndef SOUNDDLGSTUB_H
#define SOUNDDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define TRUE 1
#define FALSE 0

/* `DEFINES.H:1894`'s `TextPrintType`. */
typedef unsigned short TextPrintType;

#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_RIGHT        0x0200
#define TPF_MEDIUM_COLOR 0x1000
#define TPF_BRIGHT_COLOR 0x2000
#define TPF_USE_GRAD_PAL 0x4000

/* `WIN32LIB/WWSTD.H:202-219` and `DEFINES.H:2810-2813`. */
#define TBLACK          0
#define CC_GREEN        3
#define CC_GREEN_SHADOW 140
#define BLUE            11
#define WHITE           15

/* `CONQUER.H`. */
#define TXT_NONE             0
#define TXT_SOUND_CONTROLS   60
#define TXT_OPTIONS_MENU     182
#define TXT_SHUFFLE          185
#define TXT_REPEAT           186
#define TXT_MUSIC_VOLUME     187
#define TXT_SOUND_VOLUME     188
#define TXT_ON               189
#define TXT_OFF              190

/* `WIN32LIB/KEYBOARD.H`; `KeyNumType` is `int` (`COMPAT.H:41`). */
typedef int KeyNumType;
#define KN_ESC    0x101B
#define KN_SPACE  32
#define KN_BUTTON 0x8000

/* `DEFINES.H:2503-2510`'s game type. */
typedef int GameType;
#define GAME_NORMAL 0
extern GameType GameToPlay;

/* `GADGET.H:99-108`'s `FlagEnum`, nested in the class as shipped. */

/* `DEFINES.H:349-393`'s `ThemeType`, one byte (`enum : char`). The catalogue
** itself is closure state; only the sentinel, the first index and the count
** are reached. */
typedef signed char ThemeType;
enum {
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_FIRST = 0,
	THEME_COUNT = 37
};

/* `WWSTD.H:81-83`'s extrema. */
#ifdef MIN
#undef MIN
#endif
template<class T> T MIN(T a, T b)
{
	return (b < a) ? b : a;
}
#ifdef MAX
#undef MAX
#endif
template<class T> T MAX(T a, T b)
{
	return (a < b) ? b : a;
}

/* `JSHELL.H:188`'s clamped ordering, body verbatim. */
inline int Bound(int original, int minval, int maxval)
{
	if (minval >= maxval) {
		int temp = minval;
		minval = maxval;
		maxval = temp;
	}
	if (original < minval) {
		return (minval);
	}
	if (original > maxval) {
		return (maxval);
	}
	return (original);
}

/* `COORDA.ASM:71-118`, statement for statement. */
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) {
		return (0xFFFFu);
	}
	return ((cardinal << 8) / base);
}

inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* `WIN32LIB/MEMFLAG.H:95`, with the shipped 32-bit `long` pinned. */
inline void *Add_Long_To_Pointer(void const *ptr, int32_t size)
{
	return (void *)((char const *)ptr + size);
}

void CNC_Record_FillRect(int x1, int y1, int x2, int y2, int color);

/* `WIN32LIB/GBUFFER.H:520-545`'s viewport. */
struct GraphicViewPortClass {
	int Width;
	int Height;
	int Get_Width(void) { return Width; }
	int Get_Height(void) { return Height; }
	void Fill_Rect(int x1, int y1, int x2, int y2, int color)
	{
		CNC_Record_FillRect(x1, y1, x2, y2, color);
	}
};

/* `WIN32LIB/MISC.H:105-127`. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern GraphicViewPortClass SeenBuff;
extern SurfaceMonitorClass AllSurfaces;
extern GraphicViewPortClass *LogicPage;

/* The window, display and callback layer, recorded by the two TUs. */
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Hide_Mouse(void);
void Show_Mouse(void);
GraphicViewPortClass *Set_Logic_Page(GraphicViewPortClass & page);
void Call_Back(void);
bool Main_Loop(void);

/* `FUNCTION.H:448-449`: the two text printers. The unit uses the int-text
** overload; `Draw_Entry` uses the clipped string printer. */
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width,
	int const * tabs);

/* `FUNCTION.H`'s text lookup and the fixed font metrics. */
char const * Text_String(int text);
int String_Pixel_Width(char const * text);
int Char_Pixel_Width(char c);
extern int FontHeight;
extern int FontYSpacing;

/* `FUNCTION.H:385` and `MIXFILE.H:55`'s asset lookup. */
void const * Hires_Retrieve(char * name);
class MixFileClass {
	public:
		static void const * Retrieve(char const * filename);
};

/* Shape frame measurements (`SHAPE.H`'s build-frame accessors); closure
** inputs, fixed at 20x20 for both sides. */
int Get_Build_Frame_Width(void const * shape);
int Get_Build_Frame_Height(void const * shape);

/* The differential recorders (`sounddlgstub.cpp` for C++, the crate for
** Rust). */
void CNC_Record_Fancy(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, unsigned flag);
void CNC_Record_Clip(int x, int y, int width, unsigned fore, unsigned back,
	unsigned flag, char const * text);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int text, int x, int y, int w);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_MainLoop(void);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_Input(int key);
void CNC_Record_Options(int op, int value);
void CNC_Record_Theme(int op, int value);
void CNC_Record_Item(int index, char const * text);
void CNC_Record_SetTabs(int count, int const * tabs);
void CNC_Record_SetSelected(int index);
void CNC_Record_Freed(int count);
KeyNumType CNC_Next_Input(void);

/* `LINK.CPP`'s list fields and `GADGET.CPP`'s constructor, flattened. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTHELD    = 0x0002,
			LEFTRELEASE = 0x0004,
			LEFTRIGHT   = 0x0008,
			RIGHTPRESS  = 0x0010,
			RIGHTHELD   = 0x0020,
			RIGHTRELEASE= 0x0040,
			RIGHTUP     = 0x0080,
			KEYBOARD    = 0x0100
		} FlagEnum;

		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);

		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Get_Next(void) const { return Next; }

		void Draw_All(bool forced=true);
		KeyNumType Input(void);
		int Draw_Me(int forced=false);
		void Flag_To_Redraw(void) { IsToRepaint = true; }

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		GadgetClass * Next;
		GadgetClass * Prev;

		unsigned CNC_Kind;
		unsigned CNC_ID;
};

/* `GADGET.CPP:101-117`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky)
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

	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

/* `LINK.CPP:338-355`, with the recorder taking the snapshot a pointer compare
** would otherwise have to supply. */
inline GadgetClass & GadgetClass::Add_Tail(GadgetClass & object)
{
	CNC_Record_AddTail((int)CNC_Kind, (int)CNC_ID, X, Y, Width, Height,
		(int)object.CNC_Kind, (int)object.CNC_ID, object.X, object.Y,
		object.Width, object.Height);

	GadgetClass * ptr = &object;

	while (ptr->Next) {
		ptr = ptr->Next;
	}

	ptr->Next = this;
	Prev = ptr;
	Next = NULL;

	GadgetClass * link = this;

	while (link->Prev) {
		link = link->Prev;
	}

	return(*link);
}

/* `GADGET.CPP`'s `Draw_All`, body verbatim over the flattened `Get_Next`. */
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Record_DrawAll(forced);

	GadgetClass * gadget = this;

	while (gadget != NULL) {
		int redrew = gadget->Draw_Me(forced);
		CNC_Record_DrawVisit((int)gadget->CNC_Kind, (int)gadget->CNC_ID,
			gadget->X, gadget->Y, gadget->Width, gadget->Height, redrew,
			(int)gadget->IsToRepaint);
		gadget = gadget->Get_Next();
	}
}

/* `GADGET.CPP:383-391`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* The shipped `Input` is the game's dispatcher; the scripted source stands in
** so the dialog's own switch is observable. */
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return(key);
}

class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		unsigned ID;

	protected:
		GadgetClass * Peer;
};

/* `CONTROL.CPP:70-74`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
	CNC_Kind = 1;
	CNC_ID = id;
}

class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		void Turn_On(void);
		void Turn_Off(void);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

/* `TOGGLE.CPP:62-67`. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
	CNC_Kind = 2;
}

/* `TOGGLE.CPP:86-90`. */
inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	IsToRepaint = true;
}

/* `TOGGLE.CPP:108-112`. */
inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	IsToRepaint = true;
}

class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		void Set_Text(int text, bool resize=false);
		void Set_Text(char const * text, bool resize=false);

	protected:
		unsigned IsBlackBorder;
		char const * String;
		TextPrintType PrintFlags;
};

/* `TEXTBTN.CPP:140-166`. */
inline TextButtonClass::TextButtonClass(unsigned id, int text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	IsBlackBorder(blackborder),
	String(0)
{
	PrintFlags = style;
	Set_Text(text);

	if (w == -1 || h == -1) {
		if (w == -1) {
			Width = String_Pixel_Width(String)+8;
		}
		if (h == -1) {
			Height = FontHeight + FontYSpacing + 2;
		}
	}

	CNC_Kind = 3;
}

/* `TEXTBTN.CPP:223-233`, without the renderer. */
inline void TextButtonClass::Set_Text(char const * text, bool resize)
{
	String = text;
	IsToRepaint = true;
	if (resize && String) {
		Width = String_Pixel_Width(String)+8;
		Height = FontHeight + FontYSpacing + 2;
	}
}

/* `TEXTBTN.CPP:254-259`. */
inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != -1) {
		Set_Text(Text_String(text), resize);
	}
}

class ShapeButtonClass : public ToggleClass {
	public:
		ShapeButtonClass(unsigned id, void const * shapes, int x, int y);

		void Set_Shape(void const * data);

		unsigned ReflectButtonState;

	protected:
		void const * ShapeData;
};

/* `SHAPEBTN.CPP:89-98`. */
inline ShapeButtonClass::ShapeButtonClass(unsigned id, void const * shapes,
	int x, int y) :
	ToggleClass(id, x, y, 0, 0),
	ReflectButtonState(false)
{
	Width = 0;
	Height = 0;
	Set_Shape(shapes);
	CNC_Kind = 4;
}

/* `SHAPEBTN.CPP:101-112`. */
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

		unsigned IsColorized;

	protected:
		unsigned HasThumb;
		unsigned IsHorizontal;
		int MaxValue;
		int CurValue;
		int ClickDiff;
};

/* `GAUGE.CPP:59-75`, body verbatim. */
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

/* `GAUGE.CPP:90-101`, body verbatim. */
inline int GaugeClass::Set_Maximum(int value)
{
	if (value != MaxValue) {
		MaxValue = value;
		IsToRepaint = true;
		return(true);
	}
	return(false);
}

/* `GAUGE.CPP:124-137`, body verbatim. */
inline int GaugeClass::Set_Value(int value)
{
	value = Bound(value, 0, MaxValue);
	if (value != CurValue) {
		CurValue = value;
		IsToRepaint = true;
		return(true);
	}
	return(false);
}

class SliderClass : public GaugeClass {
	public:
		SliderClass(unsigned id, int x, int y, int w, int h,
			int belong_to_list=false);

		int Set_Maximum(int value);
		void Set_Thumb_Size(int value);
		int Set_Value(int value);
		void Recalc_Thumb(void);

		int Thumb;
		int ThumbSize;
		int ThumbStart;
		unsigned BelongToList;
};

/* `SLIDER.CPP:62-92`; the two `ShapeButtonClass` peers are not constructed
** (the unit never reads them and `Input` is replaced by the scripted source). */
inline SliderClass::SliderClass(unsigned id, int x, int y, int w, int h,
	int belong_to_list) :
	GaugeClass(id, x, y, w, h)
{
	BelongToList = belong_to_list ? true : false;
	Thumb = 0;
	ThumbSize = 0;
	ThumbStart = 0;
	Set_Thumb_Size(1);
	Recalc_Thumb();

	IsColorized = 0;
	CNC_Kind = 5;
}

/* `SLIDER.CPP:119-126`, body verbatim. */
inline int SliderClass::Set_Maximum(int value)
{
	if (GaugeClass::Set_Maximum(value)) {
		Recalc_Thumb();
		return(true);
	}
	return(false);
}

/* `SLIDER.CPP:142-149`, body verbatim. */
inline void SliderClass::Set_Thumb_Size(int value)
{
	Thumb = MIN(value, MaxValue);
	Thumb = MAX(Thumb, 1);
	IsToRepaint = true;
	Recalc_Thumb();
}

/* `SLIDER.CPP:163-173`, body verbatim. */
inline int SliderClass::Set_Value(int value)
{
	value = MIN(value, MaxValue-Thumb);

	if (GaugeClass::Set_Value(value)) {
		Recalc_Thumb();
		return(true);
	}
	return(false);
}

/* `SLIDER.CPP:187-194`, body verbatim. */
inline void SliderClass::Recalc_Thumb(void)
{
	int length = IsHorizontal ? Width : Height;
	int size = Fixed_To_Cardinal(length, Cardinal_To_Fixed(MaxValue, Thumb));
	ThumbSize = MAX(size, 4);
	int start = Fixed_To_Cardinal(length, Cardinal_To_Fixed(MaxValue, CurValue));
	ThumbStart = MIN(start, length-ThumbSize);
}

/* `LIST.H:112`'s `DynamicVectorClass<char const *>`, narrowed to the reached
** surface. The shipped EMS manager is display state this unit never observes. */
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

		int Delete(char const * ptr)
		{
			int index = 0;
			while (index < ActiveCount && Items[index] != ptr) {
				index++;
			}
			if (index < ActiveCount) {
				while (index+1 < ActiveCount) {
					Items[index] = Items[index+1];
					index++;
				}
				ActiveCount--;
			}
			return(ActiveCount);
		}

		int Count(void) const { return(ActiveCount); }

		char const * operator[](int index) const { return(Items[index]); }
		char const * & operator[](int index) { return(Items[index]); }

		char const * Items[64];
		int ActiveCount;
};

class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const * up, void const * down);

		int Add_Item(char const * text);
		int Count(void) { return List.Count(); }
		char const * Current_Item(void);
		char const * Get_Item(int index) const;
		void Remove_Item(char const * text);
		void Set_Selected_Index(int index);
		void Set_Tabs(int const * tabs);

		TextPrintType TextFlags;
		int const * Tabs;
		DynamicVectorClass List;
		int LineHeight;
		int LineCount;
		unsigned IsScrollActive;
		int SelectedIndex;
		int CurrentTopIndex;
};

/* `LIST.CPP:79-112`, without the unreached scroll bar construction and the
** `Fancy_Text_Print` that only establishes the line height. */
inline ListClass::ListClass(int id, int x, int y, int w, int h,
	TextPrintType flags, void const * up, void const * down) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE|KEYBOARD, false)
{
	(void)up;
	(void)down;
	TextFlags = flags;
	IsScrollActive = false;
	Tabs = 0;
	SelectedIndex = 0;
	CurrentTopIndex = 0;
	LineHeight = FontHeight + FontYSpacing - 1;
	LineCount = (h-1) / LineHeight;
}

/* `LIST.CPP:139-162`, without the scroll bar (never active here). */
inline int ListClass::Add_Item(char const * text)
{
	if (text) {
		List.Add(text);
		IsToRepaint = true;
		CNC_Record_Item(List.Count()-1, text);
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:440-443`. */
inline char const * ListClass::Current_Item(void)
{
	return(List[SelectedIndex]);
}

/* `LIST.CPP:417-425`. */
inline char const * ListClass::Get_Item(int index) const
{
	if (List.Count() == 0) return (NULL);
	index = MIN(index, List.Count()-1);
	return(List[index]);
}

/* `LIST.CPP:198-...`, narrowed to the removal and the selected index. */
inline void ListClass::Remove_Item(char const * text)
{
	if (text) {
		List.Delete(text);
		CNC_Record_Freed(List.Count());
	}
}

/* `LIST.CPP:858-871`, without the view scroll (never observed here). */
inline void ListClass::Set_Selected_Index(int index)
{
	if (index < List.Count()) {
		SelectedIndex = index;
		IsToRepaint = true;
		CNC_Record_SetSelected(index);
	}
}

/* `LIST.CPP:654-657`. */
inline void ListClass::Set_Tabs(int const * tabs)
{
	Tabs = tabs;
	CNC_Record_SetTabs(3, tabs);
}

/* `OPTIONS.H:38-83`, narrowed to the settings this unit reads or writes. */
class OptionsClass {
	public:
		void Set_Shuffle(int on);
		void Set_Repeat(int on);
		void Set_Score_Volume(int volume);
		void Set_Sound_Volume(int volume, int feedback);
		void Save_Settings(void);

		unsigned int GameSpeed;
		int ScrollRate;
		unsigned char Brightness;
		unsigned char Volume;
		unsigned char ScoreVolume;
		unsigned char Contrast;
		unsigned char Color;
		unsigned char Tint;
		unsigned AutoScroll;
		unsigned IsScoreRepeat;
		unsigned IsScoreShuffle;
		unsigned IsDeathAnnounce;
		unsigned IsFreeScroll;
};

/* `OPTIONS.CPP:158-208`, with the palette/sound side effects recorded. */
inline void OptionsClass::Set_Shuffle(int on)
{
	IsScoreShuffle = on;
	CNC_Record_Options(1, on);
}

inline void OptionsClass::Set_Repeat(int on)
{
	IsScoreRepeat = on;
	CNC_Record_Options(2, on);
}

inline void OptionsClass::Set_Score_Volume(int volume)
{
	volume = Bound(volume, 0, 255);
	ScoreVolume = (unsigned char)volume;
	CNC_Record_Options(3, volume);
}

inline void OptionsClass::Set_Sound_Volume(int volume, int feedback)
{
	volume = Bound(volume, 0, 255);
	Volume = (unsigned char)volume;
	if (feedback) {
		CNC_Record_Options(4, 1);
	}
}

/* `OPTIONS.CPP:678-702`'s observable effect: the settings are saved. */
inline void OptionsClass::Save_Settings(void)
{
	CNC_Record_Options(5, 0);
}

extern OptionsClass Options;

/* `THEME.H:40-82`, narrowed to the members this unit calls. The catalogue is
** closure state: the deterministic shims below are recorded, not guessed. */
class ThemeClass {
	public:
		ThemeType Score;
		ThemeType Pending;

		int Max_Themes(void) { return(THEME_COUNT); }
		bool Is_Allowed(ThemeType index) const
		{
			return ((((unsigned char)index) % 5) != 2);
		}
		int Track_Length(ThemeType index)
		{
			return (45 + (int)((unsigned char)index) * 7);
		}
		char const * Full_Name(ThemeType index) const
		{
			(void)index;
			return("Theme");
		}
		ThemeType What_Is_Playing(void) { return(Score); }
		void Queue_Song(ThemeType index)
		{
			Pending = index;
			CNC_Record_Theme(1, (int)index);
		}
		void Stop(void)
		{
			Score = THEME_NONE;
			Pending = THEME_NONE;
			CNC_Record_Theme(2, 0);
		}
};

extern ThemeClass Theme;

/* The record accessors the differential harness links against (C++ side). */
struct CNC_SoundDlg_AddTail;
struct CNC_SoundDlg_Visit;
struct CNC_SoundDlg_Print;
struct CNC_SoundDlg_Option;
struct CNC_SoundDlg_ThemeCall;
struct CNC_SoundDlg_Item;
struct CNC_SoundDlg_Clip;
struct CNC_SoundDlg_Fill;
struct CNC_SoundDlg_Record;

#endif
