// Differential test: REDALERT/TEVENT.CPP vs the cpp2rust translation
// (rust/cnc_tevent), over the shared closure in
// cpp/extracted/tevent/teventstub.cpp (scripted house/team/scenario
// tables, translated with the unit).
//
// Measured with tools/measure_units.py --defines shipped: 388 own
// live lines. Swept: TEventClass::operator() across the global-flag,
// mission-timer, time, house-scan, just-built, leaves-map and
// object-owner paths; Reset; Read_INI in all three formats;
// Build_INI_Entry; the Event_From_Name/Name_From_Event/Event_Needs/
// Attaches_To sweeps; Draw_It grad/non-grad paths. After every case
// the full snapshot (event/data fields, TD state, Scen globals,
// recorder counters) is compared.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS \
//     -Icpp/extracted/tevent -isystem cpp/win32shim \
//     cpp/harness/tevent_diff.cpp cpp/extracted/tevent/tevent.cpp \
//     cpp/extracted/tevent/teventstub.cpp \
//     rust/target/release/libcnc_tevent.a -lpthread -ldl -lm \
//     -o /tmp/cnc_tevent_diff && /tmp/cnc_tevent_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#define private public
#include "tevent.h"
#undef private

extern "C" {
void *cnc_tevent_new(int event);
void cnc_tevent_destroy(void *ptr);
void *cnc_tevent_td_new(void);
void cnc_tevent_td_destroy(void *ptr);
void cnc_tevent_reset(void *event, void *td);
int cnc_tevent_call(void *event_ptr, void *td, int event, int house, void const *object, int forced);
void cnc_tevent_read_ini(void *event_ptr);
void cnc_tevent_build_ini_entry(void *event_ptr, char *out);
int cnc_tevent_event_from_name(char const *name);
char const *cnc_tevent_name_from_event(int event);
int cnc_tevent_event_needs(int event);
int cnc_tevent_attaches_to(int event);
TeventStubRecord *cnc_tevent_record_get(void);
void cnc_tevent_record_reset(void);
void cnc_tevent_scheme_set(int shadow);
int cnc_tevent_snapshot(void *event_ptr, void *td, long long *out, int len);
void cnc_tevent_set_event_data(void *event_ptr, int field, long long value);
void cnc_tevent_set_td_timer(void *td, int value, int active);
void cnc_tevent_set_bridge_count(int value);
void cnc_tevent_set_global_flag(int index, int value);
void cnc_tevent_set_mission_timer(int value, int active);
void *cnc_tevent_house_ptr(int house);
void cnc_tevent_house_set(int house, int field, long long value);
ObjectClass *cnc_tevent_new_object(void);
void cnc_tevent_object_set_owner(void *obj, int house);
TeamClass *cnc_tevent_new_team(void);
void cnc_tevent_team_set(void *team, int field, long long value);
void cnc_tevent_add_team(void *team);
int cnc_tevent_add_teamtype(char const *name);
void cnc_tevent_set_new_ini_format(int value);
void cnc_tevent_set_logic_page(void *page);
GraphicBufferClass *cnc_tevent_new_graphic_buffer(void);
int cnc_tevent_event_choice_event(int index);
void cnc_tevent_draw_it(int event, int index, int x, int y, int width, int height, int selected, int flags);
void cnc_tevent_strtok_prime(char *buf);
}

namespace {

int checks = 0;
int failures = 0;
char const *current_case = "";

void expect_eq(const char *label, long long got, long long want)
{
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAIL [%s] %s: got %lld want %lld\n", current_case, label, got, want);
    }
}

void expect_str(const char *label, char const *got, char const *want)
{
    checks++;
    if (std::strcmp(got, want) != 0) {
        failures++;
        std::printf("FAIL [%s] %s: got \"%s\" want \"%s\"\n", current_case, label, got, want);
    }
}

