// Differential test: `MissionClass` from TIBERIANDAWN/MISSION.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/mission_td/`; the Rust side is `rust/cnc_mission_td`. Both are
// driven with the same frame clock, mission values and strengths, and every
// observable -- the three mission slots, the status, the base-AI counter, the
// countdown timer and every method answer -- is compared field by field.
//
// What is worth pinning, read off the shipped function:
//
//   * the mission numbering (`DEFINES.H:485-513`) and the 22-slot name table,
//     including `"Selling"` at `MISSION_DECONSTRUCTION`;
//   * every mission stub answers `TICKS_PER_SECOND * 30` = 450 frames;
//   * `AI` runs the base `ObjectClass::AI` first, then gates on
//     `Timer.Expired() && Strength > 0`, and the `default`/`MISSION_STICKY`/
//     `MISSION_SLEEP` arm answers `Mission_Sleep`;
//   * `Commence` takes the queue and forces `Timer = 0` and `Status = 0`;
//   * `Assign_Mission` only queues a different, non-`MISSION_NONE` mission;
//   * `Override_Mission` suspends the queue when present, else the mission;
//     `Restore_Mission` queues the suspended mission only when it differs from
//     the current one -- the shipped `Assign_Mission` guard;
//   * the countdown timer is `DelayTime - (Frame - Started)`, clamped at zero.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#define private public
#include "mission.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_mission_td_new(void);
void cnc_mission_td_destroy(void *mission);
void cnc_mission_td_set_frame(int value);
int cnc_mission_td_get_frame(void);
int cnc_mission_td_mission(const void *mission);
int cnc_mission_td_suspended_mission(const void *mission);
int cnc_mission_td_mission_queue(const void *mission);
int cnc_mission_td_status(const void *mission);
int cnc_mission_td_strength(const void *mission);
void cnc_mission_td_set_strength(void *mission, int value);
int cnc_mission_td_ai_calls(const void *mission);
int cnc_mission_td_timer_value(const void *mission);
int cnc_mission_td_timer_delay(const void *mission);
int cnc_mission_td_timer_started(const void *mission);
void cnc_mission_td_set_timer(void *mission, int value);
void cnc_mission_td_set_mission(void *mission, int value);
int cnc_mission_td_get_mission(const void *mission);
void cnc_mission_td_ai(void *mission);
int cnc_mission_td_commence(void *mission);
void cnc_mission_td_assign_mission(void *mission, int value);
void cnc_mission_td_override_mission(void *mission, int value);
int cnc_mission_td_restore_mission(void *mission);
int cnc_mission_td_mission_from_name(const char *name);
const char *cnc_mission_td_mission_name(int value);
int cnc_mission_td_mission_delay(void *mission, int value);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long long want, long long got, const char *what)
{
	checks++;
	if (got != want) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: got %lld, want %lld\n",
			            case_index, what, got, want);
		}
	}
}

void check_same(long long cpp, long long rust, const char *what)
{
	checks++;
	if (cpp != rust) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: cpp %lld, rust %lld\n",
			            case_index, what, cpp, rust);
		}
	}
}

void check_text(const char *cpp, const char *rust, const char *what)
{
	checks++;
	if (std::strcmp(cpp, rust) != 0) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: cpp \"%s\", rust \"%s\"\n",
			            case_index, what, cpp, rust);
		}
	}
}

} // namespace

// ---------------------------------------------------------------------------
// The same observation of one mission object on both sides.
// ---------------------------------------------------------------------------

struct Observation {
	int mission;
	int suspended;
	int queue;
	int status;
	int strength;
	int ai_calls;
	int timer_value;
	int timer_delay;
	int timer_started;
};

static Observation observe_cpp(MissionClass & m)
{
	Observation o;
	o.mission = (int)m.Mission;
	o.suspended = (int)m.SuspendedMission;
	o.queue = (int)m.MissionQueue;
	o.status = (int)m.Status;
	o.strength = (int)m.Strength;
	o.ai_calls = m.AICalls;
	o.timer_value = (int)m.Timer.Time();
	o.timer_delay = (int)m.Timer.Get_Delay();
	o.timer_started = (int)m.Timer.Get_Start();
	return o;
}

static Observation observe_rust(void * m)
{
	Observation o;
	o.mission = cnc_mission_td_mission(m);
	o.suspended = cnc_mission_td_suspended_mission(m);
	o.queue = cnc_mission_td_mission_queue(m);
	o.status = cnc_mission_td_status(m);
	o.strength = cnc_mission_td_strength(m);
	o.ai_calls = cnc_mission_td_ai_calls(m);
	o.timer_value = cnc_mission_td_timer_value(m);
	o.timer_delay = cnc_mission_td_timer_delay(m);
	o.timer_started = cnc_mission_td_timer_started(m);
	return o;
}

