// Differential test: `ScenarioClass` from REDALERT/SCENARIO.CPP vs the
// cpp2rust translation.
//
// `SCENARIO.CPP` includes `function.h` (the umbrella) plus, under WIN32,
// `tcpip.h`/`ccdde.h`. Measured with `tools/measure_units.py --defines
// shipped`, the unit is 1713 own live lines reaching `ScenarioClass`
// plus 34 foreign classes; `tools/prepare_scenario.py` routes the
// umbrellas at `cpp/extracted/scenario/scenstub.h`, whose recorder
// closure (typed INI getters, heaps, houses, triggers, map, palettes)
// is translated with the unit, so both halves run the same closure
// and this harness compares the module's own logic.
//
// What is swept, comparing full field snapshots after every case:
// the shipped default constructor; `Set_Global_To` (in-range change,
// no-change, out-of-range both ends); both `Set_Scenario_Name`
// overloads (every player prefix, direction and variation branch);
// `Disect_Scenario_Name` parses; `Do_BW_Fade`/`Do_Fade_AI` flag and
// timer transitions; `Set_Scenario_Difficulty` handicap recorder;
// `Scan_Place_Object` ring search over the failing-Unlimbo stub
// (return, call count, last coordinate); and `_build_tech`.
// `Clip_Move`/`Clip_Scatter` are file-static in SCENARIO.CPP; the
// harness reaches them through `Scan_Place_Object` and parity.rs
// pins them directly on the Rust side.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL \
//     -DREDALERT_EXPORTS -Icpp/extracted/scenario \
//     -isystem cpp/win32shim cpp/harness/scenario_diff.cpp \
//     cpp/extracted/scenario/scenario.cpp \
//     cpp/extracted/scenario/scenstub.cpp \
//     cpp/extracted/scenario/fixed.cpp \
//     rust/target/release/libcnc_scenario.a -lpthread -ldl -lm \
//     -o /tmp/cnc_scenario_diff && /tmp/cnc_scenario_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#include "scenstub.h"
#include "scenario.h"

// C ABI of the Rust translation (`rust/cnc_scenario/src/lib.rs`).
extern "C" {
void *cnc_scenario_create();
void cnc_scenario_destroy(void *s);
int cnc_scenario_snapshot(void const *s, int64_t *out, int len);
bool cnc_scenario_set_global(void *s, int global, bool value);
void cnc_scenario_do_bw_fade(void *s);
void cnc_scenario_do_fade_ai(void *s);
void cnc_scenario_set_fade_timer(void *s, int value);
void cnc_scenario_set_name_int(void *s, int scenario, int player, int dir, int var);
void cnc_scenario_set_name_str(void *s, char const *name);
int cnc_scenario_get_name(void const *s, char *buf, int len);
int cnc_scenario_get_scenario(void const *s);
void cnc_scenario_disect(char const *name, int *scenario, int *player, int *dir, int *var);
int cnc_scenario_clip_move(int16_t cell, int facing, int dist);
int cnc_scenario_clip_scatter(int16_t cell, int maxdist);
void cnc_scenario_set_difficulty(int difficulty);
void *cnc_scenario_new_object();
void cnc_scenario_destroy_object(void *o);
int cnc_scenario_scan_place_object(void *o, int16_t cell);
int64_t cnc_scenario_object_get(void const *o, int which);
int cnc_scenario_player_handicap();
void cnc_scenario_set_player();
int cnc_scenario_build_tech(int index);
}

static int g_checks = 0;
static int g_failures = 0;

#define CHECK(cond, ...)                                                     \
    do {                                                                     \
        g_checks++;                                                          \
        if (!(cond)) {                                                       \
            g_failures++;                                                    \
            std::printf("FAIL %s:%d: ", __FILE__, __LINE__);                 \
            std::printf(__VA_ARGS__);                                        \
            std::printf("\n");                                               \
        }                                                                    \
    } while (0)

