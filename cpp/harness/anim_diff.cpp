// Differential test: `AnimClass` from REDALERT/ANIM.CPP vs the
// cpp2rust translation.
//
// The animation object: pool allocation, StageClass/CDTimer frame
// timing, AI advance/loop/chain/self-delete, attach/detach, atom
// damage, smudge spawning, Draw_It legacy+virtual drawing, Mark/Render
// gates. Both halves run their own copy of the shipped unit against
// the same closure stub (`cpp/extracted/anim/animstub.h`): shipped
// StageClass/CDTimer/coord/target/object bodies over recorder
// fixtures, the Map/Display/Radar recorders, the AnimTypeClass slot
// fixture, the SmudgeClass pool recorder and the Anims pool.
//
// DEAD-OBJECT PIN (same as bullet_diff): shipped AI does `delete this`
// and never touches the anim again; reading the freed pool slot is UB
// (at -O2 clang may elide the destructor's Class/xObject/ID stores).
// The harness normalizes own-object fields to the -777 sentinel once
// the pool slot is freed on either side and compares liveness plus the
// pool/external recorders instead.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/anim cpp/harness/anim_diff.cpp \
//     cpp/extracted/anim/anim.cpp \
//     cpp/extracted/anim/animstub.cpp \
//     rust/target/release/libcnc_anim.a -lpthread -ldl -lm \
//     -o /tmp/cnc_anim_diff
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdint.h>

#define private public
#define protected public
#include "anim.h"
#undef private
#undef protected

extern int Frame;
extern bool GameActive;
extern int ScenarioInit;
extern int ShortenCalls;
extern int SoundEffectCalls;
extern VocType SoundLastSound;
extern COORDINATE SoundLastCoord;
extern int PercentChanceCalls;
extern int PercentChanceLast;
extern bool PercentChanceFixture;
extern int ShakeScreenCalls;
extern int ShakeScreenLast;
extern int WideAreaCalls;
extern COORDINATE WideAreaLastCoord;
extern int WideAreaLastRadius;
extern int WideAreaLastDamage;
extern TechnoClass * WideAreaLastSource;
extern WarheadType WideAreaLastWarhead;
extern int BuildFrameCountCalls;
extern int BuildFrameCountFixture;
extern int BuildFrameHeightCalls;
extern int BuildFrameHeightFixture;
extern int FileTimeCalls;
extern unsigned long FileTimeLowFixture;
extern unsigned long FileTimeHighFixture;
extern HouseClass * HousePointerFixture;
AnimType Anim_From_Name(char const * name);

// C ABI of the Rust translation.
extern "C" {
void *cnc_anim_make(int animnum, unsigned coord, int timedelay, int loop_);
void cnc_anim_free(void *f);
void cnc_anim_init(void);
void cnc_anim_ai(void *f);
int cnc_anim_mark(void *f, int mark);
void *cnc_anim_occupy_list(const void *f, int a0);
void cnc_anim_draw_it(const void *f, int x, int y, int window);
int cnc_anim_render(const void *f, int forced);
void cnc_anim_detach(void *f, int target, int all);
void cnc_anim_attach_to(void *f, void *obj);
void cnc_anim_sort_above(void *f, int target);
void cnc_anim_set_owner(void *f, int owner);
void cnc_anim_set_visible_flags(void *f, unsigned flags);
unsigned cnc_anim_get_visible_flags(const void *f);
void cnc_anim_make_invisible(void *f);
void cnc_anim_make_visible(void *f);
void cnc_anim_kill_at(void *f, unsigned long long kill_time);
unsigned cnc_anim_center_coord(const void *f);
unsigned cnc_anim_sort_y(const void *f);
int cnc_anim_in_which_layer(const void *f);
void *cnc_anim_overlap_list(const void *f);
void cnc_anim_start(void *f);
void cnc_anim_middle(void *f);
void cnc_anim_chain(void *f);
unsigned cnc_anim_coord(const void *f);
void cnc_anim_set_coord(void *f, unsigned v);
int cnc_anim_height(const void *f);
void cnc_anim_set_height(void *f, int v);
int cnc_anim_is_active(const void *f);
void cnc_anim_set_active(void *f, int v);
int cnc_anim_rtti(const void *f);
int cnc_anim_id(const void *f);
int cnc_anim_xobject(const void *f);
void cnc_anim_set_xobject(void *f, int v);
void cnc_anim_set_is_to_delete(void *f, int v);
int cnc_anim_sort_target(const void *f);
int cnc_anim_owner_house(const void *f);
void cnc_anim_set_owner_house(void *f, int v);
int cnc_anim_loops(const void *f);
void cnc_anim_set_loops(void *f, int v);
int cnc_anim_is_to_delete(const void *f);
int cnc_anim_is_brand_new(const void *f);
int cnc_anim_is_invisible(const void *f);
unsigned cnc_anim_visible_flags(const void *f);
void cnc_anim_set_visible_flags_raw(void *f, unsigned v);
int cnc_anim_delay(const void *f);
void cnc_anim_set_delay(void *f, int v);
unsigned cnc_anim_accum_raw(const void *f);
void cnc_anim_set_accum_raw(void *f, unsigned v);
int cnc_anim_attach_layer(const void *f);
int cnc_anim_virtual_anim_target(const void *f);
void cnc_anim_set_virtual_anim_target(void *f, int v);
unsigned long long cnc_anim_kill_time(const void *f);
int cnc_anim_stage(const void *f);
void cnc_anim_set_stage(void *f, int v);
int cnc_anim_rate(const void *f);
void cnc_anim_set_rate(void *f, int v);
unsigned long long cnc_anim_stage_timer(const void *f);
int cnc_anim_is_down(const void *f);
void cnc_anim_set_is_down(void *f, int v);
int cnc_anim_is_in_limbo(const void *f);
void cnc_anim_set_is_in_limbo(void *f, int v);
int cnc_anim_is_to_display(const void *f);
int cnc_anim_anim_type(const void *f);
int cnc_anim_class_is_valid(const void *f);
size_t cnc_anim_image_data(const void *f);
void cnc_anim_set_image_data(void *f, size_t image);
int cnc_anim_frame(void);
void cnc_anim_set_frame(int v);
int cnc_anim_game_active(void);
void cnc_anim_set_game_active(int v);
int cnc_anim_scenario_init(void);
int cnc_anim_pool_allocate_calls(void);
int cnc_anim_pool_free_calls(void);
int cnc_anim_pool_free_all_calls(void);
int cnc_anim_pool_id(const void *f);
int cnc_anim_random_pick_calls(void);
void *cnc_anim_house_make(int is_human, int is_gps, int is_visionary, int house_type);
void cnc_anim_house_free(void *h);
int cnc_anim_house_is_human(const void *h);
int cnc_anim_house_is_gps(const void *h);
void cnc_anim_house_set_gps(void *h, int v);
int cnc_anim_house_is_visionary(const void *h);
void cnc_anim_house_set_visionary(void *h, int v);
int cnc_anim_house_type(const void *h);
void cnc_anim_house_set_type(void *h, int house_type);
void cnc_anim_house_set_human(void *h, int v);
void cnc_anim_house_set_remap(void *h, size_t ptr);
void *cnc_anim_techno_type_make(size_t image, int sentient, int footprint);
void cnc_anim_techno_type_free(void *t);
void *cnc_anim_techno_make(int rtti, int id, void *house, void *ty, unsigned coord, int height, int strength);
void cnc_anim_techno_free(void *o);
void cnc_anim_techno_set_damage_result(void *o, int result);
int cnc_anim_techno_take_damage_calls(const void *o);
int cnc_anim_techno_last_damage(const void *o);
int cnc_anim_techno_strength(const void *o);
void cnc_anim_techno_set_coord(void *o, unsigned coord);
void cnc_anim_techno_set_height(void *o, int height);
void cnc_anim_techno_set_strength(void *o, int strength);
void *cnc_anim_infantry_type_make(int is_dog, int speed);
void cnc_anim_infantry_type_free(void *t);
void *cnc_anim_infantry_make(int id, void *house, void *ty, void *inf_type, unsigned coord, int height, int strength, int facing);
void cnc_anim_infantry_free(void *o);
void cnc_anim_infantry_set_unlimbo_result(void *o, int v);
void cnc_anim_infantry_set_mark_result(void *o, int v);
void cnc_anim_infantry_set_was_selected(void *o, int v);
long long cnc_anim_infantry_get(const void *o, int field);
void *cnc_anim_aircraft_make(int id, void *house, void *ty, unsigned coord, int height, int strength, int layer);
void cnc_anim_aircraft_free(void *o);
void *cnc_anim_vessel_make(int id, void *house, void *ty, unsigned coord, int height, int strength);
void cnc_anim_vessel_free(void *o);
void *cnc_anim_building_make(int id, void *house, int struct_id, int width, int height, unsigned coord, int strength);
void cnc_anim_building_free(void *o);
void *cnc_anim_type_slot(int id);
void cnc_anim_type_set_field(void *slot, int field, long long value);
long long cnc_anim_type_get_field(const void *slot, int field);
void cnc_anim_type_set_image(void *slot, size_t image);
void cnc_anim_type_set_ininame(void *slot, const char *name);
void cnc_anim_cell_set(int cell, int overlay, int land, int override_land, int visible, int bridge, int building, void *techno);
long long cnc_anim_cell_get(int cell, int field);
int cnc_anim_cell_techno_is(int cell, void *techno);
void cnc_anim_cell_clear(int cell);
void cnc_anim_cell_set_tiberium(int cell, int level);
void cnc_anim_set_nearby_result(int cell);
void cnc_anim_set_radar_active(int v);
void cnc_anim_set_coord_to_pixel(int result, int x, int y);
void cnc_anim_set_closest_result(unsigned coord);
long long cnc_anim_map_get(int field);
int cnc_anim_map_remove_obj_is(const void *expected);
int cnc_anim_map_submit_obj_is(const void *expected);
int cnc_anim_map_sight_house_is(void *expected);
void cnc_anim_set_rule(int atom_damage, int drop_zone_radius);
void cnc_anim_set_session_type(int t);
int cnc_anim_session_type(void);
void cnc_anim_set_player_ptr(void *h);
void cnc_anim_register(void *obj);
void cnc_anim_unregister(void *obj);
void cnc_anim_reset_registry(void);
void cnc_anim_logic_clear(void);
void cnc_anim_logic_add(void *obj);
int cnc_anim_logic_count(void);
int cnc_anim_logic_submit_calls(void);
int cnc_anim_logic_delete_calls(void);
long long cnc_anim_draw_get(int field);
long long cnc_anim_draw_fading_kind(void);
long long cnc_anim_draw_ghost_kind(void);
int cnc_anim_draw_obj_is(const void *expected);
long long cnc_anim_explosion_get(int field);
int cnc_anim_explosion_source_is(void *expected);
int cnc_anim_glyphx_calls(void);
int cnc_anim_shorten_calls(void);
int cnc_anim_anim_count(void);
int cnc_anim_pool_count(void);
void *cnc_anim_pool_ptr(int index);
void *cnc_anim_anim_ptr(int index);
long long cnc_anim_anim_get(int index, int field);
long long cnc_anim_obj_get(const void *f, int field);
unsigned cnc_anim_obj_coord(const void *f);
int cnc_anim_obj_height(const void *f);
int cnc_anim_obj_layer(const void *f);
int cnc_anim_obj_is_active(const void *f);
void cnc_anim_set_enter_cell_result(void *f, int v);
void cnc_anim_set_body_shape(int index, int v);
int cnc_anim_build_target(int kind, int value);
int cnc_anim_as_target_coord(unsigned coord);
int cnc_anim_as_target_cell(int cell);
unsigned cnc_anim_as_coord(int target);
void cnc_anim_map_set_last_layers(int layer);
void cnc_anim_map_reset_sight(void);
int cnc_anim_anim_from_name(const char *name);
void cnc_anim_shorten_attached(void *obj);
void cnc_anim_do_atom_damage(int ownerhouse, int cell);
long long cnc_anim_sound_get(int field);
void cnc_anim_percent_set(int v);
long long cnc_anim_percent_get(int field);
long long cnc_anim_shake_get(int field);
long long cnc_anim_widearea_get(int field);
int cnc_anim_widearea_source_is(void *expected);
void cnc_anim_filetime_set(unsigned lo, unsigned hi);
int cnc_anim_filetime_calls(void);
void cnc_anim_buildframe_set(int count, int height);
long long cnc_anim_buildframe_get(int field);
long long cnc_anim_smudge_get(int field);
void cnc_anim_smudge_reset(void);
int cnc_anim_smudge_live_count(void);
int cnc_anim_normalize_delay_calls(void);
void cnc_anim_set_game_speed(int v);
int cnc_anim_game_speed(void);
int cnc_anim_is_theater_shape(void);
void cnc_anim_set_house_pointer(void *h);
int cnc_anim_house_pointer_is(void *expected);
void cnc_anim_set_gold_remap(size_t ptr);
int cnc_anim_gold_remap_is(size_t expected);
void *cnc_anim_operator_new(size_t size);
}

