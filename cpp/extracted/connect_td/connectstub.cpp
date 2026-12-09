// The clock the `connect` unit reads, as the differential harness's input.
//
// `ConnectionClass::Time` is the shipped `TickCount.Time()` under
// `WWLIB32_H`; the value is not this unit's arithmetic, so the stub supplies
// it. `ConnectStubTickTime` is the harness's writable knob and is compared
// against the Rust translation's `cnc_connect_set_tick_count`.
#include "connectstub.h"

uint32_t ConnectStubTickTime = 0;

TimerClass TickCount;

uint32_t TimerClass::Time(void)
{
	return ConnectStubTickTime;
}
