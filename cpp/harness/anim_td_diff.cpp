// Differential test: AnimClass from TIBERIANDAWN/ANIM.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/anim_td -isystem cpp/win32shim \
//   cpp/harness/anim_td_diff.cpp cpp/extracted/anim_td/anim_td.cpp \
//   cpp/extracted/anim_td/animstub.cpp \
//   rust/target/release/libcnc_anim_td.a -lpthread -ldl -lm -o /tmp/cnc_anim_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#define private public
#define protected public
#include "anim_td.h"
#undef private
#undef protected
extern int DrawShapeCalls, DrawShapeLastX, DrawShapeLastY, DrawShapeLastNum, DrawShapeLastWindow, DrawShapeLastFlags;
extern void const * DrawShapeLastShape, * DrawShapeLastFading, * DrawShapeLastGhost;
extern ObjectClass const * DrawShapeLastObj;
extern int ExplosionCalls, ExplosionLastStrength;
extern unsigned int ExplosionLastCoord;
extern TechnoClass * ExplosionLastSource;
extern int SoundEffectCalls;
extern VocType SoundLastSound;
extern unsigned int SoundLastCoord;
extern int ShakeScreenCalls, ShakeScreenLast;
extern int BuildFrameCountCalls, BuildFrameCountFixture, BuildFrameHeightCalls, BuildFrameHeightFixture;
extern int FileTimeCalls;
extern unsigned long FileTimeLowFixture, FileTimeHighFixture;
extern int RandomPickCalls;
void BulletStub_SetExplosionVictim(void *);
extern "C" {
void *cnc_anim_td_make(int, unsigned int, int, int, int);
void cnc_anim_td_free(void *);
void cnc_anim_td_init(void);
void cnc_anim_td_ai(void *);
int cnc_anim_td_mark(void *, int);
void cnc_anim_td_draw_it(void *, int, int, int);
int cnc_anim_td_render(void *, int);
void cnc_anim_td_detach(void *, unsigned int, int);
void cnc_anim_td_attach_to(void *, void *);
void cnc_anim_td_sort_above(void *, unsigned int);
void cnc_anim_td_set_owner(void *, int);
void cnc_anim_td_set_visible_flags(void *, unsigned int);
unsigned int cnc_anim_td_get_visible_flags(const void *);
void cnc_anim_td_make_invisible(void *);
void cnc_anim_td_make_visible(void *);
void cnc_anim_td_kill_at(void *, unsigned long long);
unsigned int cnc_anim_td_center_coord(const void *);
unsigned int cnc_anim_td_sort_y(const void *);
int cnc_anim_td_in_which_layer(const void *);
const short *cnc_anim_td_overlap_list(const void *);
const short *cnc_anim_td_occupy_list(const void *);
void cnc_anim_td_start(void *);
void cnc_anim_td_middle(void *);
void cnc_anim_td_chain(void *);
unsigned int cnc_anim_td_adjust_coord(void *, unsigned int);
unsigned int cnc_anim_td_as_target(const void *);
void cnc_anim_td_shorten(void *);
int cnc_anim_td_owner(const void *);
int cnc_anim_td_class_of_type(const void *);
unsigned int cnc_anim_td_coord(const void *);
void cnc_anim_td_set_coord(void *, unsigned int);
int cnc_anim_td_is_active(const void *);
void cnc_anim_td_set_active(void *, int);
int cnc_anim_td_rtti(const void *);
int cnc_anim_td_id(const void *);
void *cnc_anim_td_object(const void *);
void cnc_anim_td_set_object(void *, void *);
int cnc_anim_td_sort_target(const void *);
void cnc_anim_td_set_sort_target(void *, unsigned int);
int cnc_anim_td_owner_house(const void *);
void cnc_anim_td_set_owner_house(void *, int);
int cnc_anim_td_loops(const void *);
void cnc_anim_td_set_loops(void *, int);
int cnc_anim_td_delay(const void *);
void cnc_anim_td_set_delay(void *, int);
int cnc_anim_td_accum(const void *);
void cnc_anim_td_set_accum(void *, int);
int cnc_anim_td_stage(const void *);
void cnc_anim_td_set_stage(void *, int);
int cnc_anim_td_rate(const void *);
void cnc_anim_td_set_rate(void *, int);
int cnc_anim_td_is_to_delete(const void *);
void cnc_anim_td_set_is_to_delete(void *, int);
int cnc_anim_td_is_brand_new(const void *);
void cnc_anim_td_set_is_brand_new(void *, int);
int cnc_anim_td_is_alternate(const void *);
void cnc_anim_td_set_is_alternate(void *, int);
int cnc_anim_td_is_invisible(const void *);
void cnc_anim_td_set_is_invisible(void *, int);
unsigned int cnc_anim_td_visible_flags(const void *);
void *cnc_anim_td_virtual_anim(const void *);
void cnc_anim_td_set_virtual_anim(void *, void *);
unsigned long long cnc_anim_td_kill_time(const void *);
void cnc_anim_td_set_kill_time(void *, unsigned long long);
int cnc_anim_td_is_to_display(const void *);
void *cnc_anim_td_object_new(int, int);
void *cnc_anim_td_techno_new(int, int);
void *cnc_anim_td_building_new(void);
void *cnc_anim_td_unit_new(void);
void cnc_anim_td_register_object(void *);
void cnc_anim_td_unregister_object(void *);
void cnc_anim_td_reset_registry(void);
unsigned int cnc_anim_td_obj_coord(const void *);
void cnc_anim_td_obj_set_coord(void *, unsigned int);
int cnc_anim_td_obj_strength(const void *);
void cnc_anim_td_obj_set_strength(void *, int);
void cnc_anim_td_obj_set_active(void *, int);
void cnc_anim_td_obj_set_limbo(void *, int);
void cnc_anim_td_obj_set_down(void *, int);
void cnc_anim_td_obj_set_to_display(void *, int);
void cnc_anim_td_obj_set_anim_attached(void *, int);
int cnc_anim_td_obj_is_anim_attached(const void *);
void cnc_anim_td_obj_set_layer(void *, int);
int cnc_anim_td_obj_mark_calls(const void *);
int cnc_anim_td_obj_fire_out_calls(const void *);
int cnc_anim_td_obj_take_damage_calls(const void *);
int cnc_anim_td_obj_last_damage(const void *);
void cnc_anim_td_obj_set_damage_result(void *, int);
void cnc_anim_td_obj_set_enter_cell_result(void *, int);
void cnc_anim_td_obj_set_sentient(void *, int);
void cnc_anim_td_obj_set_footprint(void *, int);
void cnc_anim_td_obj_set_fixup(void *, unsigned int);
void cnc_anim_td_building_set_type(void *, int);
void cnc_anim_td_unit_set_type(void *, int);
void cnc_anim_td_techno_set_house(void *, void *);
void cnc_anim_td_techno_set_risk(void *, int);
void *cnc_anim_td_housetype_new(int);
void *cnc_anim_td_house_as_pointer(int);
void *cnc_anim_td_house_pool(int);
void cnc_anim_td_house_set_class(void *, void *);
void cnc_anim_td_house_set_human(void *, int);
void cnc_anim_td_house_set_remap(void *, unsigned long);
void *cnc_anim_td_anim_type_slot(int);
void cnc_anim_td_anim_type_set_field(void *, int, long long);
long long cnc_anim_td_anim_type_get_field(const void *, int);
void cnc_anim_td_anim_type_set_image(void *, unsigned long);
void *cnc_anim_td_map_cell(int);
void cnc_anim_td_cell_set_building(int, int);
int cnc_anim_td_coord_cell(unsigned int);
int cnc_anim_td_xy_cell(int, int);
unsigned int cnc_anim_td_cell_coord(int);
void cnc_anim_td_cell_set_terrain(int, unsigned long);
void cnc_anim_td_cell_set_unit(int, void *);
void cnc_anim_td_cell_set_tiberium(int, int);
int cnc_anim_td_cell_tiberium(int);
int cnc_anim_td_cell_reduce_calls(int);
void cnc_anim_td_logic_submit(void *);
void cnc_anim_td_logic_clear(void);
int cnc_anim_td_logic_count(void);
void *cnc_anim_td_logic_ptr(int);
void cnc_anim_td_map_set_shadow(unsigned long);
void cnc_anim_td_map_set_white(unsigned long);
void cnc_anim_td_map_set_translucent(unsigned long);
void cnc_anim_td_map_set_remap(int, int, unsigned long);
void cnc_anim_td_map_set_closest(unsigned int);
void cnc_anim_td_map_set_in_radar(int);
void cnc_anim_td_map_set_coord_to_pixel(int, int, int);
int cnc_anim_td_map_refresh_calls(void);
int cnc_anim_td_map_refresh_cell(void);
int cnc_anim_td_map_remove_calls(void);
int cnc_anim_td_map_submit_calls(void);
int cnc_anim_td_map_sight_calls(void);
int cnc_anim_td_map_closest_calls(void);
int cnc_anim_td_map_overlap_up_calls(void);
int cnc_anim_td_map_overlap_down_calls(void);
void cnc_anim_td_frame_set(int);
int cnc_anim_td_frame_get(void);
void cnc_anim_td_game_active_set(int);
void cnc_anim_td_scenario_init_set(int);
void cnc_anim_td_game_to_play_set(int);
void cnc_anim_td_game_speed_set(int);
void cnc_anim_td_player_ptr_set(void *);
int cnc_anim_td_random_pick_calls(void);
int cnc_anim_td_pool_allocate_calls(void);
int cnc_anim_td_pool_free_calls(void);
int cnc_anim_td_pool_free_all_calls(void);
int cnc_anim_td_anims_count(void);
void *cnc_anim_td_pool_ptr(int);
int cnc_anim_td_pool_id(const void *);
int cnc_anim_td_draw_shape_calls(void);
int cnc_anim_td_draw_shape_x(void);
int cnc_anim_td_draw_shape_y(void);
int cnc_anim_td_draw_shape_num(void);
int cnc_anim_td_draw_shape_window(void);
int cnc_anim_td_draw_shape_flags(void);
unsigned long cnc_anim_td_draw_shape_shape(void);
unsigned long cnc_anim_td_draw_shape_fading(void);
unsigned long cnc_anim_td_draw_shape_ghost(void);
const void *cnc_anim_td_draw_shape_obj(void);
int cnc_anim_td_explosion_calls(void);
unsigned int cnc_anim_td_explosion_coord(void);
int cnc_anim_td_explosion_strength(void);
int cnc_anim_td_explosion_warhead(void);
void *cnc_anim_td_explosion_source(void);
void cnc_anim_td_set_explosion_victim(void *);
int cnc_anim_td_sound_calls(void);
int cnc_anim_td_sound_last(void);
unsigned int cnc_anim_td_sound_coord(void);
int cnc_anim_td_shake_calls(void);
int cnc_anim_td_shake_last(void);
int cnc_anim_td_fade_calls(void);
unsigned long cnc_anim_td_fade_last_palette(void);
int cnc_anim_td_fade_last_ticks(void);
unsigned long cnc_anim_td_white_palette(void);
unsigned long cnc_anim_td_game_palette(void);
void cnc_anim_td_buildframe_set_count(int);
void cnc_anim_td_buildframe_set_height(int);
int cnc_anim_td_buildframe_count_calls(void);
int cnc_anim_td_buildframe_height_calls(void);
void cnc_anim_td_filetime_set(unsigned long, unsigned long);
int cnc_anim_td_filetime_calls(void);
int cnc_anim_td_smudge_live_count(void);
int cnc_anim_td_smudge_ctor_calls(void);
int cnc_anim_td_smudge_last_type(void);
unsigned int cnc_anim_td_smudge_last_coord(void);
void cnc_anim_td_smudge_reset(void);
void cnc_anim_td_reset_counters(void);
void cnc_anim_td_map_reset(void);
void cnc_anim_td_cells_reset(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static void *CPP[1024]; static void *RS[1024]; static int NCPP = 0, NRS = 0;
static int reg(bool rs, void *p) { if (rs) { RS[NRS] = p; return NRS++; } CPP[NCPP] = p; return NCPP++; }
static void *obj(bool rs, int i) { return rs ? RS[i] : CPP[i]; }
static int findidx(bool rs, const void *p) { void **t = rs ? RS : CPP; int n = rs ? NRS : NCPP; if (!p) return -1; for (int i = 0; i < n; i++) if (t[i] == p) return i; return -777; }
static unsigned int XYU(int x, int y) { return ((unsigned int)(x & 0xFFFF)) | (((unsigned int)(y & 0xFFFF)) << 16); }
static unsigned int CC(int cx, int cy) { return XYU(cx * 256 + 128, cy * 256 + 128); }
static void reset_all(void) {
	AnimClass::Init();
	Stub_ResetRegistry();
	Frame = 0; GameActive = true; ScenarioInit = 0; GameToPlay = 0; GameSpeed = 0; PlayerPtr = NULL;
	Map = MapClass(); Logic = LogicStub();
	for (int i = 0; i < MAP_CELL_TOTAL; i++) StubMapCells[i] = CellClass();
	DrawShapeCalls = DrawShapeLastX = DrawShapeLastY = DrawShapeLastNum = DrawShapeLastWindow = DrawShapeLastFlags = 0;
	DrawShapeLastShape = DrawShapeLastFading = DrawShapeLastGhost = NULL; DrawShapeLastObj = NULL;
	ExplosionCalls = 0; ExplosionLastStrength = 0; ExplosionLastWarhead = WARHEAD_NONE; ExplosionLastCoord = 0; ExplosionLastSource = NULL;
	SoundEffectCalls = 0; SoundLastSound = VOC_NONE; SoundLastCoord = 0;
	ShakeScreenCalls = ShakeScreenLast = 0;
	FadeCalls = FadeLastTicks = 0; FadeLastPalette = NULL;
	BuildFrameCountCalls = BuildFrameHeightCalls = 0;
	FileTimeCalls = 0;
	RandomPickCalls = 0;
	Anims.AllocateCalls = Anims.FreeCalls = Anims.FreeAllCalls = 0;
	Options.Normalize_Delay_Calls = 0;
	SmudgeClass::Reset();
	for (int i = 0; i < HOUSE_COUNT; i++) { HouseClass *h = HouseClass::As_Pointer((HousesType)i); if (h) *h = HouseClass(); }
	cnc_anim_td_init();
	cnc_anim_td_reset_registry();
	cnc_anim_td_frame_set(0); cnc_anim_td_game_active_set(1); cnc_anim_td_scenario_init_set(0); cnc_anim_td_game_to_play_set(0); cnc_anim_td_game_speed_set(0); cnc_anim_td_player_ptr_set(NULL);
	cnc_anim_td_map_reset(); cnc_anim_td_logic_clear(); cnc_anim_td_cells_reset();
	cnc_anim_td_reset_counters();
	NCPP = 0; NRS = 0;
}
static void snap_cpp(AnimClass const *t, long long *o) {
	o[0] = t->Coord; o[1] = t->RTTI; o[2] = t->ID; o[3] = t->IsActive;
	o[4] = findidx(false, t->Object); o[5] = t->SortTarget; o[6] = t->OwnerHouse; o[7] = t->Loops;
	o[8] = t->Delay; o[9] = t->Accum; o[10] = t->Fetch_Stage(); o[11] = t->Fetch_Rate();
	o[12] = 0; o[13] = t->IsToDelete; o[14] = t->IsBrandNew; o[15] = t->IsAlternate;
	o[16] = t->IsInvisible; o[17] = t->VisibleFlags; o[18] = findidx(false, t->VirtualAnim);
	o[19] = (long long)t->KillTime; o[20] = t->Class ? (int)t->Class->Type : -999;
	o[21] = t->IsToDisplay; o[22] = t->IsInLimbo; o[23] = t->IsDown;
}
static void snap_rs(void *tp, long long *o) {
	AnimClass const *t = (AnimClass const *)tp;
	o[0] = cnc_anim_td_coord(tp); o[1] = cnc_anim_td_rtti(tp); o[2] = cnc_anim_td_id(tp); o[3] = cnc_anim_td_is_active(tp);
	o[4] = findidx(true, cnc_anim_td_object(tp)); o[5] = cnc_anim_td_sort_target(tp); o[6] = cnc_anim_td_owner_house(tp); o[7] = cnc_anim_td_loops(tp);
	o[8] = cnc_anim_td_delay(tp); o[9] = cnc_anim_td_accum(tp); o[10] = cnc_anim_td_stage(tp); o[11] = cnc_anim_td_rate(tp);
	o[12] = 0; o[13] = cnc_anim_td_is_to_delete(tp); o[14] = cnc_anim_td_is_brand_new(tp); o[15] = cnc_anim_td_is_alternate(tp);
	o[16] = cnc_anim_td_is_invisible(tp); o[17] = cnc_anim_td_visible_flags(tp); o[18] = findidx(true, cnc_anim_td_virtual_anim(tp));
	o[19] = (long long)cnc_anim_td_kill_time(tp); o[20] = cnc_anim_td_class_of_type(tp);
	o[21] = cnc_anim_td_is_to_display(tp); o[22] = -777; o[23] = -777;
	(void)t;
}
static void compare_anim(AnimClass *cpp_ptr, void *rs_ptr, const char *tag) {
	long long a[24], b[24]; snap_cpp(cpp_ptr, a); snap_rs(rs_ptr, b);
	for (int i = 0; i < 24; i++) {
		if (i == 12 || i == 22 || i == 23) continue; // StageTimer/limbo/down not exposed on Rust side
		checks++; if (a[i] != b[i]) { failures++; std::printf("FAIL %s snap[%d] cpp=%lld rs=%lld\n", tag, i, a[i], b[i]); }
	}
}
static int palette_id(bool rs, void const *p) {
	if (!p) return 0;
	if (rs) {
		if ((unsigned long)p == cnc_anim_td_white_palette()) return 1;
		if ((unsigned long)p == cnc_anim_td_game_palette()) return 2;
		return 9;
	}
	if (p == WhitePalette) return 1;
	if (p == GamePalette) return 2;
	return 9;
}
static void compare_rec(const char *tag) {
	#define CINT(cppv, rsv, what) do { checks++; if ((long long)(cppv) != (long long)(rsv)) { failures++; std::printf("FAIL %s %s cpp=%lld rs=%lld\n", tag, what, (long long)(cppv), (long long)(rsv)); } } while (0)
	CINT(DrawShapeCalls, cnc_anim_td_draw_shape_calls(), "draw calls");
	CINT(DrawShapeLastX, cnc_anim_td_draw_shape_x(), "draw x");
	CINT(DrawShapeLastY, cnc_anim_td_draw_shape_y(), "draw y");
	CINT(DrawShapeLastNum, cnc_anim_td_draw_shape_num(), "draw num");
	CINT(DrawShapeLastWindow, cnc_anim_td_draw_shape_window(), "draw window");
	CINT(DrawShapeLastFlags, cnc_anim_td_draw_shape_flags(), "draw flags");
	CINT((unsigned long)DrawShapeLastShape, cnc_anim_td_draw_shape_shape(), "draw shape");
	CINT((unsigned long)DrawShapeLastFading, cnc_anim_td_draw_shape_fading(), "draw fading");
	CINT((unsigned long)DrawShapeLastGhost, cnc_anim_td_draw_shape_ghost(), "draw ghost");
	CINT(findidx(false, DrawShapeLastObj), findidx(true, cnc_anim_td_draw_shape_obj()), "draw obj");
	CINT(ExplosionCalls, cnc_anim_td_explosion_calls(), "explosion calls");
	CINT(ExplosionLastCoord, cnc_anim_td_explosion_coord(), "explosion coord");
	CINT(ExplosionLastStrength, cnc_anim_td_explosion_strength(), "explosion strength");
	CINT(ExplosionLastWarhead, cnc_anim_td_explosion_warhead(), "explosion warhead");
	CINT(findidx(false, ExplosionLastSource), findidx(true, cnc_anim_td_explosion_source()), "explosion source");
	CINT(SoundEffectCalls, cnc_anim_td_sound_calls(), "sound calls");
	CINT(SoundLastSound, cnc_anim_td_sound_last(), "sound last");
	CINT(SoundLastCoord, cnc_anim_td_sound_coord(), "sound coord");
	CINT(ShakeScreenCalls, cnc_anim_td_shake_calls(), "shake calls");
	CINT(ShakeScreenLast, cnc_anim_td_shake_last(), "shake last");
	CINT(FadeCalls, cnc_anim_td_fade_calls(), "fade calls");
	CINT(palette_id(false, FadeLastPalette), palette_id(true, (void const *)(uintptr_t)cnc_anim_td_fade_last_palette()), "fade palette");
	CINT(FadeLastTicks, cnc_anim_td_fade_last_ticks(), "fade ticks");
	CINT(BuildFrameCountCalls, cnc_anim_td_buildframe_count_calls(), "bfcount calls");
	CINT(BuildFrameHeightCalls, cnc_anim_td_buildframe_height_calls(), "bfheight calls");
	CINT(FileTimeCalls, cnc_anim_td_filetime_calls(), "filetime calls");
	CINT(RandomPickCalls, cnc_anim_td_random_pick_calls(), "randompick calls");
	CINT(Anims.AllocateCalls, cnc_anim_td_pool_allocate_calls(), "pool alloc");
	CINT(Anims.FreeCalls, cnc_anim_td_pool_free_calls(), "pool free");
	CINT(Anims.FreeAllCalls, cnc_anim_td_pool_free_all_calls(), "pool freeall");
	CINT(Anims.Count(), cnc_anim_td_anims_count(), "pool count");
	CINT(SmudgeClass::LiveCount(), cnc_anim_td_smudge_live_count(), "smudge live");
	CINT(SmudgeClass::CtorCalls, cnc_anim_td_smudge_ctor_calls(), "smudge ctor");
	CINT(SmudgeClass::LastType, cnc_anim_td_smudge_last_type(), "smudge type");
	CINT(SmudgeClass::LastCoord, cnc_anim_td_smudge_last_coord(), "smudge coord");
	CINT(Map.RefreshCalls, cnc_anim_td_map_refresh_calls(), "map refresh");
	CINT(Map.LastRefreshCell, cnc_anim_td_map_refresh_cell(), "map refresh cell");
	CINT(Map.RemoveCalls, cnc_anim_td_map_remove_calls(), "map remove");
	CINT(Map.SubmitCalls, cnc_anim_td_map_submit_calls(), "map submit");
	CINT(Map.SightCalls, cnc_anim_td_map_sight_calls(), "map sight");
	CINT(Map.ClosestCalls, cnc_anim_td_map_closest_calls(), "map closest");
	CINT(Map.OverlapUpCalls, cnc_anim_td_map_overlap_up_calls(), "map overlap up");
	CINT(Map.OverlapDownCalls, cnc_anim_td_map_overlap_down_calls(), "map overlap down");
	CINT(Options.Normalize_Delay_Calls, 0, "normalize calls placeholder");
	#undef CINT
}
// ---- fixture helpers ----
static void tt_reset(bool rs, int type) {
	if (rs) {
		void *s = cnc_anim_td_anim_type_slot(type);
		for (int f = 0; f <= 22; f++) {
			long long dflt = 0;
			if (f == 9) dflt = 1;
			if (f == 12) dflt = -1;
			if (f == 13) dflt = 0x100;
			if (f == 0 || f == 11 || f == 14 || f == 10) dflt = -1;
			cnc_anim_td_anim_type_set_field(s, f, dflt);
		}
		cnc_anim_td_anim_type_set_image(s, 0);
	} else {
		AnimTypeClass *s = AnimStub_TypeSlot(type);
		*s = AnimTypeClass();
	}
}
static void tt_set(bool rs, int type, int field, long long v) {
	if (rs) cnc_anim_td_anim_type_set_field(cnc_anim_td_anim_type_slot(type), field, v);
	else {
		AnimTypeClass *s = AnimStub_TypeSlot(type);
		switch (field) {
			case 0: s->Type = (AnimType)v; break;
			case 1: s->Size = (int)v; break;
			case 2: s->Biggest = (int)v; break;
			case 3: s->Damage = (unsigned int)v; break;
			case 4: s->Delay = (unsigned char)v; break;
			case 5: s->Start = (int)v; break;
			case 6: s->LoopStart = (int)v; break;
			case 7: s->LoopEnd = (int)v; break;
			case 8: s->Stages = (int)v; break;
			case 9: s->Loops = (char)v; break;
			case 10: s->Sound = (VocType)v; break;
			case 11: s->ChainTo = (AnimType)v; break;
			case 12: s->VirtualStages = (int)v; break;
			case 13: s->VirtualScale = (int)v; break;
			case 14: s->VirtualAnim = (AnimType)v; break;
			case 15: s->IsNormalized = (unsigned)v; break;
			case 16: s->IsGroundLayer = (unsigned)v; break;
			case 17: s->IsTranslucent = (unsigned)v; break;
			case 18: s->IsWhiteTrans = (unsigned)v; break;
			case 19: s->IsFlameThrower = (unsigned)v; break;
			case 20: s->IsScorcher = (unsigned)v; break;
			case 21: s->IsCraterForming = (unsigned)v; break;
			case 22: s->IsSticky = (unsigned)v; break;
			default: break;
		}
	}
}
static void tt_image(bool rs, int type, unsigned long img) {
	if (rs) cnc_anim_td_anim_type_set_image(cnc_anim_td_anim_type_slot(type), img);
	else AnimStub_TypeSlot(type)->ImageData = (void const *)(uintptr_t)img;
}
static int mk_anim(bool rs, int type, unsigned int coord, int delay, int loop, int alt) {
	void *p;
	if (rs) p = cnc_anim_td_make(type, coord, delay, loop, alt);
	else p = new AnimClass((AnimType)type, coord, (unsigned char)delay, (char)loop, alt != 0);
	int idx = reg(rs, p);
	void *virt = rs ? cnc_anim_td_virtual_anim(p) : (void *)((AnimClass *)p)->VirtualAnim;
	if (virt) reg(rs, virt);
	return idx;
}
static int mk_object(bool rs, int rtti, int id, unsigned int coord) {
	void *p;
	if (rs) { p = cnc_anim_td_object_new(rtti, id); cnc_anim_td_obj_set_coord(p, coord); cnc_anim_td_register_object(p); }
	else { ObjectClass *o = new ObjectClass((RTTIType)rtti, id); o->Set_Active(); o->Coord = coord; Stub_RegisterObject(o); p = o; }
	return reg(rs, p);
}
static int mk_building(bool rs, int stype, unsigned int coord) {
	void *p;
	if (rs) { p = cnc_anim_td_building_new(); cnc_anim_td_building_set_type(p, stype); cnc_anim_td_obj_set_coord(p, coord); cnc_anim_td_register_object(p); }
	else { BuildingClass *b = new BuildingClass(); b->Set_Active(); b->Type = (StructType)stype; b->Coord = coord; Stub_RegisterObject(b); p = b; }
	return reg(rs, p);
}
static int mk_unit(bool rs, int utype, unsigned int coord) {
	void *p;
	if (rs) { p = cnc_anim_td_unit_new(); cnc_anim_td_unit_set_type(p, utype); cnc_anim_td_obj_set_coord(p, coord); cnc_anim_td_register_object(p); }
	else { UnitClass *u = new UnitClass(); u->Set_Active(); u->Type = (UnitType)utype; u->Coord = coord; Stub_RegisterObject(u); p = u; }
	return reg(rs, p);
}
static int mk_techno(bool rs, int rtti, int id, unsigned int coord) {
	void *p;
	if (rs) { p = cnc_anim_td_techno_new(rtti, id); cnc_anim_td_obj_set_coord(p, coord); cnc_anim_td_register_object(p); }
	else { TechnoClass *t = new TechnoClass((RTTIType)rtti, id); t->Set_Active(); t->Coord = coord; Stub_RegisterObject(t); p = t; }
	return reg(rs, p);
}
static int house_idx(bool rs, int h) {
	void *p = rs ? cnc_anim_td_house_pool(h) : (void *)HouseClass::As_Pointer((HousesType)h);
	return reg(rs, p);
}
static void house_setup(bool rs, int hi, int house_ty, unsigned long remap) {
	void *hp = rs ? cnc_anim_td_housetype_new(house_ty) : (void *)new HouseTypeClass((HousesType)house_ty);
	reg(rs, hp);
	if (rs) { cnc_anim_td_house_set_class(obj(true, hi), hp); cnc_anim_td_house_set_remap(obj(true, hi), remap); }
	else { ((HouseClass *)obj(false, hi))->Class = (HouseTypeClass *)hp; ((HouseClass *)obj(false, hi))->RemapTableValue = (void const *)(uintptr_t)remap; }
}
static void compare_both(int cidx, int ridx, const char *tag) { compare_anim((AnimClass *)obj(false, cidx), obj(true, ridx), tag); }

static void scenario_ctor(void) {
	// default fixture + timedelay 0 (Start in ctor)
	reset_all();
	int ca = -1, ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 3); tt_set(rs, ANIM_FIRE_SMALL, 7, 3);
		tt_set(rs, ANIM_FIRE_SMALL, 4, 2); tt_set(rs, ANIM_FIRE_SMALL, 5, 0);
		tt_image(rs, ANIM_FIRE_SMALL, 0x1234);
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 0, 1, 0);
		if (rs) ra = a; else ca = a;
	}
	compare_both(ca, ra, "ctor default");
	compare_rec("ctor default rec");
	CHECK(cnc_anim_td_anim_type_get_field(cnc_anim_td_anim_type_slot(ANIM_FIRE_SMALL), 8) == 3, "stages kept");
	// timedelay + loops calc + lazy stages + virtual spawn + atom door adjust + lz sight
	reset_all();
	int ca2 = -1, ra2 = -1, ca3 = -1, ra3 = -1, ca4 = -1, ra4 = -1, ca5 = -1, ra5 = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, -1); tt_set(rs, ANIM_FIRE_SMALL, 7, -1);
		tt_set(rs, ANIM_FIRE_SMALL, 4, 0); tt_set(rs, ANIM_FIRE_SMALL, 9, 2);
		tt_set(rs, ANIM_FIRE_SMALL, 14, ANIM_ATOM_BLAST);
		tt_image(rs, ANIM_FIRE_SMALL, 0x2222);
		tt_reset(rs, ANIM_ATOM_BLAST);
		tt_set(rs, ANIM_ATOM_BLAST, 0, ANIM_ATOM_BLAST);
		tt_set(rs, ANIM_ATOM_BLAST, 8, 2); tt_set(rs, ANIM_ATOM_BLAST, 7, 2); tt_set(rs, ANIM_ATOM_BLAST, 9, 1);
		tt_reset(rs, ANIM_SMOKE_M);
		tt_set(rs, ANIM_SMOKE_M, 0, ANIM_SMOKE_M);
		tt_set(rs, ANIM_SMOKE_M, 8, 4); tt_set(rs, ANIM_SMOKE_M, 7, 4); tt_set(rs, ANIM_SMOKE_M, 9, -1);
		tt_reset(rs, ANIM_ATOM_DOOR);
		tt_set(rs, ANIM_ATOM_DOOR, 0, ANIM_ATOM_DOOR);
		tt_set(rs, ANIM_ATOM_DOOR, 8, 1); tt_set(rs, ANIM_ATOM_DOOR, 7, 1); tt_set(rs, ANIM_ATOM_DOOR, 9, 1);
		tt_reset(rs, ANIM_LZ_SMOKE);
		tt_set(rs, ANIM_LZ_SMOKE, 0, ANIM_LZ_SMOKE);
		tt_set(rs, ANIM_LZ_SMOKE, 8, 1); tt_set(rs, ANIM_LZ_SMOKE, 7, 1); tt_set(rs, ANIM_LZ_SMOKE, 9, 1);
		if (rs) cnc_anim_td_buildframe_set_count(7); else BuildFrameCountFixture = 7;
		int a2 = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 2, 3, 1);
		int a3 = mk_anim(rs, ANIM_SMOKE_M, CC(12, 12), 0, 5, 0);
		int a4 = mk_anim(rs, ANIM_ATOM_DOOR, CC(20, 20), 1, 1, 0);
		int a5 = mk_anim(rs, ANIM_LZ_SMOKE, CC(30, 30), 1, 1, 0);
		if (rs) { ra2 = a2; ra3 = a3; ra4 = a4; ra5 = a5; } else { ca2 = a2; ca3 = a3; ca4 = a4; ca5 = a5; }
	}
	compare_both(ca2, ra2, "ctor lazy+virtual");
	compare_both(ca3, ra3, "ctor loops-neg");
	compare_both(ca4, ra4, "ctor atom-door adjust");
	compare_both(ca5, ra5, "ctor lz sight");
	compare_rec("ctor2 rec");
	CHECK(cnc_anim_td_loops(obj(true, ra2)) == 6, "loops calc 3*2");
	CHECK(cnc_anim_td_loops(obj(true, ra3)) == -1, "loops neg passthrough");
	CHECK(cnc_anim_td_anim_type_get_field(cnc_anim_td_anim_type_slot(ANIM_FIRE_SMALL), 8) == 7, "lazy stages from buildframe count");
}

