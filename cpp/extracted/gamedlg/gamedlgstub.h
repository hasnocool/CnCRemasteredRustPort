// The closure `gamedlg.cpp` needs from the object model.
//
// `TIBERIANDAWN/GAMEDLG.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 238 own live lines and its
// only definition is `GameControlsClass::Process` (`GAMEDLG.CPP:58-419`); the
// class itself is plain (`GAMEDLG.H:35-40`: no base, no fields, one member).
//
// The dialog builds five gadgets and dispatches their keys, so the closure is
// the gadget list plus the option/event globals around it. Everything here is
// de-virtualised and transcribed from the shipped bodies:
//
//   * `GadgetClass` holds the flattened `LinkClass` fields (`Next`/`Prev`,
//     `Get_Next`, `Add_Tail` from `LINK.CPP:338-355`), the shipped
//     constructor (`GADGET.CPP:101-117`), the `Draw_All` list walk and the
//     `Draw_Me` redraw gate (`GADGET.CPP:383-391`). `Input` is replaced by a
//     scripted key source, so the dialog's own switch is what the harness
//     observes.
//   * `ControlClass` (`CONTROL.CPP:70-74`) and `ToggleClass`
//     (`TOGGLE.CPP:62-67`) carry the shipped constructors; `Turn_On`/
//     `Turn_Off` are `TOGGLE.CPP:86-113`.
//   * `TextButtonClass`'s constructor is `TEXTBTN.CPP:140-166`, including the
//     `-1` width/height measurement and the shipped `Fancy_Text_Print`
//     pre-call. `Set_Text` is `TEXTBTN.CPP:223-259`.
//   * `GaugeClass` and `SliderClass` carry the shipped state arithmetic:
//     the constructors (`GAUGE.CPP:59-75`, `SLIDER.CPP:62-92`), `Set_Maximum`,
//     `Set_Thumb_Size`, `Set_Value`, `Recalc_Thumb`, `Bump` and `Step`
//     (`GAUGE.CPP:90-137`, `SLIDER.CPP:119-302`). The slider's two
//     `ShapeButtonClass` peers are NOT constructed: `Process` never reads
//     them, and they are only driven from the shipped `GadgetClass::Input`
//     and draw path, which this closure replaces with the scripted source and
//     the flag gate. That omission cannot change the slider's own numbers.
//   * `OptionsClass` is narrowed to the two settings the dialog reads and
//     writes plus `Save_Settings`; `EventClass`/`OutList` are narrowed to the
//     `GAMESPEED` event the dialog queues; `VisualControlsClass`,
//     `SoundControlsClass` and `CCMessageBox` are recorded launches.
//
// The window layer (`Dialog_Box`, `Draw_Caption`, `Hide_Mouse`, `Show_Mouse`),
// the display surface (`SeenBuff`), the surface monitor
// (`AllSurfaces.SurfacesRestored`), the game callback (`Call_Back`,
// `Main_Loop`), the text printer (`Fancy_Text_Print`), the text lookup and
// the fixed font metric are declared here and recorded by `gamedlgstub.cpp`
// (C++) and `rust/cnc_gamedlg_td` (Rust).
//
// Shipped values pinned here, from the Tiberian Dawn headers: the option
// limits `MAX_SPEED_SETTING`/`MAX_SCROLL_SETTING` are 7 (`OPTIONS.H:41-42`);
// `TXT_GAME_CONTROLS` 59, `TXT_SOUND_CONTROLS` 60, `TXT_VISUAL_CONTROLS` 62,
// `TXT_SPEED` 77, `TXT_SCROLLRATE` 78, `TXT_OPTIONS_MENU` 182,
// `TXT_FASTER` 229, `TXT_SLOWER` 230, `TXT_NO_SOUND_CARD` 690
// (`CONQUER.H:75-78,93-94,198,245-246,706`); `TPF_6PT_GRAD` 0x0006,
// `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100, `TPF_RIGHT` 0x0200,
// `TPF_BRIGHT_COLOR` 0x2000, `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1901-1914`);
// `CC_GREEN` = `GREEN` = 3 and `TBLACK` = 0 (`WWSTD.H:202-219`);
// `KN_ESC` 0x101B, `KN_RETURN` 0x100D, `KN_UP` 0x1026, `KN_DOWN` 0x1028,
// `KN_LEFT` 0x1025, `KN_RIGHT` 0x1027 and `KN_BUTTON` 0x8000
// (`WIN32LIB/KEYBOARD.H:42,131-158,486-504,530,655`); `LEFTPRESS` 1,
// `LEFTHELD` 2, `LEFTRELEASE` 4, `RIGHTPRESS` 0x10 (`GADGET.H:100-104`);
// `GAME_NORMAL` 0 (`DEFINES.H:2503-2510`); `EventClass::GAMESPEED` is the
// tenth enumerator, 9 (`EVENT.H:52-70`).
#ifndef GAMEDLGSTUB_H
#define GAMEDLGSTUB_H

