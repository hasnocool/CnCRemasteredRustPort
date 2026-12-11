// Differential test: the Red Alert tactical display from
// REDALERT/DISPLAY.CPP vs the cpp2rust translation.
//
// DISPLAY.CPP includes function.h/vortex.h; measured with
// tools/measure_units.py --defines shipped it is 2314 own live lines.
// tools/prepare_display.py routes the umbrellas at
// cpp/extracted/display/displaystub.h (+ displaymapstub.h for the
// global Map), whose de-virtualised recorder closure is translated
// with the unit, so both halves run the same closure and this harness
// compares the module's own logic: ctor/view dimensions, One_Time/
// Init_*, Init_Theater palette tables, cursor shape/pos/mark,
// proximity, click/pixel/coord conversion, scroll, cell shadow/map/
// shroud, draw/redraw counters, next/prev object, calculated cell,
// rubber-band selection, tactical mouse routing, mouse handlers,
// mode controls, INI round-trip and the look helpers. Display,
// statics and recorder snapshots are compared after every case.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   cargo build --release --manifest-path rust/Cargo.toml -p cnc_display
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/display -isystem cpp/win32shim \
//     cpp/harness/display_diff.cpp cpp/extracted/display/display.cpp \
//     cpp/extracted/display/displaystub.cpp \
//     rust/target/release/libcnc_display.a -lpthread -ldl -lm \
//     -o /tmp/cnc_display_diff && /tmp/cnc_display_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#define private public
#define protected public
#include "display.h"
#undef protected
#undef private

void Stub_Set_Random_Values(int const *values, int count);

extern "C" {
void cnc_display_setup_globals();
void *cnc_display_new();
void cnc_display_free(void *d);
void *cnc_display_map_ptr();
void *cnc_display_tacbutton_ptr();
int cnc_display_snapshot(void const *d, int64_t *out, int len);
int cnc_display_statics_snapshot(int64_t *out, int len);
void cnc_display_one_time(void *d);
void cnc_display_init_clear(void *d);
void cnc_display_init_io(void *d);
void cnc_display_init_theater(void *d, int theater);
void cnc_display_set_view_dimensions(void *d, int x, int y, int w, int h);
void cnc_display_set_cursor_shape(void *d, short const *list);
int cnc_display_set_cursor_pos(void *d, int pos);
void cnc_display_get_occupy_dimensions(void const *d, short const *list, int *w, int *h);
void cnc_display_cursor_mark(void *d, int pos, int on);
int cnc_display_passes_proximity_check(void const *d, void const *obj, int house, short const *list, int trycell);
int cnc_display_click_cell_calc(void const *d, int x, int y);
unsigned cnc_display_pixel_to_coord(void const *d, int x, int y);
int cnc_display_coord_to_pixel(void const *d, unsigned coord, int *x, int *y);
int cnc_display_push_onto_tacmap(void *d, unsigned *source, unsigned *dest);
int cnc_display_scroll_map(void *d, int facing, int *distance, int really);
void cnc_display_refresh_cells(void *d, int cell, short const *list);
int cnc_display_cell_shadow(void const *d, int cell, void *house);
int cnc_display_map_cell(void *d, int cell, void *house, int a, int b);
int cnc_display_in_view(void const *d, int cell);
int cnc_display_is_spot_free(void const *d, unsigned coord);
unsigned cnc_display_closest_free_spot(void const *d, unsigned coord, int any);
unsigned cnc_display_center_map(void *d, unsigned center);
void cnc_display_set_tactical_position(void *d, unsigned coord);
void cnc_display_compute_start_pos(void *d, int32_t *x, int32_t *y);
void cnc_display_sell_mode_control(void *d, int control);
void cnc_display_repair_mode_control(void *d, int control);
void cnc_display_encroach_shadow(void *d, void *house);
void cnc_display_shroud_cell(void *d, int cell, void *house);
void cnc_display_flag_cell(void *d, int cell);
int cnc_display_is_cell_flagged(void const *d, int cell);
int cnc_display_text_overlap_list(void const *d, char const *text, int x, int y, short *out, int len);
void *cnc_display_cell_object(void const *d, int cell, int x, int y);
void *cnc_display_next_object(void const *d, void *obj);
void *cnc_display_prev_object(void const *d, void *obj);
int cnc_display_calculated_cell(void const *d, int dir, int waypoint, int cell, int loco, int zonecheck, int mzone);
void cnc_display_select_these(void *d, unsigned c1, unsigned c2, int additive);
void cnc_display_refresh_band(void *d);
void cnc_display_submit(void *d, void const *obj, int layer);
void cnc_display_remove(void *d, void const *obj, int layer);
void cnc_display_ai(void *d, int *input, int x, int y);
void cnc_display_draw_it(void *d, int forced);
void cnc_display_redraw_icons(void *d);
void cnc_display_redraw_shadow(void *d);
void cnc_display_all_to_look(void *d, void *house, int units_only);
void cnc_display_constrained_look(void *d, unsigned center, int distance, void *house);
void cnc_display_read_ini(void *d, void *ini);
void cnc_display_write_ini(void *d, void *ini);
void cnc_display_mouse_right_press(void *d);
void cnc_display_mouse_left_up(void *d, int cell, int shadow, void *obj, int action, int wsmall);
void cnc_display_mouse_left_release(void *d, int cell, int x, int y, void *obj, int action, int wsmall);
void cnc_display_mouse_left_press(void *d, int x, int y);
void cnc_display_mouse_left_held(void *d, int x, int y);
int cnc_display_tactical_action(unsigned flags, int *key);
int cnc_display_tactical_selection(unsigned flags, int *key);
int cnc_display_tactical_command(unsigned flags, int *key);
void cnc_display_set_map_dimensions(void *d, int x, int y, int w, int h);
void cnc_display_set_pending(void *d, void *obj_ptr, void const *obj_type, int house);
void cnc_display_set_band(void *d, int bx, int by, int nx, int ny, int rubber);
void cnc_display_set_tactical_coord(void *d, unsigned coord);
void cnc_display_set_is_small(void *d, int v);
void cnc_display_registry_reset();
int cnc_display_register_type(void const *ptr);
void *cnc_display_new_object(int kind);
void cnc_display_free_object(void *ptr);
void *cnc_display_new_techno_type();
void *cnc_display_new_building_type();
void *cnc_display_new_unit_type();
void *cnc_display_new_infantry_type();
void *cnc_display_new_aircraft_type();
void *cnc_display_new_vessel_type();
void *cnc_display_new_object_type();
void *cnc_display_new_trigger_type();
void *cnc_display_make_house(int house);
void cnc_display_house_set_house(void *h, int house);
void cnc_display_set_player(void *h);
void *cnc_display_player_ptr();
void cnc_display_house_set(void *h, int field, int64_t value);
void cnc_display_object_set(void *o, int field, int64_t value);
void cnc_display_techno_set(void *o, int field, int64_t value);
void cnc_display_foot_set(void *o, int field, int64_t value);
void cnc_display_unit_set(void *o, int field, int64_t value);
void cnc_display_type_set(void *t, int field, int64_t value);
void cnc_display_object_set_house(void *o, void *h);
void cnc_display_object_set_class(void *o, void *t);
void cnc_display_object_set_list(void *o, int which, short const *values, int len);
void cnc_display_cell_set(void *d, int cell, int field, int64_t value);
void cnc_display_cell_set_mapped(void *d, int cell, void *house, int set);
void cnc_display_cell_set_visible(void *d, int cell, void *house, int set);
void cnc_display_cell_set_zone(void *d, int cell, int mzone, int value);
void cnc_display_cell_set_spotfree(void *d, int cell, int spot, int value);
void cnc_display_cell_set_closest(void *d, int cell, unsigned coord, int has);
void cnc_display_cell_set_techno(void *d, int cell, void *obj);
void cnc_display_cell_set_building(void *d, int cell, void *obj);
void cnc_display_cell_set_object(void *d, int cell, void *obj);
void cnc_display_cell_set_trigger(void *d, int cell, void *trig);
void cnc_display_cell_reset_counts(void *d, int cell);
void cnc_display_set_smudge_bib(int ty, int bib);
void cnc_display_set_overlay_wall(int ty, int wall);
void cnc_display_list_add(int kind, void *obj);
void cnc_display_list_clear(int kind);
void cnc_display_set_debug_map(int v);
void cnc_display_set_debug_unshroud(int v);
void cnc_display_set_share_ally(int v);
void cnc_display_set_scenario_init(int v);
void cnc_display_set_glyphx_width(int v);
void cnc_display_set_window(int v);
void cnc_display_set_windowlist_tactical(int x, int y, int w, int h);
void cnc_display_set_seenbuff(int w, int h);
void cnc_display_set_hidpage(int w, int h, int directdraw);
void cnc_display_set_session_type(int v);
void cnc_display_set_session_player(int index, int house, int count);
void cnc_display_set_messages_num(int v);
void cnc_display_set_scen_theater(int v);
void cnc_display_set_scen_waypoint(int index, int cell);
void cnc_display_set_last_theater(int v);
void cnc_display_set_mouse(int x, int y);
void cnc_display_set_keyboard_q(int x, int y);
void cnc_display_set_shift(int v);
void cnc_display_set_target_legal(int v);
void cnc_display_set_as_object(void *obj);
void cnc_display_set_random(int const *values, int count);
void cnc_display_set_allowvoice(int v);
void cnc_display_stub_reset();
int cnc_display_recorder_snapshot(int64_t *out, int len);
int cnc_display_ini_snapshot(int64_t *out, int len);
void *cnc_display_ini_new();
void cnc_display_ini_free(void *ini);
void cnc_display_ini_set_int(void *ini, char const *section, char const *entry, int value);
void cnc_display_ini_set_entry(void *ini, char const *section, char const *entry, void *trig);
void cnc_display_ini_set_uu(void *ini, char const *section, unsigned char const *data, int len);
int cnc_display_ini_get_int(void const *ini, char const *section, char const *entry, int defvalue);
void cnc_display_reset_theaterdata();
void cnc_display_array_resize(void *d, int n);
void cnc_display_set_proximity(void *d, int v);
int64_t cnc_display_object_get(void *o, int field);
void cnc_display_map_set_close_object(void *d, void *obj);
void cnc_display_set_write_binary_value(void *d, int v);
void cnc_display_set_form_speed(int speed, int maxspeed);
void cnc_display_reset_tacbutton_counters();
void cnc_display_set_scen_view0(int v);
void cnc_display_reset_layer_counters();
void cnc_display_set_rule_ally_reveal(int v);
}

static int g_checks = 0;
static int g_failures = 0;
static void check(bool cond, char const *what)
{
    g_checks++;
    if (!cond) {
        g_failures++;
        std::printf("FAIL: %s\n", what);
    }
}
static void check_eq(long long got, long long want, char const *what)
{
    g_checks++;
    if (got != want) {
        g_failures++;
        std::printf("FAIL: %s got=%lld want=%lld\n", what, got, want);
    }
}

// C++ type registry (mirrors the Rust registry by creation order).
static std::vector<void const *> g_type_registry;
static long long type_tag_cpp(void const *p)
{
    if (!p) return -1;
    for (size_t i = 0; i < g_type_registry.size(); i++) {
        if (g_type_registry[i] == p) return (long long)i;
    }
    return -2;
}
static long long object_tag_cpp(ObjectClass const *p)
{
    return p ? (long long)p->Id : -1;
}

static bool cell_is_default_cpp(CellClass const &c)
{
    if (c.MappedMask != 0 || c.VisibleMask != 0) return false;
    if (c.IsCursorHere || c.IsToShroud || c.IsWaypoint) return false;
    if (c.RedrawCount != 0 || c.DrawCount != 0) return false;
    if (c.Owner != HOUSE_NONE) return false;
    if (c.Overlay != OVERLAY_NONE) return false;
    if (c.Smudge != SMUDGE_NONE) return false;
    if (c.Land != LAND_CLEAR) return false;
    if (!c.ClearToMoveResult) return false;
    if (c.JammingFlag) return false;
    if (c.Trigger.Is_Valid()) return false;
    if (c.TechnoPtr || c.BuildingPtr || c.ObjectPtr) return false;
    for (int i = 0; i < MZONE_COUNT; i++) if (c.Zones[i] != 0) return false;
    return true;
}

