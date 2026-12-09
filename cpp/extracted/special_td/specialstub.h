// The closure `TIBERIANDAWN/SPECIAL.CPP` needs from the object model.
//
// The shipped unit includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`:
// 180 own live lines, and the `*Class` set is `SpecialClass` (the option
// flags the dialog edits), `CheckBoxClass`, `TextButtonClass`, `GadgetClass`
// (the gadget list the dialog builds) and `EventClass` (the event the dialog
// posts with the edited flags).
//
// The dialog's own class is defined by `special.h` (the shipped `SPECIAL.H`).
// The other four are supplied here as de-virtualised stubs carrying exactly
// the reached members, the way `descdlgstub.h` flattens the sibling dialog's
// gadget list:
//
//   * `LinkClass` is flattened into `GadgetClass`: only `Next`/`Prev`, `Add`
//     and `Get_Next` are reached. `Add` is `LINK.CPP:280-306` verbatim.
//   * `GadgetClass`'s constructors are `GADGET.CPP:101-117` verbatim, its
//     `Draw_Me` gate is `GADGET.CPP:383-391`, and `Draw_All` is `GADGET.CPP`'s
//     forced walk. The input dispatcher is replaced by a scripted key source
//     (`CNC_Next_Input`).
//   * `ControlClass` is `CONTROL.CPP:71-75`, `ToggleClass` is
//     `TOGGLE.CPP:62-67` plus the shipped `Turn_On`/`Turn_Off` bodies
//     (`TOGGLE.CPP:86-92,108-114`).
//   * `TextButtonClass`'s int-text constructor is `TEXTBTN.CPP:140-158`, with
//     the shipped `-1` width/height measurement (`String_Pixel_Width + 8`,
//     `FontHeight + FontYSpacing + 2`) and both `Set_Text` bodies.
//   * `CheckBoxClass`'s constructor is `CHECKBOX.H`'s 7 by 7 `ToggleClass`,
//     and its `Draw_Me` is `CHECKBOX.CPP:58-67` verbatim (the display calls
//     are recorders, so the shipped arithmetic is what the harness sees).
//   * `EventClass(SpecialClass)` is `EVENT.CPP:128-134`, flattened to the one
//     union member the dialog posts (`Data.Options.Data`); `OutList` is the
//     shipped `QueueClass<EventClass, MAX_EVENTS>` global narrowed to `Add`,
//     which records the posted flags.
//
// The window/display layer (`Map`, `Set_Logic_Page`, `SeenBuff`,
// `Hide_Mouse`, `Dialog_Box`, `Draw_Caption`, `Fancy_Text_Print`,
// `Show_Mouse`, `HiddenPage`, `AllSurfaces`, `GameToPlay`, `Call_Back`,
// `Main_Loop`) is declared here and recorded by `specialstub.cpp`, so the
// differential harness sees the shipped arguments without a screen.
//
// Shipped values pinned here, from the Tiberian Dawn headers:
//
//   * `OPTION_WIDTH` 236, `OPTION_HEIGHT` 162, `OPTION_X` 42,
//     `OPTION_Y` 19 (`SPECIAL.CPP:37-40`, integer arithmetic);
//   * `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x10, `TPF_USE_GRAD_PAL` 0x4000
//     (`DEFINES.H:1901,1906,1914`);
//   * `TBLACK` 0, `GREEN` 3 (`WIN32LIB/WWSTD.H:203-216`), so `CC_GREEN` 3;
//   * the text ids (`CONQUER.H`): `TXT_OK` 37, `TXT_CANCEL` 27,
//     `TXT_SPECIAL_OPTIONS` 600, `TXT_VISIBLE_TARGET` 601,
//     `TXT_TREE_TARGET` 602, `TXT_MCV_DEPLOY` 603, `TXT_SMART_DEFENCE` 604,
//     `TXT_THREE_POINT` 606, `TXT_TIBERIUM_GROWTH` 607,
//     `TXT_TIBERIUM_SPREAD` 608, `TXT_ROAD_PIECES` 609, `TXT_SCATTER` 610,
//     `TXT_DEFENDER_ADVANTAGE` 653, `TXT_SHOW_NAMES` 654,
//     `TXT_SEPARATE_HELIPAD` 676, `TXT_TIBERIUM_FAST` 678;
//   * `MOUSE_NORMAL` 0 (`DEFINES.H:1710`), `GAME_NORMAL` 0 and
//     `GAME_INTERNET` 4 (`DEFINES.H:2504-2509`);
//   * `KN_NONE` 0, `KN_ESC` 0x101B, `KN_BUTTON` 0x8000
//     (`WIN32LIB/KEYBOARD.H:530,615,655`);
//   * `LEFTPRESS` 1, `LEFTRELEASE` 4, `RIGHTPRESS` 0x10
//     (`GADGET.H:100-104`).
#ifndef SPECIALSTUB_H
#define SPECIALSTUB_H