#include <stddef.h>
#include <stdint.h>

#define RESFACTOR 1  /* DEFINES.H:222-226: WIN32 is off */
#define TRUE 1
#define FALSE 0

/* `COMPAT.H:41`. */
typedef int KeyNumType;

/* `WIN32LIB/KEYBOARD.H:42,131-158,486-504,530,655`. */
#define KN_NONE   0

/* The sentinel the scripted source consumes to simulate a DirectDraw surface
** restore between two input passes; it is never returned to `Process`. */
#define CNC_RESTORE_SURFACES_KEY 0x5EED

#define KN_ESC    0x101B
#define KN_RETURN 0x100D
#define KN_UP     0x1026
#define KN_DOWN   0x1028
#define KN_LEFT   0x1025
#define KN_RIGHT  0x1027
#define KN_BUTTON 0x8000

/* `GADGET.H:100-104`. */
#define LEFTPRESS   0x0001
#define LEFTHELD    0x0002
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `DEFINES.H:1901-1914`. */
typedef unsigned short TextPrintType;
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_CENTER       0x0100
#define TPF_RIGHT        0x0200
#define TPF_BRIGHT_COLOR 0x2000
#define TPF_USE_GRAD_PAL 0x4000
/* `DEFINES.H:2893,2895`. */
#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)
#define TPF_TEXT   (TPF_6PT_GRAD|TPF_NOSHADOW)

/* `CONQUER.H`. */
#define TXT_NONE            0
#define TXT_GAME_CONTROLS   59
#define TXT_SOUND_CONTROLS  60
#define TXT_VISUAL_CONTROLS 62
#define TXT_SPEED           77
#define TXT_SCROLLRATE      78
#define TXT_OPTIONS_MENU    182
#define TXT_FASTER          229
#define TXT_SLOWER          230
#define TXT_NO_SOUND_CARD   690

/* `WWSTD.H:202-219`. */
#define TBLACK  0
#define CC_GREEN 3

/* `DEFINES.H:3498-3501`'s remap scheme, narrowed to the field the dialog
** reaches (`GADGET.CPP:83-84`: `_GreyScheme = {15}`, so `Color` is 0). */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
} RemapControlType;

/* `DEFINES.H:2503-2510`. */
typedef int GameType;
#define GAME_NORMAL 0
extern GameType GameToPlay;

/* `SESSION.H:117-127`'s `GameEnum`, narrowed to the two values the dialog
** compares (`GAME_NORMAL` is the existing macro, 0; `GAME_SKIRMISH` is 5). */
#define GAME_SKIRMISH 5

/* `SESSION.H:459,519` and `EXTERNS.H:343`: the session's game type. */
class SessionClass {
	public:
		int Type;
};
extern SessionClass Session;

/* `EXTERNS.H:125`'s `MouseClass Map`, narrowed to the two DisplayClass
** members the Red Alert dialog reaches. */
class MouseClass {
	public:
		MouseClass(void);
		void Flag_To_Redraw(bool complete=false);
		void Render(void);
};
extern MouseClass Map;

/* `MSGBOX.H:40-48`, narrowed to the string form the no-sound path calls. */
class WWMessageBox {
	public:
		WWMessageBox(int caption=0) { Caption = caption; }
		void Process(char const * msg);
		int Caption;
};

/* The shipped two-argument extrema. */
#define MIN(a,b) (((a) < (b)) ? (a) : (b))
#define MAX(a,b) (((a) > (b)) ? (a) : (b))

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

/* `COORDA.ASM:71-91`, statement for statement. */
inline unsigned Cardinal_To_Fixed(unsigned base, unsigned cardinal)
{
	if (base == 0) {
		return (0xFFFFu);
	}
	return ((cardinal << 8) / base);
}