namespace {

int failures = 0;
int checks = 0;
int case_index = 0;

void check_eq(long c, long r, char const *what) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, case_index, c, r);
		failures++;
	}
}

void compare_field(long c, long r, char const *where, char const *field) {
	char label[160];
	std::snprintf(label, sizeof(label), "%s [%s]", where, field);
	check_eq(c, r, label);
}

void set_frame_both(long f) {
	Frame = (int)f;
	cnc_anim_set_frame((int)f);
}

void set_game_active_both(int a) {
	GameActive = (a != 0);
	cnc_anim_set_game_active(a);
}

/* AnimTypeClass field indices (shared with the Rust ABI). */
enum {
	TF_TYPE=0, TF_SIZE=1, TF_BIGGEST=2, TF_DAMAGE=3, TF_DELAY=4, TF_START=5,
	TF_LOOPSTART=6, TF_LOOPEND=7, TF_STAGES=8, TF_LOOPS=9, TF_SOUND=10,
	TF_CHAINTO=11, TF_VIRTUALSTAGES=12, TF_VIRTUALSCALE=13, TF_VIRTUALANIM=14,
	TF_ISNORMALIZED=15, TF_ISGROUNDLAYER=16, TF_ISTRANSLUCENT=17, TF_ISWHITETRANS=18,
	TF_ISFLAMETHROWER=19, TF_ISScorcher=20, TF_ISCRATERFORMING=21, TF_ISSTICKY=22,
	TF_ISTHEATER=23, TF_ISFOOTPRINT=24, TF_ISSENTIENT=25, TF_FIXUP=26
};

struct TypeSpec {
	int type;
	int size;
	int biggest;
	unsigned damage_raw;
	int delay;
	int start;
	int loop_start;
	int loop_end;
	int stages;
	int loops;
	int sound;
	int chain_to;
	int virtual_stages;
	int virtual_scale;
	int virtual_anim;
	int is_normalized, is_ground_layer, is_translucent, is_white_trans;
	int is_flame_thrower, is_scorcher, is_crater_forming, is_sticky, is_theater;
	int is_footprint, is_sentient;
	unsigned fixup;
	size_t image;
	char const * ini_name;
	TypeSpec() : type(1), size(0), biggest(0), damage_raw(0), delay(0), start(0),
		loop_start(0), loop_end(0), stages(1), loops(1), sound(0), chain_to(-1),
		virtual_stages(-1), virtual_scale(0x100), virtual_anim(-1),
		is_normalized(0), is_ground_layer(0), is_translucent(0), is_white_trans(0),
		is_flame_thrower(0), is_scorcher(0), is_crater_forming(0), is_sticky(0),
		is_theater(0), is_footprint(0), is_sentient(0), fixup(0), image(0), ini_name("") {}
};

void apply_type_both(int slot_id, TypeSpec const &ts) {
	AnimTypeClass *cs = AnimStub_TypeSlot(slot_id);
	void *rs = cnc_anim_type_slot(slot_id);
	// TypeSpec::type is the AnimType the slot describes; slot_id is its index.
	cs->Type = (AnimType)ts.type;
	cnc_anim_type_set_field(rs, TF_TYPE, ts.type);
	cs->Size = ts.size; cnc_anim_type_set_field(rs, TF_SIZE, ts.size);
	cs->Biggest = ts.biggest; cnc_anim_type_set_field(rs, TF_BIGGEST, ts.biggest);
	cs->Damage = fixed(); cs->Damage.Raw = ts.damage_raw;
	cnc_anim_type_set_field(rs, TF_DAMAGE, (long long)ts.damage_raw);
	cs->Delay = ts.delay; cnc_anim_type_set_field(rs, TF_DELAY, ts.delay);
	cs->Start = ts.start; cnc_anim_type_set_field(rs, TF_START, ts.start);
	cs->LoopStart = ts.loop_start; cnc_anim_type_set_field(rs, TF_LOOPSTART, ts.loop_start);
	cs->LoopEnd = ts.loop_end; cnc_anim_type_set_field(rs, TF_LOOPEND, ts.loop_end);
	cs->Stages = ts.stages; cnc_anim_type_set_field(rs, TF_STAGES, ts.stages);
	cs->Loops = ts.loops; cnc_anim_type_set_field(rs, TF_LOOPS, ts.loops);
	cs->Sound = (VocType)ts.sound; cnc_anim_type_set_field(rs, TF_SOUND, ts.sound);
	cs->ChainTo = (AnimType)ts.chain_to; cnc_anim_type_set_field(rs, TF_CHAINTO, ts.chain_to);
	cs->VirtualStages = ts.virtual_stages; cnc_anim_type_set_field(rs, TF_VIRTUALSTAGES, ts.virtual_stages);
	cs->VirtualScale = ts.virtual_scale; cnc_anim_type_set_field(rs, TF_VIRTUALSCALE, ts.virtual_scale);
	cs->VirtualAnim = (AnimType)ts.virtual_anim; cnc_anim_type_set_field(rs, TF_VIRTUALANIM, ts.virtual_anim);
	cs->IsNormalized = ts.is_normalized; cnc_anim_type_set_field(rs, TF_ISNORMALIZED, ts.is_normalized);
	cs->IsGroundLayer = ts.is_ground_layer; cnc_anim_type_set_field(rs, TF_ISGROUNDLAYER, ts.is_ground_layer);
	cs->IsTranslucent = ts.is_translucent; cnc_anim_type_set_field(rs, TF_ISTRANSLUCENT, ts.is_translucent);
	cs->IsWhiteTrans = ts.is_white_trans; cnc_anim_type_set_field(rs, TF_ISWHITETRANS, ts.is_white_trans);
	cs->IsFlameThrower = ts.is_flame_thrower; cnc_anim_type_set_field(rs, TF_ISFLAMETHROWER, ts.is_flame_thrower);
	cs->IsScorcher = ts.is_scorcher; cnc_anim_type_set_field(rs, TF_ISScorcher, ts.is_scorcher);
	cs->IsCraterForming = ts.is_crater_forming; cnc_anim_type_set_field(rs, TF_ISCRATERFORMING, ts.is_crater_forming);
	cs->IsSticky = ts.is_sticky; cnc_anim_type_set_field(rs, TF_ISSTICKY, ts.is_sticky);
	cs->IsTheater = ts.is_theater; cnc_anim_type_set_field(rs, TF_ISTHEATER, ts.is_theater);
	cs->IsFootprint = ts.is_footprint; cnc_anim_type_set_field(rs, TF_ISFOOTPRINT, ts.is_footprint);
	cs->IsSentient = ts.is_sentient; cnc_anim_type_set_field(rs, TF_ISSENTIENT, ts.is_sentient);
	cs->FixupCoord = ts.fixup; cnc_anim_type_set_field(rs, TF_FIXUP, ts.fixup);
	cs->ImageData = (void const *)ts.image; cnc_anim_type_set_image(rs, ts.image);
	cs->IniName = ts.ini_name; cnc_anim_type_set_ininame(rs, ts.ini_name);
	cs->VirtualName = NULL;
}

struct Snapshot {
	long alive;
	long coord, height, active, rtti, id, pool_id;
	long xobject, sort_target, owner_house, loops;
	long is_to_delete, is_brand_new, is_invisible, visible_flags, delay;
	long accum_raw, attach_layer, virtual_target, kill_time;
	long stage, rate, stage_timer;
	long is_down, is_in_limbo, is_to_display;
	long anim_type, class_valid, image_is_zero;
	long obj_mark, obj_limbo, obj_unlimbo, obj_detachall, obj_unselect, obj_hidden;
	long obj_percell, obj_lastpercell, obj_fireout, obj_select, obj_takedmg, obj_redraw;
	long obj_is_to_display, obj_is_selected, obj_is_anim_attached;
	long frame, game_active, scenario_init, theater_shape, game_speed;
	long pool_alloc, pool_free, pool_freeall;
	long random_calls, glyphx_calls, shorten_calls, normalize_calls;
	long sound_calls, sound_last, sound_coord;
	long percent_calls, percent_last, percent_fixture;
	long shake_calls, shake_last;
	long widearea_calls, widearea_coord, widearea_radius, widearea_damage, widearea_warhead, widearea_source_is;
	long filetime_calls;
	long buildframe_count_calls, buildframe_height_calls;
	long smudge_alloc, smudge_free, smudge_ctor, smudge_last_type, smudge_last_coord, smudge_live;
	long draw_calls, draw_x, draw_y, draw_num, draw_window, draw_flags, draw_shape;
	long draw_fading_kind, draw_ghost_kind, draw_obj_is;
	long map_nearby_calls, map_last_nearby, map_refresh_calls, map_last_refresh;
	long map_remove_calls, map_submit_calls, map_radar_calls, map_flag_calls;
	long map_cell_calls, map_last_cell, map_sight_calls, map_closest_calls;
	long map_place, map_pick, map_ovup, map_ovdown, map_c2p_calls, map_radar_active;
	long map_remove_layer, map_submit_layer, map_flag_complete, map_remove_obj_is, map_submit_obj_is;
	long map_sight_cell, map_sight_range, map_sight_house_is, map_sight_incremental;
	long logic_count, logic_submit, logic_delete;
	long anim_count;
	long type_type, type_stages, type_loopend, type_loops, type_delay;
	long type_isground, type_biggest, type_virtualanim, type_chain;
	long att_mark_calls, att_fireout, att_anim_attached, att_takedmg, att_last_damage, att_strength;
	long att_coord, att_height, att_layer, att_active;
	long house_human, house_type;
};

int ptr_kind_c(void const * p) {
	if (p == NULL) return(0);
	if (p == (void const *)DisplayClass::UnitShadow) return(1);
	if (p == (void const *)DisplayClass::FadingShade) return(2);
	return(3);
}

struct Pair {
	AnimClass *c;
	void *r;
	int anim_type_id;
	HouseClass *ch;
	void *rh;
	TechnoTypeClass *cty;
	void *rty;
	TechnoClass *cpay;
	void *rpay;
	InfantryClass *cdog;
	void *rdog;
	InfantryTypeClass *cit;
	void *rit;
	AircraftClass *cair;
	void *rair;
	VesselClass *cves;
	void *rves;
	BuildingClass *cbld;
	void *rbld;
	int kind; // 0 none, 1 techno, 2 infantry, 3 aircraft, 4 vessel, 5 building

