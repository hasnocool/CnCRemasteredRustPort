#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `scroll.cpp` needs from the object model.
//
// `REDALERT/SCROLL.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 24 own live lines, and the two
// `*Class` names it reaches are `ScrollClass` (the module) and `HelpClass` (its
// base). The third names are `CDTimerClass` and `SystemTimerClass`, the type
// of the module's static scroll counter.
//
// The base is de-virtualised here, the way `controlstub.h` de-virtualises
// `GadgetClass` and `checkboxstub.h` de-virtualises `ToggleClass`:
//
//   * `HelpClass` is the reachable surface: the default constructor and the
//     two members `scroll.cpp` calls, `AI` (`HELP.CPP:161-196`) and the
//     inherited `Init_IO` (`SIDEBAR.CPP:300-345`). The help/tab/sidebar bodies
//     are UI state outside this unit, so the two members are closure hooks
//     defined in `scrollstub.cpp` as recorders; the unit's own bodies are
//     translated unchanged.
//   * `CDTimerClass<SystemTimerClass>` is the type of the module's static
//     `Counter` (`SCROLL.H:53`, `FTIMER.H:460-491`). The live module only
//     assigns it -- `SCROLL.CPP:57` sets `SCROLL_DELAY` and `SCROLL.H:68`
//     resets it to 0 -- so the closure carries the shipped countdown storage
//     and the integral assignment/conversion surface, and nothing of the
//     frame clock.
//
// The shipped values are pinned:
//
//   * `SCROLL_DELAY` is 1 in the shipped Win32 build (`SCROLL.CPP:38-42`);
//     the non-Win32 spelling is 2. The harness compiles with `-DWIN32`.
//   * `IsAutoScroll` starts true and `Inertia` starts 0 (`SCROLL.CPP:57-59`).
//   * `Set_Autoscroll(-1)` toggles, any other value assigns, and it returns
//     the old flag (`SCROLL.CPP:238-255`).
#ifndef SCROLLSTUB_H
#define SCROLLSTUB_H

#include <stdint.h>

/* `KEY.H:534-650`'s `KeyNumType`; the AI signature forwards it by reference.
** The whole enum is an `int` on the shipped target; `KN_NONE` 0 and
** `KN_BUTTON` 0x8000 are the two values the wider input system relies on. */
typedef enum KeyNumType {
	KN_NONE = 0,
	KN_BUTTON = 0x8000
} KeyNumType;

/* `FTIMER.H`'s tag class for a no-op construction. */
struct NoInitClass {
};

/* `FTIMER.H`'s system clock tag. The module never reads the clock from the
** static counter, so the tag carries no state. */
class SystemTimerClass {
};

/* `FTIMER.H:460-491`'s `CDTimerClass<T>`, narrowed to the surface the live
** module reaches: construction, assignment from an integral count, and the
** conversion back. The storage is the shipped `DelayTime`; the frame-derived
** countdown is outside this unit. */
template<class T> class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0) : DelayTime(set) {};
		CDTimerClass(NoInitClass const &) : DelayTime(0) {};

		CDTimerClass & operator = (cnc_ulong set)
		{
			DelayTime = set;
			return(*this);
		}

		operator cnc_ulong(void) const {return(DelayTime);};
		cnc_ulong Value(void) const {return(DelayTime);};

		cnc_ulong DelayTime;
};

/* `HELP.H:42-56`'s base, flattened to the two reached members and the
** constructor. The bodies are closure recorders in `scrollstub.cpp`. */
class HelpClass {
	public:
		HelpClass(void) {};
		HelpClass(NoInitClass const &) {};

		virtual void AI(KeyNumType &input, int x, int y);
		virtual void Init_IO(void);
};

#endif
