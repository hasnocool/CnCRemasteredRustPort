#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `tab.cpp` needs from the Red Alert object model.
//
// `REDALERT/TAB.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 90 own live lines; the `*Class`
// names it reaches are `TabClass` (the module), `SidebarClass` (its base) and
// `RawFileClass` (the unused `tabs.shp` local in `One_Time`). The base is
// de-virtualised here, the way `tabstub.h` does for the Tiberian Dawn copy:
// every reached base member is declared non-virtual, so the translator can
// flatten it.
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
//   * `SidebarClass::Flag_To_Redraw(bool)` -- reached by the header's inline
//     `Redraw_Tab` (`TAB.H:54`) and by `Flash_Money` (`TAB.CPP:316`).
//
// The display, dialog and clock surface is not this unit's arithmetic. The
// shipped `SeenBuff` width query (`WIN32LIB/GBUFFER.H:244,535`), `Debug_Map`
// (`EXTERNS.H:61`), `Scen.MissionTimer` (`SCENARIO.H`), `Rule.TimerWarning`
// (`RULES.H:638`), `Map.MoneyFlashTimer`/`Map.FlasherTimer` (the `TabClass`
// members `Map` reaches through `HelpClass`), `Credits.AI` (`CREDITS.H:67`),
// `Override_Mouse_Shape` (`MOUSE.H:54`), `Queue_Options` (`FUNCTION.H:859`),
// `CC_Draw_Shape` (`FUNCTION.H:547`), `Fancy_Text_Print` (`FUNCTION.H:602`),
// `MFCD::Retrieve` (`MIXFILE.H:56`) and the `tabs.shp` `RawFileClass` local
// (`RAWFILE.H:143`) are declared here and defined in `tabstub.cpp` as
// recorders, so the differential harness observes the shipped arguments
// without a screen.
//
// The shipped values are pinned:
//
//   * `KN_NONE` = 0 and `KN_LMOUSE` = `KA_LMOUSE` = `VK_LBUTTON |
//     WWKEY_VK_BIT` = 0x1001 (`WIN32LIB/KEYBOARD.H:119,518,587`,
//     `:42`).
//   * `MOUSE_NORMAL` = the first `MouseType` enumerator
//     (`DEFINES.H:2590-2592`).
//   * `WINDOW_MAIN` = 0 (`DEFINES.H:3015-3016`) and `SHAPE_NORMAL` = 0x0000
//     (`WIN32LIB/SHAPE.H:65`).
//   * `TXT_TAB_BUTTON_CONTROLS` = 142 and `TXT_TAB_SIDEBAR` = 141
//     (`CONQUER.H:157-158`).
//   * `TBLACK` = the first `ColorType` enumerator = 0
//     (`WIN32LIB/wwstd.h:322`).
//   * `TPF_METAL12` = 0x0008, `TPF_CENTER` = 0x0100, `TPF_USE_GRAD_PAL` =
//     0x4000 (`DEFINES.H:2862,2871,2875`), so `Hilite_Tab` prints with 0x4108.
//   * `RESFACTOR` = 2 on `WIN32` (`DEFINES.H:221-222`) and
//     `TICKS_PER_MINUTE` = `TICKS_PER_SECOND * 60` = 900 (`DEFINES.H:3123-3124`).
#ifndef TABSTUB_H
#define TABSTUB_H

#include <stddef.h>
#include <stdint.h>

/* `DEFINES.H:2590`'s `MouseType`, narrowed to the value `AI` passes. */
typedef enum MouseType : unsigned char {
	MOUSE_NORMAL = 0
} MouseType;

/* `DEFINES.H:2853`'s `TextPrintType`, narrowed to the flags this unit passes. */
typedef enum TextPrintType : unsigned short {
	TPF_METAL12			= 0x0008,
	TPF_CENTER			= 0x0100,
	TPF_USE_GRAD_PAL	= 0x4000
} TextPrintType;