#include <stddef.h>
#include <stdint.h>

/* The stub's boolean spellings, as the shipped unit uses them. */
#define TRUE 1
#define FALSE 0

/* `COMPAT.H:41`'s `KeyNumType` is an int. */
typedef int KeyNumType;

#define KN_NONE    0
#define KN_ESC     0x101B
#define KN_BUTTON  0x8000

/* The sentinel the scripted key source consumes to simulate a DirectDraw
** surface restore between two input passes. It is never returned to the
** dialog; the source sets `AllSurfaces.SurfacesRestored` and returns an
** unknown key. */
#define CNC_RESTORE_SURFACES_KEY 0x5EED

/* `DEFINES.H:1893-1915`'s `TextPrintType`, narrowed to the flags the dialog
** passes, with the shipped `operator|` (`:1921-1922`). */
typedef enum TextPrintType : unsigned short {
	TPF_6PT_GRAD     = 0x0006,
	TPF_NOSHADOW     = 0x0010,
	TPF_USE_GRAD_PAL = 0x4000
} TextPrintType;

inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{
	return static_cast<TextPrintType>(static_cast<int>(a) | static_cast<int>(b));
}

/* `WIN32LIB/WWSTD.H:203-219`'s `ColorType`, complete so the numbering is the
** shipped one: `TBLACK` is 0 and `GREEN` is 3. */
typedef enum {
	TBLACK,
	PURPLE,
	CYAN,
	GREEN,
	LTGREEN,
	YELLOW,
	PINK,
	BROWN,
	RED,
	LTCYAN,
	LTBLUE,
	BLUE,
	BLACK,
	GREY,
	LTGREY,
	WHITE,
	COLOR_PADDING=0x1000
} ColorType;

/* `DEFINES.H:2810`: `CC_GREEN` is the `GREEN` color. */
#define CC_GREEN 3

/* `DEFINES.H:1710`: the first `MouseType` enumerator. */
typedef enum MouseType : char {
	MOUSE_NORMAL = 0
} MouseType;

/* `DEFINES.H:2504-2509`. */
typedef enum GameEnum : unsigned char {
	GAME_NORMAL = 0,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

/* `CONQUER.H`, the text ids the dialog's option table and caption use. */
#define TXT_CANCEL               27
#define TXT_OK                   37
#define TXT_SPECIAL_OPTIONS      600
#define TXT_VISIBLE_TARGET       601
#define TXT_TREE_TARGET          602
#define TXT_MCV_DEPLOY           603
#define TXT_SMART_DEFENCE        604
#define TXT_THREE_POINT          606
#define TXT_TIBERIUM_GROWTH      607
#define TXT_TIBERIUM_SPREAD      608
#define TXT_ROAD_PIECES          609
#define TXT_SCATTER              610
#define TXT_DEFENDER_ADVANTAGE   653
#define TXT_SHOW_NAMES           654
#define TXT_SEPARATE_HELIPAD     676
#define TXT_TIBERIUM_FAST        678

/* `DEFINES.H:1758-1773`'s `BoxStyleEnum`, narrowed to the value the checkbox
** passes. */
enum BoxStyleEnum {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_BLUE_UP = 2,
	BOXSTYLE_DIS_DOWN = 3,
	BOXSTYLE_DIS_RAISED = 4,
	BOXSTYLE_RAISED_ARROW = 5,
	BOXSTYLE_GREEN_DOWN = 6,
	BOXSTYLE_GREEN_RAISED = 7,
	BOXSTYLE_GREEN_DIS_DOWN = 8,
	BOXSTYLE_GREEN_DIS_RAISED = 9,
	BOXSTYLE_GREEN_BOX = 10,
	BOXSTYLE_GREEN_BORDER = 11,
	BOXSTYLE_COUNT = 12
};

/* `COMPAT.H:141`'s `DKGREY` (the `GREY` enumerator, 13) and `WWSTD.H`'s
** `BLACK` (12). */
#define BLACK  12
#define DKGREY 13

/* `WIN32LIB/GBUFFER.H:229-244`: the seen page, narrowed to the two paint calls
** the checkbox makes. */
class GraphicViewPortClass {
	public:
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);

		int Width;
		int Height;
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass *LogicPage;

/* `FUNCTION.H:445`. */
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);

