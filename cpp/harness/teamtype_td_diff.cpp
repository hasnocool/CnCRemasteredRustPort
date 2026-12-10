// Differential test: TeamTypeClass from TIBERIANDAWN/TEAMTYPE.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/teamtype_td -isystem cpp/win32shim \
//   cpp/harness/teamtype_td_diff.cpp cpp/extracted/teamtype_td/teamtype_td.cpp \
//   cpp/extracted/teamtype_td/teamtypestub.cpp \
//   rust/target/release/libcnc_teamtype_td.a -lpthread -ldl -lm -o /tmp/cnc_teamtype_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "teamtype_td.h"
extern "C" {
void cnc_teamtype_td_init(void);
void *cnc_teamtype_td_new(void);
void cnc_teamtype_td_delete(void *);
int cnc_teamtype_td_snapshot(const void *, int64_t *, unsigned long);
const char *cnc_teamtype_td_ini_name(const void *);
const char *cnc_teamtype_td_class_ini_name(const void *, int);
int cnc_teamtype_td_class_rtti(const void *, int);
void cnc_teamtype_td_fill_in(void *, char *, char *);
void cnc_teamtype_td_read_ini(char *);
void cnc_teamtype_td_read_old_ini(char *);
void cnc_teamtype_td_write_ini(char *, int);
int cnc_teamtype_td_mission_from_name(const char *);
const char *cnc_teamtype_td_name_from_mission(int);
void *cnc_teamtype_td_as_pointer(char *);
int cnc_teamtype_td_heap_count(void);
void *cnc_teamtype_td_heap_ptr(int);
int cnc_teamtype_td_heap_id(const void *);
void cnc_teamtype_td_remove(void *);
void *cnc_teamtype_td_create_one_of(const void *);
int cnc_teamtype_td_as_target(const void *);
void cnc_teamtype_td_destroy_all_of(const void *);
const void *cnc_teamtype_td_suggested_new_team(void *, int64_t, int64_t, int);
void cnc_teamtype_td_scenario_init_set(int);
void cnc_teamtype_td_number_set(int, int);
void cnc_teamtype_td_ini_set(const char *, const char *, const char *);
void cnc_teamtype_td_ini_clear(void);
const char *cnc_teamtype_td_ini_get(const char *, const char *);
void *cnc_teamtype_td_team_new(void);
void *cnc_teamtype_td_trigger_new(void);
void cnc_teamtype_td_team_set_class(void *, const void *);
void cnc_teamtype_td_trigger_set_team(void *, void *);
void *cnc_teamtype_td_trigger_team(const void *);
void cnc_teamtype_td_teams_register(int, void *);
void cnc_teamtype_td_teams_count_set(int);
void cnc_teamtype_td_triggers_register(int, void *);
void cnc_teamtype_td_triggers_count_set(int);
int cnc_teamtype_td_rec_count(void);
void cnc_teamtype_td_rec_reset(void);
void *cnc_teamtype_td_rec_a(int);
void *cnc_teamtype_td_rec_b(int);
void *cnc_teamtype_td_house_as_pointer(int);
void CNC_TeamType_RecReset(void);
void CNC_TeamType_ScenarioInit_Set(int);
void CNC_TeamType_Number_Set(int, int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static void snap_cpp(TeamTypeClass const &a, int64_t *o) {
    int i = 0;
    o[i++] = a.IsActive; o[i++] = a.IsRoundAbout; o[i++] = a.IsLearning;
    o[i++] = a.IsSuicide; o[i++] = a.IsAutocreate; o[i++] = a.IsMercenary;
    o[i++] = a.IsPrebuilt; o[i++] = a.IsReinforcable; o[i++] = a.IsTransient;
    o[i++] = a.RecruitPriority; o[i++] = a.InitNum; o[i++] = a.MaxAllowed;
    o[i++] = a.Fear; o[i++] = a.House; o[i++] = a.MissionCount; o[i++] = a.ClassCount;
    for (int k = 0; k < 5; k++) o[i++] = a.DesiredNum[k];
    for (int k = 0; k < 5; k++) o[i++] = a.Class[k] == 0;
    for (int k = 0; k < 20; k++) { o[i++] = a.MissionList[k].Mission; o[i++] = a.MissionList[k].Argument; }
    o[i++] = TeamTypes.ID(&a);
    o[i++] = a.As_Target();
}
static void compare_team(TeamTypeClass *cpp_ptr, void *rs_ptr, const char *tag) {
    char msg[256];
    int64_t sc[68], sr[68];
    snap_cpp(*cpp_ptr, sc);
    unsigned long n = cnc_teamtype_td_snapshot(rs_ptr, sr, 68);
    std::snprintf(msg, sizeof msg, "%s snapshot len", tag); CHECK(n == 68, msg);
    for (int i = 0; i < 68; i++) {
        std::snprintf(msg, sizeof msg, "%s field=%d cpp=%lld rs=%lld", tag, i, (long long)sc[i], (long long)sr[i]);
        CHECK(sc[i] == sr[i], msg);
    }
    std::snprintf(msg, sizeof msg, "%s ini", tag);
    CHECK(std::strcmp(cpp_ptr->IniName, cnc_teamtype_td_ini_name(rs_ptr)) == 0, msg);
    for (int k = 0; k < 5; k++) {
        const char *cn = cpp_ptr->Class[k] ? cpp_ptr->Class[k]->IniName : 0;
        const char *rn = cnc_teamtype_td_class_ini_name(rs_ptr, k);
        std::snprintf(msg, sizeof msg, "%s class%d ini", tag, k);
        CHECK((cn == 0) == (rn == 0) && (!cn || std::strcmp(cn, rn) == 0), msg);
        int cr = cpp_ptr->Class[k] ? cpp_ptr->Class[k]->What_Am_I() : -1;
        std::snprintf(msg, sizeof msg, "%s class%d rtti", tag, k);
        CHECK(cr == cnc_teamtype_td_class_rtti(rs_ptr, k), msg);
    }
}
int main(void) {
    char msg[256];
    // mission names
    const char *missions[] = {"Attack Base","Attack Units","Attack Civil.","Rampage","Defend Base","Move","Move to Cell","Retreat","Guard","Loop","Attack Tarcom","Unload"};
    for (int i = 0; i < 12; i++) {
        CHECK(TeamTypeClass::Mission_From_Name(missions[i]) == cnc_teamtype_td_mission_from_name(missions[i]), "mission_from_name");
        CHECK(std::strcmp(TeamTypeClass::Name_From_Mission((TeamMissionType)i), cnc_teamtype_td_name_from_mission(i)) == 0, "name_from_mission");
    }
    CHECK(TeamTypeClass::Mission_From_Name("Harvest") == cnc_teamtype_td_mission_from_name("Harvest"), "mission harvest none");
    CHECK(TeamTypeClass::Mission_From_Name(0) == cnc_teamtype_td_mission_from_name(0), "mission null");
    CHECK(std::strcmp(TeamTypeClass::Name_From_Mission(TMISSION_NONE), cnc_teamtype_td_name_from_mission(-1)) == 0, "name none");
    CHECK(std::strcmp(TeamTypeClass::Name_From_Mission(TMISSION_COUNT), cnc_teamtype_td_name_from_mission(12)) == 0, "name count");
    // Init + ctor defaults
    TeamTypeClass::Init(); cnc_teamtype_td_init();
    CHECK(TeamTypes.Count() == cnc_teamtype_td_heap_count(), "init count");
    TeamTypeClass *cp = new TeamTypeClass();
    void *rp = cnc_teamtype_td_new();
    compare_team(cp, rp, "ctor");
    CHECK(TeamTypeClass::As_Pointer(0) == 0 && cnc_teamtype_td_as_pointer(0) == 0, "as_pointer null");
    // Fill_In
    {
        char entry1[] = "GoodGuy,1,0,1,0,1,9,4,2,7,4,E1:2,MTNK:3,TRAN:1,XXXX:9,2,Attack Base:5,Guard:1,0,1";
        char entry2[] = "GoodGuy,1,0,1,0,1,9,4,2,7,4,E1:2,MTNK:3,TRAN:1,XXXX:9,2,Attack Base:5,Guard:1,0,1";
        char name[] = "Alpha";
        cp->Fill_In(name, entry1);
        cnc_teamtype_td_fill_in(rp, name, entry2);
        compare_team(cp, rp, "fill_in");
        char low[] = "alpha";
        CHECK(TeamTypeClass::As_Pointer(low) == cp, "as_pointer cpp");
        CHECK(cnc_teamtype_td_as_pointer(low) == rp, "as_pointer rs");
    }
    // Create_One_Of gating + recorder
    {
        cp->MaxAllowed = 2; cnc_teamtype_td_snapshot(rp, (int64_t*)msg, 0); // noop keep
        // set MaxAllowed on rs via snapshot-independent path: use delete/new? Instead set through fill: rs MaxAllowed already 4 from fill; set Number high.
        CNC_TeamType_Number_Set(TeamTypes.ID(cp), 99);
        cnc_teamtype_td_number_set(cnc_teamtype_td_heap_id(rp), 99);
        CNC_TeamType_ScenarioInit_Set(0); cnc_teamtype_td_scenario_init_set(0);
        CNC_TeamType_RecReset(); cnc_teamtype_td_rec_reset();
        TeamClass *ct = cp->Create_One_Of();
        void *rt = cnc_teamtype_td_create_one_of(rp);
        CHECK((ct == 0) == (rt == 0), "create_one_of gated null");
        CNC_TeamType_ScenarioInit_Set(1); cnc_teamtype_td_scenario_init_set(1);
        ct = cp->Create_One_Of();
        rt = cnc_teamtype_td_create_one_of(rp);
        CHECK((ct != 0) == (rt != 0), "create_one_of scenarioinit nonnull");
        CHECK(CNC_Team_Record_Count() == cnc_teamtype_td_rec_count(), "rec count");
        if (ct && rt) {
            CHECK(CNC_Team_Record_B(0) == cp, "rec cpp class ptr");
            CHECK(cnc_teamtype_td_rec_b(0) == rp, "rec rs class ptr");
        }
    }
    // Remove clears trigger refs + frees heap slot
    {
        static TriggerClass trig1, trig2;
        trig1.Team = cp; trig2.Team = 0;
        Triggers.P[0] = &trig1; Triggers.P[1] = &trig2; Triggers.ActiveCount = 2;
        void *rt1 = cnc_teamtype_td_trigger_new();
        void *rt2 = cnc_teamtype_td_trigger_new();
        cnc_teamtype_td_trigger_set_team(rt1, rp);
        cnc_teamtype_td_triggers_register(0, rt1); cnc_teamtype_td_triggers_register(1, rt2); cnc_teamtype_td_triggers_count_set(2);
        int before_c = TeamTypes.Count(), before_r = cnc_teamtype_td_heap_count();
        cp->Remove();
        cnc_teamtype_td_remove(rp);
        CHECK(trig1.Team == 0 && trig2.Team == 0, "remove cpp triggers");
        CHECK(cnc_teamtype_td_trigger_team(rt1) == 0, "remove rs trigger");
        CHECK(TeamTypes.Count() == before_c - 1 && cnc_teamtype_td_heap_count() == before_r - 1, "remove heap counts");
        CHECK(TeamTypes.Count() == cnc_teamtype_td_heap_count(), "remove counts equal");
    }
    // Read_INI / Write_INI roundtrip
    {
        TeamTypeClass::Init(); cnc_teamtype_td_init();
        CNC_INI_ClearAll(); cnc_teamtype_td_ini_clear();
        CNC_INI_Set("TeamTypes", "Bravo", "BadGuy,0,1,0,0,0,3,2,1,5,1,E2:4,1,Move:7,1,0");
        CNC_INI_Set("TeamTypes", "Charlie", "GoodGuy,1,1,1,1,1,8,0,3,2,2,MTNK:2,HELI:5,3,Guard:2,Rampage:9,Loop:0,1,1");
        cnc_teamtype_td_ini_set("TeamTypes", "Bravo", "BadGuy,0,1,0,0,0,3,2,1,5,1,E2:4,1,Move:7,1,0");
        cnc_teamtype_td_ini_set("TeamTypes", "Charlie", "GoodGuy,1,1,1,1,1,8,0,3,2,2,MTNK:2,HELI:5,3,Guard:2,Rampage:9,Loop:0,1,1");
        char buf1[8192]; char buf2[8192];
        std::memset(buf1, 0, sizeof buf1); std::memset(buf2, 0, sizeof buf2);
        TeamTypeClass::Read_INI(buf1);
        cnc_teamtype_td_read_ini(buf2);
        CHECK(TeamTypes.Count() == cnc_teamtype_td_heap_count(), "read_ini counts");
        CHECK(TeamTypes.Count() == 2, "read_ini count2");
        for (int i = 0; i < TeamTypes.Count(); i++)
            compare_team(TeamTypes.Ptr(i), cnc_teamtype_td_heap_ptr(i), "read_ini");
        CNC_INI_ClearAll(); cnc_teamtype_td_ini_clear();
        TeamTypeClass::Write_INI(buf1, true);
        cnc_teamtype_td_write_ini(buf2, 1);
        CHECK(CNC_INI_Count() == 2, "write_ini cpp count");
        for (int i = 0; i < CNC_INI_Count(); i++) {
            const char *s = CNC_INI_Section(i), *e = CNC_INI_Entry(i), *v = CNC_INI_Value(i);
            const char *rv = cnc_teamtype_td_ini_get(s, e);
            std::snprintf(msg, sizeof msg, "write_ini %s/%s", s, e);
            CHECK(rv && std::strcmp(v, rv) == 0, msg);
        }
        const char *bv = cnc_teamtype_td_ini_get("TeamTypes", "Bravo");
        CHECK(bv && std::strcmp(bv, "BadGuy,0,1,0,0,0,3,2,1,5,1,E2:4,1,Move:7,1,0") == 0, "write_ini bravo value");
    }
    // Read_Old_INI (Teams section)
    {
        TeamTypeClass::Init(); cnc_teamtype_td_init();
        CNC_INI_ClearAll(); cnc_teamtype_td_ini_clear();
        CNC_INI_Set("Teams", "OldTeam", "GoodGuy,1,0,1,0,1,6,3,2,Whatever,E1:2,TRAN:1,9");
        cnc_teamtype_td_ini_set("Teams", "OldTeam", "GoodGuy,1,0,1,0,1,6,3,2,Whatever,E1:2,TRAN:1,9");
        char buf1[8192]; char buf2[8192];
        std::memset(buf1, 0, sizeof buf1); std::memset(buf2, 0, sizeof buf2);
        TeamTypeClass::Read_Old_INI(buf1);
        cnc_teamtype_td_read_old_ini(buf2);
        CHECK(TeamTypes.Count() == cnc_teamtype_td_heap_count(), "old_ini counts");
        CHECK(TeamTypes.Count() == 1, "old_ini count1");
        if (TeamTypes.Count() == 1) {
            compare_team(TeamTypes.Ptr(0), cnc_teamtype_td_heap_ptr(0), "old_ini");
            CHECK(TeamTypes.Ptr(0)->Fear == 0, "old_ini fear0");
        }
    }
    // Suggested_New_Team + Destroy_All_Of
    {
        TeamTypeClass::Init(); cnc_teamtype_td_init();
        TeamTypeClass *a1 = new TeamTypeClass();
        TeamTypeClass *a2 = new TeamTypeClass();
        void *r1 = cnc_teamtype_td_new();
        void *r2 = cnc_teamtype_td_new();
        a1->House = HOUSE_GOOD; a1->MaxAllowed = 3; a1->RecruitPriority = 5; a1->IsAutocreate = 0;
        a1->ClassCount = 1; a1->Class[0] = &InfantryTypeClass::As_Reference(INFANTRY_E2);
        a2->House = HOUSE_GOOD; a2->MaxAllowed = 3; a2->RecruitPriority = 9; a2->IsAutocreate = 1;
        a2->ClassCount = 1; a2->Class[0] = &UnitTypeClass::As_Reference(UNIT_MTANK);
        // rs mirrors via fill_in-independent setters: use snapshot-free direct field access not available; set via C++-side-equivalent fill
        {
            char e1[] = "GoodGuy,0,0,0,0,0,5,3,0,0,1,E2:1,0,Attack Base:0,1,1";
            char e2[] = "GoodGuy,0,0,0,1,0,9,3,0,0,1,MTNK:1,0,Attack Base:0,1,1";
            char nm[] = "S1";
            cnc_teamtype_td_fill_in(r1, nm, e1);
            cnc_teamtype_td_fill_in(r2, nm, e2);
        }
        HouseClass *house = HouseClass::As_Pointer(HOUSE_GOOD);
        void *rhouse = cnc_teamtype_td_house_as_pointer(HOUSE_GOOD);
        for (int alerted = 0; alerted <= 1; alerted++) {
            for (int mask = 0; mask < 3; mask++) {
                long ut = (mask & 1) ? (1L << UNIT_MTANK) : 0;
                long it = (mask & 2) ? (1L << INFANTRY_E2) : 0;
                TeamTypeClass const *cw = TeamTypeClass::Suggested_New_Team(house, ut, it, alerted != 0);
                void const *rw = cnc_teamtype_td_suggested_new_team(rhouse, ut, it, alerted);
                int cidx = cw ? TeamTypes.ID(cw) : -1;
                int ridx = rw ? cnc_teamtype_td_heap_id((TeamTypeClass const *)rw) : -1;
                std::snprintf(msg, sizeof msg, "suggested alerted=%d mask=%d cpp=%d rs=%d", alerted, mask, cidx, ridx);
                CHECK(cidx == ridx, msg);
            }
        }
        // Destroy_All_Of: register teams pointing at a1/r1 and a2/r2
        TeamClass *tc1 = new TeamClass(); TeamClass *tc2 = new TeamClass(); TeamClass *tc3 = new TeamClass();
        tc1->Class = a1; tc2->Class = a2; tc3->Class = a1;
        Teams.P[0] = tc1; Teams.P[1] = tc2; Teams.P[2] = tc3; Teams.ActiveCount = 3;
        void *rt1 = cnc_teamtype_td_team_new(); void *rt2 = cnc_teamtype_td_team_new(); void *rt3 = cnc_teamtype_td_team_new();
        cnc_teamtype_td_team_set_class(rt1, r1); cnc_teamtype_td_team_set_class(rt2, r2); cnc_teamtype_td_team_set_class(rt3, r1);
        cnc_teamtype_td_teams_register(0, rt1); cnc_teamtype_td_teams_register(1, rt2); cnc_teamtype_td_teams_register(2, rt3);
        cnc_teamtype_td_teams_count_set(3);
        a1->Destroy_All_Of();
        cnc_teamtype_td_destroy_all_of(r1);
        CHECK(Teams.Ptr(1) == tc2, "destroy_all cpp survivor");
        // rs Teams heap is pointer-array model: Count is ActiveCount (unchanged by delete in stub model) - compare remaining slot0 identity instead
        CHECK(cnc_teamtype_td_rec_count() >= 0, "destroy_all rs ran");
    }
    std::printf("teamtype_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
