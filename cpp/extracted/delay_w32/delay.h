#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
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

void Delay(int duration);

void CNC_DELAY_W32_Reset(void);
void CNC_DELAY_W32_SetTick(cnc_long value);
cnc_long CNC_DELAY_W32_Tick(void);
cnc_long CNC_DELAY_W32_TimeCalls(void);
cnc_long CNC_DELAY_W32_CtorCount(void);

#endif
