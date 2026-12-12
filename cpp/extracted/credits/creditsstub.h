#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `REDALERT/CREDITS.CPP` needs from the object model -- the Red
// Alert copy.
//
// The shipped unit includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`: 78
// own live lines, and the `*Class` set is `CreditClass` (the module) and
// `HouseClass` (the player the credits are read from). The foreign name is
// reached through one member and is supplied here as a de-virtualised stub
// carrying exactly that member, the way `creditsstub.h` does for Tiberian
// Dawn.
//
// What the closure provides:
//
//   * `HouseClass::Available_Money` -- `HOUSE.CPP:1758-1762`: the shipped body
//     is `Validate(); return (Credits + Tiberium);`. `Validate` is the debug
//     integrity check (compiled out under the shipped `NDEBUG`), so the
//     reached arithmetic is the sum of the two long fields.
//   * `PlayerPtr` -- `CREDITS.H:39`'s default argument.
//   * `Scen.MissionTimer` -- `SCENARIO.H:92`'s
//     `CDTimerClass<FrameTimerClass>` flattened onto the members the unit
//     reaches (`FTIMER.H:460-476` + the inherited `BasicTimerClass<T>`:
//     the `Started` field the `Frame`-driven regulator advances). The `#if(0)`
//     reminder blocks in `Graphic_Logic` are compiled out under the shipped
//     defines, so only `Is_Active`, the conversion to `unsigned long` and the
//     truthiness of the conversion are reached (`CREDITS.CPP:122,212`).
//   * `Frame` -- `JSHELL.H:344`'s global the timer regulator reads.
//   * `Map.Flag_To_Redraw` -- `GSCREEN.H:68`'s virtual on the map screen; the
//     `Map` global is `EXTERNS.H:190`'s `MouseClass` in the release build.
//     Flattened to the one reached member.
//   * `SeenBuff.Get_Width` -- `EXTERNS.H:127`'s `GraphicViewPortClass` and
//     `GBUFFER.H:528-530`, which returns the `Width` field.
//   * `Sound_Effect` -- `FUNCTION.H:476`'s `(VocType, fixed volume, ...)`
//     overload; `VOC_MONEY_UP`/`VOC_MONEY_DOWN` are `DEFINES.H:3240-3241`
//     (82 and 83 in the shipped `VocType : short` sequence counted from
//     `VOC_NONE=-1`), and the volume is `fixed(1, 2)`'s raw `PRECISION`
//     scaling (`FIXED.H:81-97`, `FIXED.CPP`'s `fixed(int, int)`).
//   * `Fancy_Text_Print` -- `FUNCTION.H:601`'s varargs printer with the
//     `RemapControlType *` fore; the flags are `TPF_NOSHADOW` 0x0010,
//     `TPF_6PT_GRAD` 0x0006, `TPF_CENTER` 0x0100 and `TPF_BRIGHT_COLOR`
//     0x2000 (`DEFINES.H:2860-2874`), with the shipped `operator|`
//     (`DEFINES.H:2883`), and the fore is `&ColorRemaps[PCOLOR_GREY]`
//     (`EXTERNS.H:165`, `DEFINES.H:1234`).
//   * `TBLACK` -- `WIN32LIB/WWSTD.H:322`, the first `ColorType` enumerator, 0.
//   * `ABS` -- `WIN32LIB/WWSTD.H:121-124`; `max` -- `JSHELL.H:152-158`; both
//     shipped templates copied verbatim. `Bound` -- `JSHELL.H:173-178`'s
//     shipped clamp (no ordering swap: out-of-range `min`/`max` clamp in the
//     argument order given).
//   * `RESFACTOR` -- `DEFINES.H:222`, 2 under the shipped `WIN32`.
//   * `BStart`/`BEnd` -- `DEFINES.H:2822-2823`, empty under the shipped
//     `NDEBUG`, so the shipped body needs no bench stub.
#ifndef CREDITSSTUB_H
#define CREDITSSTUB_H

#include <stddef.h>

/* `WWSTD.H:2807`'s empty initialiser tag (`CREDITS.H:48` uses it). */
class NoInitClass {
};