// Mirror of lib.rs snapshot().
static void snapshot_cpp(DisplayClass const *d, std::vector<long long> &out)
{
    out.push_back(d->MapCellX);
    out.push_back(d->MapCellY);
    out.push_back(d->MapCellWidth);
    out.push_back(d->MapCellHeight);
    out.push_back(d->TotalValue);
    out.push_back(d->IsSmall ? 1 : 0);
    out.push_back(d->Array.Raw() != 0 ? 1 : 0);
    out.push_back(d->Array.Count());
    out.push_back(d->XSize);
    out.push_back(d->YSize);
    out.push_back(d->Size);
    out.push_back(d->GIsToRedraw ? 1 : 0);
    out.push_back(d->GIsToUpdate ? 1 : 0);
    out.push_back(d->OneTimeCount);
    out.push_back(d->InitClearCount);
    out.push_back(d->InitIOCount);
    out.push_back(d->InitTheaterCount);
    out.push_back(d->LastTheaterArg);
    out.push_back(d->AICount);
    out.push_back(d->DrawItCount);
    out.push_back(d->FlagRedrawCount);
    out.push_back(d->FlagRedrawLast);
    out.push_back(d->AddButtonCount);
    out.push_back(d->SetDefaultMouseCount);
    out.push_back(d->LastMouseShape);
    out.push_back(d->LastMouseSmall);
    out.push_back(d->RevertMouseCount);
    out.push_back(d->InitCount);
    out.push_back(d->LastInitTheater);
    out.push_back(d->CloseObjectCount);
    out.push_back(d->CloseObjectValue ? 1 : 0);
    out.push_back(d->ReadBinaryCount);
    out.push_back(d->WriteBinaryCount);
    out.push_back(d->WriteBinaryValue);
    out.push_back(d->SetMapDimsCount);
    out.push_back(d->TacticalCoord);
    out.push_back(d->TacLeptonWidth);
    out.push_back(d->TacLeptonHeight);
    out.push_back(d->ZoneCell);
    out.push_back(d->ZoneOffset);
    out.push_back(d->CursorSize ? 1 : 0);
    for (int i = 0; i < 50; i++) {
        out.push_back(d->CursorSize ? (long long)d->CursorSize[i] : 0);
    }
    out.push_back(d->ProximityCheck ? 1 : 0);
    out.push_back(object_tag_cpp(d->PendingObjectPtr));
    out.push_back(type_tag_cpp(d->PendingObject));
    out.push_back(d->PendingHouse);
    out.push_back(d->TacPixelX);
    out.push_back(d->TacPixelY);
    out.push_back(d->DesiredTacticalCoord);
    out.push_back((long long)d->IsToRedraw);
    out.push_back((long long)d->IsRepairMode);
    out.push_back((long long)d->IsSellMode);
    out.push_back(d->IsTargettingMode);
    out.push_back((long long)d->IsRubberBand);
    out.push_back((long long)d->IsTentative);
    out.push_back((long long)d->IsShadowPresent);
    out.push_back(d->BandX);
    out.push_back(d->BandY);
    out.push_back(d->NewX);
    out.push_back(d->NewY);
    out.push_back(PassedProximity ? 1 : 0);
    out.push_back(AllowVoice ? 1 : 0);
    out.push_back(FormMove ? 1 : 0);
    out.push_back(FormSpeed);
    out.push_back(FormMaxSpeed);
    out.push_back(DisplayClass::TacButton.X);
    out.push_back(DisplayClass::TacButton.Y);
    out.push_back(DisplayClass::TacButton.Width);
    out.push_back(DisplayClass::TacButton.Height);
    out.push_back(DisplayClass::TacButton.Flags);
    out.push_back(DisplayClass::TacButton.IsSticky ? 1 : 0);
    out.push_back(DisplayClass::TacButton.ZapCount);
    out.push_back(DisplayClass::TacButton.ActionCount);
    out.push_back(DisplayClass::TacButton.LastActionFlags);
    for (int l = 0; l < LAYER_COUNT; l++) {
        LayerClass &layer = DisplayClass::Layer[l];
        out.push_back(layer.ActiveCount);
        out.push_back(layer.OneTimeCount);
        out.push_back(layer.InitCount);
        out.push_back(layer.SubmitCount);
        out.push_back(layer.SortedAddCount);
        for (int i = 0; i < layer.ActiveCount; i++) {
            out.push_back(object_tag_cpp(layer.Items[i]));
        }
    }
    out.push_back(CurrentObject.Count());
    for (int i = 0; i < CurrentObject.Count(); i++) {
        out.push_back(object_tag_cpp(CurrentObject[i]));
    }
    out.push_back(Logic.ActiveCount);
    for (int i = 0; i < Logic.ActiveCount; i++) {
        out.push_back(object_tag_cpp(Logic.Items[i]));
    }
    out.push_back(Infantry.Count());
    for (int i = 0; i < Infantry.Count(); i++) out.push_back(object_tag_cpp(Infantry.Ptr(i)));
    out.push_back(Units.Count());
    for (int i = 0; i < Units.Count(); i++) out.push_back(object_tag_cpp(Units.Ptr(i)));
    out.push_back(Buildings.Count());
    for (int i = 0; i < Buildings.Count(); i++) out.push_back(object_tag_cpp(Buildings.Ptr(i)));
    out.push_back(Vessels.Count());
    for (int i = 0; i < Vessels.Count(); i++) out.push_back(object_tag_cpp(Vessels.Ptr(i)));
    out.push_back(Aircraft.Count());
    for (int i = 0; i < Aircraft.Count(); i++) out.push_back(object_tag_cpp(Aircraft.Ptr(i)));
    out.push_back(DisplayClass::CellRedraw.Length());
    {
        long long tc = 0, cs = 0;
        for (int i = 0; i < DisplayClass::CellRedraw.Length(); i++) {
            if (DisplayClass::CellRedraw.Is_True(i)) { tc++; cs += i + 1; }
        }
        out.push_back(tc);
        out.push_back(cs);
    }
    size_t start = out.size();
    out.push_back(0);
    long long count = 0;
    if (d->Array.Raw()) {
        for (int idx = 0; idx < d->Array.Count(); idx++) {
            CellClass const &c = (*d)[(CELL)idx];
            if (cell_is_default_cpp(c)) continue;
            count++;
            out.push_back(idx);
            out.push_back(c.MappedMask);
            out.push_back(c.VisibleMask);
            out.push_back(c.IsCursorHere ? 1 : 0);
            out.push_back(c.IsToShroud ? 1 : 0);
            out.push_back(c.IsWaypoint ? 1 : 0);
            out.push_back(c.RedrawCount);
            out.push_back(c.DrawCount);
            out.push_back(c.Owner);
            out.push_back(c.Overlay);
            out.push_back(c.Smudge);
            out.push_back(c.Land);
            out.push_back(c.ClearToMoveResult ? 1 : 0);
            out.push_back(c.JammingFlag ? 1 : 0);
            out.push_back(c.Trigger.Is_Valid() ? 1 : 0);
            out.push_back(object_tag_cpp(c.TechnoPtr));
            out.push_back(object_tag_cpp(c.BuildingPtr));
            out.push_back(object_tag_cpp(c.ObjectPtr));
            for (int z = 0; z < MZONE_COUNT; z++) out.push_back(c.Zones[z]);
        }
    }
    out[start] = count;
}

static long long table_checksum_cpp(unsigned char const *data, int n)
{
    long long s = 0;
    for (int i = 0; i < n; i++) s += (long long)data[i] * (i + 1);
    return s;
}

// Mirror of lib.rs statics_snapshot().
static void statics_cpp(std::vector<long long> &out)
{
    for (int i = 0; i < 9; i++) out.push_back(WindowList[WINDOW_TACTICAL][i]);
    out.push_back(Window);
    out.push_back(LastTheater);
    out.push_back(Scen.Theater);
    out.push_back(Scen.Waypoint[WAYPT_HOME]);
    out.push_back(Scen.Views[0]);
    out.push_back(Session.Type);
    out.push_back(Debug_Map ? 1 : 0);
    out.push_back(Debug_Unshroud ? 1 : 0);
    out.push_back(ShareAllyVisibility ? 1 : 0);
    out.push_back(ScenarioInit);
    out.push_back(GlyphXClientSidebarWidthInLeptons);
    out.push_back(DisplayClass::TransIconset ? 1 : 0);
    out.push_back(DisplayClass::ShadowShapes ? 1 : 0);
    unsigned char const *tables[] = {
        DisplayClass::FadingBrighten, DisplayClass::FadingShade,
        DisplayClass::FadingWayDark, DisplayClass::FadingLight,
        DisplayClass::FadingGreen, DisplayClass::FadingYellow,
        DisplayClass::FadingRed,
    };
    int const sizes[] = {256, 256, 256, 256, 256, 256, 256, 3584, 512, 1280, 512, 512, 512, 1280};
    unsigned char const *all_tables[] = {
        DisplayClass::FadingBrighten, DisplayClass::FadingShade,
        DisplayClass::FadingWayDark, DisplayClass::FadingLight,
        DisplayClass::FadingGreen, DisplayClass::FadingYellow,
        DisplayClass::FadingRed, DisplayClass::TranslucentTable,
        DisplayClass::WhiteTranslucentTable, DisplayClass::MouseTranslucentTable,
        DisplayClass::UnitShadow, DisplayClass::UnitShadowAir,
        DisplayClass::SpecialGhost, DisplayClass::ShadowTrans,
    };
    (void)tables;
    for (int t = 0; t < 14; t++) {
        for (int i = 0; i < sizes[t]; i++) out.push_back(all_tables[t][i]);
    }
    out.push_back(table_checksum_cpp(GamePalette.Get_Data(), 256));
    out.push_back(table_checksum_cpp(OriginalPalette.Get_Data(), 256));
    out.push_back(table_checksum_cpp(ColorRemaps[PCOLOR_GOLD].RemapTable, 256));
    out.push_back(TheaterData ? 1 : 0);
    if (TheaterData) {
        long long h = 0;
        for (char const *p = TheaterData->Name; *p; p++) h = h * 31 + (unsigned char)*p;
        out.push_back(h);
        out.push_back(TheaterData->CacheCount);
    } else {
        out.push_back(0);
        out.push_back(0);
    }
    out.push_back(SeenBuff.Get_Width());
    out.push_back(SeenBuff.Get_Height());
    out.push_back(HidPage.Get_Width());
    out.push_back(HidPage.Get_Height());
    out.push_back(HidPage.Get_IsDirectDraw() ? 1 : 0);
    {
        long long rec[64];
        int n = Stub_Recorder_Snapshot(rec, 64);
        out.push_back(n);
        for (int i = 0; i < n && i < 64; i++) out.push_back(rec[i]);
    }
    {
        static long long ini[2048];
        int n = Stub_INI_Snapshot(ini, 2048);
        out.push_back(n);
        for (int i = 0; i < n && i < 2048; i++) out.push_back(ini[i]);
    }
}

static void compare_vec(char const *what, std::vector<long long> const &a, std::vector<long long> const &b)
{
    g_checks++;
    if (a.size() != b.size()) {
        g_failures++;
        std::printf("FAIL: %s size cpp=%zu rust=%zu\n", what, a.size(), b.size());
        return;
    }
    for (size_t i = 0; i < a.size(); i++) {
        if (a[i] != b[i]) {
            g_failures++;
            std::printf("FAIL: %s[%zu] cpp=%lld rust=%lld\n", what, i, a[i], b[i]);
            return;
        }
    }
}

