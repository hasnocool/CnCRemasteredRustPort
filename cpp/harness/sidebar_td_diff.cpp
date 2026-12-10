// Differential test: the Red Alert sidebar from TIBERIANDAWN/SIDEBAR.CPP
// vs the cpp2rust translation.
//
// `SIDEBAR.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines
// shipped`, the unit is 1092 own live lines reaching BuildingClass,
// ControlClass, EventClass, FactoryClass, GadgetClass, InitClass,
// NoInitClass, ObjectTypeClass, PaletteClass, PowerClass, SBGadgetClass,
// SelectClass, ShapeButtonClass, SidebarClass, StripClass, TechnoClass
// and TechnoTypeClass; `tools/prepare_sidebar_td.py` routes the umbrellas
// at `cpp/extracted/sidebar_td/sidebarstub.h` (+ `sidebarmapstub.h` for
// `Map`), whose recorder closure is translated with the unit, so both
// halves run the same closure and this harness compares the module's
// own logic.
//
// What is swept (lockstep on both sides; sidebar snapshot + statics
// snapshot + recorder snapshot compared after every case): the shipped
// constructor state (flags, window rect, strip origins, button statics);
// One_Time MFCD sequence and window scaling; Init_IO button fields and
// the zoom-enable gate; Add routing/speech/gates; the Activate <100
// early-return quirk and the >=100 deactivate side effects; Refresh_Cells;
// Activate_Repair/Upgrade/Demolish toggles; scroll bounds and the strip
// AI scroll/flash/completion logic; Factory_Link/Abandon at both levels;
// Recalc phases incl. the GlyphX game early-out; strip Draw_It cameo,
// darken/ghost, production clock and PIP_READY paths;
// sidebar Draw_It/AI; SelectClass::Action tech, factory and special
// paths; SBGadgetClass::Action; TD SPC Ion/Nuke/Air paths;
// Init_Theater under _RETRIEVE (CCFile read).
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   cargo build --release --manifest-path rust/Cargo.toml -p cnc_sidebar_td_td
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/sidebar_td \
//     -isystem cpp/win32shim cpp/harness/sidebar_diff.cpp \
//     cpp/extracted/sidebar_td/sidebar.cpp \
//     cpp/extracted/sidebar_td/sidebarstub.cpp \
//     rust/target/release/libcnc_sidebar_td_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_sidebar_td_diff && /tmp/cnc_sidebar_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#define private public
#define protected public
#include "sidebar_td.h"
#undef protected
#undef private

// TD SIDEBAR.H declares SidebarClass::Code_Pointers/Decode_Pointers
// virtuals that TD SIDEBAR.CPP never defines; the C++ vtable needs
// bodies to link. Empty harness-only definitions (never called: the
// Rust translation likewise has no such methods).
void SidebarClass::Code_Pointers(void) {}
void SidebarClass::Decode_Pointers(void) {}

// C ABI of the Rust translation (`rust/cnc_sidebar_td_td/src/lib.rs`).
extern "C" {
void *cnc_sidebar_td_new();
void cnc_sidebar_td_free(void *sb);
void cnc_sidebar_td_one_time(void *sb);
void cnc_sidebar_td_init_clear(void *sb);
void cnc_sidebar_td_init_io(void *sb);
void cnc_sidebar_td_init_theater(void *sb, int theater);
void cnc_sidebar_td_refresh_cells(void *sb, int cell, short const *list);
void cnc_sidebar_td_ai(void *sb, int *input, int x, int y);
void cnc_sidebar_td_draw_it(void *sb, int complete);
int cnc_sidebar_td_add(void *sb, unsigned type, int id, int via);
int cnc_sidebar_td_scroll(void *sb, int up, int column);
void cnc_sidebar_td_recalc(void *sb);
int cnc_sidebar_td_activate(void *sb, int control);
int cnc_sidebar_td_abandon_production(void *sb, unsigned type, int factory);
int cnc_sidebar_td_factory_link(void *sb, int factory, unsigned type, int id);
void cnc_sidebar_td_strip_init_clear(void *sb, int col);
void cnc_sidebar_td_strip_init_io(void *sb, int col, int id);
void cnc_sidebar_td_strip_one_time(void *sb, int col, int id);
void cnc_sidebar_td_strip_init_theater(void *sb, int col, int theater);
void cnc_sidebar_td_strip_activate(void *sb, int col);
void cnc_sidebar_td_strip_deactivate(void *sb, int col);
int cnc_sidebar_td_strip_add(void *sb, int col, unsigned type, int id, int via);
int cnc_sidebar_td_strip_scroll(void *sb, int col, int up);
int cnc_sidebar_td_strip_ai(void *sb, int col, int *input);
void cnc_sidebar_td_strip_draw_it(void *sb, int col, int complete);
int cnc_sidebar_td_strip_recalc(void *sb, int col);
int cnc_sidebar_td_strip_factory_link(void *sb, int col, int factory, unsigned type, int id);
int cnc_sidebar_td_strip_abandon(void *sb, int col, int factory);
void cnc_sidebar_td_strip_flag_redraw(void *sb, int col);
size_t cnc_sidebar_td_strip_get_special_cameo(void *sb, int col, int type);
int cnc_sidebar_td_select_action(int col, int idx, unsigned flags, int *input);
void cnc_sidebar_td_select_set_owner(int col, int idx, void *sb, int strip_col);
void cnc_sidebar_td_select_set(int col, int idx, unsigned id, int x, int y, int w, int h, unsigned flags, int is_sticky, int is_disabled, int is_to_repaint);
void cnc_sidebar_td_select_set_strip(int col, int idx, void *sb, int strip_col);
int cnc_sidebar_td_sbgadget_action(unsigned flags, int *input);
void cnc_sidebar_td_button_set(int which, unsigned id, int x, int y, int w, int h, unsigned flags, int is_pressed, int is_on, int is_toggle, int is_sticky, int is_disabled, int reflect);
void cnc_sidebar_td_button_set_shape(int which, size_t tag);
void cnc_sidebar_td_background_set(int x, int y, int w, int h, unsigned flags);
int cnc_sidebar_td_snapshot(void const *sb, int64_t *out, int len);
int cnc_sidebar_td_statics_snapshot(void const *sb, int64_t *out, int len);
int cnc_sidebar_td_stub_snapshot(int64_t *out, int len);
void *cnc_sidebar_td_house_new();
void cnc_sidebar_td_house_free(void *house);
void cnc_sidebar_td_house_set_class_house(void *house, int value);
void cnc_sidebar_td_house_set_super(void *house, int idx, int present, int ready, int stage);
void cnc_sidebar_td_house_set_fields(void *house, int act_like, int bscan, int cost_bias);
void *cnc_sidebar_td_house_as_pointer(int value);
int cnc_sidebar_td_house_class_house(void const *house);
void *cnc_sidebar_td_techno_new(int type);
void cnc_sidebar_td_techno_free(void *t);
void cnc_sidebar_td_set_debug_map(int v);
void cnc_sidebar_td_set_scenario_init(int v);
void cnc_sidebar_td_set_running_as_dll(int v);
void cnc_sidebar_td_set_sidebar_redraws(int v);
void cnc_sidebar_td_set_session(int type, int play);
void cnc_sidebar_td_set_game_to_play(int v);
void cnc_sidebar_td_set_playback_game(int v);
void cnc_sidebar_td_set_seen_size(int w, int h);
void cnc_sidebar_td_set_resolution_factor(int v);
void cnc_sidebar_td_set_pow_width(int v);
void cnc_sidebar_td_set_building_is_wall(int v);
void cnc_sidebar_td_house_set_spc(void *house, int which, int present, int ready, int stage);
void cnc_sidebar_td_house_set_factories(void *house, int infantry, int unit, int building, int aircraft);
void cnc_sidebar_td_set_player_ptr(void *house);
void cnc_sidebar_td_set_last_theater(int v);
void cnc_sidebar_td_set_tactical_coord(int v);
void cnc_sidebar_td_set_logic_page_on_seen(int on_seen);
void cnc_sidebar_td_stub_reset();
void cnc_sidebar_td_stub_set_tech(int present, int can, int remap, int cost, size_t cameo);
void cnc_sidebar_td_stub_set_factory_present(int v);
void cnc_sidebar_td_stub_set_hack(int v);
void cnc_sidebar_td_stub_set_builder(int v);
void cnc_sidebar_td_stub_set_lock_result(int v);
void cnc_sidebar_td_stub_set_is_zoomable(int v);
void cnc_sidebar_td_stub_set_zoom_flags(int zoomed, int spy_next, int spying, int player_names);
void cnc_sidebar_td_stub_factory_set(int changed, int blocked, int completed, int building, int object_rtti, int special, int stage);
void cnc_sidebar_td_stub_factory_pool_set(int id, int changed, int blocked, int completed, int building, int object_rtti, int stage);
void cnc_sidebar_td_map_set_fields(size_t fading_tag, int targetting, int pending_object, int pending_house);
void cnc_sidebar_td_map_set_pending_ptr(void *ptr);
int cnc_sidebar_td_map_targetting();
int cnc_sidebar_td_map_pending_house();
int cnc_sidebar_td_map_pending_object();
int cnc_sidebar_td_map_pending_ptr_null();
void cnc_sidebar_td_reset_statics();
void cnc_sidebar_td_set_ptr_static(int which, size_t tag);
void cnc_sidebar_td_set_flags(void *sb, int active, int redraw, int repair, int upgrade, int demolish, int radar, int repair_mode, int sell_mode);
void cnc_sidebar_td_strip_set(void *sb, int col, int x, int y, int id, int is_to_redraw, int is_building, int is_scrolling_down, int is_scrolling, int flasher, int top_index, int scroller, int slid, int stage, int timer, int rate);
int cnc_sidebar_td_activate_repair(void *sb, int control);
int cnc_sidebar_td_activate_upgrade(void *sb, int control);
int cnc_sidebar_td_activate_demolish(void *sb, int control);
}

