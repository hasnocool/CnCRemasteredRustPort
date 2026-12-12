#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `sounddlg.cpp` needs from the object model -- the Tiberian Dawn
// sound-controls dialog.
//
// `TIBERIANDAWN/SOUNDDLG.CPP` includes `function.h`, the umbrella that pulls
// in the whole object model. Measured (tools/measure_units.py, shipped
// defines): the unit is 205 own live lines and reaches nine `*Class` names --
// `SoundControlsClass` (the module, `SOUNDDLG.H:35-125`: plain, 28 int fields,
// `Init` + `Process`), the local `MusicListClass` it derives from `ListClass`
// (`SOUNDDLG.CPP:29-37`), and the gadget/surrounding classes the live lines
// construct and drive: `GadgetClass`, `ControlClass`, `ToggleClass`,
// `TextButtonClass`, `ShapeButtonClass`, `GaugeClass`, `SliderClass`,
// `ListClass`. Per the migration mandate they are transcribed here as a
// de-virtualised closure, not rejected:
//
//   * `GadgetClass` holds the flattened `LinkClass` fields (`Next`/`Prev`,
//     `Get_Next`, `Add_Tail` from `LINK.CPP:338-355`), the shipped
//     constructor (`GADGET.CPP:101-117`) and `FlagEnum`
//     (`GADGET.H:96-107`), the `Draw_All` list walk and the `Draw_Me`
//     redraw gate (`GADGET.CPP:383-391`). `Input` is replaced by a scripted
//     key source, so the dialog's own switch is what the harness observes.
//   * `ControlClass` (`CONTROL.CPP:70-74`) and `ToggleClass`
//     (`TOGGLE.CPP:62-67`) carry the shipped constructors; `Turn_On`/
//     `Turn_Off` are `TOGGLE.CPP:86-113`.
//   * `TextButtonClass`'s int-text constructor is `TEXTBTN.CPP:140-166`
//     (including the `-1` height measurement and the shipped
//     `Fancy_Text_Print(TXT_NONE, ...)` pre-call) and `Set_Text` is
//     `TEXTBTN.CPP:223-259`.
//   * `ShapeButtonClass`'s shapes constructor is `SHAPEBTN.CPP:84-91` and
//     `Set_Shape` is `SHAPEBTN.CPP:93-100`, with the shape extents read off
//     the fixture buffer the harness controls.
//   * `GaugeClass` and `SliderClass` carry the shipped state arithmetic: the
//     constructors (`GAUGE.CPP:59-75`, `SLIDER.CPP:62-92`), `Set_Maximum`,
//     `Set_Thumb_Size`, `Set_Value`, `Recalc_Thumb`
//     (`GAUGE.CPP:90-137`, `SLIDER.CPP:119-194`). `Process` never calls the
//     slider's `Bump`/`Step`, so they are not carried.
//   * `ListClass` carries the reached members of `LIST.CPP`: the
//     constructor's field initialisation (`LIST.CPP:79-112`, with the
//     up/down/scroll gadget members it also constructs omitted -- the scroll
//     bar never activates in this closure, exactly as `colrliststub.h`
//     documents for the sibling list), `Add_Item` both overloads
//     (`LIST.CPP:139-183`), `Remove_Item` (`LIST.CPP:198-239`, slider calls
//     left out for the same never-true reason), `Set_Tabs` (`:654-656`),
//     `Count` (`LIST.H:67`), `Current_Item` (`:440-443`), `Get_Item`
//     (`:417-421`), `Set_Selected_Index` (`:858-870`), `Set_View_Index`
//     (`:524-539`) and the `Add_Tail` override (`:789-810`, scroll-bar half
//     never taken). `Draw_Me`'s per-line painting is display machinery the
//     harness replaces; `Draw_Entry` stays virtual so the module's
//     `MusicListClass::Draw_Entry` override is the one the C++ side
//     dispatches to.
//   * The `List` container is the shipped `DynamicVectorClass<char const *>`
//     (`LIST.H:112`) narrowed to the same surface `colrliststub.h` narrows it
//     to (`VECTOR.H`'s `Add`/`Delete`/`Count`/`ID`/`operator[]`), bounded at
//     64 slots; capacity is not observable in this unit's arithmetic.
//   * `ThemeClass` is narrowed to the seven members the dialog calls
//     (`THEME.H:68-81`): `Max_Themes`, `Is_Allowed`, `Track_Length`,
//     `Full_Name`, `What_Is_Playing`, `Queue_Song` and `Stop`; the fixture
//     tables they read live in the harness (both sides identical).
//   * `MixFileClass::Retrieve` (`MIXFILE.H:55`) and `Hires_Retrieve`
//     (`FUNCTION.H:385`) record the shape name they are asked for and return
//     fixtures whose extents `Get_Build_Frame_Width`/`Height` read.
//   * `OptionsClass` is narrowed to the four settings the dialog reads and
//     writes plus the shipped setters (`OPTIONS.H:51-54,82-89`,
//     `OPTIONS.CPP:158-220`) and `Save_Settings`.
//
// The window layer (`Dialog_Box`, `Draw_Caption`, `Hide_Mouse`,
// `Show_Mouse`, `Set_Logic_Page`), the display surface (`SeenBuff`), the
// surface monitor (`AllSurfaces.SurfacesRestored`), the callback pair
// (`Call_Back`, `Main_Loop`), the text printer/lookup and the fixed font
// metric are declared here and recorded by `sounddlgstub.cpp` (C++) and
// `rust/cnc_sounddlg_td` (Rust).
//
// Shipped values pinned here, from the Tiberian Dawn headers: the dialog's
// own ids `BUTTON_STOP` 605, `BUTTON_PLAY` 606, `BUTTON_SHUFFLE` 607,
// `BUTTON_REPEAT` 608, `BUTTON_OPTIONS` 609, `SLIDER_MUSIC` 610,
// `SLIDER_SOUND` 611, `BUTTON_LISTBOX` 612 (`SOUNDDLG.H:93-101`);
// `TXT_SOUND_CONTROLS` 60, `TXT_SHUFFLE` 185, `TXT_REPEAT` 186,
// `TXT_MUSIC_VOLUME` 187, `TXT_SOUND_VOLUME` 188, `TXT_ON` 189, `TXT_OFF`
// 190, `TXT_OPTIONS_MENU` 182 (`CONQUER.H:198-206`); `TPF_6PT_GRAD` 0x0006,
// `TPF_NOSHADOW` 0x0010, `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR`
// 0x2000, `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1901-1914`); `TBLACK` 0,
// `BLUE` 11, `WHITE` 15 (`WIN32LIB/WWSTD.H:203-220`), `CC_GREEN` = `GREEN` = 3
// and `CC_GREEN_SHADOW` = 140 (`DEFINES.H:2810,2813`); `KN_ESC` 0x101B,
// `KN_SPACE` 32 and `KN_BUTTON` 0x8000
// (`WIN32LIB/KEYBOARD.H:42,394,586,486-504`); the `FlagEnum` values
// `LEFTPRESS` 1, `LEFTHELD` 2, `LEFTRELEASE` 4, `RIGHTPRESS` 0x10,
// `KEYBOARD` 0x100 (`GADGET.H:96-107`); `THEME_NONE` -1, `THEME_FIRST` 0 and
// `THEME_COUNT` 37 (`DEFINES.H:349-391`); `VOC_BLEEPY3` 118, the 119th
// `VocType` enumerator (`DEFINES.H:2181-2310`); `GAME_NORMAL` 0
// (`DEFINES.H:2503-2510`).
#ifndef SOUNDDLGSTUB_H
#define SOUNDDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define TRUE 1
#define FALSE 0