	Pair(int type_id)
		: c(NULL), r(NULL), anim_type_id(type_id), ch(NULL), rh(NULL), cty(NULL), rty(NULL),
		  cpay(NULL), rpay(NULL), cdog(NULL), rdog(NULL), cit(NULL), rit(NULL),
		  cair(NULL), rair(NULL), cves(NULL), rves(NULL), cbld(NULL), rbld(NULL), kind(0) {
		ch = new HouseClass();
		ch->Class = new HouseTypeClass(HOUSE_GOOD);
		ch->IsHuman = 0;
		ch->IsGPSActive = 0;
		ch->IsVisionary = 0;
		rh = cnc_anim_house_make(0, 0, 0, HOUSE_GOOD);
		cty = new TechnoTypeClass();
		cty->ImageData = (void const *)0x7100;
		rty = cnc_anim_techno_type_make(0x7100, 0, 0);
	}

	~Pair() {
		free_anim();
		if (cdog) { delete cdog; cdog = NULL; }
		if (rdog) { cnc_anim_infantry_free(rdog); rdog = NULL; }
		if (cit) { delete cit; cit = NULL; }
		if (rit) { cnc_anim_infantry_type_free(rit); rit = NULL; }
		if (cair) { delete cair; cair = NULL; }
		if (rair) { cnc_anim_aircraft_free(rair); rair = NULL; }
		if (cves) { delete cves; cves = NULL; }
		if (rves) { cnc_anim_vessel_free(rves); rves = NULL; }
		if (cbld) { delete cbld; cbld = NULL; }
		if (rbld) { cnc_anim_building_free(rbld); rbld = NULL; }
		if (cpay && kind == 1) { delete cpay; cpay = NULL; }
		if (rpay && kind == 1) { cnc_anim_techno_free(rpay); rpay = NULL; }
		delete cty;
		cnc_anim_techno_type_free(rty);
		delete ch->Class;
		delete ch;
		cnc_anim_house_free(rh);
	}

	void free_anim() {
		if (c != NULL) {
			if (c->IsActive) {
				delete c;
			}
			c = NULL;
		}
		if (r != NULL) {
			cnc_anim_free(r);
			r = NULL;
		}
	}

	void make_anim(int type_id, unsigned coord, int timedelay, int loop_) {
		anim_type_id = type_id;
		c = new AnimClass((AnimType)type_id, (COORDINATE)coord, (unsigned char)timedelay, (char)loop_);
		r = cnc_anim_make(type_id, coord, timedelay, loop_);
	}

	void make_attach_techno(int id, unsigned coord, int height, int strength, int rtti) {
		kind = 1;
		cpay = new TechnoClass((RTTIType)rtti, id);
		cpay->House = ch;
		cpay->Type = cty;
		cpay->Coord = coord;
		cpay->Height = height;
		cpay->Strength = (short)strength;
		cpay->Set_Active();
		rpay = cnc_anim_techno_make(rtti, id, rh, rty, coord, height, strength);
		Stub_RegisterObject((ObjectClass *)cpay);
		cnc_anim_register((ObjectClass *)rpay);
	}

	void make_attach_infantry(int id, unsigned coord, int height, int strength, int facing) {
		kind = 2;
		cit = new InfantryTypeClass();
		cit->IsDog = 0;
		cit->Speed = SPEED_FOOT;
		rit = cnc_anim_infantry_type_make(0, SPEED_FOOT);
		cdog = new InfantryClass();
		cdog->House = ch;
		cdog->Type = cty;
		cdog->Class = cit;
		cdog->ID = id;
		cdog->PrimaryFacing = FacingClass((DirType)facing);
		cdog->Coord = coord;
		cdog->Height = height;
		cdog->Strength = (short)strength;
		cdog->Set_Active();
		rdog = cnc_anim_infantry_make(id, rh, rty, rit, coord, height, strength, facing);
		cpay = (TechnoClass *)cdog;
		rpay = rdog;
		Stub_RegisterObject((ObjectClass *)cdog);
		cnc_anim_register((ObjectClass *)rdog);
	}

	void make_attach_aircraft(int id, unsigned coord, int height, int strength, int layer) {
		kind = 3;
		cair = new AircraftClass();
		cair->House = ch;
		cair->Type = cty;
		cair->Coord = coord;
		cair->Height = height;
		cair->Strength = (short)strength;
		cair->ID = id;
		cair->LayerResult = (LayerType)layer;
		cair->Set_Active();
		rair = cnc_anim_aircraft_make(id, rh, rty, coord, height, strength, layer);
		cpay = (TechnoClass *)cair;
		rpay = rair;
		Stub_RegisterObject((ObjectClass *)cair);
		cnc_anim_register((ObjectClass *)rair);
	}

	void make_attach_vessel(int id, unsigned coord, int height, int strength) {
		kind = 4;
		cves = new VesselClass();
		cves->House = ch;
		cves->Type = cty;
		cves->ID = id;
		cves->Coord = coord;
		cves->Height = height;
		cves->Strength = (short)strength;
		cves->Set_Active();
		rves = cnc_anim_vessel_make(id, rh, rty, coord, height, strength);
		cpay = (TechnoClass *)cves;
		rpay = rves;
		Stub_RegisterObject((ObjectClass *)cves);
		cnc_anim_register((ObjectClass *)rves);
	}

	void make_attach_building(int id, unsigned coord, int strength, int struct_id, int width, int heightv) {
		kind = 5;
		cbld = new BuildingClass();
		cbld->House = ch;
		cbld->Class = new BuildingTypeClass();
		cbld->Class->WidthVal = width;
		cbld->Class->HeightVal = heightv;
		cbld->Type = cbld->Class;
		cbld->ID = id;
		cbld->StructId = struct_id;
		cbld->Coord = coord;
		cbld->Strength = (short)strength;
		cbld->Set_Active();
		rbld = cnc_anim_building_make(id, rh, struct_id, width, heightv, coord, strength);
		cpay = (TechnoClass *)cbld;
		rpay = rbld;
		Stub_RegisterObject((ObjectClass *)cbld);
		cnc_anim_register((ObjectClass *)rbld);
	}

	TechnoClass * att_c() { return(cpay); }
	void * att_r() { return(rpay); }
	ObjectClass * att_obj_c() { return((ObjectClass *)cpay); }
	void * att_obj_r() { return(rpay); }

	bool anim_alive_c() {
		if (c == NULL) return(false);
		for (int i = 0; i < Anims.Count(); i++) {
			if (Anims.Ptr(i) == c) return(true);
		}
		return(false);
	}

	bool anim_alive_r() {
		if (r == NULL) return(false);
		for (int i = 0; i < cnc_anim_pool_count(); i++) {
			if (cnc_anim_pool_ptr(i) == r) return(true);
		}
		return(false);
	}

	Snapshot snap_c() {
		Snapshot s;
		s.alive = anim_alive_c() ? 1 : 0;
		if (c == NULL || !s.alive) {
			s.coord = s.height = s.active = s.rtti = s.id = s.pool_id = -777;
			s.xobject = s.sort_target = s.owner_house = s.loops = -777;
			s.is_to_delete = s.is_brand_new = s.is_invisible = s.visible_flags = s.delay = -777;
			s.accum_raw = s.attach_layer = s.virtual_target = s.kill_time = -777;
			s.stage = s.rate = s.stage_timer = -777;
			s.is_down = s.is_in_limbo = s.is_to_display = -777;
			s.anim_type = s.class_valid = s.image_is_zero = -777;
			s.obj_mark = s.obj_limbo = s.obj_unlimbo = s.obj_detachall = s.obj_unselect = s.obj_hidden = -777;
			s.obj_percell = s.obj_lastpercell = s.obj_fireout = s.obj_select = s.obj_takedmg = s.obj_redraw = -777;
			s.obj_is_to_display = s.obj_is_selected = s.obj_is_anim_attached = -777;
		} else {
			s.coord = (long)c->Coord;
			s.height = c->Height;
			s.active = c->IsActive ? 1 : 0;
			s.rtti = c->RTTI;
			s.id = c->ID;
			s.pool_id = Anims.ID(c);
			s.xobject = c->xObject;
			s.sort_target = c->SortTarget;
			s.owner_house = c->OwnerHouse;
			s.loops = c->Loops;
			s.is_to_delete = c->IsToDelete ? 1 : 0;
			s.is_brand_new = c->IsBrandNew ? 1 : 0;
			s.is_invisible = c->IsInvisible ? 1 : 0;
			s.visible_flags = (long)c->VisibleFlags;
			s.delay = c->Delay;
			s.accum_raw = (long)c->Accum.Raw;
			s.attach_layer = c->AttachLayer;
			s.virtual_target = c->VirtualAnimTarget;
			s.kill_time = (long)c->KillTime;
			s.stage = c->Fetch_Stage();
			s.rate = c->Fetch_Rate();
			s.stage_timer = (long)c->Fetch_Timer();
			s.is_down = c->IsDown ? 1 : 0;
			s.is_in_limbo = c->IsInLimbo ? 1 : 0;
			s.is_to_display = c->IsToDisplay ? 1 : 0;
			s.anim_type = (long)(AnimType)(*c);
			s.class_valid = 1;
			s.image_is_zero = (c->Get_Image_Data() == NULL) ? 1 : 0;
			s.obj_mark = c->MarkCalls;
			s.obj_limbo = c->LimboCalls;
			s.obj_unlimbo = c->UnlimboCalls;
			s.obj_detachall = c->DetachAllCalls;
			s.obj_unselect = c->UnselectAllCalls;
			s.obj_hidden = c->HiddenCalls;
			s.obj_percell = c->PerCellCalls;
			s.obj_lastpercell = c->LastPerCell;
			s.obj_fireout = c->FireOutCalls;
			s.obj_select = c->SelectCalls;
			s.obj_takedmg = c->TakeDamageCalls;
			s.obj_redraw = c->MarkForRedrawCalls;
			s.obj_is_to_display = c->IsToDisplay ? 1 : 0;
			s.obj_is_selected = c->IsSelected ? 1 : 0;
			s.obj_is_anim_attached = c->IsAnimAttached ? 1 : 0;
		}
		s.frame = Frame;
		s.game_active = GameActive ? 1 : 0;
		s.scenario_init = ScenarioInit;
		s.theater_shape = IsTheaterShape ? 1 : 0;
		s.game_speed = GameSpeed;
		s.pool_alloc = Anims.AllocateCalls;
		s.pool_free = Anims.FreeCalls;
		s.pool_freeall = Anims.FreeAllCalls;
		s.random_calls = RandomPickCalls;
		s.glyphx_calls = GlyphXPrintCalls;
		s.shorten_calls = ShortenCalls;
		s.normalize_calls = Options.Normalize_Delay_Calls;
		s.sound_calls = SoundEffectCalls;
		s.sound_last = SoundLastSound;
		s.sound_coord = (long)SoundLastCoord;
		s.percent_calls = PercentChanceCalls;
		s.percent_last = PercentChanceLast;
		s.percent_fixture = PercentChanceFixture ? 1 : 0;
		s.shake_calls = ShakeScreenCalls;
		s.shake_last = ShakeScreenLast;
		s.widearea_calls = WideAreaCalls;
		s.widearea_coord = (long)WideAreaLastCoord;
		s.widearea_radius = WideAreaLastRadius;
		s.widearea_damage = WideAreaLastDamage;
		s.widearea_warhead = WideAreaLastWarhead;
		s.widearea_source_is = (WideAreaLastSource == (TechnoClass *)cpay) ? 1 : 0;
		if (cpay && kind == 5) s.widearea_source_is = (WideAreaLastSource == cpay) ? 1 : 0;
		s.filetime_calls = FileTimeCalls;
		s.buildframe_count_calls = BuildFrameCountCalls;
		s.buildframe_height_calls = BuildFrameHeightCalls;
		s.smudge_alloc = SmudgeClass::AllocateCalls;
		s.smudge_free = SmudgeClass::FreeCalls;
		s.smudge_ctor = SmudgeClass::CtorCalls;
		s.smudge_last_type = SmudgeClass::LastType;
		s.smudge_last_coord = (long)SmudgeClass::LastCoord;
		s.smudge_live = SmudgeClass::LiveCount();
		s.draw_calls = DrawShapeCalls;
		s.draw_x = DrawShapeLastX;
		s.draw_y = DrawShapeLastY;
		s.draw_num = DrawShapeLastNum;
		s.draw_window = DrawShapeLastWindow;
		s.draw_flags = DrawShapeLastFlags;
		s.draw_shape = (long)(uintptr_t)DrawShapeLastShape;
		s.draw_fading_kind = ptr_kind_c(DrawShapeLastFading);
		s.draw_ghost_kind = ptr_kind_c(DrawShapeLastGhost);
		s.draw_obj_is = (DrawShapeLastObj == (ObjectClass *)c) ? 1 : 0;
		s.map_nearby_calls = Map.NearbyCalls;
		s.map_last_nearby = Map.LastNearbyCell;
		s.map_refresh_calls = Map.RefreshCalls;
		s.map_last_refresh = Map.LastRefreshCell;
		s.map_remove_calls = Map.RemoveCalls;
		s.map_submit_calls = Map.SubmitCalls;
		s.map_radar_calls = Map.RadarActivateCalls;
		s.map_flag_calls = Map.FlagToRedrawCalls;
		s.map_cell_calls = Map.MapCellCalls;
		s.map_last_cell = Map.LastMapCell;
		s.map_sight_calls = Map.SightCalls;
		s.map_closest_calls = Map.ClosestCalls;
		s.map_place = Map.PlaceDownCalls;
		s.map_pick = Map.PickUpCalls;
		s.map_ovup = Map.OverlapUpCalls;
		s.map_ovdown = Map.OverlapDownCalls;
		s.map_c2p_calls = Map.CoordToPixelCalls;
		s.map_radar_active = Map.RadarActive ? 1 : 0;
		s.map_remove_layer = Map.LastRemoveLayer;
		s.map_submit_layer = Map.LastSubmitLayer;
		s.map_flag_complete = Map.LastFlagComplete ? 1 : 0;
		s.map_remove_obj_is = (Map.LastRemoveObj == (ObjectClass *)c) ? 1 : 0;
		s.map_submit_obj_is = (Map.LastSubmitObj == (ObjectClass *)c) ? 1 : 0;
		s.map_sight_cell = Map.LastSightCell;
		s.map_sight_range = Map.LastSightRange;
		s.map_sight_house_is = (Map.LastSightHouse == PlayerPtr) ? 1 : 0;
		s.map_sight_incremental = Map.LastSightIncremental ? 1 : 0;
		s.logic_count = Logic.CountVal;
		s.logic_submit = Logic.SubmitCalls;
		s.logic_delete = Logic.DeleteCalls;
		s.anim_count = Anims.Count();
		AnimTypeClass *ts = AnimStub_TypeSlot(anim_type_id);
		s.type_type = ts->Type;
		s.type_stages = ts->Stages;
		s.type_loopend = ts->LoopEnd;
		s.type_loops = ts->Loops;
		s.type_delay = ts->Delay;
		s.type_isground = ts->IsGroundLayer ? 1 : 0;
		s.type_biggest = ts->Biggest;
		s.type_virtualanim = ts->VirtualAnim;
		s.type_chain = ts->ChainTo;
		if (cpay) {
			s.att_mark_calls = cpay->MarkCalls;
			s.att_fireout = cpay->FireOutCalls;
			s.att_anim_attached = cpay->IsAnimAttached ? 1 : 0;
			s.att_takedmg = cpay->TakeDamageCalls;
			s.att_last_damage = cpay->LastDamage;
			s.att_strength = cpay->Strength;
			s.att_coord = (long)cpay->Coord;
			s.att_height = cpay->Height;
			s.att_layer = cpay->In_Which_Layer();
			s.att_active = cpay->IsActive ? 1 : 0;
		} else {
			s.att_mark_calls = s.att_fireout = s.att_anim_attached = s.att_takedmg = -999;
			s.att_last_damage = s.att_strength = s.att_coord = s.att_height = s.att_layer = s.att_active = -999;
		}
		s.house_human = ch->IsHuman ? 1 : 0;
		s.house_type = ch->Class->House;
		return(s);
	}

