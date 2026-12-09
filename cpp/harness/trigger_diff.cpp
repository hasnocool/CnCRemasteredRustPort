// Differential test: `TriggerClass` from REDALERT/TRIGGER.CPP vs the cpp2rust
// translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/trigger/`; the Rust side is `rust/cnc_trigger`. Both are
// driven with the same trigger type, event/action recorder answers, frame
// clock, pools, house heap and map, and every observable -- the trigger state,
// the type's fields, the recorder calls, the pools' contents, the two trigger
// IDs, the house blockage and the `Detach_This_From_All` record -- is compared
// field by field.
//
// What is worth pinning, read off the shipped function:
//
//   * the constructor takes the pool ID, sets the rtti, and leaves `IsActive`
//     to the pool's `operator new`;
//   * `Spring` evaluates `Event1` first, then `Event2` only for
//     `MULTI_AND`/`MULTI_OR`/`MULTI_LINKED`; a forced spring uses the embedded
//     cell and skips the event-control switch;
//   * the semi-persistant branch detaches the object and cell and counts down
//     `AttachCount`, answering false while attachments remain;
//   * the action dispatch follows `EventControl`/`ActionControl`, and a
//     successful volatile (or last semi-persistant) action detaches the
//     trigger from everything and deletes it;
//   * `!IsActive` answers true before the delete/reset bookkeeping;
//   * `Find_Or_Make` reuses a pooled trigger of the same type;
//   * the destructor decrements the logic/map ID counters and the house
//     blockage, arming `BorrowedTime` to `TICKS_PER_SECOND * 4`;
//   * `Detach` is only the target-kind test.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "trigger.h"

// `FUNCTION.H`'s free helper, declared here because the extraction routes the
// umbrella away.
TriggerClass * Find_Or_Make(TriggerTypeClass * trigtype);

