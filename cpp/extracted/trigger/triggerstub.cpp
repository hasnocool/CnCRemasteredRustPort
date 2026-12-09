// The state and recorders the `trigger` closure keeps out of the translation.
//
// `TRIGGER.CPP` reaches the frame clock, the two trigger-ID counters, the
// three trigger pools, the house heap, the map and the game-active flag
// through `function.h`/`EXTERNS.H`. They are defined here so the shipped
// `trigger.cpp` translation unit and the differential harness share one
// instance in the C++ build; the Rust side carries the equivalent state in
// `rust/cnc_trigger/src/lib.rs`.
//
// `Detach_This_From_All` is the shipped global that walks every object and
// cell to remove a trigger. It is outside this unit's closure, so it is the
// recorder the differential compares: the module's own decision to call it
// (and with what target and `all` flag) is what the unit contributes.
#include "trigger.h"

cnc_long Frame = 0;

int MapTriggerID = 0;
int LogicTriggerID = 0;

TriggerHeap Triggers;
TriggerVector LogicTriggers;
TriggerVector MapTriggers;
HouseHeap Houses;
MapClass Map;

bool GameActive = false;

namespace {

struct DetachRecord {
	int Calls;
	TARGET LastTarget;
	int LastAll;
};

DetachRecord Record = { 0, 0, 0 };

} // namespace

void Detach_This_From_All(TARGET target, bool all)
{
	Record.Calls++;
	Record.LastTarget = target;
	Record.LastAll = all ? 1 : 0;
}

extern "C" const DetachRecord *CNC_Trigger_DetachRecord_Get(void)
{
	return(&Record);
}

extern "C" void CNC_Trigger_DetachRecord_Reset(void)
{
	Record.Calls = 0;
	Record.LastTarget = 0;
	Record.LastAll = 0;
}