	Snapshot snap_r() {
		Snapshot s;
		s.alive = anim_alive_r() ? 1 : 0;
		if (r == NULL || !s.alive) {
			s.coord = s.height = s.active = s.rtti = s.id = s.pool_id = -777;
			s.xobject = s.sort_target = s.owner_house = s.loops = -777;
			s.is_to_delete = s.is_brand_new = s.is_invisible = s.visible_flags = s.delay = -777;
			s.accum_raw = s.attach_layer = s.virtual_target = s.kill_time = -777;
			s.stage = s.rate = s.stage_timer = -777;
			s.is_down = s.is_in_limbo = s.is_to_display = -777;
			s.anim_type = s.class_valid = s.image_is_zero = -777;
			s.obj_mark = s.obj_limbo = s.obj_unlimbo = s.obj_detachall = s.obj_unselect = s.obj_hidden = -777;
			s.obj_percell = s.obj_lastpercell = s.obj_fireout = s.obj_select = s.obj_takedmg = s.obj_redraw = -777;
			s.obj_is_to_display = s.obj_is_selected = s.obj_is_anim_attached = -777;
		} else {
			s.coord = (long)cnc_anim_coord(r);
			s.height = cnc_anim_height(r);
			s.active = cnc_anim_is_active(r);
			s.rtti = cnc_anim_rtti(r);
			s.id = cnc_anim_id(r);
			s.pool_id = cnc_anim_pool_id(r);
			s.xobject = cnc_anim_xobject(r);
			s.sort_target = cnc_anim_sort_target(r);
			s.owner_house = cnc_anim_owner_house(r);
			s.loops = cnc_anim_loops(r);
			s.is_to_delete = cnc_anim_is_to_delete(r);
			s.is_brand_new = cnc_anim_is_brand_new(r);
			s.is_invisible = cnc_anim_is_invisible(r);
			s.visible_flags = (long)cnc_anim_visible_flags(r);
			s.delay = cnc_anim_delay(r);
			s.accum_raw = (long)cnc_anim_accum_raw(r);
			s.attach_layer = cnc_anim_attach_layer(r);
			s.virtual_target = cnc_anim_virtual_anim_target(r);
			s.kill_time = (long)cnc_anim_kill_time(r);
			s.stage = cnc_anim_stage(r);
			s.rate = cnc_anim_rate(r);
			s.stage_timer = (long)cnc_anim_stage_timer(r);
			s.is_down = cnc_anim_is_down(r);
			s.is_in_limbo = cnc_anim_is_in_limbo(r);
			s.is_to_display = cnc_anim_is_to_display(r);
			s.anim_type = cnc_anim_class_is_valid(r) ? (long)cnc_anim_anim_type(r) : -777;
			s.class_valid = cnc_anim_class_is_valid(r);
			s.image_is_zero = cnc_anim_class_is_valid(r) ? ((cnc_anim_image_data(r) == 0) ? 1 : 0) : -777;
			s.obj_mark = (long)cnc_anim_obj_get(r, 0);
			s.obj_limbo = (long)cnc_anim_obj_get(r, 1);
			s.obj_unlimbo = (long)cnc_anim_obj_get(r, 2);
			s.obj_detachall = (long)cnc_anim_obj_get(r, 3);
			s.obj_unselect = (long)cnc_anim_obj_get(r, 4);
			s.obj_hidden = (long)cnc_anim_obj_get(r, 5);
			s.obj_percell = (long)cnc_anim_obj_get(r, 6);
			s.obj_lastpercell = (long)cnc_anim_obj_get(r, 7);
			s.obj_fireout = (long)cnc_anim_obj_get(r, 8);
			s.obj_select = (long)cnc_anim_obj_get(r, 9);
			s.obj_takedmg = (long)cnc_anim_obj_get(r, 10);
			s.obj_redraw = (long)cnc_anim_obj_get(r, 11);
			s.obj_is_to_display = (long)cnc_anim_obj_get(r, 12);
			s.obj_is_selected = (long)cnc_anim_obj_get(r, 13);
			s.obj_is_anim_attached = (long)cnc_anim_obj_get(r, 14);
		}
		s.frame = cnc_anim_frame();
		s.game_active = cnc_anim_game_active();
		s.scenario_init = cnc_anim_scenario_init();
		s.theater_shape = cnc_anim_is_theater_shape();
		s.game_speed = cnc_anim_game_speed();
		s.pool_alloc = cnc_anim_pool_allocate_calls();
		s.pool_free = cnc_anim_pool_free_calls();
		s.pool_freeall = cnc_anim_pool_free_all_calls();
		s.random_calls = cnc_anim_random_pick_calls();
		s.glyphx_calls = cnc_anim_glyphx_calls();
		s.shorten_calls = cnc_anim_shorten_calls();
		s.normalize_calls = cnc_anim_normalize_delay_calls();
		s.sound_calls = (long)cnc_anim_sound_get(0);
		s.sound_last = (long)cnc_anim_sound_get(1);
		s.sound_coord = (long)cnc_anim_sound_get(2);
		s.percent_calls = (long)cnc_anim_percent_get(0);
		s.percent_last = (long)cnc_anim_percent_get(1);
		s.percent_fixture = (long)cnc_anim_percent_get(2);
		s.shake_calls = (long)cnc_anim_shake_get(0);
		s.shake_last = (long)cnc_anim_shake_get(1);
		s.widearea_calls = (long)cnc_anim_widearea_get(0);
		s.widearea_coord = (long)cnc_anim_widearea_get(1);
		s.widearea_radius = (long)cnc_anim_widearea_get(2);
		s.widearea_damage = (long)cnc_anim_widearea_get(3);
		s.widearea_warhead = (long)cnc_anim_widearea_get(4);
		s.widearea_source_is = cnc_anim_widearea_source_is(rpay);
		s.filetime_calls = cnc_anim_filetime_calls();
		s.buildframe_count_calls = (long)cnc_anim_buildframe_get(0);
		s.buildframe_height_calls = (long)cnc_anim_buildframe_get(1);
		s.smudge_alloc = (long)cnc_anim_smudge_get(0);
		s.smudge_free = (long)cnc_anim_smudge_get(1);
		s.smudge_ctor = (long)cnc_anim_smudge_get(2);
		s.smudge_last_type = (long)cnc_anim_smudge_get(3);
		s.smudge_last_coord = (long)cnc_anim_smudge_get(4);
		s.smudge_live = cnc_anim_smudge_live_count();
		s.draw_calls = (long)cnc_anim_draw_get(0);
		s.draw_x = (long)cnc_anim_draw_get(1);
		s.draw_y = (long)cnc_anim_draw_get(2);
		s.draw_num = (long)cnc_anim_draw_get(3);
		s.draw_window = (long)cnc_anim_draw_get(4);
		s.draw_flags = (long)cnc_anim_draw_get(5);
		s.draw_shape = (long)cnc_anim_draw_get(6);
		s.draw_fading_kind = (long)cnc_anim_draw_fading_kind();
		s.draw_ghost_kind = (long)cnc_anim_draw_ghost_kind();
		s.draw_obj_is = cnc_anim_draw_obj_is((ObjectClass *)r);
		for (int f = 0; f <= 23; f++) {
			long v = (long)cnc_anim_map_get(f);
			switch (f) {
				case 0: s.map_nearby_calls = v; break;
				case 1: s.map_last_nearby = v; break;
				case 2: s.map_refresh_calls = v; break;
				case 3: s.map_last_refresh = v; break;
				case 4: s.map_remove_calls = v; break;
				case 5: s.map_submit_calls = v; break;
				case 6: s.map_radar_calls = v; break;
				case 7: s.map_flag_calls = v; break;
				case 8: s.map_cell_calls = v; break;
				case 9: s.map_last_cell = v; break;
				case 10: s.map_sight_calls = v; break;
				case 11: s.map_closest_calls = v; break;
				case 12: s.map_place = v; break;
				case 13: s.map_pick = v; break;
				case 14: s.map_ovup = v; break;
				case 15: s.map_ovdown = v; break;
				case 16: s.map_c2p_calls = v; break;
				case 17: s.map_radar_active = v; break;
				case 18: s.map_remove_layer = v; break;
				case 19: s.map_submit_layer = v; break;
				case 20: s.map_flag_complete = v; break;
				case 21: s.map_sight_cell = v; break;
				case 22: s.map_sight_range = v; break;
				case 23: s.map_sight_incremental = v; break;
			}
		}
		s.map_sight_house_is = cnc_anim_map_sight_house_is(PlayerPtr ? rh : NULL);
		s.map_remove_obj_is = cnc_anim_map_remove_obj_is((ObjectClass *)r);
		s.map_submit_obj_is = cnc_anim_map_submit_obj_is((ObjectClass *)r);
		s.logic_count = cnc_anim_logic_count();
		s.logic_submit = cnc_anim_logic_submit_calls();
		s.logic_delete = cnc_anim_logic_delete_calls();
		s.anim_count = cnc_anim_anim_count();
		void *rt = cnc_anim_type_slot(anim_type_id);
		s.type_type = (long)cnc_anim_type_get_field(rt, TF_TYPE);
		s.type_stages = (long)cnc_anim_type_get_field(rt, TF_STAGES);
		s.type_loopend = (long)cnc_anim_type_get_field(rt, TF_LOOPEND);
		s.type_loops = (long)cnc_anim_type_get_field(rt, TF_LOOPS);
		s.type_delay = (long)cnc_anim_type_get_field(rt, TF_DELAY);
		s.type_isground = (long)cnc_anim_type_get_field(rt, TF_ISGROUNDLAYER);
		s.type_biggest = (long)cnc_anim_type_get_field(rt, TF_BIGGEST);
		s.type_virtualanim = (long)cnc_anim_type_get_field(rt, TF_VIRTUALANIM);
		s.type_chain = (long)cnc_anim_type_get_field(rt, TF_CHAINTO);
		if (rpay) {
			s.att_mark_calls = (long)cnc_anim_obj_get(rpay, 0);
			s.att_fireout = (long)cnc_anim_obj_get(rpay, 8);
			s.att_anim_attached = (long)cnc_anim_obj_get(rpay, 14);
			s.att_takedmg = cnc_anim_techno_take_damage_calls(rpay);
			s.att_last_damage = cnc_anim_techno_last_damage(rpay);
			s.att_strength = cnc_anim_techno_strength(rpay);
			s.att_coord = (long)cnc_anim_obj_coord(rpay);
			s.att_height = cnc_anim_obj_height(rpay);
			s.att_layer = cnc_anim_obj_layer(rpay);
			s.att_active = cnc_anim_obj_is_active(rpay);
		} else {
			s.att_mark_calls = s.att_fireout = s.att_anim_attached = s.att_takedmg = -999;
			s.att_last_damage = s.att_strength = s.att_coord = s.att_height = s.att_layer = s.att_active = -999;
		}
		s.house_human = cnc_anim_house_is_human(rh);
		s.house_type = cnc_anim_house_type(rh);
		return(s);
	}

