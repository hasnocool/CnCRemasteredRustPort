#include "timer_w32_td.h"

static unsigned StubSysTick = 1000;
static unsigned StubUserTick = 500;
static WinTimerClass StubWinTimer(60, 0);

BOOL TimerSystemOn = TRUE;
WinTimerClass *WindowsTimer = &StubWinTimer;

WinTimerClass::WinTimerClass(UINT freq, BOOL partial)
{
	(void)partial;
	TimerHandle = 0;
	Frequency = freq;
	TrueRate = 0;
	SysTicks = 0;
	UserTicks = 0;
	UserRate = 0;
}

WinTimerClass::~WinTimerClass()
{
}

void WinTimerClass::Update_Tick_Count(void)
{
	SysTicks = StubSysTick;
	UserTicks = StubUserTick;
}

unsigned WinTimerClass::Get_System_Tick_Count(void) { return(StubSysTick); }
unsigned WinTimerClass::Get_User_Tick_Count(void) { return(StubUserTick); }

void CNC_TIMER_W32_TD_Reset(void)
{
	StubSysTick = 1000;
	StubUserTick = 500;
	TimerSystemOn = TRUE;
	WindowsTimer = &StubWinTimer;
}

void CNC_TIMER_W32_TD_SetSysTick(unsigned value) { StubSysTick = value; }
void CNC_TIMER_W32_TD_SetUserTick(unsigned value) { StubUserTick = value; }
unsigned CNC_TIMER_W32_TD_GetSysTick(void) { return(StubSysTick); }
unsigned CNC_TIMER_W32_TD_GetUserTick(void) { return(StubUserTick); }
void CNC_TIMER_W32_TD_SetTimerSystemOn(int value) { TimerSystemOn = value; }
int CNC_TIMER_W32_TD_GetTimerSystemOn(void) { return(TimerSystemOn); }
void CNC_TIMER_W32_TD_SetWindowsTimerNull(int null_value) { WindowsTimer = null_value ? NULL : &StubWinTimer; }
