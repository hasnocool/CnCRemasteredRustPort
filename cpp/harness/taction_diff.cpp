// Differential test: REDALERT/TACTION.CPP vs the cpp2rust translation
// (rust/cnc_taction), over the shared closure in
// cpp/extracted/taction/tactionstub.cpp (scripted object/house/map
// tables, translated with the unit).
//
// Measured with tools/measure_units.py --defines shipped: 446 own
// live lines. Swept: the operator() switch across timers, globals,
// win/lose, production, reveal, media, specials, team actions,
// destroy-object sweeps and trigger force/destroy; Detach;
// Read_INI/Build_INI_Entry; the name/needs sweeps; Draw_It. After
// every case the full snapshot (action/data fields, Scen/Rule/
// Session scalars, list counts, recorder counters) is compared.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS \
//     -Icpp/extracted/taction -isystem cpp/win32shim \
//     cpp/harness/taction_diff.cpp cpp/extracted/taction/taction.cpp \
//     cpp/extracted/taction/tactionstub.cpp \
//     rust/target/release/libcnc_taction.a -lpthread -ldl -lm \
//     -o /tmp/cnc_taction_diff && /tmp/cnc_taction_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#define private public
#include "taction.h"
#undef private

extern "C" {
void *cnc_taction_new(int action);
void cnc_taction_destroy(void *ptr);
int cnc_taction_call(void *ptr, int house, void *object, int id, int cell);
void cnc_taction_detach(void *ptr, long long target);
void cnc_taction_read_ini(void *ptr);
void cnc_taction_build_ini_entry(void *ptr, char *out);
int cnc_taction_action_from_name(char const *name);
char const *cnc_taction_name_from_action(int action);
int cnc_taction_action_needs(int action);
TactionStubRecord *cnc_taction_record_get(void);
void cnc_taction_record_reset(void);
void cnc_taction_scheme_set(int shadow);
void cnc_taction_reinforcements_set(int result);
void cnc_taction_istarget_set(int team_result, int trigger_result);
int cnc_taction_snapshot(void *ptr, long long *out, int len);
void cnc_taction_set_data(void *ptr, int field, long long value);
void cnc_taction_set_player_house(int house);
void cnc_taction_house_set(int house, int field, long long value);
void *cnc_taction_house_ptr(int house);
void cnc_taction_set_rule(int delay, int gap);
void cnc_taction_set_session_type(int value);
void cnc_taction_set_waypoint(int index, int value);
void cnc_taction_set_scen_timer(int value, int active);
void cnc_taction_set_new_ini_format(int value);
int cnc_taction_add_teamtype(char const *name);
int cnc_taction_add_triggertype(char const *name);
ObjectClass *cnc_taction_new_object(void);
void cnc_taction_object_set(void *obj, int field, long long value);
BuildingClass *cnc_taction_new_building(int type, int strength);
UnitClass *cnc_taction_new_unit(int strength, void *trigger);
InfantryClass *cnc_taction_new_infantry(int strength, void *trigger);
AircraftClass *cnc_taction_new_aircraft(int strength, void *trigger);
void cnc_taction_add_building(void *ptr);
void cnc_taction_add_unit(void *ptr);
void cnc_taction_add_infantry(void *ptr);
void cnc_taction_add_aircraft(void *ptr);
TriggerClass *cnc_taction_new_trigger(void);
void cnc_taction_trigger_set_class_raw(void *trig, int id);
void cnc_taction_add_trigger(void *trig);
void cnc_taction_set_logic_page(void *page);
GraphicBufferPage *cnc_taction_new_graphic_buffer(void);
int cnc_taction_event_choice_action(int index);
void cnc_taction_draw_it(int action, int index, int x, int y, int width, int height, int selected, int flags);
void cnc_taction_strtok_prime(char *buf);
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

void snapshot_cpp(TActionClass const &a, long long out[75])
{
    TactionStubRecord &r = *CNC_TACTION_Record_Get();
    for (int i = 0; i < 75; i++) out[i] = 0;
    out[0] = a.Action;
    out[1] = TeamTypes.Logical_ID(a.Team);
    out[2] = TriggerTypes.Logical_ID(a.Trigger);
    out[3] = a.Data.Theme;
    out[4] = a.Data.Sound;
    out[5] = a.Data.Speech;
    out[6] = a.Data.House;
    out[7] = a.Data.Special;
    out[8] = a.Data.Quarry;
    out[9] = a.Data.Movie;
    out[10] = a.Data.Bool ? 1 : 0;
    out[11] = (long long)a.Data.Value;
    out[12] = ScenarioInit;
    out[13] = NewINIFormat;
    out[14] = Scen.MissionTimer.Value_;
    out[15] = Scen.MissionTimer.Active_ ? 1 : 0;
    out[16] = Scen.Waypoint[0];
    out[17] = Scen.Waypoint[1];
    out[18] = Scen.Waypoint[2];
    out[19] = Rule.MessageDelay;
    out[20] = Rule.GapShroudRadius;
    out[21] = Session.Type;
    out[22] = PlayerPtr ? 0 : 1;
    out[23] = r.CreateTeamCalls;
    out[24] = r.DestroyTeamCalls;
    out[25] = r.BeginProductionCalls;
    out[26] = r.DoAllHuntCalls;
    out[27] = r.FlagWinCalls;
    out[28] = r.FlagLoseCalls;
    out[29] = r.SetGlobalCalls;
    out[30] = r.LastGlobalIndex;
    out[31] = r.LastGlobalValue;
    out[32] = r.EncroachCalls;
    out[33] = r.SightCalls;
    out[34] = r.MapCellCalls;
    out[35] = r.RedrawTabCalls;
    out[36] = r.MapFlagRedrawCalls;
    out[37] = r.DestroyBridgeCalls;
    out[38] = r.LastBridgeCell;
    out[39] = r.MapAddCalls;
    out[40] = r.ColumnRedrawCalls;
    out[41] = r.MissionStartCalls;
    out[42] = r.MissionStopCalls;
    out[43] = r.PlayMovieCalls;
    out[44] = r.LastMovie;
    out[45] = r.SoundCalls;
    out[46] = r.QueueSongCalls;
    out[47] = r.SpeakCalls;
    out[48] = r.HideMouseCalls;
    out[49] = r.ShowMouseCalls;
    out[50] = r.SeenClearCalls;
    out[51] = r.PaletteSetCalls;
    out[52] = r.AddMessageCalls;
    out[53] = r.LastMessageId;
    out[54] = r.LastMessageDelay;
    out[55] = r.SidebarGlyphxCalls;
    out[56] = r.TakeDamageCalls;
    out[57] = r.LastDamage;
    out[58] = r.AssignMissionCalls;
    out[59] = r.AnimCalls;
    out[60] = r.LastAnimType;
    out[61] = (long long)r.LastAnimCoord;
    out[62] = r.SpringCalls;
    out[63] = r.DetachAllCalls;
    out[64] = r.DoReinforcementsCalls;
    out[65] = r.SuperEnableCalls;
    out[66] = r.FillRectCalls;
    out[67] = r.ClipTextCalls;
    out[68] = r.SchemeShadow;
    out[69] = LogicPage ? 0 : 1;
    out[70] = Buildings.Count_;
    out[71] = Units.Count_;
    out[72] = Infantry.Count_;
    out[73] = Aircraft.Count_;
    out[74] = Triggers.Count_;
}

void compare_snapshot(TActionClass const &cpp, void *rust)
{
    long long a[75], b[75];
    snapshot_cpp(cpp, a);
    int n = cnc_taction_snapshot(rust, b, 75);
    expect_eq("snapshot_len", n, 75);
    for (int i = 0; i < 75; i++) {
        checks++;
        if (a[i] != b[i]) {
            failures++;
            std::printf("FAIL [%s] snapshot[%d]: cpp %lld rust %lld\n", current_case, i, a[i], b[i]);
        }
    }
}

void fresh()
{
    CNC_TACTION_Record_Reset();
    cnc_taction_record_reset();
}

void begin(const char *name)
{
    current_case = name;
    fresh();
    std::printf("case %s\n", name);
}

int call_both(TActionClass &cpp, void *rust, HousesType house, ObjectClass *object, int id, CELL cell)
{
    int c = cpp(house, object, id, cell) ? 1 : 0;
    int r = cnc_taction_call(rust, (int)house, object, id, (int)cell);
    expect_eq("call_ret", c, r);
    compare_snapshot(cpp, rust);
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
    for (int i = 0; i < TACTION_COUNT; i++) {
        char const *name = Name_From_Action((TActionType)i);
        expect_str("name_roundtrip", name, cnc_taction_name_from_action(i));
        expect_eq("from_name", (int)Action_From_Name(name), cnc_taction_action_from_name(name));
        expect_eq("needs", (int)Action_Needs((TActionType)i), cnc_taction_action_needs(i));
        expect_eq("choice_table", (int)ActionChoices[i].Action, cnc_taction_event_choice_action(i));
    }
    expect_eq("from_name_null", (int)Action_From_Name(0), cnc_taction_action_from_name(0));
    expect_eq("needs_win", (int)Action_Needs(TACTION_WIN), NEED_HOUSE);
    expect_eq("needs_team", (int)Action_Needs(TACTION_CREATE_TEAM), NEED_TEAM);
    expect_eq("needs_none", (int)Action_Needs(TACTION_NONE), NEED_NONE);

    // Timers.
    begin("timer_start_stop");
    {
        TActionClass cpp_ev; cpp_ev.Action = TACTION_START_TIMER;
        void *rev = cnc_taction_new(TACTION_START_TIMER);
        expect_eq("ret_start", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("timer_active", Scen.MissionTimer.Active_ ? 1 : 0, 1);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_STOP_TIMER;
        void *rev2 = cnc_taction_new(TACTION_STOP_TIMER);
        expect_eq("ret_stop", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("timer_inactive", Scen.MissionTimer.Active_ ? 1 : 0, 0);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
    }
    begin("timer_add_sub_set");
    {
        TActionClass cpp_ev; cpp_ev.Action = TACTION_ADD_TIMER;
        cpp_ev.Data.Value = 2;
        void *rev = cnc_taction_new(TACTION_ADD_TIMER);
        cnc_taction_set_data(rev, 9, 2);
        Scen.MissionTimer = 100;
        cnc_taction_set_scen_timer(100, 1);
        expect_eq("ret_add", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("timer_added", Scen.MissionTimer.Value_, 100 + 180);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_SUB_TIMER;
        cpp_ev2.Data.Value = 1;
        void *rev2 = cnc_taction_new(TACTION_SUB_TIMER);
        cnc_taction_set_data(rev2, 9, 1);
        expect_eq("ret_sub", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("timer_subbed", Scen.MissionTimer.Value_, 100 + 180 - 90);
        TActionClass cpp_ev3; cpp_ev3.Action = TACTION_SET_TIMER;
        cpp_ev3.Data.Value = 3;
        void *rev3 = cnc_taction_new(TACTION_SET_TIMER);
        cnc_taction_set_data(rev3, 9, 3);
        expect_eq("ret_set", call_both(cpp_ev3, rev3, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("timer_set", Scen.MissionTimer.Value_, 270);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
        cnc_taction_destroy(rev3);
    }

    // Globals set/clear.
    begin("global_set_clear");
    {
        TActionClass cpp_ev; cpp_ev.Action = TACTION_SET_GLOBAL;
        cpp_ev.Data.Value = 7;
        void *rev = cnc_taction_new(TACTION_SET_GLOBAL);
        cnc_taction_set_data(rev, 9, 7);
        expect_eq("ret_set", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("global_set_flag", Scen.GlobalFlags[7] ? 1 : 0, 1);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_CLEAR_GLOBAL;
        cpp_ev2.Data.Value = 7;
        void *rev2 = cnc_taction_new(TACTION_CLEAR_GLOBAL);
        cnc_taction_set_data(rev2, 9, 7);
        expect_eq("ret_clear", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("global_cleared", Scen.GlobalFlags[7] ? 1 : 0, 0);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
    }

    // Win/lose by house.
    begin("win_lose");
    {
        PlayerPtr = HouseClass::As_Pointer(HOUSE_GOOD);
        cnc_taction_set_player_house(HOUSE_GOOD);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_WIN;
        cpp_ev.Data.House = HOUSE_GOOD;
        void *rev = cnc_taction_new(TACTION_WIN);
        cnc_taction_set_data(rev, 4, HOUSE_GOOD);
        expect_eq("ret_win", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_WIN;
        cpp_ev2.Data.House = HOUSE_BAD;
        void *rev2 = cnc_taction_new(TACTION_WIN);
        cnc_taction_set_data(rev2, 4, HOUSE_BAD);
        expect_eq("ret_lose", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        TActionClass cpp_ev3; cpp_ev3.Action = TACTION_LOSE;
        cpp_ev3.Data.House = HOUSE_BAD;
        void *rev3 = cnc_taction_new(TACTION_LOSE);
        cnc_taction_set_data(rev3, 4, HOUSE_BAD);
        expect_eq("ret_lose2", call_both(cpp_ev3, rev3, HOUSE_GOOD, 0, -1, 0), 1);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
        cnc_taction_destroy(rev3);
    }

    // Production / fire sale / autocreate house actions.
    begin("house_actions");
    {
        TActionClass cpp_ev; cpp_ev.Action = TACTION_BEGIN_PRODUCTION;
        cpp_ev.Data.House = HOUSE_USSR;
        void *rev = cnc_taction_new(TACTION_BEGIN_PRODUCTION);
        cnc_taction_set_data(rev, 4, HOUSE_USSR);
        expect_eq("ret_prod", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_FIRE_SALE;
        cpp_ev2.Data.House = HOUSE_USSR;
        void *rev2 = cnc_taction_new(TACTION_FIRE_SALE);
        cnc_taction_set_data(rev2, 4, HOUSE_USSR);
        expect_eq("ret_sale", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("state_endgame", HouseClass::As_Pointer(HOUSE_USSR)->State, STATE_ENDGAME);
        TActionClass cpp_ev3; cpp_ev3.Action = TACTION_AUTOCREATE;
        cpp_ev3.Data.House = HOUSE_USSR;
        void *rev3 = cnc_taction_new(TACTION_AUTOCREATE);
        cnc_taction_set_data(rev3, 4, HOUSE_USSR);
        expect_eq("ret_auto", call_both(cpp_ev3, rev3, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("is_alerted", HouseClass::As_Pointer(HOUSE_USSR)->IsAlerted ? 1 : 0, 1);
        TActionClass cpp_ev4; cpp_ev4.Action = TACTION_BEGIN_PRODUCTION;
        cpp_ev4.Data.House = HOUSE_NONE;
        void *rev4 = cnc_taction_new(TACTION_BEGIN_PRODUCTION);
        cnc_taction_set_data(rev4, 4, HOUSE_NONE);
        expect_eq("ret_none_house", call_both(cpp_ev4, rev4, HOUSE_GOOD, 0, -1, 0), 1);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
        cnc_taction_destroy(rev3);
        cnc_taction_destroy(rev4);
    }

    // Base building bool.
    begin("base_building");
    {
        TActionClass cpp_ev; cpp_ev.Action = TACTION_BASE_BUILDING;
        cpp_ev.Data.Bool = true;
        void *rev = cnc_taction_new(TACTION_BASE_BUILDING);
        cnc_taction_set_data(rev, 8, 1);
        expect_eq("ret_on", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("is_base_building", HouseClass::As_Pointer(HOUSE_GOOD)->IsBaseBuilding ? 1 : 0, 1);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_BASE_BUILDING;
        cpp_ev2.Data.Bool = false;
        void *rev2 = cnc_taction_new(TACTION_BASE_BUILDING);
        cnc_taction_set_data(rev2, 8, 0);
        expect_eq("ret_off", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("not_base_building", HouseClass::As_Pointer(HOUSE_GOOD)->IsBaseBuilding ? 1 : 0, 0);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
    }

    // Reveal all/some.
    begin("reveal_all");
    {
        PlayerPtr = HouseClass::As_Pointer(HOUSE_GOOD);
        cnc_taction_set_player_house(HOUSE_GOOD);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_REVEAL_ALL;
        void *rev = cnc_taction_new(TACTION_REVEAL_ALL);
        expect_eq("ret_reveal", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("visionary", PlayerPtr->IsVisionary ? 1 : 0, 1);
        expect_eq("map_cells", (*CNC_TACTION_Record_Get()).MapCellCalls, MAP_CELL_TOTAL);
        cnc_taction_destroy(rev);
    }
    begin("reveal_some");
    {
        PlayerPtr = HouseClass::As_Pointer(HOUSE_GOOD);
        cnc_taction_set_player_house(HOUSE_GOOD);
        Rule.GapShroudRadius = 3;
        cnc_taction_set_rule(0, 3);
        Scen.Waypoint[2] = 1234;
        cnc_taction_set_waypoint(2, 1234);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_REVEAL_SOME;
        cpp_ev.Data.Value = 2;
        void *rev = cnc_taction_new(TACTION_REVEAL_SOME);
        cnc_taction_set_data(rev, 9, 2);
        expect_eq("ret_sight", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("sight_calls", (*CNC_TACTION_Record_Get()).SightCalls, 1);
        cnc_taction_destroy(rev);
    }

    // Media actions.
    begin("media");
    {
        TActionClass cpp_ev; cpp_ev.Action = TACTION_PLAY_MOVIE;
        cpp_ev.Data.Movie = 5;
        void *rev = cnc_taction_new(TACTION_PLAY_MOVIE);
        cnc_taction_set_data(rev, 7, 5);
        expect_eq("ret_movie", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_PLAY_SOUND;
        cpp_ev2.Data.Sound = 9;
        void *rev2 = cnc_taction_new(TACTION_PLAY_SOUND);
        cnc_taction_set_data(rev2, 2, 9);
        expect_eq("ret_sound", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        TActionClass cpp_ev3; cpp_ev3.Action = TACTION_PLAY_MUSIC;
        cpp_ev3.Data.Theme = 4;
        void *rev3 = cnc_taction_new(TACTION_PLAY_MUSIC);
        cnc_taction_set_data(rev3, 1, 4);
        expect_eq("ret_music", call_both(cpp_ev3, rev3, HOUSE_GOOD, 0, -1, 0), 1);
        TActionClass cpp_ev4; cpp_ev4.Action = TACTION_PLAY_SPEECH;
        cpp_ev4.Data.Speech = 6;
        void *rev4 = cnc_taction_new(TACTION_PLAY_SPEECH);
        cnc_taction_set_data(rev4, 3, 6);
        expect_eq("ret_speech", call_both(cpp_ev4, rev4, HOUSE_GOOD, 0, -1, 0), 1);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
        cnc_taction_destroy(rev3);
        cnc_taction_destroy(rev4);
    }

    // Text trigger.
    begin("text_trigger");
    {
        Rule.MessageDelay = 2;
        cnc_taction_set_rule(2, 0);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_TEXT_TRIGGER;
        cpp_ev.Data.Value = 3;
        void *rev = cnc_taction_new(TACTION_TEXT_TRIGGER);
        cnc_taction_set_data(rev, 9, 3);
        expect_eq("ret_text", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("msg_delay", (*CNC_TACTION_Record_Get()).LastMessageDelay, 2 * TICKS_PER_MINUTE);
        cnc_taction_destroy(rev);
    }

    // Preferred target.
    begin("preferred_target");
    {
        TActionClass cpp_ev; cpp_ev.Action = TACTION_PREFERRED_TARGET;
        cpp_ev.Data.Quarry = 4;
        void *rev = cnc_taction_new(TACTION_PREFERRED_TARGET);
        cnc_taction_set_data(rev, 6, 4);
        expect_eq("ret_target", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("preferred", HouseClass::As_Pointer(HOUSE_GOOD)->PreferredTarget, 4);
        cnc_taction_destroy(rev);
    }

    // Special weapons: glyphx human vs normal player path.
    begin("special_glyphx");
    {
        Session.Type = GAME_GLYPHX_MULTIPLAYER;
        cnc_taction_set_session_type(GAME_GLYPHX_MULTIPLAYER);
        HouseClass::As_Pointer(HOUSE_GOOD)->IsHuman = true;
        cnc_taction_house_set(HOUSE_GOOD, 2, 1);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_1_SPECIAL;
        cpp_ev.Data.Special = 2;
        void *rev = cnc_taction_new(TACTION_1_SPECIAL);
        cnc_taction_set_data(rev, 5, 2);
        expect_eq("ret_special", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("glyphx_calls", (*CNC_TACTION_Record_Get()).SidebarGlyphxCalls, 1);
        expect_eq("one_time", (*CNC_TACTION_Record_Get()).SuperEnableOneTime, 1);
        cnc_taction_destroy(rev);
    }
    begin("special_normal");
    {
        PlayerPtr = HouseClass::As_Pointer(HOUSE_GOOD);
        cnc_taction_set_player_house(HOUSE_GOOD);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_FULL_SPECIAL;
        cpp_ev.Data.Special = 1;
        void *rev = cnc_taction_new(TACTION_FULL_SPECIAL);
        cnc_taction_set_data(rev, 5, 1);
        expect_eq("ret_special", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("map_add_calls", (*CNC_TACTION_Record_Get()).MapAddCalls, 1);
        expect_eq("column_redraw", (*CNC_TACTION_Record_Get()).ColumnRedrawCalls, 1);
        cnc_taction_destroy(rev);
    }

    // Teams: create/destroy/reinforcements/all-hunt.
    begin("team_actions");
    {
        int id0 = cnc_taction_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        (void)id0;
        TActionClass cpp_ev; cpp_ev.Action = TACTION_CREATE_TEAM;
        cpp_ev.Team = tt0;
        void *rev = cnc_taction_new(TACTION_CREATE_TEAM);
        cnc_taction_set_data(rev, 10, 0);
        expect_eq("ret_create", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("scenario_init_balanced", ScenarioInit, 0);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_DESTROY_TEAM;
        cpp_ev2.Team = tt0;
        void *rev2 = cnc_taction_new(TACTION_DESTROY_TEAM);
        cnc_taction_set_data(rev2, 10, 0);
        expect_eq("ret_destroy_team", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        CNC_TACTION_Reinforcements_Set(1);
        cnc_taction_reinforcements_set(1);
        TActionClass cpp_ev3; cpp_ev3.Action = TACTION_REINFORCEMENTS;
        cpp_ev3.Team = tt0;
        void *rev3 = cnc_taction_new(TACTION_REINFORCEMENTS);
        cnc_taction_set_data(rev3, 10, 0);
        expect_eq("ret_reinf", call_both(cpp_ev3, rev3, HOUSE_GOOD, 0, -1, 0), 1);
        TActionClass cpp_ev4; cpp_ev4.Action = TACTION_ALL_HUNT;
        cpp_ev4.Data.House = HOUSE_USSR;
        void *rev4 = cnc_taction_new(TACTION_ALL_HUNT);
        cnc_taction_set_data(rev4, 4, HOUSE_USSR);
        expect_eq("ret_hunt", call_both(cpp_ev4, rev4, HOUSE_GOOD, 0, -1, 0), 1);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
        cnc_taction_destroy(rev3);
        cnc_taction_destroy(rev4);
    }

    // Destroy object: object + bridge + trigger sweep.
    begin("destroy_object");
    {
        int tid = cnc_taction_add_triggertype("TrigA");
        TriggerTypeClass *tt = new TriggerTypeClass();
        std::strcpy(tt->Name, "TrigA");
        TriggerTypes.Items[TriggerTypes.Count_++] = tt;
        (void)tid;
        TriggerClass *trig = new TriggerClass();
        trig->Class = tt;
        Triggers.Add(trig);
        TriggerClass *rtrig = cnc_taction_new_trigger();
        cnc_taction_trigger_set_class_raw(rtrig, 0);
        cnc_taction_add_trigger(rtrig);
        UnitClass *u1 = new UnitClass();
        u1->Strength = 10;
        u1->Trigger = trig;
        Units.Add(u1);
        UnitClass *ru1 = cnc_taction_new_unit(10, rtrig);
        cnc_taction_add_unit(ru1);
        UnitClass *u2 = new UnitClass();
        u2->Strength = 20;
        Units.Add(u2);
        UnitClass *ru2 = cnc_taction_new_unit(20, 0);
        cnc_taction_add_unit(ru2);
        ObjectClass cobj;
        cobj.Strength = 77;
        ObjectClass *robj = cnc_taction_new_object();
        cnc_taction_object_set(robj, 1, 77);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_DESTROY_OBJECT;
        void *rev = cnc_taction_new(TACTION_DESTROY_OBJECT);
        expect_eq("ret_destroy_obj", call_both(cpp_ev, rev, HOUSE_GOOD, &cobj, 0, 555), 1);
        expect_eq("unit_trigger_cleared", u1->Trigger == 0 ? 1 : 0, 1);
        expect_eq("bridge_destroyed", (*CNC_TACTION_Record_Get()).LastBridgeCell, 555);
        cnc_taction_destroy(rev);
    }

    // Force trigger.
    begin("force_trigger");
    {
        int tid = cnc_taction_add_triggertype("TrigA");
        TriggerTypeClass *tt = new TriggerTypeClass();
        std::strcpy(tt->Name, "TrigA");
        TriggerTypes.Items[TriggerTypes.Count_++] = tt;
        (void)tid;
        TActionClass cpp_ev; cpp_ev.Action = TACTION_FORCE_TRIGGER;
        cpp_ev.Trigger = tt;
        void *rev = cnc_taction_new(TACTION_FORCE_TRIGGER);
        cnc_taction_set_data(rev, 11, 0);
        expect_eq("ret_force", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("spring_calls", (*CNC_TACTION_Record_Get()).SpringCalls, 1);
        cnc_taction_destroy(rev);
    }

    // Destroy trigger sweeps matching triggers.
    begin("destroy_trigger");
    {
        int tid = cnc_taction_add_triggertype("TrigA");
        TriggerTypeClass *tt = new TriggerTypeClass();
        std::strcpy(tt->Name, "TrigA");
        TriggerTypes.Items[TriggerTypes.Count_++] = tt;
        TriggerClass *t1 = new TriggerClass();
        t1->Class = tt;
        Triggers.Add(t1);
        TriggerClass *rt1 = cnc_taction_new_trigger();
        cnc_taction_trigger_set_class_raw(rt1, 0);
        cnc_taction_add_trigger(rt1);
        (void)tid;
        TActionClass cpp_ev; cpp_ev.Action = TACTION_DESTROY_TRIGGER;
        cpp_ev.Trigger = tt;
        void *rev = cnc_taction_new(TACTION_DESTROY_TRIGGER);
        cnc_taction_set_data(rev, 11, 0);
        expect_eq("ret_destroy_trig", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("triggers_left", Triggers.Count_, 1); // shipped: delete without list removal
        cnc_taction_destroy(rev);
    }

    // Drop zone anim + creep shadow + launch nukes.
    begin("dz_creep_nukes");
    {
        Scen.Waypoint[1] = 300;
        cnc_taction_set_waypoint(1, 300);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_DZ;
        cpp_ev.Data.Value = 1;
        void *rev = cnc_taction_new(TACTION_DZ);
        cnc_taction_set_data(rev, 9, 1);
        expect_eq("ret_dz", call_both(cpp_ev, rev, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("anim_coord", (long long)(*CNC_TACTION_Record_Get()).LastAnimCoord, 300LL * 256);
        TActionClass cpp_ev2; cpp_ev2.Action = TACTION_CREEP_SHADOW;
        void *rev2 = cnc_taction_new(TACTION_CREEP_SHADOW);
        PlayerPtr = HouseClass::As_Pointer(HOUSE_GOOD);
        cnc_taction_set_player_house(HOUSE_GOOD);
        expect_eq("ret_creep", call_both(cpp_ev2, rev2, HOUSE_GOOD, 0, -1, 0), 1);
        BuildingClass *b1 = new BuildingClass();
        b1->Type = STRUCT_MSLO;
        Buildings.Add(b1);
        BuildingClass *rb1 = cnc_taction_new_building(STRUCT_MSLO, 100);
        cnc_taction_add_building(rb1);
        BuildingClass *b2 = new BuildingClass();
        b2->Type = STRUCT_WEAP;
        Buildings.Add(b2);
        BuildingClass *rb2 = cnc_taction_new_building(STRUCT_WEAP, 100);
        cnc_taction_add_building(rb2);
        TActionClass cpp_ev3; cpp_ev3.Action = TACTION_LAUNCH_NUKES;
        void *rev3 = cnc_taction_new(TACTION_LAUNCH_NUKES);
        expect_eq("ret_nukes", call_both(cpp_ev3, rev3, HOUSE_GOOD, 0, -1, 0), 1);
        expect_eq("assign_mission_calls", (*CNC_TACTION_Record_Get()).AssignMissionCalls, 1);
        cnc_taction_destroy(rev);
        cnc_taction_destroy(rev2);
        cnc_taction_destroy(rev3);
    }

    // Detach.
    begin("detach");
    {
        int id0 = cnc_taction_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        int id1 = cnc_taction_add_triggertype("TrigA");
        TriggerTypeClass *tt1 = new TriggerTypeClass();
        std::strcpy(tt1->Name, "TrigA");
        TriggerTypes.Items[TriggerTypes.Count_++] = tt1;
        (void)id0; (void)id1;
        TActionClass cpp_ev; cpp_ev.Action = TACTION_CREATE_TEAM;
        cpp_ev.Team = tt0;
        cpp_ev.Trigger = tt1;
        void *rev = cnc_taction_new(TACTION_CREATE_TEAM);
        cnc_taction_set_data(rev, 10, 0);
        cnc_taction_set_data(rev, 11, 0);
        CNC_TACTION_IsTarget_Set(1, 1);
        cnc_taction_istarget_set(1, 1);
        cpp_ev.Detach((TARGET)0);
        cnc_taction_detach(rev, 0);
        compare_snapshot(cpp_ev, rev);
        expect_eq("team_detached", cpp_ev.Team.Is_Valid() ? 1 : 0, 0);
        cnc_taction_destroy(rev);
    }

    // Read_INI formats.
    begin("read_ini_default");
    {
        TActionClass cpp_ev;
        void *rev = cnc_taction_new(TACTION_NONE);
        NewINIFormat = 2;
        cnc_taction_set_new_ini_format(2);
        char buf_a[64], buf_b[64];
        std::strcpy(buf_a, "EVT,12,0,1,4567");
        std::strcpy(buf_b, "EVT,12,0,1,4567");
        strtok(buf_a, ",");
        cnc_taction_strtok_prime(buf_b);
        cpp_ev.Read_INI();
        cnc_taction_read_ini(rev);
        compare_snapshot(cpp_ev, rev);
        expect_eq("action_parsed", cpp_ev.Action, TACTION_DESTROY_TRIGGER);
        cnc_taction_destroy(rev);
    }
    begin("read_ini_fmt0");
    {
        int id0 = cnc_taction_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        (void)id0;
        TActionClass cpp_ev;
        void *rev = cnc_taction_new(TACTION_NONE);
        char buf_a[64], buf_b[64];
        std::strcpy(buf_a, "EVT,4,AlphaTeam,9,4567");
        std::strcpy(buf_b, "EVT,4,AlphaTeam,9,4567");
        strtok(buf_a, ",");
        cnc_taction_strtok_prime(buf_b);
        cpp_ev.Read_INI();
        cnc_taction_read_ini(rev);
        compare_snapshot(cpp_ev, rev);
        expect_eq("action_parsed", cpp_ev.Action, TACTION_CREATE_TEAM);
        expect_eq("value_parsed", (long long)cpp_ev.Data.Value, 4567);
        cnc_taction_destroy(rev);
    }

    // Build_INI_Entry.
    begin("build_ini_entry");
    {
        int id0 = cnc_taction_add_teamtype("AlphaTeam");
        TeamTypeClass *tt0 = new TeamTypeClass();
        std::strcpy(tt0->Name, "AlphaTeam");
        TeamTypes.Items[TeamTypes.Count_++] = tt0;
        int id1 = cnc_taction_add_triggertype("TrigA");
        TriggerTypeClass *tt1 = new TriggerTypeClass();
        std::strcpy(tt1->Name, "TrigA");
        TriggerTypes.Items[TriggerTypes.Count_++] = tt1;
        (void)id0; (void)id1;
        TActionClass cpp_ev; cpp_ev.Action = TACTION_CREATE_TEAM;
        cpp_ev.Team = tt0;
        cpp_ev.Trigger = tt1;
        cpp_ev.Data.Value = 42;
        void *rev = cnc_taction_new(TACTION_CREATE_TEAM);
        cnc_taction_set_data(rev, 10, 0);
        cnc_taction_set_data(rev, 11, 0);
        cnc_taction_set_data(rev, 9, 42);
        char out_a[64], out_b[64];
        cpp_ev.Build_INI_Entry(out_a);
        cnc_taction_build_ini_entry(rev, out_b);
        expect_str("ini_entry", out_a, out_b);
        expect_str("ini_entry_value", out_a, "4,0,0,42");
        compare_snapshot(cpp_ev, rev);
        cnc_taction_destroy(rev);
    }

    // Draw_It paths.
    begin("draw_it_grad");
    {
        CNC_TACTION_Scheme_Set(55);
        cnc_taction_scheme_set(55);
        static GraphicBufferPage page;
        LogicPage = &page;
        cnc_taction_set_logic_page(cnc_taction_new_graphic_buffer());
        ActionChoices[TACTION_WIN].Draw_It(0, 10, 20, 100, 12, true, TPF_6PT_GRAD);
        cnc_taction_draw_it(TACTION_WIN, 0, 10, 20, 100, 12, 1, TPF_6PT_GRAD);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_WIN;
        void *rev = cnc_taction_new(TACTION_WIN);
        compare_snapshot(cpp_ev, rev);
        expect_eq("fill_calls", (*CNC_TACTION_Record_Get()).FillRectCalls, 1);
        cnc_taction_destroy(rev);
    }
    begin("draw_it_nongrad");
    {
        static GraphicBufferPage page;
        LogicPage = &page;
        cnc_taction_set_logic_page(cnc_taction_new_graphic_buffer());
        ActionChoices[TACTION_LOSE].Draw_It(0, 5, 6, 80, 10, false, 0x1234);
        cnc_taction_draw_it(TACTION_LOSE, 0, 5, 6, 80, 10, 0, 0x1234);
        TActionClass cpp_ev; cpp_ev.Action = TACTION_LOSE;
        void *rev = cnc_taction_new(TACTION_LOSE);
        compare_snapshot(cpp_ev, rev);
        expect_eq("clip_text", std::strcmp((*CNC_TACTION_Record_Get()).LastClipText,
                                           (*cnc_taction_record_get()).LastClipText) == 0 ? 1 : 0, 1);
        cnc_taction_destroy(rev);
    }

    std::printf("taction_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