/* `COMPAT.H:41`. */
typedef int KeyNumType;

/* `WIN32LIB/KEYBOARD.H:42,394,586,486-504,530,655`. */
#define KN_NONE   0
#define KN_SPACE  32

/* The sentinel the scripted source consumes to simulate a DirectDraw surface
** restore between two input passes; it is never returned to `Process`. */
#define CNC_RESTORE_SURFACES_KEY 0x5EED

#define KN_ESC    0x101B
#define KN_BUTTON 0x8000

/* `DEFINES.H:1894-1915`'s `TextPrintType` (`unsigned short`). */
typedef unsigned short TextPrintType;
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_MEDIUM_COLOR 0x1000
#define TPF_BRIGHT_COLOR 0x2000
#define TPF_USE_GRAD_PAL 0x4000
#define TPF_RIGHT        0x0200

/* `CONQUER.H:16,198-206`. */
#define TXT_NONE           0
#define TXT_SOUND_CONTROLS 60
#define TXT_OPTIONS_MENU   182
#define TXT_SHUFFLE        185
#define TXT_REPEAT         186
#define TXT_MUSIC_VOLUME   187
#define TXT_SOUND_VOLUME   188
#define TXT_ON             189
#define TXT_OFF            190

/* `WIN32LIB/WWSTD.H:203-220`'s `ColorType`; `DEFINES.H:2810,2813`. */
#define TBLACK           0
#define BLUE             11
#define WHITE            15
#define CC_GREEN         3
#define CC_GREEN_SHADOW  140

