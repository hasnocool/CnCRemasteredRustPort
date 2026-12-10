// Differential test: the TD scenario loader/saver from TIBERIANDAWN/INI.CPP
// vs the cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/ini_td/`; the Rust side is `rust/cnc_ini_td`. Both are
// driven with the same seeded RNG, file registry, heaps, house fields and
// recorder answers, and every observable -- scenario name strings, movie
// names, CRC, player/house fields, created-object logs, file contents and
// every recorder counter -- is compared field by field.
//
// What is worth pinning, read off the shipped TD unit:
//
//   * Set_Scenario_Name spells SC<player>%02d<dir><var>, probing the file
//     registry for the first free variation when var is NONE;
//   * Read_Scenario_Ini walks the Read_INI family in shipped order
//     (TeamType, House, Trigger, Map, binary-or-template, Terrain, Unit,
//     Aircraft, Infantry, Building, Base, Overlay, Smudge), applies the
//     carry-over money through the fixed conversions, builds the briefing
//     text, and leaves ScenarioInit balanced on success only;
//   * Write_Scenario_Ini rewrites the Basic keys and both file bodies;
//   * Assign_Houses deals houses/colors by the seeded RNG and allies the
//     computer houses; Create_Units builds the BuildLevel tables and
//     places MCVs/units/infantry through Scan_Place_Object;
//   * the scb07ea/scb09ea/scb10eb/scb13eb/scb13ec fixups fire on the
//     scenario name.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/ini_td -isystem cpp/win32shim \
//     cpp/harness/ini_td_diff.cpp \
//     cpp/extracted/ini_td/ini.cpp \
//     cpp/extracted/ini_td/inistub.cpp \
//     rust/target/release/libcnc_ini_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_ini_td_diff
#include <cstdio>
#include <cstring>
#include <new>

#include "ini.h"

extern "C" {
void cnc_ini_td_reset_world(void);
void cnc_ini_td_set_random_state(unsigned int v);
unsigned int cnc_ini_td_random_state(void);
int cnc_ini_td_random_calls(void);
void cnc_ini_td_set_unlimbo_result(int v);
void cnc_ini_td_set_force_cd_result(int v);
void cnc_ini_td_set_map_read_binary_result(int v);
void cnc_ini_td_set_map_read_binary_file_result(int v);
void cnc_ini_td_set_in_radar_result(int v);
void cnc_ini_td_set_theme_from_name(int v);
void cnc_ini_td_set_house_from_name_result(int v);
void cnc_ini_td_set_theme_base_name(const char *v);
int cnc_ini_td_clear_scenario_calls(void);
int cnc_ini_td_fixup_scenario_calls(void);
int cnc_ini_td_force_cd_calls(void);
int cnc_ini_td_force_cd_last_arg(void);
int cnc_ini_td_prog_end_calls(void);
int cnc_ini_td_prog_end_last(char *buf, int cap);
int cnc_ini_td_debug_print_calls(void);
int cnc_ini_td_debug_print_last(char *buf, int cap);
int cnc_ini_td_glyphx_assign_calls(void);
int cnc_ini_td_call_back_calls(void);
int cnc_ini_td_theme_from_name_calls(void);
int cnc_ini_td_theme_from_name_last(char *buf, int cap);
int cnc_ini_td_house_from_name_calls(void);
int cnc_ini_td_house_from_name_last(char *buf, int cap);
unsigned int cnc_ini_td_read_ini_mask(void);
int cnc_ini_td_read_ini_total(void);
unsigned int cnc_ini_td_write_ini_mask(void);
int cnc_ini_td_write_ini_total(void);
int cnc_ini_td_map_read_binary_calls(void);
int cnc_ini_td_map_read_binary_file_calls(void);
int cnc_ini_td_map_write_binary_calls(void);
int cnc_ini_td_map_overpass_calls(void);
int cnc_ini_td_map_place_crate_calls(void);
int cnc_ini_td_objects_created(void);
int cnc_ini_td_created_unit_count(void);
int cnc_ini_td_created_unit_type(int i);
int cnc_ini_td_created_unit_house(int i);
int cnc_ini_td_created_infantry_count(void);
int cnc_ini_td_created_infantry_type(int i);
int cnc_ini_td_created_infantry_house(int i);
int cnc_ini_td_scenario_init(void);
void cnc_ini_td_set_scenario_init(int v);
unsigned int cnc_ini_td_scenario(void);
void cnc_ini_td_set_scenario(unsigned int v);
unsigned long long cnc_ini_td_scenario_crc(void);
void cnc_ini_td_set_scenario_crc(unsigned long long v);
int cnc_ini_td_required_cd(void);
void cnc_ini_td_set_required_cd(int v);
int cnc_ini_td_game_to_play(void);
void cnc_ini_td_set_game_to_play(int v);
int cnc_ini_td_scen_player(void);
void cnc_ini_td_set_scen_player(int v);
unsigned int cnc_ini_td_build_level(void);
void cnc_ini_td_set_build_level(unsigned int v);
int cnc_ini_td_get_scenario_name(char *buf, int cap);
void cnc_ini_td_set_scenario_name_global(const char *v);
int cnc_ini_td_get_briefing_text(char *buf, int cap);
int cnc_ini_td_get_movie(int which, char *buf, int cap);
void cnc_ini_td_set_movie(int which, const char *v);
int cnc_ini_td_whom(void);
void cnc_ini_td_set_whom(int v);
int cnc_ini_td_carry_over_money(void);
void cnc_ini_td_set_carry_over_money(int v);
int cnc_ini_td_carry_over_cap(void);
void cnc_ini_td_set_carry_over_cap(int v);
int cnc_ini_td_carry_over_percent(void);
void cnc_ini_td_set_carry_over_percent(int v);
int cnc_ini_td_transit_theme(void);
void cnc_ini_td_set_transit_theme(int v);
void cnc_ini_td_set_are_thingies_enabled(int v);
void cnc_ini_td_set_running_as_dll(int v);
void cnc_ini_td_set_debug_map(int v);
int cnc_ini_td_mplayer_count(void);
void cnc_ini_td_set_mplayer_count(int v);
int cnc_ini_td_mplayer_max(void);
void cnc_ini_td_set_mplayer_max(int v);
void cnc_ini_td_set_mplayer_local_id(int v);
void cnc_ini_td_set_mplayer_bases(int v);
void cnc_ini_td_set_mplayer_credits(int v);
void cnc_ini_td_set_mplayer_goodies(int v);
void cnc_ini_td_set_mplayer_ghosts(int v);
void cnc_ini_td_set_mplayer_unit_count(int v);
int cnc_ini_td_mplayer_blitz(void);
void cnc_ini_td_set_mplayer_id(int i, int v);
void cnc_ini_td_set_mplayer_house(int i, int v);
int cnc_ini_td_mplayer_house(int i);
void cnc_ini_td_set_mplayer_name(int i, const char *v);
int cnc_ini_td_get_mplayer_name(int i, char *buf, int cap);
void cnc_ini_td_set_special(unsigned int mask);
unsigned int cnc_ini_td_special_mask(void);
void cnc_ini_td_set_waypoint(int i, int v);
int cnc_ini_td_waypoint(int i);
long long cnc_ini_td_house_get(int index, int field);
void cnc_ini_td_house_set(int index, int field, long long value);
void cnc_ini_td_house_set_name(int index, const char *v);
int cnc_ini_td_house_name(int index, char *buf, int cap);
void cnc_ini_td_set_player_house(int index);
int cnc_ini_td_player_house_index(void);
int cnc_ini_td_house_type_prefix(int index);
void cnc_ini_td_set_house_type_prefix(int index, int v);
int cnc_ini_td_house_type_ini_name(int index, char *buf, int cap);
void cnc_ini_td_set_house_type_ini_name(int index, const char *v);
void cnc_ini_td_set_house_class(int index, int type_index);
void cnc_ini_td_set_map_dims(int x, int y, int w, int h);
void cnc_ini_td_set_map_cell_techno(int cell, void *ptr);
int cnc_ini_td_map_cell_land_override(int cell);
int cnc_ini_td_map_cell_override_calls(int cell);
void cnc_ini_td_set_cell_trigger(int index, void *ptr);
void *cnc_ini_td_cell_trigger(int index);
void cnc_ini_td_set_heap_count(int which, int v);
void cnc_ini_td_set_heap_length(int which, int v);
int cnc_ini_td_heap_count(int which);
int cnc_ini_td_heap_length(int which);
void cnc_ini_td_set_heap_ptr(int which, int index, void *ptr);
void *cnc_ini_td_heap_ptr(int which, int index);
void cnc_ini_td_clear_files(void);
void cnc_ini_td_add_file(const char *name, const char *content);
int cnc_ini_td_file_content(const char *name, char *buf, int cap);
void cnc_ini_td_register_trigger(const char *name, void *ptr);
void *cnc_ini_td_new_object(int whatami);
void *cnc_ini_td_new_techno(int whatami);
void *cnc_ini_td_new_unit(void);
void *cnc_ini_td_new_infantry(void);
void *cnc_ini_td_new_building(int owner, int struct_type);
void *cnc_ini_td_new_trigger(void);
void cnc_ini_td_destroy_object(void *ptr);
void cnc_ini_td_destroy_techno(void *ptr);
void cnc_ini_td_destroy_unit(void *ptr);
void cnc_ini_td_destroy_infantry(void *ptr);
void cnc_ini_td_destroy_building(void *ptr);
void cnc_ini_td_destroy_trigger(void *ptr);
long long cnc_ini_td_obj_get(const void *ptr, int field);
int cnc_ini_td_trigger_attach(const void *ptr);
int cnc_ini_td_trigger_name(const void *ptr, char *buf, int cap);
int cnc_ini_td_trigger_event(const void *ptr);
int cnc_ini_td_trigger_action(const void *ptr);
int cnc_ini_td_trigger_house(const void *ptr);
int cnc_ini_td_trigger_persistant(const void *ptr);
void cnc_ini_td_trigger_set_fields(void *ptr, int event, int action, int house, int persistant, int attach);
void cnc_ini_td_building_set_trigger(void *ptr, void *trigger);
void *cnc_ini_td_building_trigger(const void *ptr);
char *cnc_ini_td_shape_buffer(void);
unsigned long long cnc_ini_td_shape_buffer_size(void);
int cnc_ini_td_cell_x(int cell);
int cnc_ini_td_cell_y(int cell);
int cnc_ini_td_xy_cell(int x, int y);
unsigned int cnc_ini_td_cell_coord(int cell);
int cnc_ini_td_coord_cell(unsigned int coord);
int cnc_ini_td_distance_cell(int a, int b);
void cnc_ini_td_crc_add(unsigned long long *ptr, unsigned long long val);
unsigned int cnc_ini_td_cardinal_to_fixed(unsigned int base, unsigned int cardinal);
unsigned int cnc_ini_td_fixed_to_cardinal(unsigned int base, unsigned int fixed);
int cnc_ini_td_irandom(int low, int high);
unsigned int cnc_ini_td_ww_get_string(const char *section, const char *key, const char *def, char *out, unsigned int cap, const char *buffer);
int cnc_ini_td_ww_get_int(const char *section, const char *key, int def, const char *buffer);
int cnc_ini_td_ww_write_string(const char *section, const char *key, const char *value, char *buffer);
int cnc_ini_td_ww_write_int(const char *section, const char *key, int value, char *buffer);
void cnc_ini_td_set_scenario_name(char *buf, int scenario, int player, int dir, int var);
int cnc_ini_td_read_scenario_ini(char *root, int fresh);
int cnc_ini_td_read_scenario_ini_file(char *scenario_file, char *bin_file, const char *root, int fresh);
int cnc_ini_td_read_movies(char *root, int fresh);
void cnc_ini_td_write_scenario_ini(char *root);
void cnc_ini_td_assign_houses(void);
void cnc_ini_td_remove_ai_players(void);
void cnc_ini_td_create_units(void);
void cnc_ini_td_reserve_infantry(void);
void cnc_ini_td_reserve_unit(void);
int cnc_ini_td_scan_place_object(void *obj, int cell);
void cnc_ini_td_sort_cells(short *cells, int numcells, short *outcells);
int cnc_ini_td_furthest_cell(const short *cells, int numcells, const short *tcells, int numtcells);
int cnc_ini_td_clip_scatter(int cell, int maxdist);
int cnc_ini_td_clip_move(int cell, int facing, int dist);
}

