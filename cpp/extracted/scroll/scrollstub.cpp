// The behaviour the scroll's closure carries -- the base help/sidebar input
// processing, recorded rather than painted.
//
// `SCROLL.CPP`'s live `AI` body is a single `HelpClass::AI(input, x, y)` call
// (`SCROLL.CPP:218-220`): every scrolling branch above it is compiled out by
// the shipped `#if 0` (`SCROLL.CPP:121-216`). The help text and sidebar input
// chain behind that call is UI state outside this unit, so this TU supplies it
// as a recorder, the way `controlstub.cpp` records the peer notification and
// `checkboxstub.cpp` records the painted calls.
//
// `Init_IO` is the other reached base member: `ScrollClass::Init_IO` resets the
// static counter and then calls it (`SCROLL.H:68`). The inherited sidebar body
// is likewise UI state, so the recorder observes the call and its order after
// the counter store.
//
// The record layout is repeated verbatim in `cpp/harness/scroll_diff.cpp` (one
// definition per translation unit, identical tokens). The accessors are plain
// C symbols both sides declare.
#include "scroll.h"

/* `HELP.CPP:161-196` / `SIDEBAR.CPP:300-345`: the base input hooks. The unit
** forwards the key by reference; this closure records the arguments and
** leaves the key unchanged, because the tab/sidebar chain that would mutate it
** is outside `SCROLL.CPP`. */
struct CNC_Scroll_BaseRecord {
	int AICalls;
	int AIX[4];
	int AIY[4];
	unsigned AIInput[4];
	int InitIOCalls;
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

extern "C" const CNC_Scroll_BaseRecord *CNC_Scroll_Base_Record_Get(void)
{
	return &BaseRecord;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Scroll_Base_Record_Reset(void)
{
	BaseRecord.AICalls = 0;
	BaseRecord.InitIOCalls = 0;
	for (int i = 0; i < 4; i++) {
		BaseRecord.AIX[i] = -1;
		BaseRecord.AIY[i] = -1;
		BaseRecord.AIInput[i] = 0xFFFFFFFFu;
	}
}
