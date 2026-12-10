// Differential test: `TriggerClass` from TIBERIANDAWN/TRIGGER.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/trigger_td/`; the Rust side is `rust/cnc_trigger_td`. Both
// are driven with the same event/action/house setup, frame clock, pools,
// house heap, map and object collections, and every observable -- the
// trigger fields, the pool count/IDs, the target encoding, the player and
// house flags, the map/cell state and the team-removal recorder -- is
// compared field by field.
//
// What is worth pinning, read off the shipped TD unit:
//
//   * the constructor defaults (VOLATILE, EVENT_NONE, ACTION_NONE,
//     HOUSE_NONE, Data/DataCopy 0) and the pool `operator new` marking
//     `IsActive`;
//   * the need tables (`Event_Need_Object/House/Data`, `Action_Need_Team`)
//     and the event/action name round-trips over the shipped spellings;
//   * `As_Target` is `Build_Target(KIND_TRIGGER, pool ID)` (kind 10,
//     mantissa 12);
//   * object Spring matches `EVENT_ANY`, counts `EVENT_TIME` down and
//     re-arms from `DataCopy`, and a successful volatile spring removes
//     the trigger;
//   * cell Spring detaches SEMIPERSISTANT triggers one attachment at a
//     time, clearing the cell's `IsTrigger`;
//   * house Spring gates `EVENT_CREDITS` on `data >= Data`;
//   * `Remove` sweeps the cell, the four object collections and every
//     per-house list, then deletes through the pool;
//   * `Fill_In` parses `event,action,data,house,team,persistant`;
//   * the destructor of an ALLOWWIN trigger releases the house blockage
//     and arms `BorrowedTime` to `TICKS_PER_SECOND * 4`;
//   * `Do_All_To_Hunt` removes down, non-limbo units of computer houses
//     from their teams.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/trigger_td -isystem cpp/win32shim \
//     cpp/harness/trigger_td_diff.cpp \
//     cpp/extracted/trigger_td/trigger.cpp \
//     cpp/extracted/trigger_td/triggerstub.cpp \
//     rust/target/release/libcnc_trigger_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_trigger_td_diff
#include <cstdio>
#include <cstring>

#include "trigger.h"

extern "C" {
void cnc_trigger_td_reset_world(void);
void *cnc_trigger_td_new(void);
void cnc_trigger_td_delete(void *pointer);
void cnc_trigger_td_init(void);
int cnc_trigger_td_count(void);
int cnc_trigger_td_id(void *pointer);
void *cnc_trigger_td_ptr(int index);
long long cnc_trigger_td_get(const void *pointer, int field);
void cnc_trigger_td_set(void *pointer, int field, long long value);
const char *cnc_trigger_td_name(const void *pointer);
void cnc_trigger_td_set_name(void *pointer, const char *name);
int cnc_trigger_td_spring_object(void *pointer, int event, void *object);
int cnc_trigger_td_spring_cell(void *pointer, int event, short cell);
int cnc_trigger_td_spring_house(void *pointer, int event, int house, long long data);
int cnc_trigger_td_remove(void *pointer);
int cnc_trigger_td_as_target(const void *pointer);
void *cnc_trigger_td_as_pointer(const char *name);
void cnc_trigger_td_fill_in(void *pointer, char *name, char *entry);
int cnc_trigger_td_event_need_object(int event);
int cnc_trigger_td_event_need_house(int event);
int cnc_trigger_td_event_need_data(int event);
int cnc_trigger_td_action_need_team(int action);
int cnc_trigger_td_event_from_name(const char *name);
const char *cnc_trigger_td_name_from_event(int event);
int cnc_trigger_td_action_from_name(const char *name);
const char *cnc_trigger_td_name_from_action(int action);
void cnc_trigger_td_game_active_set(int value);
int cnc_trigger_td_anim_created(void);
void cnc_trigger_td_waypoint_set(int index, short value);
void *cnc_trigger_td_player_new(int house);
void *cnc_trigger_td_player(void);
void *cnc_trigger_td_house_ptr(int index);
int cnc_trigger_td_house_get(const void *pointer, int field);
void cnc_trigger_td_house_set(void *pointer, int field, int value);
void *cnc_trigger_td_team_new(void);
int cnc_trigger_td_team_removed(const void *pointer);
void *cnc_trigger_td_object_new(void);
void cnc_trigger_td_object_delete(void *pointer);
void *cnc_trigger_td_unit_ptr(int index);
void *cnc_trigger_td_infantry_ptr(int index);
void *cnc_trigger_td_building_ptr(int index);
void *cnc_trigger_td_terrain_ptr(int index);
void cnc_trigger_td_collection_set(int kind, int count);
void cnc_trigger_td_unit_set(void *pointer, int field, int value);
void cnc_trigger_td_unit_set_house(void *pointer, void *house);
void cnc_trigger_td_unit_set_team(void *pointer, void *team);
void cnc_trigger_td_unit_set_trigger(void *pointer, void *trigger);
void *cnc_trigger_td_unit_trigger(const void *pointer);
void cnc_trigger_td_infantry_set_trigger(void *pointer, void *trigger);
void *cnc_trigger_td_infantry_trigger(const void *pointer);
void cnc_trigger_td_building_set_trigger(void *pointer, void *trigger);
void *cnc_trigger_td_building_trigger(const void *pointer);
void cnc_trigger_td_terrain_set_trigger(void *pointer, void *trigger);
void *cnc_trigger_td_terrain_trigger(const void *pointer);
int cnc_trigger_td_map_cell_is_trigger(short cell);
void cnc_trigger_td_map_cell_set_is_trigger(short cell, int value);
void *cnc_trigger_td_cell_trigger(short cell);
void cnc_trigger_td_cell_trigger_set(short cell, void *trigger);
int cnc_trigger_td_house_trigger_count(int house);
void cnc_trigger_td_house_trigger_add(int house, void *trigger);
}

