// The closure `REDALERT/POWER.CPP` needs from the object model.
//
// `REDALERT/POWER.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py`: 189 own live
// lines (192 with the umbrella on), and the `*Class` set is `PowerClass` (the
// module's own class, `POWER.H`), `RadarClass` (its base), `GadgetClass` (the
// `PowerButtonClass` gadget base) and `PowerButtonClass` (the nested
// mouse-capture button). All are supplied here as a de-virtualised closure,
// the way `power_td`'s stub flattens the same chain for the Tiberian Dawn
// module:
//
//   * `RadarClass` is flattened into `PowerClass`'s base: the module calls
//     `RadarClass::Init_Clear`, `One_Time`, `Draw_It`, `AI` and
//     `Refresh_Cells` qualified, and `Flag_To_Redraw` unqualified -- a
//     `DisplayClass` member reached through the chain
//     `PowerClass : RadarClass : DisplayClass`. None of `RadarClass`'s fields
//     is read or written by this unit, so the base carries only those six
//     recorder methods.
//   * `GadgetClass` is narrowed to the constructor (`GADGET.CPP:95-113` shape:
//     store the rect and flags, sticky OR `LEFTPRESS|LEFTRELEASE`), the
//     `Action` pass-through and the static colour-scheme accessor
//     (`GADGET.H:157`, returning the process-wide `RemapControlType *`).
//   * `PowerButtonClass` is `POWER.H`'s nested class: 0x0x0x0 rect with the
//     `LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS` sticky flag set.
//   * `MFCD` is `EXTERNS.H:62`'s `MixFileClass<CCFileClass>`; the unit reaches
//     only the static `Retrieve(char const *)` (`MIXFILE.H:56`), so the
//     closure spells it as the de-virtualised `MFCD` class.
//   * `Map` is `MouseClass` (`EXTERNS.H:125`), whose chain is `MouseClass :
//     HelpClass : TabClass : SidebarClass : PowerClass : RadarClass :
//     DisplayClass`. The reached members are the `SidebarClass`
//     `IsSidebarActive` bit, `MouseClass`'s `Override_Mouse_Shape`
//     (`MOUSE.H:53`), `HelpClass`'s `Help_Text` (`HELP.H:55`) and
//     `DisplayClass`'s `FadingRed` remap table (`DISPLAY.H:112`).
//   * `HouseClass` is narrowed to `Power`, `Drain` (`HOUSE.H:346-347`) and
//     `Power_Fraction` (`HOUSE.H:471`, `HOUSE.CPP:4669-4680`: 0 when `Power`
//     is 0, `0x0100` when `Drain` is 0, else `(Power << 8) / Drain`).
//
// The display layer (`LogicPage`'s `Lock`/`Unlock`/`Fill_Rect`), the shape
// lookup (`MFCD::Retrieve`), the renderer (`CC_Draw_Shape`, 7-argument Red
// Alert spelling with the fading remap), `Bound` (`JSHELL.H:135`'s clamp) and
// `TICKS_PER_SECOND` (`DEFINES.H:3123`) are declared here and defined in
// `powerstub.cpp` as recorders, so the differential harness observes the
// shipped arguments without a screen.
//
// The shipped widths are pinned:
//
//   * `POWER.H`'s enum, outside `WIN32`: `POWER_X` = `10*ICON_PIXEL_W` = 240
//     (`DISPLAY.H:42`'s `ICON_PIXEL_W` 24), `POWER_Y` = 88+9 = 97,
//     `POWER_HEIGHT` = 80, `POWER_WIDTH` 8, `POWER_LINE_SPACE` 5,
//     `POWER_LINE_WIDTH` 3, `POWER_STEP_LEVEL` 100, `POWER_STEP_FACTOR` 5.
//   * `RESFACTOR` is 1 because `WIN32` is off (`DEFINES.H:222-226`).
//   * `TICKS_PER_SECOND` 15 (`DEFINES.H:3123`).
//   * `CELL` is `signed short` (`DEFINES.H:1649`); `KeyNumType` is an `int`
//     (`COMPAT.H:41`).
//   * `GadgetClass::FlagEnum`: `LEFTPRESS` 0x0001, `LEFTHELD` 0x0002,
//     `LEFTRELEASE` 0x0004, `LEFTUP` 0x0008, `RIGHTPRESS` 0x0010
//     (`GADGET.H:100-104`).
//   * `WindowNumberType`: `WINDOW_MAIN` 0, `WINDOW_CUSTOM` 6
//     (`DEFINES.H:2054-2063`, zero-based).
//   * `SHAPE_NORMAL` 0, `SHAPE_WIN_REL` 0x0010, `SHAPE_FADING` 0x0100
//     (`WIN32LIB/SHAPE.H:66-73`).
//   * `MOUSE_NORMAL` 0, the first `MouseType` enumerator (`DEFINES.H:1710`).
//   * `REFRESH_SIDEBAR` 32766 (`DEFINES.H:280`).
//   * `TXT_POWER_OUTPUT` 682 and `TXT_POWER_OUTPUT_LOW` 683
//     (`CONQUER.H:698-699`).
#ifndef POWERSTUB_H
#define POWERSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* The stub's boolean spellings, as the shipped unit uses them. */
#define TRUE 1
#define FALSE 0

/* `COMPAT.H:41`'s `KeyNumType` is an int. */
typedef int KeyNumType;

#define KN_NONE 0

/* `DEFINES.H:1649`. */
typedef short CELL;