/* `DEFINES.H:2503-2510`. */
typedef int GameType;
#define GAME_NORMAL 0
extern GameType GameToPlay;

/* `DEFINES.H:349-391`'s `ThemeType` (`char`), narrowed to the enumerators the
** dialog names. */
typedef enum ThemeType : char {
	THEME_PICK_ANOTHER = -2,
	THEME_NONE = -1,
	THEME_FIRST = 0,
	THEME_COUNT = 37
} ThemeType;

/* `DEFINES.H:395` leaves the postfix increment commented out, but
** `SOUNDDLG.CPP:242` increments a `ThemeType`. `cpp/extracted/expand_td`
** supplies the same missing operator for `ScenarioVarType`; it is
** `(int)value + 1` narrowed back to the enum. */
inline ThemeType operator++(ThemeType & value, int)
{
	ThemeType old = value;
	value = (ThemeType)((int)value + 1);
	return(old);
}

/* `DEFINES.H:2181-2310`'s `VocType`, narrowed to the feedback bleep. */
typedef signed char VocType;
#define VOC_BLEEPY3 118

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

/* `WIN32LIB/MEMFLAG.H:95-99`, body verbatim. */
inline void * Add_Long_To_Pointer(void const * ptr, cnc_long size)
{
	return ((void *) ((char const *) ptr + size));
}

