// Differential test: `LogicClass` from REDALERT/LOGIC.CPP vs the cpp2rust
// translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/logic/`; the Rust side is `rust/cnc_logic`. Both are driven
// with the same frame clock, house/team/factory/trigger/object fixture and
// timer values, and every observable -- the recorder's counters, its event
// order, the map flasher, the two countdowns, the object vector and the
// trigger list -- is compared field by field.
//
// What is worth pinning, read off the shipped function:
//
//   * `FramesPerSecond` is bumped, then `Scen.Do_Fade_AI`, then the trigger
//     scan, then the mission-timer voice reminders;
//   * the trigger scan tests `TEVENT_GLOBAL_SET`/`TEVENT_GLOBAL_CLEAR` only
//     when `IsGlobalChanged`, `TEVENT_ALL_BRIDGES_DESTROYED` only when
//     `IsBridgeChanged`, then `TEVENT_TIME`, then
//     `TEVENT_MISSION_TIMER_EXPIRED` when the timer is active at zero; a true
//     `Spring` skips the rest of that trigger (`continue`);
//   * the mission timer speaks `VOX_TIME_1`..`VOX_TIME_40` at the shipped
//     one-minute multiples and sets `Map.FlasherTimer = 7`;
//   * an active timer at zero stops and flags the map for redraw;
//   * the change flags are cleared after the scan;
//   * shadow growth runs only for `IsShadowGrow && ShroudRate != 0` with the
//     shroud timer at zero, sets `TICKS_PER_MINUTE * ShroudRate`, and in a
//     GlyphX multiplayer game encroaches only the human players;
//   * teams, then the time-quake sound/shake, then the vortex, then object AI
//     (with the `count_diff < 0` index correction), then
//     `HouseClass::Recalc_Attributes`, then `Map.Logic`, then factories, then
//     the `HOUSE_FIRST..HOUSE_COUNT` house scan;
//   * the time-quake damage is `(int)Class_Of().MaxStrength * QuakeDamagePercent`
//     over the shipped 16.16 `fixed` product;
//   * `Detach` removes every trigger whose `As_Trigger` matches the target and
//     adjusts the index; `Clear_Recently_Created_Bits` clears the flag.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "logic.h"

struct Record {
	int fade_ai;
	int trigger_springs;
	int trigger_deletes;
	int speak_calls;
	int speak_last;
	int sound_effect;
	int shake;
	int map_logic;
	int map_redraw;
	int map_encroach;
	int recalc;
	int object_ai;
	int team_ai;
	int factory_ai;
	int house_ai;
	int take_damage_calls;
	int take_damage_total;
	int vortex_ai;
	int event_count;
	int events[512];
};