static void draw_case(bool rs, int type, int window, int alt, int owner_house, int stage) {
	tt_reset(rs, type);
	tt_set(rs, type, 0, type);
	tt_set(rs, type, 8, 3); tt_set(rs, type, 7, 3); tt_set(rs, type, 5, 5);
	tt_set(rs, type, 9, 1);
	tt_image(rs, type, 0x1234);
	int a = mk_anim(rs, type, CC(10, 10), 5, 1, alt);
	void *p = obj(rs, a);
	if (rs) { cnc_anim_td_set_stage(p, stage); if (owner_house >= 0) cnc_anim_td_set_owner_house(p, owner_house); cnc_anim_td_draw_it(p, 100, 100, window); }
	else { AnimClass *t = (AnimClass *)p; t->Set_Stage((unsigned short)stage); if (owner_house >= 0) t->OwnerHouse = (HousesType)owner_house; t->Draw_It(100, 100, (WindowNumberType)window); }
	return;
	(void)a;
}
static void scenario_draw(void) {
	struct Case { int type; int window; int alt; int owner; int stage; const char *tag; };
	static const Case cases[] = {
		{ANIM_FIRE_SMALL, WINDOW_TACTICAL, 0, -1, 1, "draw basic"},
		{ANIM_FLAG, WINDOW_TACTICAL, 1, HOUSE_GOOD, 0, "draw flag house remap"},
		{ANIM_FLAG, WINDOW_TACTICAL, 1, -1, 0, "draw flag gold remap"},
		{ANIM_ION_CANNON, WINDOW_VIRTUAL, 0, -1, 0, "draw ion virtual"},
		{ANIM_ION_CANNON, WINDOW_TACTICAL, 0, -1, 0, "draw ion tactical"},
		{ANIM_BEACON_VIRTUAL, WINDOW_TACTICAL, 0, -1, 0, "draw beacon virtual size"},
		{ANIM_ATOM_BLAST, WINDOW_TACTICAL, 0, -1, 0, "draw atom shadow"},
		{ANIM_FIRE_SMALL, WINDOW_TACTICAL, 0, -1, 5, "draw beyond stages tactical"},
		{ANIM_FIRE_SMALL, WINDOW_VIRTUAL, 0, -1, 5, "draw beyond stages virtual"},
	};
	for (unsigned ci = 0; ci < sizeof(cases) / sizeof(cases[0]); ci++) {
		reset_all();
		int ca = -1, ra = -1;
		for (int side = 0; side < 2; side++) {
			bool rs = side == 1;
			int hi = house_idx(rs, HOUSE_GOOD);
			house_setup(rs, hi, HOUSE_GOOD, 0xAAAA);
			if (rs) { cnc_anim_td_map_set_shadow(0x1111); cnc_anim_td_map_set_white(0x2222); cnc_anim_td_map_set_translucent(0x3333); cnc_anim_td_map_set_remap(HOUSE_GOOD, 0, 0x4444); cnc_anim_td_buildframe_set_height(20); }
			else { Map.UnitShadow = (void const *)(uintptr_t)0x1111; Map.WhiteTranslucentTable = (void const *)(uintptr_t)0x2222; Map.TranslucentTable = (void const *)(uintptr_t)0x3333; Map.RemapTables[HOUSE_GOOD][0] = (void const *)(uintptr_t)0x4444; BuildFrameHeightFixture = 20; }
			// per-case translucency flags
			if (cases[ci].type == ANIM_FIRE_SMALL && ci == 0) { tt_set(rs, ANIM_FIRE_SMALL, 18, 1); }
			draw_case(rs, cases[ci].type, cases[ci].window, cases[ci].alt, cases[ci].owner, cases[ci].stage);
			// recover anim index: last registered anim is at table end-? draw_case registered anim + maybe virtual; find via pool count: use stored indices from draw_case return lost; instead re-derive: anims are registered in order, first anim after house entries.
			(void)ca; (void)ra; (void)hi;
		}
		compare_rec(cases[ci].tag);
	}
	// invisible + virtual recursion
	reset_all();
	int ca = -1, ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 3); tt_set(rs, ANIM_FIRE_SMALL, 7, 3); tt_set(rs, ANIM_FIRE_SMALL, 9, 1);
		tt_image(rs, ANIM_FIRE_SMALL, 0x1234);
		tt_reset(rs, ANIM_ATOM_BLAST);
		tt_set(rs, ANIM_ATOM_BLAST, 0, ANIM_ATOM_BLAST);
		tt_set(rs, ANIM_ATOM_BLAST, 8, 2); tt_set(rs, ANIM_ATOM_BLAST, 7, 2); tt_set(rs, ANIM_ATOM_BLAST, 9, 1);
		tt_image(rs, ANIM_ATOM_BLAST, 0x5555);
		// make FIRE_SMALL anim whose Class.VirtualAnim points to ATOM_BLAST so ctor spawns virtual
		tt_set(rs, ANIM_FIRE_SMALL, 14, ANIM_ATOM_BLAST);
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 5, 1, 0);
		void *p = obj(rs, a);
		if (rs) cnc_anim_td_draw_it(p, 100, 100, WINDOW_VIRTUAL);
		else ((AnimClass *)p)->Draw_It(100, 100, WINDOW_VIRTUAL);
		if (rs) ra = a; else ca = a;
	}
	compare_both(ca, ra, "draw virtual recursion");
	compare_rec("draw virtual rec");
}

