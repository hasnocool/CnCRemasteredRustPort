// The closure `tab.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/TAB.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 70 own live lines; the two
// `*Class` names it reaches are `TabClass` (the module) and `SidebarClass`
// (its base). The base is de-virtualised here, the way `checkboxstub.h`
// de-virtualises `ToggleClass` for the sibling checkbox: every reached base
// member is declared non-virtual, so the translator can flatten it.
//
// The reached base surface is exactly:
//
//   * `SidebarClass::Draw_It(bool)` -- called qualified from `TabClass::Draw_It`
//     (`SIDEBAR.H:139`).
//   * `SidebarClass::AI(KeyNumType &, int, int)` -- called qualified from
//     `TabClass::AI` (`SIDEBAR.H:135`).
//   * `SidebarClass::One_Time(void)` -- called qualified from
//     `TabClass::One_Time` (`SIDEBAR.H:109`).
//   * `SidebarClass::Activate(int)` -- called qualified on `Map` from
//     `TabClass::Set_Active` (`SIDEBAR.H:121`). `Map` is `MouseClass`
//     (`EXTERNS.H:125`), whose chain is `HelpClass : TabClass : SidebarClass`,
//     so the qualified call names a real base subobject.
//   * `SidebarClass::Flag_To_Redraw(bool)` -- reached only by the header's
//     inline `Redraw_Tab` (`TAB.H:52`); declared so that inline still parses.
//
// The display and dialog surface is not this unit's arithmetic. The shipped
// `SeenBuff` width query (`WIN32LIB/GBUFFER.H:244,535`), `Debug_Map`
// (`EXTERNS.H:61`), `Special.IsScrollMod` (`SPECIAL.H:227`), `Credits.AI`
// (`CREDITS.H:67`), `Override_Mouse_Shape` (`MOUSE.H:53`), `Queue_Options`
// (`FUNCTION.H:618`), `Hires_Retrieve` (`FUNCTION.H:385`), `CC_Draw_Shape`
// (`FUNCTION.H:360`) and `Fancy_Text_Print` (`FUNCTION.H:449`) are declared
// here and defined in `tabstub.cpp` as recorders, so the differential harness
// observes the shipped arguments without a screen.
//
// The shipped values are pinned:
//
//   * `KN_NONE` = 0 and `KN_LMOUSE` = `VK_LBUTTON` = 0x01
//     (`WIN32LIB/KEYBOARD.H:119,518,587`).
//   * `MOUSE_NORMAL` = the first `MouseType` enumerator (`DEFINES.H:1708-1710`).
//   * `WINDOW_MAIN` = 0 (`DEFINES.H:2056`) and `SHAPE_NORMAL` = 0x0000
//     (`WIN32LIB/SHAPE.H:66`).
//   * `TXT_TAB_BUTTON_CONTROLS` = 179 (`CONQUER.H:195`).
//   * `TBLACK` = 0 and the foreground printed is 11 (`WIN32LIB/WWSTD.H:203`).
//   * `TPF_GREEN12` = 0x0008, `TPF_CENTER` = 0x0100, `TPF_USE_GRAD_PAL` =
//     0x4000 (`DEFINES.H:1903,1910,1914`), so `Hilite_Tab` prints with 0x4108.
//   * `Eva_Width` is 80 * (width == 320 ? 1 : 2) and `Tab_Height` is 0
//     (`TAB.CPP:254-257`).
#ifndef TABSTUB_H
#define TABSTUB_H

#include <stddef.h>
#include <stdint.h>

/* `DEFINES.H:1708`'s `MouseType`, narrowed to the value `AI` passes. */
typedef enum MouseType : char {
	MOUSE_NORMAL = 0
} MouseType;

/* `DEFINES.H:1894`'s `TextPrintType`, narrowed to the flags this unit passes. */
typedef enum TextPrintType : unsigned short {
	TPF_GREEN12			= 0x0008,
	TPF_CENTER			= 0x0100,
	TPF_USE_GRAD_PAL	= 0x4000
} TextPrintType;

/* `DEFINES.H:1921-1923`, body verbatim; the shipped flags are combined with
** `|` even though the parameter is the enum. */
inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{return static_cast<TextPrintType>(static_cast<int>(a) | static_cast<int>(b));}

/* `WIN32LIB/SHAPE.H:66`'s `ShapeFlags_Type`. */
typedef unsigned short ShapeFlags_Type;
enum {
	SHAPE_NORMAL = 0x0000
};

/* `DEFINES.H:2055`'s `WindowNumberType`, narrowed to the value this unit passes. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN = 0
} WindowNumberType;

/* `WIN32LIB/KEYBOARD.H:119,587`'s `KeyNumType`, narrowed to the two values the
** tab reads or writes. `KN_LMOUSE` is `VK_LBUTTON` = 0x01. */
enum KeyNumType {
	KN_NONE = 0,
	KN_LMOUSE = 0x01
};

/* `WIN32LIB/WWSTD.H:203`'s `ColorType`'s first enumerator. */
#define TBLACK 0

/* `CONQUER.H:195`. */
#define TXT_TAB_BUTTON_CONTROLS 179

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the width query the
** tab reads. The body lives in `tabstub.cpp` as a recorder. */
class GraphicViewPortClass {
	public:
		int Get_Width(void);
};

/* `EXTERNS.H:361`. */
extern GraphicViewPortClass SeenBuff;

/* `EXTERNS.H:61`. */
extern bool Debug_Map;

/* `SPECIAL.H:227`'s special scroll modification bit. */
class SpecialClass {
	public:
		unsigned IsScrollMod:1;
};

/* `EXTERNS.H:135`. */
extern SpecialClass Special;

/* `WIN32LIB/MOUSE.H:53`, declared only. */
bool Override_Mouse_Shape(MouseType mouse, bool wwsmall);

/* `FUNCTION.H:618`, declared only. */
bool Queue_Options(void);

/* `FUNCTION.H:385`, declared only. */
void const * Hires_Retrieve(char * name);

/* `FUNCTION.H:360`, declared only. */
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags);

/* `FUNCTION.H:449`, declared only. */
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);

/* `CREDITS.H:57`'s `CreditClass`, narrowed to the reached `AI`. */
class CreditClass {
	public:
		void AI(void);
};

/* `SIDEBAR.H:41`'s `SidebarClass`, flattened to the reached closure. The
** shipped base carries sidebar geometry and a `PowerClass` chain; none of it
** is read or written by this unit, so the flattened layout is empty. */
class SidebarClass {
	public:
		SidebarClass(void);
		void One_Time(void);
		void AI(KeyNumType & input, int x, int y);
		void Draw_It(bool complete);
		bool Activate(int control);
		void Flag_To_Redraw(bool complete=false);
};

/* `EXTERNS.H:125`'s `MouseClass Map`, narrowed to its reached `SidebarClass`
** base; `Set_Active` names that base explicitly. */
extern SidebarClass Map;

#endif
