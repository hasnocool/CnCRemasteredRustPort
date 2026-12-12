#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
#include "timerini_w32_td.h"
#include <string.h>

static int BeginCalls = 0;
static unsigned BeginPeriod = 0;
static int EndCalls = 0;
static unsigned EndPeriod = 0;
static int SetCalls = 0;
static unsigned SetDelay = 0;
static unsigned SetResolution = 0;
static unsigned SetEvent = 0;
static int KillCalls = 0;
static unsigned KillId = 0;
static unsigned NextTimerId = 42;
static cnc_ulong LastErrorValue = 0;
static int StartCalls = 0;
static char DebugBuf[256];

WinTimerClass *WindowsTimer = NULL;

MMRESULT timeBeginPeriod(UINT uPeriod)
{
	BeginCalls++;
	BeginPeriod = uPeriod;
	return(0);
}

MMRESULT timeEndPeriod(UINT uPeriod)
{
	EndCalls++;
	EndPeriod = uPeriod;
	return(0);
}

MMRESULT timeSetEvent(UINT uDelay, UINT uResolution, void (__stdcall *lpFunction)(UINT, UINT, DWORD, DWORD, DWORD), DWORD dwUser, UINT fuEvent)
{
	(void)lpFunction;
	(void)dwUser;
	SetCalls++;
	SetDelay = uDelay;
	SetResolution = uResolution;
	SetEvent = fuEvent;
	return(NextTimerId);
}

MMRESULT timeKillEvent(UINT uTimerID)
{
	KillCalls++;
	KillId = uTimerID;
	return(0);
}

DWORD GetLastError(void) { return((DWORD)LastErrorValue); }

void OutputDebugString(char const *str)
{
	strncpy(DebugBuf, str, sizeof(DebugBuf) - 1);
	DebugBuf[sizeof(DebugBuf) - 1] = '\0';
}

TimerClass::TimerClass(BaseTimerEnum timer, BOOL start)
{
	Started = 0;
	Accumulated = 0;
	TickType = timer;
	(void)start;
}

cnc_long TimerClass::Start(void)
{
	StartCalls++;
	return(Time());
}

cnc_long TimerClass::Time(void) { return(Accumulated); }

CountDownTimerClass::CountDownTimerClass(BaseTimerEnum timer, int on)
	: Base(timer, FALSE)
{
	DelayTime = 0;
	(void)on;
}

void CNC_TIMERINI_W32_TD_Reset(void)
{
	BeginCalls = 0;
	BeginPeriod = 0;
	EndCalls = 0;
	EndPeriod = 0;
	SetCalls = 0;
	SetDelay = 0;
	SetResolution = 0;
	SetEvent = 0;
	KillCalls = 0;
	KillId = 0;
	NextTimerId = 42;
	LastErrorValue = 0;
	StartCalls = 0;
	DebugBuf[0] = '\0';
	WindowsTimer = NULL;
}

int CNC_TIMERINI_W32_TD_BeginCalls(void) { return(BeginCalls); }
unsigned CNC_TIMERINI_W32_TD_BeginPeriod(void) { return(BeginPeriod); }
int CNC_TIMERINI_W32_TD_EndCalls(void) { return(EndCalls); }
unsigned CNC_TIMERINI_W32_TD_EndPeriod(void) { return(EndPeriod); }
int CNC_TIMERINI_W32_TD_SetCalls(void) { return(SetCalls); }
unsigned CNC_TIMERINI_W32_TD_SetDelay(void) { return(SetDelay); }
unsigned CNC_TIMERINI_W32_TD_SetResolution(void) { return(SetResolution); }
unsigned CNC_TIMERINI_W32_TD_SetEvent(void) { return(SetEvent); }
int CNC_TIMERINI_W32_TD_KillCalls(void) { return(KillCalls); }
unsigned CNC_TIMERINI_W32_TD_KillId(void) { return(KillId); }
void CNC_TIMERINI_W32_TD_SetNextTimerId(unsigned value) { NextTimerId = value; }
void CNC_TIMERINI_W32_TD_SetLastError(cnc_ulong value) { LastErrorValue = value; }
int CNC_TIMERINI_W32_TD_StartCalls(void) { return(StartCalls); }
void CNC_TIMERINI_W32_TD_DebugString(char *buf, int cap)
{
	strncpy(buf, DebugBuf, cap - 1);
	buf[cap - 1] = '\0';
}
