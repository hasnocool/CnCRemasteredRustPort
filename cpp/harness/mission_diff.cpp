// Differential test: `MissionClass`/`MissionControlClass` from
// REDALERT/MISSION.CPP vs the cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/mission/`; the Rust side is `rust/cnc_mission`. Both are
// driven with the same frame clock, rtti values, heights, strengths, mission
// values and INI fixture, and every observable -- the three mission slots, the
// status, the base-AI counter, the countdown timer, the control-table flags
// and rates, and every method answer -- is compared field by field.
//
// What is worth pinning, read off the shipped function:
//
//   * the mission numbering (`DEFINES.H:485-513`) and the 23-slot name table,
//     including `"QMove"` and `"Harmless"`;
//   * every mission stub answers `TICKS_PER_SECOND * 30` = 450 frames;
//   * `AI` runs the base `ObjectClass::AI`, returns early for
//     infantry/unit/vessel above ground level, then gates on
//     `Timer == 0 && Strength > 0`;
//   * `Assign_Mission` translates `MISSION_QMOVE` to `MISSION_MOVE` before
//     the difference test;
//   * `Commence` takes the queue and forces `Timer = 0` and `Status = 0`;
//   * `Override_Mission` suspends the queue when present, else the mission;
//   * `MissionControlClass`'s constructor defaults (`Rate`/`AARate` `.016`,
//     recruitable and retaliate and scatter on) and `Read_INI`'s shipped
//     readers, including the `AARate == 0` fallback to `Rate`;
//   * `Normal_Delay`/`AA_Delay` are `TICKS_PER_MINUTE * fixed`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#define private public
#include "mission.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_mission_new(unsigned char rtti, int id);
void cnc_mission_destroy(void *mission);
void cnc_mission_set_frame(int value);
int cnc_mission_get_frame(void);
int cnc_mission_rtti(const void *mission);
int cnc_mission_what_am_i(const void *mission);
int cnc_mission_height(const void *mission);
void cnc_mission_set_height(void *mission, int value);
int cnc_mission_strength(const void *mission);
void cnc_mission_set_strength(void *mission, int value);
int cnc_mission_ai_calls(const void *mission);
int cnc_mission_mission(const void *mission);
int cnc_mission_suspended_mission(const void *mission);
int cnc_mission_mission_queue(const void *mission);
int cnc_mission_status(const void *mission);
unsigned cnc_mission_timer_value(const void *mission);
unsigned cnc_mission_timer_delay(const void *mission);
unsigned cnc_mission_timer_started(const void *mission);
void cnc_mission_set_timer(void *mission, unsigned value);
void cnc_mission_set_mission(void *mission, int value);
int cnc_mission_get_mission(const void *mission);
void cnc_mission_ai(void *mission);
int cnc_mission_commence(void *mission);
void cnc_mission_assign_mission(void *mission, int value);
void cnc_mission_override_mission(void *mission, int value);
int cnc_mission_restore_mission(void *mission);
int cnc_mission_mission_from_name(const char *name);
const char *cnc_mission_mission_name(int value);
int cnc_mission_mission_delay(void *mission, int value);
int cnc_mission_is_recruitable(int value);

void cnc_mission_control_reset(int index);
void cnc_mission_control_set(int index, int mission, int no_threat, int zombie,
                             int recruitable, int paralyzed, int retaliate,
                             int scatter, unsigned rate_raw,
                             unsigned aarate_raw);
int cnc_mission_control_mission(int index);
unsigned cnc_mission_control_flags(int index);
unsigned cnc_mission_control_rate(int index);
unsigned cnc_mission_control_aarate(int index);
int cnc_mission_control_normal_delay(int index);
int cnc_mission_control_aa_delay(int index);
const char *cnc_mission_control_name(int index);
int cnc_mission_control_read_ini(int index);

void cnc_mission_ini_reset(void);
void cnc_mission_ini_set(const char *section, const char *entry,
                         const char *value);

// The C++ stub's fixture table (`cpp/extracted/mission/missionstub.cpp`).
void CNC_Mission_Ini_Reset(void);
void CNC_Mission_Ini_Set(const char *section, const char *entry,
                         const char *value);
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