/* `COORDA.ASM:94-118`, statement for statement. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* `WIN32LIB/GBUFFER.H:520-545`'s viewport accessors. */
struct GraphicViewPortClass {
	int Width;
	int Height;
	int Get_Width(void) { return Width; }
	int Get_Height(void) { return Height; }
};

/* `WIN32LIB/MISC.H:105-127`. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern GraphicViewPortClass SeenBuff;
extern SurfaceMonitorClass AllSurfaces;

/* Forward declarations: the inline shipped bodies below call these, and the
** definitions are the second TU's recorders. */
void CNC_Record_Save_Settings(int gamespeed);
void CNC_Record_Event(int type, int value);
void CNC_Record_Visual(void);
void CNC_Record_Sound(void);
void CNC_Record_MessageBox(char const * msg);

/* `OPTIONS.H:38-83`, narrowed to the two settings the dialog touches. */
class OptionsClass {
	public:
		enum {
			MAX_SCROLL_SETTING=7,
			MAX_SPEED_SETTING=7
		};

		void Save_Settings(void);

		unsigned int GameSpeed;
		int ScrollRate;
};

/* `OPTIONS.CPP:678-702`'s observable effect: the settings are saved with the
** temporary GameSpeed the dialog wrote. The write itself is recorded. */
inline void OptionsClass::Save_Settings(void)
{
	CNC_Record_Save_Settings((int)GameSpeed);
}

extern OptionsClass Options;

/* `EVENT.H:44-70,201-206`, narrowed to the event the dialog queues. */
class EventClass {
	public:
		typedef enum EventType : unsigned char {
			EMPTY = 0,
			ALLY,
			MEGAMISSION,
			IDLE,
			SCATTER,
			DESTRUCT,
			DEPLOY,
			PLACE,
			OPTIONS,
			GAMESPEED,
			PRODUCE,
			SUSPEND,
			ABANDON,
			PRIMARY,
			SPECIAL_PLACE,
			EXIT,
			ANIMATION,
			REPAIR,
			SELL,
			SPECIAL
		} EventType;

		EventClass(EventType type, int val);

		EventType Type;
		int Value;
};

inline EventClass::EventClass(EventType type, int val)
{
	Type = type;
	Value = val;
}

/* `QUEUE.H`'s `Add`; the queue itself is not this unit's arithmetic. */
class EventQueueClass {
	public:
		void Add(EventClass const & event);
};

inline void EventQueueClass::Add(EventClass const & event)
{
	CNC_Record_Event((int)event.Type, event.Value);
}

extern EventQueueClass OutList;

/* The three dialog launches `Process` performs. */
class VisualControlsClass {
	public:
		void Process(void);
};

inline void VisualControlsClass::Process(void)
{
	CNC_Record_Visual();
}

class SoundControlsClass {
	public:
		void Process(void);
};

inline void SoundControlsClass::Process(void)
{
	CNC_Record_Sound();
}

/* `MSGBOX.H:40-52`. */
class CCMessageBox {
	public:
		CCMessageBox(int caption = TXT_NONE) { Caption = caption; }
		void Process(char const * msg);

		int Caption;
};

inline void CCMessageBox::Process(char const * msg)
{
	CNC_Record_MessageBox(msg);
}

extern int SoundType;

/* The window, display and callback layer. */
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Hide_Mouse(void);
void Show_Mouse(void);
void Set_Logic_Page(GraphicViewPortClass & page);
void Call_Back(void);
int Main_Loop(void);

/* `FUNCTION.H:448-449`; the dialog only passes text ids. */
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag);
void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore,
	unsigned back, TextPrintType flag);

/* The text resource lookup `TextButtonClass::Set_Text(int)` performs. */
char const * Text_String(int text);

/* Fixed font metrics: a font is not this unit's arithmetic. */
int String_Pixel_Width(char const * text);
extern int FontHeight;
extern int FontYSpacing;

/* The differential recorders (`gamedlgstub.cpp` for C++, the crate for Rust). */
void CNC_Record_Save_Settings(int gamespeed);
void CNC_Record_Event(int type, int value);
void CNC_Record_Visual(void);
void CNC_Record_Sound(void);
void CNC_Record_MessageBox(char const * msg);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_MainLoop(void);
void CNC_Record_Fancy(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, unsigned flag);
void CNC_Record_Fancy_Scheme(int text, unsigned x, unsigned y, int color,
	unsigned back, unsigned flag);