// C ABI of the Rust translation.
extern "C" {
void *cnc_trigger_type_new(void);
void cnc_trigger_type_delete(void *type);
void cnc_trigger_type_set(void *type, unsigned char is_persistant, signed char house,
                          unsigned char event_control, unsigned char action_control,
                          unsigned char attach);
void cnc_trigger_type_set_desc(void *type, const char *desc);
void cnc_trigger_type_set_event_result(void *type, int which, unsigned result);
void cnc_trigger_type_set_action_result(void *type, int which, unsigned result);
void cnc_trigger_type_set_action1_action(void *type, unsigned char action);
int cnc_trigger_type_get(const void *type, int field);
int cnc_trigger_event_field(const void *type, int which, int field);
int cnc_trigger_action_field(const void *type, int which, int field);

void *cnc_trigger_object_new(void);
void cnc_trigger_object_delete(void *object);
void *cnc_trigger_object_trigger(const void *object);
void cnc_trigger_object_set_trigger(void *object, void *trigger);

void *cnc_trigger_new(void *type);
void cnc_trigger_delete(void *trigger);
int cnc_trigger_get(const void *trigger, int field);
void cnc_trigger_set(void *trigger, int field, int value);
int cnc_trigger_spring(void *trigger, unsigned char event, void *object,
                       short cell, int forced);
int cnc_trigger_as_target(const void *trigger);
void cnc_trigger_detach(void *trigger, int target, int all);
void *cnc_trigger_find_or_make(void *type);

void cnc_trigger_init(void);
int cnc_trigger_count(void);
int cnc_trigger_id(void *trigger);
void *cnc_trigger_ptr(int index);

void cnc_trigger_frame_set(int value);
int cnc_trigger_frame_get(void);
void cnc_trigger_game_active_set(int value);
int cnc_trigger_game_active_get(void);
int cnc_trigger_logic_id_get(void);
void cnc_trigger_logic_id_set(int value);
int cnc_trigger_map_id_get(void);
void cnc_trigger_map_id_set(int value);

void cnc_trigger_logic_set(int index, void *trigger);
void cnc_trigger_logic_clear(void);
int cnc_trigger_logic_count(void);
int cnc_trigger_logic_id(void *trigger);
void cnc_trigger_map_set(int index, void *trigger);
void cnc_trigger_map_clear(void);
int cnc_trigger_map_count(void);
int cnc_trigger_map_id(void *trigger);

int cnc_trigger_house(void *house, int field);
void cnc_trigger_house_set(void *house, int blockage);
void *cnc_trigger_house_ptr(int index);

void *cnc_trigger_map_cell(short cell);
void cnc_trigger_map_cell_set(short cell, void *trigger);
void cnc_trigger_map_cells_clear(void);

int cnc_trigger_detach_calls(void);
int cnc_trigger_detach_target(void);
int cnc_trigger_detach_all(void);
void cnc_trigger_detach_reset(void);

// The C++ stub's `Detach_This_From_All` recorder.
void CNC_Trigger_DetachRecord_Reset(void);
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
// The two worlds, driven in lockstep.
// ---------------------------------------------------------------------------

struct Fixture {
	TriggerTypeClass type;
	void * rust_type;
	TriggerClass * cpp;
	void * rust;

	Fixture()
		: type()
		, rust_type(cnc_trigger_type_new())
		, cpp(NULL)
		, rust(NULL)
	{
		type.Desc = "Fixture";
	}

	~Fixture()
	{
		drop_triggers();
		cnc_trigger_type_delete(rust_type);
	}

	void sync()
	{
		cnc_trigger_type_set(rust_type, type.IsPersistant, type.House,
		                     type.EventControl, type.ActionControl, type.Attach);
		cnc_trigger_type_set_desc(rust_type, type.Desc);
		cnc_trigger_type_set_event_result(rust_type, 0, type.Event1.Result);
		cnc_trigger_type_set_event_result(rust_type, 1, type.Event2.Result);
		cnc_trigger_type_set_action_result(rust_type, 0, type.Action1.Result);
		cnc_trigger_type_set_action_result(rust_type, 1, type.Action2.Result);
		cnc_trigger_type_set_action1_action(rust_type, type.Action1.Action);
	}

	void create()
	{
		sync();
		cpp = new TriggerClass(&type);
		rust = cnc_trigger_new(rust_type);
	}

	void drop_triggers()
	{
		if (cpp) {
			delete cpp;
			cpp = NULL;
		}
		if (rust) {
			cnc_trigger_delete(rust);
			rust = NULL;
		}
	}

	void forget_triggers()
	{
		cpp = NULL;
		rust = NULL;
	}
};

static void reset_world()
{
	Frame = 0;
	cnc_trigger_frame_set(0);
	Triggers.Free_All();
	cnc_trigger_init();
	CNC_Trigger_DetachRecord_Reset();
	cnc_trigger_detach_reset();
	GameActive = false;
	cnc_trigger_game_active_set(0);
	LogicTriggerID = 0;
	cnc_trigger_logic_id_set(0);
	MapTriggerID = 0;
	cnc_trigger_map_id_set(0);
	LogicTriggers.Fixture_Clear();
	cnc_trigger_logic_clear();
	MapTriggers.Fixture_Clear();
	cnc_trigger_map_clear();
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		Map.Cells[i].Trigger = NULL;
	}
	cnc_trigger_map_cells_clear();
}

static void compare_type(const char *what, Fixture & f)
{
	check_same(f.type.IsPersistant, cnc_trigger_type_get(f.rust_type, 0), what);
	check_same(f.type.House, cnc_trigger_type_get(f.rust_type, 1), what);
	check_same(f.type.EventControl, cnc_trigger_type_get(f.rust_type, 2), what);
	check_same(f.type.ActionControl, cnc_trigger_type_get(f.rust_type, 3), what);
	check_same(f.type.Attach, cnc_trigger_type_get(f.rust_type, 4), what);
	check_same(f.type.IsActive, cnc_trigger_type_get(f.rust_type, 5), what);
}