void set_frame(int value)
{
	Frame = value;
	cnc_mission_set_frame(value);
	check_same(Frame, cnc_mission_get_frame(), "frame agrees");
}

} // namespace

struct Observation {
	int rtti;
	int height;
	int strength;
	int ai_calls;
	int mission;
	int suspended;
	int queue;
	int status;
	unsigned timer_value;
	unsigned timer_delay;
	unsigned timer_started;
};

static Observation observe_cpp(MissionClass & m)
{
	Observation o;
	o.rtti = (int)m.RTTI;
	o.height = m.Height;
	o.strength = (int)m.Strength;
	o.ai_calls = m.AICalls;
	o.mission = (int)m.Mission;
	o.suspended = (int)m.SuspendedMission;
	o.queue = (int)m.MissionQueue;
	o.status = m.Status;
	o.timer_value = (unsigned)m.Timer.Value();
	o.timer_delay = (unsigned)m.Timer.DelayTime;
	o.timer_started = (unsigned)m.Timer.Started;
	return o;
}

static Observation observe_rust(void * m)
{
	Observation o;
	o.rtti = cnc_mission_rtti(m);
	o.height = cnc_mission_height(m);
	o.strength = cnc_mission_strength(m);
	o.ai_calls = cnc_mission_ai_calls(m);
	o.mission = cnc_mission_mission(m);
	o.suspended = cnc_mission_suspended_mission(m);
	o.queue = cnc_mission_mission_queue(m);
	o.status = cnc_mission_status(m);
	o.timer_value = cnc_mission_timer_value(m);
	o.timer_delay = cnc_mission_timer_delay(m);
	o.timer_started = cnc_mission_timer_started(m);
	return o;
}

static void compare(const char *what, MissionClass & cpp, void * rust)
{
	Observation a = observe_cpp(cpp);
	Observation b = observe_rust(rust);
	check_same(a.rtti, b.rtti, what);
	check_same(a.height, b.height, what);
	check_same(a.strength, b.strength, what);
	check_same(a.ai_calls, b.ai_calls, what);
	check_same(a.mission, b.mission, what);
	check_same(a.suspended, b.suspended, what);
	check_same(a.queue, b.queue, what);
	check_same(a.status, b.status, what);
	check_same(a.timer_value, b.timer_value, what);
	check_same(a.timer_delay, b.timer_delay, what);
	check_same(a.timer_started, b.timer_started, what);
}

// A pair of mission objects constructed with the same rtti at the same frame.
struct Pair {
	MissionClass cpp;
	void * rust;

	Pair(int rtti, int id = 1)
		: cpp((RTTIType)rtti, id)
	{
		rust = cnc_mission_new((unsigned char)rtti, id);
	}

	~Pair()
	{
		cnc_mission_destroy(rust);
	}
};

static void case_fresh()
{
	case_index++;
	set_frame(0);
	for (int rtti = 0; rtti < RTTI_COUNT; rtti++) {
		Pair pair(rtti);
		check_eq(rtti, (int)pair.cpp.RTTI, "cpp stores the rtti");
		compare("fresh", pair.cpp, pair.rust);
	}
}

static void case_names()
{
	case_index++;
	set_frame(0);

	static const char * names[] = {
		"Sleep", "Attack", "Move", "QMove", "Retreat", "Guard", "Sticky",
		"Enter", "Capture", "Harvest", "Area Guard", "Return", "Stop",
		"Ambush", "Hunt", "Unload", "Sabotage", "Construction", "Selling",
		"Repair", "Rescue", "Missile", "Harmless",
	};

	for (int mission = 0; mission < MISSION_COUNT; mission++) {
		check_text(names[mission],
		           MissionClass::Mission_Name((MissionType)mission),
		           "cpp name table");
		check_text(cnc_mission_mission_name(mission), names[mission],
		           "rust name table");
		check_same((int)MissionClass::Mission_From_Name(names[mission]),
		           cnc_mission_mission_from_name(names[mission]), "from name");
	}

	check_text(MissionClass::Mission_Name(MISSION_NONE),
	           cnc_mission_mission_name(MISSION_NONE), "none name");
	check_eq(MISSION_NONE,
	         (int)MissionClass::Mission_From_Name((char const *)0),
	         "cpp null name");
	check_eq(MISSION_NONE, cnc_mission_mission_from_name((const char *)0),
	         "rust null name");
	check_same((int)MissionClass::Mission_From_Name("qMoVe"),
	           cnc_mission_mission_from_name("qMoVe"), "case-insensitive");
}

