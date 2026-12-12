#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
#include "timerdwn.h"

static cnc_long StubTick = 1000;

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	if (on) Start();
}

cnc_long TimerClass::Get_Ticks(void)
{
	return(StubTick++);
}

cnc_long TimerClass::Time(void)
{
	if (Started) {
		cnc_long ticks = Get_Ticks();
		Accumulated += ticks - (Started - 1);
		Started = ticks + 1;
	}
	return(Accumulated);
}

cnc_long TimerClass::Stop(void)
{
	cnc_long time = Time();
	Started = 0;
	return(time);
}

cnc_long TimerClass::Start(void)
{
	if (!Started) {
		Started = Get_Ticks() + 1;
	}
	return(Time());
}

cnc_long TimerClass::Set(cnc_long value, BOOL start)
{
	Started = 0;
	Accumulated = value;
	if (start) return(Start());
	return(Time());
}

void CNC_TIMERDWN_W32_TD_Reset(void) { StubTick = 1000; }
void CNC_TIMERDWN_W32_TD_SetTick(cnc_long value) { StubTick = value; }
cnc_long CNC_TIMERDWN_W32_TD_Tick(void) { return(StubTick); }
