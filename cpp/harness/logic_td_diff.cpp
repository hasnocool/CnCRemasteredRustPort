// Differential harness for the Tiberian Dawn `LogicClass` unit.
//
// The C++ side is the shipped `LOGIC.CPP` compiled against the closure stub;
// the Rust side is `rust/cnc_logic_td`. Both are driven with the same games,
// houses, objects, timers and random picks, and every recorded dispatch, scan
// word, timer value and object flag is compared field by field.
//
// What is pinned:
//   * the AI order: crate regeneration, teams, objects, units, infantry,
//     aircraft, buildings, map logic, factories, houses;
//   * the normal-game gate `!House->IsHuman || IsDiscoveredByPlayer` and the
//     multiplayer gate that scans every locked object;
//   * the scan words are `1L << Class->Type`, active only when `!IsInLimbo`;
//   * the crate delay is `TICKS_PER_MINUTE * Random_Pick(7, 15)` = 900 * pick;
//   * the house dispatch is `HOUSE_FIRST..HOUSE_COUNT` in a normal game and
//     `HOUSE_MULTI1..HOUSE_COUNT` plus neutral and JP in a multiplayer game;
//   * `Clear_Recently_Created_Bits` clears every object in the layer;
//   * a deletion during an object's AI does not skip the next object.

#include "logic.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

struct CNC_Logic_Record {
	int TeamAICalls;
	int TeamAI[16];

	int ObjectAICalls;
	int ObjectAI[32];

	int CrateCalls;
	int MapLogicCalls;

	int FactoryAICalls;
	int FactoryAI[16];

	int HouseAICalls;
	int HouseAI[16];

	int RandomCalls;
	int RandomLow[8];
	int RandomHigh[8];

	int EventCalls;
	int Event[64];
};

extern "C" {
void CNC_LogicCpp_Reset(void);
void CNC_LogicCpp_Set_Game(int game);
void CNC_LogicCpp_Set_CrateMaker(int on);
void CNC_LogicCpp_Set_Frame(int frame);
void CNC_LogicCpp_Set_CrateTimer(int delay);
void CNC_LogicCpp_Set_Random(int value);
void CNC_LogicCpp_Set_House(int house, int present, int active, int human);
void CNC_LogicCpp_Set_Remove_On_AI(int id);
void CNC_LogicCpp_Set_Active_Logic(LogicClass *logic);
unsigned long CNC_LogicCpp_House_Scan(int house, int which);
long CNC_LogicCpp_Timer_Value(void);
const CNC_Logic_Record *CNC_LogicCpp_Record(void);

void *cnc_logic_td_create(void);
void cnc_logic_td_destroy(void *logic);
void cnc_logic_td_ai(void *logic);
void cnc_logic_td_clear_recently_created_bits(void *logic);
void cnc_logic_td_reset(void);
void cnc_logic_td_set_game(int game);
void cnc_logic_td_set_crate_maker(int on);
void cnc_logic_td_set_frame(int64_t frame);
void cnc_logic_td_set_crate_timer(int64_t delay);
void cnc_logic_td_set_random(int value);
void cnc_logic_td_set_house(int house, int present, int active, int human);
void cnc_logic_td_set_remove_on_ai(int id);
void cnc_logic_td_add_unit(int id, int locked, int discovered, int limbo, int house, int type);
void cnc_logic_td_add_infantry(int id, int locked, int discovered, int limbo, int house, int type);
void cnc_logic_td_add_aircraft(int id, int locked, int discovered, int limbo, int house, int type);
void cnc_logic_td_add_building(int id, int locked, int discovered, int limbo, int house, int type);
void cnc_logic_td_add_team(int id);
void cnc_logic_td_add_factory(int id);
void *cnc_logic_td_add_logic_object(void *logic, int id, int recent, int house, int type);
const CNC_Logic_Record *cnc_logic_td_record(void);
uint64_t cnc_logic_td_house_scan(int house, int which);
int64_t cnc_logic_td_timer_value(void);
int cnc_logic_td_logic_count(const void *logic);
int cnc_logic_td_object_recently_created(const void *logic, int index);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

void check_u64(uint64_t expected, uint64_t actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %llu, got %llu)\n",
			case_index, what,
			(unsigned long long)expected, (unsigned long long)actual);
	}
}