static void compare_recorders(const char *what, Fixture & f)
{
	for (int which = 0; which < 2; which++) {
		TEventClass & event = which ? f.type.Event2 : f.type.Event1;
		check_same(event.Calls, cnc_trigger_event_field(f.rust_type, which, 0), what);
		check_same(event.LastEvent, cnc_trigger_event_field(f.rust_type, which, 1), what);
		check_same(event.LastHouse, cnc_trigger_event_field(f.rust_type, which, 2), what);
		check_same(event.LastObject, cnc_trigger_event_field(f.rust_type, which, 3), what);
		check_same(event.LastForced, cnc_trigger_event_field(f.rust_type, which, 4), what);
		check_same(event.LastTripped, cnc_trigger_event_field(f.rust_type, which, 5), what);
		check_same(event.Result, cnc_trigger_event_field(f.rust_type, which, 6), what);

		TActionClass & action = which ? f.type.Action2 : f.type.Action1;
		check_same(action.Calls, cnc_trigger_action_field(f.rust_type, which, 0), what);
		check_same(action.LastHouse, cnc_trigger_action_field(f.rust_type, which, 1), what);
		check_same(action.LastObject, cnc_trigger_action_field(f.rust_type, which, 2), what);
		check_same(action.LastId, cnc_trigger_action_field(f.rust_type, which, 3), what);
		check_same(action.LastCell, cnc_trigger_action_field(f.rust_type, which, 4), what);
		check_same(action.Result, cnc_trigger_action_field(f.rust_type, which, 5), what);
	}
}

static void compare_trigger(const char *what, Fixture & f)
{
	if (!f.cpp || !f.rust) return;
	check_same(f.cpp->ID, cnc_trigger_get(f.rust, 0), what);
	check_same(f.cpp->IsActive, cnc_trigger_get(f.rust, 1), what);
	check_same(f.cpp->AttachCount, cnc_trigger_get(f.rust, 2), what);
	check_same(f.cpp->Cell, cnc_trigger_get(f.rust, 3), what);
	check_same(f.cpp->RTTI, cnc_trigger_get(f.rust, 4), what);
	check_same(f.cpp->Class.Is_Valid(), cnc_trigger_get(f.rust, 5), what);
	check_same(Triggers.ID(f.cpp), cnc_trigger_id(f.rust), what);
	check_same((int)f.cpp->As_Target(), cnc_trigger_as_target(f.rust), what);
}

static void compare_pools(const char *what)
{
	check_same(Triggers.Count(), cnc_trigger_count(), what);
	check_same(LogicTriggers.Count(), cnc_trigger_logic_count(), what);
	check_same(MapTriggers.Count(), cnc_trigger_map_count(), what);
	check_same(LogicTriggerID, cnc_trigger_logic_id_get(), what);
	check_same(MapTriggerID, cnc_trigger_map_id_get(), what);
	check_same(GameActive, cnc_trigger_game_active_get(), what);
	check_same(Frame, cnc_trigger_frame_get(), what);
}

// The C++ recorder lives in the stub TU; read it through the exported getter.
extern "C" {
struct CNC_Trigger_DetachRecord {
	int Calls;
	int LastTarget;
	int LastAll;
};
const CNC_Trigger_DetachRecord *CNC_Trigger_DetachRecord_Get(void);
}

static int detach_calls_cpp()
{
	return CNC_Trigger_DetachRecord_Get()->Calls;
}

static int detach_target_cpp()
{
	return CNC_Trigger_DetachRecord_Get()->LastTarget;
}

static int detach_all_cpp()
{
	return CNC_Trigger_DetachRecord_Get()->LastAll;
}

static void compare_detach(const char *what)
{
	check_same(detach_calls_cpp(), cnc_trigger_detach_calls(), what);
	check_same(detach_target_cpp(), cnc_trigger_detach_target(), what);
	check_same(detach_all_cpp(), cnc_trigger_detach_all(), what);
}

// ---------------------------------------------------------------------------
// Cases.
// ---------------------------------------------------------------------------

