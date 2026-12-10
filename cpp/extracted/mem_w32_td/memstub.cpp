#include "mem_w32_td.h"
#include <cstring>

static long StubTick = 16000;

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	if (on) Start();
}

long TimerClass::Get_Ticks(void)
{
	long value = StubTick;
	StubTick += 16;
	return(value);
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

TimerClass TickCount(BT_SYSTEM, TRUE);

void Mem_Copy(void const *source, void *dest, unsigned long bytes_to_copy)
{
	std::memcpy(dest, source, bytes_to_copy);
}

void CNC_MEM_W32_TD_Reset(void)
{
	StubTick = 16000;
	TickCount.Set(0, TRUE);
}

void CNC_MEM_W32_TD_SetTick(long value)
{
	StubTick = value;
}

long CNC_MEM_W32_TD_Tick(void)
{
	return(StubTick);
}