static void scenario_ai(void) {
	reset_all();
	int ca = -1, ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 2); tt_set(rs, ANIM_FIRE_SMALL, 7, 2); tt_set(rs, ANIM_FIRE_SMALL, 4, 1); tt_set(rs, ANIM_FIRE_SMALL, 9, 1); tt_set(rs, ANIM_FIRE_SMALL, 2, 99);
		tt_image(rs, ANIM_FIRE_SMALL, 0x1234);
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 0, 1, 0);
		void *p = obj(rs, a);
		if (rs) { ra = a; for (int i = 0; i < 4; i++) cnc_anim_td_ai(p); }
		else { ca = a; AnimClass *t = (AnimClass *)p; for (int i = 0; i < 4; i++) t->AI(); }
	}
	compare_both(ca, ra, "ai end delete");
	compare_rec("ai end rec");
	CHECK(cnc_anim_td_anims_count() == 0, "ai pool empty after end");
	// delay variant
	reset_all();
	ca = ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 5); tt_set(rs, ANIM_FIRE_SMALL, 7, 5); tt_set(rs, ANIM_FIRE_SMALL, 4, 1); tt_set(rs, ANIM_FIRE_SMALL, 9, 1);
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 2, 1, 0);
		void *p = obj(rs, a);
		if (rs) { ra = a; cnc_anim_td_ai(p); cnc_anim_td_ai(p); cnc_anim_td_ai(p); cnc_anim_td_ai(p); }
		else { ca = a; AnimClass *t = (AnimClass *)p; t->AI(); t->AI(); t->AI(); t->AI(); }
	}
	compare_both(ca, ra, "ai delay");
	compare_rec("ai delay rec");
}