/* Fixture objects for the C++ side. */
ObjectTypeClass Types[16];
UnitClass UnitStore[64];
InfantryClass InfantryStore[64];
AircraftClass AircraftStore[64];
BuildingClass BuildingStore[64];
TeamClass TeamStore[64];
FactoryClass FactoryStore[64];
ObjectClass LogicStore[64];
int UnitCursor;
int InfantryCursor;
int AircraftCursor;
int BuildingCursor;
int TeamCursor;
int FactoryCursor;
int LogicCursor;

void reset_cursors()
{
	UnitCursor = InfantryCursor = AircraftCursor = 0;
	BuildingCursor = TeamCursor = FactoryCursor = LogicCursor = 0;
}

void both_reset()
{
	CNC_LogicCpp_Reset();
	cnc_logic_td_reset();
	reset_cursors();
}

void both_game(int game)
{
	CNC_LogicCpp_Set_Game(game);
	cnc_logic_td_set_game(game);
}

void both_crate_maker(int on)
{
	CNC_LogicCpp_Set_CrateMaker(on);
	cnc_logic_td_set_crate_maker(on);
}

void both_frame(int frame)
{
	CNC_LogicCpp_Set_Frame(frame);
	cnc_logic_td_set_frame(frame);
}

void both_timer(int delay)
{
	CNC_LogicCpp_Set_CrateTimer(delay);
	cnc_logic_td_set_crate_timer(delay);
}

void both_random(int value)
{
	CNC_LogicCpp_Set_Random(value);
	cnc_logic_td_set_random(value);
}

void both_house(int house, int present, int active, int human)
{
	CNC_LogicCpp_Set_House(house, present, active, human);
	cnc_logic_td_set_house(house, present, active, human);
}

void both_remove_on_ai(int id)
{
	CNC_LogicCpp_Set_Remove_On_AI(id);
	cnc_logic_td_set_remove_on_ai(id);
}

void set_object(ObjectClass &object, int id, int locked, int discovered,
	int limbo, int house, int type)
{
	object.FixtureId = id;
	object.IsLocked = locked != 0;
	object.IsDiscoveredByPlayer = discovered != 0;
	object.IsInLimbo = limbo != 0;
	object.IsRecentlyCreated = false;
	object.House = (house >= 0) ? HouseClass::As_Pointer((HousesType)house) : 0;
	if (type >= 0) {
		Types[type].Type = type;
		object.Class = &Types[type];
	} else {
		object.Class = 0;
	}
}

void cpp_add_unit(int id, int locked, int discovered, int limbo, int house, int type)
{
	UnitClass &object = UnitStore[UnitCursor++];
	set_object(object, id, locked, discovered, limbo, house, type);
	Units.Items[Units.ActiveCount++] = &object;
}

void cpp_add_infantry(int id, int locked, int discovered, int limbo, int house, int type)
{
	InfantryClass &object = InfantryStore[InfantryCursor++];
	set_object(object, id, locked, discovered, limbo, house, type);
	Infantry.Items[Infantry.ActiveCount++] = &object;
}

void cpp_add_aircraft(int id, int locked, int discovered, int limbo, int house, int type)
{
	AircraftClass &object = AircraftStore[AircraftCursor++];
	set_object(object, id, locked, discovered, limbo, house, type);
	Aircraft.Items[Aircraft.ActiveCount++] = &object;
}

void cpp_add_building(int id, int locked, int discovered, int limbo, int house, int type)
{
	BuildingClass &object = BuildingStore[BuildingCursor++];
	set_object(object, id, locked, discovered, limbo, house, type);
	Buildings.Items[Buildings.ActiveCount++] = &object;
}

void cpp_add_team(int id)
{
	TeamClass &object = TeamStore[TeamCursor++];
	object.FixtureId = id;
	Teams.Items[Teams.ActiveCount++] = &object;
}

void cpp_add_factory(int id)
{
	FactoryClass &object = FactoryStore[FactoryCursor++];
	object.FixtureId = id;
	Factories.Items[Factories.ActiveCount++] = &object;
}