long long hash_bytes(unsigned char const *s, int n)
{
    uint64_t h = 5381;
    for (int i = 0; i < n; i++) h = h * 33 + s[i];
    return (long long)h;
}

long long hash_flags()
{
    uint64_t h = 5381;
    for (int i = 0; i < 30; i++) h = h * 33 + (Scen.GlobalFlags[i] ? 1 : 0);
    return (long long)h;
}

void snapshot_cpp(TEventClass const &e, TDEventClass const &td, long long out[24])
{
    TeventStubRecord &r = *CNC_TEVENT_Record_Get();
    for (int i = 0; i < 24; i++) out[i] = 0;
    out[0] = e.Event;
    out[1] = TeamTypes.Logical_ID(e.Team);
    out[2] = e.Data.Structure;
    out[3] = e.Data.Unit;
    out[4] = e.Data.Infantry;
    out[5] = e.Data.Aircraft;
    out[6] = e.Data.House;
    out[7] = (long long)e.Data.Value;
    out[8] = td.IsTripped;
    out[9] = td.Timer.Value_;
    out[10] = td.Timer.Active_ ? 1 : 0;
    out[11] = Scen.BridgeCount;
    out[12] = Scen.MissionTimer.Value_;
    out[13] = Scen.MissionTimer.Active_ ? 1 : 0;
    out[14] = hash_flags();
    out[15] = NewINIFormat;
    out[16] = r.FillRectCalls;
    out[17] = r.LastFillColor;
    out[18] = r.ClipTextCalls;
    out[19] = hash_bytes((unsigned char const *)r.LastClipText, (int)std::strlen(r.LastClipText));
    out[20] = r.SchemeShadow;
    out[21] = LogicPage ? 0 : 1;
    out[22] = Teams.Count_;
    out[23] = TeamTypes.Count_;
}

void compare_snapshot(TEventClass const &cpp_ev, TDEventClass const &cpp_td, void *rust_ev, void *rust_td)
{
    long long a[24], b[24];
    snapshot_cpp(cpp_ev, cpp_td, a);
    int n = cnc_tevent_snapshot(rust_ev, rust_td, b, 24);
    expect_eq("snapshot_len", n, 24);
    for (int i = 0; i < 24; i++) {
        checks++;
        if (a[i] != b[i]) {
            failures++;
            std::printf("FAIL [%s] snapshot[%d]: cpp %lld rust %lld\n", current_case, i, a[i], b[i]);
        }
    }
}

void fresh()
{
    CNC_TEVENT_Record_Reset();
    cnc_tevent_record_reset();
    std::memset(TeamTypes.Items, 0, sizeof(TeamTypes.Items));
    TeamTypes.Count_ = 0;
    std::memset(Teams.Items, 0, sizeof(Teams.Items));
    Teams.Count_ = 0;
}

void begin(const char *name)
{
    current_case = name;
    fresh();
    std::printf("case %s\n", name);
}

int call_both(TEventClass &cpp_ev, TDEventClass &cpp_td, void *rust_ev, void *rust_td,
              TEventType event, HousesType house, ObjectClass const *object, bool forced)
{
    int c = cpp_ev(cpp_td, event, house, object, forced) ? 1 : 0;
    int r = cnc_tevent_call(rust_ev, rust_td, (int)event, (int)house, object, forced ? 1 : 0);
    expect_eq("call_ret", c, r);
    compare_snapshot(cpp_ev, cpp_td, rust_ev, rust_td);
    return c;
}

} // namespace