	void snap(char const *where) {
		Snapshot cs = snap_c();
		Snapshot rs = snap_r();
		compare_field(cs.alive, rs.alive, where, "alive");
		compare_field(cs.coord, rs.coord, where, "coord");
		compare_field(cs.height, rs.height, where, "height");
		compare_field(cs.active, rs.active, where, "active");
		compare_field(cs.rtti, rs.rtti, where, "rtti");
		compare_field(cs.id, rs.id, where, "id");
		compare_field(cs.pool_id, rs.pool_id, where, "pool_id");
		compare_field(cs.xobject, rs.xobject, where, "xobject");
		compare_field(cs.sort_target, rs.sort_target, where, "sort_target");
		compare_field(cs.owner_house, rs.owner_house, where, "owner_house");
		compare_field(cs.loops, rs.loops, where, "loops");
		compare_field(cs.is_to_delete, rs.is_to_delete, where, "is_to_delete");
		compare_field(cs.is_brand_new, rs.is_brand_new, where, "is_brand_new");
		compare_field(cs.is_invisible, rs.is_invisible, where, "is_invisible");
		compare_field(cs.visible_flags, rs.visible_flags, where, "visible_flags");
		compare_field(cs.delay, rs.delay, where, "delay");
		compare_field(cs.accum_raw, rs.accum_raw, where, "accum_raw");
		compare_field(cs.attach_layer, rs.attach_layer, where, "attach_layer");
		compare_field(cs.virtual_target, rs.virtual_target, where, "virtual_target");
		compare_field(cs.kill_time, rs.kill_time, where, "kill_time");
		compare_field(cs.stage, rs.stage, where, "stage");
		compare_field(cs.rate, rs.rate, where, "rate");
		compare_field(cs.stage_timer, rs.stage_timer, where, "stage_timer");
		compare_field(cs.is_down, rs.is_down, where, "is_down");
		compare_field(cs.is_in_limbo, rs.is_in_limbo, where, "is_in_limbo");
		compare_field(cs.is_to_display, rs.is_to_display, where, "is_to_display");
		compare_field(cs.anim_type, rs.anim_type, where, "anim_type");
		compare_field(cs.class_valid, rs.class_valid, where, "class_valid");
		compare_field(cs.image_is_zero, rs.image_is_zero, where, "image_is_zero");
		compare_field(cs.obj_mark, rs.obj_mark, where, "obj_mark");
		compare_field(cs.obj_limbo, rs.obj_limbo, where, "obj_limbo");
		compare_field(cs.obj_unlimbo, rs.obj_unlimbo, where, "obj_unlimbo");
		compare_field(cs.obj_detachall, rs.obj_detachall, where, "obj_detachall");
		compare_field(cs.obj_unselect, rs.obj_unselect, where, "obj_unselect");
		compare_field(cs.obj_hidden, rs.obj_hidden, where, "obj_hidden");
		compare_field(cs.obj_percell, rs.obj_percell, where, "obj_percell");
		compare_field(cs.obj_lastpercell, rs.obj_lastpercell, where, "obj_lastpercell");
		compare_field(cs.obj_fireout, rs.obj_fireout, where, "obj_fireout");
		compare_field(cs.obj_select, rs.obj_select, where, "obj_select");
		compare_field(cs.obj_takedmg, rs.obj_takedmg, where, "obj_takedmg");
		compare_field(cs.obj_redraw, rs.obj_redraw, where, "obj_redraw");
		compare_field(cs.obj_is_to_display, rs.obj_is_to_display, where, "obj_is_to_display");
		compare_field(cs.obj_is_selected, rs.obj_is_selected, where, "obj_is_selected");
		compare_field(cs.obj_is_anim_attached, rs.obj_is_anim_attached, where, "obj_is_anim_attached");
		compare_field(cs.frame, rs.frame, where, "frame");
		compare_field(cs.game_active, rs.game_active, where, "game_active");
		compare_field(cs.scenario_init, rs.scenario_init, where, "scenario_init");
		compare_field(cs.theater_shape, rs.theater_shape, where, "theater_shape");
		compare_field(cs.game_speed, rs.game_speed, where, "game_speed");
		compare_field(cs.pool_alloc, rs.pool_alloc, where, "pool_alloc");
		compare_field(cs.pool_free, rs.pool_free, where, "pool_free");
		compare_field(cs.pool_freeall, rs.pool_freeall, where, "pool_freeall");
		compare_field(cs.random_calls, rs.random_calls, where, "random_calls");
		compare_field(cs.glyphx_calls, rs.glyphx_calls, where, "glyphx_calls");
		compare_field(cs.shorten_calls, rs.shorten_calls, where, "shorten_calls");
		compare_field(cs.normalize_calls, rs.normalize_calls, where, "normalize_calls");
		compare_field(cs.sound_calls, rs.sound_calls, where, "sound_calls");
		compare_field(cs.sound_last, rs.sound_last, where, "sound_last");
		compare_field(cs.sound_coord, rs.sound_coord, where, "sound_coord");
		compare_field(cs.percent_calls, rs.percent_calls, where, "percent_calls");
		compare_field(cs.percent_last, rs.percent_last, where, "percent_last");
		compare_field(cs.percent_fixture, rs.percent_fixture, where, "percent_fixture");
		compare_field(cs.shake_calls, rs.shake_calls, where, "shake_calls");
		compare_field(cs.shake_last, rs.shake_last, where, "shake_last");
		compare_field(cs.widearea_calls, rs.widearea_calls, where, "widearea_calls");
		compare_field(cs.widearea_coord, rs.widearea_coord, where, "widearea_coord");
		compare_field(cs.widearea_radius, rs.widearea_radius, where, "widearea_radius");
		compare_field(cs.widearea_damage, rs.widearea_damage, where, "widearea_damage");
		compare_field(cs.widearea_warhead, rs.widearea_warhead, where, "widearea_warhead");
		compare_field(cs.widearea_source_is, rs.widearea_source_is, where, "widearea_source_is");
		compare_field(cs.filetime_calls, rs.filetime_calls, where, "filetime_calls");
		compare_field(cs.buildframe_count_calls, rs.buildframe_count_calls, where, "buildframe_count_calls");
		compare_field(cs.buildframe_height_calls, rs.buildframe_height_calls, where, "buildframe_height_calls");
		compare_field(cs.smudge_alloc, rs.smudge_alloc, where, "smudge_alloc");
		compare_field(cs.smudge_free, rs.smudge_free, where, "smudge_free");
		compare_field(cs.smudge_ctor, rs.smudge_ctor, where, "smudge_ctor");
		compare_field(cs.smudge_last_type, rs.smudge_last_type, where, "smudge_last_type");
		compare_field(cs.smudge_last_coord, rs.smudge_last_coord, where, "smudge_last_coord");
		compare_field(cs.smudge_live, rs.smudge_live, where, "smudge_live");
		compare_field(cs.draw_calls, rs.draw_calls, where, "draw_calls");
		compare_field(cs.draw_x, rs.draw_x, where, "draw_x");
		compare_field(cs.draw_y, rs.draw_y, where, "draw_y");
		compare_field(cs.draw_num, rs.draw_num, where, "draw_num");
		compare_field(cs.draw_window, rs.draw_window, where, "draw_window");
		compare_field(cs.draw_flags, rs.draw_flags, where, "draw_flags");
		compare_field(cs.draw_shape, rs.draw_shape, where, "draw_shape");
		compare_field(cs.draw_fading_kind, rs.draw_fading_kind, where, "draw_fading_kind");
		compare_field(cs.draw_ghost_kind, rs.draw_ghost_kind, where, "draw_ghost_kind");
		compare_field(cs.draw_obj_is, rs.draw_obj_is, where, "draw_obj_is");
		compare_field(cs.map_nearby_calls, rs.map_nearby_calls, where, "map_nearby_calls");
		compare_field(cs.map_last_nearby, rs.map_last_nearby, where, "map_last_nearby");
		compare_field(cs.map_refresh_calls, rs.map_refresh_calls, where, "map_refresh_calls");
		compare_field(cs.map_last_refresh, rs.map_last_refresh, where, "map_last_refresh");
		compare_field(cs.map_remove_calls, rs.map_remove_calls, where, "map_remove_calls");
		compare_field(cs.map_submit_calls, rs.map_submit_calls, where, "map_submit_calls");
		compare_field(cs.map_radar_calls, rs.map_radar_calls, where, "map_radar_calls");
		compare_field(cs.map_flag_calls, rs.map_flag_calls, where, "map_flag_calls");
		compare_field(cs.map_cell_calls, rs.map_cell_calls, where, "map_cell_calls");
		compare_field(cs.map_last_cell, rs.map_last_cell, where, "map_last_cell");
		compare_field(cs.map_sight_calls, rs.map_sight_calls, where, "map_sight_calls");
		compare_field(cs.map_closest_calls, rs.map_closest_calls, where, "map_closest_calls");
		compare_field(cs.map_place, rs.map_place, where, "map_place");
		compare_field(cs.map_pick, rs.map_pick, where, "map_pick");
		compare_field(cs.map_ovup, rs.map_ovup, where, "map_ovup");
		compare_field(cs.map_ovdown, rs.map_ovdown, where, "map_ovdown");
		compare_field(cs.map_c2p_calls, rs.map_c2p_calls, where, "map_c2p_calls");
		compare_field(cs.map_radar_active, rs.map_radar_active, where, "map_radar_active");
		compare_field(cs.map_remove_layer, rs.map_remove_layer, where, "map_remove_layer");
		compare_field(cs.map_submit_layer, rs.map_submit_layer, where, "map_submit_layer");
		compare_field(cs.map_flag_complete, rs.map_flag_complete, where, "map_flag_complete");
		compare_field(cs.map_remove_obj_is, rs.map_remove_obj_is, where, "map_remove_obj_is");
		compare_field(cs.map_submit_obj_is, rs.map_submit_obj_is, where, "map_submit_obj_is");
		compare_field(cs.map_sight_cell, rs.map_sight_cell, where, "map_sight_cell");
		compare_field(cs.map_sight_range, rs.map_sight_range, where, "map_sight_range");
		compare_field(cs.map_sight_house_is, rs.map_sight_house_is, where, "map_sight_house_is");
		compare_field(cs.map_sight_incremental, rs.map_sight_incremental, where, "map_sight_incremental");
		compare_field(cs.logic_count, rs.logic_count, where, "logic_count");
		compare_field(cs.logic_submit, rs.logic_submit, where, "logic_submit");
		compare_field(cs.logic_delete, rs.logic_delete, where, "logic_delete");
		compare_field(cs.anim_count, rs.anim_count, where, "anim_count");
		compare_field(cs.type_type, rs.type_type, where, "type_type");
		compare_field(cs.type_stages, rs.type_stages, where, "type_stages");
		compare_field(cs.type_loopend, rs.type_loopend, where, "type_loopend");
		compare_field(cs.type_loops, rs.type_loops, where, "type_loops");
		compare_field(cs.type_delay, rs.type_delay, where, "type_delay");
		compare_field(cs.type_isground, rs.type_isground, where, "type_isground");
		compare_field(cs.type_biggest, rs.type_biggest, where, "type_biggest");
		compare_field(cs.type_virtualanim, rs.type_virtualanim, where, "type_virtualanim");
		compare_field(cs.type_chain, rs.type_chain, where, "type_chain");
		compare_field(cs.att_mark_calls, rs.att_mark_calls, where, "att_mark_calls");
		compare_field(cs.att_fireout, rs.att_fireout, where, "att_fireout");
		compare_field(cs.att_anim_attached, rs.att_anim_attached, where, "att_anim_attached");
		compare_field(cs.att_takedmg, rs.att_takedmg, where, "att_takedmg");
		compare_field(cs.att_last_damage, rs.att_last_damage, where, "att_last_damage");
		compare_field(cs.att_strength, rs.att_strength, where, "att_strength");
		compare_field(cs.att_coord, rs.att_coord, where, "att_coord");
		compare_field(cs.att_height, rs.att_height, where, "att_height");
		compare_field(cs.att_layer, rs.att_layer, where, "att_layer");
		compare_field(cs.att_active, rs.att_active, where, "att_active");
		compare_field(cs.house_human, rs.house_human, where, "house_human");
		compare_field(cs.house_type, rs.house_type, where, "house_type");
		for (int i = 0; i < cs.anim_count; i++) {
			AnimClass *ca = Anims.Ptr(i);
			char buf[64];
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].type", i);
			compare_field(ca ? (long)(AnimType)(*ca) : -1, (long)cnc_anim_anim_get(i, 0), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].coord", i);
			compare_field(ca ? (long)ca->Coord : -1, (long)cnc_anim_anim_get(i, 1), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].owner", i);
			compare_field(ca ? (long)ca->OwnerHouse : -1, (long)cnc_anim_anim_get(i, 2), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].sort_target", i);
			compare_field(ca ? (long)ca->SortTarget : -1, (long)cnc_anim_anim_get(i, 3), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].xobject", i);
			compare_field(ca ? (long)ca->xObject : -1, (long)cnc_anim_anim_get(i, 4), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].loops", i);
			compare_field(ca ? (long)ca->Loops : -1, (long)cnc_anim_anim_get(i, 5), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].is_invisible", i);
			compare_field(ca ? (long)(ca->IsInvisible ? 1 : 0) : -1, (long)cnc_anim_anim_get(i, 8), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].stage", i);
			compare_field(ca ? (long)ca->Fetch_Stage() : -1, (long)cnc_anim_anim_get(i, 10), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].id", i);
			compare_field(ca ? (long)ca->ID : -1, (long)cnc_anim_anim_get(i, 19), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].delay", i);
			compare_field(ca ? (long)ca->Delay : -1, (long)cnc_anim_anim_get(i, 9), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].virtual_target", i);
			compare_field(ca ? (long)ca->VirtualAnimTarget : -1, (long)cnc_anim_anim_get(i, 12), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].attach_layer", i);
			compare_field(ca ? (long)ca->AttachLayer : -1, (long)cnc_anim_anim_get(i, 13), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].active", i);
			compare_field(ca ? (long)(ca->IsActive ? 1 : 0) : -1, (long)cnc_anim_anim_get(i, 14), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].height", i);
			compare_field(ca ? (long)ca->Height : -1, (long)cnc_anim_anim_get(i, 15), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].visible_flags", i);
			compare_field(ca ? (long)ca->VisibleFlags : -1, (long)cnc_anim_anim_get(i, 16), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].kill_time", i);
			compare_field(ca ? (long)ca->KillTime : -1, (long)cnc_anim_anim_get(i, 17), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].accum_raw", i);
			compare_field(ca ? (long)ca->Accum.Raw : -1, (long)cnc_anim_anim_get(i, 18), where, buf);
			std::snprintf(buf, sizeof(buf), "pool_anim[%d].rate", i);
			compare_field(ca ? (long)ca->Fetch_Rate() : -1, (long)cnc_anim_anim_get(i, 11), where, buf);
		}
	}

	void answer(long cr, long rr, char const *what) { check_eq(cr, rr, what); }
};

