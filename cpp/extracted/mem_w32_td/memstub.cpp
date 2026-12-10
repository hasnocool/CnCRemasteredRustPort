#include "mem_w32_td.h"
#include <cstring>

static int32_t StubTick = 16000;

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	if (on) Start();
}

int32_t TimerClass::Get_Ticks(void)
{
	int32_t value = StubTick;
	StubTick += 16;
	return(value);
}

int32_t TimerClass::Time(void)
{
	if (Started) {
		int32_t ticks = Get_Ticks();
		Accumulated += ticks - (Started - 1);
		Started = ticks + 1;
	}
	return(Accumulated);
}

int32_t TimerClass::Stop(void)
{
	int32_t time = Time();
	Started = 0;
	return(time);
}

int32_t TimerClass::Start(void)
{
	if (!Started) {
		Started = Get_Ticks() + 1;
	}
	return(Time());
}

int32_t TimerClass::Set(int32_t value, BOOL start)
{
	Started = 0;
	Accumulated = value;
	if (start) return(Start());
	return(Time());
}

TimerClass TickCount(BT_SYSTEM, TRUE);

void Mem_Copy(void const *source, void *dest, uint32_t bytes_to_copy)
{
	std::memcpy(dest, source, bytes_to_copy);
}

void CNC_MEM_W32_TD_Reset(void)
{
	StubTick = 16000;
	TickCount.Set(0, TRUE);
}

void CNC_MEM_W32_TD_SetTick(int32_t value)
{
	StubTick = value;
}

int32_t CNC_MEM_W32_TD_Tick(void)
{
	return(StubTick);
}