static int failures = 0;
static int checks = 0;

#define CHECK(cond, ...) do { \
    checks++; \
    if (!(cond)) { \
        failures++; \
        printf("FAIL %s:%d: ", __FILE__, __LINE__); \
        printf(__VA_ARGS__); \
        printf("\n"); \
    } \
} while (0)

static CELL XY(int x, int y) { return XY_Cell(x, y); }

/* Mirror of inistub.cpp's defaults, applied to the C++ globals. */
static void reset_cpp(void)
{
    CNC_Ini_RandomState = 1;
    CNC_Ini_RandomCalls = 0;
    CNC_Ini_UnlimboResult = true;
    CNC_Ini_ForceCDResult = true;
    CNC_Ini_MapReadBinaryResult = true;
    CNC_Ini_MapReadBinaryFileResult = true;
    CNC_Ini_InRadarResult = true;
    CNC_Ini_ThemeFromName = THEME_NONE;
    CNC_Ini_HouseFromNameResult = HOUSE_GOOD;
    CNC_Ini_ClearScenarioCalls = 0;
    CNC_Ini_FixupScenarioCalls = 0;
    CNC_Ini_ForceCDCalls = 0;
    CNC_Ini_ForceCDLastArg = 0;
    CNC_Ini_ProgEndCalls = 0;
    CNC_Ini_ProgEndLast[0] = '\0';
    CNC_Ini_DebugPrintCalls = 0;
    CNC_Ini_DebugPrintLast[0] = '\0';
    CNC_Ini_GlyphXAssignCalls = 0;
    CNC_Ini_CallBackCalls = 0;
    CNC_Ini_ThemeFromNameCalls = 0;
    CNC_Ini_ThemeFromNameLast[0] = '\0';
    CNC_Ini_ThemeBaseName[0] = '\0';
    CNC_Ini_HouseFromNameCalls = 0;
    CNC_Ini_HouseFromNameLast[0] = '\0';
    CNC_Ini_ReadINIMask = 0;
    CNC_Ini_ReadINITotal = 0;
    CNC_Ini_WriteINIMask = 0;
    CNC_Ini_WriteINITotal = 0;
    CNC_Ini_MapReadBinaryCalls = 0;
    CNC_Ini_MapReadBinaryFileCalls = 0;
    CNC_Ini_MapWriteBinaryCalls = 0;
    CNC_Ini_MapOverpassCalls = 0;
    CNC_Ini_MapPlaceCrateCalls = 0;
    CNC_Ini_ObjectsCreated = 0;
    CNC_Ini_TriggerCreated = 0;
    CNC_Ini_CreatedUnitCount = 0;
    CNC_Ini_CreatedInfantryCount = 0;
    memset(CNC_Ini_Files, 0, sizeof(CNC_Ini_Files));
    CNC_Ini_FilesCount = 0;
    memset(CNC_Ini_Triggers, 0, sizeof(CNC_Ini_Triggers));
    CNC_Ini_TriggersCount = 0;
    memset(_ShapeBuffer, 0, 16384);
    _ShapeBufferSize = 16384;
    ScenarioInit = 0;
    Scenario = 0;
    ScenarioCRC = 0;
    RequiredCD = 0;
    GameToPlay = GAME_NORMAL;
    ScenPlayer = SCEN_PLAYER_NONE;
    BuildLevel = 0;
    ScenarioName[0] = '\0';
    BriefingText[0] = '\0';
    IntroMovie[0] = '\0';
    BriefMovie[0] = '\0';
    WinMovie[0] = '\0';
    WinMovie2[0] = '\0';
    WinMovie3[0] = '\0';
    WinMovie4[0] = '\0';
    LoseMovie[0] = '\0';
    ActionMovie[0] = '\0';
    MovieThemeName[0] = '\0';
    PlayerPtr = NULL;
    Whom = HOUSE_NONE;
    CarryOverMoney = 0;
    CarryOverCap = 0;
    CarryOverPercent = 0;
    TransitTheme = THEME_NONE;
    AreThingiesEnabled = false;
    RunningAsDLL = false;
    Debug_Map = false;
    MPlayerCount = 0;
    MPlayerMax = 0;
    MPlayerLocalID = 0;
    MPlayerBases = 0;
    MPlayerCredits = 0;
    MPlayerGoodies = 0;
    MPlayerGhosts = 0;
    MPlayerUnitCount = 0;
    memset(MPlayerID, 0, sizeof(MPlayerID));
    memset(MPlayerHouses, 0, sizeof(MPlayerHouses));
    memset(MPlayerNames, 0, sizeof(MPlayerNames));
    MPlayerBlitz = 0;
    for (int i = 0; i < WAYPT_COUNT; i++) Waypoint[i] = -1;
    memset(CellTriggers, 0, sizeof(CellTriggers));
    memset(&Map, 0, sizeof(Map));
    Map.MapCellX = 0;
    Map.MapCellY = 0;
    Map.MapCellWidth = 64;
    Map.MapCellHeight = 64;
    memset(&Base, 0, sizeof(Base));
    memset(&Theme, 0, sizeof(Theme));
    memset(&Special, 0, sizeof(Special));
    memset(&Buildings, 0, sizeof(Buildings));
    memset(&Units, 0, sizeof(Units));
    memset(&Infantry, 0, sizeof(Infantry));
    for (int i = 0; i < HOUSE_COUNT; i++) {
        HouseClass &h = CNC_Ini_Houses[i];
        memset(&h, 0, sizeof(h));
        h.ActLike = HOUSE_NONE;
        h.Class = &CNC_Ini_HouseTypes[i];
        HouseTypeClass &t = CNC_Ini_HouseTypes[i];
        memset(&t, 0, sizeof(t));
        t.Prefix = (i == HOUSE_GOOD) ? 'G' : (i == HOUSE_BAD) ? 'B' : (i == HOUSE_NEUTRAL) ? 'N' : (i == HOUSE_JP) ? 'J' : (i >= HOUSE_MULTI1) ? 'M' : '\0';
        const char *nm = (i == HOUSE_GOOD) ? "GoodGuy" : (i == HOUSE_BAD) ? "BadGuy" : (i == HOUSE_NEUTRAL) ? "Neutral" : (i == HOUSE_JP) ? "JP" : "";
        if (nm[0]) {
            strcpy(t.IniName, nm);
        } else if (i >= HOUSE_MULTI1) {
            sprintf(t.IniName, "Multi%d", i - HOUSE_MULTI1 + 1);
        }
    }
}