/* `DEFINES.H:2855-2859`, body verbatim; the shipped flags are combined with
** `|` even though the parameter is the enum. */
inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{return static_cast<TextPrintType>(static_cast<int>(a) | static_cast<int>(b));}

/* `WIN32LIB/SHAPE.H:65`'s `ShapeFlags_Type`. */
typedef unsigned short ShapeFlags_Type;
enum {
	SHAPE_NORMAL = 0x0000
};

/* `DEFINES.H:3015`'s `WindowNumberType`, narrowed to the value this unit
** passes. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN = 0
} WindowNumberType;

/* `WIN32LIB/KEYBOARD.H:530,587`'s `KeyNumType`, narrowed to the two values the
** tab reads or writes. `KN_LMOUSE` is `KA_LMOUSE` = `VK_LBUTTON` = 0x01 with
** `WWKEY_VK_BIT` = 0x1000 set, so 0x1001. */
enum KeyNumType {
	KN_NONE = 0,
	KN_LMOUSE = 0x1001
};

/* `WIN32LIB/wwstd.h:321-322`'s `ColorType`, first enumerator. */
#define TBLACK 0

/* `CONQUER.H:157-158`. */
#define TXT_TAB_SIDEBAR 141
#define TXT_TAB_BUTTON_CONTROLS 142

/* `DEFINES.H:221-222` under the shipped `WIN32` define, and
** `DEFINES.H:3123-3124`. */
#define RESFACTOR 2
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* `DEFINES.H:3498-3512`'s `RemapControlType`, narrowed to the `Color` byte
** `Hilite_Tab` writes and `Fancy_Text_Print` reads. */
typedef struct RemapControlType
{
	unsigned char Color;
} RemapControlType;

/* `EXTERNS.H:166`. */
extern RemapControlType MetalScheme;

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

/* `RAWFILE.H:143`'s constructor, declared only; the `One_Time` local is
** recorded rather than opened. */
class RawFileClass {
	public:
		RawFileClass(char const * filename);
};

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

/* `EXTERNS.H:135`'s `MouseClass Map`, narrowed to its reached `SidebarClass`
** base plus the two counter values `Draw_Credits_Tab` reads. `Set_Active`
** names the base explicitly. */
class MouseClass : public SidebarClass {
	public:
		cnc_ulong MoneyFlashTimer;
		cnc_ulong FlasherTimer;
};

extern MouseClass Map;

/* `FTIMER.H:460`'s `CDTimerClass<FrameTimerClass>`, narrowed to the two
** observations `Draw_Credits_Tab` makes. The tick source and countdown
** storage are outside this unit's closure, so the class carries no state
** here; the values are harness inputs. */
class MissionTimerClass {
	public:
		bool Is_Active(void) const;
		operator cnc_ulong(void) const;
};

/* `SCENARIO.H`'s `Scen`, narrowed to the countdown timer. */
class ScenarioClass {
	public:
		MissionTimerClass MissionTimer;
};

extern ScenarioClass Scen;

/* `RULES.H:638`'s `TimerWarning`. The shipped `fixed` is a 16.16 rational;
** the unit only multiplies it by an integer tick count, so the closure keeps
** its whole-tick value as an `int` and pins the shipped default 2
** (`RULES.CPP:204`). */
class RulesClass {
	public:
		int TimerWarning;
};

extern RulesClass Rule;

/* `MIXFILE.H:41,56`'s `MixFileClass<CCFileClass>` (`MFCD`,
** `EXTERNS.H:62`), narrowed to the static retrieval the tab needs. */
class MFCD {
	public:
		static void const * Retrieve(char const * filename);
};

/* `WIN32LIB/MOUSE.H:54`, declared only. */
bool Override_Mouse_Shape(MouseType mouse, bool wsmall);

/* `FUNCTION.H:859`, declared only. */
bool Queue_Options(void);

/* `FUNCTION.H:547`, narrowed to the first six arguments (the rest default). */
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags);

/* `FUNCTION.H:602`, declared only. */
void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore,
	unsigned back, TextPrintType flag, ...);

#endif
