// Differential test: `FootClass` pathfinding from TIBERIANDAWN/FINDPATH.CPP
// vs the cpp2rust translation (64x64 map).
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/findpath_td/`; the Rust side is `rust/cnc_findpath_td_td`.
// Both are driven with the same foot coordinate/team, can-enter table,
// risk/owner, GameToPlay, threat table and TD debug-draw state, and every
// observable -- the final move list, the PathType fields, the overlap
// bits, the bench/path counters and the debug-draw recorders (put-pixel,
// fancy text, fat pixels, key waits, logic-page switches, redraw flags)
// -- is compared field by field.
//
// What is worth pinning, read off the shipped TD unit:
//
//   * Point_Relative_To_Line is the shipped cross-product sign test;
//   * Register_Cell truncates on overlap (immediate backtrack pops one
//     command, a repeated overlap cell rewinds cost and length);
//   * Find_Path walks the straight line, follows both edges around a
//     blockage and takes the shorter, escalates threat stages (and
//     retries from the top) when the destination cell itself is blocked,
//     stops at an impassable destination, and honours maxlen;
//   * Optimize_Moves packs EMPTY slots out and recomputes cost;
//   * Safety_Point scans the ring at each distance for the first cell
//     that cannot be entered;
//   * Passable_Cell maps MoveType to the shipped cost table and applies
//     the threat test only when GameToPlay is GAME_NORMAL beyond
//     THREAT_THRESHOLD cells from DestLocation;
//   * Debug_Draw_Map is gated on Debug_Find_Path && DrawPath, waits for a
//     key when pausing, draws the 64x64 can-enter grid and restores the
//     logic page; Debug_Draw_Path walks the command list pixel by pixel.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/findpath_td -isystem cpp/win32shim \
//     cpp/harness/findpath_td_diff.cpp cpp/extracted/findpath_td/findpath_td.cpp \
//     cpp/extracted/findpath_td/findpathstub.cpp \
//     rust/target/release/libcnc_findpath_td_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_findpath_td_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "findpath_td.h"

extern "C" {
void cnc_findpath_td_reset_world(void);
int cnc_findpath_td_bench_begins(void);
int cnc_findpath_td_bench_ends(void);
int32_t cnc_findpath_td_path_count(void);
void cnc_findpath_td_set_path_count(int32_t value);
void cnc_findpath_td_set_default_move(int value);
void cnc_findpath_td_set_use_can_enter_table(int value);
void cnc_findpath_td_set_can_enter(int cell, int value);
void cnc_findpath_td_set_risk_value(int value);
void cnc_findpath_td_set_owner_value(int value);
void cnc_findpath_td_set_use_threat_table(int value);
void cnc_findpath_td_set_default_threat(int value);
void cnc_findpath_td_set_threat(int cell, int value);
void cnc_findpath_td_set_session_type(int value);
void cnc_findpath_td_set_selected_value(int value);
void cnc_findpath_td_set_debug_find_path(int value);
void cnc_findpath_td_set_key_num_value(int value);
void cnc_findpath_td_set_game_to_play(int value);
int cnc_findpath_td_game_to_play(void);
int cnc_findpath_td_put_pixel_calls(void);
int cnc_findpath_td_last_put_pixel_x(void);
int cnc_findpath_td_last_put_pixel_y(void);
int cnc_findpath_td_last_put_pixel_color(void);
int cnc_findpath_td_clear_calls(void);
int cnc_findpath_td_fat_put_pixel_calls(void);
int cnc_findpath_td_last_fat_color(void);
int cnc_findpath_td_fancy_calls(void);
int cnc_findpath_td_last_fancy_flags(void);
int cnc_findpath_td_get_key_num_calls(void);
int cnc_findpath_td_set_logic_page_calls(void);
int cnc_findpath_td_flag_redraw_calls(void);
int cnc_findpath_td_logic_page_is_visible(void);
int cnc_findpath_td_logic_page_is_seen(void);
void cnc_findpath_td_foot_set_special(void *pointer, int show_path);
void cnc_findpath_td_debug_draw_map(void *foot, const char *txt, int start, int dest, int pause);
void cnc_findpath_td_debug_draw_path(void *foot, void *path);
void *cnc_findpath_td_new_foot(void);
void cnc_findpath_td_destroy_foot(void *pointer);
void cnc_findpath_td_foot_set_coord(void *pointer, unsigned int coord);
void cnc_findpath_td_foot_set_team(void *pointer, int present, int round_about, int risk);
void *cnc_findpath_td_new_path_type(void);
void cnc_findpath_td_destroy_path_type(void *pointer);
signed char *cnc_findpath_td_new_command_buffer(int length);
uint32_t *cnc_findpath_td_new_overlap_buffer(void);
void cnc_findpath_td_path_set(void *pointer, int field, long long value, void *ptr);
long long cnc_findpath_td_path_get(const void *pointer, int field);
int cnc_findpath_td_path_command(const void *pointer, int index);
void cnc_findpath_td_path_set_command(void *pointer, int index, int value);
uint32_t cnc_findpath_td_path_overlap(const void *pointer, int index);
void cnc_findpath_td_path_set_overlap(void *pointer, int index, uint32_t value);
int cnc_findpath_td_point_relative_to_line(int x, int z, int x1, int z1, int x2, int z2);
int cnc_findpath_td_cell_x(int cell);
int cnc_findpath_td_cell_y(int cell);
unsigned int cnc_findpath_td_cell_coord(int cell);
int cnc_findpath_td_coord_cell(unsigned int coord);
int cnc_findpath_td_adjacent_cell(int cell, int dir);
int cnc_findpath_td_direction_cell(int a, int b);
int cnc_findpath_td_dir_facing(int dir);
int cnc_findpath_td_distance_coord(unsigned int a, unsigned int b);
void *cnc_findpath_td_find_path(void *foot, int dest, signed char *moves, int maxlen, int threshold);
int cnc_findpath_td_unravel_loop(void *foot, void *path, short *cell, signed char *dir, int sx, int sy, int dx, int dy, int threshold);
int cnc_findpath_td_register_cell(void *foot, void *path, int cell, int dir, int cost, int threshold);
int cnc_findpath_td_follow_edge(void *foot, int start, int target, void *path, int search, int olddir, int threat, int threat_stage, int max_cells, int threshold);
int cnc_findpath_td_optimize_moves(void *foot, void *path, int threshold);
int cnc_findpath_td_safety_point(void *foot, int src, int dst, int start, int max);
int cnc_findpath_td_passable_cell(void *foot, int cell, int face, int threat, int threshold);
int cnc_findpath_td_can_enter_cell(const void *foot, int cell, int from);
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

static CELL XY(int x, int y) { return ((CELL)(x + y * MAP_CELL_W)); }

/* The recorder state, applied identically to both sides. */
struct World {
    int default_move;
    bool use_table;
    int blocked[64];      /* cells answered MOVE_NO via the table */
    int nblocked;
    int risk;
    int owner;
    bool use_threat;
    int default_threat;
    int threat_cell;
    int threat_value;
    int session_type;
    int selected;
    bool debug_find_path;
    int key_num;
    bool special_show;
};

static void apply_world_cpp(const World &w)
{
    CNC_Findpath_BenchBegins = 0;
    CNC_Findpath_BenchEnds = 0;
    PathCount = 0;
    memset(CNC_Findpath_CanEnterTable, 0, sizeof(CNC_Findpath_CanEnterTable));
    CNC_Findpath_UseCanEnterTable = w.use_table;
    CNC_Findpath_DefaultMove = (MoveType)w.default_move;
    CNC_Findpath_RiskValue = w.risk;
    CNC_Findpath_OwnerValue = (HousesType)w.owner;
    memset(CNC_Findpath_ThreatTable, 0, sizeof(CNC_Findpath_ThreatTable));
    CNC_Findpath_UseThreatTable = w.use_threat;
    CNC_Findpath_DefaultThreat = w.default_threat;
    if (w.threat_cell >= 0) {
        CNC_Findpath_ThreatTable[w.threat_cell] = w.threat_value;
    }
    Session.Type = (GameType)w.session_type;
    CNC_Findpath_SelectedValue = w.selected;
    CNC_Findpath_SetDebugFindPath(w.debug_find_path);
    CNC_Findpath_KeyNumValue = w.key_num;
    GameToPlay = (GameType)w.session_type;
    CNC_Findpath_PutPixelCalls = 0;
    CNC_Findpath_LastPutPixelX = 0;
    CNC_Findpath_LastPutPixelY = 0;
    CNC_Findpath_LastPutPixelColor = 0;
    CNC_Findpath_ClearCalls = 0;
    CNC_Findpath_FatPutPixelCalls = 0;
    CNC_Findpath_LastFatColor = 0;
    CNC_Findpath_FancyCalls = 0;
    CNC_Findpath_LastFancyFlags = 0;
    CNC_Findpath_GetKeyNumCalls = 0;
    CNC_Findpath_SetLogicPageCalls = 0;
    CNC_Findpath_FlagRedrawCalls = 0;
    LogicPagePtr = &VisiblePage;
    for (int i = 0; i < w.nblocked; i++) {
        CNC_Findpath_CanEnterTable[(unsigned short)w.blocked[i]] = MOVE_NO;
    }
}

static void apply_world_rs(const World &w)
{
    cnc_findpath_td_reset_world();
    cnc_findpath_td_set_use_can_enter_table(w.use_table ? 1 : 0);
    cnc_findpath_td_set_default_move(w.default_move);
    cnc_findpath_td_set_risk_value(w.risk);
    cnc_findpath_td_set_owner_value(w.owner);
    cnc_findpath_td_set_use_threat_table(w.use_threat ? 1 : 0);
    cnc_findpath_td_set_default_threat(w.default_threat);
    if (w.threat_cell >= 0) {
        cnc_findpath_td_set_threat(w.threat_cell, w.threat_value);
    }
    cnc_findpath_td_set_session_type(w.session_type);
    cnc_findpath_td_set_selected_value(w.selected);
    cnc_findpath_td_set_debug_find_path(w.debug_find_path ? 1 : 0);
    cnc_findpath_td_set_key_num_value(w.key_num);
    cnc_findpath_td_set_game_to_play(w.session_type);
    for (int i = 0; i < w.nblocked; i++) {
        cnc_findpath_td_set_can_enter(w.blocked[i], MOVE_NO);
    }
}

static World open_world(void)
{
    World w;
    memset(&w, 0, sizeof(w));
    w.default_move = MOVE_OK;
    w.owner = HOUSE_GOOD;
    w.threat_cell = -1;
    w.session_type = GAME_NORMAL;
    return w;
}

static void check_counters(const char *what)
{
    CHECK(CNC_Findpath_BenchBegins == cnc_findpath_td_bench_begins(),
          "%s bench begins cpp=%d rs=%d", what, CNC_Findpath_BenchBegins, cnc_findpath_td_bench_begins());
    CHECK(CNC_Findpath_BenchEnds == cnc_findpath_td_bench_ends(),
          "%s bench ends cpp=%d rs=%d", what, CNC_Findpath_BenchEnds, cnc_findpath_td_bench_ends());
    CHECK(PathCount == cnc_findpath_td_path_count(),
          "%s pathcount cpp=%d rs=%d", what, (int)PathCount, (int)cnc_findpath_td_path_count());
    CHECK(CNC_Findpath_PutPixelCalls == cnc_findpath_td_put_pixel_calls(),
          "%s putpixel cpp=%d rs=%d", what, CNC_Findpath_PutPixelCalls, cnc_findpath_td_put_pixel_calls());
    CHECK(CNC_Findpath_LastPutPixelX == cnc_findpath_td_last_put_pixel_x(),
          "%s putx cpp=%d rs=%d", what, CNC_Findpath_LastPutPixelX, cnc_findpath_td_last_put_pixel_x());
    CHECK(CNC_Findpath_LastPutPixelY == cnc_findpath_td_last_put_pixel_y(),
          "%s puty cpp=%d rs=%d", what, CNC_Findpath_LastPutPixelY, cnc_findpath_td_last_put_pixel_y());
    CHECK(CNC_Findpath_LastPutPixelColor == cnc_findpath_td_last_put_pixel_color(),
          "%s putcolor cpp=%d rs=%d", what, CNC_Findpath_LastPutPixelColor, cnc_findpath_td_last_put_pixel_color());
    CHECK(CNC_Findpath_ClearCalls == cnc_findpath_td_clear_calls(),
          "%s clear cpp=%d rs=%d", what, CNC_Findpath_ClearCalls, cnc_findpath_td_clear_calls());
    CHECK(CNC_Findpath_FatPutPixelCalls == cnc_findpath_td_fat_put_pixel_calls(),
          "%s fat cpp=%d rs=%d", what, CNC_Findpath_FatPutPixelCalls, cnc_findpath_td_fat_put_pixel_calls());
    CHECK(CNC_Findpath_LastFatColor == cnc_findpath_td_last_fat_color(),
          "%s fatcolor cpp=%d rs=%d", what, CNC_Findpath_LastFatColor, cnc_findpath_td_last_fat_color());
    CHECK(CNC_Findpath_FancyCalls == cnc_findpath_td_fancy_calls(),
          "%s fancy cpp=%d rs=%d", what, CNC_Findpath_FancyCalls, cnc_findpath_td_fancy_calls());
    CHECK(CNC_Findpath_LastFancyFlags == cnc_findpath_td_last_fancy_flags(),
          "%s fancyflags cpp=%d rs=%d", what, CNC_Findpath_LastFancyFlags, cnc_findpath_td_last_fancy_flags());
    CHECK(CNC_Findpath_GetKeyNumCalls == cnc_findpath_td_get_key_num_calls(),
          "%s keynum cpp=%d rs=%d", what, CNC_Findpath_GetKeyNumCalls, cnc_findpath_td_get_key_num_calls());
    CHECK(CNC_Findpath_SetLogicPageCalls == cnc_findpath_td_set_logic_page_calls(),
          "%s logicpage cpp=%d rs=%d", what, CNC_Findpath_SetLogicPageCalls, cnc_findpath_td_set_logic_page_calls());
    CHECK(CNC_Findpath_FlagRedrawCalls == cnc_findpath_td_flag_redraw_calls(),
          "%s flagredraw cpp=%d rs=%d", what, CNC_Findpath_FlagRedrawCalls, cnc_findpath_td_flag_redraw_calls());
    CHECK((LogicPagePtr == &VisiblePage) == (cnc_findpath_td_logic_page_is_visible() != 0),
          "%s logic-visible cpp=%d rs=%d", what, (int)(LogicPagePtr == &VisiblePage), cnc_findpath_td_logic_page_is_visible());
    CHECK((LogicPagePtr == &SeenBuff) == (cnc_findpath_td_logic_page_is_seen() != 0),
          "%s logic-seen cpp=%d rs=%d", what, (int)(LogicPagePtr == &SeenBuff), cnc_findpath_td_logic_page_is_seen());
    CHECK(GameToPlay == (GameType)cnc_findpath_td_game_to_play(),
          "%s gametoplay cpp=%d rs=%d", what, (int)GameToPlay, cnc_findpath_td_game_to_play());
}

/* ---- scalar helpers ---------------------------------------------------- */

static void test_scalars(void)
{
    for (int x = 0; x < 64; x += 17) {
        for (int y = 0; y < 64; y += 19) {
            CELL c = XY(x, y);
            CHECK(Cell_X(c) == cnc_findpath_td_cell_x(c), "cell_x %d", (int)c);
            CHECK(Cell_Y(c) == cnc_findpath_td_cell_y(c), "cell_y %d", (int)c);
            CHECK((int)Cell_Coord(c) == (int)cnc_findpath_td_cell_coord(c), "cell_coord %d", (int)c);
            CHECK((int)Coord_Cell(Cell_Coord(c)) == cnc_findpath_td_coord_cell(Cell_Coord(c)),
                  "coord_cell roundtrip %d", (int)c);
        }
    }
    for (int d = 0; d < 8; d++) {
        CELL base = XY(32, 32);
        CHECK((int)Adjacent_Cell(base, (FacingType)d) == cnc_findpath_td_adjacent_cell(base, d),
              "adjacent %d", d);
    }
    for (int dir = 0; dir < 256; dir++) {
        CHECK((int)Dir_Facing((DirType)dir) == cnc_findpath_td_dir_facing(dir), "dir_facing %d", dir);
    }
    static const int pts[][2] = {{0,0},{3,1},{1,3},{5,5},{9,2},{2,9},{7,0},{0,7},{4,4},{6,3}};
    for (unsigned i = 0; i < sizeof(pts)/sizeof(pts[0]); i++) {
        for (unsigned j = 0; j < sizeof(pts)/sizeof(pts[0]); j++) {
            CELL a = XY(pts[i][0] + 20, pts[i][1] + 20);
            CELL b = XY(pts[j][0] + 20, pts[j][1] + 20);
            CHECK((int)Direction(a, b) == cnc_findpath_td_direction_cell(a, b),
                  "direction (%d,%d)->(%d,%d)", pts[i][0], pts[i][1], pts[j][0], pts[j][1]);
        }
    }
    CHECK(Distance(Cell_Coord(XY(0,0)), Cell_Coord(XY(3,4))) ==
          cnc_findpath_td_distance_coord(Cell_Coord(XY(0,0)), Cell_Coord(XY(3,4))),
          "distance diag");
    /* Point_Relative_To_Line sign sweep. */
    for (int x = -2; x <= 8; x++) {
        for (int z = -2; z <= 8; z++) {
            int cpp = Point_Relative_To_Line(x, z, 1, 2, 6, 5);
            int rs = cnc_findpath_td_point_relative_to_line(x, z, 1, 2, 6, 5);
            CHECK(cpp == rs, "point_rel (%d,%d) cpp=%d rs=%d", x, z, cpp, rs);
        }
    }
}

/* ---- Passable_Cell ----------------------------------------------------- */

static void run_passable(World &w, CELL footcell, CELL cell, int threat, int threshold, const char *what)
{
    apply_world_cpp(w);
    apply_world_rs(w);
    FootClass foot;
    foot.Coord = Cell_Coord(footcell);
    void *rfoot = cnc_findpath_td_new_foot();
    cnc_findpath_td_foot_set_coord(rfoot, Cell_Coord(footcell));
    int cpp = foot.Passable_Cell(cell, FACING_E, threat, (MoveType)threshold);
    int rs = cnc_findpath_td_passable_cell(rfoot, cell, FACING_E, threat, threshold);
    CHECK(cpp == rs, "%s passable cell=%d threat=%d thr=%d cpp=%d rs=%d", what, (int)cell, threat, threshold, cpp, rs);
    cnc_findpath_td_destroy_foot(rfoot);
}

static void test_passable(void)
{
    World w = open_world();
    static const int moves[] = {MOVE_OK, MOVE_CLOAK, MOVE_MOVING_BLOCK, MOVE_DESTROYABLE, MOVE_TEMP, MOVE_NO};
    for (unsigned i = 0; i < sizeof(moves)/sizeof(moves[0]); i++) {
        w.default_move = moves[i];
        run_passable(w, XY(10,10), XY(11,10), -1, MOVE_OK, "near");
        run_passable(w, XY(10,10), XY(11,10), -1, MOVE_NO, "near-nothr");
        run_passable(w, XY(10,10), XY(60,60), -1, MOVE_OK, "far");
    }
    /* Threat gate: far cell, GAME_NORMAL, threat table above threshold. */
    w = open_world();
    w.use_threat = true;
    w.threat_cell = XY(60,60);
    w.threat_value = 9;
    run_passable(w, XY(10,10), XY(60,60), 5, MOVE_OK, "threat-block");
    run_passable(w, XY(10,10), XY(60,60), -1, MOVE_OK, "threat-off");
    w.session_type = GAME_MODEM;
    run_passable(w, XY(10,10), XY(60,60), 5, MOVE_OK, "threat-modem");
    /* Near cell (within THREAT_THRESHOLD) ignores threat. */
    w = open_world();
    w.use_threat = true;
    w.threat_cell = XY(12,10);
    w.threat_value = 9;
    run_passable(w, XY(10,10), XY(12,10), 5, MOVE_OK, "threat-near");
}

/* ---- Safety_Point ------------------------------------------------------ */

static void run_safety(World &w, CELL src, CELL dst, int start, int max, const char *what)
{
    apply_world_cpp(w);
    apply_world_rs(w);
    FootClass foot;
    void *rfoot = cnc_findpath_td_new_foot();
    int cpp = foot.Safety_Point(src, dst, start, max);
    int rs = cnc_findpath_td_safety_point(rfoot, src, dst, start, max);
    CHECK(cpp == rs, "%s safety cpp=%d rs=%d", what, (int)cpp, rs);
    cnc_findpath_td_destroy_foot(rfoot);
}

static void test_safety(void)
{
    World w = open_world();
    run_safety(w, XY(20,20), XY(30,20), 1, 6, "open");
    /* Block the cell due west of dst at distance 2 (dir from dst is
       opposite the src->dst facing, minus 1): ring scan must find it. */
    w = open_world();
    w.use_table = true;
    w.blocked[w.nblocked++] = XY(28,21);
    w.blocked[w.nblocked++] = XY(29,22);
    run_safety(w, XY(20,20), XY(30,20), 1, 6, "blocked-ring");
    run_safety(w, XY(20,20), XY(30,20), 3, 6, "blocked-ring-late");
}

/* ---- Register_Cell / Optimize_Moves ------------------------------------ */

struct PathFixture {
    PathType cpp;
    FacingType cpp_cmd[64];
    uint32_t cpp_overlap[128];
    void *rs;
    FacingType *rs_cmd;
    uint32_t *rs_overlap;
    PathFixture(CELL start) : rs(0), rs_cmd(0), rs_overlap(0)
    {
        memset(&cpp, 0, sizeof(cpp));
        memset(cpp_cmd, 0, sizeof(cpp_cmd));
        memset(cpp_overlap, 0, sizeof(cpp_overlap));
        cpp.Start = start;
        cpp.Command = cpp_cmd;
        cpp.Overlap = cpp_overlap;
        cpp.LastOverlap = -1;
        cpp.LastFixup = -1;
        rs = cnc_findpath_td_new_path_type();
        rs_cmd = (FacingType*)cnc_findpath_td_new_command_buffer(64);
        rs_overlap = (uint32_t*)cnc_findpath_td_new_overlap_buffer();
        cnc_findpath_td_path_set(rs, 0, start, 0);
        cnc_findpath_td_path_set(rs, 3, 0, rs_cmd);
        cnc_findpath_td_path_set(rs, 4, 0, rs_overlap);
        cnc_findpath_td_path_set(rs, 5, -1, 0);
        cnc_findpath_td_path_set(rs, 6, -1, 0);
    }
    void check(const char *what)
    {
        CHECK(cpp.Start == cnc_findpath_td_path_get(rs, 0), "%s start cpp=%d rs=%lld", what, (int)cpp.Start, cnc_findpath_td_path_get(rs, 0));
        CHECK(cpp.Cost == cnc_findpath_td_path_get(rs, 1), "%s cost cpp=%d rs=%lld", what, cpp.Cost, cnc_findpath_td_path_get(rs, 1));
        CHECK(cpp.Length == cnc_findpath_td_path_get(rs, 2), "%s len cpp=%d rs=%lld", what, cpp.Length, cnc_findpath_td_path_get(rs, 2));
        CHECK(cpp.LastOverlap == cnc_findpath_td_path_get(rs, 5), "%s lastoverlap cpp=%d rs=%lld", what, (int)cpp.LastOverlap, cnc_findpath_td_path_get(rs, 5));
        CHECK(cpp.LastFixup == cnc_findpath_td_path_get(rs, 6), "%s lastfixup cpp=%d rs=%lld", what, (int)cpp.LastFixup, cnc_findpath_td_path_get(rs, 6));
        for (int i = 0; i < 64; i++) {
            CHECK((int)cpp_cmd[i] == cnc_findpath_td_path_command(rs, i),
                  "%s cmd[%d] cpp=%d rs=%d", what, i, (int)cpp_cmd[i], cnc_findpath_td_path_command(rs, i));
        }
        for (int i = 0; i < 128; i++) {
            if (cpp_overlap[i] != cnc_findpath_td_path_overlap(rs, i)) {
                CHECK(false, "%s overlap[%d] cpp=%u rs=%u", what, i, (unsigned)cpp_overlap[i], (unsigned)cnc_findpath_td_path_overlap(rs, i));
                break;
            }
        }
    }
};

static void test_register_optimize(void)
{
    World w = open_world();
    apply_world_cpp(w);
    apply_world_rs(w);
    FootClass foot;
    void *rfoot = cnc_findpath_td_new_foot();

    /* Straight east run then an immediate backtrack west: the west
       register pops the east command. */
    PathFixture fx(XY(10,10));
    fx.cpp.Overlap[XY(10,10) >> 5] |= (1UL << (XY(10,10) & 31));
    cnc_findpath_td_path_set_overlap(fx.rs, XY(10,10) >> 5, 1UL << (XY(10,10) & 31));
    static const struct { CELL cell; FacingType dir; int cost; } seq[] = {
        {XY(11,10), FACING_E, 1}, {XY(12,10), FACING_E, 1}, {XY(11,10), FACING_W, 1},
        {XY(12,10), FACING_E, 1}, {XY(12,11), FACING_S, 3},
    };
    for (unsigned i = 0; i < sizeof(seq)/sizeof(seq[0]); i++) {
        bool a = foot.Register_Cell(&fx.cpp, seq[i].cell, seq[i].dir, seq[i].cost, MOVE_OK);
        int b = cnc_findpath_td_register_cell(rfoot, fx.rs, seq[i].cell, seq[i].dir, seq[i].cost, MOVE_OK);
        CHECK((int)a == b, "register step %u cpp=%d rs=%d", i, (int)a, b);
        fx.check("register-seq");
    }
    int a = foot.Optimize_Moves(&fx.cpp, MOVE_OK);
    int b = cnc_findpath_td_optimize_moves(rfoot, fx.rs, MOVE_OK);
    CHECK(a == b, "optimize ret cpp=%d rs=%d", a, b);
    fx.check("register-optimize");

    /* Backtracking pair E then W packs to nothing. */
    PathFixture fy(XY(20,20));
    fy.cpp_cmd[0] = FACING_E; fy.cpp_cmd[1] = FACING_W; fy.cpp_cmd[2] = FACING_NONE;
    fy.cpp.Length = 2;
    cnc_findpath_td_path_set_command(fy.rs, 0, FACING_E);
    cnc_findpath_td_path_set_command(fy.rs, 1, FACING_W);
    cnc_findpath_td_path_set_command(fy.rs, 2, FACING_NONE);
    cnc_findpath_td_path_set(fy.rs, 2, 2, 0);
    a = foot.Optimize_Moves(&fy.cpp, MOVE_OK);
    b = cnc_findpath_td_optimize_moves(rfoot, fy.rs, MOVE_OK);
    CHECK(a == b, "optimize-backtrack ret cpp=%d rs=%d", a, b);
    fy.check("optimize-backtrack");

    cnc_findpath_td_destroy_foot(rfoot);
}

/* ---- Follow_Edge ------------------------------------------------------- */

static void run_follow(World &w, CELL start, CELL target, FacingType search, FacingType olddir, const char *what)
{
    apply_world_cpp(w);
    apply_world_rs(w);
    FootClass foot;
    void *rfoot = cnc_findpath_td_new_foot();

    PathFixture fx(start);
    fx.cpp.Overlap[start >> 5] |= (1UL << (start & 31));
    cnc_findpath_td_path_set_overlap(fx.rs, start >> 5, 1UL << (start & 31));

    bool a = foot.Follow_Edge(start, target, &fx.cpp, search, olddir, -1, 0, 300, MOVE_OK);
    int b = cnc_findpath_td_follow_edge(rfoot, start, target, fx.rs, search, olddir, -1, 0, 300, MOVE_OK);
    CHECK((int)a == b, "%s follow cpp=%d rs=%d", what, (int)a, b);
    fx.check(what);
    cnc_findpath_td_destroy_foot(rfoot);
}

static void test_follow(void)
{
    /* Vertical wall at x=15, y=8..16; start west of it heading east,
       target just east of the wall. */
    World w = open_world();
    w.use_table = true;
    for (int y = 8; y <= 16; y++) w.blocked[w.nblocked++] = XY(15, y);
    run_follow(w, XY(14,12), XY(16,12), (FacingType)1, FACING_E, "follow-clock");
    run_follow(w, XY(14,12), XY(16,12), (FacingType)-1, FACING_E, "follow-counterclock");
    /* No wall: edge follow still walks to the target. */
    World open = open_world();
    run_follow(open, XY(14,12), XY(16,12), (FacingType)1, FACING_E, "follow-open");
}

/* ---- Find_Path --------------------------------------------------------- */

static void run_findpath(World &w, CELL footcell, bool team_present, bool roundabout, int team_risk,
                         CELL dest, int maxlen, int threshold, const char *what)
{
    apply_world_cpp(w);
    apply_world_rs(w);

    FootClass foot;
    foot.Coord = Cell_Coord(footcell);
    TeamTypeClass tt;
    tt.IsRoundAbout = roundabout;
    TeamClass team;
    team.Class = &tt;
    team.Risk = team_risk;
    foot.Team = team_present ? &team : NULL;
    foot.Special.IsShowPath = w.special_show;

    void *rfoot = cnc_findpath_td_new_foot();
    cnc_findpath_td_foot_set_coord(rfoot, Cell_Coord(footcell));
    cnc_findpath_td_foot_set_team(rfoot, team_present ? 1 : 0, roundabout ? 1 : 0, team_risk);
    cnc_findpath_td_foot_set_special(rfoot, w.special_show ? 1 : 0);

    static FacingType cpp_moves[512];
    memset(cpp_moves, 0, sizeof(cpp_moves));
    FacingType *rs_moves = (FacingType*)cnc_findpath_td_new_command_buffer(512);
    memset(rs_moves, 0, 512 * sizeof(FacingType));

    PathType *a = foot.Find_Path(dest, cpp_moves, maxlen, (MoveType)threshold);
    void *b = cnc_findpath_td_find_path(rfoot, dest, (signed char*)rs_moves, maxlen, threshold);

    CHECK((a == NULL) == (b == NULL), "%s nullmatch cpp=%p rs=%p", what, (void*)a, b);
    if (a && b) {
        CHECK(a->Start == cnc_findpath_td_path_get(b, 0), "%s start cpp=%d rs=%lld", what, (int)a->Start, cnc_findpath_td_path_get(b, 0));
        CHECK(a->Cost == cnc_findpath_td_path_get(b, 1), "%s cost cpp=%d rs=%lld", what, a->Cost, cnc_findpath_td_path_get(b, 1));
        CHECK(a->Length == cnc_findpath_td_path_get(b, 2), "%s len cpp=%d rs=%lld", what, a->Length, cnc_findpath_td_path_get(b, 2));
        CHECK(a->LastOverlap == cnc_findpath_td_path_get(b, 5), "%s lastoverlap cpp=%d rs=%lld", what, (int)a->LastOverlap, cnc_findpath_td_path_get(b, 5));
        CHECK(a->LastFixup == cnc_findpath_td_path_get(b, 6), "%s lastfixup cpp=%d rs=%lld", what, (int)a->LastFixup, cnc_findpath_td_path_get(b, 6));
        for (int i = 0; i < 512; i++) {
            CHECK((int)cpp_moves[i] == (int)rs_moves[i], "%s moves[%d] cpp=%d rs=%d", what, i, (int)cpp_moves[i], (int)rs_moves[i]);
            if ((int)cpp_moves[i] != (int)rs_moves[i]) break;
        }
    }
    check_counters(what);
    cnc_findpath_td_destroy_foot(rfoot);
}

static void test_findpath(void)
{
    World w = open_world();
    run_findpath(w, XY(10,10), false, false, 0, XY(15,10), 64, MOVE_OK, "east");
    run_findpath(w, XY(10,10), false, false, 0, XY(13,13), 64, MOVE_OK, "diag-se");
    run_findpath(w, XY(10,10), false, false, 0, XY(10,6), 64, MOVE_OK, "north");
    run_findpath(w, XY(10,10), false, false, 0, XY(10,10), 64, MOVE_OK, "same-cell");
    run_findpath(w, XY(10,10), false, false, 0, XY(15,10), 3, MOVE_OK, "maxlen-3");
    run_findpath(w, XY(10,10), false, false, 0, XY(15,10), 1, MOVE_OK, "maxlen-1");

    /* Single blocked cell on the straight line: edge follow around it. */
    w = open_world();
    w.use_table = true;
    w.blocked[w.nblocked++] = XY(13,10);
    run_findpath(w, XY(10,10), false, false, 0, XY(16,10), 64, MOVE_OK, "blocked-one");

    /* Vertical wall x=15 y=8..16 with the destination just east. */
    w = open_world();
    w.use_table = true;
    for (int y = 8; y <= 16; y++) w.blocked[w.nblocked++] = XY(15, y);
    run_findpath(w, XY(10,12), false, false, 0, XY(18,12), 128, MOVE_OK, "wall-gapless");

    /* Wall with a gap at y=16. */
    w = open_world();
    w.use_table = true;
    for (int y = 8; y <= 15; y++) w.blocked[w.nblocked++] = XY(15, y);
    run_findpath(w, XY(10,12), false, false, 0, XY(18,12), 128, MOVE_OK, "wall-gap");

    /* Destination enclosed by blocked cells: the scan reaches the
       destination while zipping through the impassable. */
    w = open_world();
    w.use_table = true;
    w.blocked[w.nblocked++] = XY(16,12);
    run_findpath(w, XY(10,12), false, false, 0, XY(16,12), 64, MOVE_OK, "dest-blocked");

    /* Round-about team: unit_threat comes from Team->Risk. */
    w = open_world();
    w.use_table = true;
    w.blocked[w.nblocked++] = XY(16,12);
    run_findpath(w, XY(10,12), true, true, 4, XY(16,12), 64, MOVE_OK, "dest-blocked-team");
    run_findpath(w, XY(10,12), true, false, 4, XY(16,12), 64, MOVE_OK, "dest-blocked-teamplain");
}

/* ---- Debug draw -------------------------------------------------------- */

static void test_debug_draw(void)
{
    /* Gated off: no counters move on either side. */
    World w = open_world();
    apply_world_cpp(w);
    apply_world_rs(w);
    {
        FootClass foot;
        char txt[] = "gate";
        foot.Debug_Draw_Map(txt, XY(10,10), XY(15,10), true);
        void *rfoot = cnc_findpath_td_new_foot();
        cnc_findpath_td_debug_draw_map(rfoot, txt, XY(10,10), XY(15,10), 1);
        check_counters("debug-gated");
        cnc_findpath_td_destroy_foot(rfoot);
    }

    /* On + selected: Find_Path sets DrawPath on both sides (its initial
       draw runs), then direct draws compare counter for counter. */
    w = open_world();
    w.debug_find_path = true;
    w.selected = 1;
    w.key_num = 7;
    apply_world_cpp(w);
    apply_world_rs(w);
    {
        FootClass foot;
        foot.Coord = Cell_Coord(XY(10,10));
        foot.Special.IsShowPath = true;
        void *rfoot = cnc_findpath_td_new_foot();
        cnc_findpath_td_foot_set_coord(rfoot, Cell_Coord(XY(10,10)));
        cnc_findpath_td_foot_set_special(rfoot, 1);
        static FacingType cpp_moves[512];
        memset(cpp_moves, 0, sizeof(cpp_moves));
        FacingType *rs_moves = (FacingType*)cnc_findpath_td_new_command_buffer(512);
        memset(rs_moves, 0, 512 * sizeof(FacingType));
        PathType *a = foot.Find_Path(XY(15,10), cpp_moves, 64, MOVE_OK);
        void *b = cnc_findpath_td_find_path(rfoot, XY(15,10), (signed char*)rs_moves, 64, MOVE_OK);
        CHECK((a == NULL) == (b == NULL), "debug-findpath nullmatch");
        check_counters("debug-findpath");

        char txt[] = "direct";
        foot.Debug_Draw_Map(txt, XY(10,10), XY(15,10), true);
        cnc_findpath_td_debug_draw_map(rfoot, txt, XY(10,10), XY(15,10), 1);
        check_counters("debug-direct-map");

        /* Debug_Draw_Path over a two-step fixture path. */
        PathFixture fx(XY(10,10));
        fx.cpp_cmd[0] = FACING_E; fx.cpp_cmd[1] = FACING_E; fx.cpp_cmd[2] = FACING_NONE;
        fx.cpp.Length = 2;
        cnc_findpath_td_path_set_command(fx.rs, 0, FACING_E);
        cnc_findpath_td_path_set_command(fx.rs, 1, FACING_E);
        cnc_findpath_td_path_set_command(fx.rs, 2, FACING_NONE);
        cnc_findpath_td_path_set(fx.rs, 2, 2, 0);
        foot.Debug_Draw_Path(&fx.cpp);
        cnc_findpath_td_debug_draw_path(rfoot, fx.rs);
        check_counters("debug-draw-path");
        cnc_findpath_td_destroy_foot(rfoot);
    }
}

int main(void)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    test_scalars();
    test_passable();
    test_safety();
    test_register_optimize();
    test_follow();
    test_findpath();
    test_debug_draw();
    printf("findpath_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
