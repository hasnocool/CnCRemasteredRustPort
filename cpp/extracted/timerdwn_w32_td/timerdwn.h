// Closure TIBERIANDAWN/WIN32LIB/TIMERDWN.CPP needs, narrowed to the reached slice
// with shipped spellings (WIN32LIB/TIMER.H TimerClass/CountDownTimerClass).
// TimerClass mirrors TIMER.CPP over a stub tick source advancing by one on
// every Get_Ticks call; CNC_TIMERDWN_W32_TD_* controls drive both sides.
#ifndef TIMERDWN_W32_TD_H
#define TIMERDWN_W32_TD_H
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

class CountDownTimerClass : private TimerClass {
	public:
		CountDownTimerClass(BaseTimerEnum timer, long set, int on = FALSE);
		CountDownTimerClass(BaseTimerEnum timer = BT_SYSTEM, int on = FALSE);
		~CountDownTimerClass(void) {}
		long Set(long set, BOOL start = TRUE);
		long Reset(BOOL start = TRUE) { return(TimerClass::Reset(start)); }
		long Stop(void) { TimerClass::Stop(); return(Time()); }
		long Start(void) { TimerClass::Start(); return(Time()); }
		long Time(void);
	protected:
		long DelayTime;
};

void CNC_TIMERDWN_W32_TD_Reset(void);
void CNC_TIMERDWN_W32_TD_SetTick(long value);
long CNC_TIMERDWN_W32_TD_Tick(void);

#endif
