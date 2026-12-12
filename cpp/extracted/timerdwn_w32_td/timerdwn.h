#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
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

class CountDownTimerClass : private TimerClass {
	public:
		CountDownTimerClass(BaseTimerEnum timer, cnc_long set, int on = FALSE);
		CountDownTimerClass(BaseTimerEnum timer = BT_SYSTEM, int on = FALSE);
		~CountDownTimerClass(void) {}
		cnc_long Set(cnc_long set, BOOL start = TRUE);
		cnc_long Reset(BOOL start = TRUE) { return(TimerClass::Reset(start)); }
		cnc_long Stop(void) { TimerClass::Stop(); return(Time()); }
		cnc_long Start(void) { TimerClass::Start(); return(Time()); }
		cnc_long Time(void);
	protected:
		cnc_long DelayTime;
};

void CNC_TIMERDWN_W32_TD_Reset(void);
void CNC_TIMERDWN_W32_TD_SetTick(cnc_long value);
cnc_long CNC_TIMERDWN_W32_TD_Tick(void);

#endif