/* `WIN32LIB/GBUFFER.H:520-545`'s viewport accessors plus the `Fill_Rect`
** call `MusicListClass::Draw_Entry` makes. */
class GraphicViewPortClass {
	public:
		int Width;
		int Height;
		int Get_Width(void) { return Width; }
		int Get_Height(void) { return Height; }
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` / `EXTERNS.H:127`. */
extern GraphicViewPortClass *LogicPage;

/* `WIN32LIB/MISC.H:105-127`. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern GraphicViewPortClass SeenBuff;
extern SurfaceMonitorClass AllSurfaces;

/* Forward declarations: the inline shipped bodies below call these, and the
** definitions are the second TU's recorders. */
void CNC_Record_Save_Settings(void);
void CNC_Record_Theme(int op, int song);
void CNC_Record_Retrieve(int hired, int name_hash, void const * shape);
void CNC_Record_ShapeExtents(int width, int height);

/* The shape fixtures `MixFileClass::Retrieve` and `Hires_Retrieve` hand
** back; the extents are the fixture's first two shorts. */
unsigned short Get_Build_Frame_Width(void const * dataptr);
unsigned short Get_Build_Frame_Height(void const * dataptr);

/* `FUNCTION.H:444`, the clipped text printer `Draw_Entry` reaches. */
void Conquer_Clip_Text_Print(char const * text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width,
	int const * tabs);

/* `FUNCTION.H:774`'s text-resource lookup; `WIN32LIB/FUNCTION.H:43`'s score
** volume setter; `FUNCTION.H:323`'s feedback bleep. */
char const * Text_String(int text);
int Set_Score_Vol(int volume);
int Sound_Effect(VocType voc, void * coord);

/* Fixed font metrics: a font is not this unit's arithmetic. */
int String_Pixel_Width(char const * text);
extern int FontHeight;
extern int FontYSpacing;

/* The window, display and callback layer; `FUNCTION.H:448-449`'s text
** printer. */
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Hide_Mouse(void);
void Show_Mouse(void);
void Set_Logic_Page(GraphicViewPortClass & page);
void Call_Back(void);
int Main_Loop(void);

/* `OPTIONS.H:51-54,82-89`, narrowed to the four settings the dialog touches
** plus the shipped setters (`OPTIONS.CPP:158-220`) and `Save_Settings`. */
class OptionsClass {
	public:
		void Save_Settings(void);
		void Set_Shuffle(int on);
		void Set_Repeat(int on);
		void Set_Score_Volume(int volume);
		void Set_Sound_Volume(int volume, int feedback);

		unsigned char Volume;
		unsigned char ScoreVolume;
		unsigned IsScoreRepeat;
		unsigned IsScoreShuffle;
};

/* `OPTIONS.CPP`, recorded: the INI write is the settings layer, the call is
** what the dialog's epilogue makes. */
inline void OptionsClass::Save_Settings(void)
{
	CNC_Record_Save_Settings();
}

inline void OptionsClass::Set_Shuffle(int on)
{
	IsScoreShuffle = on;
}

inline void OptionsClass::Set_Repeat(int on)
{
	IsScoreRepeat = on;
}

/* `OPTIONS.CPP:200-206`, with the audio call recorded. */
inline void OptionsClass::Set_Score_Volume(int volume)
{
	volume = Bound(volume, 0, 255);
	ScoreVolume = volume;
	Set_Score_Vol(ScoreVolume);
}

/* `OPTIONS.CPP:213-220`, with the feedback bleep recorded. */
inline void OptionsClass::Set_Sound_Volume(int volume, int feedback)
{
	volume = Bound(volume, 0, 255);
	Volume = volume;
	if (feedback) {
		Sound_Effect(VOC_BLEEPY3, NULL);
	}
}

extern OptionsClass Options;

/* `THEME.H:61-81`, narrowed to the seven members the dialog calls. The
** fixture tables (allowed flags, lengths, names, current score) live in the
** two recorder TUs and are identical on both sides. */
class ThemeClass {
	public:
		int Track_Length(ThemeType index);
		int Max_Themes(void) { return THEME_COUNT; }
		char const * Full_Name(ThemeType index) const;
		void Queue_Song(ThemeType index);
		ThemeType What_Is_Playing(void) { return Score; }
		void Stop(void);
		bool Is_Allowed(ThemeType index) const;

		ThemeType Score;
};

extern ThemeClass Theme;

/* `MIXFILE.H:55`'s static retrieve, recorded. */
class MixFileClass {
	public:
		static void const * Retrieve(char const * filename);
};

/* `FUNCTION.H:385`'s hires retrieve, recorded. */
void const * Hires_Retrieve(char * name);

/* The differential recorders (`sounddlgstub.cpp` for C++, the crate for
** Rust). */
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_MainLoop(void);
void CNC_Record_Fancy(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, unsigned flag);
void CNC_Record_ClipPrint(int text_hash, unsigned x, unsigned y, unsigned fore,
	unsigned back, unsigned flag, unsigned width);
void CNC_Record_FillRect(int sx, int sy, int dx, int dy, unsigned color);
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
void CNC_Record_AddItem(int list_hash, int count, int index);
void CNC_Record_SetSelectedIndex(int index, int count);
void CNC_Record_SetTabs(int a, int b, int c);
void CNC_Record_RemoveItem(int count);
KeyNumType CNC_Next_Input(void);

/* `VECTOR.H`'s `DynamicVectorClass<T>`, narrowed to the reached surface; the
** growth machinery is bounded at 64 slots (capacity is not observable). */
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

/* `LINK.CPP`'s list fields, `GADGET.H:96-107`'s flags and `GADGET.CPP`'s
** constructor, flattened. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS    = 0x0001,
			LEFTHELD     = 0x0002,
			LEFTRELEASE  = 0x0004,
			RIGHTPRESS   = 0x0010,
			KEYBOARD     = 0x0100,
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
		Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, PrintFlags);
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
		Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, PrintFlags);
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

class ShapeButtonClass : public ToggleClass {
	public:
		ShapeButtonClass(unsigned id, void const * shapes, int x, int y);

		void Set_Shape(void const * data);

		unsigned ReflectButtonState;

	protected:
		void const * ShapeData;
};

/* `SHAPEBTN.CPP:84-91`, body verbatim. */
inline ShapeButtonClass::ShapeButtonClass(unsigned id, void const * shape,
	int x, int y) :
	ToggleClass(id, x, y, 0, 0)
{
	Width = 0;
	Height = 0;
	ReflectButtonState = false;
	Set_Shape(shape);
	CNC_Kind = 6;
}

/* `SHAPEBTN.CPP:93-100`, with the extents read off the fixture. */
inline void ShapeButtonClass::Set_Shape(void const * data)
{
	ShapeData = data;
	if (ShapeData) {
		Width = Get_Build_Frame_Width(ShapeData);
		Height = Get_Build_Frame_Height(ShapeData);
		CNC_Record_ShapeExtents((int)Width, (int)Height);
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
		void Recalc_Thumb(void);

		int Thumb;
		int ThumbSize;
		int ThumbStart;
		unsigned BelongToList;
};

/* `SLIDER.CPP:62-92`. The two `ShapeButtonClass` peers the shipped
** constructor also builds are not constructed: `Process` never reads them
** and their input path is replaced by the scripted source; the slider's own
** numbers are unchanged. */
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

/* `LIST.H:56`'s `ListClass`, flattened onto the reached `ControlClass`
** surface. `Draw_Entry` stays virtual so the module's
** `MusicListClass::Draw_Entry` override is what the C++ side dispatches to;
** the base definition is the second TU's. */
class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const * up, void const * down);
		virtual ~ListClass(void);

		virtual int Add_Item(char const * text);
		virtual int Add_Item(int text);
		virtual void Remove_Item(char const * text);

		int Count(void) { return List.Count(); }
		char const * Current_Item(void);
		char const * Get_Item(int index) const;
		void Set_Selected_Index(int index);
		int Set_View_Index(int index);
		void Set_Tabs(int const * tabs);

		GadgetClass & Add_Tail(GadgetClass & object);

		virtual void Draw_Entry(int index, int x, int y, int width,
			int selected);

		TextPrintType TextFlags;
		int const *Tabs;
		DynamicVectorClass<char const *> List;
		int LineHeight;
		int LineCount;
		unsigned IsScrollActive;
		int SelectedIndex;
		int CurrentTopIndex;
};

/* `LIST.CPP:79-112`, with the never-observed up/down/slider gadget members
** omitted and the scroll bar never activating (the fixture list never grows
** past `LineCount`), exactly as `colrliststub.h` documents. */
inline ListClass::ListClass(int id, int x, int y, int w, int h,
	TextPrintType flags, void const * up, void const * down) :
	ControlClass(id, x, y, w, h,
		GadgetClass::LEFTPRESS|GadgetClass::LEFTRELEASE|GadgetClass::KEYBOARD,
		false)
{
	(void)up;
	(void)down;
	TextFlags = flags;
	IsScrollActive = false;
	Tabs = 0;
	SelectedIndex = 0;
	CurrentTopIndex = 0;
	Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, TextFlags);
	LineHeight = FontHeight+FontYSpacing-1;
	LineCount = (h-1) / LineHeight;
	CNC_Kind = 7;
}

/* `LIST.CPP:122-125`, without the scroll bar (it never activates here). */
inline ListClass::~ListClass(void)
{
}

/* `LIST.CPP:139-163`, with the scroll-bar creation the closure never reaches
** left out. */
inline int ListClass::Add_Item(char const * text)
{
	if (text) {
		List.Add(text);
		Flag_To_Redraw();
		CNC_Record_AddItem((int)CNC_ID, List.Count(), List.Count() - 1);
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

/* `LIST.CPP:198-239`, with the slider calls left out because
** `IsScrollActive` never becomes true in this closure. */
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
			if (CurrentTopIndex < 0) {
				CurrentTopIndex = 0;
			}
		}
		CNC_Record_RemoveItem(List.Count());
	}
}

/* `LIST.CPP:417-421`, body verbatim. */
inline char const * ListClass::Get_Item(int index) const
{
	if (List.Count() == 0) return (NULL);

	index = MIN(index, List.Count()-1 );
	return(List[index]);
}

/* `LIST.CPP:440-443`, body verbatim. */
inline char const * ListClass::Current_Item(void)
{
	return(List[SelectedIndex]);
}

/* `LIST.CPP:789-810`, with the scroll-bar half never taken. */
inline GadgetClass & ListClass::Add_Tail(GadgetClass & object)
{
	return(GadgetClass::Add_Tail(object));
}

/* `LIST.CPP:858-870`, body verbatim. */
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
		CNC_Record_SetSelectedIndex(SelectedIndex, List.Count());
	}
}

/* `LIST.CPP:524-539`, body verbatim. */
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

/* `LIST.CPP:654-656`, with the values recorded. */
inline void ListClass::Set_Tabs(int const * tabs)
{
	Tabs = tabs;
	CNC_Record_SetTabs(tabs[0], tabs[1], tabs[2]);
}

/* The unit's own `ListClass` subclass (`SOUNDDLG.CPP:29-37`), declared here
** rather than in the .cpp -- constructor initialiser and destructor
** verbatim; `Draw_Entry` is public for the same reason the harness drives
** `Init`/`Process` directly: the differential harness must construct one and
** dispatch `Draw_Entry` on it. The base `ListClass::Draw_Entry` definition
** stays in `sounddlgstub.cpp`; the module's override is the one virtual
** dispatch picks. */
class MusicListClass : public ListClass
{
	public:
		MusicListClass(int id, int x, int y, int w, int h) :
			ListClass(id, x, y, w, h, TPF_6PT_GRAD|TPF_NOSHADOW, Hires_Retrieve("BTN-UP.SHP"), Hires_Retrieve("BTN-DN.SHP"))
		{};
		virtual ~MusicListClass(void) {};

		virtual void Draw_Entry(int index, int x, int y, int width, int selected);
};

#endif