static void case_fresh_type()
{
	case_index++;
	reset_world();

	Fixture f;
	check_eq(HOUSE_NONE, (int)f.type.House, "cpp fresh house");
	check_eq(0, (int)f.type.IsPersistant, "cpp fresh persistance");
	check_eq(0, (int)f.type.EventControl, "cpp fresh event control");
	check_eq(0, (int)f.type.ActionControl, "cpp fresh action control");
	check_eq(0, (int)f.type.Attach, "cpp fresh attach");
	compare_type("fresh type", f);
	compare_pools("fresh pools");
}

static void case_constructor()
{
	case_index++;
	reset_world();

	Fixture f;
	f.create();
	check_eq(0, f.cpp->ID, "cpp pool id");
	check_eq(1, (int)f.cpp->IsActive, "operator new set the active flag");
	check_eq(0, (int)f.cpp->AttachCount, "cpp attach count");
	check_eq(0, (int)f.cpp->Cell, "cpp cell");
	check_eq(RTTI_TRIGGER, (int)f.cpp->RTTI, "cpp rtti");
	check_eq((int)Build_Target(RTTI_TRIGGER, 0), (int)f.cpp->As_Target(),
	         "cpp target");
	compare_trigger("constructor", f);
	compare_pools("constructor pools");
}

static void spring_pair(Fixture & f, TEventType event, CELL cell, bool forced,
                        ObjectClass * cpp_obj, void * rust_obj)
{
	f.sync();
	bool was_active = (Triggers.Count() > 0);
	int cpp_answer = f.cpp->Spring(event, cpp_obj, cell, forced);
	int rust_answer = cnc_trigger_spring(f.rust, event, rust_obj, cell, forced);
	check_same(cpp_answer, rust_answer, "spring answer");
	compare_recorders("spring recorders", f);
	compare_pools("spring pools");
	if (was_active && Triggers.Count() == 0) {
		// The trigger deleted itself.
		f.forget_triggers();
	} else {
		compare_trigger("spring trigger", f);
	}
	compare_detach("spring detach");
}

static void case_multi_only()
{
	case_index++;
	reset_world();

	Fixture f;
	f.type.House = HOUSE_USSR;
	f.type.Event1.Result = 1;
	f.type.Action1.Result = 0;
	f.type.Action2.Result = 0;
	f.create();

	ObjectClass cpp_object;
	void * rust_object = cnc_trigger_object_new();

	spring_pair(f, TEVENT_ATTACKED, 0, false, &cpp_object, rust_object);

	check_eq(1, f.type.Event1.Calls, "first event ran");
	check_eq(0, f.type.Event2.Calls, "MULTI_ONLY skips Event2");
	check_eq(1, f.type.Action1.Calls, "first action ran");
	check_eq(0, f.type.Action2.Calls, "second action did not");

	cnc_trigger_object_delete(rust_object);
}

static void case_event_false()
{
	case_index++;
	reset_world();

	Fixture f;
	f.type.Event1.Result = 0;
	f.type.Action1.Result = 1;
	f.create();

	ObjectClass cpp_object;
	void * rust_object = cnc_trigger_object_new();

	spring_pair(f, TEVENT_ANY, 0, false, &cpp_object, rust_object);
	check_eq(0, f.type.Action1.Calls, "no action without an event");
	check_eq(0, detach_calls_cpp(), "no detach");

	cnc_trigger_object_delete(rust_object);
}

static void case_multi_and()
{
	case_index++;
	reset_world();

	Fixture f;
	f.type.Event1.Result = 1;
	f.type.Event2.Result = 0;
	f.type.EventControl = MULTI_AND;
	f.type.Action1.Result = 1;
	f.create();

	ObjectClass cpp_object;
	void * rust_object = cnc_trigger_object_new();

	spring_pair(f, TEVENT_ANY, 0, false, &cpp_object, rust_object);
	check_eq(1, f.type.Event2.Calls, "Event2 evaluated");
	check_eq(0, f.type.Action1.Calls, "both events required");

	f.type.Event2.Result = 1;
	f.type.Action1.Result = 0;
	spring_pair(f, TEVENT_ANY, 0, false, &cpp_object, rust_object);
	check_eq(1, f.type.Action1.Calls, "executed with both events");

	cnc_trigger_object_delete(rust_object);
}