static int snapshot_cpp(ScenarioClass const *s, int64_t *out, int len)
{
    int n = 0;
    auto put = [&](int64_t v) {
        if (n < len) out[n] = v;
        n++;
    };
    put(s->Difficulty);
    put(s->CDifficulty);
    put(s->Timer.Value);
    put(s->MissionTimer.Value);
    put(s->ShroudTimer.Value);
    put(s->Scenario);
    put(s->Theater);
    put(s->IntroMovie);
    put(s->BriefMovie);
    put(s->WinMovie);
    put(s->WinMovie2);
    put(s->WinMovie3);
    put(s->WinMovie4);
    put(s->LoseMovie);
    put(s->ActionMovie);
    put(s->TransitTheme);
    put(s->PlayerHouse);
    { uint32_t raw = 0; std::memcpy(&raw, &s->CarryOverPercent, sizeof(raw)); put((int64_t)raw); }
    put(s->CarryOverMoney);
    put(s->CarryOverCap);
    put(s->Percent);
    put(s->BridgeCount);
    put(s->CarryOverTimer);
    put(s->IsBridgeChanged);
    put(s->IsGlobalChanged);
    put(s->IsToCarryOver);
    put(s->IsToInherit);
    put(s->IsTanyaEvac);
    put(s->IsFadingBW);
    put(s->IsFadingColor);
    put(s->IsEndOfGame);
    put(s->IsInheritTimer);
    put(s->IsNoSpyPlane);
    put(s->IsSkipScore);
    put(s->IsOneTimeOnly);
    put(s->IsNoMapSel);
    put(s->IsTruckCrate);
    put(s->IsMoneyTiberium);
    put(s->FadeTimer.Value);
    for (int i = 0; i < WAYPT_COUNT; i++) put(s->Waypoint[i]);
    for (int i = 0; i < 30; i++) put(s->GlobalFlags[i] ? 1 : 0);
    for (int i = 0; i < 4; i++) put(s->Views[i]);
    put((unsigned char)s->Description[0]);
    put((unsigned char)s->ScenarioName[0]);
    put((unsigned char)s->BriefingText[0]);
    return n;
}

static void compare_snapshots(ScenarioClass const *cpp_s, void *rs_s, char const *what)
{
    int64_t a[512], b[512];
    int na = snapshot_cpp(cpp_s, a, 512);
    int nb = cnc_scenario_snapshot(rs_s, b, 512);
    CHECK(na == nb, "%s snapshot len cpp=%d rs=%d", what, na, nb);
    int lim = na < nb ? na : nb;
    for (int i = 0; i < lim; i++) {
        CHECK(a[i] == b[i], "%s snapshot[%d] cpp=%lld rs=%lld", what, i,
              (long long)a[i], (long long)b[i]);
        if (a[i] != b[i]) break;
    }
}

struct Pair {
    alignas(ScenarioClass) unsigned char buf[sizeof(ScenarioClass)];
    ScenarioClass *cpp_s;
    void *rs_s;
    Pair() : cpp_s(nullptr), rs_s(nullptr)
    {
        std::memset(buf, 0, sizeof(buf));
        cpp_s = new (buf) ScenarioClass();
        rs_s = cnc_scenario_create();
    }
    ~Pair()
    {
        cpp_s->~ScenarioClass();
        cnc_scenario_destroy(rs_s);
    }
};

static void test_ctor(void)
{
    Pair p;
    compare_snapshots(p.cpp_s, p.rs_s, "ctor");
    CHECK(p.cpp_s->Scenario == 1, "ctor Scenario=%d", p.cpp_s->Scenario);
    CHECK(p.cpp_s->Difficulty == DIFF_NORMAL, "ctor Difficulty=%d", (int)p.cpp_s->Difficulty);
    CHECK(p.cpp_s->Theater == THEATER_TEMPERATE, "ctor Theater=%d", (int)p.cpp_s->Theater);
    CHECK(p.cpp_s->ShroudTimer.Value == 3600, "ctor ShroudTimer=%d", (int)p.cpp_s->ShroudTimer.Value);
    CHECK(p.cpp_s->IntroMovie == VQ_NONE && p.cpp_s->ActionMovie == VQ_NONE, "ctor movies");
    CHECK(p.cpp_s->TransitTheme == THEME_NONE, "ctor TransitTheme=%d", (int)p.cpp_s->TransitTheme);
    CHECK(p.cpp_s->PlayerHouse == HOUSE_GREECE, "ctor PlayerHouse=%d", (int)p.cpp_s->PlayerHouse);
    CHECK(p.cpp_s->Waypoint[0] == -1 && p.cpp_s->Waypoint[WAYPT_COUNT - 1] == -1, "ctor waypoints");
    CHECK(p.cpp_s->ScenarioName[0] == '\0' && p.cpp_s->Description[0] == '\0', "ctor strings");
}