void set_cell_both(int cell, int overlay, int land, int override_land, int visible, int bridge, int building, TechnoClass *ctech, void *rtech) {
	CellClass &cc = Map[(CELL)cell];
	cc.Overlay = (OverlayType)overlay;
	cc.Land = (LandType)land;
	cc.OverrideLand = (LandType)override_land;
	cc.IsVisible = (visible != 0);
	cc.BridgeHere = (bridge != 0);
	cc.BuildingHere = (building != 0);
	cc.TechnoFixture = ctech;
	cnc_anim_cell_set(cell, overlay, land, override_land, visible, bridge, building, (TechnoClass *)rtech);
}

void reset_globals() {
	set_frame_both(0);
	set_game_active_both(0);
	ScenarioInit = 0;
	Stub_ResetRegistry();
	cnc_anim_reset_registry();
	AnimClass::Init();
	cnc_anim_init();
	SmudgeClass::Reset();
	cnc_anim_smudge_reset();
	Rule.AtomDamage = 0;
	Rule.DropZoneRadius = 0;
	cnc_anim_set_rule(0, 0);
	Session.Type = GAME_NORMAL;
	cnc_anim_set_session_type(GAME_NORMAL);
	PlayerPtr = NULL;
	cnc_anim_set_player_ptr(NULL);
	HousePointerFixture = NULL;
	cnc_anim_set_house_pointer(NULL);
	GameSpeed = 0;
	cnc_anim_set_game_speed(0);
	IsTheaterShape = false;
	PercentChanceFixture = false;
	cnc_anim_percent_set(0);
	FileTimeLowFixture = 0;
	FileTimeHighFixture = 0;
	cnc_anim_filetime_set(0, 0);
	BuildFrameCountFixture = 0;
	BuildFrameHeightFixture = 0;
	cnc_anim_buildframe_set(0, 0);
	Map.NearbyResult = 0;
	cnc_anim_set_nearby_result(0);
	Map.RadarActive = false;
	cnc_anim_set_radar_active(0);
	Map.CoordToPixelResult = true;
	Map.PixelX = 0;
	Map.PixelY = 0;
	cnc_anim_set_coord_to_pixel(1, 0, 0);
	Map.ClosestResult = 0;
	cnc_anim_set_closest_result(0);
	Map.LastRemoveLayer = LAYER_NONE;
	Map.LastSubmitLayer = LAYER_NONE;
	cnc_anim_map_set_last_layers(LAYER_NONE);
	Map.LastSightCell = 0;
	Map.LastSightRange = 0;
	Map.LastSightHouse = NULL;
	Map.LastSightIncremental = false;
	cnc_anim_map_reset_sight();
	Logic.CountVal = 0;
	for (int i = 0; i < 64; i++) Logic.Items[i] = NULL;
	cnc_anim_logic_clear();
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		StubMapCells[i] = CellClass();
		cnc_anim_cell_clear(i);
	}
}

void do_frames(Pair &p, int n, char const *where, bool snap_each) {
	for (int i = 0; i < n; i++) {
		set_frame_both(Frame + 1);
		if (p.c && p.anim_alive_c()) p.c->AI();
		if (p.r && p.anim_alive_r()) cnc_anim_ai(p.r);
		if (snap_each) p.snap(where);
	}
	if (!snap_each) p.snap(where);
}

void do_ai_once(Pair &p, char const *where) {
	if (p.c && p.anim_alive_c()) p.c->AI();
	if (p.r && p.anim_alive_r()) cnc_anim_ai(p.r);
	p.snap(where);
}

void do_mark(Pair &p, int mark, char const *where) {
	long cr = p.c ? (p.c->Mark((MarkType)mark) ? 1 : 0) : -1;
	long rr = p.r ? (long)cnc_anim_mark(p.r, mark) : -1;
	p.answer(cr, rr, where);
	p.snap(where);
}

void do_draw(Pair &p, int x, int y, int window, char const *where) {
	if (p.c) p.c->Draw_It(x, y, (WindowNumberType)window);
	if (p.r) cnc_anim_draw_it(p.r, x, y, window);
	p.snap(where);
}

void do_render(Pair &p, int forced, char const *where) {
	long cr = p.c ? (p.c->Render(forced != 0) ? 1 : 0) : -1;
	long rr = p.r ? (long)cnc_anim_render(p.r, forced) : -1;
	p.answer(cr, rr, where);
	p.snap(where);
}

void do_attach(Pair &p, char const *where) {
	if (p.c) p.c->Attach_To(p.att_obj_c());
	if (p.r) cnc_anim_attach_to(p.r, p.att_obj_r());
	p.snap(where);
}

void do_detach(Pair &p, int target, int all, char const *where) {
	if (p.c) p.c->Detach((TARGET)target, all != 0);
	if (p.r) cnc_anim_detach(p.r, target, all);
	p.snap(where);
}