static void compare(const char *what, MissionClass & cpp, void * rust)
{
	Observation a = observe_cpp(cpp);
	Observation b = observe_rust(rust);
	check_same(a.mission, b.mission, what);
	check_same(a.suspended, b.suspended, what);
	check_same(a.queue, b.queue, what);
	check_same(a.status, b.status, what);
	check_same(a.strength, b.strength, what);
	check_same(a.ai_calls, b.ai_calls, what);
	check_same(a.timer_value, b.timer_value, what);
	check_same(a.timer_delay, b.timer_delay, what);
	check_same(a.timer_started, b.timer_started, what);
}

static void set_frame(int value)
{
	Frame = value;
	cnc_mission_td_set_frame(value);
	check_same(Frame, cnc_mission_td_get_frame(), "frame agrees");
}

// A pair of fresh mission objects, both constructed at the current frame.
struct Pair {
	MissionClass cpp;
	void * rust;

	Pair()
	{
		rust = cnc_mission_td_new();
	}

	~Pair()
	{
		cnc_mission_td_destroy(rust);
	}
};

// ---------------------------------------------------------------------------
// Cases.
// ---------------------------------------------------------------------------

static void case_fresh()
{
	case_index++;
	set_frame(0);
	Pair pair;

	check_eq(MISSION_NONE, (int)pair.cpp.Mission, "cpp fresh mission");
	compare("fresh", pair.cpp, pair.rust);

	for (int mission = MISSION_NONE; mission < MISSION_COUNT; mission++) {
		pair.cpp.Set_Mission((MissionType)mission);
		cnc_mission_td_set_mission(pair.rust, mission);
		check_same((int)pair.cpp.Get_Mission(),
		           cnc_mission_td_get_mission(pair.rust),
		           "Get_Mission after Set_Mission");
		compare("after Set_Mission", pair.cpp, pair.rust);
	}
}

static void case_names()
{
	case_index++;
	set_frame(0);

	static const char * names[] = {
		"Sleep", "Attack", "Move", "Retreat", "Guard", "Sticky", "Enter",
		"Capture", "Harvest", "Area Guard", "Return", "Stop", "Ambush",
		"Hunt", "Timed Hunt", "Unload", "Sabotage", "Construction",
		"Selling", "Repair", "Rescue", "Missile",
	};

	for (int mission = 0; mission < MISSION_COUNT; mission++) {
		check_text(names[mission],
		           MissionClass::Mission_Name((MissionType)mission),
		           "cpp name table");
		check_text(cnc_mission_td_mission_name(mission), names[mission],
		           "rust name table");
		check_same((int)MissionClass::Mission_From_Name(names[mission]),
		           cnc_mission_td_mission_from_name(names[mission]),
		           "from name");
	}

	check_text(MissionClass::Mission_Name(MISSION_NONE),
	           cnc_mission_td_mission_name(MISSION_NONE), "none name");
	check_eq(MISSION_NONE,
	         (int)MissionClass::Mission_From_Name((char const *)0),
	         "cpp null name");
	check_eq(MISSION_NONE, cnc_mission_td_mission_from_name((const char *)0),
	         "rust null name");
	check_eq(MISSION_NONE,
	         (int)MissionClass::Mission_From_Name("not a mission"),
	         "cpp unknown name");
	check_eq(MISSION_NONE, cnc_mission_td_mission_from_name("not a mission"),
	         "rust unknown name");
	// The shipped compare is `stricmp`: case-insensitive.
	check_same((int)MissionClass::Mission_From_Name("gUaRd"),
	           cnc_mission_td_mission_from_name("gUaRd"),
	           "case-insensitive compare");
}