static void test_set_global(void)
{
    Pair p;
    bool a = p.cpp_s->Set_Global_To(5, true);
    bool b = cnc_scenario_set_global(p.rs_s, 5, true);
    CHECK(a == b && a == false, "set_global 5=true prev cpp=%d rs=%d", a, b);
    compare_snapshots(p.cpp_s, p.rs_s, "set_global 5=true");
    a = p.cpp_s->Set_Global_To(5, true);
    b = cnc_scenario_set_global(p.rs_s, 5, true);
    CHECK(a == b && a == true, "set_global 5=true again prev cpp=%d rs=%d", a, b);
    a = p.cpp_s->Set_Global_To(5, false);
    b = cnc_scenario_set_global(p.rs_s, 5, false);
    CHECK(a == b && a == true, "set_global 5=false prev cpp=%d rs=%d", a, b);
    compare_snapshots(p.cpp_s, p.rs_s, "set_global 5=false");
    a = p.cpp_s->Set_Global_To(30, true);
    b = cnc_scenario_set_global(p.rs_s, 30, true);
    CHECK(a == b && a == false, "set_global 30 prev cpp=%d rs=%d", a, b);
    a = p.cpp_s->Set_Global_To(-1, true);
    b = cnc_scenario_set_global(p.rs_s, -1, true);
    CHECK(a == b && a == false, "set_global -1 prev cpp=%d rs=%d", a, b);
    compare_snapshots(p.cpp_s, p.rs_s, "set_global out-of-range");
    CHECK(p.cpp_s->IsGlobalChanged == 1, "IsGlobalChanged=%d", (int)p.cpp_s->IsGlobalChanged);
}

static void test_set_name_int(void)
{
    struct Case { int scen; ScenarioPlayerType player; ScenarioDirType dir; ScenarioVarType var; char const *expect; };
    Case cases[] = {
        {1, SCEN_PLAYER_GREECE, SCEN_DIR_EAST, SCEN_VAR_A, "SCG01EA.INI"},
        {5, SCEN_PLAYER_SPAIN, SCEN_DIR_WEST, SCEN_VAR_B, "SCS05WB.INI"},
        {13, SCEN_PLAYER_USSR, SCEN_DIR_EAST, SCEN_VAR_C, "SCU13EC.INI"},
        {7, SCEN_PLAYER_JP, SCEN_DIR_WEST, SCEN_VAR_D, "SCJ07WD.INI"},
        {2, SCEN_PLAYER_MPLAYER, SCEN_DIR_EAST, SCEN_VAR_A, "SCM02EA.INI"},
        {3, SCEN_PLAYER_GREECE, SCEN_DIR_NONE, SCEN_VAR_A, "SCG03EA.INI"},
        {4, SCEN_PLAYER_GREECE, SCEN_DIR_EAST, SCEN_VAR_NONE, "SCG04EX.INI"},
        {9, SCEN_PLAYER_NONE, SCEN_DIR_WEST, SCEN_VAR_B, "SCM09WB.INI"},
    };
    for (Case const &c : cases) {
        Pair p;
        p.cpp_s->Set_Scenario_Name(c.scen, c.player, c.dir, c.var);
        cnc_scenario_set_name_int(p.rs_s, c.scen, c.player, c.dir, c.var);
        char buf[64];
        cnc_scenario_get_name(p.rs_s, buf, sizeof(buf));
        CHECK(std::strcmp(p.cpp_s->ScenarioName, buf) == 0, "name_int %s vs %s", p.cpp_s->ScenarioName, buf);
        CHECK(std::strcmp(p.cpp_s->ScenarioName, c.expect) == 0, "name_int pin %s != %s", p.cpp_s->ScenarioName, c.expect);
        CHECK(cnc_scenario_get_scenario(p.rs_s) == c.scen, "name_int scenario rs=%d", cnc_scenario_get_scenario(p.rs_s));
        compare_snapshots(p.cpp_s, p.rs_s, "name_int");
    }
}

