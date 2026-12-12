#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the scroll's closure carries -- the countdown clock, the base
// help/sidebar input hooks, and the pointer-code overrides, recorded rather
// than painted.
//
// `SCROLL.CPP`'s live `AI` body is a single `HelpClass::AI(input, x, y)` call
// (`SCROLL.CPP:215`): every scrolling branch above it is compiled out by the
// shipped `#if 0` (`SCROLL.CPP:90-214`). The help/tab/sidebar chain behind that
// call is UI state outside this unit, so this TU supplies it as a recorder.
//
// `CountDownTimerClass` is transcribed from `WIN32LIB/TIMER.CPP` and
// `TIMERDWN.CPP`; the only seam is `Get_Ticks`, which reads the harness knob
// `CountDownStubTicks` where the shipped class reads `WindowsTimer`.
//
// The record layout is repeated verbatim in `cpp/harness/scroll_td_diff.cpp`
// (one definition per translation unit, identical tokens). The accessors are
// plain C symbols both sides declare.
#include "scroll.h"

/* `TIMER.CPP`'s tick source, pinned to the harness knob. */
cnc_long CountDownStubTicks = 0;
int TimerSystemOn = 1;

/* `TIMER.CPP:63-73`. */
TimerClass::TimerClass(BaseTimerEnum timer, int on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	if (on && TimerSystemOn) Start();
}

/* `TIMER.CPP:91-106`: the shipped read, routed at the writable knob. */
cnc_long TimerClass::Get_Ticks(void)
{
	return(CountDownStubTicks);
}

/* `TIMER.CPP:124-132`. */
cnc_long TimerClass::Time(void)
{
	if (Started) {
		cnc_long ticks = Get_Ticks();
		Accumulated += ticks - (Started-1);
		Started = ticks+1;
	}
	return(Accumulated);
}

/* `TIMER.CPP:149-155`. */
cnc_long TimerClass::Stop(void)
{
	cnc_long time = Time();
	Started = 0;
	return(time);
}

/* `TIMER.CPP:170-177`. */
cnc_long TimerClass::Start(void)
{
	if (!Started) {
		Started = Get_Ticks()+1;
	}
	return(Time());
}

/* `TIMER.CPP:194-201`. */
cnc_long TimerClass::Set(cnc_long value, int start)
{
	Started = 0;
	Accumulated = value;
	if (start) return(Start());
	return(Time());
}

inline cnc_long TimerClass::Reset(int start)
{
	return(Set(0, start));
}

/* `TIMERDWN.CPP:63-73`. */
CountDownTimerClass::CountDownTimerClass(BaseTimerEnum timer, int on)
	: TimerClass(timer, 0)
{
	DelayTime = 0;
	if (on) Start();
}

/* `TIMERDWN.CPP:90-99`. */
cnc_long CountDownTimerClass::Time(void)
{
	cnc_long ticks = DelayTime - TimerClass::Time();
	if (ticks < 0) {
		ticks = 0;
	}
	return(ticks);
}

/* `TIMERDWN.CPP:115-121`. */
cnc_long CountDownTimerClass::Set(cnc_long value, int start)
{
	DelayTime = value;
	TimerClass::Reset(start);
	return(Time());
}

/* `TIMER.H:118-133`. */
cnc_long CountDownTimerClass::Stop(void)
{
	TimerClass::Stop();
	return(Time());
}

cnc_long CountDownTimerClass::Start(void)
{
	TimerClass::Start();
	return(Time());
}

inline cnc_long CountDownTimerClass::Reset(int start)
{
	return(TimerClass::Reset(start));
}

/* `HELP.CPP:158`'s base input hook, recorded with its arguments. The unit
** forwards the key by reference; the tab/sidebar chain that would mutate it is
** outside `SCROLL.CPP`. */
struct CNC_Scroll_BaseRecord {
	int AICalls;
	int AIX[4];
	int AIY[4];
	unsigned AIInput[4];
	int InitIOCalls;
	int CodeCalls;
	int DecodeCalls;
};

static CNC_Scroll_BaseRecord BaseRecord;

void HelpClass::AI(KeyNumType &input, int x, int y)
{
	int i = BaseRecord.AICalls;
	if (i < 4) {
		BaseRecord.AIX[i] = x;
		BaseRecord.AIY[i] = y;
		BaseRecord.AIInput[i] = (unsigned)input;
	}
	BaseRecord.AICalls++;
	(void)input;
}

void HelpClass::Init_IO(void)
{
	BaseRecord.InitIOCalls++;
}

/* The help/tab/sidebar pointer coding is outside this unit; the calls are
** recorded so the shipped chaining is observable. */
void HelpClass::Code_Pointers(void)
{
	BaseRecord.CodeCalls++;
}

void HelpClass::Decode_Pointers(void)
{
	BaseRecord.DecodeCalls++;
}

/* `IOMAP.CPP:569-574` / `:593-598`, body verbatim. */
void ScrollClass::Code_Pointers(void)
{
	HelpClass::Code_Pointers();
}

void ScrollClass::Decode_Pointers(void)
{
	HelpClass::Decode_Pointers();
}

extern "C" const CNC_Scroll_BaseRecord *CNC_Scroll_Base_Record_Get(void)
{
	return &BaseRecord;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Scroll_Base_Record_Reset(void)
{
	BaseRecord.AICalls = 0;
	BaseRecord.InitIOCalls = 0;
	BaseRecord.CodeCalls = 0;
	BaseRecord.DecodeCalls = 0;
	for (int i = 0; i < 4; i++) {
		BaseRecord.AIX[i] = -1;
		BaseRecord.AIY[i] = -1;
		BaseRecord.AIInput[i] = 0xFFFFFFFFu;
	}
}

/* The harness's clock knob, beside the read the Rust side mirrors. */
extern "C" void CNC_Scroll_Set_Ticks(cnc_long ticks)
{
	CountDownStubTicks = ticks;
}

extern "C" cnc_long CNC_Scroll_Get_Ticks(void)
{
	return(CountDownStubTicks);
}