static void case_multi_or_and_linked()
{
	case_index++;
	reset_world();

	for (int control = MULTI_OR; control <= MULTI_LINKED; control++) {
		reset_world();
		Fixture f;
		f.type.Event1.Result = 0;
		f.type.Event2.Result = 1;
		f.type.EventControl = (MultiStyleType)control;
		f.type.Action1.Result = 0;
		f.type.Action2.Result = 0;
		f.create();

		ObjectClass cpp_object;
		void * rust_object = cnc_trigger_object_new();
		spring_pair(f, TEVENT_ANY, 0, false, &cpp_object, rust_object);

		check_eq(1, f.type.Event2.Calls, "Event2 evaluated");
		if (control == MULTI_LINKED) {
			check_eq(0, f.type.Action1.Calls, "linked skips the non-matching action");
			check_eq(1, f.type.Action2.Calls, "linked runs the matching action");
		} else {
			check_eq(1, f.type.Action1.Calls, "or runs the first action");
			check_eq(0, f.type.Action2.Calls, "ActionControl is MULTI_ONLY");
		}
		cnc_trigger_object_delete(rust_object);
	}
}

static void case_forced()
{
	case_index++;
	reset_world();

	Fixture f;
	f.type.Event1.Result = 0;
	f.type.Event2.Result = 0;
	f.type.EventControl = MULTI_AND;
	f.type.ActionControl = MULTI_AND;
	f.type.Action1.Result = 0;
	f.type.Action2.Result = 0;
	f.create();
	f.cpp->Cell = 1234;
	cnc_trigger_set(f.rust, 3, 1234);

	ObjectClass cpp_object;
	void * rust_object = cnc_trigger_object_new();

	spring_pair(f, TEVENT_ANY, 99, true, &cpp_object, rust_object);
	check_eq(1, f.type.Event1.Calls, "the first event still runs");
	check_eq(0, f.type.Event2.Calls, "forced skips the event-control switch");
	check_eq(1234, f.type.Action1.LastCell, "the embedded cell wins");
	check_eq(1234, f.type.Action2.LastCell, "both actions use it");
	check_eq(1, f.type.Event1.LastForced, "forced recorded");

	cnc_trigger_object_delete(rust_object);
}

static void case_semipersistant()
{
	case_index++;
	reset_world();

	Fixture f;
	f.type.Event1.Result = 1;
	f.type.Action1.Result = 1;
	f.type.IsPersistant = TriggerTypeClass::SEMIPERSISTANT;
	f.create();
	f.cpp->AttachCount = 2;
	cnc_trigger_set(f.rust, 2, 2);
	f.cpp->Cell = 77;
	cnc_trigger_set(f.rust, 3, 77);

	ObjectClass cpp_object;
	void * rust_object = cnc_trigger_object_new();
	cpp_object.Trigger = f.cpp;
	cnc_trigger_object_set_trigger(rust_object, f.rust);
	Map[77].Trigger = f.cpp;
	cnc_trigger_map_cell_set(77, f.rust);

	spring_pair(f, TEVENT_ANY, 77, false, &cpp_object, rust_object);
	check_eq(1, (int)f.cpp->AttachCount, "one attachment left");
	check_eq(1, cpp_object.Trigger == NULL, "the object is detached");
	check_eq(1, Map[77].Trigger == NULL, "the cell is detached");
	check_eq(1, cnc_trigger_object_trigger(rust_object) == NULL,
	         "the rust object is detached");
	check_eq(1, cnc_trigger_map_cell(77) == NULL, "the rust cell is detached");
	check_eq(0, detach_calls_cpp(), "no detach-all while attachments remain");

	// The last attachment springs and deletes.
	f.cpp->AttachCount = 1;
	cnc_trigger_set(f.rust, 2, 1);
	cpp_object.Trigger = f.cpp;
	cnc_trigger_object_set_trigger(rust_object, f.rust);
	spring_pair(f, TEVENT_ANY, 0, false, &cpp_object, rust_object);
	check_eq(1, detach_calls_cpp(), "the last attachment detaches");
	check_eq(0, Triggers.Count(), "the trigger deleted itself");

	cnc_trigger_object_delete(rust_object);
}

