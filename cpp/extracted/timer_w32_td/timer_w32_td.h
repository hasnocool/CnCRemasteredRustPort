#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/WIN32LIB/TIMER.CPP needs, narrowed to the reached slice
// with shipped spellings (WIN32LIB/TIMER.H TimerClass/WinTimerClass).
// WinTimerClass tick counters and TimerSystemOn are recorder state in
// timerstub.cpp (identical semantics in the generated stub TU);
// CNC_TIMER_W32_TD_* controls drive both sides identically. Tick counters
// return their set value (no auto-increment): the harness sets the tick
// between calls to simulate time passing.
#ifndef TIMER_W32_TD_H
#define TIMER_W32_TD_H
#include <windows.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef enum BaseTimerEnum {
	BT_SYSTEM,
	BT_USER
} BaseTimerEnum;

class WinTimerClass {
	public:
		WinTimerClass(UINT freq = 60, BOOL partial = 0);
		~WinTimerClass();
		void Update_Tick_Count(void);
		unsigned Get_System_Tick_Count(void);
		unsigned Get_User_Tick_Count(void);
	private:
		unsigned TimerHandle;
		unsigned Frequency;
		unsigned TrueRate;
		unsigned SysTicks;
		unsigned UserTicks;
		unsigned UserRate;
};
extern WinTimerClass *WindowsTimer;
extern BOOL TimerSystemOn;

class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer = BT_SYSTEM, BOOL start = FALSE);
		~TimerClass(void) {}
		cnc_long Set(cnc_long value, BOOL start = TRUE);
		cnc_long Stop(void);
		cnc_long Start(void);
		cnc_long Reset(BOOL start = TRUE) { return(Set(0, start)); }
		cnc_long Time(void);
	protected:
		cnc_long Started;
		cnc_long Accumulated;
	private:
		BaseTimerEnum TickType;
		cnc_long Get_Ticks(void);
};

void CNC_TIMER_W32_TD_Reset(void);
void CNC_TIMER_W32_TD_SetSysTick(unsigned value);
void CNC_TIMER_W32_TD_SetUserTick(unsigned value);
unsigned CNC_TIMER_W32_TD_GetSysTick(void);
unsigned CNC_TIMER_W32_TD_GetUserTick(void);
void CNC_TIMER_W32_TD_SetTimerSystemOn(int value);
int CNC_TIMER_W32_TD_GetTimerSystemOn(void);
void CNC_TIMER_W32_TD_SetWindowsTimerNull(int null_value);

#endif
