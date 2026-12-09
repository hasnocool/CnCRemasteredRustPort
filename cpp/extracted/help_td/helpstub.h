// The closure `help.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/HELP.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 131 own live lines; it reaches
// `HelpClass` (the module), `TabClass` (its base) and `CountDownTimerClass`
// (the pop-up delay). `TabClass`'s own chain is
// `TabClass : SidebarClass : PowerClass : RadarClass : DisplayClass`; the
// reached members of that chain are flattened into `TabClass` below, the way
// `tabstub.h` flattens `SidebarClass` for the sibling tab unit.
//
// The reached base surface is exactly:
//
//   * `TabClass::Init_Clear`, `TabClass::AI`, `TabClass::Draw_It`,
//     `TabClass::Scroll_Map`, `TabClass::Set_Tactical_Position` -- called
//     qualified from the module (`HELP.CPP`).
//   * `TacticalCoord`, `TacPixelX`, `TacPixelY`, `TacLeptonWidth`,
//     `TacLeptonHeight` -- `DisplayClass` fields (`DISPLAY.H:75,81,82,223,224`)
//     read unqualified by the module through the inheritance chain.
//   * `Refresh_Cells` (`DISPLAY.H:155`) and `Text_Overlap_List`
//     (`DISPLAY.H:188`) -- `DisplayClass` methods reached unqualified.
//   * `TabClass` fields: `Credits`, `IsToRedraw`, `Eva_Width`, `Tab_Height`
//     (`TAB.H`), kept so the flattened prefix has the shipped order and widths.
//
// The display, timer and string calls are not this unit's arithmetic. They are
// declared here and defined in `helpstub.cpp` as recorders, so the differential
// harness observes the shipped arguments without a screen.
//
// The shipped widths are pinned:
//
//   * `COORDINATE` is `unsigned long` (`DEFINES.H:1648`), 4 bytes on the Win32
//     target. Pinned to `uint32_t` rather than left as the host's 64-bit
//     `unsigned long`.
//   * `CELL` is `signed short` (`DEFINES.H:1649`).
//   * `CountDownTimerClass::Set/Start/Time` return `long`, 4 bytes on Win32;
//     pinned to `int32_t`.
//   * `TXT_NONE` 0 (`CONQUER.H:16`), `REFRESH_EOL` 32767 (`DEFINES.H:279`),
//     `TIMER_SECOND` 60 and `HELP_DELAY` = `TIMER_SECOND*1` (`DEFINES.H:2149`),
//     `TPF_MAP` 0x0007 and `TPF_NOSHADOW` 0x0010 (`DEFINES.H:1902,1906`),
//     `BLACK` 12 and `LTGREY` 14 (`WIN32LIB/WWSTD.H:203-218`).
#ifndef HELPSTUB_H
#define HELPSTUB_H

#include <stddef.h>
#include <stdint.h>
/* `function.h` supplied these; the module keeps its `sprintf`/`memcpy`. */
#include <stdio.h>
#include <string.h>

/* `DEFINES.H:1648-1649`; the Win32 widths, not the host's. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `DEFINES.H:279`. */
#define REFRESH_EOL 32767

/* `DEFINES.H:2149`'s `TIMER_SECOND`, and the class enum's `HELP_DELAY`. */
#define TIMER_SECOND 60

/* `WIN32LIB/WWSTD.H:203-218`'s `ColorType` entries the unit passes. */
#define BLACK 12
#define LTGREY 14

/* `DEFINES.H:1894`'s `TextPrintType`, narrowed to this unit's flags. */
typedef enum TextPrintType : unsigned short {
	TPF_MAP			= 0x0007,
	TPF_NOSHADOW	= 0x0010
} TextPrintType;

/* `DEFINES.H:1921-1923`, body verbatim. */
inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{return static_cast<TextPrintType>(static_cast<int>(a) | static_cast<int>(b));}

/* `WIN32LIB/KEYBOARD.H:119,587`'s `KeyNumType`, narrowed to the spellings the
** unit passes through. */
enum KeyNumType {
	KN_NONE = 0,
	KN_LMOUSE = 0x01
};

/* `DEFINES.H:2118`'s `DirType`, reached only as `Scroll_Map`'s parameter. */
enum DirType : unsigned char {
	DIR_N = 0
};

/* `WIN32LIB/TIMER.H:97`'s `CountDownTimerClass`, narrowed to the three
** reached members. `long` is 4 bytes on the Win32 target; it is pinned to
** `int32_t` here because it is 8 on this host. The bodies are recorders. */
class CountDownTimerClass {
	public:
		int32_t Set(int32_t set, int start=1);
		int32_t Start(void);
		int32_t Time(void);
};

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the members the
** help drawing reaches. The bodies are recorders. */
class GraphicViewPortClass {
	public:
		bool Lock(void);
		bool Unlock(void);
		void Draw_Rect(int sx, int sy, int dx, int dy, unsigned char color);
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` and `WIN32LIB/FONT.H:106`. */
extern GraphicViewPortClass *LogicPage;
extern char FontHeight;

/* `CREDITS.H:57`'s `CreditClass`, narrowed to the reached `AI`. */
class CreditClass {
	public:
		void AI(void);
};

/* `TIBERIANDAWN/TAB.H:38`'s `TabClass` with the reached part of its chain
** flattened in. `SidebarClass`/`PowerClass`/`RadarClass` carry no member this
** unit reads or writes directly, so only `DisplayClass`'s reached fields and
** methods appear. */
class TabClass {
	public:
		TabClass(void);
		void Init_Clear(void);
		void AI(KeyNumType &input, int x, int y);
		void Draw_It(bool complete=false);
		bool Scroll_Map(DirType facing, int &distance, bool really);
		void Set_Tactical_Position(COORDINATE coord);

		/* `DisplayClass` -- `DISPLAY.H:75,81,82,223,224`. */
		COORDINATE TacticalCoord;
		int TacPixelX;
		int TacPixelY;
		int TacLeptonWidth;
		int TacLeptonHeight;

		/* `DisplayClass` -- `DISPLAY.H:155,188`. */
		void Refresh_Cells(CELL cell, short const *list);
		short const * Text_Overlap_List(char const * text, int x, int y, int lines=1);

		/* `TAB.H`'s own reached fields. */
		CreditClass Credits;
		unsigned IsToRedraw;
		int Eva_Width;
		int Tab_Height;
};

/* `FUNCTION.H:201`. */
CELL Coord_Cell(COORDINATE coord);

/* `FUNCTION.H:770`, body verbatim (`ICON_PIXEL_W` 24, `ICON_LEPTON_W` 256,
** `DISPLAY.H:42,44`). */
inline int Lepton_To_Pixel(int lepton)
{return ((lepton * 24) + (256 / 2) - ((lepton < 0) ? (256 - 1) : 0)) / 256;}

/* `WIN32LIB/WWSTD.H:81`'s `MIN` template, narrowed to the reached `int`. */
inline int MIN(int a, int b) {return (a < b) ? a : b;}

/* `FUNCTION.H:774`'s text lookup; the body is a recorder. */
char const * Text_String(int string);

/* `WIN32LIB/FONT.H:71`. */
unsigned int String_Pixel_Width(char const *string);

/* `FUNCTION.H:444,448`'s two renderer overloads; the bodies are recorders. */
void Fancy_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);
void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);

/* `WIN32LIB/MOUSE.H:120`. */
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

#endif