static void reset_both(void)
{
    reset_cpp();
    cnc_ini_td_reset_world();
}

static void check_counters(const char *what)
{
    char buf1[256], buf2[256];
    CHECK(CNC_Ini_RandomCalls == cnc_ini_td_random_calls(), "%s randomcalls cpp=%d rs=%d", what, CNC_Ini_RandomCalls, cnc_ini_td_random_calls());
    CHECK(CNC_Ini_ClearScenarioCalls == cnc_ini_td_clear_scenario_calls(), "%s clear cpp=%d rs=%d", what, CNC_Ini_ClearScenarioCalls, cnc_ini_td_clear_scenario_calls());
    CHECK(CNC_Ini_FixupScenarioCalls == cnc_ini_td_fixup_scenario_calls(), "%s fixup cpp=%d rs=%d", what, CNC_Ini_FixupScenarioCalls, cnc_ini_td_fixup_scenario_calls());
    CHECK(CNC_Ini_ForceCDCalls == cnc_ini_td_force_cd_calls(), "%s forcecd cpp=%d rs=%d", what, CNC_Ini_ForceCDCalls, cnc_ini_td_force_cd_calls());
    CHECK(CNC_Ini_ForceCDLastArg == cnc_ini_td_force_cd_last_arg(), "%s forcecdarg cpp=%d rs=%d", what, CNC_Ini_ForceCDLastArg, cnc_ini_td_force_cd_last_arg());
    CHECK(CNC_Ini_ProgEndCalls == cnc_ini_td_prog_end_calls(), "%s progend cpp=%d rs=%d", what, CNC_Ini_ProgEndCalls, cnc_ini_td_prog_end_calls());
    cnc_ini_td_prog_end_last(buf2, sizeof(buf2));
    CHECK(strcmp(CNC_Ini_ProgEndLast, buf2) == 0, "%s progendlast cpp=%s rs=%s", what, CNC_Ini_ProgEndLast, buf2);
    CHECK(CNC_Ini_DebugPrintCalls == cnc_ini_td_debug_print_calls(), "%s debug cpp=%d rs=%d", what, CNC_Ini_DebugPrintCalls, cnc_ini_td_debug_print_calls());
    cnc_ini_td_debug_print_last(buf2, sizeof(buf2));
    CHECK(strcmp(CNC_Ini_DebugPrintLast, buf2) == 0, "%s debuglast cpp=%s rs=%s", what, CNC_Ini_DebugPrintLast, buf2);
    CHECK(CNC_Ini_GlyphXAssignCalls == cnc_ini_td_glyphx_assign_calls(), "%s glyphx cpp=%d rs=%d", what, CNC_Ini_GlyphXAssignCalls, cnc_ini_td_glyphx_assign_calls());
    CHECK(CNC_Ini_CallBackCalls == cnc_ini_td_call_back_calls(), "%s callback cpp=%d rs=%d", what, CNC_Ini_CallBackCalls, cnc_ini_td_call_back_calls());
    CHECK(CNC_Ini_ThemeFromNameCalls == cnc_ini_td_theme_from_name_calls(), "%s themefrom cpp=%d rs=%d", what, CNC_Ini_ThemeFromNameCalls, cnc_ini_td_theme_from_name_calls());
    cnc_ini_td_theme_from_name_last(buf2, sizeof(buf2));
    CHECK(strcmp(CNC_Ini_ThemeFromNameLast, buf2) == 0, "%s themefromlast cpp=%s rs=%s", what, CNC_Ini_ThemeFromNameLast, buf2);
    CHECK(CNC_Ini_HouseFromNameCalls == cnc_ini_td_house_from_name_calls(), "%s housefrom cpp=%d rs=%d", what, CNC_Ini_HouseFromNameCalls, cnc_ini_td_house_from_name_calls());
    cnc_ini_td_house_from_name_last(buf2, sizeof(buf2));
    CHECK(strcmp(CNC_Ini_HouseFromNameLast, buf2) == 0, "%s housefromlast cpp=%s rs=%s", what, CNC_Ini_HouseFromNameLast, buf2);
    CHECK(CNC_Ini_ReadINIMask == cnc_ini_td_read_ini_mask(), "%s readmask cpp=%u rs=%u", what, CNC_Ini_ReadINIMask, cnc_ini_td_read_ini_mask());
    CHECK(CNC_Ini_ReadINITotal == cnc_ini_td_read_ini_total(), "%s readtotal cpp=%d rs=%d", what, CNC_Ini_ReadINITotal, cnc_ini_td_read_ini_total());
    CHECK(CNC_Ini_WriteINIMask == cnc_ini_td_write_ini_mask(), "%s writemask cpp=%u rs=%u", what, CNC_Ini_WriteINIMask, cnc_ini_td_write_ini_mask());
    CHECK(CNC_Ini_WriteINITotal == cnc_ini_td_write_ini_total(), "%s writetotal cpp=%d rs=%d", what, CNC_Ini_WriteINITotal, cnc_ini_td_write_ini_total());
    CHECK(CNC_Ini_MapReadBinaryCalls == cnc_ini_td_map_read_binary_calls(), "%s mapbin cpp=%d rs=%d", what, CNC_Ini_MapReadBinaryCalls, cnc_ini_td_map_read_binary_calls());
    CHECK(CNC_Ini_MapReadBinaryFileCalls == cnc_ini_td_map_read_binary_file_calls(), "%s mapbinf cpp=%d rs=%d", what, CNC_Ini_MapReadBinaryFileCalls, cnc_ini_td_map_read_binary_file_calls());
    CHECK(CNC_Ini_MapWriteBinaryCalls == cnc_ini_td_map_write_binary_calls(), "%s mapwbin cpp=%d rs=%d", what, CNC_Ini_MapWriteBinaryCalls, cnc_ini_td_map_write_binary_calls());
    CHECK(CNC_Ini_MapOverpassCalls == cnc_ini_td_map_overpass_calls(), "%s overpass cpp=%d rs=%d", what, CNC_Ini_MapOverpassCalls, cnc_ini_td_map_overpass_calls());
    CHECK(CNC_Ini_MapPlaceCrateCalls == cnc_ini_td_map_place_crate_calls(), "%s crates cpp=%d rs=%d", what, CNC_Ini_MapPlaceCrateCalls, cnc_ini_td_map_place_crate_calls());
    CHECK(CNC_Ini_ObjectsCreated == cnc_ini_td_objects_created(), "%s objcreated cpp=%d rs=%d", what, CNC_Ini_ObjectsCreated, cnc_ini_td_objects_created());
    (void)buf1;
}