static void scenario_damage_attach(void) {
	reset_all();
	int ca = -1, ra = -1, co = -1, ro = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 99); tt_set(rs, ANIM_FIRE_SMALL, 7, 99); tt_set(rs, ANIM_FIRE_SMALL, 4, 1); tt_set(rs, ANIM_FIRE_SMALL, 9, 1); tt_set(rs, ANIM_FIRE_SMALL, 3, 300); tt_set(rs, ANIM_FIRE_SMALL, 2, 99);
		int o = mk_object(rs, RTTI_UNIT, 7, CC(20, 20));
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(20, 20), 0, 1, 0);
		void *p = obj(rs, a); void *op = obj(rs, o);
		if (rs) { ra = a; ro = o; cnc_anim_td_attach_to(p, op); cnc_anim_td_ai(p); cnc_anim_td_ai(p); cnc_anim_td_ai(p); cnc_anim_td_obj_set_damage_result(op, RESULT_DESTROYED); cnc_anim_td_ai(p); }
		else { ca = a; co = o; AnimClass *t = (AnimClass *)p; t->Attach_To((ObjectClass *)op); t->AI(); t->AI(); t->AI(); ((ObjectClass *)op)->DamageResult = RESULT_DESTROYED; t->AI(); }
	}
	compare_both(ca, ra, "damage destroy");
	compare_rec("damage rec");
	CHECK(cnc_anim_td_obj_strength(obj(true, ro)) == 252, "obj strength after 3 damage ticks");
	CHECK(cnc_anim_td_obj_take_damage_calls(obj(true, ro)) == 3, "obj take damage calls");
	CHECK(cnc_anim_td_obj_is_anim_attached(obj(true, ro)) == 0, "obj detached flag cleared");
	// detach cases
	reset_all();
	ca = ra = co = ro = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 99); tt_set(rs, ANIM_FIRE_SMALL, 7, 99); tt_set(rs, ANIM_FIRE_SMALL, 4, 1); tt_set(rs, ANIM_FIRE_SMALL, 9, 1);
		int o = mk_object(rs, RTTI_UNIT, 7, CC(20, 20));
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(20, 20), 0, 1, 0);
		void *p = obj(rs, a); void *op = obj(rs, o);
		unsigned int tgt = (2u << 12) | 7u; // KIND_UNIT=2, id 7
		if (rs) { ra = a; ro = o; cnc_anim_td_attach_to(p, op); cnc_anim_td_detach(p, 999, 1); cnc_anim_td_detach(p, tgt, 0); cnc_anim_td_detach(p, tgt, 1); cnc_anim_td_ai(p); }
		else { ca = a; co = o; AnimClass *t = (AnimClass *)p; t->Attach_To((ObjectClass *)op); t->Detach((TARGET)999, true); t->Detach((TARGET)tgt, false); t->Detach((TARGET)tgt, true); t->AI(); }
	}
	compare_both(ca, ra, "detach delete");
	compare_rec("detach rec");
}