static int failures = 0;
static int checks = 0;

#define CHECK(cond)                                                     \
	do {                                                                \
		checks++;                                                       \
		if (!(cond)) {                                                  \
			failures++;                                                 \
			printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #cond);       \
		}                                                               \
	} while (0)

static bool factory_present_tracked = false;

static int64_t Button_Tag(void const *ptr)
{
	if (ptr == NULL) return -1;
	if (ptr == &SidebarClass::Repair) return 0;
	if (ptr == &SidebarClass::Upgrade) return 1;
	if (ptr == &SidebarClass::Zoom) return 2;
	if (ptr == &SidebarClass::Background) return 3;
	if (ptr == &Map.RadarButton) return 4;
	if (ptr == &Map.PowerButton) return 5;
	for (int i = 0; i < 2; i++) {
		if (ptr == &SidebarClass::StripClass::UpButton[i]) return 10 + i;
		if (ptr == &SidebarClass::StripClass::DownButton[i]) return 20 + i;
	}
	for (int c = 0; c < 2; c++) {
		for (int i = 0; i < 4; i++) {
			if (ptr == &SidebarClass::StripClass::SelectButton[c][i]) return 30 + c * 4 + i;
		}
	}
	return -2;
}

static void Button_Snap(ShapeButtonClass const *b, int64_t *out, int &n)
{
	out[n++] = b->ID;
	out[n++] = b->X;
	out[n++] = b->Y;
	out[n++] = b->Width;
	out[n++] = b->Height;
	out[n++] = b->Flags;
	out[n++] = b->IsSticky;
	out[n++] = b->IsDisabled;
	out[n++] = b->IsPressed;
	out[n++] = b->IsOn;
	out[n++] = b->IsToggleType;
	out[n++] = b->ReflectButtonState;
	out[n++] = (int64_t)(uintptr_t)b->ShapeData;
}

// Layout mirrors `snapshot()` in rust/cnc_sidebar_td_td/src/lib.rs (282 values).
static int Snapshot_CPP(SidebarClass const *sb, int64_t *out)
{
	int n = 0;
	out[n++] = sb->IsSidebarActive;
	out[n++] = sb->IsToRedraw;
	out[n++] = sb->IsRepairActive;
	out[n++] = sb->IsUpgradeActive;
	out[n++] = sb->IsDemolishActive;
	out[n++] = sb->IsRadarActive ? 1 : 0;
	out[n++] = sb->IsRepairMode ? 1 : 0;
	out[n++] = sb->IsSellMode ? 1 : 0;
	for (int c = 0; c < 2; c++) {
		SidebarClass::StripClass const &col = sb->Column[c];
		out[n++] = col.ObjectWidth;
		out[n++] = col.ObjectHeight;
		out[n++] = col.StripWidth;
		out[n++] = col.LeftEdgeOffset;
		out[n++] = col.ButtonSpacingOffset;
		out[n++] = col.X;
		out[n++] = col.Y;
		out[n++] = col.ID;
		out[n++] = col.IsToRedraw;
		out[n++] = col.IsBuilding;
		out[n++] = col.IsScrollingDown;
		out[n++] = col.IsScrolling;
		out[n++] = col.Flasher;
		out[n++] = col.TopIndex;
		out[n++] = col.Scroller;
		out[n++] = col.Slid;
		out[n++] = col.BuildableCount;
		for (int i = 0; i < 30; i++) {
			out[n++] = col.Buildables[i].BuildableID;
			out[n++] = (int64_t)col.Buildables[i].BuildableType;
			out[n++] = col.Buildables[i].Factory;
			out[n++] = col.Buildables[i].BuildableViaCapture ? 1 : 0;
		}
	}
	return n;
}

// Layout mirrors `statics_snapshot()` in rust/cnc_sidebar_td_td/src/lib.rs.
static int Statics_Snapshot_CPP(SidebarClass const *sb, int64_t *out)
{
	int n = 0;
	Button_Snap(&SidebarClass::Repair, out, n);
	Button_Snap(&SidebarClass::Upgrade, out, n);
	Button_Snap(&SidebarClass::Zoom, out, n);
	for (int i = 0; i < 2; i++) Button_Snap(&SidebarClass::StripClass::UpButton[i], out, n);
	for (int i = 0; i < 2; i++) Button_Snap(&SidebarClass::StripClass::DownButton[i], out, n);
	for (int c = 0; c < 2; c++) {
		for (int i = 0; i < 4; i++) {
			auto const &s = SidebarClass::StripClass::SelectButton[c][i];
			out[n++] = s.ID;
			out[n++] = s.X;
			out[n++] = s.Y;
			out[n++] = s.Width;
			out[n++] = s.Height;
			out[n++] = s.Flags;
			out[n++] = s.IsSticky;
			out[n++] = s.IsDisabled;
			out[n++] = s.Index;
			int64_t tag = -1;
			if (s.Strip != NULL) {
				tag = -2;
				if (sb != NULL && s.Strip == &sb->Column[0]) tag = 0;
				if (sb != NULL && s.Strip == &sb->Column[1]) tag = 1;
			}
			out[n++] = tag;
			out[n++] = s.IsToRepaint;
		}
	}
	out[n++] = SidebarClass::Background.X;
	out[n++] = SidebarClass::Background.Y;
	out[n++] = SidebarClass::Background.Width;
	out[n++] = SidebarClass::Background.Height;
	out[n++] = SidebarClass::Background.Flags;
	out[n++] = (int64_t)(uintptr_t)SidebarClass::SidebarShape1;
	out[n++] = (int64_t)(uintptr_t)SidebarClass::SidebarShape2;
	out[n++] = (int64_t)(uintptr_t)SidebarClass::StripClass::LogoShapes;
	out[n++] = (int64_t)(uintptr_t)SidebarClass::StripClass::ClockShapes;
	for (int i = 0; i < 3; i++) {
		out[n++] = (int64_t)(uintptr_t)SidebarClass::StripClass::SpecialShapes[i];
	}
	for (int i = 0; i < 4; i++) {
		out[n++] = WindowList[WINDOW_SIDEBAR][i];
	}
	out[n++] = SidebarRedraws;
	return n;
}