static void check_created_logs(const char *what)
{
    CHECK(CNC_Ini_CreatedUnitCount == cnc_ini_td_created_unit_count(), "%s units cpp=%d rs=%d", what, CNC_Ini_CreatedUnitCount, cnc_ini_td_created_unit_count());
    int n = CNC_Ini_CreatedUnitCount < cnc_ini_td_created_unit_count() ? CNC_Ini_CreatedUnitCount : cnc_ini_td_created_unit_count();
    for (int i = 0; i < n; i++) {
        CHECK(CNC_Ini_CreatedUnitTypes[i] == cnc_ini_td_created_unit_type(i), "%s unittype[%d] cpp=%d rs=%d", what, i, CNC_Ini_CreatedUnitTypes[i], cnc_ini_td_created_unit_type(i));
        CHECK(CNC_Ini_CreatedUnitHouses[i] == cnc_ini_td_created_unit_house(i), "%s unithouse[%d] cpp=%d rs=%d", what, i, CNC_Ini_CreatedUnitHouses[i], cnc_ini_td_created_unit_house(i));
    }
    CHECK(CNC_Ini_CreatedInfantryCount == cnc_ini_td_created_infantry_count(), "%s inf cpp=%d rs=%d", what, CNC_Ini_CreatedInfantryCount, cnc_ini_td_created_infantry_count());
    n = CNC_Ini_CreatedInfantryCount < cnc_ini_td_created_infantry_count() ? CNC_Ini_CreatedInfantryCount : cnc_ini_td_created_infantry_count();
    for (int i = 0; i < n; i++) {
        CHECK(CNC_Ini_CreatedInfantryTypes[i] == cnc_ini_td_created_infantry_type(i), "%s inftype[%d] cpp=%d rs=%d", what, i, CNC_Ini_CreatedInfantryTypes[i], cnc_ini_td_created_infantry_type(i));
        CHECK(CNC_Ini_CreatedInfantryHouses[i] == cnc_ini_td_created_infantry_house(i), "%s infhouse[%d] cpp=%d rs=%d", what, i, CNC_Ini_CreatedInfantryHouses[i], cnc_ini_td_created_infantry_house(i));
    }
}

static void check_house(int idx, const char *what)
{
    HouseClass &h = CNC_Ini_Houses[idx];
    char buf[64];
    CHECK((int)h.IsHuman == (int)cnc_ini_td_house_get(idx, 0), "%s house%d ishuman cpp=%d rs=%lld", what, idx, (int)h.IsHuman, cnc_ini_td_house_get(idx, 0));
    CHECK(h.Credits == cnc_ini_td_house_get(idx, 1), "%s house%d credits cpp=%d rs=%lld", what, idx, h.Credits, cnc_ini_td_house_get(idx, 1));
    CHECK(h.InitialCredits == cnc_ini_td_house_get(idx, 2), "%s house%d initcredits cpp=%d rs=%lld", what, idx, h.InitialCredits, cnc_ini_td_house_get(idx, 2));
    CHECK((int)h.ActLike == cnc_ini_td_house_get(idx, 3), "%s house%d actlike cpp=%d rs=%lld", what, idx, (int)h.ActLike, cnc_ini_td_house_get(idx, 3));
    CHECK(h.BlitzTime == cnc_ini_td_house_get(idx, 4), "%s house%d blitz cpp=%d rs=%lld", what, idx, h.BlitzTime, cnc_ini_td_house_get(idx, 4));
    CHECK(h.FlagHome == cnc_ini_td_house_get(idx, 5), "%s house%d flaghome cpp=%d rs=%lld", what, idx, h.FlagHome, cnc_ini_td_house_get(idx, 5));
    CHECK(h.FlagLocation == cnc_ini_td_house_get(idx, 6), "%s house%d flagloc cpp=%d rs=%lld", what, idx, h.FlagLocation, cnc_ini_td_house_get(idx, 6));
    CHECK(h.MaxUnit == cnc_ini_td_house_get(idx, 8), "%s house%d maxunit cpp=%d rs=%lld", what, idx, h.MaxUnit, cnc_ini_td_house_get(idx, 8));
    CHECK(h.CNC_InitCalls == cnc_ini_td_house_get(idx, 9), "%s house%d initcalls cpp=%d rs=%lld", what, idx, h.CNC_InitCalls, cnc_ini_td_house_get(idx, 9));
    CHECK(h.CNC_InitColor == cnc_ini_td_house_get(idx, 10), "%s house%d initcolor cpp=%d rs=%lld", what, idx, h.CNC_InitColor, cnc_ini_td_house_get(idx, 10));
    CHECK(h.CNC_InitPref == cnc_ini_td_house_get(idx, 11), "%s house%d initpref cpp=%d rs=%lld", what, idx, h.CNC_InitPref, cnc_ini_td_house_get(idx, 11));
    CHECK(h.CNC_InitCredits == cnc_ini_td_house_get(idx, 12), "%s house%d initcreditsrec cpp=%d rs=%lld", what, idx, h.CNC_InitCredits, cnc_ini_td_house_get(idx, 12));
    CHECK(h.CNC_HandicapCalls == cnc_ini_td_house_get(idx, 13), "%s house%d handicapcalls cpp=%d rs=%lld", what, idx, h.CNC_HandicapCalls, cnc_ini_td_house_get(idx, 13));
    CHECK(h.CNC_LastHandicap == cnc_ini_td_house_get(idx, 14), "%s house%d handicaplast cpp=%d rs=%lld", what, idx, h.CNC_LastHandicap, cnc_ini_td_house_get(idx, 14));
    CHECK(h.CNC_ClobberCalls == cnc_ini_td_house_get(idx, 15), "%s house%d clobber cpp=%d rs=%lld", what, idx, h.CNC_ClobberCalls, cnc_ini_td_house_get(idx, 15));
    CHECK(h.CNC_AllyMask == (unsigned int)cnc_ini_td_house_get(idx, 16), "%s house%d ally cpp=%u rs=%lld", what, idx, h.CNC_AllyMask, cnc_ini_td_house_get(idx, 16));
    CHECK(h.CNC_FlagAttachCalls == cnc_ini_td_house_get(idx, 17), "%s house%d flagattach cpp=%d rs=%lld", what, idx, h.CNC_FlagAttachCalls, cnc_ini_td_house_get(idx, 17));
    cnc_ini_td_house_name(idx, buf, sizeof(buf));
    CHECK(strcmp(h.Name, buf) == 0, "%s house%d name cpp=%s rs=%s", what, idx, h.Name, buf);
}

static void check_scenario_state(const char *what)
{
    char buf[512];
    CHECK(ScenarioInit == cnc_ini_td_scenario_init(), "%s sceninit cpp=%d rs=%d", what, ScenarioInit, cnc_ini_td_scenario_init());
    CHECK(ScenarioCRC == cnc_ini_td_scenario_crc(), "%s crc cpp=%lu rs=%llu", what, ScenarioCRC, cnc_ini_td_scenario_crc());
    CHECK(RequiredCD == cnc_ini_td_required_cd(), "%s reqcd cpp=%d rs=%d", what, RequiredCD, cnc_ini_td_required_cd());
    CHECK(BuildLevel == cnc_ini_td_build_level(), "%s buildlevel cpp=%u rs=%u", what, BuildLevel, cnc_ini_td_build_level());
    CHECK(CarryOverPercent == cnc_ini_td_carry_over_percent(), "%s carrypct cpp=%d rs=%d", what, CarryOverPercent, cnc_ini_td_carry_over_percent());
    CHECK(CarryOverCap == cnc_ini_td_carry_over_cap(), "%s carrycap cpp=%d rs=%d", what, CarryOverCap, cnc_ini_td_carry_over_cap());
    CHECK((int)TransitTheme == cnc_ini_td_transit_theme(), "%s theme cpp=%d rs=%d", what, (int)TransitTheme, cnc_ini_td_transit_theme());
    cnc_ini_td_get_briefing_text(buf, sizeof(buf));
    CHECK(strcmp(BriefingText, buf) == 0, "%s briefing cpp=[%s] rs=[%s]", what, BriefingText, buf);
    static const char *names[] = {"Intro", "Brief", "Win", "Win2", "Win3", "Win4", "Lose", "Action", "MovieTheme"};
    const char *cpps[] = {IntroMovie, BriefMovie, WinMovie, WinMovie2, WinMovie3, WinMovie4, LoseMovie, ActionMovie, MovieThemeName};
    for (int i = 0; i < 9; i++) {
        cnc_ini_td_get_movie(i, buf, sizeof(buf));
        CHECK(strcmp(cpps[i], buf) == 0, "%s movie %s cpp=%s rs=%s", what, names[i], cpps[i], buf);
    }
    int pidx = -1;
    if (PlayerPtr) {
        for (int i = 0; i < HOUSE_COUNT; i++) if (&CNC_Ini_Houses[i] == PlayerPtr) pidx = i;
    }
    CHECK(pidx == cnc_ini_td_player_house_index(), "%s playeridx cpp=%d rs=%d", what, pidx, cnc_ini_td_player_house_index());
    CHECK(MPlayerBlitz == cnc_ini_td_mplayer_blitz(), "%s blitz cpp=%d rs=%d", what, MPlayerBlitz, cnc_ini_td_mplayer_blitz());
}