/* `GADGET.H:100-104`'s `FlagEnum`, narrowed to the flag set the nested
** button's constructor passes. */
typedef enum GadgetClass_FlagEnum : unsigned {
	LEFTPRESS   = 0x0001,
	LEFTHELD    = 0x0002,
	LEFTRELEASE = 0x0004,
	LEFTUP      = 0x0008,
	RIGHTPRESS  = 0x0010
} GadgetClass_FlagEnum;

/* `DEFINES.H:1709-1710`'s `MouseType`, narrowed to the value `Action`
** passes. */
typedef enum MouseType : char {
	MOUSE_NORMAL = 0
} MouseType;

/* `DEFINES.H:2054-2063`'s `WindowNumberType`, narrowed to the one window the
** Red Alert power bar draws into. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN   = 0,
	WINDOW_CUSTOM = 6
} WindowNumberType;

/* `WIN32LIB/SHAPE.H:66-73`'s `ShapeFlags_Type`, narrowed to the flags the
** bar passes. */
typedef unsigned short ShapeFlags_Type;
#define SHAPE_NORMAL   0x0000
#define SHAPE_WIN_REL  0x0010
#define SHAPE_FADING   0x0100

/* `DEFINES.H:42`'s `ICON_PIXEL_W`. */
#define ICON_PIXEL_W 24

/* `DEFINES.H:222-226`: `WIN32` is off, so the resolution factor is 1. */
#define RESFACTOR 1

/* `DEFINES.H:3123`. */
#define TICKS_PER_SECOND 15

/* `DEFINES.H:2818-2823`: `CHEAT_KEYS` is off, so the bench probes are
** empty. */
#define BStart(a)
#define BEnd(a)

/* `DEFINES.H:280`. */
#define REFRESH_SIDEBAR 32766

/* `CONQUER.H:698-699`. */
#define TXT_POWER_OUTPUT      682
#define TXT_POWER_OUTPUT_LOW  683

/* `DEFINES.H:3498-3501`'s `RemapControlType`, narrowed to the field the unit
** reads. */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
} RemapControlType;

/* `WIN32LIB/GBUFFER.H:228`'s display surface, narrowed to the members the
** power bar reaches. The bodies are recorders. */
class GraphicViewPortClass {
	public:
		bool Lock(void);
		bool Unlock(void);
		void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `EXTERNS.H:365`. */
extern GraphicViewPortClass *LogicPage;

/* `HOUSE.H:346-347,471` and `HOUSE.CPP:4669-4680`, narrowed. */
class HouseClass {
	public:
		int Power;
		int Drain;
		int Power_Fraction(void) const;
};

/* `EXTERNS.H:197`. */
extern HouseClass *PlayerPtr;

/* `EXTERNS.H:62`'s `MixFileClass<CCFileClass>`, narrowed to the static
** lookup. The body is a recorder that remembers the pointer it handed out, so
** the draw recorder can tell which shape a later `CC_Draw_Shape` names. */
class MFCD {
	public:
		static void const * Retrieve(char const *filename);
};

/* `FUNCTION.H:547`: the 7-argument Red Alert spelling, fading remap
** included. */
void CC_Draw_Shape(void const *shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags,
	void const *fadingdata = 0);

/* `JSHELL.H:135`'s shipped clamp. */
int Bound(int original, int min, int max);

/* `GADGET.CPP:95-113`'s constructor body and `GADGET.CPP:351-363`'s base
** `Action`, de-virtualised; `Get_Color_Scheme` is `GADGET.H:157`'s static
** accessor. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);
		int Action(unsigned flags, KeyNumType & key);
		static RemapControlType * Get_Color_Scheme(void);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsSticky;
};

/* `RADAR.H:39`'s base, narrowed to the qualified calls the module makes and
** the `DisplayClass::Flag_To_Redraw` member reached unqualified through the
** `PowerClass : RadarClass : DisplayClass` chain. `RadarClass` carries no
** field this unit reads or writes, so the flattened layout is empty. */
class RadarClass {
	public:
		RadarClass(void);
		void One_Time(void);
		void Init_Clear(void);
		void Draw_It(bool complete=false);
		void AI(KeyNumType &input, int x, int y);
		void Refresh_Cells(CELL cell, short const *list);
		void Flag_To_Redraw(bool complete=false);
};

/* `MOUSE.H:53` / `HELP.H:55` / the reached `SidebarClass` bit, the
** `DisplayClass::FadingRed` remap table and the `RadarClass` fields of the
** `MouseClass Map` chain, flattened. */
class MouseClass {
	public:
		MouseClass(void);
		bool Override_Mouse_Shape(MouseType mouse, bool wwsmall=false);
		void Help_Text(int text, int x=-1, int y=-1, int color=2,
			bool quick=false, int cost=0);

		unsigned IsSidebarActive;

		static unsigned char FadingRed[256];
};

/* `EXTERNS.H:125`. */
extern MouseClass Map;

/* The differential recorders (`powerstub.cpp` for C++, the crate for Rust).
** They are observability, not shipped state. */
void CNC_Record_Base(int kind, int complete, int x, int y, int cell);
void CNC_Record_Redraw(int complete);
void CNC_Record_MouseShape(int mouse);
void CNC_Record_Help(int text, int x, int y, int color);
void CNC_Record_Action(unsigned flags, int key);
void CNC_Record_Retrieve(int which, int name);
void CNC_Record_Lock(int locked);
void CNC_Record_Unlock(void);
void CNC_Record_Draw(int which, int shapenum, int x, int y, int window,
	int flags, int fading);
void CNC_Record_Fill(int x1, int y1, int x2, int y2, int color);

#endif