static void case_delays()
{
	case_index++;
	set_frame(0);
	Pair pair;

	for (int mission = 0; mission < MISSION_COUNT; mission++) {
		int cpp_delay = 0;
		switch ((MissionType)mission) {
			case MISSION_SLEEP: cpp_delay = pair.cpp.Mission_Sleep(); break;
			case MISSION_ATTACK: cpp_delay = pair.cpp.Mission_Attack(); break;
			case MISSION_MOVE: cpp_delay = pair.cpp.Mission_Move(); break;
			case MISSION_RETREAT: cpp_delay = pair.cpp.Mission_Retreat(); break;
			case MISSION_GUARD: cpp_delay = pair.cpp.Mission_Guard(); break;
			case MISSION_STICKY: cpp_delay = pair.cpp.Mission_Sleep(); break;
			case MISSION_ENTER: cpp_delay = pair.cpp.Mission_Enter(); break;
			case MISSION_CAPTURE: cpp_delay = pair.cpp.Mission_Capture(); break;
			case MISSION_HARVEST: cpp_delay = pair.cpp.Mission_Harvest(); break;
			case MISSION_GUARD_AREA: cpp_delay = pair.cpp.Mission_Guard_Area(); break;
			case MISSION_RETURN: cpp_delay = pair.cpp.Mission_Return(); break;
			case MISSION_STOP: cpp_delay = pair.cpp.Mission_Stop(); break;
			case MISSION_AMBUSH: cpp_delay = pair.cpp.Mission_Ambush(); break;
			case MISSION_HUNT: cpp_delay = pair.cpp.Mission_Hunt(); break;
			case MISSION_TIMED_HUNT: cpp_delay = pair.cpp.Mission_Timed_Hunt(); break;
			case MISSION_UNLOAD: cpp_delay = pair.cpp.Mission_Unload(); break;
			case MISSION_SABOTAGE: cpp_delay = pair.cpp.Mission_Capture(); break;
			case MISSION_CONSTRUCTION: cpp_delay = pair.cpp.Mission_Construction(); break;
			case MISSION_DECONSTRUCTION: cpp_delay = pair.cpp.Mission_Deconstruction(); break;
			case MISSION_REPAIR: cpp_delay = pair.cpp.Mission_Repair(); break;
			case MISSION_RESCUE: cpp_delay = pair.cpp.Mission_Hunt(); break;
			case MISSION_MISSILE: cpp_delay = pair.cpp.Mission_Missile(); break;
			default: cpp_delay = pair.cpp.Mission_Sleep(); break;
		}
		check_eq(15 * 30, cpp_delay, "cpp mission delay");
		check_same(cpp_delay,
		           cnc_mission_td_mission_delay(pair.rust, mission),
		           "mission delay");
	}
}

static void case_queue()
{
	case_index++;
	set_frame(0);
	Pair pair;

	pair.cpp.Assign_Mission(MISSION_NONE);
	cnc_mission_td_assign_mission(pair.rust, MISSION_NONE);
	compare("assign none", pair.cpp, pair.rust);

	pair.cpp.Assign_Mission(MISSION_MOVE);
	cnc_mission_td_assign_mission(pair.rust, MISSION_MOVE);
	compare("assign move", pair.cpp, pair.rust);

	pair.cpp.Set_Mission(MISSION_MOVE);
	cnc_mission_td_set_mission(pair.rust, MISSION_MOVE);
	pair.cpp.Assign_Mission(MISSION_MOVE);
	cnc_mission_td_assign_mission(pair.rust, MISSION_MOVE);
	compare("assign current", pair.cpp, pair.rust);

	// `Get_Mission` answers the queue only when the current is `MISSION_NONE`.
	pair.cpp.Set_Mission(MISSION_NONE);
	cnc_mission_td_set_mission(pair.rust, MISSION_NONE);
	pair.cpp.Assign_Mission(MISSION_ATTACK);
	cnc_mission_td_assign_mission(pair.rust, MISSION_ATTACK);
	check_same((int)pair.cpp.Get_Mission(),
	           cnc_mission_td_get_mission(pair.rust), "queue fallback");

	// Commence takes the queue and resets the timer and status.
	pair.cpp.Status = 7;
	pair.cpp.Timer.Set(450);
	cnc_mission_td_set_timer(pair.rust, 450);
	check_same((int)pair.cpp.Commence(), cnc_mission_td_commence(pair.rust),
	           "commence answer");
	compare("after commence", pair.cpp, pair.rust);
	check_eq(0, (int)pair.cpp.Timer.Get_Delay(), "commence resets timer");
	check_eq(0, (int)pair.cpp.Status, "commence resets status");
	check_same((int)pair.cpp.Commence(), cnc_mission_td_commence(pair.rust),
	           "commence on empty queue");
}