/* ---- scalar helpers ---------------------------------------------------- */

static void test_scalars(void)
{
    reset_both();
    for (int x = 0; x < 64; x += 7) {
        for (int y = 0; y < 64; y += 9) {
            CELL c = XY(x, y);
            CHECK(Cell_X(c) == cnc_ini_td_cell_x(c), "cell_x %d", (int)c);
            CHECK(Cell_Y(c) == cnc_ini_td_cell_y(c), "cell_y %d", (int)c);
            CHECK((int)XY_Cell(x, y) == cnc_ini_td_xy_cell(x, y), "xy_cell %d,%d", x, y);
            CHECK((int)Cell_Coord(c) == (int)cnc_ini_td_cell_coord(c), "cell_coord %d", (int)c);
            CHECK((int)Coord_Cell(Cell_Coord(c)) == cnc_ini_td_coord_cell(Cell_Coord(c)), "coord roundtrip %d", (int)c);
        }
    }
    static const int cells[][2] = {{0,0},{3,1},{1,3},{5,5},{9,2},{2,9},{63,63},{0,63}};
    for (unsigned i = 0; i < sizeof(cells)/sizeof(cells[0]); i++) {
        for (unsigned j = 0; j < sizeof(cells)/sizeof(cells[0]); j++) {
            CELL a = XY(cells[i][0], cells[i][1]);
            CELL b = XY(cells[j][0], cells[j][1]);
            CHECK(Distance(a, b) == cnc_ini_td_distance_cell(a, b), "distance %d->%d", (int)a, (int)b);
        }
    }
    static const unsigned pairs[][2] = {{100,100},{100,50},{100,0},{1,1},{255,128},{1000,999},{0,5},{7,7}};
    for (unsigned i = 0; i < sizeof(pairs)/sizeof(pairs[0]); i++) {
        unsigned a = Cardinal_To_Fixed(pairs[i][0], pairs[i][1]);
        unsigned b = cnc_ini_td_cardinal_to_fixed(pairs[i][0], pairs[i][1]);
        CHECK(a == b, "cardinal_to_fixed %u,%u cpp=%u rs=%u", pairs[i][0], pairs[i][1], a, b);
        unsigned c = Fixed_To_Cardinal(pairs[i][0], a);
        unsigned d = cnc_ini_td_fixed_to_cardinal(pairs[i][0], b);
        CHECK(c == d, "fixed_to_cardinal %u,%u cpp=%u rs=%u", pairs[i][0], a, c, d);
    }
    /* Add_CRC over a fixed byte string, both sides from 0. */
    unsigned long crc_cpp = 0;
    unsigned long long crc_rs = 0;
    const char *s = "SCG01EA.INI";
    for (int i = 0; s[i]; i++) {
        Add_CRC(&crc_cpp, (unsigned long)(unsigned char)s[i]);
        cnc_ini_td_crc_add(&crc_rs, (unsigned long long)(unsigned char)s[i]);
    }
    CHECK(crc_cpp == crc_rs, "crc seq cpp=%lu rs=%llu", crc_cpp, crc_rs);
    /* IRandom sequence from a fixed seed. */
    CNC_Ini_RandomState = 424242;
    cnc_ini_td_set_random_state(424242);
    for (int i = 0; i < 20; i++) {
        int a = IRandom(0, 100);
        int b = cnc_ini_td_irandom(0, 100);
        CHECK(a == b, "irandom[%d] cpp=%d rs=%d", i, a, b);
    }
    CHECK(CNC_Ini_RandomState == cnc_ini_td_random_state(), "rng state cpp=%u rs=%u", CNC_Ini_RandomState, cnc_ini_td_random_state());
}

static void test_profile(void)
{
    reset_both();
    char buf_cpp[4096];
    char buf_rs[4096];
    const char *ini =
        "[Basic]\r\n"
        "Intro=INTRO.VQA\r\n"
        "Player=GoodGuy\r\n"
        "BuildLevel=7\r\n"
        "Empty=\r\n"
        "[Briefing]\r\n"
        "1=Hello there\r\n";
    strcpy(buf_cpp, ini);
    strcpy(buf_rs, ini);
    char out_cpp[128], out_rs[128];
    unsigned a = WWGetPrivateProfileString("Basic", "Intro", "x", out_cpp, sizeof(out_cpp), buf_cpp);
    unsigned b = cnc_ini_td_ww_get_string("Basic", "Intro", "x", out_rs, sizeof(out_rs), buf_rs);
    CHECK(a == b && strcmp(out_cpp, out_rs) == 0, "wwget intro cpp=%s(%u) rs=%s(%u)", out_cpp, a, out_rs, b);
    a = WWGetPrivateProfileString("Basic", "Missing", "deflt", out_cpp, sizeof(out_cpp), buf_cpp);
    b = cnc_ini_td_ww_get_string("Basic", "Missing", "deflt", out_rs, sizeof(out_rs), buf_rs);
    CHECK(a == b && strcmp(out_cpp, out_rs) == 0, "wwget missing cpp=%s rs=%s", out_cpp, out_rs);
    a = WWGetPrivateProfileString("briefing", "1", "", out_cpp, sizeof(out_cpp), buf_cpp);
    b = cnc_ini_td_ww_get_string("briefing", "1", "", out_rs, sizeof(out_rs), buf_rs);
    CHECK(a == b && strcmp(out_cpp, out_rs) == 0, "wwget briefing cpp=%s rs=%s", out_cpp, out_rs);
    int ia = WWGetPrivateProfileInt("Basic", "BuildLevel", 98, buf_cpp);
    int ib = cnc_ini_td_ww_get_int("Basic", "BuildLevel", 98, buf_rs);
    CHECK(ia == ib && ia == 7, "wwgetint cpp=%d rs=%d", ia, ib);
    ia = WWGetPrivateProfileInt("Basic", "Nope", 98, buf_cpp);
    ib = cnc_ini_td_ww_get_int("Basic", "Nope", 98, buf_rs);
    CHECK(ia == ib && ia == 98, "wwgetint def cpp=%d rs=%d", ia, ib);
    WWWritePrivateProfileString("Basic", "Intro", "NEW.VQA", buf_cpp);
    cnc_ini_td_ww_write_string("Basic", "Intro", "NEW.VQA", buf_rs);
    WWWritePrivateProfileInt("Basic", "BuildLevel", 9, buf_cpp);
    cnc_ini_td_ww_write_int("Basic", "BuildLevel", 9, buf_rs);
    WWWritePrivateProfileString("Basic", "NewKey", "NV", buf_cpp);
    cnc_ini_td_ww_write_string("Basic", "NewKey", "NV", buf_rs);
    WWWritePrivateProfileString("NewSec", "K", "V", buf_cpp);
    cnc_ini_td_ww_write_string("NewSec", "K", "V", buf_rs);
    CHECK(strcmp(buf_cpp, buf_rs) == 0, "wwrite buffers differ:\ncpp=[%s]\nrs=[%s]", buf_cpp, buf_rs);
}

