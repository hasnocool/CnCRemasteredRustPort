#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `TIBERIANDAWN/CREDITS.CPP` needs from the object model.
//
// The shipped unit includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`:
// 58 own live lines, and the `*Class` set is `CreditClass` (the module),
// `HouseClass` (the player the credits are read from) and `TabClass` (the tab
// the display is drawn into). The two foreign names are display/data names,
// not an opaque object model: each is reached through one member, and each is
// supplied here as a de-virtualised stub carrying exactly that member.
//
// What the closure provides:
//
//   * `HouseClass::Available_Money` -- `HOUSE.CPP:1748-1752`: the shipped body
//     is `Validate(); return (Tiberium + Credits);`. `Validate` is the debug
//     integrity check (`ABSTRACT.CPP`, compiled out of the release build), so
//     the reached arithmetic is the sum of the two long fields.
//   * `PlayerPtr` -- `CREDITS.H:39`'s default argument.
//   * `TabClass::Draw_Credits_Tab` -- `TAB.CPP:132-135`, a display call.
//   * `Map.Flag_To_Redraw` -- `GSCREEN.H:67`'s virtual on the map screen; the
//     `Map` global is `EXTERNS.H:123/125` (`MapEditClass` / `MouseClass`,
//     both display screens). Flattened to the one reached member.
//   * `SeenBuff.Get_Width` -- `EXTERNS.H:361`'s `GraphicViewPortClass` and
//     `GBUFFER.H:244,535-538`, which returns the `Width` field.
//   * `Get_Resolution_Factor` -- `CONQUER.CPP:4205-4208`, verbatim body:
//     `return ((SeenBuff.Get_Width() == 320) ? 0 : 1);`.
//   * `Sound_Effect` -- `FUNCTION.H:323`'s `(VocType, VolType, ...)` overload;
//     `VOC_UP`/`VOC_DOWN` are `DEFINES.H:2262-2263` (69 and 70 in the shipped
//     `VocType : char` sequence, counted from `VOC_NONE=-1`), `VOL_1` is
//     `DEFINES.H:637` (0x19).
//   * `Fancy_Text_Print` -- `FUNCTION.H:448`'s varargs printer; the flags are
//     `TPF_GREEN12_GRAD` 0x0009, `TPF_CENTER` 0x0100 and `TPF_USE_GRAD_PAL`
//     0x4000 (`DEFINES.H:1904,1910,1914`), with the shipped `operator|`
//     (`DEFINES.H:1921-1922`) so the call site compiles unchanged.
//   * `TBLACK` -- `WIN32LIB/WWSTD.H:203`, the first `ColorType` enumerator, 0.
//     The literal `11` beside it is the shipped `BLUE` enumerator.
//   * `MAX`/`ABS` -- `WIN32LIB/WWSTD.H:70-95`'s shipped templates, copied
//     verbatim; `Bound` -- `JSHELL.H:188`'s `int Bound(int, int, int)`.
//
// The display calls are declared here and defined in `creditsstub.cpp` as
// recorders, so the differential harness observes the shipped arguments
// without a screen.
#ifndef CREDITSSTUB_H
#define CREDITSSTUB_H

#include <stddef.h>

/* `WIN32LIB/WWSTD.H:203-219`'s `ColorType`, complete so the numbering is the
** shipped one: `TBLACK` is 0, `BLACK` is 12. */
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

/* `DEFINES.H:1893-1915`'s `TextPrintType`, narrowed to the three flags the
** credit display passes, with the shipped `operator|` (`:1921-1922`). */
typedef enum TextPrintType : unsigned short {
	TPF_GREEN12_GRAD	= 0x0009,
	TPF_CENTER		= 0x0100,
	TPF_USE_GRAD_PAL	= 0x4000
} TextPrintType;

inline TextPrintType operator|(TextPrintType a, TextPrintType b)
{
	return static_cast<TextPrintType>(static_cast<int>(a) | static_cast<int>(b));
}

/* `DEFINES.H:632-648`'s `VolType : unsigned char`; `VOL_1` is 0x19. */
typedef enum VolType : unsigned char {
	VOL_OFF = 0,
	VOL_0 = VOL_OFF,
	VOL_1 = 0x19
} VolType;

/* `DEFINES.H:2182-2263`'s `VocType : char`. `VOC_NONE` is -1 and the list is
** sequential, so the shipped `VOC_UP`/`VOC_DOWN` are 69 and 70. */
typedef enum VocType : char {
	VOC_NONE = -1,
	VOC_UP = 69,
	VOC_DOWN = 70
} VocType;

/* `WIN32LIB/WWSTD.H:70-95`: the shipped `ABS`/`MAX` templates, verbatim. */
#ifdef ABS
#undef ABS
#endif
template<class T> T ABS(T a)
{
	return (a < 0) ? -a : a;
}

#ifdef MAX
#undef MAX
#endif
template<class T> T MAX(T a, T b)
{
	return (b > a) ? b : a;
}

/* `JSHELL.H:188`: clamps `original` into the ordered `[min, max]`. */
int Bound(int original, int min, int max);

/* `FUNCTION.H:323`: the `(VocType, VolType, ...)` overload. */
int Sound_Effect(VocType voc, VolType volume, int variation=1, signed short panvalue=0);

/* `FUNCTION.H:448`: the string printer, varargs because the call passes the
** credit value after the flags. */
void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore, unsigned back, TextPrintType flag, ...);

/* `EXTERNS.H:361` and `GBUFFER.H:229-244`: the seen page, narrowed to the one
** accessor this unit reaches. */
class GraphicViewPortClass {
	public:
		int Get_Width(void) const;

		int Width;
};

extern GraphicViewPortClass SeenBuff;

/* `CONQUER.CPP:4205-4208`, declared only; the body is shipped display logic. */
int Get_Resolution_Factor(void);

/* `CREDITS.H:39`'s default `PlayerPtr` and the one `HouseClass` member the
** unit reaches (`HOUSE.CPP:1748-1752`). */
class HouseClass {
	public:
		/* `HOUSE.CPP:1748-1752`, with the release build's no-op `Validate`
		** left out: `return (Tiberium + Credits);`. */
		cnc_long Available_Money(void) const
		{
			return (Tiberium + Credits);
		}

		cnc_long Tiberium;
		cnc_long Credits;
};

extern HouseClass *PlayerPtr;

/* `GSCREEN.H:67`'s `Flag_To_Redraw`, flattened to the one reached member. */
class DisplayClass {
	public:
		void Flag_To_Redraw(bool complete=false);
};

/* `EXTERNS.H:123/125`: the map screen global. */
extern DisplayClass Map;

/* `TAB.H:50`, flattened to the one reached static. */
class TabClass {
	public:
		static void Draw_Credits_Tab(void);
};

#endif
