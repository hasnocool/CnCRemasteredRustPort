// The closure `TIBERIANDAWN/POWER.CPP` needs from the object model.
//
// `TIBERIANDAWN/POWER.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with
// `tools/measure_units.py --defines shipped`: 187 own live lines, and the
// `*Class` set is `PowerClass` (the module's own class, `POWER.H`),
// `RadarClass` (its base), `GadgetClass` (the `PowerButtonClass` gadget base),
// `MixFileClass` (the mix-file lookup in `One_Time`) and `PowerButtonClass`
// (the nested mouse-capture button). All are supplied here as a
// de-virtualised closure, the way `tabstub.h` flattens the sidebar chain for
// the sibling tab unit and `specialstub.h` supplies the gadget list:
//
//   * `RadarClass` is flattened into `PowerClass`'s base: the module calls
//     `RadarClass::Init_Clear`, `One_Time`, `Draw_It`, `AI` and
//     `Refresh_Cells` qualified (`POWER.CPP`), and `Flag_To_Redraw`
//     unqualified -- a `DisplayClass` member reached through the chain
//     `PowerClass : RadarClass : DisplayClass`. None of `RadarClass`'s fields
//     is read or written by this unit, so the base carries only those five
//     recorder methods.
//   * `DisplayClass::Flag_To_Redraw` is reached unqualified and flattened in
//     as a `PowerClass` member.
//   * `GadgetClass` is narrowed to the constructor
//     (`GADGET.CPP:101-117` shape: store the rect and flags, sticky ORs in
//     `LEFTPRESS|LEFTRELEASE`) and the `Action` pass-through
//     (`PowerButtonClass::Action` ends with `GadgetClass::Action(flags, key)`).
//   * `PowerButtonClass` is `POWER.H`'s nested class: 0x00x0 rect with the
//     `LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS` sticky flag set
//     (`POWER.H`'s constructor initialiser) and the shipped `Action`.
//   * `MixFileClass` is narrowed to the static `Retrieve(char const *)`.
//   * `Map` is `MouseClass` (`EXTERNS.H:125`), whose chain is
//     `MouseClass : HelpClass : TabClass : SidebarClass : PowerClass :
//     RadarClass : DisplayClass`. The reached members of that chain are the
//     `SidebarClass` `IsSidebarActive` bit (`SIDEBAR.H:351`), the `RadarClass`
//     `RadWidth`/`RadY`/`RadHeight` fields (`RADAR.H:43-48`), `MouseClass`'s
//     `Override_Mouse_Shape` (`MOUSE.H:53`) and `HelpClass`'s `Help_Text`
//     (`HELP.H:55`).
//   * `HouseClass` is narrowed to `Power`, `Drain` (`HOUSE.H:346-347`) and
//     `Power_Fraction` (`HOUSE.H:471`, `HOUSE.CPP:4669-4680`: 0 when `Power`
//     is 0, `0x0100` when `Drain` is 0, else `Cardinal_To_Fixed(Drain, Power)`
//     -- the 8-bit fixed-point shift, `(Power << 8) / Drain`).
//
// The display layer (`SeenBuff`'s width/height queries, `LogicPage`'s
// `Lock`/`Unlock`), the shape lookup (`MixFileClass::Retrieve`,
// `Hires_Retrieve`), the renderer (`CC_Draw_Shape`), the clip window
// (`WindowList`), `Bound` (`JSHELL.H:135`'s clamp) and
// `Get_Resolution_Factor` (`CONQUER.CPP:4205`-based: `SeenBuff.Get_Width()
// == 320 ? 0 : 1`) are declared here and defined in `powerstub.cpp` as
// recorders, so the differential harness observes the shipped arguments
// without a screen.
//
// The shipped widths are pinned:
//
//   * `CELL` is `signed short` (`DEFINES.H:1649`); `KeyNumType` is an `int`
//     (`COMPAT.H:41`).
//   * `GadgetClass::FlagEnum`: `LEFTPRESS` 0x0001, `LEFTHELD` 0x0002,
//     `LEFTRELEASE` 0x0004, `LEFTUP` 0x0008, `RIGHTPRESS` 0x0010
//     (`GADGET.H:100-104`).
//   * `WindowNumberType`: `WINDOW_MAIN` 0, `WINDOW_CUSTOM` 6
//     (`DEFINES.H:2054-2063`, zero-based).
//   * `WindowIndexType`: `WINDOWX` 0, `WINDOWY` 1, `WINDOWWIDTH` 2,
//     `WINDOWHEIGHT` 3 (`WIN32LIB/WW_WIN.H:61-64`); `WindowList` is
//     `extern int [][8]` (`WW_WIN.H:72`).
//   * `SHAPE_WIN_REL` 0x0010 (`WIN32LIB/SHAPE.H:71`).
//   * `MOUSE_NORMAL` 0, the first `MouseType` enumerator (`DEFINES.H:1710`).
//   * `CC_GREEN` 3 -- the `GREEN` `ColorType` (`WIN32LIB/WWSTD.H:203-216`).
//   * `REFRESH_SIDEBAR` 32766 (`DEFINES.H:280`).
//   * `TXT_POWER_OUTPUT` 682 and `TXT_POWER_OUTPUT_LOW` 683
//     (`CONQUER.H:698-699`).
//   * `POWER_STEP_LEVEL` 100 and `POWER_STEP_FACTOR` 6 (`POWER.H`'s enum,
//     kept in the module header).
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