extern "C" {
void *cnc_logic_create(void);
void cnc_logic_destroy(void *logic);
void cnc_logic_ai(void *logic);
void cnc_logic_detach(void *logic, int kind, int value);
void cnc_logic_clear_recently(void *logic);
void cnc_logic_reset(void);
void cnc_logic_set_frame(int frame);
void cnc_logic_set_game(int game);
void cnc_logic_set_flags(int global, int bridge);
void cnc_logic_set_shadow(int grow, unsigned rate_raw);
void cnc_logic_set_quake(int on, unsigned percent_raw);
void cnc_logic_set_timer(int which, unsigned delay, unsigned started);
void cnc_logic_set_house(int house, int present, int active, int human);
void cnc_logic_set_player_ptr(int house);
void cnc_logic_add_player(int house);
void cnc_logic_add_team(int id);
void cnc_logic_add_factory(int id);
void cnc_logic_add_trigger(int id);
void cnc_logic_set_spring_true(int trigger, int event);
void cnc_logic_set_remove_on_ai(int id);
void cnc_logic_set_active_logic(void *logic);
void cnc_logic_add_object(void *logic, int id, int active, int limbo,
                          int recently, int strength, int max_strength);
const Record *cnc_logic_record(void);
int cnc_logic_map_flasher(void);
unsigned cnc_logic_timer_value(int which);
int cnc_logic_timer_active(int which);
int cnc_logic_logic_count(const void *logic);
int cnc_logic_trigger_count(void);
int cnc_logic_trigger_id(int index);
int cnc_logic_object_recently(const void *logic, int index);
int cnc_logic_object_id(const void *logic, int index);

// The C++ stub's fixture entry points.
const Record *CNC_LogicCpp_Record(void);
void CNC_LogicCpp_Reset(void);
void CNC_LogicCpp_Set_Frame(int frame);
void CNC_LogicCpp_Set_Game(int game);
void CNC_LogicCpp_Set_Flags(int global, int bridge);
void CNC_LogicCpp_Set_Shadow(int grow, unsigned rate_raw);
void CNC_LogicCpp_Set_Quake(int on, unsigned percent_raw);
void CNC_LogicCpp_Set_Timer(int which, unsigned delay, unsigned started);
void CNC_LogicCpp_Set_House(int house, int present, int active, int human);
void CNC_LogicCpp_Set_Player_Ptr(int house);
void CNC_LogicCpp_Add_Player(int house);
void CNC_LogicCpp_Add_Team(int id);
void CNC_LogicCpp_Add_Factory(int id);
void CNC_LogicCpp_Add_Trigger(int id);
void CNC_LogicCpp_Set_Spring_True(int trigger, int event);
void CNC_LogicCpp_Set_Remove_On_AI(int id);
void CNC_LogicCpp_Set_Active_Logic(LogicClass *logic);
void CNC_LogicCpp_Add_Object(LogicClass *logic, int id, int active, int limbo,
                             int recently, int strength, int max_strength);
int CNC_LogicCpp_Map_Flasher(void);
unsigned CNC_LogicCpp_Timer_Value(int which);
int CNC_LogicCpp_Timer_Active(int which);
int CNC_LogicCpp_Logic_Count(LogicClass *logic);
int CNC_LogicCpp_Trigger_Count(void);
int CNC_LogicCpp_Trigger_Id(int index);
int CNC_LogicCpp_Object_Recently(LogicClass *logic, int index);
int CNC_LogicCpp_Object_Id(LogicClass *logic, int index);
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

void both_reset()
{
	CNC_LogicCpp_Reset();
	cnc_logic_reset();
}

void both_frame(int frame)
{
	CNC_LogicCpp_Set_Frame(frame);
	cnc_logic_set_frame(frame);
}

void both_game(int game)
{
	CNC_LogicCpp_Set_Game(game);
	cnc_logic_set_game(game);
}

void both_flags(int global, int bridge)
{
	CNC_LogicCpp_Set_Flags(global, bridge);
	cnc_logic_set_flags(global, bridge);
}

void both_shadow(int grow, unsigned rate_raw)
{
	CNC_LogicCpp_Set_Shadow(grow, rate_raw);
	cnc_logic_set_shadow(grow, rate_raw);
}

void both_quake(int on, unsigned percent_raw)
{
	CNC_LogicCpp_Set_Quake(on, percent_raw);
	cnc_logic_set_quake(on, percent_raw);
}

void both_timer(int which, unsigned delay, unsigned started)
{
	CNC_LogicCpp_Set_Timer(which, delay, started);
	cnc_logic_set_timer(which, delay, started);
}

void both_house(int house, int present, int active, int human)
{
	CNC_LogicCpp_Set_House(house, present, active, human);
	cnc_logic_set_house(house, present, active, human);
}

void both_player_ptr(int house)
{
	CNC_LogicCpp_Set_Player_Ptr(house);
	cnc_logic_set_player_ptr(house);
}

void both_add_player(int house)
{
	CNC_LogicCpp_Add_Player(house);
	cnc_logic_add_player(house);
}

void both_add_team(int id)
{
	CNC_LogicCpp_Add_Team(id);
	cnc_logic_add_team(id);
}

void both_add_factory(int id)
{
	CNC_LogicCpp_Add_Factory(id);
	cnc_logic_add_factory(id);
}

void both_add_trigger(int id)
{
	CNC_LogicCpp_Add_Trigger(id);
	cnc_logic_add_trigger(id);
}

void both_spring_true(int trigger, int event)
{
	CNC_LogicCpp_Set_Spring_True(trigger, event);
	cnc_logic_set_spring_true(trigger, event);
}

void both_remove_on_ai(int id)
{
	CNC_LogicCpp_Set_Remove_On_AI(id);
	cnc_logic_set_remove_on_ai(id);
}

void both_add_object(LogicClass *cpp_logic, void *rust_logic, int id,
                     int active, int limbo, int recently, int strength,
                     int max_strength)
{
	CNC_LogicCpp_Add_Object(cpp_logic, id, active, limbo, recently, strength,
	                        max_strength);
	cnc_logic_add_object(rust_logic, id, active, limbo, recently, strength,
	                     max_strength);
}

void compare_record()
{
	const Record *a = CNC_LogicCpp_Record();
	const Record *b = cnc_logic_record();
	check_same(a->fade_ai, b->fade_ai, "fade_ai");
	check_same(a->trigger_springs, b->trigger_springs, "trigger_springs");
	check_same(a->trigger_deletes, b->trigger_deletes, "trigger_deletes");
	check_same(a->speak_calls, b->speak_calls, "speak_calls");
	check_same(a->speak_last, b->speak_last, "speak_last");
	check_same(a->sound_effect, b->sound_effect, "sound_effect");
	check_same(a->shake, b->shake, "shake");
	check_same(a->map_logic, b->map_logic, "map_logic");
	check_same(a->map_redraw, b->map_redraw, "map_redraw");
	check_same(a->map_encroach, b->map_encroach, "map_encroach");
	check_same(a->recalc, b->recalc, "recalc");
	check_same(a->object_ai, b->object_ai, "object_ai");
	check_same(a->team_ai, b->team_ai, "team_ai");
	check_same(a->factory_ai, b->factory_ai, "factory_ai");
	check_same(a->house_ai, b->house_ai, "house_ai");
	check_same(a->take_damage_calls, b->take_damage_calls, "take_damage_calls");
	check_same(a->take_damage_total, b->take_damage_total, "take_damage_total");
	check_same(a->vortex_ai, b->vortex_ai, "vortex_ai");
	check_same(a->event_count, b->event_count, "event_count");
	int count = a->event_count < b->event_count ? a->event_count : b->event_count;
	if (count > 512) count = 512;
	for (int i = 0; i < count; i++) {
		check_same(a->events[i], b->events[i], "event order");
	}
}

void compare_state(LogicClass *cpp_logic, void *rust_logic)
{
	check_same(CNC_LogicCpp_Map_Flasher(), cnc_logic_map_flasher(),
	           "map flasher");
	for (int which = 0; which < 2; which++) {
		check_same(CNC_LogicCpp_Timer_Value(which), cnc_logic_timer_value(which),
		           "timer value");
		check_same(CNC_LogicCpp_Timer_Active(which), cnc_logic_timer_active(which),
		           "timer active");
	}
	int count = CNC_LogicCpp_Logic_Count(cpp_logic);
	check_same(count, cnc_logic_logic_count(rust_logic), "logic count");
	for (int i = 0; i < count; i++) {
		check_same(CNC_LogicCpp_Object_Id(cpp_logic, i),
		           cnc_logic_object_id(rust_logic, i), "object id");
		check_same(CNC_LogicCpp_Object_Recently(cpp_logic, i),
		           cnc_logic_object_recently(rust_logic, i), "object recent");
	}
	int triggers = CNC_LogicCpp_Trigger_Count();
	check_same(triggers, cnc_logic_trigger_count(), "trigger count");
	for (int i = 0; i < triggers; i++) {
		check_same(CNC_LogicCpp_Trigger_Id(i), cnc_logic_trigger_id(i),
		           "trigger id");
	}
}

void run_ai(LogicClass *cpp_logic, void *rust_logic)
{
	CNC_LogicCpp_Set_Active_Logic(cpp_logic);
	cnc_logic_set_active_logic(rust_logic);
	cpp_logic->AI();
	cnc_logic_ai(rust_logic);
}

struct Fixture {
	LogicClass cpp;
	void *rust;
	Fixture() : rust(cnc_logic_create()) {}
	~Fixture() { cnc_logic_destroy(rust); }
};

// ---------------------------------------------------------------------------
// The cases.
// ---------------------------------------------------------------------------

void case_empty()
{
	both_reset();
	both_frame(0);
	both_house(HOUSE_GOOD, 1, 1, 1);
	both_house(HOUSE_NEUTRAL, 1, 1, 0);
	both_house(HOUSE_JP, 1, 0, 0);
	Fixture f;
	run_ai(&f.cpp, f.rust);
	check_eq(0, f.cpp.Count(), "shipped object count");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_trigger_scan()
{
	both_reset();
	both_frame(100);
	both_flags(1, 1);
	both_timer(0, 0, 100); // active at zero
	both_add_trigger(0);
	both_add_trigger(1);
	both_add_trigger(2);
	both_spring_true(1, TEVENT_GLOBAL_CLEAR);
	Fixture f;
	run_ai(&f.cpp, f.rust);
	// Trigger 0: set, clear, bridge, time, expired. Trigger 1: set, clear
	// (true) then continue. Trigger 2: the same five.
	check_eq(12, CNC_LogicCpp_Record()->trigger_springs,
	         "shipped spring count");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_timer_voices()
{
	static const int values[] = {
		900, 1800, 2700, 3600, 4500, 9000, 18000, 27000, 36000, 1234,
	};
	for (unsigned i = 0; i < sizeof(values) / sizeof(values[0]); i++) {
		case_index++;
		both_reset();
		both_frame(50);
		both_timer(0, (unsigned)values[i], 50);
		Fixture f;
		run_ai(&f.cpp, f.rust);
		check_same(CNC_LogicCpp_Map_Flasher(), cnc_logic_map_flasher(),
		           "flasher per timer");
		compare_record();
		compare_state(&f.cpp, f.rust);
	}
}

void case_timer_expired()
{
	both_reset();
	both_frame(200);
	both_timer(0, 0, 200);
	Fixture f;
	run_ai(&f.cpp, f.rust);
	check_eq(0, CNC_LogicCpp_Timer_Active(0), "shipped timer stops");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_shadow_normal()
{
	both_reset();
	both_frame(10);
	both_shadow(1, 0x00008000U); // 0.5
	both_timer(1, 0, 10);
	both_game(GAME_NORMAL);
	both_house(HOUSE_GOOD, 1, 1, 1);
	both_player_ptr(HOUSE_GOOD);
	Fixture f;
	run_ai(&f.cpp, f.rust);
	check_same(CNC_LogicCpp_Timer_Value(1), cnc_logic_timer_value(1),
	           "shroud timer value");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_shadow_multiplayer()
{
	both_reset();
	both_frame(10);
	both_shadow(1, 0x00010000U); // 1.0
	both_timer(1, 0, 10);
	both_game(GAME_GLYPHX_MULTIPLAYER);
	both_house(HOUSE_GOOD, 1, 1, 1);
	both_house(HOUSE_MULTI1, 1, 1, 1);
	both_house(HOUSE_MULTI2, 1, 1, 0);
	both_add_player(HOUSE_GOOD);
	both_add_player(HOUSE_MULTI1);
	both_add_player(HOUSE_MULTI2);
	Fixture f;
	run_ai(&f.cpp, f.rust);
	check_eq(2, CNC_LogicCpp_Record()->map_encroach,
	         "shipped human encroach count");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_quake()
{
	both_reset();
	both_frame(0);
	both_quake(1, 0x00008000U); // 0.5
	Fixture f;
	both_add_object(&f.cpp, f.rust, 0, 1, 0, 0, 100, 200);
	both_add_object(&f.cpp, f.rust, 1, 0, 0, 0, 100, 200); // inactive
	both_add_object(&f.cpp, f.rust, 2, 1, 1, 0, 100, 200); // limbo
	both_add_object(&f.cpp, f.rust, 3, 1, 0, 0, 0, 200);   // no strength
	both_add_object(&f.cpp, f.rust, 4, 1, 0, 0, 50, 101);  // odd product
	run_ai(&f.cpp, f.rust);
	check_eq(2, CNC_LogicCpp_Record()->take_damage_calls,
	         "shipped damage count");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_object_removal()
{
	both_reset();
	both_frame(0);
	Fixture f;
	both_add_object(&f.cpp, f.rust, 10, 1, 0, 0, 10, 10);
	both_add_object(&f.cpp, f.rust, 11, 1, 0, 0, 10, 10);
	both_add_object(&f.cpp, f.rust, 12, 1, 0, 0, 10, 10);
	both_remove_on_ai(11);
	run_ai(&f.cpp, f.rust);
	check_eq(2, CNC_LogicCpp_Logic_Count(&f.cpp), "shipped removal");
	check_eq(12, CNC_LogicCpp_Object_Id(&f.cpp, 1), "shipped shifted id");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_detach()
{
	both_reset();
	Fixture f;
	both_add_trigger(0);
	both_add_trigger(1);
	both_add_trigger(2);
	f.cpp.Detach(Build_Target(RTTI_TRIGGER, 1), true);
	cnc_logic_detach(f.rust, RTTI_TRIGGER, 1);
	check_eq(2, CNC_LogicCpp_Trigger_Count(), "shipped trigger purge");
	check_eq(2, CNC_LogicCpp_Trigger_Id(1), "shipped trigger shift");
	compare_record();
	compare_state(&f.cpp, f.rust);

	// A non-trigger target leaves the list alone.
	f.cpp.Detach(Build_Target(RTTI_UNIT, 0), true);
	cnc_logic_detach(f.rust, RTTI_UNIT, 0);
	check_eq(2, CNC_LogicCpp_Trigger_Count(), "shipped non-trigger detach");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_clear_recent()
{
	both_reset();
	Fixture f;
	both_add_object(&f.cpp, f.rust, 0, 1, 0, 1, 10, 10);
	both_add_object(&f.cpp, f.rust, 1, 1, 0, 0, 10, 10);
	f.cpp.Clear_Recently_Created_Bits();
	cnc_logic_clear_recently(f.rust);
	check_eq(0, CNC_LogicCpp_Object_Recently(&f.cpp, 0), "shipped clear");
	check_eq(0, CNC_LogicCpp_Object_Recently(&f.cpp, 1), "shipped clear two");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

void case_teams_factories()
{
	both_reset();
	both_frame(0);
	both_add_team(3);
	both_add_team(4);
	both_add_factory(5);
	Fixture f;
	both_add_object(&f.cpp, f.rust, 6, 1, 0, 0, 10, 10);
	run_ai(&f.cpp, f.rust);
	check_eq(2, CNC_LogicCpp_Record()->team_ai, "shipped team count");
	check_eq(1, CNC_LogicCpp_Record()->factory_ai, "shipped factory count");
	compare_record();
	compare_state(&f.cpp, f.rust);
}

} // namespace

int main()
{
	case_empty();
	case_trigger_scan();
	case_timer_voices();
	case_timer_expired();
	case_shadow_normal();
	case_shadow_multiplayer();
	case_quake();
	case_object_removal();
	case_detach();
	case_clear_recent();
	case_teams_factories();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
