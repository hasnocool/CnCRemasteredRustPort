// Closure REDALERT/WIN32LIB/DELAY.CPP needs, narrowed to the reached slice
// with shipped spellings (WIN32LIB/TIMER.H TimerClass, BT_SYSTEM). TimerClass
// mirrors TIMER.CPP Set/Start/Stop/Time over a stub tick source that advances
// by one on every Get_Ticks call (hardware ticks advance in the shipped
// system); CNC_DELAY_W32_* controls drive both sides identically.
#ifndef DELAY_W32_H
#define DELAY_W32_H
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

class TimerClass {
	public:
		TimerClass(BaseTimerEnum timer = BT_SYSTEM, BOOL start = FALSE);
		~TimerClass(void) {}
		long Set(long value, BOOL start = TRUE);
		long Stop(void);
		long Start(void);
		long Reset(BOOL start = TRUE) { return(Set(0, start)); }
		long Time(void);
	protected:
		long Started;
		long Accumulated;
	private:
		BaseTimerEnum TickType;
		long Get_Ticks(void);
};

void Delay(int duration);

void CNC_DELAY_W32_Reset(void);
void CNC_DELAY_W32_SetTick(long value);
long CNC_DELAY_W32_Tick(void);
long CNC_DELAY_W32_TimeCalls(void);
long CNC_DELAY_W32_CtorCount(void);

#endif