/* `DEFINES.H:2054-2063`'s `WindowNumberType`, narrowed to the two windows the
** power bar draws into. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN   = 0,
	WINDOW_CUSTOM = 6
} WindowNumberType;

/* `WIN32LIB/WW_WIN.H:60-66`'s `WindowIndexType`, narrowed to the four
** indexes `Draw_It` writes. */
typedef enum WindowIndexType {
	WINDOWX      = 0,
	WINDOWY      = 1,
	WINDOWWIDTH  = 2,
	WINDOWHEIGHT = 3
} WindowIndexType;

/* `WIN32LIB/SHAPE.H:66-71`'s `ShapeFlags_Type`, narrowed to the flag the
** bar passes. */
typedef unsigned short ShapeFlags_Type;
#define SHAPE_NORMAL   0x0000
#define SHAPE_WIN_REL  0x0010

/* `WIN32LIB/WWSTD.H:203-216`'s `ColorType`, narrowed to the entries the
** unit passes or the display layer defaults to. */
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
	WHITE
} ColorType;

/* `DEFINES.H:2810`: `CC_GREEN` is the `GREEN` color. */
#define CC_GREEN 3

/* `DEFINES.H:280`. */
#define REFRESH_SIDEBAR 32766

/* `CONQUER.H:698-699`. */
#define TXT_POWER_OUTPUT      682
#define TXT_POWER_OUTPUT_LOW  683

/* `WIN32LIB/GBUFFER.H:229`'s display surface, narrowed to the members the
** power bar reaches. The bodies are recorders. */
class GraphicViewPortClass {
	public:
		int Get_Width(void);
		int Get_Height(void);
		bool Lock(void);
		bool Unlock(void);
};

/* `EXTERNS.H:361` and `:365`. */
extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass *LogicPage;

/* `WIN32LIB/WW_WIN.H:72`. */
extern int WindowList[][8];

/* `HOUSE.H:346-347,471` and `HOUSE.CPP:4669-4680`, narrowed. */
class HouseClass {
	public:
		int Power;
		int Drain;
		int Power_Fraction(void) const;
};

/* `EXTERNS.H:197`. */
extern HouseClass *PlayerPtr;

/* `MIXFILE.H:55`'s static lookup, narrowed. The body is a recorder that
** also remembers the pointer it handed out, so the draw recorder can tell
** which shape a later `CC_Draw_Shape` names. */
class MixFileClass {
	public:
		static void const * Retrieve(char const *filename);
};

/* `FUNCTION.H:385`, declared only. */
void const * Hires_Retrieve(char *name);

/* `FUNCTION.H:360`, declared only. */
void CC_Draw_Shape(void const *shapefile, int shapenum, int x, int y,
	WindowNumberType window, ShapeFlags_Type flags);

/* `JSHELL.H:135`'s shipped clamp. */
int Bound(int original, int min, int max);

/* `FUNCTION.H:386`; `CONQUER.CPP:4205-4207`'s body verbatim over the
** `SeenBuff` recorder. */
int Get_Resolution_Factor(void);

/* `GADGET.CPP:95-113`'s constructor body verbatim (the `LinkClass` base
** fields are not part of this unit's reached closure: `PowerButton` is a
** static object this unit never links into a list), and the base
** `Action` (`GADGET.CPP:351-363`) de-virtualised to a recorder: its
** `IsToRepaint`/`Sticky_Process` side effects belong to the game's input
** dispatcher, not to this unit, so the shipped return value (`true` iff any
** flag is active) is what stays. */
class GadgetClass {
	public:
		GadgetClass(int x, int y, int w, int h, unsigned flags,
			int sticky=false);
		int Action(unsigned flags, KeyNumType & key);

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

/* `MOUSE.H:53` / `HELP.H:55` / the reached `SidebarClass` bit and
** `RadarClass` fields of the `MouseClass Map` chain
** (`MouseClass : HelpClass : TabClass : SidebarClass : PowerClass :
** RadarClass : DisplayClass`), flattened. */
class MouseClass {
	public:
		MouseClass(void);
		bool Override_Mouse_Shape(MouseType mouse, bool wwsmall=false);
		void Help_Text(int text, int x=-1, int y=-1, int color=LTGREY,
			bool quick=false, int cost=0);

		unsigned IsSidebarActive;

		int RadWidth;
		int RadY;
		int RadHeight;
};

/* `EXTERNS.H:125`. */
extern MouseClass Map;

/* The differential recorders (`powerstub.cpp` for C++, the crate for
** Rust). They are observability, not shipped state. */
void CNC_Record_Base(int kind, int complete, int x, int y, int cell);
void CNC_Record_Redraw(int complete);
void CNC_Record_MouseShape(int mouse);
void CNC_Record_Help(int text, int x, int y, int color);
void CNC_Record_Action(unsigned flags, int key);
void CNC_Record_Retrieve(int which, int name);
void CNC_Record_Lock(int locked);
void CNC_Record_Unlock(void);
void CNC_Record_Draw(int which, int shapenum, int x, int y, int window,
	int flags);
void CNC_Record_Window(int window, int index, int value);

/* The scripted power/drain source for the `AI` bounce scenarios: the
** harness sets the house's `Power`/`Drain` directly through `PlayerPtr`. */

#endif
