#include "delay.h"

static long StubTick = 1000;
static long StubTimeCalls = 0;
static long StubCtorCount = 0;

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	StubCtorCount++;
	if (on) Start();
}

long TimerClass::Get_Ticks(void)
{
	return(StubTick++);
}

long TimerClass::Time(void)
{
	StubTimeCalls++;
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

void CNC_DELAY_W32_Reset(void)
{
	StubTick = 1000;
	StubTimeCalls = 0;
	StubCtorCount = 0;
}

void CNC_DELAY_W32_SetTick(long value) { StubTick = value; }
long CNC_DELAY_W32_Tick(void) { return(StubTick); }
long CNC_DELAY_W32_TimeCalls(void) { return(StubTimeCalls); }
long CNC_DELAY_W32_CtorCount(void) { return(StubCtorCount); }