namespace {

int checks = 0;
int failures = 0;

void check_eq(long long want, long long got, const char *what) {
	checks++;
	if (got != want) {
		failures++;
		std::printf("FAIL %s: C++=%lld Rust=%lld\n", what, want, got);
	}
}

void check_str(const char *cpp, const char *rust, const char *what) {
	checks++;
	if (std::strcmp(cpp, rust) != 0) {
		failures++;
		std::printf("FAIL %s: C++='%s' Rust='%s'\n", what, cpp, rust);
	}
}

HouseTypeClass cpp_player_type;
HouseClass cpp_player;

void reset_cpp_player(void) {
	cpp_player_type = HouseTypeClass();
	cpp_player_type.House = HOUSE_GOOD;
	cpp_player = HouseClass();
	cpp_player.Class = &cpp_player_type;
	PlayerPtr = &cpp_player;
}

void reset_cpp(void) {
	TriggerClass::Init();
	Houses = HouseHeap();
	Map = MapClass();
	std::memset(CellTriggers, 0, sizeof(CellTriggers));
	for (int i = 0; i < HOUSE_COUNT; i++) HouseTriggers[i] = TriggerList();
	Units = ObjectCollection<UnitClass, 64>();
	Infantry = ObjectCollection<InfantryClass, 64>();
	Buildings = ObjectCollection<BuildingClass, 64>();
	Terrains = ObjectCollection<TerrainClass, 64>();
	Frame = 0;
	ScenarioInit = 0;
	GameActive = false;
	AnimClass::Created = 0;
	std::memset(Waypoint, 0, sizeof(Waypoint));
	reset_cpp_player();
}

void reset_rust(void) {
	cnc_trigger_td_reset_world();
	cnc_trigger_td_player_new(HOUSE_GOOD);
}

void reset_both(void) {
	reset_cpp();
	reset_rust();
}

// Trigger fields: 0 IsActive, 1 IsPersistant, 2 AttachCount, 3 Event,
// 4 Action, 5 House, 6 Data, 7 DataCopy.
void compare_trigger(const char *step, TriggerClass *cpp, void *rust) {
	char what[128];
	struct { const char *name; long long c; } rows[] = {
		{"IsActive", cpp->IsActive}, {"IsPersistant", cpp->IsPersistant},
		{"AttachCount", cpp->AttachCount}, {"Event", cpp->Event},
		{"Action", cpp->Action}, {"House", cpp->House},
		{"Data", (long long)cpp->Data}, {"DataCopy", (long long)cpp->DataCopy},
	};
	for (int i = 0; i < 8; i++) {
		std::snprintf(what, sizeof(what), "%s %s", step, rows[i].name);
		check_eq(rows[i].c, cnc_trigger_td_get(rust, i), what);
	}
	std::snprintf(what, sizeof(what), "%s Name", step);
	check_str(cpp->Get_Name(), cnc_trigger_td_name(rust), what);
	std::snprintf(what, sizeof(what), "%s pool count", step);
	check_eq(Triggers.Count(), cnc_trigger_td_count(), what);
}

void set_cpp(TriggerClass *t, int field, long long value) {
	switch (field) {
		case 0: t->IsActive = (unsigned)value; break;
		case 1: t->IsPersistant = (TriggerClass::PersistantType)value; break;
		case 2: t->AttachCount = (int)value; break;
		case 3: t->Event = (EventType)value; break;
		case 4: t->Action = (TriggerClass::ActionType)value; break;
		case 5: t->House = (HousesType)value; break;
		case 6: t->Data = (long)value; break;
		case 7: t->DataCopy = (long)value; break;
	}
}

} // namespace