/* `WWSTD.H`/`WIN32LIB/MISC.H:105-127`: the surface monitor. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern SurfaceMonitorClass AllSurfaces;

/* `EXTERNS.H:360`: the hidden page, narrowed to `Clear`. */
class GraphicBufferClass {
	public:
		void Clear(void);
};

extern GraphicBufferClass HiddenPage;

/* `EXTERNS.H:123/125`'s map screen, flattened to the four reached members. */
class DisplayClass {
	public:
		bool Override_Mouse_Shape(MouseType mouse, bool wwsmall=false);
		void Revert_Mouse_Shape(void);
		void Flag_To_Redraw(bool complete=false);
		void Render(void);
};

extern DisplayClass Map;

/* `DEFINES.H:2504`'s game mode global. */
extern GameType GameToPlay;

/* `FUNCTION.H:349,354,443-449,489`. */
void Call_Back(void);
bool Main_Loop(void);
void Hide_Mouse(void);
void Show_Mouse(void);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag);
void Set_Logic_Page(GraphicViewPortClass & page);

/* The font measurements `TextButtonClass`'s `-1` branches consume. They are
** not this unit's arithmetic; the harness supplies fixed shims. */
int String_Pixel_Width(char const * text);
extern int FontHeight;
extern int FontYSpacing;

/* The text resource lookup `TextButtonClass::Set_Text(int)` performs. */
char const * Text_String(int text);

/* The differential recorders (`specialstub.cpp` for C++, the crate for
** Rust). They are observability, not shipped state. */
void CNC_Record_Add(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_CheckBox(int id, int x, int y, int w, int h);
void CNC_Record_Toggle(int id, int on);
void CNC_Record_Input(int key);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int x, int y, int w, int h,
	int redrew, int repaint);
void CNC_Record_LogicPage(void);
void CNC_Record_CallBack(void);
void CNC_Record_MainLoop(void);
void CNC_Record_HideMouse(int window);
void CNC_Record_ShowMouse(void);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_Print(int id, int x, int y, int fore, int back, int flag);
void CNC_Record_MouseShape(int mouse);
void CNC_Record_MouseRevert(void);
void CNC_Record_HiddenClear(void);
void CNC_Record_MapFlag(int complete);
void CNC_Record_MapRender(void);
void CNC_Record_Event(void const * special);
void CNC_Record_Box(int x, int y, int w, int h, int style, int filled);
void CNC_Record_Fill(int sx, int sy, int dx, int dy, int color);
void CNC_Record_Line(int sx, int sy, int dx, int dy, int color);
KeyNumType CNC_Next_Input(void);

/* The gadget list and its control bases, flattened to the closure. */
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004,
			RIGHTPRESS  = 0x0010
		} FlagEnum;

		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);

		/* `LINK.CPP:280-306` (LinkClass, flattened here). */
		GadgetClass & Add(GadgetClass & list);
		GadgetClass * Get_Next(void) const { return Next; }

		/* `GADGET.CPP`'s `Draw_All`. */
		void Draw_All(bool forced=true);
		/* The scripted key source stands in for the shipped input loop. */
		KeyNumType Input(void);
		/* `GADGET.CPP:383-391`'s gate; every gadget here shares it. */
		virtual int Draw_Me(int forced=false);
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