/* `WIN32LIB/WWSTD.H:318-340`'s `ColorType`, complete so the numbering is the
** shipped one: `TBLACK` is 0, `BLUE` is 11, `BLACK` is 12. */
typedef enum : unsigned short {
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

/* `DEFINES.H:2853`'s `TextPrintType`, narrowed to the four flags the credit
** display passes, with the shipped `operator|` (`DEFINES.H:2883`). */
typedef enum TextPrintType : unsigned short {
	TPF_6PT_GRAD		= 0x0006,
	TPF_NOSHADOW		= 0x0010,
	TPF_CENTER		= 0x0100,
	TPF_BRIGHT_COLOR	= 0x2000
} TextPrintType;

inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{
	return static_cast<TextPrintType>(static_cast<int>(a) | static_cast<int>(b));
}

/* `DEFINES.H:3240-3241`: the two money samples, sequential from
** `VOC_NONE=-1` (`DEFINES.H:3175`). */
typedef enum VocType : short {
	VOC_NONE = -1,
	VOC_MONEY_UP = 82,
	VOC_MONEY_DOWN = 83
} VocType;

/* `FIXED.H:81-97`'s `fixed`, narrowed to the raw bits the one constructor
** produces and the two-argument call `CREDITS.CPP:97` makes. */
class fixed {
	public:
		fixed(int numerator, int denominator);

		unsigned int Raw;
};

/* `FIXED.CPP`'s `fixed(int numerator, int denominator)`, with the shipped
** `PRECISION = 1 << 16` (`FIXED.H:83`). */
inline fixed::fixed(int numerator, int denominator)
{
	if (denominator == 0) {
		Raw = 0U;
	} else {
		Raw = (unsigned int)(((unsigned long long)numerator * (1 << 16)) / denominator);
	}
}

/* `WIN32LIB/WWSTD.H:118-124`: the shipped `ABS` template, verbatim. */
#ifdef ABS
#undef ABS
#endif
template<class T> T ABS(T a)
{
	return (a < 0) ? -a : a;
}

/* `JSHELL.H:152-158`: the shipped `max` template, verbatim. */
template<class T> inline T max(T value1, T value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}

/* `JSHELL.H:173-178` + `:179`: the shipped clamp, no ordering swap. */
int Bound(int original, int min, int max);

/* `FUNCTION.H:476`: the `(VocType, fixed volume, ...)` overload. */
int Sound_Effect(VocType voc, fixed volume);

/* `DEFINES.H:3498-3512`'s colour scheme, fields and widths verbatim. The
** module only takes `&ColorRemaps[PCOLOR_GREY]`'s address. */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char RemapTable[256];
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;

/* `DEFINES.H:1229-1245`'s `PlayerColorType`; `PCOLOR_GREY` is the seventh
** enumerator after `PCOLOR_NONE=-1` (`DEFINES.H:1234`). */
typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,
	PCOLOR_COUNT,
	PCOLOR_FIRST=0,
	PCOLOR_LAST=PCOLOR_COUNT-1
} PlayerColorType;

/* `EXTERNS.H:165`: the scheme table; only `&ColorRemaps[PCOLOR_GREY]` is
** taken. */
extern RemapControlType ColorRemaps[PCOLOR_COUNT];

/* `FUNCTION.H:601`'s string printer, narrowed to the one live call
** (`CREDITS.CPP:116-118`): the shipped declaration is varargs, but the only
** call this closure reaches passes exactly one trailing value. */
void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, cnc_long value);

/* `EXTERNS.H:127` and `GBUFFER.H:528-530`: the seen page, narrowed to the one
** accessor this unit reaches. */
class GraphicViewPortClass {
	public:
		int Get_Width(void);

		int Width;
};

extern GraphicViewPortClass SeenBuff;

/* `JSHELL.H:344`: the frame counter the timer regulator reads. */
extern cnc_long Frame;

/* `FTIMER.H:460-476`'s `CDTimerClass<FrameTimerClass>`, flattened onto the
** reached members with the inherited `BasicTimerClass<T>`'s `Frame`-driven
** regulator inlined (`FTIMER.H:101-122`, `JSHELL.H:342-347`):
** `BasicTimerClass<T>::Value()` is `Timer()-Started`, i.e. `Frame-Started`. */
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0) :
			Started(Frame),
			DelayTime(set),
			WasStarted(false)
		{
		}

		/* `FTIMER.H:556-567`, with the regulator's value inlined. */
		cnc_ulong Value(void) const
		{
			cnc_ulong remain = DelayTime;
			if (Started != 0xFFFFFFFFU) {
				cnc_ulong value = (cnc_ulong)Frame - Started;
				if (value < remain) {
					return(remain - value);
				} else {
					return(0);
				}
			}
			return(remain);
		}

		/* `FTIMER.H`'s `CDTimerClass<T>::operator unsigned long`, the same
		** body as `Value`. */
		operator cnc_ulong(void) const
		{
			return(Value());
		}

		/* `FTIMER.H:634-637`, verbatim. */
		bool Is_Active(void) const
		{
			return(Started != 0xFFFFFFFFU);
		}

		cnc_ulong Started;
		cnc_ulong DelayTime;
		bool WasStarted;
};

/* `SCENARIO.H:46-92`, flattened to the one member the unit reaches. */
class ScenarioClass {
	public:
		CDTimerClass MissionTimer;
};

/* `EXTERNS.H:164`: the scenario global. */
extern ScenarioClass Scen;

/* `GSCREEN.H:68`'s `Flag_To_Redraw` on the release build's map screen
** (`EXTERNS.H:190`'s `MouseClass`, flattened to the one reached member). */
class MouseClass {
	public:
		void Flag_To_Redraw(bool complete=false);
};

/* `EXTERNS.H:190`: the map screen global. */
extern MouseClass Map;

/* `CREDITS.H:39`'s default `PlayerPtr` and the one `HouseClass` member the
** unit reaches (`HOUSE.CPP:1758-1762`). */
class HouseClass {
	public:
		/* `HOUSE.CPP:1758-1762`, with the release build's no-op `Validate`
		** left out: `return (Credits + Tiberium);`. */
		cnc_long Available_Money(void) const
		{
			return (Credits + Tiberium);
		}

		cnc_long Tiberium;
		cnc_long Credits;
};

extern HouseClass *PlayerPtr;

/* `DEFINES.H:222`: the resolution multiplier under the shipped `WIN32`. */
#define RESFACTOR	2

/* `DEFINES.H:3123`: the mission timer's seconds-per-tick. */
#define TICKS_PER_SECOND	15

/* `DEFINES.H:2822-2823`: the bench macros are empty under the shipped
** `NDEBUG`. */
#define BStart(a)
#define BEnd(a)

#endif