static void case_delays()
{
	case_index++;
	set_frame(0);
	Pair pair(RTTI_NONE);

	for (int mission = 0; mission < MISSION_COUNT; mission++) {
		int cpp_delay = 0;
		switch ((MissionType)mission) {
			case MISSION_SLEEP:
			case MISSION_HARMLESS: cpp_delay = pair.cpp.Mission_Sleep(); break;
			case MISSION_ATTACK: cpp_delay = pair.cpp.Mission_Attack(); break;
			case MISSION_MOVE:
			case MISSION_QMOVE: cpp_delay = pair.cpp.Mission_Move(); break;
			case MISSION_RETREAT: cpp_delay = pair.cpp.Mission_Retreat(); break;
			case MISSION_GUARD:
			case MISSION_STICKY: cpp_delay = pair.cpp.Mission_Guard(); break;
			case MISSION_ENTER: cpp_delay = pair.cpp.Mission_Enter(); break;
			case MISSION_CAPTURE:
			case MISSION_SABOTAGE: cpp_delay = pair.cpp.Mission_Capture(); break;
			case MISSION_HARVEST: cpp_delay = pair.cpp.Mission_Harvest(); break;
			case MISSION_GUARD_AREA: cpp_delay = pair.cpp.Mission_Guard_Area(); break;
			case MISSION_RETURN: cpp_delay = pair.cpp.Mission_Return(); break;
			case MISSION_STOP: cpp_delay = pair.cpp.Mission_Stop(); break;
			case MISSION_AMBUSH: cpp_delay = pair.cpp.Mission_Ambush(); break;
			case MISSION_HUNT:
			case MISSION_RESCUE: cpp_delay = pair.cpp.Mission_Hunt(); break;
			case MISSION_UNLOAD: cpp_delay = pair.cpp.Mission_Unload(); break;
			case MISSION_CONSTRUCTION: cpp_delay = pair.cpp.Mission_Construction(); break;
			case MISSION_DECONSTRUCTION: cpp_delay = pair.cpp.Mission_Deconstruction(); break;
			case MISSION_REPAIR: cpp_delay = pair.cpp.Mission_Repair(); break;
			case MISSION_MISSILE: cpp_delay = pair.cpp.Mission_Missile(); break;
			default: cpp_delay = pair.cpp.Mission_Sleep(); break;
		}
		check_eq(15 * 30, cpp_delay, "cpp mission delay");
		check_same(cpp_delay,
		           cnc_mission_mission_delay(pair.rust, mission),
		           "mission delay");
	}
}

static void case_queue()
{
	case_index++;
	set_frame(0);
	Pair pair(RTTI_NONE);

	pair.cpp.Assign_Mission(MISSION_NONE);
	cnc_mission_assign_mission(pair.rust, MISSION_NONE);
	compare("assign none", pair.cpp, pair.rust);

	// QMOVE is translated to MOVE before the difference test.
	pair.cpp.Assign_Mission(MISSION_QMOVE);
	cnc_mission_assign_mission(pair.rust, MISSION_QMOVE);
	compare("assign qmove", pair.cpp, pair.rust);
	check_eq(MISSION_MOVE, (int)pair.cpp.MissionQueue, "qmove becomes move");

	pair.cpp.Set_Mission(MISSION_MOVE);
	cnc_mission_set_mission(pair.rust, MISSION_MOVE);
	pair.cpp.Assign_Mission(MISSION_MOVE);
	cnc_mission_assign_mission(pair.rust, MISSION_MOVE);
	compare("assign current", pair.cpp, pair.rust);

	pair.cpp.Set_Mission(MISSION_NONE);
	cnc_mission_set_mission(pair.rust, MISSION_NONE);
	pair.cpp.Assign_Mission(MISSION_ATTACK);
	cnc_mission_assign_mission(pair.rust, MISSION_ATTACK);
	check_same((int)pair.cpp.Get_Mission(),
	           cnc_mission_get_mission(pair.rust), "queue fallback");

	pair.cpp.Status = 7;
	pair.cpp.Timer = 450;
	cnc_mission_set_timer(pair.rust, 450);
	check_same((int)pair.cpp.Commence(), cnc_mission_commence(pair.rust),
	           "commence answer");
	compare("after commence", pair.cpp, pair.rust);
	check_eq(0, (int)pair.cpp.Timer.DelayTime, "commence resets timer");
	check_eq(0, (int)pair.cpp.Status, "commence resets status");
}

