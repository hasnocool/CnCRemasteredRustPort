#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Closure TIBERIANDAWN/WIN32LIB/TIMERINI.CPP needs, narrowed to the reached slice
// with shipped spellings (TIMER.H TimerClass/CountDownTimerClass/
// WinTimerClass, WWSTD.H WW_ERROR). TimerClass/CountDownTimerClass are
// recorder stubs in timerinistub.cpp (identical semantics in the generated
// stub TU); the mmsystem functions are recorders there too (see mmsystem.h).
// CNC_TIMERINI_W32_TD_* controls drive both sides identically.
#ifndef TIMERINI_W32_TD_H
#define TIMERINI_W32_TD_H
#include <windows.h>
#include <mmsystem.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define WW_ERROR -1

DWORD GetLastError(void);
void OutputDebugString(char const *str);

typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer = BT_SYSTEM, BOOL start = FALSE);
		~TimerClass(void) {}
		cnc_long Start(void);
		cnc_long Time(void);
		cnc_long Started;
		cnc_long Accumulated;
		BaseTimerEnum TickType;
};

class CountDownTimerClass {
	public:
		CountDownTimerClass(BaseTimerEnum timer = BT_SYSTEM, int on = FALSE);
		~CountDownTimerClass(void) {}
		cnc_long DelayTime;
		TimerClass Base;
};

class WinTimerClass {
	public:
		WinTimerClass(UINT freq = 60, BOOL partial = 0);
		~WinTimerClass();
		void Update_Tick_Count(void);
		unsigned Get_System_Tick_Count(void);
		unsigned Get_User_Tick_Count(void);
		unsigned TimerHandle;
		unsigned Frequency;
		unsigned TrueRate;
		unsigned SysTicks;
		unsigned UserTicks;
		unsigned UserRate;
};
extern WinTimerClass *WindowsTimer;
extern BOOL TimerSystemOn;
extern TimerClass TickCount;
extern CountDownTimerClass CountDown;
extern HANDLE TimerThreadHandle;
extern int InTimerCallback;

void CNC_TIMERINI_W32_TD_Reset(void);
int CNC_TIMERINI_W32_TD_BeginCalls(void);
unsigned CNC_TIMERINI_W32_TD_BeginPeriod(void);
int CNC_TIMERINI_W32_TD_EndCalls(void);
unsigned CNC_TIMERINI_W32_TD_EndPeriod(void);
int CNC_TIMERINI_W32_TD_SetCalls(void);
unsigned CNC_TIMERINI_W32_TD_SetDelay(void);
unsigned CNC_TIMERINI_W32_TD_SetResolution(void);
unsigned CNC_TIMERINI_W32_TD_SetEvent(void);
int CNC_TIMERINI_W32_TD_KillCalls(void);
unsigned CNC_TIMERINI_W32_TD_KillId(void);
void CNC_TIMERINI_W32_TD_SetNextTimerId(unsigned value);
void CNC_TIMERINI_W32_TD_SetLastError(cnc_ulong value);
int CNC_TIMERINI_W32_TD_StartCalls(void);
void CNC_TIMERINI_W32_TD_DebugString(char *buf, int cap);

#endif