static void scenario_loop_chain(void) {
	reset_all();
	int ca = -1, ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 4); tt_set(rs, ANIM_FIRE_SMALL, 7, 3); tt_set(rs, ANIM_FIRE_SMALL, 6, 1); tt_set(rs, ANIM_FIRE_SMALL, 5, 0); tt_set(rs, ANIM_FIRE_SMALL, 4, 1); tt_set(rs, ANIM_FIRE_SMALL, 9, 2); tt_set(rs, ANIM_FIRE_SMALL, 11, ANIM_SMOKE_M); tt_set(rs, ANIM_FIRE_SMALL, 2, 99);
		tt_reset(rs, ANIM_SMOKE_M);
		tt_set(rs, ANIM_SMOKE_M, 0, ANIM_SMOKE_M);
		tt_set(rs, ANIM_SMOKE_M, 8, 5); tt_set(rs, ANIM_SMOKE_M, 7, 5); tt_set(rs, ANIM_SMOKE_M, 5, 2); tt_set(rs, ANIM_SMOKE_M, 4, 3); tt_set(rs, ANIM_SMOKE_M, 9, 1);
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 0, 1, 0);
		void *p = obj(rs, a);
		if (rs) { ra = a; for (int i = 0; i < 12; i++) cnc_anim_td_ai(p); }
		else { ca = a; AnimClass *t = (AnimClass *)p; for (int i = 0; i < 12; i++) t->AI(); }
	}
	compare_both(ca, ra, "loop chain");
	compare_rec("loop chain rec");
	CHECK(cnc_anim_td_class_of_type(obj(true, ra)) == ANIM_SMOKE_M, "chained type");
	CHECK(cnc_anim_td_stage(obj(true, ra)) == 3, "chained stage after LoopEnd restart + Start advance");
	CHECK(cnc_anim_td_rate(obj(true, ra)) == 3, "chained rate");
	// virtual-end stays invisible; killtime; ground refresh; lz vanish
	reset_all();
	ca = ra = -1;
	int ca2 = -1, ra2 = -1, ca3 = -1, ra3 = -1, ca4 = -1, ra4 = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 8, 2); tt_set(rs, ANIM_FIRE_SMALL, 7, 2); tt_set(rs, ANIM_FIRE_SMALL, 4, 1); tt_set(rs, ANIM_FIRE_SMALL, 9, 1); tt_set(rs, ANIM_FIRE_SMALL, 12, 2); tt_set(rs, ANIM_FIRE_SMALL, 14, ANIM_SMOKE_M);
		tt_reset(rs, ANIM_SMOKE_M);
		tt_set(rs, ANIM_SMOKE_M, 0, ANIM_SMOKE_M);
		tt_set(rs, ANIM_SMOKE_M, 8, 2); tt_set(rs, ANIM_SMOKE_M, 7, 2); tt_set(rs, ANIM_SMOKE_M, 9, 1); tt_set(rs, ANIM_SMOKE_M, 16, 1);
		tt_reset(rs, ANIM_LZ_SMOKE);
		tt_set(rs, ANIM_LZ_SMOKE, 0, ANIM_LZ_SMOKE);
		tt_set(rs, ANIM_LZ_SMOKE, 8, 5); tt_set(rs, ANIM_LZ_SMOKE, 7, 5); tt_set(rs, ANIM_LZ_SMOKE, 9, 1);
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 0, 1, 0);
		int a2 = mk_anim(rs, ANIM_SMOKE_M, CC(12, 12), 0, 1, 0);
		int a3 = mk_anim(rs, ANIM_LZ_SMOKE, CC(14, 14), 0, 1, 0);
		void *p = obj(rs, a); void *p2 = obj(rs, a2); void *p3 = obj(rs, a3);
		if (rs) {
			ra = a; ra2 = a2; ra3 = a3;
			cnc_anim_td_kill_at(p2, 100);
			cnc_anim_td_filetime_set(200, 0);
			cnc_anim_td_cell_set_building(cnc_anim_td_coord_cell(CC(14, 14)), 1);
			for (int i = 0; i < 5; i++) cnc_anim_td_ai(p);
			cnc_anim_td_ai(p2);
			cnc_anim_td_ai(p3);
		} else {
			ca = a; ca2 = a2; ca3 = a3;
			((AnimClass *)p2)->Kill_At(100);
			FileTimeLowFixture = 200; FileTimeHighFixture = 0;
			StubMapCells[XY_Cell(14, 14)].BuildingHere = true;
			AnimClass *t = (AnimClass *)p; for (int i = 0; i < 5; i++) t->AI();
			((AnimClass *)p2)->AI();
			((AnimClass *)p3)->AI();
		}
		(void)ca4; (void)ra4;
	}
	compare_both(ca, ra, "virtual end invisible");
	compare_both(ca2, ra2, "killtime delete");
	compare_both(ca3, ra3, "lz vanish");
	compare_rec("loop2 rec");
	CHECK(cnc_anim_td_is_invisible(obj(true, ra)) == 1, "virtual-end invisible");
	CHECK(cnc_anim_td_is_active(obj(true, ra2)) == 0, "killtime deleted");
}