static void case_override()
{
	case_index++;
	set_frame(0);
	Pair pair(RTTI_NONE);

	pair.cpp.Set_Mission(MISSION_GUARD);
	cnc_mission_set_mission(pair.rust, MISSION_GUARD);
	pair.cpp.Assign_Mission(MISSION_HARVEST);
	cnc_mission_assign_mission(pair.rust, MISSION_HARVEST);
	pair.cpp.Override_Mission(MISSION_ATTACK, 0, 0);
	cnc_mission_override_mission(pair.rust, MISSION_ATTACK);
	compare("override with queue", pair.cpp, pair.rust);
	check_same((int)pair.cpp.Restore_Mission(),
	           cnc_mission_restore_mission(pair.rust), "restore answer");
	compare("restored", pair.cpp, pair.rust);

	Pair second(RTTI_NONE);
	second.cpp.Set_Mission(MISSION_STOP);
	cnc_mission_set_mission(second.rust, MISSION_STOP);
	second.cpp.Override_Mission(MISSION_RETREAT, 0, 0);
	cnc_mission_override_mission(second.rust, MISSION_RETREAT);
	compare("override current", second.cpp, second.rust);
	check_same((int)second.cpp.Restore_Mission(),
	           cnc_mission_restore_mission(second.rust),
	           "restore before commence");
	compare("restore before commence", second.cpp, second.rust);

	Pair third(RTTI_NONE);
	third.cpp.Set_Mission(MISSION_STOP);
	cnc_mission_set_mission(third.rust, MISSION_STOP);
	third.cpp.Override_Mission(MISSION_RETREAT, 0, 0);
	cnc_mission_override_mission(third.rust, MISSION_RETREAT);
	third.cpp.Commence();
	cnc_mission_commence(third.rust);
	check_same((int)third.cpp.Restore_Mission(),
	           cnc_mission_restore_mission(third.rust),
	           "restore after commence");
	compare("restore after commence", third.cpp, third.rust);
}

static void case_ai()
{
	case_index++;
	set_frame(0);

	// The paralysis gate: infantry/unit/vessel above ground level return
	// after the base AI.
	for (int rtti = 0; rtti < RTTI_COUNT; rtti++) {
		Pair pair(rtti);
		pair.cpp.Strength = 1;
		cnc_mission_set_strength(pair.rust, 1);
		pair.cpp.Height = 1;
		cnc_mission_set_height(pair.rust, 1);
		pair.cpp.Set_Mission(MISSION_ATTACK);
		cnc_mission_set_mission(pair.rust, MISSION_ATTACK);
		pair.cpp.Timer = 0;
		cnc_mission_set_timer(pair.rust, 0);
		pair.cpp.AI();
		cnc_mission_ai(pair.rust);
		compare("ai above ground", pair.cpp, pair.rust);

		bool paralysed = (rtti == RTTI_INFANTRY || rtti == RTTI_UNIT ||
		                  rtti == RTTI_VESSEL);
		check_eq(paralysed ? 0 : 450, (int)pair.cpp.Timer.DelayTime,
		         "paralysis gate");

		// At ground level every type runs the mission.
		pair.cpp.Height = 0;
		cnc_mission_set_height(pair.rust, 0);
		pair.cpp.AI();
		cnc_mission_ai(pair.rust);
		compare("ai at ground", pair.cpp, pair.rust);
		check_eq(450, (int)pair.cpp.Timer.DelayTime, "mission ran");
	}

	// The strength gate.
	{
		Pair pair(RTTI_NONE);
		pair.cpp.Strength = 0;
		cnc_mission_set_strength(pair.rust, 0);
		pair.cpp.Set_Mission(MISSION_ATTACK);
		cnc_mission_set_mission(pair.rust, MISSION_ATTACK);
		pair.cpp.Timer = 0;
		cnc_mission_set_timer(pair.rust, 0);
		pair.cpp.AI();
		cnc_mission_ai(pair.rust);
		compare("ai without strength", pair.cpp, pair.rust);
		check_eq(0, (int)pair.cpp.Timer.DelayTime, "no mission ran");
	}

	// Every mission value dispatches; every arm answers 450.
	for (int mission = MISSION_NONE; mission < MISSION_COUNT; mission++) {
		set_frame(0);
		Pair pair(RTTI_NONE);
		pair.cpp.Strength = 1;
		cnc_mission_set_strength(pair.rust, 1);
		pair.cpp.Set_Mission((MissionType)mission);
		cnc_mission_set_mission(pair.rust, mission);
		pair.cpp.Timer = 0;
		cnc_mission_set_timer(pair.rust, 0);
		pair.cpp.AI();
		cnc_mission_ai(pair.rust);
		compare("ai dispatch", pair.cpp, pair.rust);
		check_eq(450, (int)pair.cpp.Timer.DelayTime, "arm answers 450");
	}
}

