#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
#include "delay.h"

static cnc_long StubTick = 1000;
static cnc_long StubTimeCalls = 0;
static cnc_long StubCtorCount = 0;

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	StubCtorCount++;
	if (on) Start();
}

cnc_long TimerClass::Get_Ticks(void)
{
	return(StubTick++);
}

cnc_long TimerClass::Time(void)
{
	StubTimeCalls++;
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

void CNC_DELAY_W32_Reset(void)
{
	StubTick = 1000;
	StubTimeCalls = 0;
	StubCtorCount = 0;
}

void CNC_DELAY_W32_SetTick(cnc_long value) { StubTick = value; }
cnc_long CNC_DELAY_W32_Tick(void) { return(StubTick); }
cnc_long CNC_DELAY_W32_TimeCalls(void) { return(StubTimeCalls); }
cnc_long CNC_DELAY_W32_CtorCount(void) { return(StubCtorCount); }