static void test_set_scenario_name(void)
{
    static const int players[] = {SCEN_PLAYER_GDI, SCEN_PLAYER_NOD, SCEN_PLAYER_JP, SCEN_PLAYER_2PLAYER, SCEN_PLAYER_NONE};
    static const int dirs[] = {SCEN_DIR_EAST, SCEN_DIR_WEST, SCEN_DIR_NONE};
    static const int vars[] = {SCEN_VAR_A, SCEN_VAR_B, SCEN_VAR_C, SCEN_VAR_D, SCEN_VAR_LOSE, 99};
    for (unsigned pi = 0; pi < sizeof(players)/sizeof(players[0]); pi++) {
        for (unsigned di = 0; di < sizeof(dirs)/sizeof(dirs[0]); di++) {
            for (unsigned vi = 0; vi < sizeof(vars)/sizeof(vars[0]); vi++) {
                reset_both();
                CNC_Ini_RandomState = 777;
                cnc_ini_td_set_random_state(777);
                char a[64] = "", b[64] = "";
                Set_Scenario_Name(a, 7, (ScenarioPlayerType)players[pi], (ScenarioDirType)dirs[di], (ScenarioVarType)vars[vi]);
                cnc_ini_td_set_scenario_name(b, 7, players[pi], dirs[di], vars[vi]);
                CHECK(strcmp(a, b) == 0, "scenname p=%d d=%d v=%d cpp=%s rs=%s", players[pi], dirs[di], vars[vi], a, b);
                check_counters("scenname");
            }
        }
    }
    /* SCEN_VAR_NONE probes the registry: A and B exist, C is free. */
    reset_both();
    CNCIniFileEntry *e = CNC_Ini_FindFile("SCG07EA.INI", true);
    e->Length = 0;
    e = CNC_Ini_FindFile("SCG07EB.INI", true);
    e->Length = 0;
    cnc_ini_td_add_file("SCG07EA.INI", "");
    cnc_ini_td_add_file("SCG07EB.INI", "");
    CNC_Ini_RandomState = 31337;
    cnc_ini_td_set_random_state(31337);
    char a[64] = "", b[64] = "";
    Set_Scenario_Name(a, 7, SCEN_PLAYER_GDI, SCEN_DIR_EAST, SCEN_VAR_NONE);
    cnc_ini_td_set_scenario_name(b, 7, SCEN_PLAYER_GDI, SCEN_DIR_EAST, SCEN_VAR_NONE);
    CHECK(strcmp(a, b) == 0, "scenname probe cpp=%s rs=%s", a, b);
    CHECK(strncmp(a, "SCG07E", 6) == 0, "scenname probe shape got %s", a);
    /* No variations free: X marker. */
    reset_both();
    for (char v = 'A'; v <= 'D'; v++) {
        char fn[32];
        sprintf(fn, "SCN42WB%c.INI", v);
        CNCIniFileEntry *e2 = CNC_Ini_FindFile(fn, true);
        e2->Length = 0;
        cnc_ini_td_add_file(fn, "");
    }
    Set_Scenario_Name(a, 42, SCEN_PLAYER_NOD, SCEN_DIR_WEST, SCEN_VAR_NONE);
    cnc_ini_td_set_scenario_name(b, 42, SCEN_PLAYER_NOD, SCEN_DIR_WEST, SCEN_VAR_NONE);
    CHECK(strcmp(a, b) == 0 && strcmp(a, "SCB42WX") == 0, "scenname x cpp=%s rs=%s", a, b);
}

/* ---- clip helpers ------------------------------------------------------ */

/* Clip_Move/Clip_Scatter/Sort_Cells/Furthest_Cell are file-static in
   INI.CPP; the harness reaches them through Scan_Place_Object and the
   Create_Units flows, and parity.rs pins them directly. */

/* ---- Scan_Place_Object ------------------------------------------------- */

static void test_scan_place(void)
{
    /* Empty radar cell, Unlimbo succeeds at the centre. */
    reset_both();
    {
        UnitClass *u = new UnitClass();
        void *ru = cnc_ini_td_new_unit();
        int a = Scan_Place_Object((ObjectClass *)u, XY(20,20));
        int b = cnc_ini_td_scan_place_object(ru, XY(20,20));
        CHECK(a == b && a == 1, "scan centre cpp=%d rs=%d", a, b);
        CHECK(u->CNC_UnlimboCalls == cnc_ini_td_obj_get(ru, 1), "scan unlimbo calls cpp=%d rs=%lld", u->CNC_UnlimboCalls, cnc_ini_td_obj_get(ru, 1));
        CHECK((int)u->CNC_LastUnlimboCoord == cnc_ini_td_obj_get(ru, 2), "scan coord cpp=%d rs=%lld", (int)u->CNC_LastUnlimboCoord, cnc_ini_td_obj_get(ru, 2));
        delete u;
        cnc_ini_td_destroy_unit(ru);
    }
    /* Occupied by an infantry techno, object is infantry: still places. */
    reset_both();
    {
        TechnoClass *t = new TechnoClass();
        t->CNC_WhatAmI = RTTI_INFANTRY;
        Map[XY(20,20)].CNC_Techno = t;
        void *rt = cnc_ini_td_new_techno(RTTI_INFANTRY);
        cnc_ini_td_set_map_cell_techno(XY(20,20), rt);
        InfantryClass *inf = new InfantryClass();
        void *rinf = cnc_ini_td_new_infantry();
        int a = Scan_Place_Object((ObjectClass *)inf, XY(20,20));
        int b = cnc_ini_td_scan_place_object(rinf, XY(20,20));
        CHECK(a == b && a == 1, "scan inf-on-inf cpp=%d rs=%d", a, b);
        delete t;
        delete inf;
        cnc_ini_td_destroy_techno(rt);
        cnc_ini_td_destroy_infantry(rinf);
    }
    /* Occupied by a unit techno: centre refused, ring search with seeded
       RNG and failing Unlimbo exhausts to false. */
    reset_both();
    CNC_Ini_RandomState = 5150;
    cnc_ini_td_set_random_state(5150);
    CNC_Ini_UnlimboResult = false;
    cnc_ini_td_set_unlimbo_result(0);
    {
        TechnoClass *t = new TechnoClass();
        t->CNC_WhatAmI = RTTI_UNIT;
        Map[XY(20,20)].CNC_Techno = t;
        void *rt = cnc_ini_td_new_techno(RTTI_UNIT);
        cnc_ini_td_set_map_cell_techno(XY(20,20), rt);
        UnitClass *u = new UnitClass();
        void *ru = cnc_ini_td_new_unit();
        int a = Scan_Place_Object((ObjectClass *)u, XY(20,20));
        int b = cnc_ini_td_scan_place_object(ru, XY(20,20));
        CHECK(a == b && a == 0, "scan exhausted cpp=%d rs=%d", a, b);
        CHECK(u->CNC_UnlimboCalls == cnc_ini_td_obj_get(ru, 1), "scan exhaust calls cpp=%d rs=%lld", u->CNC_UnlimboCalls, cnc_ini_td_obj_get(ru, 1));
        CHECK(u->CNC_UnlimboCalls > 0, "scan exhaust made attempts");
        check_counters("scan-exhaust");
        delete t;
        delete u;
        cnc_ini_td_destroy_techno(rt);
        cnc_ini_td_destroy_unit(ru);
    }
    /* Out of radar: centre skipped entirely. */
    reset_both();
    CNC_Ini_InRadarResult = false;
    cnc_ini_td_set_in_radar_result(0);
    {
        UnitClass *u = new UnitClass();
        void *ru = cnc_ini_td_new_unit();
        int a = Scan_Place_Object((ObjectClass *)u, XY(20,20));
        int b = cnc_ini_td_scan_place_object(ru, XY(20,20));
        CHECK(a == b && a == 1, "scan noradar cpp=%d rs=%d", a, b);
        /* First ring placement lands via Clip_Move at distance 1. */
        CHECK(u->CNC_UnlimboCalls == 1, "scan noradar calls cpp=%d", u->CNC_UnlimboCalls);
        delete u;
        cnc_ini_td_destroy_unit(ru);
    }
}

/* ---- Read flows -------------------------------------------------------- */

static const char *kScenarioIni =
    "[Basic]\r\n"
    "Intro=INTRO.VQA\r\n"
    "Brief=BRIEF.VQA\r\n"
    "Win=WIN.VQA\r\n"
    "Win2=WIN2.VQA\r\n"
    "Win3=WIN3.VQA\r\n"
    "Win4=WIN4.VQA\r\n"
    "Lose=LOSE.VQA\r\n"
    "Action=ACTION.VQA\r\n"
    "Theme=No Theme\r\n"
    "Player=GoodGuy\r\n"
    "CarryOverMoney=50\r\n"
    "CarryOverCap=1000\r\n"
    "BuildLevel=7\r\n"
    "[Briefing]\r\n"
    "1=Destroy the enemy base.\r\n"
    "2=Return alive.\r\n";

static void add_file_both(const char *name, const char *content)
{
    CNCIniFileEntry *e = CNC_Ini_FindFile(name, true);
    memset(e->Content, 0, sizeof(e->Content));
    strncpy(e->Content, content, sizeof(e->Content) - 1);
    e->Length = (int)strlen(content);
    e->Available = true;
    cnc_ini_td_add_file(name, content);
}

static void check_file_both(const char *name, const char *what)
{
    CNCIniFileEntry *e = CNC_Ini_FindFile(name, false);
    char buf[16384];
    int n = cnc_ini_td_file_content(name, buf, sizeof(buf));
    if (!e) {
        CHECK(n < 0, "%s file %s missing cpp but rs has %d bytes", what, name, n);
        return;
    }
    CHECK(n == e->Length, "%s file %s len cpp=%d rs=%d", what, name, e->Length, n);
    if (n == e->Length && n >= 0) {
        if (memcmp(e->Content, buf, (size_t)n) != 0) {
            CHECK(false, "%s file %s content differs\ncpp=[%s]\nrs=[%s]", what, name, e->Content, buf);
        }
    }
}