void do_list(Pair &p, bool overlap, char const *where) {
	short const *cl = NULL;
	short const *rl = NULL;
	if (overlap) {
		cl = p.c ? p.c->Overlap_List() : NULL;
		rl = p.r ? (short const *)cnc_anim_overlap_list(p.r) : NULL;
	} else {
		cl = p.c ? p.c->Occupy_List(false) : NULL;
		rl = p.r ? (short const *)cnc_anim_occupy_list(p.r, 0) : NULL;
	}
	int i = 0;
	for (;;) {
		long cv = cl ? (long)cl[i] : -777;
		long rv = rl ? (long)rl[i] : -777;
		check_eq(cv, rv, where);
		if (cv == REFRESH_EOL || rv == REFRESH_EOL) break;
		i++;
		if (i > 64) break;
	}
	p.snap(where);
}

void do_coords(Pair &p, char const *where) {
	long cr = p.c ? (long)p.c->Center_Coord() : -1;
	long rr = p.r ? (long)cnc_anim_center_coord(p.r) : -1;
	p.answer(cr, rr, where);
	long cr2 = p.c ? (long)p.c->Sort_Y() : -1;
	long rr2 = p.r ? (long)cnc_anim_sort_y(p.r) : -1;
	p.answer(cr2, rr2, where);
	long cr3 = p.c ? (long)p.c->In_Which_Layer() : -1;
	long rr3 = p.r ? (long)cnc_anim_in_which_layer(p.r) : -1;
	p.answer(cr3, rr3, where);
	p.snap(where);
}

COORDINATE xy_coord(unsigned x, unsigned y) {
	return(XY_Coord((LEPTON)x, (LEPTON)y));
}

} // namespace