int main(void) {
	// --- need tables and name round-trips ---------------------------------
	reset_both();
	for (int e = -1; e < 16; e++) {
		check_eq(TriggerClass::Event_Need_Object((EventType)e),
		         cnc_trigger_td_event_need_object(e), "Event_Need_Object");
		check_eq(TriggerClass::Event_Need_House((EventType)e),
		         cnc_trigger_td_event_need_house(e), "Event_Need_House");
		check_eq(TriggerClass::Event_Need_Data((EventType)e),
		         cnc_trigger_td_event_need_data(e), "Event_Need_Data");
		check_str(TriggerClass::Name_From_Event((EventType)e),
		          cnc_trigger_td_name_from_event(e), "Name_From_Event");
		check_eq(e, cnc_trigger_td_event_from_name(
		            TriggerClass::Name_From_Event((EventType)e)),
		         "Event_From_Name round trip");
	}
	for (int a = -1; a < 17; a++) {
		check_eq(TriggerClass::Action_Need_Team((TriggerClass::ActionType)a),
		         cnc_trigger_td_action_need_team(a), "Action_Need_Team");
		check_str(TriggerClass::Name_From_Action((TriggerClass::ActionType)a),
		          cnc_trigger_td_name_from_action(a), "Name_From_Action");
		check_eq(a, cnc_trigger_td_action_from_name(
		            TriggerClass::Name_From_Action((TriggerClass::ActionType)a)),
		         "Action_From_Name round trip");
	}
	check_eq(-1, cnc_trigger_td_event_from_name("bogus"), "unknown event name");
	check_eq(9, cnc_trigger_td_event_from_name("credits"), "case-insensitive event");

	// --- constructor defaults, pool, As_Target ----------------------------
	reset_both();
	{
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		compare_trigger("ctor", cpp, rust);
		check_eq(Triggers.ID(cpp), cnc_trigger_td_id(rust), "pool id");
		check_eq((long long)cpp->As_Target(), cnc_trigger_td_as_target(rust),
		         "As_Target first");
		TriggerClass *cpp2 = new TriggerClass();
		void *rust2 = cnc_trigger_td_new();
		check_eq(1, cnc_trigger_td_id(rust2), "pool id second constant");
		check_eq((long long)cpp2->As_Target(), cnc_trigger_td_as_target(rust2),
		         "As_Target second");
		check_eq((10 << 12) | 1, (long long)cpp2->As_Target(),
		         "As_Target shipped encoding");
		delete cpp;
		cnc_trigger_td_delete(rust);
		delete cpp2;
		cnc_trigger_td_delete(rust2);
		check_eq(Triggers.Count(), cnc_trigger_td_count(), "pool count after delete");
	}

	// --- object Spring: WIN volatile, mismatch, ANY persist lose ----------
	reset_both();
	{
		ObjectClass cpp_obj;
		void *rust_obj = cnc_trigger_td_object_new();
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		set_cpp(cpp, 3, EVENT_PLAYER_ENTERED);
		set_cpp(cpp, 4, TriggerClass::ACTION_WIN);
		cnc_trigger_td_set(rust, 3, EVENT_PLAYER_ENTERED);
		cnc_trigger_td_set(rust, 4, TriggerClass::ACTION_WIN);
		check_eq(cpp->Spring(EVENT_DISCOVERED, &cpp_obj),
		         cnc_trigger_td_spring_object(rust, EVENT_DISCOVERED, rust_obj),
		         "object spring mismatch");
		check_eq(1, cnc_trigger_td_count(), "mismatch keeps trigger");
		check_eq(cpp->Spring(EVENT_PLAYER_ENTERED, &cpp_obj),
		         cnc_trigger_td_spring_object(rust, EVENT_PLAYER_ENTERED, rust_obj),
		         "object spring win");
		check_eq(cpp_player.IsToWin, cnc_trigger_td_house_get(cnc_trigger_td_player(), 2),
		         "player IsToWin");
		check_eq(1, cpp_player.IsToWin, "player IsToWin constant");
		check_eq(Triggers.Count(), cnc_trigger_td_count(), "volatile removed");

		TriggerClass *cpp2 = new TriggerClass();
		void *rust2 = cnc_trigger_td_new();
		set_cpp(cpp2, 1, TriggerClass::PERSISTANT);
		set_cpp(cpp2, 3, EVENT_ANY);
		set_cpp(cpp2, 4, TriggerClass::ACTION_LOSE);
		cnc_trigger_td_set(rust2, 1, TriggerClass::PERSISTANT);
		cnc_trigger_td_set(rust2, 3, EVENT_ANY);
		cnc_trigger_td_set(rust2, 4, TriggerClass::ACTION_LOSE);
		check_eq(cpp2->Spring(EVENT_ATTACKED, &cpp_obj),
		         cnc_trigger_td_spring_object(rust2, EVENT_ATTACKED, rust_obj),
		         "object spring ANY");
		check_eq(cpp_player.IsToLose, cnc_trigger_td_house_get(cnc_trigger_td_player(), 3),
		         "player IsToLose");
		compare_trigger("persist lose", cpp2, rust2);
		delete cpp2;
		cnc_trigger_td_delete(rust2);
		cnc_trigger_td_object_delete(rust_obj);
	}

	// --- object Spring: EVENT_TIME countdown ------------------------------
	reset_both();
	{
		ObjectClass cpp_obj;
		void *rust_obj = cnc_trigger_td_object_new();
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		set_cpp(cpp, 1, TriggerClass::PERSISTANT);
		set_cpp(cpp, 3, EVENT_TIME);
		set_cpp(cpp, 6, 2);
		set_cpp(cpp, 7, 2);
		cnc_trigger_td_set(rust, 1, TriggerClass::PERSISTANT);
		cnc_trigger_td_set(rust, 3, EVENT_TIME);
		cnc_trigger_td_set(rust, 6, 2);
		cnc_trigger_td_set(rust, 7, 2);
		check_eq(cpp->Spring(EVENT_TIME, &cpp_obj),
		         cnc_trigger_td_spring_object(rust, EVENT_TIME, rust_obj),
		         "time first tick");
		compare_trigger("time after 1", cpp, rust);
		check_eq(cpp->Spring(EVENT_TIME, &cpp_obj),
		         cnc_trigger_td_spring_object(rust, EVENT_TIME, rust_obj),
		         "time second tick");
		compare_trigger("time re-armed", cpp, rust);
		check_eq(2, cpp->Data, "Data re-armed constant");
		delete cpp;
		cnc_trigger_td_delete(rust);
		cnc_trigger_td_object_delete(rust_obj);
	}

	// --- house Spring: EVENT_CREDITS gate ---------------------------------
	reset_both();
	{
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		set_cpp(cpp, 1, TriggerClass::PERSISTANT);
		set_cpp(cpp, 3, EVENT_CREDITS);
		set_cpp(cpp, 4, TriggerClass::ACTION_WIN);
		set_cpp(cpp, 5, HOUSE_GOOD);
		set_cpp(cpp, 6, 5000);
		cnc_trigger_td_set(rust, 1, TriggerClass::PERSISTANT);
		cnc_trigger_td_set(rust, 3, EVENT_CREDITS);
		cnc_trigger_td_set(rust, 4, TriggerClass::ACTION_WIN);
		cnc_trigger_td_set(rust, 5, HOUSE_GOOD);
		cnc_trigger_td_set(rust, 6, 5000);
		check_eq(cpp->Spring(EVENT_CREDITS, HOUSE_GOOD, 4999),
		         cnc_trigger_td_spring_house(rust, EVENT_CREDITS, HOUSE_GOOD, 4999),
		         "credits below gate");
		check_eq(cpp->Spring(EVENT_CREDITS, HOUSE_BAD, 9000),
		         cnc_trigger_td_spring_house(rust, EVENT_CREDITS, HOUSE_BAD, 9000),
		         "credits wrong house");
		check_eq(cpp->Spring(EVENT_CREDITS, HOUSE_GOOD, 5000),
		         cnc_trigger_td_spring_house(rust, EVENT_CREDITS, HOUSE_GOOD, 5000),
		         "credits at gate");
		check_eq(cpp_player.IsToWin, cnc_trigger_td_house_get(cnc_trigger_td_player(), 2),
		         "credits player IsToWin");
		delete cpp;
		cnc_trigger_td_delete(rust);
	}

	// --- cell Spring: SEMIPERSISTANT detach + DZ anim ----------------------
	reset_both();
	{
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		set_cpp(cpp, 1, TriggerClass::SEMIPERSISTANT);
		set_cpp(cpp, 2, 2);
		set_cpp(cpp, 3, EVENT_PLAYER_ENTERED);
		set_cpp(cpp, 4, TriggerClass::ACTION_NONE);
		cnc_trigger_td_set(rust, 1, TriggerClass::SEMIPERSISTANT);
		cnc_trigger_td_set(rust, 2, 2);
		cnc_trigger_td_set(rust, 3, EVENT_PLAYER_ENTERED);
		cnc_trigger_td_set(rust, 4, TriggerClass::ACTION_NONE);
		Map[7].IsTrigger = 1;
		cnc_trigger_td_map_cell_set_is_trigger(7, 1);
		check_eq(cpp->Spring(EVENT_PLAYER_ENTERED, (CELL)7),
		         cnc_trigger_td_spring_cell(rust, EVENT_PLAYER_ENTERED, 7),
		         "cell semipersistant first");
		compare_trigger("cell after 1", cpp, rust);
		check_eq(Map[7].IsTrigger, cnc_trigger_td_map_cell_is_trigger(7),
		         "cell IsTrigger cleared");
		check_eq(cpp->Spring(EVENT_PLAYER_ENTERED, (CELL)7),
		         cnc_trigger_td_spring_cell(rust, EVENT_PLAYER_ENTERED, 7),
		         "cell semipersistant last");
		check_eq(Triggers.Count(), cnc_trigger_td_count(), "cell volatile removed");

		TriggerClass *cpp2 = new TriggerClass();
		void *rust2 = cnc_trigger_td_new();
		set_cpp(cpp2, 1, TriggerClass::PERSISTANT);
		set_cpp(cpp2, 3, EVENT_PLAYER_ENTERED);
		set_cpp(cpp2, 4, TriggerClass::ACTION_DZ);
		cnc_trigger_td_set(rust2, 1, TriggerClass::PERSISTANT);
		cnc_trigger_td_set(rust2, 3, EVENT_PLAYER_ENTERED);
		cnc_trigger_td_set(rust2, 4, TriggerClass::ACTION_DZ);
		cnc_trigger_td_waypoint_set(25, 42);
		Waypoint[25] = 42;
		check_eq(cpp2->Spring(EVENT_PLAYER_ENTERED, (CELL)1),
		         cnc_trigger_td_spring_cell(rust2, EVENT_PLAYER_ENTERED, 1),
		         "cell DZ spring");
		check_eq(AnimClass::Created, cnc_trigger_td_anim_created(), "DZ anim created");
		check_eq(1, AnimClass::Created, "DZ anim constant");
		delete cpp2;
		cnc_trigger_td_delete(rust2);
	}

	// --- Remove sweeps ------------------------------------------------------
	reset_both();
	{
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		Map[3].IsTrigger = 1;
		CellTriggers[3] = cpp;
		cnc_trigger_td_map_cell_set_is_trigger(3, 1);
		cnc_trigger_td_cell_trigger_set(3, rust);
		HouseTriggers[HOUSE_GOOD].Add(cpp);
		cnc_trigger_td_house_trigger_add(HOUSE_GOOD, rust);
		Units.ActiveCount = 1;
		Infantry.ActiveCount = 1;
		Buildings.ActiveCount = 1;
		Terrains.ActiveCount = 1;
		cnc_trigger_td_collection_set(0, 1);
		cnc_trigger_td_collection_set(1, 1);
		cnc_trigger_td_collection_set(2, 1);
		cnc_trigger_td_collection_set(3, 1);
		Units.Ptr(0)->Trigger = cpp;
		Infantry.Ptr(0)->Trigger = cpp;
		Buildings.Ptr(0)->Trigger = cpp;
		Terrains.Ptr(0)->Trigger = cpp;
		cnc_trigger_td_unit_set_trigger(cnc_trigger_td_unit_ptr(0), rust);
		cnc_trigger_td_infantry_set_trigger(cnc_trigger_td_infantry_ptr(0), rust);
		cnc_trigger_td_building_set_trigger(cnc_trigger_td_building_ptr(0), rust);
		cnc_trigger_td_terrain_set_trigger(cnc_trigger_td_terrain_ptr(0), rust);
		check_eq(cpp->Remove(), cnc_trigger_td_remove(rust), "remove return");
		check_eq(Triggers.Count(), cnc_trigger_td_count(), "remove pool count");
		check_eq(Map[3].IsTrigger, cnc_trigger_td_map_cell_is_trigger(3), "remove cell flag");
		check_eq(CellTriggers[3] == NULL, cnc_trigger_td_cell_trigger(3) == NULL,
		         "remove cell trigger");
		check_eq(HouseTriggers[HOUSE_GOOD].Count(),
		         cnc_trigger_td_house_trigger_count(HOUSE_GOOD), "remove house list");
		check_eq(Units.Ptr(0)->Trigger == NULL, cnc_trigger_td_unit_trigger(cnc_trigger_td_unit_ptr(0)) == NULL,
		         "remove unit trigger");
		check_eq(Infantry.Ptr(0)->Trigger == NULL, cnc_trigger_td_infantry_trigger(cnc_trigger_td_infantry_ptr(0)) == NULL,
		         "remove infantry trigger");
		check_eq(Buildings.Ptr(0)->Trigger == NULL, cnc_trigger_td_building_trigger(cnc_trigger_td_building_ptr(0)) == NULL,
		         "remove building trigger");
		check_eq(Terrains.Ptr(0)->Trigger == NULL, cnc_trigger_td_terrain_trigger(cnc_trigger_td_terrain_ptr(0)) == NULL,
		         "remove terrain trigger");
	}

	// --- Fill_In + As_Pointer ----------------------------------------------
	reset_both();
	{
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		char cpp_entry[] = "Credits,Win,5000,None,None,2";
		char rust_entry[] = "Credits,Win,5000,None,None,2";
		char cpp_name[] = "ABCD";
		char rust_name[] = "ABCD";
		cpp->Fill_In(cpp_name, cpp_entry);
		cnc_trigger_td_fill_in(rust, rust_name, rust_entry);
		compare_trigger("fill_in", cpp, rust);
		check_eq(5000, cpp->Data, "fill_in Data constant");
		check_eq(TriggerClass::PERSISTANT, cpp->IsPersistant, "fill_in persistant constant");
		check_eq(TriggerClass::As_Pointer("abcd") == cpp,
		         cnc_trigger_td_as_pointer("abcd") == rust, "As_Pointer case-insensitive");
		check_eq(TriggerClass::As_Pointer("ZZZZ") == NULL,
		         cnc_trigger_td_as_pointer("ZZZZ") == NULL, "As_Pointer missing");
		check_eq(TriggerClass::As_Pointer(NULL) == NULL,
		         cnc_trigger_td_as_pointer(NULL) == NULL, "As_Pointer null");
		delete cpp;
		cnc_trigger_td_delete(rust);
	}

	// --- destructor ALLOWWIN -------------------------------------------------
	reset_both();
	{
		Houses.Ptr(HOUSE_GOOD)->Blockage = 1;
		cnc_trigger_td_house_set(cnc_trigger_td_house_ptr(HOUSE_GOOD), 5, 1);
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		set_cpp(cpp, 4, TriggerClass::ACTION_ALLOWWIN);
		set_cpp(cpp, 5, HOUSE_GOOD);
		cnc_trigger_td_set(rust, 4, TriggerClass::ACTION_ALLOWWIN);
		cnc_trigger_td_set(rust, 5, HOUSE_GOOD);
		GameActive = true;
		cnc_trigger_td_game_active_set(1);
		delete cpp;
		cnc_trigger_td_delete(rust);
		check_eq(Houses.Ptr(HOUSE_GOOD)->Blockage,
		         cnc_trigger_td_house_get(cnc_trigger_td_house_ptr(HOUSE_GOOD), 5),
		         "allowwin Blockage");
		check_eq((long long)Houses.Ptr(HOUSE_GOOD)->BorrowedTime,
		         cnc_trigger_td_house_get(cnc_trigger_td_house_ptr(HOUSE_GOOD), 6),
		         "allowwin BorrowedTime");
		check_eq(60, (long long)Houses.Ptr(HOUSE_GOOD)->BorrowedTime,
		         "allowwin BorrowedTime constant");
	}

	// --- Do_All_To_Hunt via house Spring --------------------------------------
	reset_both();
	{
		TriggerClass *cpp = new TriggerClass();
		void *rust = cnc_trigger_td_new();
		set_cpp(cpp, 1, TriggerClass::PERSISTANT);
		set_cpp(cpp, 3, EVENT_HOUSE_DISCOVERED);
		set_cpp(cpp, 4, TriggerClass::ACTION_ALL_HUNT);
		set_cpp(cpp, 5, HOUSE_GOOD);
		cnc_trigger_td_set(rust, 1, TriggerClass::PERSISTANT);
		cnc_trigger_td_set(rust, 3, EVENT_HOUSE_DISCOVERED);
		cnc_trigger_td_set(rust, 4, TriggerClass::ACTION_ALL_HUNT);
		cnc_trigger_td_set(rust, 5, HOUSE_GOOD);
		Units.ActiveCount = 2;
		cnc_trigger_td_collection_set(0, 2);
		TeamClass cpp_team;
		void *rust_team = cnc_trigger_td_team_new();
		Houses.Ptr(HOUSE_GOOD)->IsHuman = 1;
		cnc_trigger_td_house_set(cnc_trigger_td_house_ptr(HOUSE_GOOD), 1, 1);
		Units.Ptr(0)->IsDown = 1;
		Units.Ptr(0)->House = Houses.Ptr(HOUSE_BAD);
		Units.Ptr(0)->Team = &cpp_team;
		Units.Ptr(1)->IsDown = 1;
		Units.Ptr(1)->House = Houses.Ptr(HOUSE_GOOD);
		Units.Ptr(1)->Team = &cpp_team;
		cnc_trigger_td_unit_set(cnc_trigger_td_unit_ptr(0), 0, 1);
		cnc_trigger_td_unit_set_house(cnc_trigger_td_unit_ptr(0), cnc_trigger_td_house_ptr(HOUSE_BAD));
		cnc_trigger_td_unit_set_team(cnc_trigger_td_unit_ptr(0), rust_team);
		cnc_trigger_td_unit_set(cnc_trigger_td_unit_ptr(1), 0, 1);
		cnc_trigger_td_unit_set_house(cnc_trigger_td_unit_ptr(1), cnc_trigger_td_house_ptr(HOUSE_GOOD));
		cnc_trigger_td_unit_set_team(cnc_trigger_td_unit_ptr(1), rust_team);
		check_eq(cpp->Spring(EVENT_HOUSE_DISCOVERED, HOUSE_GOOD, 0),
		         cnc_trigger_td_spring_house(rust, EVENT_HOUSE_DISCOVERED, HOUSE_GOOD, 0),
		         "all hunt spring");
		check_eq(cpp_team.Removed, cnc_trigger_td_team_removed(rust_team),
		         "all hunt team removals");
		check_eq(1, cpp_team.Removed, "all hunt removals constant");
		delete cpp;
		cnc_trigger_td_delete(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures == 0 ? "all ok" : "FAILED", checks, failures);
	return failures == 0 ? 0 : 1;
}
