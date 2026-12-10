// Differential test: `TriggerTypeClass` from REDALERT/TRIGTYPE.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/trigtype/`; the Rust side is `rust/cnc_trigtype`. Both are
// driven with the same INI entries, format counter, team heap and trigger
// pool, and every observable -- the type fields, the event/action token
// fields, the pool contents, the INI output -- is compared.
//
// What is worth pinning, read off the shipped function:
//
//   * the constructor takes the pool ID, sets the rtti, and leaves
//     `IsActive` to the pool's `operator new`;
//   * `Attaches_To` ors the second event only when `EventControl` is not
//     `MULTI_ONLY`;
//   * `Read_INI` creates one pooled type per `Trigs` entry and, for
//     `NewINIFormat < 2`, resolves the stored trigger names through
//     `From_Name` and frees them;
//   * `Fill_In` reads the four header tokens, then the event and action
//     token parsers;
//   * `Write_INI` clears `Triggers` and `Trigs` before writing;
//   * `From_Name` is a case-insensitive pool scan.
//
// Build/run via `cpp/harness/run.sh` from the repository root (manual
// equivalent: build `rust/cnc_trigtype` release, then clang++ this file
// with `cpp/extracted/trigtype/trigtype.cpp` and
// `cpp/extracted/trigtype/trigtypestub.cpp` against the staticlib).
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "trigtype.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_trigtype_new(void);
void cnc_trigtype_delete(void *type);
int cnc_trigtype_get(const void *type, int field);
void cnc_trigtype_set(void *type, unsigned char is_persistant, signed char house,
                      unsigned char event_control, unsigned char action_control);
const char *cnc_trigtype_name(const void *type);
void cnc_trigtype_set_name(void *type, const char *name);
long long cnc_trigtype_event_field(const void *type, int which, int field);
void cnc_trigtype_set_event(void *type, int which, unsigned char event,
                            long long team_raw, long long data);
long long cnc_trigtype_action_field(const void *type, int which, int field);
void cnc_trigtype_set_action(void *type, int which, unsigned char action,
                             long long team_raw, long long trigger_raw,
                             long long data);
int cnc_trigtype_as_target(const void *type);
int cnc_trigtype_attaches_to(const void *type);
int cnc_trigtype_attaches_event(unsigned char event);
void cnc_trigtype_detach(void *type, int target, int all);
void cnc_trigtype_init(void);
int cnc_trigtype_count(void);
void *cnc_trigtype_ptr(int index);
int cnc_trigtype_id(void *type);
int cnc_trigtype_logical_id(void *type);
void *cnc_trigtype_from_name(const char *name);
void cnc_trigtype_fill_in(void *type, char *name, char *entry);
void cnc_trigtype_build_ini_entry(const void *type, char *buffer);
void cnc_trigtype_read_ini(void *ini);
void cnc_trigtype_write_ini(void *ini);
int cnc_trigtype_format_get(void);
void cnc_trigtype_format_set(int value);
int cnc_trigtype_team_add(const char *name);
void cnc_trigtype_team_clear(void);
int cnc_trigtype_team_count(void);
void *cnc_trigtype_team_ptr(int index);
int cnc_trigtype_team_logical(void *team);
const char *cnc_trigtype_team_name(const void *team);
void *cnc_trigtype_ini_new(void);
void cnc_trigtype_ini_delete(void *ini);
int cnc_trigtype_ini_put(void *ini, const char *section, const char *entry,
                         const char *value);
char *cnc_trigtype_ini_get(const void *ini, const char *section,
                           const char *entry, char *buffer, int size);
int cnc_trigtype_ini_entry_count(const void *ini, const char *section);
const char *cnc_trigtype_ini_get_entry(const void *ini, const char *section,
                                       int index);
void cnc_trigtype_ini_clear(void *ini, const char *section);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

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

void check_true(bool condition, const char *what)
{
	checks++;
	if (!condition) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s\n", case_index, what);
		}
	}
}

void reset_world()
{
	TriggerTypeClass::Init();
	TeamTypes.Fixture_Clear();
	NewINIFormat = 0;
	cnc_trigtype_init();
	cnc_trigtype_team_clear();
	cnc_trigtype_format_set(0);
}