int main() {
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 2;
		ts.loops = 1;
		ts.sound = 7;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("construction starts sound at zero delay");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 2;
		ts.loops = 1;
		ts.sound = 7;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 5, 1);
		p.snap("construction delayed start no sound yet");
		do_frames(p, 8, "delay countdown starts anim", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = -1;
		ts.loop_end = -1;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		BuildFrameCountFixture = 4;
		cnc_anim_buildframe_set(4, 0);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("construction resolves stages and loop end from frame count");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 9;
		ts.is_normalized = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		GameSpeed = 3;
		cnc_anim_set_game_speed(3);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("construction normalized delay rate");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.loops = 3;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 2);
		p.snap("construction loops multiply class loops");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.loops = -1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 5);
		p.snap("construction negative class loops infinite");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.is_ground_layer = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("construction ground layer flight height");
		do_coords(p, "ground layer coords and layer");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_LZ_SMOKE;
		ts.stages = 2;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_LZ_SMOKE, ts);
		Rule.DropZoneRadius = 0x1234;
		cnc_anim_set_rule(0, 0x1234);
		Pair p(ANIM_LZ_SMOKE);
		PlayerPtr = p.ch;
		cnc_anim_set_player_ptr(p.rh);
		p.make_anim(ANIM_LZ_SMOKE, xy_coord(0x2080, 0x3080), 0, 1);
		p.snap("construction lz smoke sight reveal");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 3;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_frames(p, 12, "stage timer advances every rate frames", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.loops = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_frames(p, 10, "single loop ends and self-deletes", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.loop_end = 2;
		ts.loop_start = 0;
		ts.delay = 1;
		ts.loops = 3;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_frames(p, 14, "multi loop restarts at loop start", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.loops = 1;
		ts.chain_to = ANIM_FIRE_SMALL;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		TypeSpec ts2;
		ts2.type = ANIM_FIRE_SMALL;
		ts2.stages = 5;
		ts2.delay = 4;
		ts2.loops = 2;
		ts2.sound = 11;
		ts2.start = 1;
		ts2.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts2);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_frames(p, 8, "end of life chains into next anim type", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.loops = 1;
		ts.virtual_stages = 5;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_frames(p, 10, "virtual stages gate keeps anim alive", true);
	}
	std::printf("==> virtual anims\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.loops = 1;
		ts.virtual_anim = ANIM_FIRE_SMALL;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		TypeSpec ts2;
		ts2.type = ANIM_FIRE_SMALL;
		ts2.stages = 3;
		ts2.delay = 1;
		ts2.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts2);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("construction spawns invisible virtual anim");
		do_frames(p, 8, "virtual anim end only invisibles self", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.loops = 1;
		ts.virtual_anim = ANIM_FIRE_SMALL;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		TypeSpec ts2;
		ts2.type = ANIM_FIRE_SMALL;
		ts2.stages = 3;
		ts2.delay = 1;
		ts2.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts2);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		if (p.c) p.c->Set_Owner(HOUSE_USSR);
		if (p.r) cnc_anim_set_owner(p.r, HOUSE_USSR);
		p.snap("set owner recurses to virtual anim");
		if (p.c) p.c->Set_Visible_Flags(0x1234);
		if (p.r) cnc_anim_set_visible_flags(p.r, 0x1234);
		p.snap("set visible flags recurses to virtual anim");
		long cr = p.c ? (long)p.c->Get_Visible_Flags() : -1;
		long rr = p.r ? (long)cnc_anim_get_visible_flags(p.r) : -1;
		p.answer(cr, rr, "get visible flags at zero delay");
		if (p.c) p.c->Delay = 3;
		if (p.r) cnc_anim_set_delay(p.r, 3);
		cr = p.c ? (long)p.c->Get_Visible_Flags() : -1;
		rr = p.r ? (long)cnc_anim_get_visible_flags(p.r) : -1;
		p.answer(cr, rr, "get visible flags gated by delay");
		p.snap("visible flags delay gate state");
	}
	std::printf("==> attach detach\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		p.c->IsDown = 1;
		cnc_anim_set_is_down(p.r, 1);
		do_attach(p, "attach to ground techno");
		do_coords(p, "attached center sort layer");
		int tgt = Build_Target(RTTI_UNIT, 7);
		do_detach(p, tgt, 0, "detach not-all keeps attachment");
		do_detach(p, tgt, 1, "detach all removes attachment");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_aircraft(9, xy_coord(0x3080, 0x4080), 300, 100, LAYER_TOP);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		do_attach(p, "attach to air layer object");
		do_coords(p, "air attached layer from object");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.virtual_anim = ANIM_FIRE_SMALL;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		TypeSpec ts2;
		ts2.type = ANIM_FIRE_SMALL;
		ts2.stages = 3;
		ts2.delay = 1;
		ts2.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts2);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		int vtgt = p.c ? p.c->VirtualAnimTarget : 0;
		if (p.c) p.c->Make_Invisible();
		if (p.r) cnc_anim_make_invisible(p.r);
		p.snap("main made invisible before virtual detach");
		do_detach(p, vtgt, 1, "detach virtual target while invisible deletes");
	}
	std::printf("==> AI specials\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_LZ_SMOKE;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_LZ_SMOKE, ts);
		Pair p(ANIM_LZ_SMOKE);
		p.make_anim(ANIM_LZ_SMOKE, xy_coord(0x1080, 0x2080), 0, 1);
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 1, NULL, NULL);
		do_ai_once(p, "lz smoke on building cell deletes");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_CORPSE1;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_CORPSE1, ts);
		Pair p(ANIM_CORPSE1);
		p.make_anim(ANIM_CORPSE1, xy_coord(0x1080, 0x2080), 0, 1);
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		do_ai_once(p, "corpse on clear land survives");
		set_cell_both(cell, OVERLAY_NONE, LAND_ROCK, LAND_NONE, 1, 0, 0, NULL, NULL);
		do_ai_once(p, "corpse on rock deletes");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 5;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		if (p.c) p.c->Kill_At(1000);
		if (p.r) cnc_anim_kill_at(p.r, 1000);
		FileTimeLowFixture = 500;
		cnc_anim_filetime_set(500, 0);
		do_ai_once(p, "kill time not reached survives");
		FileTimeLowFixture = 1000;
		cnc_anim_filetime_set(1000, 0);
		do_ai_once(p, "kill time reached deletes");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 5;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_mark(p, MARK_CHANGE, "mark change not down fails");
		p.c->IsDown = 1;
		cnc_anim_set_is_down(p.r, 1);
		do_mark(p, MARK_CHANGE, "mark change down refreshes cells");
		do_mark(p, MARK_UP, "mark up clears down");
	}
	std::printf("==> middle effects\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.is_scorcher = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 3, 1);
		if (p.c) p.c->Middle();
		if (p.r) cnc_anim_middle(p.r);
		p.snap("middle scorcher spawns smudge");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.is_crater_forming = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 3, 1);
		int cell = (int)Coord_Cell(p.c->Coord);
		Map[(CELL)cell].TiberiumLevel = 10;
		cnc_anim_cell_set_tiberium(cell, 10);
		if (p.c) p.c->Middle();
		if (p.r) cnc_anim_middle(p.r);
		p.snap("middle crater spawns smudge");
		check_eq(Map[(CELL)cell].TiberiumLevel, (long)cnc_anim_cell_get(cell, 9), "crater tiberium level");
		check_eq(Map[(CELL)cell].ReduceTiberiumCalls, (long)cnc_anim_cell_get(cell, 10), "crater reduce calls");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_NAPALM1;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_NAPALM1, ts);
		TypeSpec tsm;
		tsm.type = ANIM_FIRE_SMALL;
		tsm.stages = 2;
		tsm.delay = 1;
		tsm.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, tsm);
		TypeSpec tsmd;
		tsmd.type = ANIM_FIRE_MED;
		tsmd.stages = 2;
		tsmd.delay = 1;
		tsmd.image = 0x7100;
		apply_type_both(ANIM_FIRE_MED, tsmd);
		Pair p(ANIM_NAPALM1);
		p.make_anim(ANIM_NAPALM1, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("napalm start middle spawns fire anims percent off");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_NAPALM1;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_NAPALM1, ts);
		TypeSpec tsm;
		tsm.type = ANIM_FIRE_SMALL;
		tsm.stages = 2;
		tsm.delay = 1;
		tsm.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, tsm);
		TypeSpec tsmd;
		tsmd.type = ANIM_FIRE_MED;
		tsmd.stages = 2;
		tsmd.delay = 1;
		tsmd.image = 0x7100;
		apply_type_both(ANIM_FIRE_MED, tsmd);
		Pair p(ANIM_NAPALM1);
		PercentChanceFixture = true;
		cnc_anim_percent_set(1);
		p.make_anim(ANIM_NAPALM1, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("napalm start middle spawns fire anims percent on");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_FIRE_MED;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_FIRE_MED, ts);
		TypeSpec tsm;
		tsm.type = ANIM_FIRE_SMALL;
		tsm.stages = 2;
		tsm.delay = 1;
		tsm.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, tsm);
		Pair p(ANIM_FIRE_MED);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_FIRE_MED, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		do_attach(p, "fire med attached before middle");
		if (p.c) p.c->Middle();
		if (p.r) cnc_anim_middle(p.r);
		p.snap("middle fire med spawns attached small fire");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 10;
		ts.delay = 1;
		ts.damage_raw = 32768;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		do_attach(p, "damaging anim attached");
		do_frames(p, 8, "attached damage accumulates to full point", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 10;
		ts.delay = 1;
		ts.damage_raw = 65536;
		ts.virtual_anim = ANIM_FIRE_SMALL;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		TypeSpec ts2;
		ts2.type = ANIM_FIRE_SMALL;
		ts2.stages = 3;
		ts2.delay = 1;
		ts2.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts2);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		p.cpay->DamageResult = RESULT_DESTROYED;
		cnc_anim_techno_set_damage_result(p.rpay, RESULT_DESTROYED);
		do_attach(p, "lethal damaging anim attached");
		do_frames(p, 6, "destroyed damage target deletes anim and virtual", true);
	}
	std::printf("==> atom damage\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_ATOM_BLAST;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_ATOM_BLAST, ts);
		Rule.AtomDamage = 100;
		cnc_anim_set_rule(100, 0);
		Pair p(ANIM_ATOM_BLAST);
		p.make_anim(ANIM_ATOM_BLAST, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("atom middle at construction normal session no owner");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Rule.AtomDamage = 100;
		cnc_anim_set_rule(100, 0);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_building(21, xy_coord(0x4080, 0x4080), 500, STRUCT_MSLO, 2, 2);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		Logic.Submit((ObjectClass *)p.cpay);
		cnc_anim_logic_add(p.rpay);
		AnimClass::Do_Atom_Damage(HOUSE_GOOD, (CELL)Coord_Cell(p.c->Coord));
		cnc_anim_do_atom_damage(HOUSE_GOOD, (int)Coord_Cell(p.c->Coord));
		p.snap("atom damage normal session blames missile silo");
		Session.Type = GAME_GLYPHX_MULTIPLAYER;
		cnc_anim_set_session_type(GAME_GLYPHX_MULTIPLAYER);
		AnimClass::Do_Atom_Damage(HOUSE_GOOD, (CELL)Coord_Cell(p.c->Coord));
		cnc_anim_do_atom_damage(HOUSE_GOOD, (int)Coord_Cell(p.c->Coord));
		p.snap("atom damage multiplayer radius and damage scaled");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Rule.AtomDamage = 100;
		cnc_anim_set_rule(100, 0);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x4080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		Logic.Submit((ObjectClass *)p.cpay);
		cnc_anim_logic_add(p.rpay);
		AnimClass::Do_Atom_Damage(HOUSE_GOOD, (CELL)Coord_Cell(p.c->Coord));
		cnc_anim_do_atom_damage(HOUSE_GOOD, (int)Coord_Cell(p.c->Coord));
		p.snap("atom damage falls back to backup techno");
		AnimClass::Do_Atom_Damage(HOUSE_NONE, (CELL)Coord_Cell(p.c->Coord));
		cnc_anim_do_atom_damage(HOUSE_NONE, (int)Coord_Cell(p.c->Coord));
		p.snap("atom damage no owner no source");
	}
	std::printf("==> draw and render\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.start = 1;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw normal frame");
		if (p.c) p.c->Set_Stage(3);
		if (p.r) cnc_anim_set_stage(p.r, 3);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw beyond stages skipped");
		do_draw(p, 10, 20, WINDOW_VIRTUAL, "draw beyond stages virtual window draws");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.is_translucent = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw translucent ghost flag");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.is_white_trans = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw white translucent table");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_FLAG;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_FLAG, ts);
		BuildFrameHeightFixture = 10;
		cnc_anim_buildframe_set(0, 10);
		ColorRemaps[PCOLOR_GOLD].RemapTable = (void const *)0xBEEF;
		cnc_anim_set_gold_remap(0xBEEF);
		Pair p(ANIM_FLAG);
		p.make_anim(ANIM_FLAG, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw flag offset gold remap");
		check_eq(ColorRemaps[PCOLOR_GOLD].RemapTable == (void const *)0xBEEF ? 1 : 0, cnc_anim_gold_remap_is(0xBEEF), "gold remap fixture");
		if (p.c) p.c->Set_Owner(HOUSE_GOOD);
		if (p.r) cnc_anim_set_owner(p.r, HOUSE_GOOD);
		HousePointerFixture = p.ch;
		cnc_anim_set_house_pointer(p.rh);
		p.ch->RemapTableValue = (void const *)0xCAFE;
		cnc_anim_house_set_remap(p.rh, 0xCAFE);
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw flag house remap");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_ATOM_BLAST;
		ts.stages = 3;
		ts.delay = 1;
		ts.biggest = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_ATOM_BLAST, ts);
		Pair p(ANIM_ATOM_BLAST);
		p.make_anim(ANIM_ATOM_BLAST, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw atom blast shadow table");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_BEACON_VIRTUAL;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_BEACON_VIRTUAL, ts);
		Pair p(ANIM_BEACON_VIRTUAL);
		p.make_anim(ANIM_BEACON_VIRTUAL, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw beacon virtual flags");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw null image skipped");
		if (p.c) p.c->Make_Invisible();
		if (p.r) cnc_anim_make_invisible(p.r);
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		// restore image after invisible draw setup
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw invisible skipped");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.virtual_anim = ANIM_FIRE_SMALL;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		TypeSpec ts2;
		ts2.type = ANIM_FIRE_SMALL;
		ts2.stages = 3;
		ts2.delay = 1;
		ts2.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts2);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_draw(p, 10, 20, WINDOW_VIRTUAL, "draw virtual window draws virtual anim");
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw tactical draws legacy only");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		p.c->IsDown = 1;
		cnc_anim_set_is_down(p.r, 1);
		Map.PixelX = 33;
		Map.PixelY = 44;
		cnc_anim_set_coord_to_pixel(1, 33, 44);
		do_render(p, 0, "render visible down draws");
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 0, 0, 0, NULL, NULL);
		do_render(p, 0, "render invisible cell not forced fails");
		do_render(p, 1, "render forced draws");
		if (p.c) p.c->Delay = 2;
		if (p.r) cnc_anim_set_delay(p.r, 2);
		do_render(p, 1, "render delayed fails");
	}
	std::printf("==> lists and sorting\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.size = 2;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_list(p, false, "occupy list empty");
		do_list(p, true, "overlap list spillage by size");
		if (p.c) p.c->IsToDelete = true;
		if (p.r) cnc_anim_set_is_to_delete(p.r, 1);
		p.snap("overlap after manual to-delete flag");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_ATOM_BLAST;
		ts.stages = 3;
		ts.delay = 1;
		ts.biggest = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_ATOM_BLAST, ts);
		Pair p(ANIM_ATOM_BLAST);
		p.make_anim(ANIM_ATOM_BLAST, xy_coord(0x1080, 0x2080), 0, 1);
		do_list(p, true, "overlap atom list");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_FLAG;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_FLAG, ts);
		Pair p(ANIM_FLAG);
		p.make_anim(ANIM_FLAG, xy_coord(0x1080, 0x2080), 0, 1);
		do_list(p, true, "overlap flag list");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_MOVE_FLASH;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_MOVE_FLASH, ts);
		Pair p(ANIM_MOVE_FLASH);
		p.make_anim(ANIM_MOVE_FLASH, xy_coord(0x1080, 0x2080), 0, 1);
		do_coords(p, "move flash sort y offset");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		int tgt = Build_Target(RTTI_UNIT, 7);
		int rtgt = cnc_anim_build_target(RTTI_UNIT, 7);
		check_eq(tgt, rtgt, "sort above target build");
		if (p.c) p.c->Sort_Above((TARGET)tgt);
		if (p.r) cnc_anim_sort_above(p.r, rtgt);
		p.snap("sort above records target");
		do_coords(p, "sort above legal target sort y");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_CORPSE2;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_CORPSE2, ts);
		Pair p(ANIM_CORPSE2);
		p.make_anim(ANIM_CORPSE2, xy_coord(0x1080, 0x2080), 0, 1);
		do_coords(p, "corpse surface layer");
	}
	std::printf("==> free functions and lifecycle\n");
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_FIRE_SMALL;
		ts.stages = 2;
		ts.delay = 1;
		ts.ini_name = "FIRE1";
		ts.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts);
		TypeSpec ts2;
		ts2.type = ANIM_SMOKE_PUFF;
		ts2.stages = 2;
		ts2.delay = 1;
		ts2.ini_name = "SMOKE1";
		ts2.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts2);
		check_eq((long)Anim_From_Name("fire1"), (long)cnc_anim_anim_from_name("fire1"), "anim from name lower match");
		check_eq((long)Anim_From_Name("SMOKE1"), (long)cnc_anim_anim_from_name("SMOKE1"), "anim from name upper match");
		check_eq((long)Anim_From_Name("NOPE"), (long)cnc_anim_anim_from_name("NOPE"), "anim from name no match");
		check_eq((long)Anim_From_Name(NULL), (long)cnc_anim_anim_from_name(NULL), "anim from name null");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.loops = 2;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		do_attach(p, "shorten setup attach");
		AnimClass *extra_c = new AnimClass(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		void *extra_r = cnc_anim_make(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		extra_c->Attach_To(p.att_obj_c());
		cnc_anim_attach_to(extra_r, p.att_obj_r());
		Shorten_Attached_Anims(p.att_obj_c());
		cnc_anim_shorten_attached(p.att_obj_r());
		p.snap("shorten attached anims zero loops");
		Shorten_Attached_Anims(NULL);
		cnc_anim_shorten_attached(NULL);
		p.snap("shorten null object no-op");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		p.snap("before init");
		AnimClass::Init();
		cnc_anim_init();
		p.snap("after init frees pool");
		p.free_anim();
		p.snap("after freeing init-cleared anim");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		do_attach(p, "dtor setup attach last anim");
		p.free_anim();
		p.snap("destructor detaches last anim from object");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		do_attach(p, "dtor setup attach first of two");
		AnimClass *extra_c = new AnimClass(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		void *extra_r = cnc_anim_make(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		extra_c->Attach_To(p.att_obj_c());
		cnc_anim_attach_to(extra_r, p.att_obj_r());
		p.snap("two anims attached");
		p.free_anim();
		p.snap("destructor keeps object attached flag with second anim");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_attach_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x3080, 0x4080), 0, 1);
		set_game_active_both(1);
		do_attach(p, "dtor setup attach inactive game");
		set_game_active_both(0);
		p.free_anim();
		p.snap("destructor inactive game skips detach handling");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		if (p.c) p.c->Chain();
		if (p.r) cnc_anim_chain(p.r);
		p.snap("chain with no chain-to no-op");
		ts.chain_to = ANIM_FIRE_SMALL;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		TypeSpec ts2;
		ts2.type = ANIM_FIRE_SMALL;
		ts2.stages = 4;
		ts2.delay = 6;
		ts2.loops = 3;
		ts2.sound = 9;
		ts2.start = 2;
		ts2.image = 0x7100;
		apply_type_both(ANIM_FIRE_SMALL, ts2);
		if (p.c) p.c->Chain();
		if (p.r) cnc_anim_chain(p.r);
		p.snap("chain switches type and restarts");
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 3;
		ts.delay = 1;
		ts.biggest = 2;
		ts.is_scorcher = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		Pair p(ANIM_SMOKE_PUFF);
		p.make_anim(ANIM_SMOKE_PUFF, xy_coord(0x1080, 0x2080), 0, 1);
		do_frames(p, 6, "biggest stage triggers middle in AI", true);
	}
	{
		case_index++;
		reset_globals();
		TypeSpec ts;
		ts.type = ANIM_SMOKE_PUFF;
		ts.stages = 2;
		ts.delay = 1;
		ts.image = 0x7100;
		apply_type_both(ANIM_SMOKE_PUFF, ts);
		for (int i = 0; i < 32; i++) {
			AnimClass *ca = new AnimClass(ANIM_SMOKE_PUFF, xy_coord(0x100, 0x100), 0, 1);
			(void)ca;
			void *ra = cnc_anim_make(ANIM_SMOKE_PUFF, xy_coord(0x100, 0x100), 0, 1);
			(void)ra;
		}
		void *pc = AnimClass::operator new(0);
		void *pr = cnc_anim_operator_new(0);
		check_eq(pc == NULL ? 1 : 0, pr == NULL ? 1 : 0, "operator new exhausted null");
		check_eq(GlyphXPrintCalls, cnc_anim_glyphx_calls(), "operator new exhausted debug print");
		check_eq(Anims.Count(), cnc_anim_anim_count(), "pool count full");
		AnimClass::Init();
		cnc_anim_init();
		check_eq(Anims.Count(), cnc_anim_anim_count(), "pool count after init");
	}

	std::printf("anim_diff: %d checks, %d failures\n", checks, failures);
	return(failures == 0 ? 0 : 1);
}