static void case_override()
{
	case_index++;
	set_frame(0);
	Pair pair;

	// Queue present: the queue is suspended.
	pair.cpp.Set_Mission(MISSION_GUARD);
	cnc_mission_td_set_mission(pair.rust, MISSION_GUARD);
	pair.cpp.Assign_Mission(MISSION_HARVEST);
	cnc_mission_td_assign_mission(pair.rust, MISSION_HARVEST);
	pair.cpp.Override_Mission(MISSION_ATTACK, 0, 0);
	cnc_mission_td_override_mission(pair.rust, MISSION_ATTACK);
	compare("override with queue", pair.cpp, pair.rust);
	check_same((int)pair.cpp.Restore_Mission(),
	           cnc_mission_td_restore_mission(pair.rust), "restore answer");
	compare("restored", pair.cpp, pair.rust);

	// No queue: the current mission is suspended. Restoring before the
	// override commences leaves the override queued (the shipped guard).
	pair.cpp.Set_Mission(MISSION_STOP);
	cnc_mission_td_set_mission(pair.rust, MISSION_STOP);
	pair.cpp.Override_Mission(MISSION_RETREAT, 0, 0);
	cnc_mission_td_override_mission(pair.rust, MISSION_RETREAT);
	compare("override current", pair.cpp, pair.rust);
	check_same((int)pair.cpp.Restore_Mission(),
	           cnc_mission_td_restore_mission(pair.rust),
	           "restore before commence");
	compare("restore before commence", pair.cpp, pair.rust);

	// After the override commences, the suspended mission is re-queued.
	Pair second;
	second.cpp.Set_Mission(MISSION_STOP);
	cnc_mission_td_set_mission(second.rust, MISSION_STOP);
	second.cpp.Override_Mission(MISSION_RETREAT, 0, 0);
	cnc_mission_td_override_mission(second.rust, MISSION_RETREAT);
	second.cpp.Commence();
	cnc_mission_td_commence(second.rust);
	compare("override commenced", second.cpp, second.rust);
	check_same((int)second.cpp.Restore_Mission(),
	           cnc_mission_td_restore_mission(second.rust),
	           "restore after commence");
	compare("restore after commence", second.cpp, second.rust);
	check_eq(0, (int)second.cpp.Restore_Mission(), "nothing left to restore");
	check_eq(0, cnc_mission_td_restore_mission(second.rust),
	         "nothing left to restore");
}

static void case_ai()
{
	case_index++;
	set_frame(0);

	// Strength zero: the base AI runs, the mission switch does not.
	{
		Pair pair;
		pair.cpp.Set_Mission(MISSION_ATTACK);
		cnc_mission_td_set_mission(pair.rust, MISSION_ATTACK);
		pair.cpp.Timer.Set(0);
		cnc_mission_td_set_timer(pair.rust, 0);
		pair.cpp.AI();
		cnc_mission_td_ai(pair.rust);
		compare("ai without strength", pair.cpp, pair.rust);
		check_eq(1, (int)pair.cpp.AICalls, "base AI ran");
		check_eq(0, (int)pair.cpp.Timer.Get_Delay(), "no mission ran");
	}

	// Strength one, expired timer: the mission arms the timer at 450.
	{
		Pair pair;
		pair.cpp.Strength = 1;
		cnc_mission_td_set_strength(pair.rust, 1);
		pair.cpp.Set_Mission(MISSION_GUARD);
		cnc_mission_td_set_mission(pair.rust, MISSION_GUARD);
		pair.cpp.Timer.Set(0);
		cnc_mission_td_set_timer(pair.rust, 0);
		pair.cpp.AI();
		cnc_mission_td_ai(pair.rust);
		compare("ai armed", pair.cpp, pair.rust);
		check_eq(450, (int)pair.cpp.Timer.Get_Delay(), "guard delay");

		// The timer is now live: a second AI does not re-arm.
		pair.cpp.AI();
		cnc_mission_td_ai(pair.rust);
		compare("ai live timer", pair.cpp, pair.rust);

		// 450 frames later it expires and re-arms.
		set_frame(450);
		pair.cpp.AI();
		cnc_mission_td_ai(pair.rust);
		compare("ai expired", pair.cpp, pair.rust);
		check_eq(450, (int)pair.cpp.Timer.Get_Delay(), "re-armed");
	}

	// Every mission value dispatches to its arm; the answer is 450 for all.
	for (int mission = MISSION_NONE; mission < MISSION_COUNT; mission++) {
		set_frame(0);
		Pair pair;
		pair.cpp.Strength = 1;
		cnc_mission_td_set_strength(pair.rust, 1);
		pair.cpp.Set_Mission((MissionType)mission);
		cnc_mission_td_set_mission(pair.rust, mission);
		pair.cpp.Timer.Set(0);
		cnc_mission_td_set_timer(pair.rust, 0);
		pair.cpp.AI();
		cnc_mission_td_ai(pair.rust);
		compare("ai dispatch", pair.cpp, pair.rust);
		check_eq(450, (int)pair.cpp.Timer.Get_Delay(),
		         "every arm answers 450");
	}
}

static void case_timer()
{
	case_index++;
	set_frame(10);
	Pair pair;

	pair.cpp.Timer.Set(450);
	cnc_mission_td_set_timer(pair.rust, 450);
	compare("timer armed", pair.cpp, pair.rust);

	set_frame(200);
	compare("timer counting", pair.cpp, pair.rust);
	check_eq(260, (int)pair.cpp.Timer.Time(), "shipped countdown");

	set_frame(1000);
	compare("timer clamped", pair.cpp, pair.rust);
	check_eq(0, (int)pair.cpp.Timer.Time(), "never negative");
}

int main()
{
	case_fresh();
	case_names();
	case_delays();
	case_queue();
	case_override();
	case_ai();
	case_timer();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