static void compare_control(int index)
{
	MissionControlClass & cpp = MissionControl[index];

	check_same((int)cpp.Mission, cnc_mission_control_mission(index),
	           "control mission");
	unsigned flags = (cpp.IsNoThreat & 1)
		| ((cpp.IsZombie & 1) << 1)
		| ((cpp.IsRecruitable & 1) << 2)
		| ((cpp.IsParalyzed & 1) << 3)
		| ((cpp.IsRetaliate & 1) << 4)
		| ((cpp.IsScatter & 1) << 5);
	check_same(flags, cnc_mission_control_flags(index), "control flags");
	check_same(cpp.Rate.Raw, cnc_mission_control_rate(index), "control rate");
	check_same(cpp.AARate.Raw, cnc_mission_control_aarate(index),
	           "control aarate");
	check_same((int)cpp.Normal_Delay(),
	           cnc_mission_control_normal_delay(index), "normal delay");
	check_same((int)cpp.AA_Delay(), cnc_mission_control_aa_delay(index),
	           "aa delay");
	check_text(cpp.Name(), cnc_mission_control_name(index), "control name");
}

static void case_control_defaults()
{
	case_index++;
	for (int index = 0; index < MISSION_COUNT; index++) {
		MissionControl[index] = MissionControlClass();
		cnc_mission_control_reset(index);
		compare_control(index);
		check_eq(MISSION_NONE, (int)MissionControl[index].Mission,
		         "default mission");
		check_eq(1, (int)MissionControl[index].IsRecruitable,
		         "default recruitable");
		// `.016` is 16 * 65536 / 1000 in the 16.16 word.
		check_eq(16 * 65536 / 1000, (long long)MissionControl[index].Rate.Raw,
		         "default rate");
		check_eq(14, (int)MissionControl[index].Normal_Delay(),
		         "default normal delay");
	}
}

static void case_recruitable()
{
	case_index++;
	for (int index = 0; index < MISSION_COUNT; index++) {
		MissionControl[index] = MissionControlClass();
		cnc_mission_control_reset(index);
	}
	for (int mission = MISSION_NONE; mission < MISSION_COUNT; mission++) {
		check_same((int)MissionClass::Is_Recruitable_Mission((MissionType)mission),
		           cnc_mission_is_recruitable(mission), "default recruitable");
	}

	MissionControl[MISSION_ATTACK].IsRecruitable = 0;
	cnc_mission_control_set(MISSION_ATTACK, MISSION_NONE, 0, 0, 0, 0, 1, 1,
	                        MissionControl[MISSION_ATTACK].Rate.Raw,
	                        MissionControl[MISSION_ATTACK].AARate.Raw);
	check_same(0, (int)MissionClass::Is_Recruitable_Mission(MISSION_ATTACK),
	           "cpp not recruitable");
	check_same(0, cnc_mission_is_recruitable(MISSION_ATTACK),
	           "rust not recruitable");
	check_same(1, (int)MissionClass::Is_Recruitable_Mission(MISSION_GUARD),
	           "cpp other recruitable");
	check_same(1, cnc_mission_is_recruitable(MISSION_GUARD),
	           "rust other recruitable");
	MissionControl[MISSION_ATTACK] = MissionControlClass();
	cnc_mission_control_reset(MISSION_ATTACK);
}

