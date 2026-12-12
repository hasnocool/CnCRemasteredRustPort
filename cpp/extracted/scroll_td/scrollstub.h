#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `scroll.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/SCROLL.CPP` includes `function.h`, the umbrella that pulls in
// the whole game. Measured: the unit is 25 own live lines -- the static
// counter definition, the constructor, `AI`, `Set_Autoscroll` and the inline
// `Init_IO` -- and the three `*Class` names it reaches are `ScrollClass` (the
// module), `HelpClass` (its base) and `CountDownTimerClass` (the type of the
// static counter).
//
// The base and the clock are de-virtualised here the way `controlstub.h`
// de-virtualises `GadgetClass`:
//
//   * `HelpClass` is `HELP.H:40-129`'s surface, narrowed to the members
//     `scroll.cpp` reaches: the default constructor, `AI` (`HELP.CPP:158-...`)
//     and the inherited `Init_IO`. `ScrollClass::Init_IO` resets the counter
//     and then calls it (`SCROLL.H:74`). The help/tab/sidebar bodies are UI
//     state outside this unit, so they are closure recorders in
//     `scrollstub.cpp`.
//   * `ScrollClass` also overrides `Code_Pointers`/`Decode_Pointers`
//     (`IOMAP.CPP:569-596`), whose shipped bodies only chain to the base.
//     Their definitions live in `scrollstub.cpp` so the vtable is complete.
//   * `CountDownTimerClass` is `WIN32LIB/TIMER.H:97-116` over
//     `TimerClass` (`TIMER.H:64-88`), transcribed with the shipped bodies from
//     `WIN32LIB/TIMER.CPP:63-215` and `TIMERDWN.CPP:63-140`. The tick source
//     is the harness's writable knob, the same seam `connectstub.h` uses for
//     `TickCount`.
//
// The shipped values are pinned:
//
//   * `SCROLL_DELAY` is the unconditional **1** (`SCROLL.CPP:41`).
//   * The constructor starts autoscroll on, arms the static counter with
//     `Counter.Set(SCROLL_DELAY)`, clears `Inertia`, and then calls
//     `Counter.Start()` (`SCROLL.CPP:60-66`).
//   * `Init_IO` resets the counter with `Counter.Set(0)` before the base call
//     (`SCROLL.H:74`).
//   * `Set_Autoscroll(-1)` toggles, any other value assigns, and the old flag
//     is returned (`SCROLL.CPP:238-252`).
#ifndef SCROLLSTUB_H
#define SCROLLSTUB_H

#include <stdint.h>

/* `WIN32LIB/KEYBOARD.H:530,655`'s key encoding; the AI signature forwards it
** by reference. The whole enum is an `int` on the shipped target. */
typedef enum KeyNumType {
	KN_NONE   = 0,
	KN_BUTTON = 0x8000
} KeyNumType;

/* `WIN32LIB/TIMER.H:59-62`. */
typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

/* The harness's clock source; `TimerClass::Get_Ticks` reads it, exactly as
** the shipped class reads `WindowsTimer`. Defined in `scrollstub.cpp`. */
extern cnc_long CountDownStubTicks;
extern int TimerSystemOn;

/* `WIN32LIB/TIMER.H:64-88`, bodies from `TIMER.CPP`. */
class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer=BT_SYSTEM, int start=0);

		cnc_long Set(cnc_long value, int start=1);
		cnc_long Stop(void);
		cnc_long Start(void);
		cnc_long Reset(int start=1);
		cnc_long Time(void);

	protected:
		cnc_long Started;
		cnc_long Accumulated;
		BaseTimerEnum TickType;
		cnc_long Get_Ticks(void);
};

/* `WIN32LIB/TIMER.H:97-116`, bodies from `TIMERDWN.CPP` / `TIMER.CPP`. */
class CountDownTimerClass : private TimerClass {
	public:
		CountDownTimerClass(BaseTimerEnum timer=BT_SYSTEM, int on=0);

		cnc_long Set(cnc_long set, int start=1);
		cnc_long Reset(int start=1);
		cnc_long Stop(void);
		cnc_long Start(void);
		cnc_long Time(void);

		/* Exposed so the harness can read the shipped storage. */
		cnc_long DelayTime;
};

/* `HELP.H:40-129`'s base, flattened to the reached members. The bodies are
** closure recorders in `scrollstub.cpp`. */
class HelpClass {
	public:
		HelpClass(void) {}

		virtual void AI(KeyNumType &input, int x, int y);
		virtual void Init_IO(void);
		virtual void Code_Pointers(void);
		virtual void Decode_Pointers(void);
};

/* `IOMAP.CPP:569-596`'s two ScrollClass overrides are defined in
** `scrollstub.cpp`, where `ScrollClass` is complete. */

#endif