class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS|RIGHTPRESS, int sticky=false);

		unsigned ID;

	protected:
		GadgetClass * Peer;
};

class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		void Turn_On(void);
		void Turn_Off(void);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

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

class CheckBoxClass : public ToggleClass {
	public:
		CheckBoxClass(unsigned id, int x, int y);
		virtual int Draw_Me(int forced=false);
};

/* `EVENT.H:44-134` and `EVENT.CPP:128-134`, narrowed to the special-flags
** event the dialog posts. */
class EventClass {
	public:
		typedef enum EventType : unsigned char {
			EMPTY = 0,
			SPECIAL = 19
		} EventType;

		EventClass(void);
		EventClass(SpecialClass data);

		EventType Type;
		unsigned Frame;
		unsigned ID;
		unsigned char MPlayerID;
		SpecialClass OptionsData;
};

/* `EXTERNS.H:157`'s `QueueClass<EventClass, MAX_EVENTS>`, narrowed to `Add`. */
class OutListClass {
	public:
		void Add(EventClass const & event);
};

extern OutListClass OutList;

/* `GLOBALS.CPP:310`: the single special-options object the dialog edits. */
extern SpecialClass Special;

/* `SPECIAL.CPP:42`'s dialog. */
void Special_Dialog(void);

/* `GADGET.CPP:101-117`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	IsToRepaint = false;
	IsSticky = sticky;
	IsDisabled = false;
	Flags = flags;

	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}

	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

inline GadgetClass::GadgetClass(void)
{
	X = 0;
	Y = 0;
	Width = 0;
	Height = 0;
	Flags = 0;
	IsToRepaint = false;
	IsSticky = false;
	IsDisabled = false;
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

/* `LINK.CPP:280-306`, with the recorder taking the snapshot a pointer compare
** would otherwise have to supply. */
inline GadgetClass & GadgetClass::Add(GadgetClass & list)
{
	CNC_Record_Add((int)CNC_Kind, (int)CNC_ID, X, Y, Width, Height,
		(int)list.CNC_Kind, (int)list.CNC_ID, list.X, list.Y,
		list.Width, list.Height);

	GadgetClass * ptr = list.Next;

	list.Next = this;
	Prev = &list;

	Next = ptr;
	if (ptr) {
		ptr->Prev = this;
	}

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

inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return(key);
}

/* `CONTROL.CPP:71-75`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
	CNC_Kind = 1;
	CNC_ID = id;
}

/* `TOGGLE.CPP:62-67`. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
	CNC_Kind = 2;
}

/* `TOGGLE.CPP:86-92,108-114`, body verbatim. */
inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	CNC_Record_Toggle((int)CNC_ID, 1);
	Flag_To_Redraw();
}

inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	CNC_Record_Toggle((int)CNC_ID, 0);
	Flag_To_Redraw();
}

/* `TEXTBTN.CPP:140-158`. */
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
	Flag_To_Redraw();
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

/* `CHECKBOX.H`'s 7 by 7 constructor. */
inline CheckBoxClass::CheckBoxClass(unsigned id, int x, int y) :
	ToggleClass(id, x, y, 7, 7)
{
	CNC_Kind = 5;
	CNC_Record_CheckBox((int)CNC_ID, X, Y, Width, Height);
}

/* `EVENT.CPP:128-134`; `Houses.ID(PlayerPtr)` and `::Frame` are not this
** unit's arithmetic, so the event carries the cloned flags and zeroed ID. */
inline EventClass::EventClass(void)
{
	Type = EMPTY;
	Frame = 0;
	ID = 0;
	MPlayerID = 0;
}

inline EventClass::EventClass(SpecialClass data)
{
	Type = SPECIAL;
	Frame = 0;
	ID = 0;
	MPlayerID = 0;
	OptionsData = data;
}

inline void OutListClass::Add(EventClass const & event)
{
	CNC_Record_Event(&event.OptionsData);
}

#endif