static void compare_all(char const *what, DisplayClass *cpp_d, void *rust_d)
{
    std::vector<long long> a, b;
    snapshot_cpp(cpp_d, a);
    static int64_t buf[400000];
    int n = cnc_display_snapshot(rust_d, buf, 400000);
    b.assign(buf, buf + n);
    char name[128];
    std::snprintf(name, sizeof(name), "%s display", what);
    compare_vec(name, a, b);
    std::vector<long long> sa, sb;
    statics_cpp(sa);
    static int64_t sbuf[40000];
    int sn = cnc_display_statics_snapshot(sbuf, 40000);
    sb.assign(sbuf, sbuf + sn);
    std::snprintf(name, sizeof(name), "%s statics", what);
    compare_vec(name, sa, sb);
}

static void reset_case()
{
    Stub_Reset_Recorders();
    cnc_display_stub_reset();
    g_type_registry.clear();
    cnc_display_registry_reset();
    Infantry.Clear();
    Units.Clear();
    Buildings.Clear();
    Vessels.Clear();
    Aircraft.Clear();
    Logic.Clear();
    CurrentObject.Clear();
    for (int kind = 0; kind < 7; kind++) cnc_display_list_clear(kind);
    for (int l = 0; l < LAYER_COUNT; l++) {
        DisplayClass::Layer[l].Clear();
        DisplayClass::Layer[l].OneTimeCount = 0;
        DisplayClass::Layer[l].InitCount = 0;
        DisplayClass::Layer[l].SubmitCount = 0;
        DisplayClass::Layer[l].SortedAddCount = 0;
    }
    PlayerPtr = 0;
    cnc_display_set_player(0);
    Session.Type = GAME_NORMAL;
    Session.Players.ActiveCount = 0;
    for (int i = 0; i < 16; i++) Session.Players.Storage[i].Player.ID = HOUSE_NONE;
    Session.Messages.NumMessagesValue = 0;
    cnc_display_set_session_type(GAME_NORMAL);
    cnc_display_set_messages_num(0);
    for (int i = 0; i < 16; i++) cnc_display_set_session_player(i, HOUSE_NONE, 0);
    Scen.Theater = THEATER_NONE;
    for (int i = 0; i < 128; i++) Scen.Waypoint[i] = -1;
    for (int i = 0; i < 4; i++) Scen.Views[i] = -1;
    cnc_display_set_scen_theater(THEATER_NONE);
    for (int i = 0; i < 128; i++) cnc_display_set_scen_waypoint(i, -1);
    Debug_Map = false;
    Debug_Unshroud = false;
    ShareAllyVisibility = false;
    ScenarioInit = 0;
    GlyphXClientSidebarWidthInLeptons = 0;
    PassedProximity = false;
    AllowVoice = true;
    FormMove = false;
    FormSpeed = SPEED_WHEEL;
    FormMaxSpeed = MPH_LIGHT_SPEED;
    Window = WINDOW_MAIN;
    LastTheater = THEATER_NONE;
    std::memset(WindowList, 0, sizeof(WindowList));
    if (TheaterData) { delete TheaterData; TheaterData = 0; }
    cnc_display_reset_theaterdata();
    SeenBuff.W = 320; SeenBuff.H = 200;
    HidPage.W = 320; HidPage.H = 200; HidPage.DirectDraw = false;
    HidPage.LockCount = 0; HidPage.UnlockCount = 0; HidPage.BlitCount = 0;
    SeenBuff.LockCount = 0; SeenBuff.UnlockCount = 0; SeenBuff.BlitCount = 0;
    cnc_display_set_seenbuff(320, 200);
    cnc_display_set_hidpage(320, 200, 0);
    cnc_display_set_debug_map(0);
    cnc_display_set_debug_unshroud(0);
    cnc_display_set_share_ally(0);
    cnc_display_set_scenario_init(0);
    cnc_display_set_glyphx_width(0);
    cnc_display_set_window(WINDOW_MAIN);
    cnc_display_set_last_theater(THEATER_NONE);
    cnc_display_set_windowlist_tactical(0, 0, 0, 0);
    cnc_display_set_allowvoice(1);
    cnc_display_set_mouse(0, 0);
    cnc_display_set_keyboard_q(0, 0);
    cnc_display_set_shift(0);
    cnc_display_set_target_legal(0);
    cnc_display_set_as_object(0);
    Stub_AsObjectPtr = 0;
    // TacButton recorder fields (X/Y/W/H are rewritten by ctors).
    DisplayClass::TacButton.ZapCount = 0;
    DisplayClass::TacButton.ActionCount = 0;
    DisplayClass::TacButton.LastActionFlags = 0;
    cnc_display_reset_tacbutton_counters();
    cnc_display_reset_layer_counters();
    cnc_display_set_scen_view0(-1);
    Rule.IsAllyReveal = false;
    cnc_display_set_rule_ally_reveal(0);
    // Palette identity state (Rust statics are zeroed once).
    for (int i = 0; i < 256; i++) {
        GamePalette.Data[i] = (unsigned char)i;
        OriginalPalette.Data[i] = (unsigned char)i;
        ColorRemaps[PCOLOR_GOLD].RemapTable[i] = (unsigned char)i;
    }
}

static HouseClass *fresh_house_cpp(int type)
{
    HouseClass *h = HouseClass::Stub_Make_House((HousesType)type);
    h->Stub_Set_House((HousesType)type);
    h->IsHuman = false;
    h->IsPlayerControl = false;
    h->IsActive = false;
    h->IsDefeated = false;
    h->BScan = false;
    h->IsGPSActive = false;
    h->RadarSpied = 0;
    h->AllyMask = 0;
    h->UnitToTeleport = 0;
    return h;
}
static void *fresh_house_rust(int type)
{
    void *h = cnc_display_make_house(type);
    cnc_display_house_set_house(h, type);
    cnc_display_house_set(h, 0, 0);
    cnc_display_house_set(h, 1, 0);
    cnc_display_house_set(h, 2, 0);
    cnc_display_house_set(h, 3, 0);
    cnc_display_house_set(h, 4, 0);
    cnc_display_house_set(h, 5, 0);
    cnc_display_house_set(h, 6, 0);
    cnc_display_house_set(h, 7, 0);
    cnc_display_house_set(h, 8, 0);
    return h;
}


struct ObjPair {
    ObjectClass *cpp;
    void *rust;
};
static ObjPair make_object_pair(int kind, int id)
{
    ObjPair pr;
    pr.rust = cnc_display_new_object(kind);
    cnc_display_object_set(pr.rust, 18, id);
    ObjectClass *o = 0;
    switch (kind) {
        case 1: o = new TechnoClass(); break;
        case 2: o = new FootClass(); break;
        case 3: o = new UnitClass(); break;
        case 4: o = new InfantryClass(); break;
        case 5: o = new BuildingClass(); break;
        case 6: o = new AircraftClass(); break;
        case 7: o = new VesselClass(); break;
        case 8: o = new TerrainClass(); break;
        case 9: o = new AnimClass(); break;
        default: o = new ObjectClass(); break;
    }
    o->Id = id;
    switch (kind) {
        case 1: o->TechnoFlag = true; break;
        case 2: o->TechnoFlag = true; o->FootFlag = true; break;
        case 3: o->TechnoFlag = true; o->FootFlag = true; o->RttiKind = RTTI_UNIT; break;
        case 4: o->TechnoFlag = true; o->FootFlag = true; o->RttiKind = RTTI_INFANTRY; break;
        case 5: o->TechnoFlag = true; o->RttiKind = RTTI_BUILDING; break;
        case 6: o->TechnoFlag = true; o->RttiKind = RTTI_AIRCRAFT; break;
        case 7: o->TechnoFlag = true; o->RttiKind = RTTI_VESSEL; break;
        case 8: o->RttiKind = RTTI_TERRAIN; break;
        case 9: o->RttiKind = RTTI_ANIM; break;
        default: break;
    }
    pr.cpp = o;
    return pr;
}

template <typename T>
struct TypePair {
    T *cpp;
    void *rust;
};
static TypePair<TechnoTypeClass> make_techno_type_pair()
{
    TypePair<TechnoTypeClass> pr;
    pr.rust = cnc_display_new_techno_type();
    pr.cpp = new TechnoTypeClass();
    pr.cpp->Speed = SPEED_FOOT;
    g_type_registry.push_back(pr.cpp);
    return pr;
}
static TypePair<BuildingTypeClass> make_building_type_pair()
{
    TypePair<BuildingTypeClass> pr;
    pr.rust = cnc_display_new_building_type();
    pr.cpp = new BuildingTypeClass();
    pr.cpp->Speed = SPEED_FOOT;
    pr.cpp->TypeRtti = RTTI_BUILDINGTYPE;
    g_type_registry.push_back(pr.cpp);
    return pr;
}
static TypePair<UnitTypeClass> make_unit_type_pair()
{
    TypePair<UnitTypeClass> pr;
    pr.rust = cnc_display_new_unit_type();
    pr.cpp = new UnitTypeClass();
    pr.cpp->Speed = SPEED_FOOT;
    pr.cpp->TypeRtti = RTTI_UNITTYPE;
    g_type_registry.push_back(pr.cpp);
    return pr;
}
static TypePair<InfantryTypeClass> make_infantry_type_pair()
{
    TypePair<InfantryTypeClass> pr;
    pr.rust = cnc_display_new_infantry_type();
    pr.cpp = new InfantryTypeClass();
    pr.cpp->Speed = SPEED_FOOT;
    pr.cpp->TypeRtti = RTTI_INFANTRYTYPE;
    g_type_registry.push_back(pr.cpp);
    return pr;
}
static TypePair<AircraftTypeClass> make_aircraft_type_pair()
{
    TypePair<AircraftTypeClass> pr;
    pr.rust = cnc_display_new_aircraft_type();
    pr.cpp = new AircraftTypeClass();
    pr.cpp->Speed = SPEED_FOOT;
    pr.cpp->TypeRtti = RTTI_AIRCRAFTTYPE;
    g_type_registry.push_back(pr.cpp);
    return pr;
}
static TypePair<VesselTypeClass> make_vessel_type_pair()
{
    TypePair<VesselTypeClass> pr;
    pr.rust = cnc_display_new_vessel_type();
    pr.cpp = new VesselTypeClass();
    pr.cpp->Speed = SPEED_FOOT;
    pr.cpp->TypeRtti = RTTI_VESSELTYPE;
    g_type_registry.push_back(pr.cpp);
    return pr;
}
static TypePair<ObjectTypeClass> make_object_type_pair()
{
    TypePair<ObjectTypeClass> pr;
    pr.rust = cnc_display_new_object_type();
    pr.cpp = new ObjectTypeClass();
    g_type_registry.push_back(pr.cpp);
    return pr;
}
static TypePair<TriggerTypeClass> make_trigger_type_pair()
{
    TypePair<TriggerTypeClass> pr;
    pr.rust = cnc_display_new_trigger_type();
    pr.cpp = new TriggerTypeClass();
    g_type_registry.push_back(pr.cpp);
    return pr;
}


struct Pair {
    DisplayClass *cpp;
    void *rust;
};
static Pair make_display_pair()
{
    Pair pr;
    pr.cpp = new DisplayClass();
    pr.rust = cnc_display_new();
    return pr;
}
static void free_display_pair(Pair &pr)
{
    delete pr.cpp;
    cnc_display_free(pr.rust);
}