// Layout mirrors `stub_snapshot()` in rust/cnc_sidebar_td_td/src/lib.rs.
static int Stub_Snapshot_CPP(int64_t *out)
{
	int n = 0;
	out[n++] = Stub_Speak_Count();
	out[n++] = Stub_Speak_Last();
	out[n++] = Stub_Sound_Count();
	out[n++] = Stub_Sound_Last();
	out[n++] = Stub_Event_Count();
	out[n++] = Stub_Event_Last_Type();
	out[n++] = Stub_Event_Last_ID();
	out[n++] = Stub_Event_Last_Param();
	out[n++] = Stub_Manual_Place_Count();
	out[n++] = Stub_Power_One_Time_Count();
	out[n++] = Stub_Power_Init_Clear_Count();
	out[n++] = Stub_Power_Init_IO_Count();
	out[n++] = Stub_Power_Init_Theater_Count();
	out[n++] = Stub_Power_Init_Theater_Last();
	out[n++] = Stub_Power_Draw_It_Count();
	out[n++] = Stub_Power_Draw_It_Last();
	out[n++] = Stub_Power_AI_Count();
	out[n++] = Stub_Power_Refresh_Count();
	out[n++] = Stub_Flag_Redraw_Count();
	out[n++] = Stub_Flag_Redraw_Last();
	out[n++] = Stub_Add_Button_Count();
	out[n++] = Button_Tag((void const *)(uintptr_t)Stub_Add_Button_Last());
	out[n++] = Stub_Remove_Button_Count();
	out[n++] = Button_Tag((void const *)(uintptr_t)Stub_Remove_Button_Last());
	out[n++] = Stub_View_Dims_Count();
	out[n++] = Stub_View_Dims_Last_X();
	out[n++] = Stub_View_Dims_Last_Y();
	out[n++] = Stub_View_Dims_Last_W();
	out[n++] = Stub_View_Dims_Last_H();
	out[n++] = Stub_Help_Text_Count();
	out[n++] = Stub_Help_Text_Last_Text();
	out[n++] = Stub_Help_Text_Last_X();
	out[n++] = Stub_Help_Text_Last_Y();
	out[n++] = Stub_Help_Text_Last_Color();
	out[n++] = Stub_Help_Text_Last_Try();
	out[n++] = Stub_Help_Text_Last_Str_Sum();
	out[n++] = Stub_Help_Text_Last_Str_Len();
	out[n++] = Stub_Repair_Mode_Count();
	out[n++] = Stub_Repair_Mode_Last();
	out[n++] = Stub_Sell_Mode_Count();
	out[n++] = Stub_Sell_Mode_Last();
	out[n++] = Stub_Set_Default_Mouse_Count();
	out[n++] = Stub_Set_Default_Mouse_Last();
	out[n++] = Stub_Set_Default_Mouse_Last_Hide();
	out[n++] = Stub_Unselect_All_Count();
	out[n++] = Stub_Coord_Cell_Count();
	out[n++] = Stub_Coord_Cell_Last();
	out[n++] = Stub_Player_Names_Count();
	out[n++] = Stub_Player_Names_Last();
	out[n++] = Stub_Zoom_Mode_Count();
	out[n++] = Stub_Zoom_Mode_Last();
	out[n++] = Stub_BStart_Count();
	out[n++] = Stub_BEnd_Count();
	out[n++] = Stub_Bench_Last();
	out[n++] = Stub_Draw_Count();
	out[n++] = (int64_t)Stub_Draw_Last_Shape();
	out[n++] = Stub_Draw_Last_Num();
	out[n++] = Stub_Draw_Last_X();
	out[n++] = Stub_Draw_Last_Y();
	out[n++] = Stub_Draw_Last_Window();
	out[n++] = Stub_Draw_Last_Flags();
	out[n++] = Stub_Draw_Last_Has_Remap();
	out[n++] = Stub_Draw_Last_Has_Trans();
	out[n++] = Stub_MFCD_Count();
	out[n++] = Stub_MFCD_Last_Len();
	out[n++] = Stub_MFCD_Last_Checksum();
	out[n++] = Stub_Translucent_Count();
	out[n++] = Stub_Translucent_Last_Count();
	out[n++] = Stub_Translucent_Last_Dest_Nonnull();
	out[n++] = Stub_Translucent_Last_Cycle_Sum();
	out[n++] = Stub_Fading_Count();
	out[n++] = Stub_Fading_Last_Color();
	out[n++] = Stub_Fading_Last_Frac();
	out[n++] = Stub_Lock_Count();
	out[n++] = Stub_Unlock_Count();
	out[n++] = Stub_Override_Mouse_Count();
	out[n++] = Stub_Override_Mouse_Last();
	out[n++] = Stub_Override_Mouse_Last_Hide();
	out[n++] = Stub_Set_Cost_Count();
	out[n++] = Stub_Set_Cost_Last();
	out[n++] = Stub_Set_Cursor_Count();
	out[n++] = Stub_Set_Cursor_Last();
	out[n++] = Stub_Gadget_Zap_Count;
	out[n++] = Stub_Gadget_Flag_Redraw_Count;
	out[n++] = Stub_Control_Action_Count;
	out[n++] = Stub_Shape_Draw_Count;
	out[n++] = (int64_t)Stub_Shape_Last_Data;
	for (int i = 0; i < 4; i++) {
		out[n++] = Factories.Raw_Ptr(i)->AbandonCount;
	}
	int stub_factory_abandon = 0;
	if (factory_present_tracked) {
		HouseClass *h = HouseClass::As_Pointer((HousesType)0);
		FactoryClass *f = h ? h->Fetch_Factory(RTTI_NONE) : NULL;
		if (f) stub_factory_abandon = f->AbandonCount;
	}
	out[n++] = stub_factory_abandon;
	out[n++] = Debug_Map ? 1 : 0;
	out[n++] = ScenarioInit ? 1 : 0;
	out[n++] = RunningAsDLL ? 1 : 0;
	return n;
}

static void Compare_Arrays(int64_t const *a, int na, int64_t const *b, int nb, const char *where, const char *what)
{
	checks++;
	if (na != nb || memcmp(a, b, sizeof(int64_t) * na) != 0) {
		failures++;
		printf("FAIL %s mismatch at %s (na=%d nb=%d)\n", what, where, na, nb);
		for (int i = 0; i < na && i < nb; i++) {
			if (a[i] != b[i]) { printf("  [%d] cpp=%lld rs=%lld\n", i, (long long)a[i], (long long)b[i]); break; }
		}
	}
}

static void Compare_All(SidebarClass const *cpp_sb, void *rs_sb, const char *where)
{
	static int64_t a[1024], b[1024];
	int na = Snapshot_CPP(cpp_sb, a);
	int nb = cnc_sidebar_td_snapshot(rs_sb, b, 1024);
	Compare_Arrays(a, na, b, nb, where, "sidebar snapshot");
	na = Statics_Snapshot_CPP(cpp_sb, a);
	nb = cnc_sidebar_td_statics_snapshot(rs_sb, b, 1024);
	Compare_Arrays(a, na, b, nb, where, "statics snapshot");
	static int64_t sa[128], sb2[128];
	int nsa = Stub_Snapshot_CPP(sa);
	int nsb = cnc_sidebar_td_stub_snapshot(sb2, 128);
	Compare_Arrays(sa, nsa, sb2, nsb, where, "stub snapshot");
}