int main()
{
    setbuf(stdout, NULL);

    // Free-function sweeps.
    current_case = "free_fns";
    std::printf("case %s\n", current_case);
    fresh();
    for (int i = 0; i < TEVENT_COUNT; i++) {
        char const *name = Name_From_Event((TEventType)i);
        expect_str("name_roundtrip", name, cnc_tevent_name_from_event(i));
        expect_eq("from_name", (int)Event_From_Name(name), cnc_tevent_event_from_name(name));
        expect_eq("needs", (int)Event_Needs((TEventType)i), cnc_tevent_event_needs(i));
        expect_eq("attaches", (int)Attaches_To((TEventType)i), cnc_tevent_attaches_to(i));
        expect_eq("choice_table", (int)EventChoices[i].Event, cnc_tevent_event_choice_event(i));
    }
    expect_eq("from_name_null", (int)Event_From_Name(0), cnc_tevent_event_from_name(0));
    expect_eq("from_name_miss", (int)Event_From_Name("no such event"), cnc_tevent_event_from_name("no such event"));
    expect_eq("from_name_case", (int)Event_From_Name("any event"), cnc_tevent_event_from_name("any event"));

    // Global set/clear.
    begin("global_set");
    {
        TEventClass cpp_ev(TEVENT_GLOBAL_SET);
        cpp_ev.Data.Value = 3;
        void *rev = cnc_tevent_new(TEVENT_GLOBAL_SET);
        cnc_tevent_set_event_data(rev, 6, 3);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        Scen.GlobalFlags[3] = true;
        cnc_tevent_set_global_flag(3, 1);
        expect_eq("ret_true", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        Scen.GlobalFlags[3] = false;
        cnc_tevent_set_global_flag(3, 0);
        expect_eq("ret_false", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }
    begin("global_clear");
    {
        TEventClass cpp_ev(TEVENT_GLOBAL_CLEAR);
        cpp_ev.Data.Value = 5;
        void *rev = cnc_tevent_new(TEVENT_GLOBAL_CLEAR);
        cnc_tevent_set_event_data(rev, 6, 5);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        expect_eq("ret_true", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        Scen.GlobalFlags[5] = true;
        cnc_tevent_set_global_flag(5, 1);
        expect_eq("ret_false", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Mission timer expired.
    begin("mission_timer");
    {
        TEventClass cpp_ev(TEVENT_MISSION_TIMER_EXPIRED);
        void *rev = cnc_tevent_new(TEVENT_MISSION_TIMER_EXPIRED);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        Scen.MissionTimer = 0;
        Scen.MissionTimer.Active_ = true;
        cnc_tevent_set_mission_timer(0, 1);
        expect_eq("ret_true", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        Scen.MissionTimer.Value_ = 7;
        cnc_tevent_set_mission_timer(7, 1);
        expect_eq("ret_running", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        Scen.MissionTimer.Active_ = false;
        cnc_tevent_set_mission_timer(7, 0);
        expect_eq("ret_inactive", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Time event + Reset.
    begin("time_event");
    {
        TEventClass cpp_ev(TEVENT_TIME);
        cpp_ev.Data.Value = 2;
        void *rev = cnc_tevent_new(TEVENT_TIME);
        cnc_tevent_set_event_data(rev, 6, 2);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        cpp_ev.Reset(cpp_td);
        cnc_tevent_reset(rev, rtd);
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        expect_eq("timer_armed", cpp_td.Timer.Value_, 2 * 90);
        expect_eq("ret_pending", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        cpp_td.Timer = 0;
        cnc_tevent_set_td_timer(rtd, 0, 0);
        expect_eq("ret_expired", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Forced trips and latches.
    begin("forced_and_none");
    {
        TEventClass cpp_ev(TEVENT_CREDITS);
        cpp_ev.Data.Value = 100;
        void *rev = cnc_tevent_new(TEVENT_CREDITS);
        cnc_tevent_set_event_data(rev, 6, 100);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        expect_eq("ret_forced", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, true), 1);
        expect_eq("ret_latched", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }
    begin("none_event");
    {
        TEventClass cpp_ev(TEVENT_NONE);
        void *rev = cnc_tevent_new(TEVENT_NONE);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        expect_eq("ret_false", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_ANY, HOUSE_GOOD, 0, false), 0);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Credits via house pointer.
    begin("credits");
    {
        TEventClass cpp_ev(TEVENT_CREDITS);
        cpp_ev.Data.Value = 500;
        void *rev = cnc_tevent_new(TEVENT_CREDITS);
        cnc_tevent_set_event_data(rev, 6, 500);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        HouseClass::As_Pointer(HOUSE_GOOD)->Money = 499;
        cnc_tevent_house_set(HOUSE_GOOD, 0, 499);
        expect_eq("ret_poor", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        HouseClass::As_Pointer(HOUSE_GOOD)->Money = 500;
        cnc_tevent_house_set(HOUSE_GOOD, 0, 500);
        expect_eq("ret_rich", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Low power via Data.House pointer.
    begin("low_power");
    {
        TEventClass cpp_ev(TEVENT_LOW_POWER);
        cpp_ev.Data.House = HOUSE_USSR;
        void *rev = cnc_tevent_new(TEVENT_LOW_POWER);
        cnc_tevent_set_event_data(rev, 5, HOUSE_USSR);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        HouseClass::As_Pointer(HOUSE_USSR)->PowerFractionValue = 1.0;
        cnc_tevent_house_set(HOUSE_USSR, 15, 1000);
        expect_eq("ret_full", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        HouseClass::As_Pointer(HOUSE_USSR)->PowerFractionValue = 0.5;
        cnc_tevent_house_set(HOUSE_USSR, 15, 500);
        expect_eq("ret_low", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Buildings destroyed (Data.House scan zero).
    begin("buildings_destroyed");
    {
        TEventClass cpp_ev(TEVENT_BUILDINGS_DESTROYED);
        cpp_ev.Data.House = HOUSE_FRANCE;
        void *rev = cnc_tevent_new(TEVENT_BUILDINGS_DESTROYED);
        cnc_tevent_set_event_data(rev, 5, HOUSE_FRANCE);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        expect_eq("ret_none_left", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        HouseClass::As_Pointer(HOUSE_FRANCE)->ActiveBScan = 8;
        cnc_tevent_house_set(HOUSE_FRANCE, 2, 8);
        expect_eq("ret_some_left", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Build structure just-built latch.
    begin("build_structure");
    {
        TEventClass cpp_ev(TEVENT_BUILD);
        cpp_ev.Data.Structure = STRUCT_WEAP;
        void *rev = cnc_tevent_new(TEVENT_BUILD);
        cnc_tevent_set_event_data(rev, 1, STRUCT_WEAP);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        expect_eq("ret_not_yet", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        HouseClass::As_Pointer(HOUSE_GOOD)->JustBuiltStructure = STRUCT_WEAP;
        cnc_tevent_house_set(HOUSE_GOOD, 9, STRUCT_WEAP);
        expect_eq("ret_built", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Player entered: owner match.
    begin("player_entered");
    {
        TEventClass cpp_ev(TEVENT_PLAYER_ENTERED);
        cpp_ev.Data.House = HOUSE_SPAIN;
        void *rev = cnc_tevent_new(TEVENT_PLAYER_ENTERED);
        cnc_tevent_set_event_data(rev, 5, HOUSE_SPAIN);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        ObjectClass cobj;
        cobj.OwnerValue = HOUSE_SPAIN;
        ObjectClass *robj = cnc_tevent_new_object();
        cnc_tevent_object_set_owner(robj, HOUSE_SPAIN);
        expect_eq("ret_match", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_PLAYER_ENTERED, HOUSE_GOOD, &cobj, false), 1);
        TDEventClass cpp_td2;
        void *rtd2 = cnc_tevent_td_new();
        expect_eq("ret_event_mismatch", call_both(cpp_ev, cpp_td2, rev, rtd2, TEVENT_ATTACKED, HOUSE_GOOD, &cobj, false), 0);
        cobj.OwnerValue = HOUSE_GREECE;
        cnc_tevent_object_set_owner(robj, HOUSE_GREECE);
        TDEventClass cpp_td3;
        void *rtd3 = cnc_tevent_td_new();
        expect_eq("ret_owner_mismatch", call_both(cpp_ev, cpp_td3, rev, rtd3, TEVENT_PLAYER_ENTERED, HOUSE_GOOD, &cobj, false), 0);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
        cnc_tevent_td_destroy(rtd2);
        cnc_tevent_td_destroy(rtd3);
    }

    // Leaves map via Teams list.
    begin("leaves_map");
    {
        int id0 = cnc_tevent_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        expect_eq("teamtype_id", id0, 0);
        TEventClass cpp_ev(TEVENT_LEAVES_MAP);
        cpp_ev.Team = tt0;
        void *rev = cnc_tevent_new(TEVENT_LEAVES_MAP);
        cnc_tevent_set_event_data(rev, 7, 0);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        TeamClass *ct = new TeamClass();
        ct->Class = tt0;
        ct->EmptyFlag = true;
        ct->IsLeaveMap = true;
        Teams.Items[Teams.Count_++] = ct;
        TeamClass *rt = cnc_tevent_new_team();
        cnc_tevent_team_set(rt, 0, 0);
        cnc_tevent_team_set(rt, 1, 1);
        cnc_tevent_team_set(rt, 2, 1);
        cnc_tevent_add_team(rt);
        expect_eq("ret_left", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Bridge count gate.
    begin("bridges_destroyed");
    {
        TEventClass cpp_ev(TEVENT_ALL_BRIDGES_DESTROYED);
        void *rev = cnc_tevent_new(TEVENT_ALL_BRIDGES_DESTROYED);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        Scen.BridgeCount = 2;
        cnc_tevent_set_bridge_count(2);
        expect_eq("ret_bridges_left", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 0);
        Scen.BridgeCount = 0;
        cnc_tevent_set_bridge_count(0);
        expect_eq("ret_none_left", call_both(cpp_ev, cpp_td, rev, rtd, TEVENT_NONE, HOUSE_GOOD, 0, false), 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Read_INI: default format.
    begin("read_ini_default");
    {
        TEventClass cpp_ev;
        void *rev = cnc_tevent_new(TEVENT_NONE);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        char buf_a[64];
        char buf_b[64];
        NewINIFormat = 2;
        cnc_tevent_set_new_ini_format(2);
        std::strcpy(buf_a, "EVT,12,1,4567");
        std::strcpy(buf_b, "EVT,12,1,4567");
        strtok(buf_a, ",");
        cnc_tevent_strtok_prime(buf_b);
        cpp_ev.Read_INI();
        cnc_tevent_read_ini(rev);
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        expect_eq("event_parsed", cpp_ev.Event, TEVENT_CREDITS);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Read_INI: format 1 with team.
    begin("read_ini_fmt1_team");
    {
        int id0 = cnc_tevent_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        (void)id0;
        TEventClass cpp_ev;
        void *rev = cnc_tevent_new(TEVENT_NONE);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        NewINIFormat = 1;
        cnc_tevent_set_new_ini_format(1);
        char buf_a[64];
        char buf_b[64];
        std::strcpy(buf_a, "EVT,23,0");
        std::strcpy(buf_b, "EVT,23,0");
        strtok(buf_a, ",");
        cnc_tevent_strtok_prime(buf_b);
        cpp_ev.Read_INI();
        cnc_tevent_read_ini(rev);
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        expect_eq("event_parsed", cpp_ev.Event, TEVENT_LEAVES_MAP);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Read_INI: format 1 with number.
    begin("read_ini_fmt1_number");
    {
        TEventClass cpp_ev;
        void *rev = cnc_tevent_new(TEVENT_NONE);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        NewINIFormat = 1;
        cnc_tevent_set_new_ini_format(1);
        char buf_a[64];
        char buf_b[64];
        std::strcpy(buf_a, "EVT,12,777");
        std::strcpy(buf_b, "EVT,12,777");
        strtok(buf_a, ",");
        cnc_tevent_strtok_prime(buf_b);
        cpp_ev.Read_INI();
        cnc_tevent_read_ini(rev);
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        expect_eq("value_parsed", (long long)cpp_ev.Data.Value, 777);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Read_INI: format 0 (name-based team token).
    begin("read_ini_fmt0");
    {
        int id0 = cnc_tevent_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        (void)id0;
        TEventClass cpp_ev;
        void *rev = cnc_tevent_new(TEVENT_NONE);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        char buf_a[64];
        char buf_b[64];
        std::strcpy(buf_a, "EVT,12,x,y,AlphaTeam,4567,z");
        std::strcpy(buf_b, "EVT,12,x,y,AlphaTeam,4567,z");
        strtok(buf_a, ",");
        cnc_tevent_strtok_prime(buf_b);
        cpp_ev.Read_INI();
        cnc_tevent_read_ini(rev);
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        expect_eq("event_parsed", cpp_ev.Event, TEVENT_CREDITS);
        expect_eq("value_parsed", (long long)cpp_ev.Data.Value, 4567);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Build_INI_Entry.
    begin("build_ini_entry");
    {
        int id0 = cnc_tevent_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        (void)id0;
        TEventClass cpp_ev(TEVENT_CREDITS);
        cpp_ev.Team = tt0;
        cpp_ev.Data.Value = 42;
        void *rev = cnc_tevent_new(TEVENT_CREDITS);
        cnc_tevent_set_event_data(rev, 6, 42);
        cnc_tevent_set_event_data(rev, 7, 0);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        char out_a[64], out_b[64];
        cpp_ev.Build_INI_Entry(out_a);
        cnc_tevent_build_ini_entry(rev, out_b);
        expect_str("ini_entry", out_a, out_b);
        expect_str("ini_entry_value", out_a, "12,0,42");
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    // Draw_It paths.
    begin("draw_it_grad_selected");
    {
        CNC_TEVENT_Scheme_Set(77);
        cnc_tevent_scheme_set(77);
        static GraphicBufferClass page;
        LogicPage = &page;
        cnc_tevent_set_logic_page(cnc_tevent_new_graphic_buffer());
        EventChoices[TEVENT_CREDITS].Draw_It(0, 10, 20, 100, 12, true, TPF_6PT_GRAD);
        cnc_tevent_draw_it(TEVENT_CREDITS, 0, 10, 20, 100, 12, 1, TPF_6PT_GRAD);
        TEventClass cpp_ev(TEVENT_CREDITS);
        void *rev = cnc_tevent_new(TEVENT_CREDITS);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        expect_eq("fill_calls", (*CNC_TEVENT_Record_Get()).FillRectCalls, 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }
    begin("draw_it_nongrad");
    {
        static GraphicBufferClass page;
        LogicPage = &page;
        cnc_tevent_set_logic_page(cnc_tevent_new_graphic_buffer());
        EventChoices[TEVENT_TIME].Draw_It(0, 5, 6, 80, 10, false, 0x1234);
        cnc_tevent_draw_it(TEVENT_TIME, 0, 5, 6, 80, 10, 0, 0x1234);
        TEventClass cpp_ev(TEVENT_TIME);
        void *rev = cnc_tevent_new(TEVENT_TIME);
        TDEventClass cpp_td;
        void *rtd = cnc_tevent_td_new();
        compare_snapshot(cpp_ev, cpp_td, rev, rtd);
        expect_eq("clip_text", std::strcmp((*CNC_TEVENT_Record_Get()).LastClipText,
                                           (*cnc_tevent_record_get()).LastClipText) == 0 ? 1 : 0, 1);
        cnc_tevent_destroy(rev);
        cnc_tevent_td_destroy(rtd);
    }

    std::printf("tevent_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
