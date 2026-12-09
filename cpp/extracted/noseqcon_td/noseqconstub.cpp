// The clock the `noseqcon` unit reads, as the differential harness's input.
//
// `NonSequencedConnClass::Service_Send_Queue` calls the inherited
// `ConnectionClass::Time()`; the value is not this unit's arithmetic, so the
// stub supplies it. `NoseqconStubTickTime` is the harness's writable knob and
// is compared against the Rust translation's `cnc_noseqcon_td_set_tick_count`.
#include "noseqconstub.h"

uint32_t NoseqconStubTickTime = 0;
uint32_t NoseqconStubSendCalls = 0;
int NoseqconStubLastSendLen = 0;

uint32_t NoseqconStubTime(void)
{
	return NoseqconStubTickTime;
}

int ConnectionClass::Send(char *, int buflen)
{
	NoseqconStubSendCalls++;
	NoseqconStubLastSendLen = buflen;
	return 1;
}