static void Reset_Both(void)
{
	Stub_Reset_Recorders();
	cnc_sidebar_td_stub_reset();
	Debug_Map = false;
	ScenarioInit = false;
	RunningAsDLL = false;
	SidebarRedraws = 0;
	PlayerPtr = NULL;
	Session.Type = GAME_NORMAL;
	Session.Play = 0;
	LastTheater = THEATER_NONE;
	SidebarClass::SidebarShape1 = NULL;
	SidebarClass::SidebarShape2 = NULL;
	SidebarClass::StripClass::LogoShapes = NULL;
	SidebarClass::StripClass::ClockShapes = NULL;
	for (int i = 0; i < 3; i++) {
		SidebarClass::StripClass::SpecialShapes[i] = NULL;
	}
	Stub_Set_PowWidth(0);
	Stub_Set_GameToPlay(GAME_NORMAL);
	Stub_Set_PlaybackGame(0);
	Stub_Set_Seen_Size(320, 200);
	Stub_Set_Resolution_Factor(0);
	Stub_Set_Building_IsWall(0);
	Map.RadY = 0;
	Map.RadHeight = 0;
	Map.TabHeight = 0;
	SidebarClass::Background.X = 0;
	SidebarClass::Background.Y = 0;
	SidebarClass::Background.Width = 0;
	SidebarClass::Background.Height = 0;
	SidebarClass::Background.Flags = 8;
	for (int c = 0; c < 2; c++) {
		for (int i = 0; i < 4; i++) {
			SidebarClass::StripClass::SelectButton[c][i].Strip = NULL;
		}
	}
	Map.IsTargettingMode = SPC_NONE;
	Map.PendingObjectPtr = NULL;
	Map.PendingObject = 0;
	Map.PendingHouse = HOUSE_NONE;
	Map.FadingLight = NULL;
	cnc_sidebar_td_reset_statics();
	cnc_sidebar_td_set_pow_width(0);
	cnc_sidebar_td_set_game_to_play(GAME_NORMAL);
	cnc_sidebar_td_set_playback_game(0);
	cnc_sidebar_td_set_seen_size(320, 200);
	cnc_sidebar_td_set_resolution_factor(0);
	cnc_sidebar_td_set_building_is_wall(0);
	factory_present_tracked = false;
}

static void Set_Factory_Present_Both(int v)
{
	factory_present_tracked = v != 0;
	Stub_Set_Factory_Present(v);
	cnc_sidebar_td_stub_set_factory_present(v);
}

static void Set_Pool_Both(int id, int changed, int blocked, int completed, int building, int object_rtti, int stage)
{
	FactoryClass *f = Factories.Raw_Ptr(id);
	f->Changed = changed != 0;
	f->Blocked = blocked != 0;
	f->Completed = completed != 0;
	f->Building = building != 0;
	f->ObjectRTTI = object_rtti;
	f->Stage = stage;
	cnc_sidebar_td_stub_factory_pool_set(id, changed, blocked, completed, building, object_rtti, stage);
}

static void Set_StubFactory_Both(int changed, int blocked, int completed, int building, int object_rtti, int special, int stage)
{
	Set_Factory_Present_Both(1);
	HouseClass *h = HouseClass::As_Pointer((HousesType)0);
	FactoryClass *f = h->Fetch_Factory(RTTI_NONE);
	f->Changed = changed != 0;
	f->Blocked = blocked != 0;
	f->Completed = completed != 0;
	f->Building = building != 0;
	f->ObjectRTTI = object_rtti;
	f->SpecialItem = special != 0;
	f->Stage = stage;
	cnc_sidebar_td_stub_factory_set(changed, blocked, completed, building, object_rtti, special, stage);
}

static HouseClass *Make_House_CPP(HouseTypeStub *type_slot, int class_house)
{
	type_slot->House = (HousesType)class_house;
	HouseClass *h = new HouseClass();
	h->Class = type_slot;
	return h;
}

