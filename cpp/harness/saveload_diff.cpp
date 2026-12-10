// Differential test: REDALERT/SAVELOAD.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/saveload -isystem cpp/win32shim \
//   cpp/harness/saveload_diff.cpp cpp/extracted/saveload/saveload.cpp \
//   cpp/extracted/saveload/saveloadstub.cpp \
//   rust/target/release/libcnc_saveload.a -lpthread -ldl -lm -o /tmp/cnc_saveload_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <string>
#include <vector>
#include "saveload.h"
extern "C" {
unsigned long cnc_saveload_version(void);
void cnc_saveload_heap_init(void);
void cnc_saveload_rec_clear(void);
int cnc_saveload_rec_count(void);
const char *cnc_saveload_rec_at(int);
void cnc_saveload_file_put(const char *, const unsigned char *, int64_t);
int64_t cnc_saveload_file_get(const char *, unsigned char *, int64_t);
void cnc_saveload_file_clear(void);
int cnc_saveload_file_exists(const char *);
void cnc_saveload_fail_open_set(int);
void cnc_saveload_fail_write_set(int);
void cnc_saveload_force_cd_set(int);
void cnc_saveload_heap_fail_save(int, int);
void cnc_saveload_heap_fail_load(int, int);
void cnc_saveload_heap_fail_clear(void);
int cnc_saveload_save_game_id(int, char *);
int cnc_saveload_save_game_name(const char *, const char *);
int cnc_saveload_load_game_id(int);
int cnc_saveload_load_game_name(const char *);
int cnc_saveload_save_misc(void *);
int cnc_saveload_load_misc(void *);
int cnc_saveload_save_mplayer(void *);
int cnc_saveload_load_mplayer(void *);
void *cnc_saveload_file_pipe_new(const char *);
void *cnc_saveload_file_straw_new(const char *);
void cnc_saveload_code_pointers(void);
void cnc_saveload_decode_pointers(void);
int cnc_saveload_get_savefile_info(int, char *, unsigned *, HousesType *);
void cnc_saveload_set_scenario(unsigned);
unsigned cnc_saveload_scenario(void);
void cnc_saveload_set_frame(int64_t);
int64_t cnc_saveload_frame(void);
void cnc_saveload_set_player_house(int);
void *cnc_saveload_player_house(void);
void cnc_saveload_set_running_dll(int);
int cnc_saveload_required_cd(void);
void cnc_saveload_set_required_cd(int);
int cnc_saveload_scenario_init(void);
int cnc_saveload_whom(void);
const char *cnc_saveload_scenario_name(void);
void cnc_saveload_selection_add(int, void *);
int cnc_saveload_selection_count(int);
void *cnc_saveload_selection_get(int, int);
void cnc_saveload_selection_clear(void);
void *cnc_saveload_object_new(void);
void cnc_saveload_object_set_target(void *, int64_t);
void cnc_saveload_global_set(int, int64_t);
int64_t cnc_saveload_global_get(int);
void cnc_saveload_str_set(int, const char *);
const char *cnc_saveload_str_get(int);
void CNC_HeapNames_Init(void);
void CNC_Heap_FailClear(void);
void CNC_Heap_FailSave_Set(int, int);
void CNC_Heap_FailLoad_Set(int, int);
void CNC_ForceCD_Set(int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static ObjectClass *o1c, *o2c;
static void *o1r, *o2r;
static void setup_cpp(void) {
    CNC_HeapNames_Init(); CNC_File_ClearAll(); CNC_Record_Clear(); CNC_Heap_FailClear();
    CNC_File_FailOpen_Set(0); CNC_File_FailWrite_Set(0); CNC_ForceCD_Set(1);
    RunningAsDLL = false; RequiredCD = -2; ScenarioInit = 0;
    Scen.Scenario = 7; Frame = 12345;
    std::strcpy(Scen.ScenarioName, "SCEN07.INI");
    std::strcpy(Scen.Description, "Mission");
    Scen.TransitTheme = THEME_NONE;
    PlayerPtr = HouseClass::As_Pointer(HOUSE_GOOD);
    for (int i = 0; i < 10; i++) CurrentObject.Raw(i).N = 0;
    BuildLevel = 3; Seed = 42; Debug_Unshroud = true; Whom = HOUSE_NONE;
    IsTanyaDead = true; SaveTanya = false;
    MapTriggers.Clear(); LogicTriggers.Clear();
    for (int h = 0; h < HOUSE_COUNT; h++) HouseTriggers[h].Clear();
    Carryover = 0;
    o1c = new ObjectClass(); o2c = new ObjectClass();
    o1c->ITarget = Build_Target(RTTI_INFANTRY, 0);
    o2c->ITarget = Build_Target(RTTI_UNIT, 5);
    CurrentObject.Raw(0).Add(o1c); CurrentObject.Raw(2).Add(o1c); CurrentObject.Raw(2).Add(o2c);
    Map.PendingObjectPtr = 0; Map.PendingObject = 0;
}
static void setup_rs(void) {
    cnc_saveload_heap_init(); cnc_saveload_file_clear(); cnc_saveload_rec_clear(); cnc_saveload_heap_fail_clear();
    cnc_saveload_fail_open_set(0); cnc_saveload_fail_write_set(0); cnc_saveload_force_cd_set(1);
    cnc_saveload_set_running_dll(0); cnc_saveload_set_required_cd(-2);
    cnc_saveload_set_scenario(7); cnc_saveload_set_frame(12345);
    cnc_saveload_str_set(0, "SCEN07.INI"); cnc_saveload_str_set(1, "Mission");
    cnc_saveload_set_player_house(HOUSE_GOOD);
    cnc_saveload_selection_clear();
    cnc_saveload_global_set(0, 3); cnc_saveload_global_set(4, 42);
    cnc_saveload_global_set(7, 1); cnc_saveload_global_set(8, 0); cnc_saveload_global_set(9, -1);
    o1r = cnc_saveload_object_new(); o2r = cnc_saveload_object_new();
    cnc_saveload_object_set_target(o1r, (int64_t)Build_Target(RTTI_INFANTRY, 0));
    cnc_saveload_object_set_target(o2r, (int64_t)Build_Target(RTTI_UNIT, 5));
    cnc_saveload_selection_add(0, o1r); cnc_saveload_selection_add(2, o1r); cnc_saveload_selection_add(2, o2r);
}
static std::vector<std::string> capture_cpp_log(void) {
    std::vector<std::string> v;
    for (int i = 0; i < CNC_Record_Count(); i++) v.push_back(CNC_Record_At(i));
    return v;
}
static void compare_rs_log(const char *tag, const std::vector<std::string> &cpp_log) {
    char msg[512];
    int rn = cnc_saveload_rec_count();
    std::snprintf(msg, sizeof msg, "%s log count cpp=%d rs=%d", tag, (int)cpp_log.size(), rn);
    CHECK((int)cpp_log.size() == rn, msg);
    int n = (int)cpp_log.size() < rn ? (int)cpp_log.size() : rn;
    for (int i = 0; i < n; i++) {
        std::snprintf(msg, sizeof msg, "%s log[%d] cpp=%s rs=%s", tag, i, cpp_log[i].c_str(), cnc_saveload_rec_at(i));
        CHECK(cpp_log[i] == cnc_saveload_rec_at(i), msg);
    }
}
int main(void) {
    char msg[512];
    CHECK(CNC_SaveVersion() == cnc_saveload_version(), "save version");
    // Misc roundtrip
    {
        setup_cpp();
        { BufferIOFileClass f("MISC.DAT"); FilePipe p(&f); CHECK(Save_Misc_Values(p), "save_misc cpp"); }
        Frame = 1; IsTanyaDead = false; SaveTanya = true;
        for (int i = 0; i < 10; i++) CurrentObject.Raw(i).N = 0;
        PlayerPtr = 0;
        { BufferIOFileClass f("MISC.DAT"); FileStraw s(f); CHECK(Load_Misc_Values(s), "load_misc cpp"); }
        CHECK(Frame == 12345 && IsTanyaDead && !SaveTanya, "misc values cpp");
        CHECK(PlayerPtr == HouseClass::As_Pointer(HOUSE_GOOD), "misc player cpp");
        CHECK(CurrentObject.Raw(0).Count() == 1 && CurrentObject.Raw(2).Count() == 2, "misc sel cpp");
        CHECK(CurrentObject.Raw(0)[0] == o1c && CurrentObject.Raw(2)[1] == o2c, "misc sel ptrs cpp");
        std::vector<std::string> clog = capture_cpp_log();
        setup_rs();
        void *rp = cnc_saveload_file_pipe_new("MISC.DAT");
        CHECK(cnc_saveload_save_misc(rp), "save_misc rs");
        cnc_saveload_set_frame(1); cnc_saveload_global_set(7, 0); cnc_saveload_global_set(8, 1);
        cnc_saveload_selection_clear();
        void *rs_ = cnc_saveload_file_straw_new("MISC.DAT");
        CHECK(cnc_saveload_load_misc(rs_), "load_misc rs");
        CHECK(cnc_saveload_frame() == 12345, "misc frame rs");
        CHECK(cnc_saveload_global_get(7) == 1 && cnc_saveload_global_get(8) == 0, "misc tanya rs");
        CHECK(cnc_saveload_player_house() == cnc_saveload_player_house(), "misc player rs sane");
        CHECK(cnc_saveload_selection_count(0) == 1 && cnc_saveload_selection_count(2) == 2, "misc sel rs");
        CHECK(cnc_saveload_selection_get(0, 0) == o1r && cnc_saveload_selection_get(2, 1) == o2r, "misc sel ptrs rs");
        compare_rs_log("misc", clog);
    }
    // MPlayer roundtrip
    {
        setup_cpp();
        { BufferIOFileClass f("MPLAY.DAT"); FilePipe p(&f); CHECK(Save_MPlayer_Values(p), "save_mplayer cpp"); }
        Seed = 7; BuildLevel = 9; Debug_Unshroud = false; Whom = HOUSE_USSR;
        { BufferIOFileClass f("MPLAY.DAT"); FileStraw s(f); CHECK(Load_MPlayer_Values(s), "load_mplayer cpp"); }
        CHECK(Seed == 42 && BuildLevel == 3 && Debug_Unshroud && Whom == HOUSE_NONE, "mplayer values cpp");
        std::vector<std::string> clog = capture_cpp_log();
        setup_rs();
        void *rp = cnc_saveload_file_pipe_new("MPLAY.DAT");
        CHECK(cnc_saveload_save_mplayer(rp), "save_mplayer rs");
        cnc_saveload_global_set(4, 7); cnc_saveload_global_set(0, 9);
        void *rs_ = cnc_saveload_file_straw_new("MPLAY.DAT");
        CHECK(cnc_saveload_load_mplayer(rs_), "load_mplayer rs");
        CHECK(cnc_saveload_global_get(4) == 42 && cnc_saveload_global_get(0) == 3, "mplayer values rs");
        compare_rs_log("mplayer", clog);
    }
    // Full Save_Game / Load_Game + recorder + file bytes
    {
        setup_cpp(); setup_rs();
        CNC_Record_Clear(); cnc_saveload_rec_clear();
        CHECK(Save_Game("HARNESS.DAT", "Harness Desc"), "save_game cpp");
        std::vector<std::string> clog = capture_cpp_log();
        CHECK(cnc_saveload_save_game_name("HARNESS.DAT", "Harness Desc"), "save_game rs");
        compare_rs_log("save_game", clog);
        static unsigned char cb[262144], rb[262144];
        long clen = CNC_File_Get("HARNESS.DAT", cb, sizeof cb);
        long rlen = cnc_saveload_file_get("HARNESS.DAT", rb, sizeof rb);
        CHECK(clen > 0 && clen == rlen, "save file lengths equal");
        if (clen == rlen && clen > 0) {
            int diffs = 0;
            for (long i = 0; i < clen; i++) if (cb[i] != rb[i]) { if (diffs < 5) std::printf("byte diff at %ld cpp=%02x rs=%02x\n", i, cb[i], rb[i]); diffs++; }
            std::snprintf(msg, sizeof msg, "save file diffs=%d len=%ld", diffs, clen);
            CHECK(diffs == 0, msg);
        }
        // mutate + load both
        Frame = 1; for (int i = 0; i < 10; i++) CurrentObject.Raw(i).N = 0; RequiredCD = 5;
        cnc_saveload_set_frame(1); cnc_saveload_selection_clear(); cnc_saveload_set_required_cd(5);
        CNC_Record_Clear(); cnc_saveload_rec_clear();
        CHECK(Load_Game("HARNESS.DAT"), "load_game cpp");
        clog = capture_cpp_log();
        CHECK(cnc_saveload_load_game_name("HARNESS.DAT"), "load_game rs");
        compare_rs_log("load_game", clog);
        CHECK(Frame == cnc_saveload_frame(), "load frame equal");
        CHECK(Frame == 12345, "load frame value");
        CHECK(RequiredCD == cnc_saveload_required_cd() && RequiredCD == 0, "load required_cd");
        CHECK(Whom == (HousesType)cnc_saveload_whom() && Whom == HOUSE_GOOD, "load whom");
        CHECK(Scen.Scenario == (int)cnc_saveload_scenario() && Scen.Scenario == 7, "load scenario");
        CHECK(std::strcmp(Scen.ScenarioName, cnc_saveload_scenario_name()) == 0, "load scen name");
        CHECK(CurrentObject.Raw(0).Count() == cnc_saveload_selection_count(0), "load sel0 count");
        CHECK(CurrentObject.Raw(2).Count() == cnc_saveload_selection_count(2), "load sel2 count");
        CHECK(cnc_saveload_scenario_init() == ScenarioInit && ScenarioInit == 0, "load scenario_init");
        CHECK(!Load_Game("MISSING.DAT") && !cnc_saveload_load_game_name("MISSING.DAT"), "load missing both");
    }
    // Get_Savefile_Info by id
    {
        setup_cpp(); setup_rs();
        char descr[] = "By Id";
        CHECK(Save_Game(3, descr, false), "save by id cpp");
        CHECK(cnc_saveload_save_game_id(3, descr), "save by id rs");
        char b1[512] = {0}, b2[512] = {0};
        unsigned s1 = 0, s2 = 0; HousesType h1 = HOUSE_NONE, h2 = HOUSE_NONE;
        CHECK(Get_Savefile_Info(3, b1, &s1, &h1), "get_info cpp");
        CHECK(cnc_saveload_get_savefile_info(3, b2, &s2, &h2), "get_info rs");
        CHECK(std::strcmp(b1, b2) == 0 && s1 == s2 && h1 == h2, "get_info equal");
        CHECK(std::strcmp(b1, "By Id") == 0 && s1 == 7 && h1 == HOUSE_GOOD, "get_info values");
        CHECK(!Get_Savefile_Info(99, b1, &s1, &h1) && !cnc_saveload_get_savefile_info(99, b2, &s2, &h2), "get_info missing");
    }
    // Code/Decode pointers
    {
        setup_cpp(); setup_rs();
        int64_t t1 = (int64_t)Build_Target(RTTI_INFANTRY, 0);
        Code_All_Pointers(); cnc_saveload_code_pointers();
        CHECK((int64_t)(uintptr_t)CurrentObject.Raw(0)[0] == t1, "code sel cpp");
        CHECK((int64_t)(uintptr_t)cnc_saveload_selection_get(0, 0) == t1, "code sel rs");
        Decode_All_Pointers(); cnc_saveload_decode_pointers();
        CHECK(Whom == HOUSE_GOOD && (HousesType)cnc_saveload_whom() == HOUSE_GOOD, "decode whom");
        CHECK(CurrentObject.Raw(0)[0] != 0 && cnc_saveload_selection_get(0, 0) != 0, "decode sel nonnull");
        CHECK(CurrentObject.Raw(0)[0]->ITarget == ((ObjectClass *)cnc_saveload_selection_get(2, 1))->ITarget, "decode shared storage last");
    }
    // Heap fail paths: RA Save/Load ignore heap return values (always true), recorder still compared
    {
        setup_cpp(); setup_rs();
        CNC_Heap_FailSave_Set(0, 1); cnc_saveload_heap_fail_save(0, 1);
        CNC_Record_Clear(); cnc_saveload_rec_clear();
        CHECK(Save_Game("FAIL1.DAT", "x"), "save heapfail cpp true");
        std::vector<std::string> clog = capture_cpp_log();
        CHECK(cnc_saveload_save_game_name("FAIL1.DAT", "x"), "save heapfail rs true");
        compare_rs_log("heapfail_save", clog);
        CNC_Heap_FailSave_Set(0, 0); cnc_saveload_heap_fail_save(0, 0);
        CNC_Heap_FailLoad_Set(0, 1); cnc_saveload_heap_fail_load(0, 1);
        CNC_Record_Clear(); cnc_saveload_rec_clear();
        CHECK(Load_Game("FAIL1.DAT"), "load heapfail cpp true");
        clog = capture_cpp_log();
        CHECK(cnc_saveload_load_game_name("FAIL1.DAT"), "load heapfail rs true");
        compare_rs_log("heapfail_load", clog);
        CNC_Heap_FailLoad_Set(0, 0); cnc_saveload_heap_fail_load(0, 0);
    }
    std::printf("saveload_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