static void run_read_case(const char *scen_name, bool fresh, bool map_binary, int which, const char *what)
{
    reset_both();
    add_file_both("TEST.INI", kScenarioIni);
    CNC_Ini_RandomState = 2024;
    cnc_ini_td_set_random_state(2024);
    Scenario = 1;
    cnc_ini_td_set_scenario(1);
    GameToPlay = GAME_NORMAL;
    cnc_ini_td_set_game_to_play(GAME_NORMAL);
    ScenPlayer = SCEN_PLAYER_GDI;
    cnc_ini_td_set_scen_player(SCEN_PLAYER_GDI);
    CarryOverMoney = 2000;
    cnc_ini_td_set_carry_over_money(2000);
    strcpy(ScenarioName, scen_name);
    cnc_ini_td_set_scenario_name_global(scen_name);
    CNC_Ini_MapReadBinaryResult = map_binary;
    cnc_ini_td_set_map_read_binary_result(map_binary ? 1 : 0);
    CNC_Ini_MapReadBinaryFileResult = map_binary;
    cnc_ini_td_set_map_read_binary_file_result(map_binary ? 1 : 0);
    CNC_Ini_HouseFromNameResult = HOUSE_GOOD;
    cnc_ini_td_set_house_from_name_result(HOUSE_GOOD);
    CNC_Ini_ThemeFromName = THEME_AIRSTRIKE;
    cnc_ini_td_set_theme_from_name(THEME_AIRSTRIKE);
    RunningAsDLL = true;
    cnc_ini_td_set_running_as_dll(1);

    char root_cpp[] = "TEST";
    char root_rs[] = "TEST";
    char scen_cpp[] = "TEST.INI";
    char scen_rs[] = "TEST.INI";
    char bin_cpp[] = "TEST.BIN";
    char bin_rs[] = "TEST.BIN";
    int a, b;
    if (which == 0) {
        a = Read_Scenario_Ini(root_cpp, fresh);
        b = cnc_ini_td_read_scenario_ini(root_rs, fresh ? 1 : 0);
    } else if (which == 1) {
        a = Read_Scenario_Ini_File(scen_cpp, bin_cpp, root_cpp, fresh);
        b = cnc_ini_td_read_scenario_ini_file(scen_rs, bin_rs, root_rs, fresh ? 1 : 0);
    } else {
        a = Read_Movies_From_Scenario_Ini(root_cpp, fresh);
        b = cnc_ini_td_read_movies(root_rs, fresh ? 1 : 0);
    }
    CHECK(a == b, "%s return cpp=%d rs=%d", what, a, b);
    check_counters(what);
    check_scenario_state(what);
    check_house(HOUSE_GOOD, what);
    check_created_logs(what);
    if (strcmp(scen_name, "scb07ea") == 0) {
        CHECK(Map[2795].CNC_LandOverride == LAND_ROCK, "%s land2795 cpp=%d rs=%d", what, Map[2795].CNC_LandOverride, cnc_ini_td_map_cell_land_override(2795));
        CHECK(Map[2795].CNC_OverrideCalls == cnc_ini_td_map_cell_override_calls(2795), "%s landcalls", what);
    }
    if (strcmp(scen_name, "scb10eb") == 0) {
        CHECK(Map[2015].CNC_LandOverride == LAND_ROCK, "%s land2015 cpp=%d rs=%d", what, Map[2015].CNC_LandOverride, cnc_ini_td_map_cell_land_override(2015));
    }
}

static void test_read_missing(void)
{
    reset_both();
    Scenario = 5;
    cnc_ini_td_set_scenario(5);
    char root_cpp[] = "NOPE";
    char root_rs[] = "NOPE";
    int a = Read_Scenario_Ini(root_cpp, true);
    int b = cnc_ini_td_read_scenario_ini(root_rs, 1);
    CHECK(a == b && a == 0, "read missing cpp=%d rs=%d", a, b);
    CHECK(ScenarioInit == 1 && cnc_ini_td_scenario_init() == 1, "read missing sceninit cpp=%d rs=%d", ScenarioInit, cnc_ini_td_scenario_init());
    CHECK(RequiredCD == cnc_ini_td_required_cd(), "read missing reqcd cpp=%d rs=%d", RequiredCD, cnc_ini_td_required_cd());
    check_counters("read-missing");
}

static void test_read_fixups(void)
{
    /* scb09ea: radar building gets the "dely" trigger. */
    reset_both();
    add_file_both("TEST.INI", kScenarioIni);
    Scenario = 1;
    cnc_ini_td_set_scenario(1);
    strcpy(ScenarioName, "scb09ea");
    cnc_ini_td_set_scenario_name_global("scb09ea");
    RunningAsDLL = true;
    cnc_ini_td_set_running_as_dll(1);
    CNC_Ini_HouseFromNameResult = HOUSE_GOOD;
    cnc_ini_td_set_house_from_name_result(HOUSE_GOOD);
    TriggerClass *dely = new TriggerClass();
    void *rdely = cnc_ini_td_new_trigger();
    {
        CNCIniTriggerEntry *te = &CNC_Ini_Triggers[CNC_Ini_TriggersCount++];
        strcpy(te->Name, "dely");
        te->Ptr = dely;
    }
    cnc_ini_td_register_trigger("dely", rdely);
    BuildingClass *bld = new BuildingClass();
    bld->CNC_Owner = HOUSE_GOOD;
    bld->CNC_Type = STRUCT_RADAR;
    void *rbld = cnc_ini_td_new_building(HOUSE_GOOD, STRUCT_RADAR);
    Buildings.Array[0] = bld;
    Buildings.CNC_Count = 1;
    cnc_ini_td_set_heap_ptr(0, 0, rbld);
    cnc_ini_td_set_heap_count(0, 1);
    char root_cpp[] = "TEST";
    char root_rs[] = "TEST";
    int a = Read_Scenario_Ini(root_cpp, true);
    int b = cnc_ini_td_read_scenario_ini(root_rs, 1);
    CHECK(a == b && a == 1, "scb09ea ret cpp=%d rs=%d", a, b);
    CHECK(bld->Trigger != NULL, "scb09ea cpp trigger null");
    CHECK(cnc_ini_td_building_trigger(rbld) != NULL, "scb09ea rs trigger null");
    CHECK(dely->AttachCount == cnc_ini_td_trigger_attach(rdely), "scb09ea attach cpp=%d rs=%d", dely->AttachCount, cnc_ini_td_trigger_attach(rdely));
    CHECK(dely->AttachCount == 1, "scb09ea attach==1 cpp=%d", dely->AttachCount);
    delete dely;
    delete bld;
    cnc_ini_td_destroy_trigger(rdely);
    cnc_ini_td_destroy_building(rbld);
    check_counters("scb09ea");

    /* scb13eb: new prod trigger in four cells + xxxx persistant. */
    reset_both();
    add_file_both("TEST.INI", kScenarioIni);
    Scenario = 1;
    cnc_ini_td_set_scenario(1);
    strcpy(ScenarioName, "scb13eb");
    cnc_ini_td_set_scenario_name_global("scb13eb");
    RunningAsDLL = true;
    cnc_ini_td_set_running_as_dll(1);
    CNC_Ini_HouseFromNameResult = HOUSE_GOOD;
    cnc_ini_td_set_house_from_name_result(HOUSE_GOOD);
    TriggerClass *xxxx = new TriggerClass();
    void *rxxxx = cnc_ini_td_new_trigger();
    {
        CNCIniTriggerEntry *te = &CNC_Ini_Triggers[CNC_Ini_TriggersCount++];
        strcpy(te->Name, "xxxx");
        te->Ptr = xxxx;
    }
    cnc_ini_td_register_trigger("xxxx", rxxxx);
    a = Read_Scenario_Ini(root_cpp, true);
    b = cnc_ini_td_read_scenario_ini(root_rs, 1);
    CHECK(a == b && a == 1, "scb13eb ret cpp=%d rs=%d", a, b);
    static const int cells4[] = {276, 340, 404, 468};
    for (int i = 0; i < 4; i++) {
        CHECK(CellTriggers[cells4[i]] != NULL, "scb13eb cpp celltrigger %d null", cells4[i]);
        CHECK(cnc_ini_td_cell_trigger(cells4[i]) != NULL, "scb13eb rs celltrigger %d null", cells4[i]);
        if (CellTriggers[cells4[i]]) {
            char nm[64];
            TriggerClass *tcpp = CellTriggers[cells4[i]];
            cnc_ini_td_trigger_name(cnc_ini_td_cell_trigger(cells4[i]), nm, sizeof(nm));
            CHECK(strcmp(tcpp->Name, nm) == 0 && strcmp(nm, "prod") == 0, "scb13eb name[%d] cpp=%s rs=%s", i, tcpp->Name, nm);
            CHECK((int)tcpp->Event == cnc_ini_td_trigger_event(cnc_ini_td_cell_trigger(cells4[i])), "scb13eb event[%d]", i);
            CHECK(tcpp->Action == cnc_ini_td_trigger_action(cnc_ini_td_cell_trigger(cells4[i])), "scb13eb action[%d]", i);
            CHECK((int)tcpp->House == cnc_ini_td_trigger_house(cnc_ini_td_cell_trigger(cells4[i])), "scb13eb house[%d]", i);
            CHECK(tcpp->AttachCount == cnc_ini_td_trigger_attach(cnc_ini_td_cell_trigger(cells4[i])), "scb13eb attach[%d] cpp=%d rs=%d", i, tcpp->AttachCount, cnc_ini_td_trigger_attach(cnc_ini_td_cell_trigger(cells4[i])));
        }
    }
    CHECK(xxxx->IsPersistant == TriggerClass::PERSISTANT, "scb13eb cpp persistant=%d", xxxx->IsPersistant);
    CHECK(cnc_ini_td_trigger_persistant(rxxxx) == xxxx->IsPersistant, "scb13eb rs persistant=%d", cnc_ini_td_trigger_persistant(rxxxx));
    /* All four cells hold the same prod allocation: free it once. */
    if (CellTriggers[cells4[0]]) {
        delete CellTriggers[cells4[0]];
    }
    if (cnc_ini_td_cell_trigger(cells4[0])) {
        cnc_ini_td_destroy_trigger(cnc_ini_td_cell_trigger(cells4[0]));
    }
    delete xxxx;
    cnc_ini_td_destroy_trigger(rxxxx);
    check_counters("scb13eb");
}