int main(void)
{
	setvbuf(stdout, NULL, _IONBF, 0);

	// Case 1 (first, statics pristine): fresh constructor state.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		Compare_All(&cpp_sb, rs_sb, "fresh");
		CHECK(cpp_sb.Column[0].X == 0 && cpp_sb.Column[0].Y == 0);
		CHECK(cpp_sb.Column[1].X == 0);
		CHECK(WindowList[WINDOW_SIDEBAR][WINDOWX] == 0);
		CHECK(SidebarClass::StripClass::SelectButton[0][0].Width == 32);
		CHECK(SidebarClass::StripClass::SelectButton[0][0].Flags == 25);
		CHECK(SidebarClass::Repair.Flags == 5);
		CHECK(SidebarClass::Repair.IsSticky == 1);
		CHECK(SidebarClass::Background.X == 0 && SidebarClass::Background.Width == 0);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 2: One_Time.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		cpp_sb.One_Time();
		cnc_sidebar_td_one_time(rs_sb);
		Compare_All(&cpp_sb, rs_sb, "one_time");
		CHECK(WindowList[WINDOW_SIDEBAR][WINDOWY] == 15);
		CHECK(Stub_MFCD_Count() == 0);
		CHECK((uintptr_t)SidebarClass::StripClass::ClockShapes == 0x100400);
		CHECK((uintptr_t)SidebarClass::SidebarShape1 == 0x100500);
		CHECK((uintptr_t)SidebarClass::SidebarShape2 == 0x100600);
		CHECK(cpp_sb.Column[0].Get_Special_Cameo(SPC_NUCLEAR_BOMB) ==
			SidebarClass::StripClass::SpecialShapes[SPC_NUCLEAR_BOMB]);
		CHECK(cpp_sb.Column[0].Get_Special_Cameo(SPC_NONE) ==
			SidebarClass::StripClass::SpecialShapes[SPC_NONE]);
		CHECK(cnc_sidebar_td_strip_get_special_cameo(rs_sb, 0, SPC_NUCLEAR_BOMB) ==
			(uintptr_t)SidebarClass::StripClass::SpecialShapes[SPC_NUCLEAR_BOMB]);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 3: Init_IO + zoom gate.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		cpp_sb.One_Time();
		cnc_sidebar_td_one_time(rs_sb);
		cpp_sb.Init_IO();
		cnc_sidebar_td_init_io(rs_sb);
		Compare_All(&cpp_sb, rs_sb, "init_io");
		CHECK(SidebarClass::Repair.ID == 101);
		CHECK(SidebarClass::Repair.X == 484);
		CHECK(SidebarClass::Upgrade.ID == 103);
		CHECK(SidebarClass::Upgrade.X == 537);
		CHECK(SidebarClass::Zoom.ID == 105);
		CHECK(SidebarClass::Zoom.IsDisabled == 1);
		CHECK(SidebarClass::StripClass::UpButton[0].ID == 200);
		CHECK(SidebarClass::StripClass::SelectButton[0][2].ID == 220);
		CHECK(SidebarClass::StripClass::SelectButton[0][2].Width == 32);
		// Radar + zoomable enables zoom.
		cpp_sb.IsRadarActive = true;
		cnc_sidebar_td_set_flags(rs_sb, 0, 1, 0, 0, 0, 1, 0, 0);
		Stub_Set_Is_Zoomable(1);
		cnc_sidebar_td_stub_set_is_zoomable(1);
		cpp_sb.Init_IO();
		cnc_sidebar_td_init_io(rs_sb);
		Compare_All(&cpp_sb, rs_sb, "init_io_zoom_on");
		CHECK(SidebarClass::Zoom.IsDisabled == 0);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 4: Init_Clear + Add routing/gates.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		cpp_sb.Init_Clear();
		cnc_sidebar_td_init_clear(rs_sb);
		Compare_All(&cpp_sb, rs_sb, "init_clear");
		CHECK(cpp_sb.Add(RTTI_BUILDINGTYPE, 3, true) == true);
		CHECK(cnc_sidebar_td_add(rs_sb, RTTI_BUILDINGTYPE, 3, 1) == 1);
		CHECK(cpp_sb.Add(RTTI_UNIT, 9, false) == true);
		CHECK(cnc_sidebar_td_add(rs_sb, RTTI_UNIT, 9, 0) == 1);
		CHECK(cpp_sb.Add(RTTI_UNIT, 9, false) == false);
		CHECK(cnc_sidebar_td_add(rs_sb, RTTI_UNIT, 9, 0) == 0);
		CHECK(cpp_sb.Add(RTTI_SPECIAL, 2, false) == true);
		CHECK(cnc_sidebar_td_add(rs_sb, RTTI_SPECIAL, 2, 0) == 1);
		Compare_All(&cpp_sb, rs_sb, "adds");
		CHECK(Stub_Speak_Count() == 2);
		CHECK(Stub_Speak_Last() == VOX_NEW_CONSTRUCT);
		CHECK(cpp_sb.IsSidebarActive == 0);
		ScenarioInit = true;
		cnc_sidebar_td_set_scenario_init(1);
		CHECK(cpp_sb.Add(RTTI_UNIT, 10, false) == true);
		CHECK(cnc_sidebar_td_add(rs_sb, RTTI_UNIT, 10, 0) == 1);
		Compare_All(&cpp_sb, rs_sb, "adds_scenario");
		CHECK(Stub_Speak_Count() == 2);
		ScenarioInit = false;
		cnc_sidebar_td_set_scenario_init(0);
		Debug_Map = true;
		cnc_sidebar_td_set_debug_map(1);
		CHECK(cpp_sb.Add(RTTI_UNIT, 11, false) == false);
		CHECK(cnc_sidebar_td_add(rs_sb, RTTI_UNIT, 11, 0) == 0);
		Compare_All(&cpp_sb, rs_sb, "adds_debug");
		Debug_Map = false;
		cnc_sidebar_td_set_debug_map(0);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 5: Activate quirk + deactivate side effects.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		CHECK(cpp_sb.Activate(1) == false);
		CHECK(cnc_sidebar_td_activate(rs_sb, 1) == 0);
		CHECK(cpp_sb.Activate(-1) == false);
		CHECK(cnc_sidebar_td_activate(rs_sb, -1) == 0);
		cpp_sb.IsSidebarActive = true;
		cnc_sidebar_td_set_flags(rs_sb, 1, 1, 0, 0, 0, 0, 0, 0);
		CHECK(cpp_sb.Activate(-1) == true);
		CHECK(cnc_sidebar_td_activate(rs_sb, -1) == 1);
		Compare_All(&cpp_sb, rs_sb, "activate_toggle_noop");
		Stub_Set_PlaybackGame(1);
		cnc_sidebar_td_set_playback_game(1);
		CHECK(cpp_sb.Activate(100) == true);
		CHECK(cnc_sidebar_td_activate(rs_sb, 100) == 1);
		Compare_All(&cpp_sb, rs_sb, "activate_play_blocks");
		Stub_Set_PlaybackGame(0);
		cnc_sidebar_td_set_playback_game(0);
		CHECK(cpp_sb.Activate(100) == true);
		CHECK(cnc_sidebar_td_activate(rs_sb, 100) == 1);
		Compare_All(&cpp_sb, rs_sb, "activate_off");
		CHECK(Stub_Remove_Button_Count() == 18);
		CHECK(Stub_View_Dims_Count() == 1);
		CHECK(Stub_View_Dims_Last_Y() == 0);
		CHECK(Stub_Flag_Redraw_Last() == 1);
		CHECK(cpp_sb.Activate(100) == false);
		CHECK(cnc_sidebar_td_activate(rs_sb, 100) == 0);
		Compare_All(&cpp_sb, rs_sb, "activate_off_again");
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 6: Refresh_Cells + Activate_Repair/Upgrade/Demolish.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		short list1[2] = { REFRESH_SIDEBAR, 0 };
		short list2[1] = { 5 };
		cpp_sb.Refresh_Cells(7, list1);
		cnc_sidebar_td_refresh_cells(rs_sb, 7, list1);
		Compare_All(&cpp_sb, rs_sb, "refresh_sidebar");
		CHECK(cpp_sb.IsToRedraw == 1);
		cpp_sb.Refresh_Cells(7, list2);
		cnc_sidebar_td_refresh_cells(rs_sb, 7, list2);
		Compare_All(&cpp_sb, rs_sb, "refresh_other");
		CHECK(cpp_sb.Activate_Repair(1) == false);
		CHECK(cnc_sidebar_td_activate_repair(rs_sb, 1) == 0);
		CHECK(cpp_sb.Activate_Repair(-1) == true);
		CHECK(cnc_sidebar_td_activate_repair(rs_sb, -1) == 1);
		CHECK(cpp_sb.Activate_Upgrade(1) == false);
		CHECK(cnc_sidebar_td_activate_upgrade(rs_sb, 1) == 0);
		CHECK(cpp_sb.Activate_Upgrade(0) == true);
		CHECK(cnc_sidebar_td_activate_upgrade(rs_sb, 0) == 1);
		CHECK(cpp_sb.Activate_Demolish(1) == false);
		CHECK(cnc_sidebar_td_activate_demolish(rs_sb, 1) == 0);
		CHECK(cpp_sb.Activate_Demolish(-1) == true);
		CHECK(cnc_sidebar_td_activate_demolish(rs_sb, -1) == 1);
		Compare_All(&cpp_sb, rs_sb, "activate_toggles");
		CHECK(Stub_Help_Text_Count() == 1);
		CHECK(Stub_Set_Default_Mouse_Count() == 3);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 7: Scroll bounds + scold; strip AI scroll/flash.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		for (int i = 0; i < 6; i++) {
			CHECK(cpp_sb.Column[1].Add(RTTI_UNIT, i, false) == true);
			CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_UNIT, i, 0) == 1);
		}
		CHECK(cpp_sb.Column[1].Scroll(false) == true);
		CHECK(cnc_sidebar_td_strip_scroll(rs_sb, 1, 0) == 1);
		CHECK(cpp_sb.Column[1].Scroll(false) == true);
		CHECK(cnc_sidebar_td_strip_scroll(rs_sb, 1, 0) == 1);
		CHECK(cpp_sb.Column[1].Scroller == 2);
		// TD Scroll has no bounds check (#ifdef NEVER body).
		CHECK(cpp_sb.Column[1].Scroll(false) == true);
		CHECK(cnc_sidebar_td_strip_scroll(rs_sb, 1, 0) == 1);
		CHECK(cpp_sb.Column[1].Scroller == 3);
		CHECK(cpp_sb.Scroll(false, 1) == true);
		CHECK(cnc_sidebar_td_scroll(rs_sb, 0, 1) == 1);
		Compare_All(&cpp_sb, rs_sb, "scroll_bounds");
		// Strip AI: consume scroller, tick down-scroll (ObjectHeight 24).
		cpp_sb.One_Time();
		cnc_sidebar_td_one_time(rs_sb);
		cpp_sb.Column[1].TopIndex = 0;
		cpp_sb.Column[1].Scroller = 1;
		cnc_sidebar_td_strip_set(rs_sb, 1, 280, 15, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0);
		KeyNumType input = KN_NONE;
		int rs_input = 0;
		CHECK(cpp_sb.Column[1].AI(input, 0, 0) == true);
		CHECK(cnc_sidebar_td_strip_ai(rs_sb, 1, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "strip_ai_scroll1");
		CHECK(cpp_sb.Column[1].Slid == 16);
		CHECK(cpp_sb.Column[1].AI(input, 0, 0) == true);
		CHECK(cnc_sidebar_td_strip_ai(rs_sb, 1, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "strip_ai_scroll1b");
		CHECK(cpp_sb.Column[1].Slid == 8);
		CHECK(cpp_sb.Column[1].AI(input, 0, 0) == true);
		CHECK(cnc_sidebar_td_strip_ai(rs_sb, 1, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "strip_ai_scroll2");
		CHECK(cpp_sb.Column[1].TopIndex == 1);
		CHECK(cpp_sb.Column[1].IsScrolling == 0);
		// Flash completion.
		cpp_sb.Column[1].Flasher = 0;
		cpp_sb.Column[1].Stage = 6;
		cpp_sb.Column[1].Timer = 0;
		cpp_sb.Column[1].Rate = 1;
		cnc_sidebar_td_strip_set(rs_sb, 1, 280, 15, 0, 1, 0, 1, 0, 0, 1, 0, 0, 6, 0, 1);
		CHECK(cpp_sb.Column[1].AI(input, 0, 0) == true);
		CHECK(cnc_sidebar_td_strip_ai(rs_sb, 1, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "strip_ai_flash");
		CHECK(cpp_sb.Column[1].Flasher == -1);
		CHECK(cpp_sb.Column[1].Stage == 0);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 8: Strip AI completed factory + Factory_Link/Abandon.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		Set_Pool_Both(2, 1, 0, 1, 1, RTTI_UNIT, 0);
		CHECK(cpp_sb.Add(RTTI_UNIT, 5, false) == true);
		CHECK(cnc_sidebar_td_add(rs_sb, RTTI_UNIT, 5, 0) == 1);
		CHECK(cpp_sb.Factory_Link(3, RTTI_UNIT, 5) == true);
		CHECK(cnc_sidebar_td_factory_link(rs_sb, 3, RTTI_UNIT, 5) == 1);
		Compare_All(&cpp_sb, rs_sb, "factory_link");
		CHECK(cpp_sb.Column[1].IsBuilding == 1);
		CHECK(cpp_sb.Abandon_Production(RTTI_UNIT, 3) == true);
		CHECK(cnc_sidebar_td_abandon_production(rs_sb, RTTI_UNIT, 3) == 1);
		CHECK(cpp_sb.Abandon_Production(RTTI_UNIT, 3) == false);
		CHECK(cnc_sidebar_td_abandon_production(rs_sb, RTTI_UNIT, 3) == 0);
		Compare_All(&cpp_sb, rs_sb, "abandon");
		CHECK(Factories.Raw_Ptr(3)->AbandonCount == 1);
		CHECK(cpp_sb.Factory_Link(2, RTTI_UNIT, 5) == true);
		CHECK(cnc_sidebar_td_factory_link(rs_sb, 2, RTTI_UNIT, 5) == 1);
		KeyNumType input = KN_NONE;
		int rs_input = 0;
		CHECK(cpp_sb.Column[1].AI(input, 0, 0) == true);
		CHECK(cnc_sidebar_td_strip_ai(rs_sb, 1, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "strip_ai_complete");
		CHECK(Stub_Event_Count() == 1);
		CHECK(Stub_Event_Last_Type() == EventClass::PLACE);
		CHECK(Stub_Speak_Last() == VOX_CONSTRUCTION);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 9: Strip Recalc + Sidebar Recalc glyphx early-out.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 0);
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 0);
		cpp_house->NukeStrike.Present = true;
		cnc_sidebar_td_house_set_spc(rs_house, 1, 1, 1, 0);
		PlayerPtr = cpp_house;
		cnc_sidebar_td_set_player_ptr(rs_house);
		CHECK(cpp_sb.Column[1].Add(RTTI_UNIT, 5, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_UNIT, 5, 0) == 1);
		CHECK(cpp_sb.Column[1].Add(RTTI_SPECIAL, 2, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_SPECIAL, 2, 0) == 1);
		CHECK(cpp_sb.Column[1].Add(RTTI_SPECIAL, 9, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_SPECIAL, 9, 0) == 1);
		Stub_Set_Tech_Present(0);
		Stub_Set_Tech_Can_Build(0);
		cnc_sidebar_td_stub_set_tech(0, 0, 0, 0, 0);
		CHECK(cpp_sb.Column[1].Recalc() == true);
		CHECK(cnc_sidebar_td_strip_recalc(rs_sb, 1) == 1);
		Compare_All(&cpp_sb, rs_sb, "recalc_absent");
		CHECK(cpp_sb.Column[1].BuildableCount == 1);
		Stub_Set_GameToPlay(GAME_GLYPHX_MULTIPLAYER);
		cnc_sidebar_td_set_game_to_play(GAME_GLYPHX_MULTIPLAYER);
		cpp_sb.IsToRedraw = 0;
		cnc_sidebar_td_set_flags(rs_sb, 0, 0, 0, 0, 0, 0, 0, 0);
		cpp_sb.Recalc();
		cnc_sidebar_td_recalc(rs_sb);
		Compare_All(&cpp_sb, rs_sb, "recalc_glyphx");
		CHECK(cpp_sb.IsToRedraw == 0);
		Stub_Set_GameToPlay(GAME_NORMAL);
		cnc_sidebar_td_set_game_to_play(GAME_NORMAL);
		cpp_house->NukeStrike.Present = false;
		cnc_sidebar_td_house_set_spc(rs_house, 1, 0, 1, 0);
		cpp_sb.Recalc();
		cnc_sidebar_td_recalc(rs_sb);
		Compare_All(&cpp_sb, rs_sb, "recalc_sidebar");
		CHECK(cpp_sb.IsToRedraw == 1);
		CHECK(cpp_sb.Column[1].BuildableCount == 0);
		Debug_Map = true;
		cnc_sidebar_td_set_debug_map(1);
		CHECK(cpp_sb.Column[1].Recalc() == false);
		CHECK(cnc_sidebar_td_strip_recalc(rs_sb, 1) == 0);
		Debug_Map = false;
		cnc_sidebar_td_set_debug_map(0);
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 10: Strip Draw_It cameo/production/darken/clock/DLL.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 0);
		PlayerPtr = cpp_house;
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 0);
		cnc_sidebar_td_set_player_ptr(rs_house);
		Stub_Set_Tech_Present(1);
		Stub_Set_Tech_Can_Build(1);
		Stub_Set_Tech_Remap(3);
		Stub_Set_Tech_Cameo((void const *)(uintptr_t)0xCA0E0);
		cnc_sidebar_td_stub_set_tech(1, 1, 3, 100, 0xCA0E0);
		cpp_sb.One_Time();
		cnc_sidebar_td_one_time(rs_sb);
		CHECK(cpp_sb.Column[1].Add(RTTI_UNIT, 5, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_UNIT, 5, 0) == 1);
		cpp_sb.Column[1].Draw_It(false);
		cnc_sidebar_td_strip_draw_it(rs_sb, 1, 0);
		Compare_All(&cpp_sb, rs_sb, "draw_cameo");
		CHECK(Stub_Draw_Count() == 2);
		CHECK(Stub_Draw_Last_Shape() == 0xCA0E0);
		CHECK(Stub_Draw_Last_X() == 41);
		CHECK(Stub_Draw_Last_Y() == -1);
		CHECK(Stub_Draw_Last_Flags() == 0x10);
		// Production completed -> PIP_READY.
		Set_Pool_Both(2, 1, 0, 1, 1, RTTI_UNIT, 5);
		CHECK(cpp_sb.Column[1].Factory_Link(2, RTTI_UNIT, 5) == true);
		CHECK(cnc_sidebar_td_strip_factory_link(rs_sb, 1, 2, RTTI_UNIT, 5) == 1);
		cpp_sb.Column[1].Draw_It(false);
		cnc_sidebar_td_strip_draw_it(rs_sb, 1, 0);
		Compare_All(&cpp_sb, rs_sb, "draw_pip_ready");
		CHECK(Stub_Draw_Last_Shape() == 0x9110000);
		CHECK(Stub_Draw_Last_Num() == PIP_READY);
		CHECK(Stub_Draw_Last_Flags() == SHAPE_CENTER);
		// RunningAsDLL: TD Draw_It has no DLL gate -- draws proceed.
		Reset_Both();
		PlayerPtr = cpp_house;
		cnc_sidebar_td_set_player_ptr(rs_house);
		RunningAsDLL = true;
		cnc_sidebar_td_set_running_as_dll(1);
		alignas(SidebarClass) static unsigned char cpp_buf2[sizeof(SidebarClass)]; memset(cpp_buf2, 0, sizeof(cpp_buf2)); SidebarClass &cpp_sb2 = *new(cpp_buf2) SidebarClass();
		void *rs_sb2 = cnc_sidebar_td_new();
		cpp_sb2.Column[1].IsToRedraw = 1;
		cnc_sidebar_td_strip_set(rs_sb2, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
		cpp_sb2.Column[1].Draw_It(false);
		cnc_sidebar_td_strip_draw_it(rs_sb2, 1, 0);
		Compare_All(&cpp_sb2, rs_sb2, "draw_dll");
		CHECK(Stub_Draw_Count() > 0);
		CHECK(SidebarRedraws == 0);
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
		cnc_sidebar_td_free(rs_sb2);
	}

	// Case 11: Strip Draw darken (hack) + in-production clock.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 0);
		PlayerPtr = cpp_house;
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 0);
		cnc_sidebar_td_set_player_ptr(rs_house);
		Stub_Set_Tech_Present(1);
		Stub_Set_Tech_Can_Build(1);
		Stub_Set_Tech_Cameo((void const *)(uintptr_t)0xCA0E0);
		cnc_sidebar_td_stub_set_tech(1, 1, 0, 100, 0xCA0E0);
		cpp_house->UnitFactory = 2;
		cnc_sidebar_td_house_set_factories(rs_house, -1, 2, -1, -1);
		CHECK(cpp_sb.Column[1].Add(RTTI_UNITTYPE, 5, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_UNITTYPE, 5, 0) == 1);
		cpp_sb.Column[1].Draw_It(false);
		cnc_sidebar_td_strip_draw_it(rs_sb, 1, 0);
		Compare_All(&cpp_sb, rs_sb, "draw_darken");
		CHECK(Stub_Draw_Count() == 3);
		CHECK(Stub_Draw_Last_Flags() == (SHAPE_NORMAL | SHAPE_WIN_REL | SHAPE_GHOST));
		CHECK(Stub_Draw_Last_Has_Trans() == 1);
		cpp_house->UnitFactory = -1;
		cnc_sidebar_td_house_set_factories(rs_house, -1, -1, -1, -1);
		Set_Pool_Both(2, 1, 0, 0, 1, RTTI_UNIT, 2);
		CHECK(cpp_sb.Column[1].Factory_Link(2, RTTI_UNITTYPE, 5) == true);
		CHECK(cnc_sidebar_td_strip_factory_link(rs_sb, 1, 2, RTTI_UNITTYPE, 5) == 1);
		cpp_sb.Column[1].Draw_It(false);
		cnc_sidebar_td_strip_draw_it(rs_sb, 1, 0);
		Compare_All(&cpp_sb, rs_sb, "draw_clock");
		CHECK(Stub_Draw_Last_Num() == 3);
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 12: Sidebar Draw_It + AI.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 0);
		cpp_house->BScan = true;
		PlayerPtr = cpp_house;
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 0);
		cnc_sidebar_td_house_set_fields(rs_house, 0, 1, 1);
		cnc_sidebar_td_set_player_ptr(rs_house);
		SidebarClass::SidebarShape1 = (void const *)(uintptr_t)0x1111;
		SidebarClass::SidebarShape2 = (void const *)(uintptr_t)0x2222;
		cnc_sidebar_td_set_ptr_static(0, 0x1111);
		cnc_sidebar_td_set_ptr_static(1, 0x2222);
		cpp_sb.IsSidebarActive = true;
		cpp_sb.IsToRedraw = true;
		cnc_sidebar_td_set_flags(rs_sb, 1, 1, 0, 0, 0, 0, 0, 0);
		cpp_sb.Draw_It(false);
		cnc_sidebar_td_draw_it(rs_sb, 0);
		Compare_All(&cpp_sb, rs_sb, "sidebar_draw");
		CHECK(Stub_Power_Draw_It_Count() == 1);
		CHECK(Stub_Lock_Count() == 1);
		CHECK(Stub_BStart_Count() == 0);
		CHECK(cpp_sb.IsToRedraw == 0);
		SidebarClass::Repair.IsOn = 1;
		cnc_sidebar_td_button_set(0, SidebarClass::Repair.ID, SidebarClass::Repair.X,
			SidebarClass::Repair.Y, SidebarClass::Repair.Width, SidebarClass::Repair.Height,
			SidebarClass::Repair.Flags, 0, 1, SidebarClass::Repair.IsToggleType,
			SidebarClass::Repair.IsSticky, SidebarClass::Repair.IsDisabled,
			SidebarClass::Repair.ReflectButtonState);
		KeyNumType input = (KeyNumType)(101 /* BUTTON_REPAIR */ | KN_BUTTON);
		int rs_input = (int)input;
		cpp_sb.AI(input, 0, 0);
		cnc_sidebar_td_ai(rs_sb, &rs_input, 0, 0);
		Compare_All(&cpp_sb, rs_sb, "sidebar_ai");
		CHECK(cpp_sb.IsRepairActive == 1);
		CHECK(Stub_Repair_Mode_Last() == -1);
		CHECK(SidebarClass::Repair.IsOn == 0);
		CHECK(Stub_Power_AI_Count() == 1);
		Stub_Set_GameToPlay(GAME_GLYPHX_MULTIPLAYER);
		cnc_sidebar_td_set_game_to_play(GAME_GLYPHX_MULTIPLAYER);
		KeyNumType input2 = KN_NONE;
		int rs_input2 = 0;
		cpp_sb.AI(input2, 0, 0);
		cnc_sidebar_td_ai(rs_sb, &rs_input2, 0, 0);
		Compare_All(&cpp_sb, rs_sb, "sidebar_ai_glyphx");
		CHECK(Stub_Power_AI_Count() == 2);
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 13: SelectClass::Action tech paths.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 0);
		cpp_house->CostBias = 2;
		PlayerPtr = cpp_house;
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 0);
		cnc_sidebar_td_house_set_fields(rs_house, 0, 0, 2);
		cnc_sidebar_td_set_player_ptr(rs_house);
		Stub_Set_Tech_Present(1);
		Stub_Set_Tech_Can_Build(1);
		Stub_Set_Tech_Cost(100);
		cnc_sidebar_td_stub_set_tech(1, 1, 0, 100, 0);
		CHECK(cpp_sb.Column[1].Add(RTTI_UNIT, 5, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_UNIT, 5, 0) == 1);
		SidebarClass::StripClass::SelectButton[1][0].Set_Owner(cpp_sb.Column[1], 0);
		cnc_sidebar_td_select_set_owner(1, 0, rs_sb, 1);
		KeyNumType input = KN_NONE;
		int rs_input = 0;
		CHECK(SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::LEFTUP, input) == 1);
		CHECK(cnc_sidebar_td_select_action(1, 0, GadgetClass::LEFTUP, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "select_leftup");
		CHECK(Stub_Help_Text_Last_Str_Sum() == 832);
		CHECK(Stub_Set_Cost_Last() == 200);
		CHECK(SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::LEFTPRESS, input) == 1);
		CHECK(cnc_sidebar_td_select_action(1, 0, GadgetClass::LEFTPRESS, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "select_leftpress_produce");
		CHECK(Stub_Event_Last_Type() == EventClass::PRODUCE);
		CHECK(Stub_Speak_Last() == VOX_BUILDING);
		CHECK(Stub_Control_Action_Count == 2);
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 14: Select factory paths (busy scold, suspend, abandon).
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 0);
		PlayerPtr = cpp_house;
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 0);
		cnc_sidebar_td_set_player_ptr(rs_house);
		Stub_Set_Tech_Present(1);
		Stub_Set_Tech_Can_Build(1);
		cnc_sidebar_td_stub_set_tech(1, 1, 0, 100, 0);
		CHECK(cpp_sb.Column[1].Add(RTTI_UNIT, 5, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_UNIT, 5, 0) == 1);
		SidebarClass::StripClass::SelectButton[1][0].Set_Owner(cpp_sb.Column[1], 0);
		cnc_sidebar_td_select_set_owner(1, 0, rs_sb, 1);
		KeyNumType input = KN_NONE;
		int rs_input = 0;
		Set_StubFactory_Both(0, 0, 0, 1, -1, 0, 0);
		CHECK(SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::LEFTPRESS, input) == 1);
		CHECK(cnc_sidebar_td_select_action(1, 0, GadgetClass::LEFTPRESS, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "select_busy_scold");
		CHECK(Stub_Speak_Last() == VOX_BUILDING);
		Set_Pool_Both(2, 0, 0, 0, 1, RTTI_UNIT, 0);
		CHECK(cpp_sb.Column[1].Factory_Link(2, RTTI_UNIT, 5) == true);
		CHECK(cnc_sidebar_td_strip_factory_link(rs_sb, 1, 2, RTTI_UNIT, 5) == 1);
		SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::LEFTPRESS, input);
		cnc_sidebar_td_select_action(1, 0, GadgetClass::LEFTPRESS, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_building_scold");
		CHECK(Stub_Speak_Last() == VOX_NO_FACTORY);
		SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::RIGHTPRESS, input);
		cnc_sidebar_td_select_action(1, 0, GadgetClass::RIGHTPRESS, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_suspend");
		CHECK(Stub_Speak_Last() == VOX_SUSPENDED);
		CHECK(Stub_Event_Last_Type() == EventClass::SUSPEND);
		Set_Pool_Both(2, 0, 0, 0, 0, RTTI_UNIT, 0);
		SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::RIGHTPRESS, input);
		cnc_sidebar_td_select_action(1, 0, GadgetClass::RIGHTPRESS, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_cancel");
		CHECK(Stub_Speak_Last() == VOX_CANCELED);
		CHECK(Stub_Event_Last_Type() == EventClass::ABANDON);
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 15: Select special paths (TD Ion/Nuke/Air switch).
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 0);
		PlayerPtr = cpp_house;
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 0);
		cnc_sidebar_td_set_player_ptr(rs_house);
		Stub_Set_Tech_Present(0);
		cnc_sidebar_td_stub_set_tech(0, 0, 0, 0, 0);
		CHECK(cpp_sb.Column[1].Add(RTTI_SPECIAL, SPC_ION_CANNON, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_SPECIAL, SPC_ION_CANNON, 0) == 1);
		cpp_house->IonCannon.Ready = true;
		cnc_sidebar_td_house_set_spc(rs_house, 0, 0, 1, 0);
		SidebarClass::StripClass::SelectButton[1][0].Set_Owner(cpp_sb.Column[1], 0);
		cnc_sidebar_td_select_set_owner(1, 0, rs_sb, 1);
		KeyNumType input = KN_NONE;
		int rs_input = 0;
		SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::LEFTPRESS, input);
		cnc_sidebar_td_select_action(1, 0, GadgetClass::LEFTPRESS, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_ion_target");
		CHECK(Map.IsTargettingMode == SPC_ION_CANNON);
		CHECK(Stub_Speak_Last() == VOX_SELECT_TARGET);
		CHECK(Stub_Unselect_All_Count() == 1);
		SidebarClass::StripClass::SelectButton[1][0].Action(GadgetClass::LEFTUP, input);
		cnc_sidebar_td_select_action(1, 0, GadgetClass::LEFTUP, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_special_help");
		CHECK(Stub_Help_Text_Last_Text() == TXT_ION_CANNON);
		CHECK(cpp_sb.Column[1].Add(RTTI_SPECIAL, SPC_NUCLEAR_BOMB, false) == true);
		CHECK(cnc_sidebar_td_strip_add(rs_sb, 1, RTTI_SPECIAL, SPC_NUCLEAR_BOMB, 0) == 1);
		cpp_house->NukeStrike.Ready = true;
		cnc_sidebar_td_house_set_spc(rs_house, 1, 0, 1, 0);
		SidebarClass::StripClass::SelectButton[1][1].Set_Owner(cpp_sb.Column[1], 1);
		cnc_sidebar_td_select_set_owner(1, 1, rs_sb, 1);
		SidebarClass::StripClass::SelectButton[1][1].Action(GadgetClass::LEFTPRESS, input);
		cnc_sidebar_td_select_action(1, 1, GadgetClass::LEFTPRESS, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_nuke_target");
		CHECK(Map.IsTargettingMode == SPC_NUCLEAR_BOMB);
		cpp_house->NukeStrike.Ready = false;
		cnc_sidebar_td_house_set_spc(rs_house, 1, 0, 0, 0);
		SidebarClass::StripClass::SelectButton[1][1].Action(GadgetClass::LEFTPRESS, input);
		cnc_sidebar_td_select_action(1, 1, GadgetClass::LEFTPRESS, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_impatient");
		CHECK(cpp_house->NukeStrike.ImpatientCount == 1);
		SidebarClass::StripClass::SelectButton[1][1].Action(GadgetClass::RIGHTPRESS, input);
		cnc_sidebar_td_select_action(1, 1, GadgetClass::RIGHTPRESS, &rs_input);
		Compare_All(&cpp_sb, rs_sb, "select_target_cancel");
		CHECK(Map.IsTargettingMode == 0);
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 16: SBGadget action + Zoom_Mode_Control combos + strip buttons.
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		KeyNumType input = KN_NONE;
		int rs_input = 0;
		CHECK(SidebarClass::Background.Action(0, input) == 1);
		CHECK(cnc_sidebar_td_sbgadget_action(0, &rs_input) == 1);
		Compare_All(&cpp_sb, rs_sb, "sbgadget_action");
		CHECK(Stub_Override_Mouse_Last() == MOUSE_NORMAL);
		// Strip Activate/Deactivate button list churn.
		cpp_sb.Column[0].ID = 0;
		cnc_sidebar_td_strip_set(rs_sb, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
		cpp_sb.Column[0].Activate();
		cnc_sidebar_td_strip_activate(rs_sb, 0);
		Compare_All(&cpp_sb, rs_sb, "strip_activate");
		CHECK(Stub_Add_Button_Count() == 6);
		CHECK(Stub_Gadget_Zap_Count == 6);
		cpp_sb.Column[0].Deactivate();
		cnc_sidebar_td_strip_deactivate(rs_sb, 0);
		Compare_All(&cpp_sb, rs_sb, "strip_deactivate");
		CHECK(Stub_Remove_Button_Count() == 6);
		cnc_sidebar_td_free(rs_sb);
	}

	// Case 17: Init_Theater (TD _RETRIEVE: CCFile read, no builds).
	Reset_Both();
	{
		alignas(SidebarClass) static unsigned char cpp_buf[sizeof(SidebarClass)]; memset(cpp_buf, 0, sizeof(cpp_buf)); SidebarClass &cpp_sb = *new(cpp_buf) SidebarClass();
		void *rs_sb = cnc_sidebar_td_new();
		HouseTypeStub cpp_type;
		HouseClass *cpp_house = Make_House_CPP(&cpp_type, 2);
		cpp_house->ActLike = 2;
		PlayerPtr = cpp_house;
		void *rs_house = cnc_sidebar_td_house_new();
		cnc_sidebar_td_house_set_class_house(rs_house, 2);
		cnc_sidebar_td_house_set_fields(rs_house, 2, 0, 1);
		cnc_sidebar_td_set_player_ptr(rs_house);
		cpp_sb.Init_Theater(THEATER_TEMPERATE);
		cnc_sidebar_td_init_theater(rs_sb, THEATER_TEMPERATE);
		Compare_All(&cpp_sb, rs_sb, "init_theater");
		CHECK(Stub_Power_Init_Theater_Last() == THEATER_TEMPERATE);
		CHECK(Stub_Translucent_Count() == 0);
		CHECK(Stub_Fading_Count() == 0);
		CHECK(Stub_MFCD_Count() == 0);
		cpp_sb.Init_Theater(THEATER_TEMPERATE);
		cnc_sidebar_td_init_theater(rs_sb, THEATER_TEMPERATE);
		Compare_All(&cpp_sb, rs_sb, "init_theater_again");
		delete cpp_house;
		cnc_sidebar_td_house_free(rs_house);
		cnc_sidebar_td_free(rs_sb);
	}

	printf("sidebar_td_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
