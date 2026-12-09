// `TimerClass`'s shipped bodies, de-virtualised out of `WIN32LIB/TIMER.CPP`.
//
// `STATS.CPP` defines `TimerClass GameTimer;` and drives it through `Set` and
// `Time`. The class lives in `WIN32LIB/TIMER.H`; its bodies are in
// `WIN32LIB/TIMER.CPP`, outside this unit. They are copied here verbatim, with
// one substitution: `Get_Ticks` reads the timer-thread object in the shipped
// code (`WindowsTimer->Get_System_Tick_Count()`), which is not available as
// C++, so it reads the harness's two counters instead. Every other line is the
// shipped arithmetic.
#include "statstub.h"

// The timer thread's "system is running" flag, defined in `TIMERA.ASM`. The
// unit's globals are constructed before the timer system starts, so the shipped
// constructor's `if (on && TimerSystemOn) Start();` cannot fire for `GameTimer`.
BOOL TimerSystemOn = FALSE;

// The harness's clock. The differential test sets both sides to the same
// values before every step.
int32_t StatsStubSystemTicks = 0;
int32_t StatsStubUserTicks = 0;

TimerClass::TimerClass(BaseTimerEnum timer, BOOL start)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;

	if (start && TimerSystemOn) {
		Start();
	}
}

int32_t TimerClass::Get_Ticks(void)
{
	switch (TickType) {
		case BT_SYSTEM:
			return StatsStubSystemTicks;

		case BT_USER:
			return StatsStubUserTicks;
	}
	return 0;
}

int32_t TimerClass::Time(void)
{
	if (Started) {
		int32_t ticks = Get_Ticks();
		Accumulated += ticks - (Started-1);
		Started = ticks+1;
	}
	return Accumulated;
}

int32_t TimerClass::Start(void)
{
	if (!Started) {
		Started = Get_Ticks()+1;
	}
	return Time();
}

int32_t TimerClass::Set(int32_t value, BOOL start)
{
	Started = 0;
	Accumulated = value;
	if (start) {
		return Start();
	}
	return Time();
}