static void scenario_middle(void) {
	reset_all();
	int ca = -1, ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD);
		house_setup(rs, hi, HOUSE_GOOD, 0);
		int htbad = house_idx(rs, HOUSE_BAD);
		house_setup(rs, htbad, HOUSE_BAD, 0);
		int btemple = mk_building(rs, STRUCT_TEMPLE, CC(20, 20));
		int beye = mk_building(rs, STRUCT_EYE, CC(22, 22));
		int backup = mk_techno(rs, RTTI_UNIT, 31, CC(21, 21));
		if (rs) {
			cnc_anim_td_techno_set_house(obj(true, btemple), obj(true, hi));
			cnc_anim_td_techno_set_house(obj(true, beye), obj(true, hi));
			cnc_anim_td_techno_set_house(obj(true, backup), obj(true, hi));
			cnc_anim_td_logic_submit(obj(true, backup));
			cnc_anim_td_logic_submit(obj(true, btemple));
			cnc_anim_td_logic_submit(obj(true, beye));
		} else {
			((BuildingClass *)obj(false, btemple))->House = (HouseClass *)obj(false, hi);
			((BuildingClass *)obj(false, beye))->House = (HouseClass *)obj(false, hi);
			((TechnoClass *)obj(false, backup))->House = (HouseClass *)obj(false, hi);
			Logic.Submit((ObjectClass *)obj(false, backup));
			Logic.Submit((ObjectClass *)obj(false, btemple));
			Logic.Submit((ObjectClass *)obj(false, beye));
		}
		tt_reset(rs, ANIM_ATOM_BLAST);
		tt_set(rs, ANIM_ATOM_BLAST, 0, ANIM_ATOM_BLAST);
		tt_set(rs, ANIM_ATOM_BLAST, 8, 2); tt_set(rs, ANIM_ATOM_BLAST, 7, 2); tt_set(rs, ANIM_ATOM_BLAST, 9, 1);
		int a = mk_anim(rs, ANIM_ATOM_BLAST, CC(20, 20), 1, 1, 0);
		void *p = obj(rs, a);
		if (rs) { ra = a; cnc_anim_td_set_owner_house(p, HOUSE_GOOD); cnc_anim_td_reset_counters(); cnc_anim_td_middle(p); }
		else { ca = a; ((AnimClass *)p)->OwnerHouse = HOUSE_GOOD; ExplosionCalls = 0; FadeCalls = 0; FadeLastPalette = NULL; FadeLastTicks = 0; ShakeScreenCalls = 0; ShakeScreenLast = 0; SmudgeClass::Reset(); Anims.AllocateCalls = Anims.FreeCalls = Anims.FreeAllCalls = 0; RandomPickCalls = 0; DrawShapeCalls = 0; SoundEffectCalls = 0; BuildFrameCountCalls = BuildFrameHeightCalls = FileTimeCalls = 0; Options.Normalize_Delay_Calls = 0; ((AnimClass *)p)->Middle();  }
		(void)beye;
	}
	compare_both(ca, ra, "atom middle");
	compare_rec("atom rec");
	CHECK(cnc_anim_td_explosion_calls() == 81, "atom explosions 9x9");
	CHECK(cnc_anim_td_explosion_strength() == 333, "atom damage 1000/3");
	CHECK(cnc_anim_td_smudge_live_count() == 81, "smudge per atom cell");
	// ion + scorcher + crater + flame + napalm + firemed spawns
	reset_all();
	ca = ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD);
		house_setup(rs, hi, HOUSE_GOOD, 0);
		int beye = mk_building(rs, STRUCT_EYE, CC(22, 22));
		if (rs) { cnc_anim_td_techno_set_house(obj(true, beye), obj(true, hi)); cnc_anim_td_logic_submit(obj(true, beye)); cnc_anim_td_map_set_closest(CC(25, 25)); }
		else { ((BuildingClass *)obj(false, beye))->House = (HouseClass *)obj(false, hi); Logic.Submit((ObjectClass *)obj(false, beye)); Map.ClosestResult = CC(25, 25); }
		tt_reset(rs, ANIM_ION_CANNON);
		tt_set(rs, ANIM_ION_CANNON, 0, ANIM_ION_CANNON); tt_set(rs, ANIM_ION_CANNON, 8, 2); tt_set(rs, ANIM_ION_CANNON, 7, 2); tt_set(rs, ANIM_ION_CANNON, 9, 1);
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL); tt_set(rs, ANIM_FIRE_SMALL, 8, 2); tt_set(rs, ANIM_FIRE_SMALL, 7, 2); tt_set(rs, ANIM_FIRE_SMALL, 9, 1); tt_set(rs, ANIM_FIRE_SMALL, 20, 1);
		tt_reset(rs, ANIM_FIRE_MED);
		tt_set(rs, ANIM_FIRE_MED, 0, ANIM_FIRE_MED); tt_set(rs, ANIM_FIRE_MED, 8, 2); tt_set(rs, ANIM_FIRE_MED, 7, 2); tt_set(rs, ANIM_FIRE_MED, 9, 1);
		tt_reset(rs, ANIM_NAPALM1);
		tt_set(rs, ANIM_NAPALM1, 0, ANIM_NAPALM1); tt_set(rs, ANIM_NAPALM1, 8, 2); tt_set(rs, ANIM_NAPALM1, 7, 2); tt_set(rs, ANIM_NAPALM1, 9, 1);
		tt_reset(rs, ANIM_FLAME_N);
		tt_set(rs, ANIM_FLAME_N, 0, ANIM_FLAME_N); tt_set(rs, ANIM_FLAME_N, 8, 2); tt_set(rs, ANIM_FLAME_N, 7, 2); tt_set(rs, ANIM_FLAME_N, 9, 1); tt_set(rs, ANIM_FLAME_N, 19, 1);
		int o = mk_object(rs, RTTI_UNIT, 9, CC(20, 20));
		int aion = mk_anim(rs, ANIM_ION_CANNON, CC(20, 20), 1, 1, 0);
		int ascorch = mk_anim(rs, ANIM_FIRE_SMALL, CC(21, 21), 1, 1, 0);
		int anap = mk_anim(rs, ANIM_NAPALM1, CC(22, 22), 1, 1, 0);
		int afire = mk_anim(rs, ANIM_FIRE_MED, CC(23, 23), 1, 1, 0);
		int aflame = mk_anim(rs, ANIM_FLAME_N, CC(24, 24), 1, 1, 0);
		if (rs) {
			ra = aion;
			cnc_anim_td_set_owner_house(obj(true, aion), HOUSE_GOOD);
			cnc_anim_td_attach_to(obj(true, afire), obj(true, o));
			cnc_anim_td_reset_counters();
			cnc_anim_td_middle(obj(true, aion));
			cnc_anim_td_middle(obj(true, ascorch));
			cnc_anim_td_middle(obj(true, anap));
			cnc_anim_td_middle(obj(true, afire));
			cnc_anim_td_middle(obj(true, aflame));
		} else {
			ca = aion;
			((AnimClass *)obj(false, aion))->OwnerHouse = HOUSE_GOOD;
			((AnimClass *)obj(false, afire))->Attach_To((ObjectClass *)obj(false, o));
			ExplosionCalls = 0; SmudgeClass::Reset(); Anims.AllocateCalls = Anims.FreeCalls = Anims.FreeAllCalls = 0; RandomPickCalls = 0; DrawShapeCalls = 0; SoundEffectCalls = 0; BuildFrameCountCalls = BuildFrameHeightCalls = FileTimeCalls = 0; Options.Normalize_Delay_Calls = 0;
			((AnimClass *)obj(false, aion))->Middle();
			((AnimClass *)obj(false, ascorch))->Middle();
			((AnimClass *)obj(false, anap))->Middle();
			((AnimClass *)obj(false, afire))->Middle();
			((AnimClass *)obj(false, aflame))->Middle();
		}
		(void)ascorch; (void)anap; (void)afire; (void)aflame; (void)o;
	}
	compare_both(ca, ra, "middle ion");
	compare_rec("middle rec");
}

