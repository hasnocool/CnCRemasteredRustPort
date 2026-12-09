// The global state the super-weapon closure keeps out of the translation.
//
// `SUPER.CPP` reaches two externals that carry behaviour: the game frame clock
// the timer counts against, and `Speak`, the voice announcer. The clock is
// declared in `superstub.h` and defined here, so the shipped translation unit
// and the differential harness share one instance. `Speak` records what it was
// asked to say, so the harness can compare the shipped announcement order and
// voice ids against the Rust side without a sound card or a game.
//
// The record layout is repeated verbatim in `cpp/harness/super_td_diff.cpp` and
// in `rust/cnc_super_td/src/lib.rs`; the accessor is a plain C symbol.
#include "super.h"

struct CNC_Super_Record {
	int SpeakCalls;
	int Speak[32];
};

static CNC_Super_Record Record;

cnc_long Frame = 0;

void Speak(VoxType voice)
{
	if (Record.SpeakCalls < 32) {
		Record.Speak[Record.SpeakCalls] = (int)voice;
	}
	Record.SpeakCalls++;
}

extern "C" const CNC_Super_Record *CNC_SuperCpp_Record(void)
{
	return(&Record);
}

extern "C" void CNC_SuperCpp_Reset(void)
{
	Record = CNC_Super_Record();
}

extern "C" void CNC_SuperCpp_Set_Frame(int frame)
{
	Frame = (cnc_long)frame;
}
