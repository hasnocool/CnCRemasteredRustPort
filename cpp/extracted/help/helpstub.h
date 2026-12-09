// The closure `help.cpp` needs from the Red Alert object model.
//
// `REDALERT/HELP.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 136 own live lines; it reaches
// `HelpClass` (the module), `TabClass` (its base), and
// `CDTimerClass<SystemTimerClass>` (the pop-up delay). `TabClass`'s own chain is
// `TabClass : SidebarClass : PowerClass : RadarClass : DisplayClass`; the
// reached members of that chain are flattened into `TabClass` below, the way
// `cpp/extracted/tab/tabstub.h` flattens `SidebarClass`.
//
// The reached base surface is exactly:
//
//   * `TabClass::Init_Clear`, `TabClass::AI`, `TabClass::Draw_It`,
//     `TabClass::Scroll_Map`, `TabClass::Set_Tactical_Position` -- called
//     qualified from the module (`HELP.CPP`).
//   * `TacticalCoord`, `TacPixelX`, `TacPixelY`, `TacLeptonWidth`,
//     `TacLeptonHeight` -- `DisplayClass` fields read unqualified through the
//     inheritance chain.
//   * `Refresh_Cells` and `Text_Overlap_List` -- `DisplayClass` methods reached
//     unqualified. The Red Alert spelling takes three arguments; the Tiberian
//     Dawn twin's fourth `lines` argument does not exist here.
//   * `TabClass` fields `Credits` and `IsToRedraw`, kept so the flattened
//     prefix starts with the shipped field order.
//
// The display, timer and string calls are not this unit's arithmetic. They are
// declared here and defined in `helpstub.cpp` as recorders, so the differential
// harness observes the shipped arguments without a screen.
//
// The shipped widths and values are pinned:
//
//   * `COORDINATE` is `unsigned long` (`DEFINES.H:1648`), 4 bytes on the Win32
//     target. Pinned to `uint32_t` rather than left as the host's 64-bit
//     `unsigned long`.
//   * `CELL` is `signed short` (`DEFINES.H:1649`); `LEPTON` is
//     `unsigned short` (`DEFINES.H:529`).
//   * `CDTimerClass::DelayTime` is `unsigned long`, 4 bytes on Win32; pinned to
//     `uint32_t`.
//   * `TXT_NONE` 0 (`CONQUER.H:16`), `REFRESH_EOL` 32767 (`DEFINES.H:518`),
//     `TIMER_SECOND` 60 and `HELP_DELAY` = `TIMER_SECOND*1`
//     (`DEFINES.H:3116`), `TPF_MAP` 0x0007 and `TPF_NOSHADOW` 0x0010
//     (`DEFINES.H:2861,2867`), `BLACK` 12 and `LTGREY` 14
//     (`WIN32LIB/wwstd.h:334,336`). `HELP_TEXT_COLOR` is 80 (`HELP.H:40`).
//   * `RESFACTOR` is 2 on the shipped `WIN32` build (`DEFINES.H:221-222`).
#ifndef HELPSTUB_H
#define HELPSTUB_H

#include <stddef.h>
#include <stdint.h>
/* `function.h` supplied these; the module keeps its `sprintf`/`memcpy`. */
#include <stdio.h>
#include <string.h>

/* `DEFINES.H:1648-1649` and `:529`; the Win32 widths, not the host's. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `CONQUER.H:16`. */
#define TXT_NONE 0

/* `DEFINES.H:518`. */
#define REFRESH_EOL 32767

/* `DEFINES.H:3116`'s `TIMER_SECOND`, and the class enum's `HELP_DELAY`. */
#define TIMER_SECOND 60

/* `DEFINES.H:221-222`: the shipped `WIN32` build scales UI distances by 2. */
#define RESFACTOR 2

/* `WIN32LIB/wwstd.h:334,336`'s `ColorType` entries the unit passes. */
#define BLACK 12
#define LTGREY 14

/* `DEFINES.H:2853`'s `TextPrintType`, narrowed to this unit's flags. */
typedef enum TextPrintType : unsigned short {
	TPF_MAP			= 0x0007,
	TPF_NOSHADOW	= 0x0010
} TextPrintType;

/* `DEFINES.H:2855-2859`, body verbatim. */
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

/* `FTIMER.H`'s tag classes. The frame clock is outside this unit's arithmetic;
** `SystemTimerClass` is only the template argument of `CDTimerClass`. */
class SystemTimerClass {
};

/* `FTIMER.H:460-491`'s `CDTimerClass<T>`, narrowed to the reached surface:
** construction, assignment from an integral count, and conversion back. The
** storage and those three bodies are the shipped ones (`FTIMER.H:517-560`);
** the frame-derived countdown is outside this unit, so `Value` answers the
** stored `DelayTime` unchanged. `unsigned long` is pinned to `uint32_t`. */
template<class T> class CDTimerClass {
	public:
		CDTimerClass(uint32_t set=0) : DelayTime(set) {};

		CDTimerClass & operator = (uint32_t set)
		{
			DelayTime = set;
			return(*this);
		}

		operator uint32_t(void) const {return(DelayTime);};
		uint32_t Value(void) const {return(DelayTime);};

		uint32_t DelayTime;
};

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the members the
** help drawing reaches. The bodies are recorders in `helpstub.cpp`. */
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

/* `CREDITS.H:57`'s `CreditClass`, only a field type here. */
class CreditClass {
};

/* `REDALERT/TAB.H:41`'s `TabClass` with the reached part of its chain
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

		/* `DISPLAY.H:70,76,77,216,217` -- `TacPixelX`/`TacPixelY` are the
		** display's own pixel origin. */
		COORDINATE TacticalCoord;
		LEPTON TacLeptonWidth;
		LEPTON TacLeptonHeight;
		int TacPixelX;
		int TacPixelY;

		/* `DISPLAY.H:155,185`. The Red Alert `Text_Overlap_List` takes three
		** arguments and is `const`. */
		void Refresh_Cells(CELL cell, short const *list);
		short const * Text_Overlap_List(char const * text, int x, int y) const;

		/* `TAB.H:56,65`'s reached fields. */
		CreditClass Credits;
		unsigned IsToRedraw;
};

/* `FUNCTION.H:299`. */
CELL Coord_Cell(COORDINATE coord);

/* `INLINE.H:96-99`, body verbatim (`ICON_PIXEL_W` 24, `ICON_LEPTON_W` 256). */
inline int Lepton_To_Pixel(LEPTON lepton)
{return (((int)(signed short)lepton * 24) + (256 / 2) - ((lepton < 0) ? (256 - 1) : 0)) / 256;}

/* `JSHELL.H:142-148`'s `min` template, narrowed to the reached `int`. */
template<class T> inline T min(T value1, T value2)
{return (value1 < value2) ? value1 : value2;}

/* `MP.H:71`'s shipped macro, used by `Set_Text`'s terminator write. */
#define ARRAY_SIZE(a)	(sizeof(a)/sizeof(a[0]))

/* `INLINE.H:921`'s text lookup; the body is a recorder in `helpstub.cpp`. */
char const * Text_String(int string);

/* `WIN32LIB/FONT.H:71`. */
unsigned int String_Pixel_Width(char const *string);

/* `FUNCTION.H:604,605`'s two renderer overloads; the bodies are recorders. */
void Plain_Text_Print(int text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);
void Plain_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...);

/* `WIN32LIB/MOUSE.H:120,121`. */
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

#endif
