// The closure `stats.cpp` needs from the object model -- the Tiberian Dawn
// `TimerClass`.
//
// `TIBERIANDAWN/STATS.CPP` includes `function.h`, the umbrella that pulls in the
// whole game. Measured with `tools/measure_units.py --defines shipped`: the unit
// is **30 own live lines** and the only `*Class` name it reaches is
// `TimerClass` (the clock `Register_Game_Start_Time` and `Register_Game_End_Time`
// drive). The rest of the file is a `#if (0)` statistics packet builder, so the
// unit is four globals and two functions.
//
// The class is `WIN32LIB/TIMER.H`'s, narrowed to the members this unit can
// reach: the constructor, `Set`, `Start` and `Time` (`Stop` and `Reset` are not
// called here). The bodies are `WIN32LIB/TIMER.CPP`'s, de-virtualised into
// `statsstub.cpp`; only `Get_Ticks` is replaced, because the shipped one reads
// the timer-thread object (`WindowsTimer->Get_System_Tick_Count()`), which is
// not C++ in this build. The harness drives the two counters instead.
//
// **The width is pinned.** The shipped `long` is four bytes on Win32 and eight
// on this 64-bit host, so every timer value is `int32_t` here, and `stats.cpp`
// spells `GameEndTime` the same way.
#ifndef STATSSTUB_H
#define STATSSTUB_H

#include <stdint.h>
#include <stddef.h>

/* `WIN32LIB/DEFINES.H`'s BOOL, which on Win32 is the `int` windows.h typedef. */
typedef int BOOL;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

/* `windows.h`'s instance handle, as `STATS.CPP`'s `ProgramInstance` extern. */
typedef void *HINSTANCE;

/* `WIN32LIB/TIMER.H:57`'s clock selection. */
typedef enum BaseTimerEnum {
	BT_SYSTEM,			/* System timer (60 / second). */
	BT_USER				/* User controllable timer. */
} BaseTimerEnum;

/* `WIN32LIB/TIMER.H:64`'s clock, narrowed to the members this unit reaches. */
class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer=BT_SYSTEM, BOOL start=FALSE);
		~TimerClass(void){}

		int32_t Set(int32_t value, BOOL start=TRUE);
		int32_t Start(void);
		int32_t Time(void);

	protected:
		int32_t Started;			/* 0 == not paused. */
		int32_t Accumulated;		/* Total accumulated ticks. */

	private:
		BaseTimerEnum TickType;
		int32_t Get_Ticks(void);
};

/* `TIMERA.ASM`'s timer-thread state; the shipped constructor tests it. */
extern BOOL TimerSystemOn;

/* The harness's clock: the two counters `Get_Ticks` reads. */
extern int32_t StatsStubSystemTicks;
extern int32_t StatsStubUserTicks;

#endif