void cpp_add_logic_object(LogicClass &logic, int id, int recent, int house, int type)
{
	ObjectClass &object = LogicStore[LogicCursor++];
	set_object(object, id, 0, 0, 0, house, type);
	object.IsRecentlyCreated = recent != 0;
	logic.Items[logic.ActiveCount++] = &object;
}

void both_add_unit(int id, int locked, int discovered, int limbo, int house, int type)
{
	cpp_add_unit(id, locked, discovered, limbo, house, type);
	cnc_logic_td_add_unit(id, locked, discovered, limbo, house, type);
}

void both_add_infantry(int id, int locked, int discovered, int limbo, int house, int type)
{
	cpp_add_infantry(id, locked, discovered, limbo, house, type);
	cnc_logic_td_add_infantry(id, locked, discovered, limbo, house, type);
}

void both_add_aircraft(int id, int locked, int discovered, int limbo, int house, int type)
{
	cpp_add_aircraft(id, locked, discovered, limbo, house, type);
	cnc_logic_td_add_aircraft(id, locked, discovered, limbo, house, type);
}

void both_add_building(int id, int locked, int discovered, int limbo, int house, int type)
{
	cpp_add_building(id, locked, discovered, limbo, house, type);
	cnc_logic_td_add_building(id, locked, discovered, limbo, house, type);
}

void both_add_team(int id)
{
	cpp_add_team(id);
	cnc_logic_td_add_team(id);
}

void both_add_factory(int id)
{
	cpp_add_factory(id);
	cnc_logic_td_add_factory(id);
}

void compare_record(const char *label)
{
	const CNC_Logic_Record &cpp = *CNC_LogicCpp_Record();
	const CNC_Logic_Record &rust = *cnc_logic_td_record();

	check_eq(cpp.TeamAICalls, rust.TeamAICalls, label);
	check_eq(cpp.ObjectAICalls, rust.ObjectAICalls, label);
	check_eq(cpp.CrateCalls, rust.CrateCalls, label);
	check_eq(cpp.MapLogicCalls, rust.MapLogicCalls, label);
	check_eq(cpp.FactoryAICalls, rust.FactoryAICalls, label);
	check_eq(cpp.HouseAICalls, rust.HouseAICalls, label);
	check_eq(cpp.RandomCalls, rust.RandomCalls, label);
	check_eq(cpp.EventCalls, rust.EventCalls, label);

	for (int i = 0; i < cpp.TeamAICalls && i < 16; i++) {
		check_eq(cpp.TeamAI[i], rust.TeamAI[i], "team AI sequence");
	}
	for (int i = 0; i < cpp.ObjectAICalls && i < 32; i++) {
		check_eq(cpp.ObjectAI[i], rust.ObjectAI[i], "object AI sequence");
	}
	for (int i = 0; i < cpp.FactoryAICalls && i < 16; i++) {
		check_eq(cpp.FactoryAI[i], rust.FactoryAI[i], "factory AI sequence");
	}
	for (int i = 0; i < cpp.HouseAICalls && i < 16; i++) {
		check_eq(cpp.HouseAI[i], rust.HouseAI[i], "house AI sequence");
	}
	for (int i = 0; i < cpp.RandomCalls && i < 8; i++) {
		check_eq(cpp.RandomLow[i], rust.RandomLow[i], "random low");
		check_eq(cpp.RandomHigh[i], rust.RandomHigh[i], "random high");
	}
	for (int i = 0; i < cpp.EventCalls && i < 64; i++) {
		check_eq(cpp.Event[i], rust.Event[i], "event sequence");
	}
}

void compare_houses(const char *label)
{
	for (int house = 0; house < HOUSE_COUNT; house++) {
		for (int which = 0; which < 8; which++) {
			uint64_t cpp = (uint64_t)CNC_LogicCpp_House_Scan(house, which);
			uint64_t rust = cnc_logic_td_house_scan(house, which);
			check_u64(cpp, rust, label);
		}
	}
}

void compare_timer(const char *label)
{
	check_eq((int)CNC_LogicCpp_Timer_Value(),
		(int)cnc_logic_td_timer_value(), label);
}

// --- cases ----------------------------------------------------------------