static void scenario_attach_sort_lists(void) {
	reset_all();
	int ca = -1, ra = -1, co = -1, ro = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL); tt_set(rs, ANIM_FIRE_SMALL, 8, 2); tt_set(rs, ANIM_FIRE_SMALL, 7, 2); tt_set(rs, ANIM_FIRE_SMALL, 9, 1);
		tt_reset(rs, ANIM_MOVE_FLASH);
		tt_set(rs, ANIM_MOVE_FLASH, 0, ANIM_MOVE_FLASH); tt_set(rs, ANIM_MOVE_FLASH, 8, 2); tt_set(rs, ANIM_MOVE_FLASH, 7, 2); tt_set(rs, ANIM_MOVE_FLASH, 9, 1);
		tt_reset(rs, ANIM_CHEM_N);
		tt_set(rs, ANIM_CHEM_N, 0, ANIM_CHEM_N); tt_set(rs, ANIM_CHEM_N, 8, 2); tt_set(rs, ANIM_CHEM_N, 7, 2); tt_set(rs, ANIM_CHEM_N, 9, 1);
		int o = mk_object(rs, RTTI_UNIT, 7, CC(20, 20));
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 1, 1, 0);
		int am = mk_anim(rs, ANIM_MOVE_FLASH, CC(10, 10), 1, 1, 0);
		int ac = mk_anim(rs, ANIM_CHEM_N, CC(10, 10), 1, 1, 0);
		void *p = obj(rs, a); void *op = obj(rs, o);
		unsigned int obj_tgt = (2u << 12) | 7u;
		if (rs) {
			ra = a; ro = o;
			cnc_anim_td_attach_to(p, op);
			cnc_anim_td_sort_above(obj(true, am), obj_tgt);
			CHECK(cnc_anim_td_sort_y(p) == XYU(20 * 256 + 128, 20 * 256 + 128 + 1), "sorty attached pin");
			CHECK(cnc_anim_td_center_coord(p) == XYU(10 * 256 + 128, 10 * 256 + 128), "center attached pin");
			CHECK(cnc_anim_td_in_which_layer(p) == LAYER_GROUND, "layer ground attached");
			CHECK(cnc_anim_td_sort_y(obj(true, am)) == XYU(20 * 256 + 128, 20 * 256 + 128 + 1), "sorty moveflash pin");
			const short *lst = cnc_anim_td_overlap_list(obj(true, ac));
			static const short expect_n[] = {0, -64, -65, -63, -128, -127, -129, 32767};
			for (int i = 0; i < 8; i++) CHECK(lst[i] == expect_n[i], "overlap N pin");
			const short *occ = cnc_anim_td_occupy_list(p);
			CHECK(occ[0] == 32767, "occupy eol");
			cnc_anim_td_shorten(op);
			CHECK(cnc_anim_td_loops(p) == 0, "shorten loops");
			CHECK(cnc_anim_td_loops(obj(true, am)) == 1, "shorten leaves others");
		} else {
			ca = a; co = o;
			AnimClass *t = (AnimClass *)p;
			t->Attach_To((ObjectClass *)op);
			((AnimClass *)obj(false, am))->Sort_Above((TARGET)obj_tgt);
			CHECK(t->Sort_Y() == XYU(20 * 256 + 128, 20 * 256 + 128 + 1), "cpp sorty attached");
			CHECK(t->Center_Coord() == XYU(10 * 256 + 128, 10 * 256 + 128), "cpp center attached");
			CHECK(t->In_Which_Layer() == LAYER_GROUND, "cpp layer ground");
			CHECK(((AnimClass *)obj(false, am))->Sort_Y() == XYU(20 * 256 + 128, 20 * 256 + 128 + 1), "cpp sorty moveflash");
			const short *lst = ((AnimClass *)obj(false, ac))->Overlap_List();
			static const short expect_n[] = {0, -64, -65, -63, -128, -127, -129, 32767};
			for (int i = 0; i < 8; i++) CHECK(lst[i] == expect_n[i], "cpp overlap N");
			CHECK(t->Occupy_List()[0] == 32767, "cpp occupy eol");
			Shorten_Attached_Anims((ObjectClass *)op);
			CHECK(t->Loops == 0, "cpp shorten");
		}
		(void)co;
	}
	compare_both(ca, ra, "attach sort");
	compare_rec("attach rec");
	// owner/visible propagation + as_target
	reset_all();
	ca = ra = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		tt_reset(rs, ANIM_FIRE_SMALL);
		tt_set(rs, ANIM_FIRE_SMALL, 0, ANIM_FIRE_SMALL); tt_set(rs, ANIM_FIRE_SMALL, 8, 2); tt_set(rs, ANIM_FIRE_SMALL, 7, 2); tt_set(rs, ANIM_FIRE_SMALL, 9, 1); tt_set(rs, ANIM_FIRE_SMALL, 14, ANIM_SMOKE_M);
		tt_reset(rs, ANIM_SMOKE_M);
		tt_set(rs, ANIM_SMOKE_M, 0, ANIM_SMOKE_M); tt_set(rs, ANIM_SMOKE_M, 8, 2); tt_set(rs, ANIM_SMOKE_M, 7, 2); tt_set(rs, ANIM_SMOKE_M, 9, 1);
		int a = mk_anim(rs, ANIM_FIRE_SMALL, CC(10, 10), 1, 1, 0);
		void *p = obj(rs, a);
		void *virt = rs ? cnc_anim_td_virtual_anim(p) : (void *)((AnimClass *)p)->VirtualAnim;
		if (rs) {
			ra = a;
			cnc_anim_td_set_owner(p, HOUSE_BAD);
			cnc_anim_td_set_visible_flags(p, 0x1234);
			CHECK(cnc_anim_td_owner_house(virt) == HOUSE_BAD, "owner propagates");
			CHECK(cnc_anim_td_visible_flags(virt) == 0x1234, "visible propagates");
			CHECK(cnc_anim_td_get_visible_flags(p) == 0, "visible flags delay gate");
			cnc_anim_td_set_delay(p, 0);
			CHECK(cnc_anim_td_get_visible_flags(p) == 0x1234, "visible flags after delay0");
			CHECK(cnc_anim_td_as_target(p) == ((9u << 12) | 1u), "as_target kind anim id1");
		} else {
			ca = a;
			((AnimClass *)p)->Set_Owner(HOUSE_BAD);
			((AnimClass *)p)->Set_Visible_Flags(0x1234);
			CHECK(((AnimClass *)virt)->OwnerHouse == HOUSE_BAD, "cpp owner propagates");
			CHECK(((AnimClass *)virt)->VisibleFlags == 0x1234, "cpp visible propagates");
			CHECK(((AnimClass *)p)->Get_Visible_Flags() == 0, "cpp visible delay gate");
			((AnimClass *)p)->Delay = 0;
			CHECK(((AnimClass *)p)->Get_Visible_Flags() == 0x1234, "cpp visible after");
			CHECK(((AnimClass *)p)->As_Target() == (TARGET)((9u << 12) | 1u), "cpp as_target");
		}
	}
	compare_both(ca, ra, "owner visible");
	compare_rec("owner rec");
}

int main(void) {
	scenario_ctor();
	scenario_draw();
	scenario_ai();
	scenario_damage_attach();
	scenario_loop_chain();
	scenario_middle();
	scenario_attach_sort_lists();
	std::printf("checks=%d failures=%d\n", checks, failures);
	return failures ? 1 : 0;
}