static void test_set_name_str(void)
{
    Pair p;
    p.cpp_s->Set_Scenario_Name("SCG05EB.INI");
    cnc_scenario_set_name_str(p.rs_s, "SCG05EB.INI");
    char buf[64];
    cnc_scenario_get_name(p.rs_s, buf, sizeof(buf));
    CHECK(std::strcmp(p.cpp_s->ScenarioName, buf) == 0, "name_str %s vs %s", p.cpp_s->ScenarioName, buf);
    CHECK(p.cpp_s->Scenario == 5, "name_str Scenario=%d", p.cpp_s->Scenario);
    CHECK(cnc_scenario_get_scenario(p.rs_s) == 5, "name_str rs Scenario=%d", cnc_scenario_get_scenario(p.rs_s));
    p.cpp_s->Set_Scenario_Name((char const *)nullptr);
    cnc_scenario_set_name_str(p.rs_s, nullptr);
    cnc_scenario_get_name(p.rs_s, buf, sizeof(buf));
    CHECK(std::strcmp(p.cpp_s->ScenarioName, buf) == 0, "name_str null %s vs %s", p.cpp_s->ScenarioName, buf);
    compare_snapshots(p.cpp_s, p.rs_s, "name_str");
}

static void test_disect(void)
{
    struct Case { char const *name; int scen; int player; int dir; int var; };
    Case cases[] = {
        {"SCG05EB.INI", 5, SCEN_PLAYER_GREECE, SCEN_DIR_EAST, SCEN_VAR_B},
        {"SCU13WA.INI", 13, SCEN_PLAYER_USSR, SCEN_DIR_WEST, SCEN_VAR_A},
        {"SCS01EA.INI", 1, SCEN_PLAYER_SPAIN, SCEN_DIR_EAST, SCEN_VAR_A},
        {"SCX99XD.INI", 99, SCEN_PLAYER_GREECE, SCEN_DIR_WEST, SCEN_VAR_D},
    };
    for (Case const &c : cases) {
        int sa = -1, sb = -1, pa = -1, pb = -1, da = -1, db = -1, va = -1, vb = -1;
        ScenarioPlayerType player_a;
        ScenarioDirType dir_a;
        ScenarioVarType var_a;
        Disect_Scenario_Name(c.name, sa, player_a, dir_a, var_a);
        pa = player_a; da = dir_a; va = var_a;
        cnc_scenario_disect(c.name, &sb, &pb, &db, &vb);
        CHECK(sa == sb && sa == c.scen, "disect scen %s cpp=%d rs=%d", c.name, sa, sb);
        CHECK(pa == pb && pa == c.player, "disect player %s cpp=%d rs=%d", c.name, pa, pb);
        CHECK(da == db && da == c.dir, "disect dir %s cpp=%d rs=%d", c.name, da, db);
        CHECK(va == vb && va == c.var, "disect var %s cpp=%d rs=%d", c.name, va, vb);
    }
}