void case_normal_dispatch()
{
	case_index++;
	both_reset();
	both_game(GAME_NORMAL);
	both_add_team(11);
	both_add_team(12);
	both_add_factory(21);
	both_add_factory(22);
	both_house(HOUSE_GOOD, 1, 1, 1);
	both_house(HOUSE_BAD, 1, 0, 0);

	LogicClass logic;
	CNC_LogicCpp_Set_Active_Logic(&logic);
	cpp_add_logic_object(logic, 31, 0, HOUSE_GOOD, 1);
	cpp_add_logic_object(logic, 32, 0, HOUSE_GOOD, 2);
	void *rust = cnc_logic_td_create();
	cnc_logic_td_add_logic_object(rust, 31, 0, HOUSE_GOOD, 1);
	cnc_logic_td_add_logic_object(rust, 32, 0, HOUSE_GOOD, 2);

	logic.AI();
	cnc_logic_td_ai(rust);

	compare_record("normal dispatch");
	compare_houses("normal dispatch");
	check_eq(logic.ActiveCount, cnc_logic_td_logic_count(rust),
		"layer count after AI");
	cnc_logic_td_destroy(rust);
}

void case_crate_multiplayer()
{
	case_index++;
	int picks[] = {7, 10, 15};
	for (int i = 0; i < 3; i++) {
		both_reset();
		both_game(1);
		both_crate_maker(1);
		both_frame(10);
		both_timer(0);
		both_random(picks[i]);

		LogicClass logic;
		void *rust = cnc_logic_td_create();
		CNC_LogicCpp_Set_Active_Logic(&logic);
		logic.AI();
		cnc_logic_td_ai(rust);

		compare_record("crate multiplayer");
		compare_timer("crate multiplayer");
		check_eq(900 * picks[i], (int)CNC_LogicCpp_Timer_Value(),
			"the shipped 900 * pick delay");
		check_eq(900 * picks[i], (int)cnc_logic_td_timer_value(),
			"the Rust 900 * pick delay");
		cnc_logic_td_destroy(rust);
	}
}

void case_crate_not_expired()
{
	case_index++;
	both_reset();
	both_game(1);
	both_crate_maker(1);
	both_frame(0);
	both_timer(5);

	LogicClass logic;
	void *rust = cnc_logic_td_create();
	CNC_LogicCpp_Set_Active_Logic(&logic);
	logic.AI();
	cnc_logic_td_ai(rust);

	compare_record("crate not expired");
	compare_timer("crate not expired");
	check_eq(5, (int)CNC_LogicCpp_Timer_Value(), "the untouched delay");
	cnc_logic_td_destroy(rust);
}

void case_normal_scan_gate()
{
	case_index++;
	both_reset();
	both_game(GAME_NORMAL);
	both_house(HOUSE_GOOD, 1, 1, 1);
	both_house(HOUSE_BAD, 1, 0, 0);
	both_add_unit(41, 1, 0, 0, HOUSE_GOOD, 3);    // human, undiscovered: skip
	both_add_infantry(42, 1, 1, 0, HOUSE_GOOD, 4); // human, discovered: scan
	both_add_aircraft(43, 1, 0, 1, HOUSE_BAD, 5); // AI, in limbo: only new
	both_add_building(44, 0, 0, 0, HOUSE_BAD, 6); // unlocked: skip

	LogicClass logic;
	void *rust = cnc_logic_td_create();
	CNC_LogicCpp_Set_Active_Logic(&logic);
	logic.AI();
	cnc_logic_td_ai(rust);

	compare_record("normal scan gate");
	compare_houses("normal scan gate");
	check_u64(1u << 4, (uint64_t)CNC_LogicCpp_House_Scan(HOUSE_GOOD, 2),
		"discovered infantry's new scan");
	check_u64(0, (uint64_t)CNC_LogicCpp_House_Scan(HOUSE_GOOD, 0),
		"undiscovered unit's new scan");
	cnc_logic_td_destroy(rust);
}