static void case_volatile_delete()
{
	case_index++;
	reset_world();

	Fixture f;
	f.type.Event1.Result = 1;
	f.type.Action1.Result = 1;
	f.type.IsPersistant = TriggerTypeClass::VOLATILE;
	f.create();
	int target = (int)f.cpp->As_Target();

	ObjectClass cpp_object;
	void * rust_object = cnc_trigger_object_new();

	spring_pair(f, TEVENT_ANY, 0, false, &cpp_object, rust_object);
	check_eq(1, detach_calls_cpp(), "detach-all called");
	check_eq(target, detach_target_cpp(), "the target is the trigger");
	check_eq(1, detach_all_cpp(), "the all flag is true");
	check_eq(0, Triggers.Count(), "the trigger deleted itself");

	cnc_trigger_object_delete(rust_object);
}

static void case_inactive()
{
	case_index++;
	reset_world();

	Fixture f;
	f.type.Event1.Result = 1;
	f.type.Action1.Result = 1;
	f.create();
	f.cpp->IsActive = false;
	cnc_trigger_set(f.rust, 1, 0);

	ObjectClass cpp_object;
	void * rust_object = cnc_trigger_object_new();

	spring_pair(f, TEVENT_ANY, 0, false, &cpp_object, rust_object);
	check_eq(0, (int)f.cpp->IsActive, "still inactive");
	check_eq(1, Triggers.Count(), "not deleted");
	check_eq(0, detach_calls_cpp(), "no detach for an inactive trigger");

	cnc_trigger_object_delete(rust_object);
}

static void case_find_or_make()
{
	case_index++;
	reset_world();

	Fixture f;
	TriggerClass * cpp_first = Find_Or_Make(&f.type);
	void * rust_first = cnc_trigger_find_or_make(f.rust_type);
	TriggerClass * cpp_second = Find_Or_Make(&f.type);
	void * rust_second = cnc_trigger_find_or_make(f.rust_type);
	check_eq(1, cpp_first == cpp_second, "cpp reuses the trigger");
	check_eq(1, rust_first == rust_second, "rust reuses the trigger");
	check_same(Triggers.Count(), cnc_trigger_count(), "one pooled trigger");

	TriggerTypeClass other;
	void * rust_other = cnc_trigger_type_new();
	TriggerClass * cpp_third = Find_Or_Make(&other);
	void * rust_third = cnc_trigger_find_or_make(rust_other);
	check_same(Triggers.Count(), cnc_trigger_count(), "two pooled triggers");
	check_eq(1, cpp_third != cpp_first, "a different type is a new trigger");
	check_eq(1, rust_third != rust_first, "a different type is a new trigger");

	delete cpp_first;
	delete cpp_third;
	cnc_trigger_delete(rust_first);
	cnc_trigger_delete(rust_third);
	cnc_trigger_type_delete(rust_other);
	check_same(Triggers.Count(), cnc_trigger_count(), "pool empty");
}

static void case_init()
{
	case_index++;
	reset_world();

	Fixture f;
	f.create();
	TriggerClass::Init();
	cnc_trigger_init();
	check_same(Triggers.Count(), cnc_trigger_count(), "pool cleared");
	check_eq(0, Triggers.Count(), "empty");
	f.forget_triggers();
}

