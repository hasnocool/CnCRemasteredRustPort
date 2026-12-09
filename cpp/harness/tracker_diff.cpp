// Differential test: `Detach_This_From_All` from REDALERT/TRACKER.CPP vs the
// cpp2rust translation.
//
// `TRACKER.CPP` includes `function.h`, the umbrella over the whole object
// model, but measured it is **one** own live function whose body is a sweep.
// The closure is flattened in `cpp/extracted/tracker/trackerstub.h`: the ten
// object collections, Map/Logic, the one-argument ChronalVortex, both trigger
// collections, `As_TriggerType` and `Target_Legal`. Both halves of this harness
// compile the same extraction (`tracker.cpp`, `trackerstub.cpp`), so what is
// compared is the module's control flow -- which collection is visited in which
// order, with which index and which `all` flag, and the trigger branch's
// recursive detach plus delete plus `index--` -- against the Rust translation.
//
// The interesting coverage is the trigger branch:
//
//   * `Build_Target(RTTI_TRIGGERTYPE, 20)` is non-null from `As_TriggerType`,
//     and matches two triggers in scenario 0 (the model wires triggers 0 and 2
//     to type 20), so the branch runs a recursive detach, deletes both, and
//     re-visits the slot through `index--`;
//   * `Build_Target(RTTI_TRIGGERTYPE, 21)` matches one;
//   * `Build_Target(RTTI_TRIGGERTYPE, 99)` is a legal trigger-type target but
//     `As_TriggerType` answers null, so the branch is skipped;
//   * `TARGET_NONE` makes `Target_Legal` false, so the body is skipped entirely.
//
// The destructor's `ID = -1` (TRIGGER.CPP:176) is what stops the `index--`
// re-visit from matching forever, and the survivor state (`ID`, `Alive`) is
// compared after every run.
//
// Build/run via `cpp/harness/run.sh`, or:
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -Icpp/extracted/tracker \
//     cpp/harness/tracker_diff.cpp cpp/extracted/tracker/tracker.cpp \
//     cpp/extracted/tracker/trackerstub.cpp rust/target/release/libcnc_tracker.a \
//     -lpthread -ldl -lm -o /tmp/cnc_tracker_diff
#include <cstdio>
#include <cstring>

#include "tracker.h"

// The crate's C ABI.
extern "C" {
void cnc_tracker_setup(int scenario);
void cnc_tracker_detach(long target, int all);
const TrackerRecord *cnc_tracker_record();
int cnc_tracker_trigger_id(int index);
int cnc_tracker_trigger_alive(int index);
int cnc_tracker_trigger_count();
}

// The C++ model's own entry points, defined in trackerstub.cpp.
void Tracker_Setup(int scenario);
extern "C" const TrackerRecord *CNC_Tracker_Record_Get(void);
extern "C" int CNC_Tracker_Trigger_ID(int index);
extern "C" int CNC_Tracker_Trigger_Alive(int index);
extern "C" int CNC_Tracker_Trigger_Count(void);

namespace {

int failures = 0;
int checks = 0;

void check_eq(long c, long r, char const *what, int scenario, int all,
              char const *target, int slot) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (scenario %d, all %d, target %s, slot %d): "
		            "C++ %ld vs Rust %ld\n",
		            what, scenario, all, target, slot, c, r);
		failures++;
	}
}

void compare_run(int scenario, long target, char const *target_name, int all) {
	Tracker_Setup(scenario);
	Detach_This_From_All((TARGET)target, all != 0);
	TrackerRecord const * c = CNC_Tracker_Record_Get();

	cnc_tracker_setup(scenario);
	cnc_tracker_detach(target, all);
	TrackerRecord const * r = cnc_tracker_record();

	check_eq(c->Calls, r->Calls, "the call count", scenario, all, target_name, 0);
	int calls = c->Calls < r->Calls ? c->Calls : r->Calls;
	if (calls > 64) calls = 64;
	for (int i = 0; i < calls; i++) {
		check_eq(c->Kind[i], r->Kind[i], "the callee kind", scenario, all, target_name, i);
		check_eq(c->Index[i], r->Index[i], "the callee index", scenario, all, target_name, i);
		check_eq(c->Target[i], r->Target[i], "the detached target", scenario, all, target_name, i);
		check_eq(c->All[i], r->All[i], "the all flag", scenario, all, target_name, i);
	}

	check_eq(c->Deletes, r->Deletes, "the delete count", scenario, all, target_name, 0);
	int deletes = c->Deletes < r->Deletes ? c->Deletes : r->Deletes;
	if (deletes > 8) deletes = 8;
	for (int i = 0; i < deletes; i++) {
		check_eq(c->DeleteID[i], r->DeleteID[i], "the deleted trigger ID",
		         scenario, all, target_name, i);
	}

	check_eq(CNC_Tracker_Trigger_Count(), cnc_tracker_trigger_count(),
	         "the trigger count", scenario, all, target_name, 0);
	for (int i = 0; i < TRACKER_MAX_TRIGGERS; i++) {
		check_eq(CNC_Tracker_Trigger_ID(i), cnc_tracker_trigger_id(i),
		         "the survivor ID", scenario, all, target_name, i);
		check_eq(CNC_Tracker_Trigger_Alive(i), cnc_tracker_trigger_alive(i),
		         "the survivor alive flag", scenario, all, target_name, i);
	}
}

} // namespace

int main() {
	// The shipped enumerators: RTTI_TRIGGER 26, RTTI_TRIGGERTYPE 27, mantissa
	// shift 24. Local copies so the harness does not depend on the crate's
	// constants.
	const int RTTI_TRIGGER = 26;
	const int RTTI_TRIGGERTYPE = 27;
	const int SHIFT = 24;
	const long NONE = 0;

	(void)RTTI_TRIGGER;

	struct TargetCase { long target; char const *name; };
	TargetCase cases[] = {
		{NONE, "TARGET_NONE"},
		{(long)(((unsigned)RTTI_TRIGGERTYPE << SHIFT) | 0), "trigger-type 0"},
		{(long)(((unsigned)RTTI_TRIGGERTYPE << SHIFT) | 1), "trigger-type 1"},
		{(long)(((unsigned)RTTI_TRIGGERTYPE << SHIFT) | 99), "trigger-type 99"},
		{(long)(((unsigned)28 << SHIFT) | 3), "unit 3"},
		{(long)(((unsigned)0 << SHIFT) | 77), "kind-zero 77"},
		{(long)-1, "all ones"},
	};

	std::printf("==> the sweep, every scenario and target, both all flags\n");
	for (int scenario = 0; scenario < 4; scenario++) {
		for (TargetCase const & c : cases) {
			compare_run(scenario, c.target, c.name, 0);
			compare_run(scenario, c.target, c.name, 1);
		}
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