/* ---- Write flow -------------------------------------------------------- */

static void test_write(void)
{
    reset_both();
    add_file_both("TEST.INI", "[Basic]\r\nIntro=OLD.VQA\r\nPlayer=OldGuy\r\n");
    Scenario = 3;
    cnc_ini_td_set_scenario(3);
    ScenPlayer = SCEN_PLAYER_GDI;
    cnc_ini_td_set_scen_player(SCEN_PLAYER_GDI);
    BuildLevel = 5;
    cnc_ini_td_set_build_level(5);
    CarryOverPercent = 128;
    cnc_ini_td_set_carry_over_percent(128);
    CarryOverCap = 1000;
    cnc_ini_td_set_carry_over_cap(1000);
    TransitTheme = THEME_AIRSTRIKE;
    cnc_ini_td_set_transit_theme(THEME_AIRSTRIKE);
    strcpy(CNC_Ini_ThemeBaseName, "AIRSTRIKE");
    cnc_ini_td_set_theme_base_name("AIRSTRIKE");
    strcpy(IntroMovie, "INTRO.VQA");
    strcpy(BriefMovie, "BRIEF.VQA");
    strcpy(WinMovie, "WIN.VQA");
    strcpy(WinMovie2, "WIN2.VQA");
    strcpy(WinMovie3, "WIN3.VQA");
    strcpy(WinMovie4, "WIN4.VQA");
    strcpy(LoseMovie, "LOSE.VQA");
    strcpy(ActionMovie, "ACTION.VQA");
    cnc_ini_td_set_movie(0, "INTRO.VQA");
    cnc_ini_td_set_movie(1, "BRIEF.VQA");
    cnc_ini_td_set_movie(2, "WIN.VQA");
    cnc_ini_td_set_movie(3, "WIN2.VQA");
    cnc_ini_td_set_movie(4, "WIN3.VQA");
    cnc_ini_td_set_movie(5, "WIN4.VQA");
    cnc_ini_td_set_movie(6, "LOSE.VQA");
    cnc_ini_td_set_movie(7, "ACTION.VQA");
    PlayerPtr = &CNC_Ini_Houses[HOUSE_GOOD];
    cnc_ini_td_set_player_house(HOUSE_GOOD);
    char root_cpp[] = "TEST";
    char root_rs[] = "TEST";
    Write_Scenario_Ini(root_cpp);
    cnc_ini_td_write_scenario_ini(root_rs);
    check_file_both("TEST.INI", "write");
    check_file_both("MASTER.INI", "write");
    check_counters("write");
}

static void test_read_multiplayer(bool bases, bool ctf, const char *what)
{
    reset_both();
    add_file_both("TEST.INI", kScenarioIni);
    CNC_Ini_RandomState = 60606;
    cnc_ini_td_set_random_state(60606);
    Scenario = 1;
    cnc_ini_td_set_scenario(1);
    GameToPlay = GAME_MODEM;
    cnc_ini_td_set_game_to_play(GAME_MODEM);
    ScenPlayer = SCEN_PLAYER_MPLAYER;
    cnc_ini_td_set_scen_player(SCEN_PLAYER_MPLAYER);
    MPlayerMax = 2;
    MPlayerCount = 2;
    MPlayerUnitCount = 6;
    MPlayerBases = bases ? 1 : 0;
    MPlayerGoodies = 1;
    BuildLevel = 5;
    Special.IsCaptureTheFlag = ctf;
    Waypoint[0] = XY(10, 10);
    Waypoint[1] = XY(50, 50);
    CNC_Ini_Houses[HOUSE_MULTI1].IsHuman = true;
    CNC_Ini_Houses[HOUSE_MULTI1].ActLike = HOUSE_GOOD;
    CNC_Ini_Houses[HOUSE_MULTI1].StartLocationOverride = 0;
    CNC_Ini_Houses[HOUSE_MULTI1 + 1].IsHuman = false;
    CNC_Ini_Houses[HOUSE_MULTI1 + 1].ActLike = HOUSE_BAD;
    CNC_Ini_Houses[HOUSE_MULTI1 + 1].StartLocationOverride = 1;
    RunningAsDLL = true;
    cnc_ini_td_set_running_as_dll(1);
    cnc_ini_td_set_mplayer_max(2);
    cnc_ini_td_set_mplayer_count(2);
    cnc_ini_td_set_mplayer_unit_count(6);
    cnc_ini_td_set_mplayer_bases(bases ? 1 : 0);
    cnc_ini_td_set_mplayer_goodies(1);
    cnc_ini_td_set_build_level(5);
    cnc_ini_td_set_special(ctf ? 8 : 0);
    cnc_ini_td_set_waypoint(0, XY(10, 10));
    cnc_ini_td_set_waypoint(1, XY(50, 50));
    cnc_ini_td_house_set(HOUSE_MULTI1, 0, 1);
    cnc_ini_td_house_set(HOUSE_MULTI1, 3, HOUSE_GOOD);
    cnc_ini_td_house_set(HOUSE_MULTI1, 7, 0);
    cnc_ini_td_house_set(HOUSE_MULTI1 + 1, 0, 0);
    cnc_ini_td_house_set(HOUSE_MULTI1 + 1, 3, HOUSE_BAD);
    cnc_ini_td_house_set(HOUSE_MULTI1 + 1, 7, 1);
    /* Heap lengths comfortably above counts: Reserve_* must not delete
       (the stub heaps do not unregister on delete, so a full heap would
       double-free the round-robin entry; Reserve_* itself is pinned in
       parity.rs). */
    Units.CNC_Length = 64;
    Infantry.CNC_Length = 64;
    cnc_ini_td_set_heap_length(1, 64);
    cnc_ini_td_set_heap_length(2, 64);
    char root_cpp[] = "TEST";
    char root_rs[] = "TEST";
    int a = Read_Scenario_Ini(root_cpp, true);
    int b = cnc_ini_td_read_scenario_ini(root_rs, 1);
    CHECK(a == b && a == 1, "%s ret cpp=%d rs=%d", what, a, b);
    check_created_logs(what);
    check_house(HOUSE_MULTI1, what);
    check_house(HOUSE_MULTI1 + 1, what);
    check_scenario_state(what);
    check_counters(what);
}

int main(void)
{
    setvbuf(stdout, NULL, _IONBF, 0);
test_scalars();
test_profile();
test_set_scenario_name();
test_scan_place();
    run_read_case("", true, true, 0, "read-fresh-bin");
    run_read_case("", false, true, 0, "read-nofresh");
    run_read_case("", true, false, 0, "read-fresh-nobin");
    run_read_case("", true, true, 1, "read-file");
    run_read_case("", true, false, 1, "read-file-nobin");
    run_read_case("", true, true, 2, "read-movies");
run_read_case("scb07ea", true, true, 0, "read-scb07ea");
    run_read_case("scb10eb", true, true, 0, "read-scb10eb");
test_read_missing();
test_read_fixups();
test_write();
test_read_multiplayer(true, false, "mp-bases");
    test_read_multiplayer(false, true, "mp-nobases-ctf");
    test_read_multiplayer(false, false, "mp-nobases");
    printf("ini_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