void case_multiplayer_scan()
{
	case_index++;
	both_reset();
	both_game(1);
	both_house(HOUSE_GOOD, 1, 1, 1);
	both_add_unit(51, 1, 0, 0, HOUSE_GOOD, 1);
	both_add_infantry(52, 1, 0, 0, HOUSE_GOOD, 2);
	both_add_aircraft(53, 1, 0, 0, HOUSE_GOOD, 3);
	both_add_building(54, 1, 0, 0, HOUSE_GOOD, 4);

	LogicClass logic;
	void *rust = cnc_logic_td_create();
	CNC_LogicCpp_Set_Active_Logic(&logic);
	logic.AI();
	cnc_logic_td_ai(rust);

	compare_record("multiplayer scan");
	compare_houses("multiplayer scan");
	for (int word = 0; word < 8; word += 2) {
		check_u64(1u << (1 + word / 2),
			(uint64_t)CNC_LogicCpp_House_Scan(HOUSE_GOOD, word),
			"multiplayer scan word");
	}
	cnc_logic_td_destroy(rust);
}

void case_clear_recently_created()
{
	case_index++;
	both_reset();
	LogicClass logic;
	void *rust = cnc_logic_td_create();
	cpp_add_logic_object(logic, 61, 1, -1, -1);
	cpp_add_logic_object(logic, 62, 1, -1, -1);
	cnc_logic_td_add_logic_object(rust, 61, 1, -1, -1);
	cnc_logic_td_add_logic_object(rust, 62, 1, -1, -1);

	check_eq(1, cnc_logic_td_object_recently_created(rust, 0),
		"recent before clear");
	logic.Clear_Recently_Created_Bits();
	cnc_logic_td_clear_recently_created_bits(rust);

	for (int i = 0; i < 2; i++) {
		check_eq((int)LogicStore[i].IsRecentlyCreated,
			cnc_logic_td_object_recently_created(rust, i),
			"recently created after clear");
	}
	check_eq(0, cnc_logic_td_object_recently_created(rust, 0),
		"the shipped clear");
	cnc_logic_td_destroy(rust);
}

void case_deleted_object()
{
	case_index++;
	both_reset();
	LogicClass logic;
	void *rust = cnc_logic_td_create();
	CNC_LogicCpp_Set_Active_Logic(&logic);
	cpp_add_logic_object(logic, 71, 0, -1, -1);
	cpp_add_logic_object(logic, 72, 0, -1, -1);
	cpp_add_logic_object(logic, 73, 0, -1, -1);
	cnc_logic_td_add_logic_object(rust, 71, 0, -1, -1);
	cnc_logic_td_add_logic_object(rust, 72, 0, -1, -1);
	cnc_logic_td_add_logic_object(rust, 73, 0, -1, -1);
	both_remove_on_ai(71);

	logic.AI();
	cnc_logic_td_ai(rust);

	compare_record("deleted object");
	check_eq(logic.ActiveCount, cnc_logic_td_logic_count(rust),
		"layer count after the correction");
	check_eq(2, logic.ActiveCount, "the deletion correction leaves two");
	cnc_logic_td_destroy(rust);
}

void case_house_dispatch()
{
	case_index++;
	for (int game = 0; game < 2; game++) {
		both_reset();
		both_game(game);
		for (int house = 0; house < HOUSE_COUNT; house++) {
			both_house(house, 1, 1, 0);
		}
		both_house(HOUSE_GOOD, 1, 0, 0);

		LogicClass logic;
		void *rust = cnc_logic_td_create();
		CNC_LogicCpp_Set_Active_Logic(&logic);
		logic.AI();
		cnc_logic_td_ai(rust);

		compare_record("house dispatch");
		cnc_logic_td_destroy(rust);
	}
}

void case_inactive_house()
{
	case_index++;
	both_reset();
	both_game(GAME_NORMAL);
	both_house(HOUSE_GOOD, 1, 0, 1);
	both_house(HOUSE_BAD, 1, 1, 0);

	LogicClass logic;
	void *rust = cnc_logic_td_create();
	CNC_LogicCpp_Set_Active_Logic(&logic);
	logic.AI();
	cnc_logic_td_ai(rust);

	compare_record("inactive house");
	check_eq(1, CNC_LogicCpp_Record()->HouseAICalls,
		"only the active house");
	cnc_logic_td_destroy(rust);
}

} // namespace

int main()
{
	case_normal_dispatch();
	case_crate_multiplayer();
	case_crate_not_expired();
	case_normal_scan_gate();
	case_multiplayer_scan();
	case_clear_recently_created();
	case_deleted_object();
	case_house_dispatch();
	case_inactive_house();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