void CNC_Record_Map_Flag(int complete);
void CNC_Record_Map_Render(void);
void CNC_Record_WWMessageBox(char const * msg);
void CNC_Record_Input(int key);
void CNC_Record_Toggle(int on, unsigned id);
void CNC_Record_Slider(int op, unsigned id, int value, int cur, int max,
	int thumb, int thumb_size, int thumb_start);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
KeyNumType CNC_Next_Input(void);

/* `LINK.CPP`'s list fields and `GADGET.CPP`'s constructor, flattened. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);

		GadgetClass & Add_Tail(GadgetClass & object);
		static RemapControlType * Get_Color_Scheme(void);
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

/* `LINK.CPP:338-355`, with the recorder taking the pointer-compare snapshot. */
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
	Flag_To_Redraw();
	CNC_Record_Toggle(1, (unsigned)CNC_ID);
}

/* `TOGGLE.CPP:108-112`. */
inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	Flag_To_Redraw();
	CNC_Record_Toggle(0, (unsigned)CNC_ID);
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
		Fancy_Text_Print(TXT_NONE, 0, 0, (RemapControlType *)0, TBLACK, PrintFlags);
		if (w == -1) {
			Width = String_Pixel_Width(String)+8;
		}
		if (h == -1) {
			Height = FontHeight + FontYSpacing + 2;
		}
	}

	CNC_Kind = 3;
}

/* `TEXTBTN.CPP:223-233` without the renderer. */
inline void TextButtonClass::Set_Text(char const * text, bool resize)
{
	String = text;
	Flag_To_Redraw();
	if (resize && String) {
		Fancy_Text_Print(TXT_NONE, 0, 0, (RemapControlType *)0, TBLACK, PrintFlags);
		Width = String_Pixel_Width(String)+8;
		Height = FontHeight + FontYSpacing + 2;
	}
}

/* `TEXTBTN.CPP:254-259`. */
inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != TXT_NONE) {
		Set_Text(Text_String(text), resize);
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
		Flag_To_Redraw();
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
		Flag_To_Redraw();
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
		int Bump(int up);
		int Step(int up);
		void Recalc_Thumb(void);

		int Thumb;
		int ThumbSize;
		int ThumbStart;
		unsigned BelongToList;
};

/* `SLIDER.CPP:62-92`. The two `ShapeButtonClass` peers are not constructed:
** `Process` never reads them and their input path is replaced by the
** scripted source; the slider's own numbers are unchanged. */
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
		CNC_Record_Slider(1, (unsigned)CNC_ID, value, CurValue, MaxValue,
			Thumb, ThumbSize, ThumbStart);
		return(true);
	}
	CNC_Record_Slider(1, (unsigned)CNC_ID, value, CurValue, MaxValue,
		Thumb, ThumbSize, ThumbStart);
	return(false);
}

/* `SLIDER.CPP:142-149`, body verbatim. */
inline void SliderClass::Set_Thumb_Size(int value)
{
	Thumb = MIN(value, MaxValue);
	Thumb = MAX(Thumb, 1);
	Flag_To_Redraw();
	Recalc_Thumb();
	CNC_Record_Slider(2, (unsigned)CNC_ID, value, CurValue, MaxValue,
		Thumb, ThumbSize, ThumbStart);
}

/* `SLIDER.CPP:163-173`, body verbatim. */
inline int SliderClass::Set_Value(int value)
{
	value = MIN(value, MaxValue-Thumb);

	if (GaugeClass::Set_Value(value)) {
		Recalc_Thumb();
		CNC_Record_Slider(3, (unsigned)CNC_ID, value, CurValue, MaxValue,
			Thumb, ThumbSize, ThumbStart);
		return(true);
	}
	CNC_Record_Slider(3, (unsigned)CNC_ID, value, CurValue, MaxValue,
		Thumb, ThumbSize, ThumbStart);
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

/* `SLIDER.CPP:275-282`, body verbatim. */
inline int SliderClass::Bump(int up)
{
	if (up) {
		return(Set_Value(CurValue - Thumb));
	}
	return(Set_Value(CurValue + Thumb));
}

/* `SLIDER.CPP:295-302`, body verbatim. */
inline int SliderClass::Step(int up)
{
	if (up) {
		return(Set_Value(CurValue - 1));
	}
	return(Set_Value(CurValue + 1));
}

#endif