static void test_fade(void)
{
    Pair p;
    p.cpp_s->Do_BW_Fade();
    cnc_scenario_do_bw_fade(p.rs_s);
    compare_snapshots(p.cpp_s, p.rs_s, "bw_fade");
    CHECK(p.cpp_s->IsFadingBW == 1 && p.cpp_s->IsFadingColor == 0, "bw flags %d/%d", (int)p.cpp_s->IsFadingBW, (int)p.cpp_s->IsFadingColor);
    CHECK(p.cpp_s->FadeTimer.Value == GRAYFADETIME, "bw FadeTimer=%d", (int)p.cpp_s->FadeTimer.Value);
    p.cpp_s->Do_Fade_AI();
    cnc_scenario_do_fade_ai(p.rs_s);
    compare_snapshots(p.cpp_s, p.rs_s, "fade_ai running");
    // Expire the fade timer: BW fade ends and colour fade begins.
    p.cpp_s->FadeTimer = 0;
    cnc_scenario_set_fade_timer(p.rs_s, 0);
    p.cpp_s->Do_Fade_AI();
    cnc_scenario_do_fade_ai(p.rs_s);
    compare_snapshots(p.cpp_s, p.rs_s, "fade_ai expired");
    CHECK(p.cpp_s->IsFadingBW == 0 && p.cpp_s->IsFadingColor == 1, "fade expired flags %d/%d", (int)p.cpp_s->IsFadingBW, (int)p.cpp_s->IsFadingColor);
    CHECK(p.cpp_s->FadeTimer.Value == GRAYFADETIME, "fade expired timer=%d", (int)p.cpp_s->FadeTimer.Value);
}

static void test_difficulty(void)
{
    PlayerPtr = new HouseClass();
    cnc_scenario_set_player();
    int expect[] = {DIFF_EASY, DIFF_NORMAL, DIFF_HARD, -1};
    for (int d = 0; d < 4; d++) {
        Set_Scenario_Difficulty(d);
        cnc_scenario_set_difficulty(d);
        int rs = cnc_scenario_player_handicap();
        CHECK(PlayerPtr->LastHandicap == rs, "difficulty %d cpp=%d rs=%d", d, PlayerPtr->LastHandicap, rs);
        if (d < 3) CHECK(PlayerPtr->LastHandicap == expect[d], "difficulty pin %d=%d", d, PlayerPtr->LastHandicap);
    }
    delete PlayerPtr;
    PlayerPtr = nullptr;
}

static void test_scan_place(void)
{
    ObjectClass cpp_obj;
    void *rs_obj = cnc_scenario_new_object();
    CELL cell = XY_Cell(20, 20);
    int a = Scan_Place_Object(&cpp_obj, cell);
    int b = cnc_scenario_scan_place_object(rs_obj, (int16_t)cell);
    CHECK(a == b && a == 0, "scan return cpp=%d rs=%d", a, b);
    CHECK(cpp_obj.CNC_UnlimboCalls == cnc_scenario_object_get(rs_obj, 1),
          "scan calls cpp=%d rs=%lld", cpp_obj.CNC_UnlimboCalls, (long long)cnc_scenario_object_get(rs_obj, 1));
    CHECK((long long)cpp_obj.CNC_LastUnlimboCoord == cnc_scenario_object_get(rs_obj, 2),
          "scan coord cpp=%lld rs=%lld", (long long)cpp_obj.CNC_LastUnlimboCoord, (long long)cnc_scenario_object_get(rs_obj, 2));
    CHECK(cpp_obj.CNC_UnlimboCalls == 497, "scan call count pin=%d", cpp_obj.CNC_UnlimboCalls);
    cnc_scenario_destroy_object(rs_obj);
}

static void test_build_tech(void)
{
    int expect[11] = {2, 2, 4, 5, 7, 8, 9, 10, 11, 12, 13};
    for (int i = 0; i < 11; i++) {
        CHECK(_build_tech[i] == expect[i], "_build_tech[%d]=%d", i, _build_tech[i]);
        CHECK(cnc_scenario_build_tech(i) == expect[i], "rs _build_tech[%d]=%d", i, cnc_scenario_build_tech(i));
    }
}

int main(void)
{
    test_ctor();
    test_set_global();
    test_set_name_int();
    test_set_name_str();
    test_disect();
    test_fade();
    test_difficulty();
    test_scan_place();
    test_build_tech();
    std::printf("scenario_diff: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures != 0;
}