static void case_destructor_bookkeeping()
{
	case_index++;
	reset_world();
	GameActive = true;
	cnc_trigger_game_active_set(1);

	Fixture f;
	f.type.House = HOUSE_USSR;
	f.type.Action1.Action = TACTION_ALLOWWIN;
	f.type.Attach = ATTACH_GENERAL;
	f.create();

	// Both vectors hold the trigger at index 0; the counters start at 1.
	LogicTriggers.Fixture_Set(0, f.cpp);
	cnc_trigger_logic_set(0, f.rust);
	LogicTriggerID = 1;
	cnc_trigger_logic_id_set(1);
	MapTriggers.Fixture_Set(0, f.cpp);
	cnc_trigger_map_set(0, f.rust);
	MapTriggerID = 1;
	cnc_trigger_map_id_set(1);

	HouseClass * cpp_house = Houses.Ptr(HOUSE_USSR);
	void * rust_house = cnc_trigger_house_ptr(HOUSE_USSR);
	cpp_house->Blockage = 1;
	cnc_trigger_house_set(rust_house, 1);

	// The general attach bit decrements the logic counter.
	delete f.cpp;
	f.cpp = NULL;
	cnc_trigger_delete(f.rust);
	f.rust = NULL;

	check_eq(0, LogicTriggerID, "logic counter decremented");
	check_eq(1, MapTriggerID, "the map attach bit is not set");
	check_eq(0, cpp_house->Blockage, "cpp blockage decremented");
	check_eq(15 * 4, (int)cpp_house->BorrowedTime, "cpp borrowed time armed");
	check_same(cpp_house->Blockage, cnc_trigger_house(rust_house, 0),
	           "rust blockage");
	check_same((int)cpp_house->BorrowedTime, cnc_trigger_house(rust_house, 1),
	           "rust borrowed time");
	compare_pools("destructor pools");
}

static void case_destructor_map_bit()
{
	case_index++;
	reset_world();
	GameActive = true;
	cnc_trigger_game_active_set(1);

	Fixture f;
	f.type.Attach = ATTACH_MAP;
	f.create();

	MapTriggers.Fixture_Set(0, f.cpp);
	cnc_trigger_map_set(0, f.rust);
	MapTriggerID = 1;
	cnc_trigger_map_id_set(1);

	delete f.cpp;
	f.cpp = NULL;
	cnc_trigger_delete(f.rust);
	f.rust = NULL;

	check_eq(0, MapTriggerID, "map counter decremented");
	check_eq(0, LogicTriggerID, "logic counter untouched");
	compare_pools("map-bit pools");
}

static void case_detach()
{
	case_index++;
	reset_world();

	Fixture f;
	f.create();
	f.cpp->Detach((TARGET)Build_Target(RTTI_TRIGGERTYPE, 5), true);
	f.cpp->Detach((TARGET)Build_Target(RTTI_TRIGGER, 5), true);
	f.cpp->Detach(0, true);
	cnc_trigger_detach(f.rust, (int)Build_Target(RTTI_TRIGGERTYPE, 5), 1);
	cnc_trigger_detach(f.rust, (int)Build_Target(RTTI_TRIGGER, 5), 1);
	cnc_trigger_detach(f.rust, 0, 1);
	compare_trigger("detach", f);
	check_eq(0, detach_calls_cpp(), "Detach never calls the global");
}

static void case_map_mask()
{
	case_index++;
	reset_world();

	Fixture f;
	f.create();
	Map[0].Trigger = f.cpp;
	cnc_trigger_map_cell_set(0, f.rust);
	Map[16384 & (MAP_CELL_TOTAL - 1)].Trigger = f.cpp;
	cnc_trigger_map_cell_set(16384, f.rust);
	check_eq(1, Map[0].Trigger == f.cpp, "cpp aliases");
	check_eq(1, cnc_trigger_map_cell(16384) == f.rust, "rust aliases");
}

int main()
{
	case_fresh_type();
	case_constructor();
	case_multi_only();
	case_event_false();
	case_multi_and();
	case_multi_or_and_linked();
	case_forced();
	case_semipersistant();
	case_volatile_delete();
	case_inactive();
	case_find_or_make();
	case_init();
	case_destructor_bookkeeping();
	case_destructor_map_bit();
	case_detach();
	case_map_mask();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