// Lockstep field setters for a pair of objects.
static void obj_set_both(ObjPair &o, int field, long long v)
{
    cnc_display_object_set(o.rust, field, v);
    switch (field) {
        case 0: o.cpp->Coord = (COORDINATE)v; break;
        case 1: o.cpp->CenterCoordValue = (COORDINATE)v; break;
        case 2: o.cpp->RttiKind = (RTTIType)v; break;
        case 3: o.cpp->TechnoFlag = v != 0; break;
        case 4: o.cpp->FootFlag = v != 0; break;
        case 5: o.cpp->IsActive = v != 0; break;
        case 6: o.cpp->IsInLimbo = v != 0; break;
        case 7: o.cpp->Strength = (int)v; break;
        case 8: o.cpp->OwnerValue = (HousesType)v; break;
        case 9: o.cpp->TargetValue = (TARGET)v; break;
        case 10: o.cpp->ActionVsObject = (ActionType)v; break;
        case 11: o.cpp->ActionVsCell = (ActionType)v; break;
        case 12: o.cpp->SelectResult = v != 0; break;
        case 13: o.cpp->SelectedByPlayer = v != 0; break;
        case 14: o.cpp->OwnedByPlayer = v != 0; break;
        case 15: o.cpp->PlayersArmy = v != 0; break;
        case 16: o.cpp->CanRepairFlag = v != 0; break;
        case 17: o.cpp->CanDemolishFlag = v != 0; break;
        case 18: o.cpp->Id = (int)v; break;
        case 19: o.cpp->Layer = (LayerType)v; break;
        case 20: o.cpp->Height = (int)v; break;
        default: break;
    }
}
static void techno_set_both(ObjPair &o, int field, long long v)
{
    cnc_display_techno_set(o.rust, field, v);
    TechnoClass *t = (TechnoClass *)o.cpp;
    switch (field) {
        case 0: t->CloakedFlag = v != 0; break;
        case 1: t->CloakedFlag2 = v != 0; break;
        case 2: t->DiscoveredFlag = v != 0; break;
        case 3: t->IsDiscoveredByPlayer = v != 0; break;
        case 4: t->CanTeleportFlag = v != 0; break;
        case 5: t->InRangeFlag = v != 0; break;
        default: break;
    }
}
static void foot_set_both(ObjPair &o, int field, long long v)
{
    cnc_display_foot_set(o.rust, field, v);
    FootClass *f = (FootClass *)o.cpp;
    switch (field) {
        case 0: f->Group = (int)v; break;
        case 1: f->XFormOffset = (int)v; break;
        case 2: f->IsFormationMove = v != 0; break;
        case 3: f->AdjustDestValue = (CELL)v; f->HasAdjustDest = true; break;
        default: break;
    }
}
static void unit_set_both(ObjPair &o, int field, long long v)
{
    cnc_display_unit_set(o.rust, field, v);
    UnitClass *u = (UnitClass *)o.cpp;
    if (field == 0) u->TypeId = (int)v;
    if (field == 1) u->IsToHarvestFlag = v != 0;
}
static void obj_set_class_both(ObjPair &o, TechnoTypeClass *cpp_t, void *rust_t)
{
    ((TechnoClass *)o.cpp)->Class = cpp_t;
    o.cpp->TypePtr = cpp_t;
    cnc_display_object_set_class(o.rust, rust_t);
}
static void type_set_both(TechnoTypeClass *cpp_t, void *rust_t, int field, long long v)
{
    cnc_display_type_set(rust_t, field, v);
    switch (field) {
        case 0: cpp_t->IsSelectable = v != 0; break;
        case 1: cpp_t->TypeRtti = (RTTIType)v; break;
        case 2: cpp_t->Adjacent = (int)v; break;
        case 3: cpp_t->IsWall = v != 0; break;
        case 4: cpp_t->IsBase = v != 0; break;
        case 5: cpp_t->WidthValue = (int)v; break;
        case 6: cpp_t->HeightValue = (int)v; break;
        case 7: cpp_t->IsToHarvest = v != 0; break;
        case 8: cpp_t->MaxSpeed = (MPHType)v; break;
        case 9: cpp_t->Speed = (SpeedType)v; break;
        case 10: cpp_t->SightRange = (int)v; break;
        case 11: cpp_t->IsFootprint = v != 0; break;
        default: break;
    }
}
static void house_set_both(HouseClass *cpp_h, void *rust_h, int field, long long v)
{
    cnc_display_house_set(rust_h, field, v);
    switch (field) {
        case 0: cpp_h->IsHuman = v != 0; break;
        case 1: cpp_h->IsPlayerControl = v != 0; break;
        case 2: cpp_h->IsActive = v != 0; break;
        case 3: cpp_h->IsDefeated = v != 0; break;
        case 4: cpp_h->BScan = v != 0; break;
        case 5: cpp_h->IsGPSActive = v != 0; break;
        case 6: cpp_h->RadarSpied = (unsigned)v; break;
        case 7: cpp_h->AllyMask = (unsigned)v; break;
        case 8: cpp_h->UnitToTeleport = (TARGET)v; break;
        default: break;
    }
}
static void cell_set_both(Pair &pr, int cell, int field, long long v)
{
    cnc_display_cell_set(pr.rust, cell, field, v);
    CellClass &c = (*pr.cpp)[(CELL)cell];
    switch (field) {
        case 0: c.Owner = (HousesType)v; break;
        case 1: c.InfType = (HousesType)v; break;
        case 2: c.Overlay = (OverlayType)v; break;
        case 3: c.OverlayData = (unsigned char)v; break;
        case 4: c.Smudge = (SmudgeType)v; break;
        case 5: c.SmudgeData = (unsigned char)v; break;
        case 6: c.Land = (LandType)v; break;
        case 7: c.ClearToMoveResult = v != 0; break;
        case 8: c.JammingFlag = v != 0; break;
        case 9: c.IsCursorHere = v != 0; break;
        case 10: c.IsToShroud = v != 0; break;
        case 11: c.IsWaypoint = v != 0; break;
        case 12: c.IsMapped = v != 0; break;
        case 13: c.IsVisible = v != 0; break;
        case 14: c.TType = (TemplateType)v; break;
        case 15: c.TIcon = (unsigned char)v; break;
        case 16: c.Jammed = (unsigned short)v; break;
        case 17: c.ID = (short)v; break;
        case 18: c.IsFlagged = v != 0; break;
        case 19: c.OverrideLand = (LandType)v; break;
        default: break;
    }
}