static void case_read_ini()
{
	case_index++;
	MissionControlClass & cpp = MissionControl[0];
	cpp = MissionControlClass();
	cnc_mission_control_reset(0);
	cpp.Mission = MISSION_GUARD;
	cnc_mission_control_set(0, MISSION_GUARD, 0, 0, 1, 0, 1, 1,
	                        cpp.Rate.Raw, cpp.AARate.Raw);

	// Absent section: false.
	CNC_Mission_Ini_Reset();
	cnc_mission_ini_reset();
	CCINIClass absent;
	check_same((int)cpp.Read_INI(absent), cnc_mission_control_read_ini(0),
	           "absent read");
	check_eq(0, (int)cpp.Read_INI(absent), "absent answers false");
	compare_control(0);

	// Present section: the six booleans and both fixed readers.
	CNC_Mission_Ini_Reset();
	cnc_mission_ini_reset();
	const char * bools[][2] = {
		{"NoThreat", "Y"}, {"Zombie", "T"}, {"Recruitable", "N"},
		{"Paralyzed", "1"}, {"Retaliate", "F"}, {"Scatter", "0"},
	};
	for (auto & pair : bools) {
		CNC_Mission_Ini_Set("Guard", pair[0], pair[1]);
		cnc_mission_ini_set("Guard", pair[0], pair[1]);
	}
	CNC_Mission_Ini_Set("Guard", "Rate", ".020");
	cnc_mission_ini_set("Guard", "Rate", ".020");

	CCINIClass ini;
	check_same((int)cpp.Read_INI(ini), cnc_mission_control_read_ini(0),
	           "present read");
	compare_control(0);
	check_eq(1, (int)cpp.IsNoThreat, "NoThreat");
	check_eq(0, (int)cpp.IsRecruitable, "Recruitable");
	check_eq(20 * 65536 / 1000, (long long)cpp.Rate.Raw, "Rate");
	// `AARate` absent: zero then falls back to `Rate`.
	check_eq((long long)cpp.Rate.Raw, (long long)cpp.AARate.Raw,
	         "AARate fallback");

	// Explicit AARate is kept.
	CNC_Mission_Ini_Reset();
	cnc_mission_ini_reset();
	CNC_Mission_Ini_Set("Guard", "Rate", ".020");
	cnc_mission_ini_set("Guard", "Rate", ".020");
	CNC_Mission_Ini_Set("Guard", "AARate", ".040");
	cnc_mission_ini_set("Guard", "AARate", ".040");
	check_same((int)cpp.Read_INI(ini), cnc_mission_control_read_ini(0),
	           "explicit aarate read");
	compare_control(0);
	check_eq(40 * 65536 / 1000, (long long)cpp.AARate.Raw, "explicit AARate");

	cpp = MissionControlClass();
	cnc_mission_control_reset(0);
}

static void case_timer()
{
	case_index++;
	set_frame(10);
	Pair pair(RTTI_NONE);

	pair.cpp.Timer = 450;
	cnc_mission_set_timer(pair.rust, 450);
	compare("timer armed", pair.cpp, pair.rust);

	set_frame(200);
	compare("timer counting", pair.cpp, pair.rust);
	check_eq(260, (int)pair.cpp.Timer.Value(), "shipped countdown");

	set_frame(1000);
	compare("timer clamped", pair.cpp, pair.rust);
	check_eq(0, (int)pair.cpp.Timer.Value(), "never negative");
}

int main()
{
	case_fresh();
	case_names();
	case_delays();
	case_queue();
	case_override();
	case_ai();
	case_control_defaults();
	case_recruitable();
	case_read_ini();
	case_timer();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
