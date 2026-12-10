#include "timerdwn.h"

static long StubTick = 1000;

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	if (on) Start();
}

long TimerClass::Get_Ticks(void)
{
	return(StubTick++);
}

long TimerClass::Time(void)
{
	if (Started) {
		long ticks = Get_Ticks();
		Accumulated += ticks - (Started - 1);
		Started = ticks + 1;
	}
	return(Accumulated);
}

long TimerClass::Stop(void)
{
	long time = Time();
	Started = 0;
	return(time);
}

long TimerClass::Start(void)
{
	if (!Started) {
		Started = Get_Ticks() + 1;
	}
	return(Time());
}

long TimerClass::Set(long value, BOOL start)
{
	Started = 0;
	Accumulated = value;
	if (start) return(Start());
	return(Time());
}

void CNC_TIMERDWN_W32_TD_Reset(void) { StubTick = 1000; }
void CNC_TIMERDWN_W32_TD_SetTick(long value) { StubTick = value; }
long CNC_TIMERDWN_W32_TD_Tick(void) { return(StubTick); }