// Compare one pooled type on both sides, field by field. Raw trigger
// pointers in the old format are compared by the text they point at, not
// by address.
void compare_type(TriggerTypeClass *cpp, void *rust, const char *tag)
{
	char what[128];
#define FIELD(getter, label) \
	do { \
		std::snprintf(what, sizeof(what), "%s %s", tag, label); \
		check_same((long long)(getter##_cpp), (long long)(getter##_rust), what); \
	} while (0)
	long long IsActive_cpp = cpp->IsActive;
	long long IsActive_rust = cnc_trigtype_get(rust, 0);
	FIELD(IsActive, "IsActive");
	long long IsPersistant_cpp = cpp->IsPersistant;
	long long IsPersistant_rust = cnc_trigtype_get(rust, 1);
	FIELD(IsPersistant, "IsPersistant");
	long long House_cpp = cpp->House;
	long long House_rust = cnc_trigtype_get(rust, 2);
	FIELD(House, "House");
	long long EventControl_cpp = cpp->EventControl;
	long long EventControl_rust = cnc_trigtype_get(rust, 3);
	FIELD(EventControl, "EventControl");
	long long ActionControl_cpp = cpp->ActionControl;
	long long ActionControl_rust = cnc_trigtype_get(rust, 4);
	FIELD(ActionControl, "ActionControl");
	long long RTTI_cpp = cpp->RTTI;
	long long RTTI_rust = cnc_trigtype_get(rust, 5);
	FIELD(RTTI, "RTTI");
	long long ID_cpp = cpp->ID;
	long long ID_rust = cnc_trigtype_get(rust, 6);
	FIELD(ID, "ID");
	long long FullName_cpp = cpp->FullName;
	long long FullName_rust = cnc_trigtype_get(rust, 7);
	FIELD(FullName, "FullName");
#undef FIELD
	std::snprintf(what, sizeof(what), "%s IniName", tag);
	check_text(cpp->IniName, cnc_trigtype_name(rust), what);

	TEventClass *events_cpp[2] = { &cpp->Event1, &cpp->Event2 };
	for (int which = 0; which < 2; which++) {
		TEventClass *e = events_cpp[which];
		std::snprintf(what, sizeof(what), "%s Event%d.Event", tag, which + 1);
		check_same(e->Event, cnc_trigtype_event_field(rust, which, 0), what);
		std::snprintf(what, sizeof(what), "%s Event%d.TeamRaw", tag, which + 1);
		check_same(e->Team.Raw(), cnc_trigtype_event_field(rust, which, 1), what);
		std::snprintf(what, sizeof(what), "%s Event%d.Data", tag, which + 1);
		check_same(e->Data.Value, cnc_trigtype_event_field(rust, which, 2), what);
		std::snprintf(what, sizeof(what), "%s Event%d.TeamLogical", tag, which + 1);
		check_same(TeamTypes.Logical_ID((TeamTypeClass *)e->Team),
		           cnc_trigtype_event_field(rust, which, 3), what);
	}
	TActionClass *actions_cpp[2] = { &cpp->Action1, &cpp->Action2 };
	for (int which = 0; which < 2; which++) {
		TActionClass *a = actions_cpp[which];
		std::snprintf(what, sizeof(what), "%s Action%d.Action", tag, which + 1);
		check_same(a->Action, cnc_trigtype_action_field(rust, which, 0), what);
		std::snprintf(what, sizeof(what), "%s Action%d.TeamRaw", tag, which + 1);
		check_same(a->Team.Raw(), cnc_trigtype_action_field(rust, which, 1), what);
		std::snprintf(what, sizeof(what), "%s Action%d.Data", tag, which + 1);
		check_same(a->Data.Value, cnc_trigtype_action_field(rust, which, 3), what);
		std::snprintf(what, sizeof(what), "%s Action%d.TeamLogical", tag, which + 1);
		check_same(TeamTypes.Logical_ID((TeamTypeClass *)a->Team),
		           cnc_trigtype_action_field(rust, which, 4), what);
		// Trigger raw: an index in the new format, a name pointer in
		// the old. Compare indices directly; compare old-format
		// pointers by text.
		long long cpp_raw = a->Trigger.Raw();
		long long rust_raw = cnc_trigtype_action_field(rust, which, 2);
		std::snprintf(what, sizeof(what), "%s Action%d.TriggerKind", tag, which + 1);
		if (cpp_raw > 4096 && rust_raw > 4096) {
			check_true(cpp_raw != 0 && rust_raw != 0, what);
			std::snprintf(what, sizeof(what), "%s Action%d.TriggerName", tag, which + 1);
			check_text((char const *)cpp_raw, (char const *)rust_raw, what);
		} else {
			check_same(cpp_raw, rust_raw, what);
		}
		std::snprintf(what, sizeof(what), "%s Action%d.TriggerLogical", tag, which + 1);
		check_same(TriggerTypes.Logical_ID((TriggerTypeClass *)a->Trigger),
		           cnc_trigtype_action_field(rust, which, 5), what);
	}
}

void compare_pools(const char *tag)
{
	char what[128];
	std::snprintf(what, sizeof(what), "%s pool count", tag);
	check_same(TriggerTypes.Count(), cnc_trigtype_count(), what);
	for (int i = 0; i < TriggerTypes.Count(); i++) {
		std::snprintf(what, sizeof(what), "%s pool[%d] id", tag, i);
		check_same(TriggerTypes.ID(TriggerTypes.Ptr(i)),
		           cnc_trigtype_id(cnc_trigtype_ptr(i)), what);
	}
}

} // namespace

int main()
{
	// Case 1: fresh defaults and pool behaviour.
	{
		case_index = 1;
		reset_world();
		TriggerTypeClass *cpp1 = new TriggerTypeClass();
		void *rust1 = cnc_trigtype_new();
		TriggerTypeClass *cpp2 = new TriggerTypeClass();
		void *rust2 = cnc_trigtype_new();
		TriggerTypeClass *cpp3 = new TriggerTypeClass();
		void *rust3 = cnc_trigtype_new();
		compare_type(cpp1, rust1, "case1 first");
		compare_type(cpp2, rust2, "case1 second");
		compare_type(cpp3, rust3, "case1 third");
		compare_pools("case1");
		check_same(cpp1->As_Target(), cnc_trigtype_as_target(rust1), "case1 As_Target first");
		check_same(cpp3->As_Target(), cnc_trigtype_as_target(rust3), "case1 As_Target third");
		delete cpp2;
		cnc_trigtype_delete(rust2);
		compare_pools("case1 after delete");
		check_same(cpp3->ID, cnc_trigtype_get(rust3, 6), "case1 survivor ID field");
		check_same(cpp3->IsActive, cnc_trigtype_get(rust3, 0), "case1 survivor IsActive");
		delete cpp1;
		delete cpp3;
		cnc_trigtype_delete(rust1);
		cnc_trigtype_delete(rust3);
		compare_pools("case1 drained");
	}

	// Case 2: From_Name.
	{
		case_index = 2;
		reset_world();
		TriggerTypeClass *cpp1 = new TriggerTypeClass();
		void *rust1 = cnc_trigtype_new();
		TriggerTypeClass *cpp2 = new TriggerTypeClass();
		void *rust2 = cnc_trigtype_new();
		cpp1->Set_Name("Alpha");
		cpp2->Set_Name("beta");
		cnc_trigtype_set_name(rust1, "Alpha");
		cnc_trigtype_set_name(rust2, "beta");
		check_same(TriggerTypes.ID(TriggerTypeClass::From_Name("ALPHA")),
		           cnc_trigtype_id(cnc_trigtype_from_name("ALPHA")), "case2 ALPHA");
		check_same(TriggerTypes.ID(TriggerTypeClass::From_Name("Beta")),
		           cnc_trigtype_id(cnc_trigtype_from_name("Beta")), "case2 Beta");
		check_true(TriggerTypeClass::From_Name("gamma") == NULL, "case2 missing cpp");
		check_true(cnc_trigtype_from_name("gamma") == NULL, "case2 missing rust");
		check_true(TriggerTypeClass::From_Name(NULL) == NULL, "case2 null cpp");
		check_true(cnc_trigtype_from_name(NULL) == NULL, "case2 null rust");
		delete cpp1;
		delete cpp2;
		cnc_trigtype_delete(rust1);
		cnc_trigtype_delete(rust2);
	}

	// Case 3: Attaches_To sweep.
	{
		case_index = 3;
		reset_world();
		TriggerTypeClass *cpp = new TriggerTypeClass();
		void *rust = cnc_trigtype_new();
		for (int event = 0; event < 33; event++) {
			char what[96];
			std::snprintf(what, sizeof(what), "case3 Attaches_To(%d)", event);
			check_same(::Attaches_To((TEventType)event),
			           cnc_trigtype_attaches_event((unsigned char)event), what);
		}
		for (int control = 0; control < 4; control++) {
			for (int event = 0; event < 33; event += 7) {
				cpp->Event1.Event = (TEventType)event;
				cpp->Event2.Event = TEVENT_TIME;
				cpp->EventControl = (MultiStyleType)control;
				cnc_trigtype_set_event(rust, 0, (unsigned char)event, -1, 0);
				cnc_trigtype_set_event(rust, 1, TEVENT_TIME, -1, 0);
				cnc_trigtype_set(rust, cpp->IsPersistant, cpp->House,
				                 (unsigned char)control, cpp->ActionControl);
				char what[96];
				std::snprintf(what, sizeof(what), "case3 control %d event %d", control, event);
				check_same(cpp->Attaches_To(), cnc_trigtype_attaches_to(rust), what);
			}
		}
		delete cpp;
		cnc_trigtype_delete(rust);
	}

	// Case 4: Detach.
	{
		case_index = 4;
		reset_world();
		TeamTypes.Fixture_Add("TEAM_A");
		TeamTypes.Fixture_Add("TEAM_B");
		cnc_trigtype_team_add("TEAM_A");
		cnc_trigtype_team_add("TEAM_B");
		TriggerTypeClass *cpp = new TriggerTypeClass();
		void *rust = cnc_trigtype_new();
		TriggerTypeClass *other_cpp = new TriggerTypeClass();
		void *other_rust = cnc_trigtype_new();
		cpp->Action1.Action = TACTION_ALLOWWIN;
		cpp->Action1.Team.Set_Raw(0);
		cpp->Action1.Trigger.Set_Raw(1);
		cpp->Action1.Data.Value = 99;
		cpp->Action2.Action = TACTION_WIN;
		cpp->Action2.Team.Set_Raw(1);
		cpp->Action2.Trigger.Set_Raw(0);
		cpp->Action2.Data.Value = -1;
		cnc_trigtype_set_action(rust, 0, TACTION_ALLOWWIN, 0, 1, 99);
		cnc_trigtype_set_action(rust, 1, TACTION_WIN, 1, 0, -1);
		int team_target = (RTTI_TEAM << 24) | 1;
		cpp->Detach(team_target, true);
		cnc_trigtype_detach(rust, team_target, 1);
		compare_type(cpp, rust, "case4 after team detach");
		int type_target = other_cpp->As_Target();
		cpp->Detach(type_target, false);
		cnc_trigtype_detach(rust, cnc_trigtype_as_target(other_rust), 0);
		compare_type(cpp, rust, "case4 after type detach");
		delete cpp;
		delete other_cpp;
		cnc_trigtype_delete(rust);
		cnc_trigtype_delete(other_rust);
	}

	// Case 5: Fill_In, default format.
	{
		case_index = 5;
		reset_world();
		NewINIFormat = 2;
		cnc_trigtype_format_set(2);
		TriggerTypeClass *cpp = new TriggerTypeClass();
		void *rust = cnc_trigtype_new();
		char entry_cpp[256];
		char entry_rust[256];
		std::strcpy(entry_cpp, "2,3,1,2,8,1,42,6,0,-7,15,2,3,99,0,0,0,-1");
		std::strcpy(entry_rust, "2,3,1,2,8,1,42,6,0,-7,15,2,3,99,0,0,0,-1");
		cpp->Fill_In((char *)"TRIG1", entry_cpp);
		cnc_trigtype_fill_in(rust, (char *)"TRIG1", entry_rust);
		compare_type(cpp, rust, "case5");
		delete cpp;
		cnc_trigtype_delete(rust);
	}

	// Case 6: Fill_In, old format (team names + trigger-name pointers).
	{
		case_index = 6;
		reset_world();
		TeamTypes.Fixture_Add("TEAM_A");
		TeamTypes.Fixture_Add("TEAM_B");
		cnc_trigtype_team_add("TEAM_A");
		cnc_trigtype_team_add("TEAM_B");
		TriggerTypeClass *cpp = new TriggerTypeClass();
		void *rust = cnc_trigtype_new();
		char entry_cpp[256];
		char entry_rust[256];
		const char *text = "1,2,0,3,8,x,x,TEAM_B,42,x,6,x,x,TEAM_A,-7,x,"
		                   "15,TEAM_A,OTHER,99,1,TEAM_B,TRIG1,-1";
		std::strcpy(entry_cpp, text);
		std::strcpy(entry_rust, text);
		cpp->Fill_In((char *)"TRIG1", entry_cpp);
		cnc_trigtype_fill_in(rust, (char *)"TRIG1", entry_rust);
		compare_type(cpp, rust, "case6");
		// Release both sides' strdup'd names.
		{
			char *p1 = (char *)cpp->Action1.Trigger.Raw();
			char *p2 = (char *)cpp->Action2.Trigger.Raw();
			if (p1) std::free(p1);
			if (p2) std::free(p2);
			long long r1 = cnc_trigtype_action_field(rust, 0, 2);
			long long r2 = cnc_trigtype_action_field(rust, 1, 2);
			if (r1) std::free((void *)r1);
			if (r2) std::free((void *)r2);
		}
		delete cpp;
		cnc_trigtype_delete(rust);
	}

	// Case 7: Read_INI, default format.
	{
		case_index = 7;
		reset_world();
		NewINIFormat = 2;
		cnc_trigtype_format_set(2);
		CCINIClass ini_cpp;
		ini_cpp.Put_String("Trigs", "TRIG1", "2,3,1,2,8,1,42,6,0,-7,15,2,3,99,0,0,0,-1");
		ini_cpp.Put_String("Trigs", "TRIG2", "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0");
		void *ini_rust = cnc_trigtype_ini_new();
		cnc_trigtype_ini_put(ini_rust, "Trigs", "TRIG1",
		                     "2,3,1,2,8,1,42,6,0,-7,15,2,3,99,0,0,0,-1");
		cnc_trigtype_ini_put(ini_rust, "Trigs", "TRIG2",
		                     "0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0");
		TriggerTypeClass::Read_INI(ini_cpp);
		cnc_trigtype_read_ini(ini_rust);
		compare_pools("case7");
		for (int i = 0; i < TriggerTypes.Count(); i++) {
			char tag[32];
			std::snprintf(tag, sizeof(tag), "case7 [%d]", i);
			compare_type(TriggerTypes.Ptr(i), cnc_trigtype_ptr(i), tag);
		}
		cnc_trigtype_ini_delete(ini_rust);
	}

	// Case 8: Read_INI, old format with the name fixup.
	{
		case_index = 8;
		reset_world();
		TeamTypes.Fixture_Add("TEAM_A");
		cnc_trigtype_team_add("TEAM_A");
		CCINIClass ini_cpp;
		ini_cpp.Put_String("Trigs", "TRIG1",
			"2,3,1,2,8,x,x,TEAM_A,42,x,6,x,x,TEAM_A,-7,x,15,TEAM_A,TRIG2,99,1,TEAM_A,TRIG1,-1");
		ini_cpp.Put_String("Trigs", "TRIG2",
			"0,0,0,0,0,x,x,TEAM_A,0,x,0,x,x,TEAM_A,0,x,0,TEAM_A,TEAM_A,0,0,TEAM_A,TRIG1,0");
		void *ini_rust = cnc_trigtype_ini_new();
		cnc_trigtype_ini_put(ini_rust, "Trigs", "TRIG1",
			"2,3,1,2,8,x,x,TEAM_A,42,x,6,x,x,TEAM_A,-7,x,15,TEAM_A,TRIG2,99,1,TEAM_A,TRIG1,-1");
		cnc_trigtype_ini_put(ini_rust, "Trigs", "TRIG2",
			"0,0,0,0,0,x,x,TEAM_A,0,x,0,x,x,TEAM_A,0,x,0,TEAM_A,TEAM_A,0,0,TEAM_A,TRIG1,0");
		TriggerTypeClass::Read_INI(ini_cpp);
		cnc_trigtype_read_ini(ini_rust);
		compare_pools("case8");
		for (int i = 0; i < TriggerTypes.Count(); i++) {
			char tag[32];
			std::snprintf(tag, sizeof(tag), "case8 [%d]", i);
			compare_type(TriggerTypes.Ptr(i), cnc_trigtype_ptr(i), tag);
		}
		cnc_trigtype_ini_delete(ini_rust);
	}

	// Case 9: Write_INI and Build_INI_Entry.
	{
		case_index = 9;
		reset_world();
		NewINIFormat = 2;
		cnc_trigtype_format_set(2);
		TeamTypes.Fixture_Add("TEAM_A");
		TeamTypes.Fixture_Add("TEAM_B");
		cnc_trigtype_team_add("TEAM_A");
		cnc_trigtype_team_add("TEAM_B");
		TriggerTypeClass *cpp1 = new TriggerTypeClass();
		void *rust1 = cnc_trigtype_new();
		TriggerTypeClass *cpp2 = new TriggerTypeClass();
		void *rust2 = cnc_trigtype_new();
		cpp1->Set_Name("TRIG1");
		cpp2->Set_Name("TRIG2");
		cnc_trigtype_set_name(rust1, "TRIG1");
		cnc_trigtype_set_name(rust2, "TRIG2");
		cpp1->IsPersistant = TriggerTypeClass::PERSISTANT;
		cpp1->House = HOUSE_ENGLAND;
		cpp1->EventControl = MULTI_AND;
		cpp1->ActionControl = MULTI_OR;
		cpp1->Event1.Event = TEVENT_ANY;
		cpp1->Event1.Team.Set_Raw(1);
		cpp1->Event1.Data.Value = 42;
		cpp1->Event2.Event = TEVENT_ATTACKED;
		cpp1->Event2.Team.Set_Raw(0);
		cpp1->Event2.Data.Value = -7;
		cpp1->Action1.Action = TACTION_ALLOWWIN;
		cpp1->Action1.Team.Set_Raw(1);
		cpp1->Action1.Trigger.Set_Raw(1);
		cpp1->Action1.Data.Value = 99;
		cpp1->Action2.Action = TACTION_NONE;
		cpp1->Action2.Team.Set_Raw(-1);
		cpp1->Action2.Trigger.Set_Raw(-1);
		cpp1->Action2.Data.Value = -1;
		cnc_trigtype_set(rust1, TriggerTypeClass::PERSISTANT, HOUSE_ENGLAND, MULTI_AND, MULTI_OR);
		cnc_trigtype_set_event(rust1, 0, TEVENT_ANY, 1, 42);
		cnc_trigtype_set_event(rust1, 1, TEVENT_ATTACKED, 0, -7);
		cnc_trigtype_set_action(rust1, 0, TACTION_ALLOWWIN, 1, 1, 99);
		cnc_trigtype_set_action(rust1, 1, TACTION_NONE, -1, -1, -1);

		char buf_cpp[512];
		char buf_rust[512];
		std::memset(buf_cpp, 0, sizeof(buf_cpp));
		std::memset(buf_rust, 0, sizeof(buf_rust));
		cpp1->Build_INI_Entry(buf_cpp);
		cnc_trigtype_build_ini_entry(rust1, buf_rust);
		check_text(buf_cpp, buf_rust, "case9 Build_INI_Entry");

		CCINIClass ini_cpp;
		ini_cpp.Put_String("Triggers", "STALE", "junk");
		ini_cpp.Put_String("Trigs", "STALE", "junk");
		void *ini_rust = cnc_trigtype_ini_new();
		cnc_trigtype_ini_put(ini_rust, "Triggers", "STALE", "junk");
		cnc_trigtype_ini_put(ini_rust, "Trigs", "STALE", "junk");
		TriggerTypeClass::Write_INI(ini_cpp);
		cnc_trigtype_write_ini(ini_rust);
		check_same(ini_cpp.Entry_Count("Triggers"),
		           cnc_trigtype_ini_entry_count(ini_rust, "Triggers"),
		           "case9 Triggers cleared");
		check_same(ini_cpp.Entry_Count("Trigs"),
		           cnc_trigtype_ini_entry_count(ini_rust, "Trigs"),
		           "case9 Trigs count");
		char out_cpp[512];
		char out_rust[512];
		ini_cpp.Get_String("Trigs", "TRIG1", NULL, out_cpp, sizeof(out_cpp));
		cnc_trigtype_ini_get(ini_rust, "Trigs", "TRIG1", out_rust, sizeof(out_rust));
		check_text(out_cpp, out_rust, "case9 TRIG1 entry");
		ini_cpp.Get_String("Trigs", "TRIG2", NULL, out_cpp, sizeof(out_cpp));
		cnc_trigtype_ini_get(ini_rust, "Trigs", "TRIG2", out_rust, sizeof(out_rust));
		check_text(out_cpp, out_rust, "case9 TRIG2 entry");
		cnc_trigtype_ini_delete(ini_rust);
		delete cpp1;
		delete cpp2;
		cnc_trigtype_delete(rust1);
		cnc_trigtype_delete(rust2);
	}

	// Case 10: Init frees the pool on both sides.
	{
		case_index = 10;
		reset_world();
		TriggerTypeClass *cpp = new TriggerTypeClass();
		void *rust = cnc_trigtype_new();
		(void)cpp;
		(void)rust;
		TriggerTypeClass::Init();
		cnc_trigtype_init();
		compare_pools("case10");
		check_true(TriggerTypes.Ptr(0) == NULL, "case10 cpp empty");
		check_true(cnc_trigtype_ptr(0) == NULL, "case10 rust empty");
	}

	std::printf("trigtype_diff: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