static void case_ctor_and_view()
{
    reset_case();
    Pair pr = make_display_pair();
    compare_all("ctor", pr.cpp, pr.rust);
    pr.cpp->Set_View_Dimensions(10, 20, 5, 4);
    cnc_display_set_view_dimensions(pr.rust, 10, 20, 5, 4);
    compare_all("view1", pr.cpp, pr.rust);
    pr.cpp->Set_View_Dimensions(0, 0, -1, -1);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, -1, -1);
    compare_all("view2", pr.cpp, pr.rust);
    Window = WINDOW_TACTICAL;
    cnc_display_set_window(WINDOW_TACTICAL);
    pr.cpp->Set_View_Dimensions(3, 4, 6, 5);
    cnc_display_set_view_dimensions(pr.rust, 3, 4, 6, 5);
    compare_all("view3", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_one_time_init()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->Set_Map_Dimensions(2, 3, 100, 90);
    cnc_display_set_map_dimensions(pr.rust, 2, 3, 100, 90);
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    compare_all("one_time", pr.cpp, pr.rust);
    pr.cpp->Init_Clear();
    cnc_display_init_clear(pr.rust);
    compare_all("init_clear", pr.cpp, pr.rust);
    Debug_Map = false;
    cnc_display_set_debug_map(0);
    pr.cpp->Init_IO();
    cnc_display_init_io(pr.rust);
    compare_all("init_io_off", pr.cpp, pr.rust);
    Debug_Map = true;
    cnc_display_set_debug_map(1);
    pr.cpp->Init_IO();
    cnc_display_init_io(pr.rust);
    compare_all("init_io_on", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_init_theater()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Init_Theater(THEATER_TEMPERATE);
    cnc_display_init_theater(pr.rust, THEATER_TEMPERATE);
    compare_all("theater_temperate", pr.cpp, pr.rust);
    pr.cpp->Init_Theater(THEATER_SNOW);
    cnc_display_init_theater(pr.rust, THEATER_SNOW);
    compare_all("theater_snow", pr.cpp, pr.rust);
    pr.cpp->Init_Theater(THEATER_INTERIOR);
    cnc_display_init_theater(pr.rust, THEATER_INTERIOR);
    compare_all("theater_interior", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_cursor()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 16, 12);
    short shape[] = {0, 1, 128, 129, 32767};
    pr.cpp->Set_Cursor_Shape(shape);
    cnc_display_set_cursor_shape(pr.rust, shape);
    compare_all("cursor_shape", pr.cpp, pr.rust);
    {
        HouseClass *ph = fresh_house_cpp(HOUSE_SPAIN);
        void *prh = fresh_house_rust(HOUSE_SPAIN);
        PlayerPtr = ph;
        cnc_display_set_player(prh);
    }
    int prev_cpp = pr.cpp->Set_Cursor_Pos(200);
    int prev_rust = cnc_display_set_cursor_pos(pr.rust, 200);
    check_eq(prev_rust, prev_cpp, "cursor pos prev");
    compare_all("cursor_pos", pr.cpp, pr.rust);
    cnc_display_set_mouse(24 * 5, 24 * 5);
    Stub_MouseX = 24 * 5;
    Stub_MouseY = 24 * 5;
    prev_cpp = pr.cpp->Set_Cursor_Pos(-1);
    prev_rust = cnc_display_set_cursor_pos(pr.rust, -1);
    check_eq(prev_rust, prev_cpp, "cursor pos mouse prev");
    compare_all("cursor_pos_mouse", pr.cpp, pr.rust);
    int w1 = -7, h1 = -7, w2 = -7, h2 = -7;
    pr.cpp->Get_Occupy_Dimensions(w1, h1, shape);
    cnc_display_get_occupy_dimensions(pr.rust, shape, &w2, &h2);
    check_eq(w2, w1, "occupy w");
    check_eq(h2, h1, "occupy h");
    pr.cpp->Cursor_Mark(200, true);
    cnc_display_cursor_mark(pr.rust, 200, 1);
    compare_all("cursor_mark_on", pr.cpp, pr.rust);
    pr.cpp->Cursor_Mark(200, false);
    cnc_display_cursor_mark(pr.rust, 200, 0);
    compare_all("cursor_mark_off", pr.cpp, pr.rust);
    pr.cpp->Set_Cursor_Shape(0);
    cnc_display_set_cursor_shape(pr.rust, 0);
    compare_all("cursor_shape_null", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_coord_pixel()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(10, 10, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 10, 10, 16, 12);
    ScenarioInit = 1;
    cnc_display_set_scenario_init(1);
    COORDINATE tac = XY_Coord(10 * 256, 8 * 256);
    pr.cpp->Set_Tactical_Position(tac);
    cnc_display_set_tactical_position(pr.rust, tac);
    ScenarioInit = 0;
    cnc_display_set_scenario_init(0);
    compare_all("coord_setup", pr.cpp, pr.rust);
    int pts[][2] = {{10, 10}, {34, 34}, {10 + 24 * 3, 10 + 24 * 2}, {500, 500}, {0, 0}, {10 + 24 * 16, 10}};
    for (size_t i = 0; i < sizeof(pts) / sizeof(pts[0]); i++) {
        int x = pts[i][0], y = pts[i][1];
        check_eq(cnc_display_click_cell_calc(pr.rust, x, y), pr.cpp->Click_Cell_Calc(x, y), "click_cell");
        check_eq((long long)cnc_display_pixel_to_coord(pr.rust, x, y),
                 (long long)pr.cpp->Pixel_To_Coord(x, y), "pixel_to_coord");
    }
    COORDINATE coords[] = {0, XY_Coord(10 * 256, 8 * 256), XY_Coord(12 * 256 + 128, 9 * 256 + 64),
                           XY_Coord(100 * 256, 100 * 256), XY_Coord(10 * 256 - 300, 8 * 256)};
    for (size_t i = 0; i < sizeof(coords) / sizeof(coords[0]); i++) {
        int x1 = -999, y1 = -999, x2 = -999, y2 = -999;
        int r1 = pr.cpp->Coord_To_Pixel(coords[i], x1, y1) ? 1 : 0;
        int r2 = cnc_display_coord_to_pixel(pr.rust, coords[i], &x2, &y2);
        check_eq(r2, r1, "coord_to_pixel ret");
        check_eq(x2, x1, "coord_to_pixel x");
        check_eq(y2, y1, "coord_to_pixel y");
    }
    {
        COORDINATE s1 = XY_Coord(0, 0), d1 = XY_Coord(30 * 256, 20 * 256);
        COORDINATE s2 = s1, d2 = d1;
        int r1 = pr.cpp->Push_Onto_TacMap(s1, d1) ? 1 : 0;
        int r2 = cnc_display_push_onto_tacmap(pr.rust, &s2, &d2);
        check_eq(r2, r1, "push ret");
        check_eq((long long)s2, (long long)s1, "push src");
        check_eq((long long)d2, (long long)d1, "push dst");
        COORDINATE s3 = XY_Coord(0, 0), d3 = 0;
        COORDINATE s4 = s3, d4 = 0;
        check_eq(cnc_display_push_onto_tacmap(pr.rust, &s4, &d4),
                 pr.cpp->Push_Onto_TacMap(s3, d3) ? 1 : 0, "push null ret");
    }
    compare_all("coord_pixel_end", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_scroll()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 10, 8);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 10, 8);
    ScenarioInit = 1;
    cnc_display_set_scenario_init(1);
    pr.cpp->Set_Tactical_Position(XY_Coord(20 * 256, 20 * 256));
    cnc_display_set_tactical_position(pr.rust, XY_Coord(20 * 256, 20 * 256));
    ScenarioInit = 0;
    cnc_display_set_scenario_init(0);
    DirType dirs[] = {DIR_N, DIR_S, DIR_E, DIR_W, DIR_NE, DIR_SW, DIR_NW, DIR_SE};
    for (size_t i = 0; i < sizeof(dirs) / sizeof(dirs[0]); i++) {
        int dist1 = 256, dist2 = 256;
        int r1 = pr.cpp->Scroll_Map(dirs[i], dist1, true) ? 1 : 0;
        int r2 = cnc_display_scroll_map(pr.rust, dirs[i], &dist2, 1);
        check_eq(r2, r1, "scroll ret");
        check_eq(dist2, dist1, "scroll dist");
    }
    compare_all("scroll_dirs", pr.cpp, pr.rust);
    {
        int dist1 = 256, dist2 = 256;
        int r1 = pr.cpp->Scroll_Map(DIR_E, dist1, false) ? 1 : 0;
        int r2 = cnc_display_scroll_map(pr.rust, DIR_E, &dist2, 0);
        check_eq(r2, r1, "scroll dry ret");
        check_eq(dist2, dist1, "scroll dry dist");
        int zd1 = 0, zd2 = 0;
        check_eq(cnc_display_scroll_map(pr.rust, DIR_N, &zd2, 1),
                 pr.cpp->Scroll_Map(DIR_N, zd1, true) ? 1 : 0, "scroll zero ret");
    }
    compare_all("scroll_end", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_shadow_mapcell()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 16, 12);
    HouseClass *ph = fresh_house_cpp(HOUSE_SPAIN);
    void *prh = fresh_house_rust(HOUSE_SPAIN);
    house_set_both(ph, prh, 0, 1);
    PlayerPtr = ph;
    cnc_display_set_player(prh);
    // 3x3 mapped pattern around (10,10), centre unmapped.
    for (int dy = -1; dy <= 1; dy++) {
        for (int dx = -1; dx <= 1; dx++) {
            if (dx == 0 && dy == 0) continue;
            int cell = XY_Cell(10 + dx, 10 + dy);
            pr.cpp->operator[]((CELL)cell).Set_Mapped(ph);
            cnc_display_cell_set_mapped(pr.rust, cell, prh, 1);
        }
    }
    int center = XY_Cell(10, 10);
    check_eq(cnc_display_cell_shadow(pr.rust, center, prh),
             pr.cpp->Cell_Shadow(center, ph), "shadow unmapped");
    int mapped_cell = XY_Cell(11, 10);
    check_eq(cnc_display_cell_shadow(pr.rust, mapped_cell, prh),
             pr.cpp->Cell_Shadow(mapped_cell, ph), "shadow mapped");
    int r1 = pr.cpp->Map_Cell(center, ph, true, true) ? 1 : 0;
    int r2 = cnc_display_map_cell(pr.rust, center, ph ? prh : 0, 1, 1);
    check_eq(r2, r1, "map_cell ret");
    compare_all("map_cell", pr.cpp, pr.rust);
    pr.cpp->Shroud_Cell(center, ph);
    cnc_display_shroud_cell(pr.rust, center, prh);
    compare_all("shroud_cell", pr.cpp, pr.rust);
    pr.cpp->Encroach_Shadow(ph);
    cnc_display_encroach_shadow(pr.rust, prh);
    compare_all("encroach", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_proximity()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 16, 12);
    HouseClass *ph = fresh_house_cpp(HOUSE_SPAIN);
    void *prh = fresh_house_rust(HOUSE_SPAIN);
    PlayerPtr = ph;
    cnc_display_set_player(prh);
    TypePair<BuildingTypeClass> bt = make_building_type_pair();
    type_set_both((TechnoTypeClass *)bt.cpp, bt.rust, 2, 1); // Adjacent=1
    type_set_both((TechnoTypeClass *)bt.cpp, bt.rust, 4, 1); // IsBase
    type_set_both((TechnoTypeClass *)bt.cpp, bt.rust, 5, 2); // Width
    type_set_both((TechnoTypeClass *)bt.cpp, bt.rust, 6, 2); // Height
    ObjPair base = make_object_pair(5, 41);
    obj_set_both(base, 0, XY_Coord(12 * 256, 10 * 256));
    ((TechnoClass *)base.cpp)->House = ph;
    cnc_display_object_set_house(base.rust, prh);
    obj_set_class_both(base, (TechnoTypeClass *)bt.cpp, bt.rust);
    short list[] = {0, 32767};
    int trycell = XY_Cell(10, 10);
    int r1 = pr.cpp->Passes_Proximity_Check((ObjectTypeClass *)bt.cpp, HOUSE_SPAIN, list, trycell) ? 1 : 0;
    int r2 = cnc_display_passes_proximity_check(pr.rust, bt.rust, HOUSE_SPAIN, list, trycell);
    check_eq(r2, r1, "proximity no base");
    // Friendly base two cells east (adjacent to footprint east edge cell).
    int east = XY_Cell(11, 10);
    (*pr.cpp)[(CELL)east].BuildingPtr = (BuildingClass *)base.cpp;
    cnc_display_cell_set_building(pr.rust, east, (BuildingClass *)base.rust);
    r1 = pr.cpp->Passes_Proximity_Check((ObjectTypeClass *)bt.cpp, HOUSE_SPAIN, list, trycell) ? 1 : 0;
    r2 = cnc_display_passes_proximity_check(pr.rust, bt.rust, HOUSE_SPAIN, list, trycell);
    check_eq(r2, r1, "proximity base");
    check_eq(r1, 1, "proximity base true");
    // Wall-adjacent via smudge bib owned by house.
    (*pr.cpp)[(CELL)east].BuildingPtr = 0;
    cnc_display_cell_set_building(pr.rust, east, 0);
    cell_set_both(pr, east, 4, SMUDGE_BIB1);
    cell_set_both(pr, east, 0, HOUSE_SPAIN);
    Stub_Set_Smudge_Bib(SMUDGE_BIB1, 1);
    cnc_display_set_smudge_bib(SMUDGE_BIB1, 1);
    r1 = pr.cpp->Passes_Proximity_Check((ObjectTypeClass *)bt.cpp, HOUSE_SPAIN, list, trycell) ? 1 : 0;
    r2 = cnc_display_passes_proximity_check(pr.rust, bt.rust, HOUSE_SPAIN, list, trycell);
    check_eq(r2, r1, "proximity bib");
    // Debug map short-circuit.
    Debug_Map = true;
    cnc_display_set_debug_map(1);
    check_eq(cnc_display_passes_proximity_check(pr.rust, bt.rust, HOUSE_SPAIN, list, trycell),
             pr.cpp->Passes_Proximity_Check((ObjectTypeClass *)bt.cpp, HOUSE_SPAIN, list, trycell) ? 1 : 0,
             "proximity debug");
    Debug_Map = false;
    cnc_display_set_debug_map(0);
    // Adjacent > 1 via Buildings list distance.
    type_set_both((TechnoTypeClass *)bt.cpp, bt.rust, 2, 5);
    cell_set_both(pr, east, 4, SMUDGE_NONE);
    Buildings.Add((BuildingClass *)base.cpp);
    cnc_display_list_add(2, base.rust);
    r1 = pr.cpp->Passes_Proximity_Check((ObjectTypeClass *)bt.cpp, HOUSE_SPAIN, list, trycell) ? 1 : 0;
    r2 = cnc_display_passes_proximity_check(pr.rust, bt.rust, HOUSE_SPAIN, list, trycell);
    check_eq(r2, r1, "proximity adjacent5");
    compare_all("proximity_end", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_next_prev_calculated()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 16, 12);
    ObjPair o1 = make_object_pair(3, 11);
    ObjPair o2 = make_object_pair(3, 12);
    ObjPair o3 = make_object_pair(3, 13);
    obj_set_both(o1, 15, 1);
    obj_set_both(o2, 15, 0);
    obj_set_both(o3, 15, 1);
    pr.cpp->Submit(o1.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, o1.rust, LAYER_GROUND);
    pr.cpp->Submit(o2.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, o2.rust, LAYER_GROUND);
    pr.cpp->Submit(o3.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, o3.rust, LAYER_GROUND);
    check_eq(object_tag_cpp(pr.cpp->Next_Object(0)), object_tag_cpp((ObjectClass *)cnc_display_next_object(pr.rust, 0)), "next null");
    check_eq(object_tag_cpp(pr.cpp->Next_Object(o1.cpp)), object_tag_cpp((ObjectClass *)cnc_display_next_object(pr.rust, o1.rust)), "next o1");
    check_eq(object_tag_cpp(pr.cpp->Prev_Object(0)), object_tag_cpp((ObjectClass *)cnc_display_prev_object(pr.rust, 0)), "prev null");
    check_eq(object_tag_cpp(pr.cpp->Prev_Object(o3.cpp)), object_tag_cpp((ObjectClass *)cnc_display_prev_object(pr.rust, o3.rust)), "prev o3");
    pr.cpp->Remove(o2.cpp, LAYER_GROUND);
    cnc_display_remove(pr.rust, o2.rust, LAYER_GROUND);
    compare_all("next_prev", pr.cpp, pr.rust);
    // Calculated_Cell: north edge with scripted random.
    int rv[] = {5, 7, 9};
    Stub_Set_Random_Values(rv, 3);
    cnc_display_set_random(rv, 3);
    int c1 = pr.cpp->Calculated_Cell(SOURCE_NORTH, -1, -1, SPEED_FOOT, false, MZONE_NORMAL);
    int c2 = cnc_display_calculated_cell(pr.rust, SOURCE_NORTH, -1, -1, SPEED_FOOT, 0, MZONE_NORMAL);
    check_eq(c2, c1, "calc north");
    Stub_Set_Random_Values(rv, 3);
    cnc_display_set_random(rv, 3);
    c1 = pr.cpp->Calculated_Cell(SOURCE_EAST, -1, -1, SPEED_FOOT, false, MZONE_NORMAL);
    c2 = cnc_display_calculated_cell(pr.rust, SOURCE_EAST, -1, -1, SPEED_FOOT, 0, MZONE_NORMAL);
    check_eq(c2, c1, "calc east");
    // Waypoint-driven edge with zonecheck; block the first north cells.
    int wp_cell = XY_Cell(64, 10);
    Scen.Waypoint[3] = wp_cell;
    cnc_display_set_scen_waypoint(3, wp_cell);
    for (int x = 0; x < 4; x++) {
        int ec = XY_Cell(x, 0);
        cell_set_both(pr, ec, 7, 0);
    }
    c1 = pr.cpp->Calculated_Cell(SOURCE_NORTH, 3, -1, SPEED_FOOT, true, MZONE_NORMAL);
    c2 = cnc_display_calculated_cell(pr.rust, SOURCE_NORTH, 3, -1, SPEED_FOOT, 1, MZONE_NORMAL);
    check_eq(c2, c1, "calc waypoint");
    compare_all("calculated_end", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_spot_center()
{
    reset_case();
    Map.One_Time();
    cnc_display_one_time(cnc_display_map_ptr());
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 10, 8);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 10, 8);
    ScenarioInit = 1;
    cnc_display_set_scenario_init(1);
    pr.cpp->Set_Tactical_Position(XY_Coord(20 * 256, 20 * 256));
    cnc_display_set_tactical_position(pr.rust, XY_Coord(20 * 256, 20 * 256));
    ScenarioInit = 0;
    cnc_display_set_scenario_init(0);
    int cell = XY_Cell(25, 23);
    COORDINATE coord = XY_Coord(25 * 256 + 128, 23 * 256 + 128);
    cnc_display_cell_set_spotfree(pr.rust, cell, 0, 0);
    (*pr.cpp)[(CELL)cell].SpotFree[0] = false;
    check_eq(cnc_display_is_spot_free(pr.rust, coord), pr.cpp->Is_Spot_Free(coord) ? 1 : 0, "spot free centre");
    COORDINATE corner = XY_Coord(25 * 256 + 10, 23 * 256 + 10);
    check_eq(cnc_display_is_spot_free(pr.rust, corner), pr.cpp->Is_Spot_Free(corner) ? 1 : 0, "spot free corner");
    check_eq((long long)cnc_display_closest_free_spot(pr.rust, coord, 0),
             (long long)pr.cpp->Closest_Free_Spot(coord, false), "closest self");
    cnc_display_cell_set_closest(pr.rust, cell, XY_Coord(25 * 256 + 64, 23 * 256 + 64), 1);
    (*pr.cpp)[(CELL)cell].ClosestFreeValue = XY_Coord(25 * 256 + 64, 23 * 256 + 64);
    (*pr.cpp)[(CELL)cell].HasClosestFree = true;
    check_eq((long long)cnc_display_closest_free_spot(pr.rust, coord, 0),
             (long long)pr.cpp->Closest_Free_Spot(coord, false), "closest set");
    check_eq((long long)cnc_display_closest_free_spot(pr.rust, HIGH_COORD_MASK, 0),
             (long long)pr.cpp->Closest_Free_Spot(HIGH_COORD_MASK, false), "closest high");
    ObjPair s1 = make_object_pair(3, 21);
    ObjPair s2 = make_object_pair(3, 22);
    obj_set_both(s1, 1, XY_Coord(30 * 256, 30 * 256));
    obj_set_both(s2, 1, XY_Coord(34 * 256, 28 * 256));
    CurrentObject.Add(s1.cpp);
    cnc_display_list_add(6, s1.rust);
    CurrentObject.Add(s2.cpp);
    cnc_display_list_add(6, s2.rust);
    unsigned r1 = pr.cpp->Center_Map(0);
    unsigned r2 = cnc_display_center_map(pr.rust, 0);
    check_eq((long long)r2, (long long)r1, "center_map ret");
    unsigned ov = XY_Coord(50 * 256, 40 * 256);
    r1 = pr.cpp->Center_Map(ov);
    r2 = cnc_display_center_map(pr.rust, ov);
    check_eq((long long)r2, (long long)r1, "center_map override");
    compare_all("spot_center_end", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_select_these()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 16, 12);
    pr.cpp->TacticalCoord = 0;
    pr.cpp->DesiredTacticalCoord = 0;
    cnc_display_set_tactical_coord(pr.rust, 0);
    HouseClass *ph = fresh_house_cpp(HOUSE_SPAIN);
    void *prh = fresh_house_rust(HOUSE_SPAIN);
    house_set_both(ph, prh, 1, 1);
    house_set_both(ph, prh, 2, 1);
    PlayerPtr = ph;
    cnc_display_set_player(prh);
    TypePair<TechnoTypeClass> tt = make_techno_type_pair();
    type_set_both((TechnoTypeClass *)tt.cpp, tt.rust, 0, 1);
    ObjPair u1 = make_object_pair(3, 31);
    obj_set_both(u1, 1, XY_Coord(300, 300));
    obj_set_both(u1, 8, HOUSE_SPAIN);
    ((TechnoClass *)u1.cpp)->House = ph;
    cnc_display_object_set_house(u1.rust, prh);
    obj_set_class_both(u1, (TechnoTypeClass *)tt.cpp, tt.rust);
    ObjPair u2 = make_object_pair(3, 32);
    obj_set_both(u2, 1, XY_Coord(5000, 5000));
    obj_set_both(u2, 8, HOUSE_SPAIN);
    ((TechnoClass *)u2.cpp)->House = ph;
    cnc_display_object_set_house(u2.rust, prh);
    obj_set_class_both(u2, (TechnoTypeClass *)tt.cpp, tt.rust);
    ObjPair b1 = make_object_pair(5, 33);
    obj_set_both(b1, 1, XY_Coord(400, 400));
    obj_set_both(b1, 8, HOUSE_SPAIN);
    ((TechnoClass *)b1.cpp)->House = ph;
    cnc_display_object_set_house(b1.rust, prh);
    obj_set_class_both(b1, (TechnoTypeClass *)tt.cpp, tt.rust);
    ObjPair cl = make_object_pair(3, 34);
    obj_set_both(cl, 1, XY_Coord(350, 350));
    obj_set_both(cl, 8, HOUSE_SPAIN);
    techno_set_both(cl, 0, 1);
    ((TechnoClass *)cl.cpp)->House = ph;
    cnc_display_object_set_house(cl.rust, prh);
    obj_set_class_both(cl, (TechnoTypeClass *)tt.cpp, tt.rust);
    ObjPair air = make_object_pair(6, 35);
    obj_set_both(air, 1, XY_Coord(320, 320));
    obj_set_both(air, 8, HOUSE_SPAIN);
    ((TechnoClass *)air.cpp)->House = ph;
    cnc_display_object_set_house(air.rust, prh);
    obj_set_class_both(air, (TechnoTypeClass *)tt.cpp, tt.rust);
    pr.cpp->Submit(u1.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, u1.rust, LAYER_GROUND);
    pr.cpp->Submit(u2.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, u2.rust, LAYER_GROUND);
    pr.cpp->Submit(b1.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, b1.rust, LAYER_GROUND);
    pr.cpp->Submit(cl.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, cl.rust, LAYER_GROUND);
    Aircraft.Add((AircraftClass *)air.cpp);
    cnc_display_list_add(4, air.rust);
    pr.cpp->Select_These(XYP_Coord(0, 0), XYP_Coord(240, 240), false);
    cnc_display_select_these(pr.rust, XYP_Coord(0, 0), XYP_Coord(240, 240), 0);
    compare_all("select_box", pr.cpp, pr.rust);
    // Non-player-controlled unit in the box is removed again.
    HouseClass *oh = fresh_house_cpp(HOUSE_USSR);
    void *pr_oh = fresh_house_rust(HOUSE_USSR);
    house_set_both(oh, pr_oh, 2, 1);
    ObjPair u3 = make_object_pair(3, 36);
    obj_set_both(u3, 1, XY_Coord(310, 310));
    obj_set_both(u3, 8, HOUSE_USSR);
    ((TechnoClass *)u3.cpp)->House = oh;
    cnc_display_object_set_house(u3.rust, pr_oh);
    obj_set_class_both(u3, (TechnoTypeClass *)tt.cpp, tt.rust);
    pr.cpp->Submit(u3.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, u3.rust, LAYER_GROUND);
    pr.cpp->Select_These(XYP_Coord(0, 0), XYP_Coord(240, 240), false);
    cnc_display_select_these(pr.rust, XYP_Coord(0, 0), XYP_Coord(240, 240), 0);
    compare_all("select_mixed", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_mouse_modes()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    HouseClass *ph = fresh_house_cpp(HOUSE_SPAIN);
    void *prh = fresh_house_rust(HOUSE_SPAIN);
    house_set_both(ph, prh, 4, 1);
    PlayerPtr = ph;
    cnc_display_set_player(prh);
    pr.cpp->Sell_Mode_Control(1);
    cnc_display_sell_mode_control(pr.rust, 1);
    compare_all("sell_on", pr.cpp, pr.rust);
    pr.cpp->Sell_Mode_Control(-1);
    cnc_display_sell_mode_control(pr.rust, -1);
    compare_all("sell_toggle_off", pr.cpp, pr.rust);
    pr.cpp->Repair_Mode_Control(1);
    cnc_display_repair_mode_control(pr.rust, 1);
    compare_all("repair_on", pr.cpp, pr.rust);
    pr.cpp->Mouse_Right_Press();
    cnc_display_mouse_right_press(pr.rust);
    compare_all("right_press_cancel", pr.cpp, pr.rust);
    // Pending object blocks mode changes.
    TypePair<BuildingTypeClass> bt = make_building_type_pair();
    pr.cpp->PendingObject = (ObjectTypeClass *)bt.cpp;
    cnc_display_set_pending(pr.rust, 0, bt.rust, HOUSE_NONE);
    pr.cpp->Sell_Mode_Control(1);
    cnc_display_sell_mode_control(pr.rust, 1);
    compare_all("sell_blocked_pending", pr.cpp, pr.rust);
    pr.cpp->Mouse_Right_Press();
    cnc_display_mouse_right_press(pr.rust);
    compare_all("right_press_pending_clear", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_mouse_up_shapes()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    int cell = XY_Cell(10, 10);
    ActionType actions[] = {ACTION_NONE, ACTION_SELECT, ACTION_MOVE, ACTION_NOMOVE,
                            ACTION_ATTACK, ACTION_REPAIR, ACTION_NO_REPAIR, ACTION_SELL,
                            ACTION_NO_SELL, ACTION_NUKE_BOMB, ACTION_CHRONO2, ACTION_HEAL,
                            ACTION_SELF, ACTION_ENTER, ACTION_HARVEST, ACTION_SABOTAGE,
                            ACTION_NO_DEPLOY, ACTION_GUARD_AREA, ACTION_GREPAIR, ACTION_DAMAGE};
    for (size_t i = 0; i < sizeof(actions) / sizeof(actions[0]); i++) {
        pr.cpp->Mouse_Left_Up(cell, true, 0, actions[i], false);
        cnc_display_mouse_left_up(pr.rust, cell, 1, 0, actions[i], 0);
        pr.cpp->Mouse_Left_Up(cell, false, 0, actions[i], false);
        cnc_display_mouse_left_up(pr.rust, cell, 0, 0, actions[i], 0);
    }
    compare_all("mouse_up_sweep", pr.cpp, pr.rust);
    // NOMOVE in shadow with a selected aircraft vs ground unit.
    ObjPair air = make_object_pair(6, 51);
    obj_set_both(air, 2, RTTI_AIRCRAFT);
    CurrentObject.Add(air.cpp);
    cnc_display_list_add(6, air.rust);
    pr.cpp->Mouse_Left_Up(cell, true, 0, ACTION_NOMOVE, false);
    cnc_display_mouse_left_up(pr.rust, cell, 1, 0, ACTION_NOMOVE, 0);
    compare_all("mouse_up_aircraft_nomove", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_mouse_press_release()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 16, 12);
    pr.cpp->Mouse_Left_Press(10, 10);
    cnc_display_mouse_left_press(pr.rust, 10, 10);
    pr.cpp->Mouse_Left_Held(12, 12);
    cnc_display_mouse_left_held(pr.rust, 12, 12);
    compare_all("rubber_tentative", pr.cpp, pr.rust);
    pr.cpp->Mouse_Left_Held(30, 10);
    cnc_display_mouse_left_held(pr.rust, 30, 10);
    compare_all("rubber_active", pr.cpp, pr.rust);
    int cell = pr.cpp->Click_Cell_Calc(30, 10);
    int rcell = cnc_display_click_cell_calc(pr.rust, 30, 10);
    check_eq(rcell, cell, "rubber click cell");
    pr.cpp->Mouse_Left_Release(cell, 30, 10, 0, ACTION_NONE, false);
    cnc_display_mouse_left_release(pr.rust, rcell, 30, 10, 0, ACTION_NONE, 0);
    compare_all("rubber_release", pr.cpp, pr.rust);
    // Pending placement: proximity ok -> PLACE event; not ok -> VOX_DEPLOY.
    ObjPair pend = make_object_pair(5, 61);
    obj_set_both(pend, 5, 1);
    obj_set_both(pend, 2, RTTI_BUILDING);
    TypePair<BuildingTypeClass> bt = make_building_type_pair();
    pr.cpp->PendingObjectPtr = (ObjectClass *)pend.cpp;
    pr.cpp->PendingObject = (ObjectTypeClass *)bt.cpp;
    pr.cpp->PendingHouse = HOUSE_SPAIN;
    pr.cpp->ProximityCheck = true;
    cnc_display_set_pending(pr.rust, pend.rust, bt.rust, HOUSE_SPAIN);
    cnc_display_set_proximity(pr.rust, 1);
    pr.cpp->Mouse_Left_Release(cell, 30, 10, 0, ACTION_NONE, false);
    cnc_display_mouse_left_release(pr.rust, cell, 30, 10, 0, ACTION_NONE, 0);
    compare_all("pending_place", pr.cpp, pr.rust);
    pr.cpp->ProximityCheck = false;
    cnc_display_set_proximity(pr.rust, 0);
    pr.cpp->Mouse_Left_Release(cell, 30, 10, 0, ACTION_NONE, false);
    cnc_display_mouse_left_release(pr.rust, cell, 30, 10, 0, ACTION_NONE, 0);
    compare_all("pending_no_place", pr.cpp, pr.rust);
    pr.cpp->PendingObjectPtr = 0;
    pr.cpp->PendingObject = 0;
    pr.cpp->PendingHouse = HOUSE_NONE;
    cnc_display_set_pending(pr.rust, 0, 0, HOUSE_NONE);
    // Select via release.
    TypePair<TechnoTypeClass> tt = make_techno_type_pair();
    type_set_both((TechnoTypeClass *)tt.cpp, tt.rust, 0, 1);
    ObjPair sel = make_object_pair(3, 62);
    obj_set_class_both(sel, (TechnoTypeClass *)tt.cpp, tt.rust);
    pr.cpp->Mouse_Left_Release(cell, 30, 10, sel.cpp, ACTION_SELECT, false);
    cnc_display_mouse_left_release(pr.rust, cell, 30, 10, sel.rust, ACTION_SELECT, 0);
    compare_all("release_select", pr.cpp, pr.rust);
    check_eq(cnc_display_object_get(sel.rust, 1), sel.cpp->SelectCount, "select count");
    // Toggle off.
    pr.cpp->Mouse_Left_Release(cell, 30, 10, sel.cpp, ACTION_TOGGLE_SELECT, false);
    cnc_display_mouse_left_release(pr.rust, cell, 30, 10, sel.rust, ACTION_TOGGLE_SELECT, 0);
    compare_all("release_toggle", pr.cpp, pr.rust);
    check_eq(cnc_display_object_get(sel.rust, 2), sel.cpp->UnselectCount, "unselect count");
    free_display_pair(pr);
}

static void case_formation_release()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 16, 12);
    TypePair<TechnoTypeClass> tt = make_techno_type_pair();
    type_set_both((TechnoTypeClass *)tt.cpp, tt.rust, 8, MPH_MEDIUM);
    type_set_both((TechnoTypeClass *)tt.cpp, tt.rust, 9, SPEED_TRACK);
    ObjPair f1 = make_object_pair(3, 71);
    ObjPair f2 = make_object_pair(3, 72);
    foot_set_both(f1, 0, 5);
    foot_set_both(f1, 1, 1);
    foot_set_both(f2, 0, 5);
    foot_set_both(f2, 1, 1);
    obj_set_class_both(f1, (TechnoTypeClass *)tt.cpp, tt.rust);
    obj_set_class_both(f2, (TechnoTypeClass *)tt.cpp, tt.rust);
    obj_set_both(f1, 13, 1);
    obj_set_both(f2, 13, 1);
    CurrentObject.Add(f1.cpp);
    cnc_display_list_add(6, f1.rust);
    CurrentObject.Add(f2.cpp);
    cnc_display_list_add(6, f2.rust);
    f1.cpp->SelectedByPlayer = true;
    f2.cpp->SelectedByPlayer = true;
    int cell = XY_Cell(8, 8);
    pr.cpp->Mouse_Left_Release(cell, 100, 100, 0, ACTION_MOVE, false);
    cnc_display_mouse_left_release(pr.rust, cell, 100, 100, 0, ACTION_MOVE, 0);
    compare_all("formation_move", pr.cpp, pr.rust);
    check_eq(cnc_display_object_get(f1.rust, 0), f1.cpp->ClickCount, "formation click f1");
    check_eq(cnc_display_object_get(f2.rust, 0), f2.cpp->ClickCount, "formation click f2");
    // Repair/sell/special events through Mouse_Left_Release.
    ObjPair bld = make_object_pair(5, 73);
    obj_set_both(bld, 2, RTTI_BUILDING);
    obj_set_both(bld, 9, 0x1234);
    pr.cpp->Mouse_Left_Release(cell, 100, 100, bld.cpp, ACTION_REPAIR, false);
    cnc_display_mouse_left_release(pr.rust, cell, 100, 100, bld.rust, ACTION_REPAIR, 0);
    compare_all("release_repair_event", pr.cpp, pr.rust);
    pr.cpp->Mouse_Left_Release(cell, 100, 100, bld.cpp, ACTION_SELL, false);
    cnc_display_mouse_left_release(pr.rust, cell, 100, 100, bld.rust, ACTION_SELL, 0);
    compare_all("release_sell_event", pr.cpp, pr.rust);
    pr.cpp->Mouse_Left_Release(cell, 100, 100, 0, ACTION_NUKE_BOMB, false);
    cnc_display_mouse_left_release(pr.rust, cell, 100, 100, 0, ACTION_NUKE_BOMB, 0);
    compare_all("release_nuke_event", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_tactical()
{
    reset_case();
    DisplayClass *cd = &Map;
    void *rd = cnc_display_map_ptr();
    // Fresh global Map state on both sides.
    cd->Array.Resize(MAP_CELL_TOTAL);
    cnc_display_array_resize(rd, MAP_CELL_TOTAL);
    cd->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(rd, 0, 0, 128, 128);
    cd->Set_View_Dimensions(0, 0, 16, 12);
    cnc_display_set_view_dimensions(rd, 0, 0, 16, 12);
    cd->TacticalCoord = 0;
    cd->DesiredTacticalCoord = 0;
    cnc_display_set_tactical_coord(rd, 0);
    HouseClass *ph = fresh_house_cpp(HOUSE_SPAIN);
    void *prh = fresh_house_rust(HOUSE_SPAIN);
    PlayerPtr = ph;
    cnc_display_set_player(prh);
    // Map the cell under the mouse so it is not shadow.
    int cell = XY_Cell(3, 3);
    cd->operator[]((CELL)cell).Set_Mapped(ph);
    cnc_display_cell_set_mapped(rd, cell, prh, 1);
    cd->Set_Cursor_Pos(cell);
    cnc_display_set_cursor_pos(rd, cell);
    Stub_MouseX = 24 * 3 + 5;
    Stub_MouseY = 24 * 3 + 5;
    cnc_display_set_mouse(24 * 3 + 5, 24 * 3 + 5);
    int key = 0;
    int r1 = DisplayClass::TacButton.Action(LEFTUP, *(KeyNumType *)&key);
    int r2 = cnc_display_tactical_action(LEFTUP, &key);
    check_eq(r2, r1, "tactical leftup ret");
    compare_all("tactical_leftup", cd, rd);
    // Right press cancels selection.
    ObjPair sel = make_object_pair(3, 81);
    obj_set_both(sel, 13, 1);
    CurrentObject.Add(sel.cpp);
    cnc_display_list_add(6, sel.rust);
    sel.cpp->SelectedByPlayer = true;
    cnc_display_set_keyboard_q(24 * 3 + 5, 24 * 3 + 5);
    Keyboard->MouseQX = 24 * 3 + 5;
    Keyboard->MouseQY = 24 * 3 + 5;
    r1 = DisplayClass::TacButton.Action(RIGHTPRESS, *(KeyNumType *)&key);
    r2 = cnc_display_tactical_action(RIGHTPRESS, &key);
    check_eq(r2, r1, "tactical rightpress ret");
    compare_all("tactical_rightpress", cd, rd);
    // Selection_At_Mouse with a close object, shift off then on.
    ObjPair tgt = make_object_pair(3, 82);
    TypePair<TechnoTypeClass> tt = make_techno_type_pair();
    type_set_both((TechnoTypeClass *)tt.cpp, tt.rust, 0, 1);
    obj_set_class_both(tgt, (TechnoTypeClass *)tt.cpp, tt.rust);
    obj_set_both(tgt, 13, 1);
    tgt.cpp->SelectedByPlayer = true;
    CurrentObject.Add(tgt.cpp);
    cnc_display_list_add(6, tgt.rust);
    cd->CloseObjectValue = tgt.cpp;
    cnc_display_map_set_close_object(rd, tgt.rust);
    Stub_MouseX = 24 * 3 + 5;
    Stub_MouseY = 24 * 3 + 5;
    cnc_display_set_mouse(24 * 3 + 5, 24 * 3 + 5);
    r1 = DisplayClass::TacButton.Selection_At_Mouse(LEFTUP, *(KeyNumType *)&key);
    r2 = cnc_display_tactical_selection(LEFTUP, &key);
    check_eq(r2, r1, "tactical selection ret");
    compare_all("tactical_selection", cd, rd);
    cnc_display_set_shift(1);
    Stub_ShiftDown = 1;
    r1 = DisplayClass::TacButton.Selection_At_Mouse(LEFTUP, *(KeyNumType *)&key);
    r2 = cnc_display_tactical_selection(LEFTUP, &key);
    check_eq(r2, r1, "tactical selection shift ret");
    compare_all("tactical_selection_shift", cd, rd);
}

static void case_ini_roundtrip()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    CCINIClass *ini_cpp = new CCINIClass();
    void *ini_rust = cnc_display_ini_new();
    TypePair<TriggerTypeClass> tt = make_trigger_type_pair();
    tt.cpp->Id = 7;
    // Rust trigger type Id field is at offset 0 (int).
    *(int *)tt.rust = 7;
    ini_cpp->Stub_Set_Int("Map", "X", 2);
    cnc_display_ini_set_int(ini_rust, "Map", "X", 2);
    ini_cpp->Stub_Set_Int("Map", "Y", 3);
    cnc_display_ini_set_int(ini_rust, "Map", "Y", 3);
    ini_cpp->Stub_Set_Int("Map", "Width", 50);
    cnc_display_ini_set_int(ini_rust, "Map", "Width", 50);
    ini_cpp->Stub_Set_Int("Map", "Height", 40);
    cnc_display_ini_set_int(ini_rust, "Map", "Height", 40);
    ini_cpp->Stub_Set_Int("Map", "Theater", THEATER_SNOW);
    cnc_display_ini_set_int(ini_rust, "Map", "Theater", THEATER_SNOW);
    ini_cpp->Stub_Set_Int("Waypoints", "98", 1234);
    cnc_display_ini_set_int(ini_rust, "Waypoints", "98", 1234);
    ini_cpp->Stub_Set_Int("Waypoints", "3", 777);
    cnc_display_ini_set_int(ini_rust, "Waypoints", "3", 777);
    ini_cpp->Stub_Set_Entry("CellTriggers", "500", tt.cpp);
    cnc_display_ini_set_entry(ini_rust, "CellTriggers", "500", tt.rust);
    unsigned char uu[] = {1, 2, 3, 4, 5};
    ini_cpp->Stub_Set_UUBlock("MapPack", uu, 5);
    cnc_display_ini_set_uu(ini_rust, "MapPack", uu, 5);
    pr.cpp->Read_INI(*ini_cpp);
    cnc_display_read_ini(pr.rust, ini_rust);
    compare_all("read_ini", pr.cpp, pr.rust);
    CCINIClass *out_cpp = new CCINIClass();
    void *out_rust = cnc_display_ini_new();
    pr.cpp->Write_INI(*out_cpp);
    cnc_display_write_ini(pr.rust, out_rust);
    compare_all("write_ini", pr.cpp, pr.rust);
    check_eq(cnc_display_ini_get_int(out_rust, "Map", "Width", -1),
             out_cpp->Get_Int("Map", "Width", -1), "write width");
    check_eq(cnc_display_ini_get_int(out_rust, "Waypoints", "98", -1),
             out_cpp->Get_Int("Waypoints", "98", -1), "write waypoint98");
    free_display_pair(pr);
    delete ini_cpp;
    delete out_cpp;
    cnc_display_ini_free(ini_rust);
    cnc_display_ini_free(out_rust);
}

static void case_look_helpers()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    HouseClass *ph = fresh_house_cpp(HOUSE_SPAIN);
    void *prh = fresh_house_rust(HOUSE_SPAIN);
    house_set_both(ph, prh, 1, 1);
    house_set_both(ph, prh, 2, 1);
    PlayerPtr = ph;
    cnc_display_set_player(prh);
    HouseClass *oh = fresh_house_cpp(HOUSE_USSR);
    void *pr_oh = fresh_house_rust(HOUSE_USSR);
    house_set_both(oh, pr_oh, 2, 1);
    // oh is ally of ph: AllyMask bit (HOUSE_SPAIN+1)=1 on oh.
    house_set_both(oh, pr_oh, 7, 1 << (HOUSE_SPAIN + 1));
    Rule.IsAllyReveal = true;
    cnc_display_set_rule_ally_reveal(1);
    ObjPair t1 = make_object_pair(3, 91);
    obj_set_both(t1, 1, XY_Coord(100, 100));
    techno_set_both(t1, 2, 1);
    ((TechnoClass *)t1.cpp)->House = ph;
    cnc_display_object_set_house(t1.rust, prh);
    ObjPair b1 = make_object_pair(5, 92);
    obj_set_both(b1, 1, XY_Coord(200, 200));
    ((TechnoClass *)b1.cpp)->House = oh;
    cnc_display_object_set_house(b1.rust, pr_oh);
    ObjPair t2 = make_object_pair(3, 93);
    obj_set_both(t2, 1, XY_Coord(300, 300));
    techno_set_both(t2, 2, 1);
    ((TechnoClass *)t2.cpp)->House = oh;
    cnc_display_object_set_house(t2.rust, pr_oh);
    pr.cpp->Submit(t1.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, t1.rust, LAYER_GROUND);
    pr.cpp->Submit(b1.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, b1.rust, LAYER_GROUND);
    pr.cpp->Submit(t2.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, t2.rust, LAYER_GROUND);
    pr.cpp->All_To_Look(ph, false);
    cnc_display_all_to_look(pr.rust, prh, 0);
    check_eq(cnc_display_object_get(t1.rust, 3), t1.cpp->LookCount, "look t1");
    check_eq(cnc_display_object_get(b1.rust, 3), b1.cpp->LookCount, "look b1 ally");
    check_eq(cnc_display_object_get(t2.rust, 3), t2.cpp->LookCount, "look t2");
    compare_all("all_to_look", pr.cpp, pr.rust);
    // Constrained_Look (non-GlyphX session): player-control techno in range.
    TypePair<TechnoTypeClass> tt = make_techno_type_pair();
    type_set_both((TechnoTypeClass *)tt.cpp, tt.rust, 10, 5);
    techno_set_both(t1, 3, 1);
    obj_set_class_both(t1, (TechnoTypeClass *)tt.cpp, tt.rust);
    obj_set_class_both(b1, (TechnoTypeClass *)tt.cpp, tt.rust);
    pr.cpp->Constrained_Look(t1.cpp->Center_Coord(), 100, ph);
    cnc_display_constrained_look(pr.rust, XY_Coord(100, 100), 100, prh);
    check_eq(cnc_display_object_get(t1.rust, 3), t1.cpp->LookCount, "constrained look t1");
    compare_all("constrained_look", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_draw_and_ai()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(0, 0, 4, 3);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 4, 3);
    ScenarioInit = 1;
    cnc_display_set_scenario_init(1);
    pr.cpp->Set_Tactical_Position(XY_Coord(5 * 256, 5 * 256));
    cnc_display_set_tactical_position(pr.rust, XY_Coord(5 * 256, 5 * 256));
    ScenarioInit = 0;
    cnc_display_set_scenario_init(0);
    ObjPair drawn = make_object_pair(3, 95);
    obj_set_both(drawn, 5, 1);
    pr.cpp->Submit(drawn.cpp, LAYER_GROUND);
    cnc_display_submit(pr.rust, drawn.rust, LAYER_GROUND);
    pr.cpp->Flag_Cell(1234);
    cnc_display_flag_cell(pr.rust, 1234);
    check_eq(cnc_display_is_cell_flagged(pr.rust, 1234), pr.cpp->Is_Cell_Flagged(1234) ? 1 : 0, "flagged");
    pr.cpp->Draw_It(false);
    cnc_display_draw_it(pr.rust, 0);
    compare_all("draw_first", pr.cpp, pr.rust);
    check_eq(cnc_display_object_get(drawn.rust, 5), drawn.cpp->RenderCount, "draw render count");
    // Desired moved but not committed; forced redraw.
    ScenarioInit = 0;
    cnc_display_set_scenario_init(0);
    pr.cpp->Set_Tactical_Position(XY_Coord(6 * 256, 5 * 256));
    cnc_display_set_tactical_position(pr.rust, XY_Coord(6 * 256, 5 * 256));
    pr.cpp->Draw_It(true);
    cnc_display_draw_it(pr.rust, 1);
    compare_all("draw_forced", pr.cpp, pr.rust);
    // AI rubber-band release when the mouse leaves the tactical area.
    pr.cpp->Set_View_Dimensions(0, 0, 4, 3);
    cnc_display_set_view_dimensions(pr.rust, 0, 0, 4, 3);
    pr.cpp->IsRubberBand = true;
    pr.cpp->BandX = 0;
    pr.cpp->BandY = 0;
    pr.cpp->NewX = 10;
    pr.cpp->NewY = 10;
    cnc_display_set_band(pr.rust, 0, 0, 10, 10, 1);
    Stub_MouseX = 5000;
    Stub_MouseY = 5000;
    cnc_display_set_mouse(5000, 5000);
    KeyNumType key = KN_NONE;
    KeyNumType key2 = KN_NONE;
    pr.cpp->AI(key, 5000, 5000);
    cnc_display_ai(pr.rust, (int *)&key2, 5000, 5000);
    compare_all("ai_rubber_release", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_compute_start()
{
    reset_case();
    Pair pr = make_display_pair();
    ObjPair inf = make_object_pair(4, 101);
    ObjPair unit = make_object_pair(3, 102);
    ObjPair bldg = make_object_pair(5, 103);
    ObjPair ves = make_object_pair(7, 104);
    ObjPair limbo = make_object_pair(3, 105);
    obj_set_both(inf, 0, XY_Coord(10 * 256, 20 * 256));
    obj_set_both(inf, 14, 1);
    obj_set_both(unit, 0, XY_Coord(30 * 256, 40 * 256));
    obj_set_both(unit, 14, 1);
    obj_set_both(bldg, 0, XY_Coord(50 * 256, 60 * 256));
    obj_set_both(bldg, 14, 1);
    obj_set_both(ves, 0, XY_Coord(70 * 256, 80 * 256));
    obj_set_both(ves, 14, 1);
    obj_set_both(limbo, 0, XY_Coord(90 * 256, 90 * 256));
    obj_set_both(limbo, 14, 1);
    obj_set_both(limbo, 6, 1);
    Infantry.Add((InfantryClass *)inf.cpp);
    cnc_display_list_add(0, inf.rust);
    Units.Add((UnitClass *)unit.cpp);
    cnc_display_list_add(1, unit.rust);
    Buildings.Add((BuildingClass *)bldg.cpp);
    cnc_display_list_add(2, bldg.rust);
    Vessels.Add((VesselClass *)ves.cpp);
    cnc_display_list_add(3, ves.rust);
    Units.Add((UnitClass *)limbo.cpp);
    cnc_display_list_add(1, limbo.rust);
    int32_t x1 = -1, y1 = -1;
    int32_t x2 = -1, y2 = -1;
    pr.cpp->Compute_Start_Pos(x1, y1);
    cnc_display_compute_start_pos(pr.rust, &x2, &y2);
    check_eq(x2, x1, "start pos x");
    check_eq(y2, y1, "start pos y");
    compare_all("compute_start", pr.cpp, pr.rust);
    free_display_pair(pr);
}

static void case_text_overlap()
{
    reset_case();
    Pair pr = make_display_pair();
    pr.cpp->One_Time();
    cnc_display_one_time(pr.rust);
    pr.cpp->Set_Map_Dimensions(0, 0, 128, 128);
    cnc_display_set_map_dimensions(pr.rust, 0, 0, 128, 128);
    pr.cpp->Set_View_Dimensions(10, 10, 16, 12);
    cnc_display_set_view_dimensions(pr.rust, 10, 10, 16, 12);
    ScenarioInit = 1;
    cnc_display_set_scenario_init(1);
    pr.cpp->Set_Tactical_Position(XY_Coord(0, 0));
    cnc_display_set_tactical_position(pr.rust, XY_Coord(0, 0));
    ScenarioInit = 0;
    cnc_display_set_scenario_init(0);
    short out1[64], out2[64];
    std::memset(out1, 0, sizeof(out1));
    std::memset(out2, 0, sizeof(out2));
    short const *p1 = pr.cpp->Text_Overlap_List("HELLO", 10 + 48, 10 + 72);
    int n1 = 0;
    while (n1 < 64) { out1[n1] = p1[n1]; if (p1[n1] == 32767) break; n1++; }
    n1++;
    int n2 = cnc_display_text_overlap_list(pr.rust, "HELLO", 10 + 48, 10 + 72, out2, 64);
    check_eq(n2, n1, "text overlap len");
    check(std::memcmp(out1, out2, sizeof(short) * n1) == 0, "text overlap contents");
    // Spilling into the sidebar.
    p1 = pr.cpp->Text_Overlap_List("HELLO WORLD THIS IS LONG", 10 + 24 * 15, 10 + 24);
    std::memset(out1, 0, sizeof(out1));
    n1 = 0;
    while (n1 < 64) { out1[n1] = p1[n1]; if (p1[n1] == 32767) break; n1++; }
    n1++;
    n2 = cnc_display_text_overlap_list(pr.rust, "HELLO WORLD THIS IS LONG", 10 + 24 * 15, 10 + 24, out2, 64);
    check_eq(n2, n1, "text overlap spill len");
    check(std::memcmp(out1, out2, sizeof(short) * n1) == 0, "text overlap spill contents");
    compare_all("text_overlap_end", pr.cpp, pr.rust);
    free_display_pair(pr);
}

int main()
{
    cnc_display_setup_globals();
    case_ctor_and_view();
    case_one_time_init();
    case_init_theater();
    case_cursor();
    case_coord_pixel();
    case_scroll();
    case_shadow_mapcell();
    case_proximity();
    case_next_prev_calculated();
    case_spot_center();
    case_select_these();
    case_mouse_modes();
    case_mouse_up_shapes();
    case_mouse_press_release();
    case_formation_release();
    case_tactical();
    case_ini_roundtrip();
    case_look_helpers();
    case_draw_and_ai();
    case_compute_start();
    case_text_overlap();
    std::printf("display_diff: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures ? 1 : 0;
}
