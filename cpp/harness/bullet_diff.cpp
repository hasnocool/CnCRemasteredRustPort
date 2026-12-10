// Differential test: `BulletClass` from REDALERT/BULLET.CPP vs the
// cpp2rust translation.
//
// The projectile: pool allocation, occupy/mark lists, AI flight (homing,
// Physics, fuse, forced explosion, GPS reveal, flame anims), Draw_It,
// Unlimbo launch setup, Bullet_Explodes, and the dog-payback destructor.
// Both halves run their own copy of the shipped unit against the same
// closure stub (`cpp/extracted/bullet/bulletstub.h`): shipped coord/fly/
// fuse/facing/target/object bodies over recorder fixtures, the Map/
// Display/Radar recorders, the AnimClass pool recorder and the Bullets pool.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/bullet cpp/harness/bullet_diff.cpp \
//     cpp/extracted/bullet/bullet.cpp \
//     cpp/extracted/bullet/bulletstub.cpp \
//     rust/target/release/libcnc_bullet.a -lpthread -ldl -lm \
//     -o /tmp/cnc_bullet_diff
//
// DEAD-OBJECT PIN (cases 39, 54, 55): shipped AI does `delete this`
// (IMPACT_EDGE, NUKE_UP far-payback, forced-explode landing) and never
// touches the bullet again -- AI returns/breaks immediately. The pool
// slot memory stays readable in the stub, but the C++ object lifetime
// has ended, so reading Class/Payback after `delete this` is UB.
// Evidence: at -O0 the C++ side nulls Class/Payback in ~BulletClass
// (13179 checks, 0 failures); at -O2 clang inlines ~BulletClass into
// the AI delete sites and dead-store-eliminates `Class=0; Payback=0;`
// (only bullet.cpp at -O2 reproduces all 9 failures). Rust keeps the
// stores. The harness therefore normalizes own-object fields to the
// -777 sentinel once the pool slot is freed (on either side) and
// instead compares liveness (`alive`) plus the pool/external
// recorders, which are the shipped-observable effects of the delete.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdint.h>

#define private public
#define protected public
#include "bullet.h"
#undef private
#undef protected

extern int Frame;
extern bool GameActive;
extern int ScenarioInit;
extern int ShortenCalls;

// C ABI of the Rust translation.
extern "C" {
void *cnc_bullet_make(int id, int target, void *payback, int strength, int warhead, int speed);
void cnc_bullet_free(void *f);
void cnc_bullet_init(void);
void cnc_bullet_ai(void *f);
int cnc_bullet_mark(void *f, int mark);
void *cnc_bullet_occupy_list(const void *f, int a0);
int cnc_bullet_shape_number(const void *f);
void cnc_bullet_draw_it(const void *f, int x, int y, int window);
int cnc_bullet_unlimbo(void *f, unsigned coord, int dir);
void cnc_bullet_detach(void *f, int target, int all);
unsigned cnc_bullet_target_coord(const void *f);
unsigned cnc_bullet_sort_y(const void *f);
int cnc_bullet_in_which_layer(const void *f);
int cnc_bullet_is_forced_to_explode(const void *f, unsigned *coord);
void cnc_bullet_bullet_explodes(void *f, int forced);
void cnc_bullet_assign_target(void *f, int target);
void *cnc_bullet_overlap_list(const void *f);
unsigned cnc_bullet_coord(const void *f);
void cnc_bullet_set_coord(void *f, unsigned v);
int cnc_bullet_height(const void *f);
void cnc_bullet_set_height(void *f, int v);
int cnc_bullet_strength(const void *f);
void cnc_bullet_set_strength(void *f, int v);
int cnc_bullet_is_active(const void *f);
void cnc_bullet_set_active(void *f, int v);
int cnc_bullet_rtti(const void *f);
int cnc_bullet_id(const void *f);
int cnc_bullet_tarcom(const void *f);
int cnc_bullet_max_speed(const void *f);
int cnc_bullet_warhead(const void *f);
int cnc_bullet_payback_is(const void *f, void *techno);
void cnc_bullet_set_payback(void *f, void *techno);
int cnc_bullet_primary_facing_current(const void *f);
int cnc_bullet_primary_facing_desired(const void *f);
void cnc_bullet_set_primary_facing(void *f, int dir);
int cnc_bullet_is_inaccurate(const void *f);
void cnc_bullet_set_is_inaccurate(void *f, int v);
int cnc_bullet_is_to_animate(const void *f);
void cnc_bullet_set_is_to_animate(void *f, int v);
int cnc_bullet_is_locked(const void *f);
int cnc_bullet_is_down(const void *f);
void cnc_bullet_set_is_down(void *f, int v);
int cnc_bullet_is_in_limbo(const void *f);
void cnc_bullet_set_is_in_limbo(void *f, int v);
int cnc_bullet_is_falling(const void *f);
void cnc_bullet_set_is_falling(void *f, int v);
int cnc_bullet_riser(const void *f);
void cnc_bullet_set_riser(void *f, int v);
int cnc_bullet_fuse_timer(const void *f);
int cnc_bullet_fuse_arming(const void *f);
unsigned cnc_bullet_fuse_headto(const void *f);
int cnc_bullet_fuse_proximity(const void *f);
int cnc_bullet_fly_speed(const void *f);
int cnc_bullet_fly_accum(const void *f);
int cnc_bullet_bullet_type(const void *f);
int cnc_bullet_class_is_valid(const void *f);
size_t cnc_bullet_image_data(const void *f);
void cnc_bullet_set_image_data(void *f, size_t image);
int cnc_bullet_frame(void);
void cnc_bullet_set_frame(int v);
int cnc_bullet_game_active(void);
void cnc_bullet_set_game_active(int v);
int cnc_bullet_scenario_init(void);
int cnc_bullet_pool_allocate_calls(void);
int cnc_bullet_pool_free_calls(void);
int cnc_bullet_pool_free_all_calls(void);
int cnc_bullet_pool_id(const void *f);
int cnc_bullet_anim_allocate_calls(void);
int cnc_bullet_anim_free_calls(void);
int cnc_bullet_random_pick_calls(void);
void *cnc_bullet_house_make(int is_human, int is_gps, int is_visionary, int house_type);
void cnc_bullet_house_free(void *h);
int cnc_bullet_house_is_human(const void *h);
int cnc_bullet_house_is_gps(const void *h);
void cnc_bullet_house_set_gps(void *h, int v);
int cnc_bullet_house_is_visionary(const void *h);
void cnc_bullet_house_set_visionary(void *h, int v);
void cnc_bullet_house_set_type(void *h, int house_type);
void cnc_bullet_house_set_human(void *h, int v);
int cnc_bullet_house_type(const void *h);
void *cnc_bullet_techno_type_make(size_t image, int sentient, int footprint);
void cnc_bullet_techno_type_free(void *t);
void *cnc_bullet_techno_make(int rtti, int id, void *house, void *ty, unsigned coord, int height, int strength);
void cnc_bullet_techno_free(void *o);
void cnc_bullet_techno_set_damage_result(void *o, int result);
int cnc_bullet_techno_take_damage_calls(const void *o);
int cnc_bullet_techno_last_damage(const void *o);
int cnc_bullet_techno_strength(const void *o);
void cnc_bullet_techno_set_coord(void *o, unsigned coord);
void cnc_bullet_techno_set_height(void *o, int height);
void cnc_bullet_techno_set_strength(void *o, int strength);
void *cnc_bullet_infantry_type_make(int is_dog, int speed);
void cnc_bullet_infantry_type_free(void *t);
void *cnc_bullet_infantry_make(int id, void *house, void *ty, void *inf_type, unsigned coord, int height, int strength, int facing);
void cnc_bullet_infantry_free(void *o);
void cnc_bullet_infantry_set_unlimbo_result(void *o, int v);
void cnc_bullet_infantry_set_mark_result(void *o, int v);
void cnc_bullet_infantry_set_was_selected(void *o, int v);
long long cnc_bullet_infantry_get(const void *o, int field);
void *cnc_bullet_aircraft_make(int id, void *house, void *ty, unsigned coord, int height, int strength, int layer);
void cnc_bullet_aircraft_free(void *o);
void *cnc_bullet_vessel_make(int id, void *house, void *ty, unsigned coord, int height, int strength);
void cnc_bullet_vessel_free(void *o);
void *cnc_bullet_building_make(int id, void *house, int struct_id, int width, int height, unsigned coord, int strength);
void cnc_bullet_building_free(void *o);
void *cnc_bullet_type_slot(int id);
void cnc_bullet_type_set_field(void *slot, int field, long long value);
long long cnc_bullet_type_get_field(const void *slot, int field);
void cnc_bullet_type_set_graphic(void *slot, const char *name);
void cnc_bullet_type_set_image(void *slot, size_t image);
void *cnc_bullet_anim_type_slot(int anim);
void cnc_bullet_anim_type_set_image(void *slot, size_t image);
void *cnc_bullet_overlay_slot(int overlay);
void cnc_bullet_overlay_set(void *slot, int is_high, int overlay_type);
void cnc_bullet_cell_set(int cell, int overlay, int land, int override_land, int visible, int bridge, int building, void *techno);
long long cnc_bullet_cell_get(int cell, int field);
int cnc_bullet_cell_techno_is(int cell, void *techno);
void cnc_bullet_cell_clear(int cell);
void cnc_bullet_set_nearby_result(int cell);
void cnc_bullet_set_radar_active(int v);
void cnc_bullet_set_coord_to_pixel(int result, int x, int y);
void cnc_bullet_set_closest_result(unsigned coord);
void cnc_bullet_map_set_last_layers(int layer);
long long cnc_bullet_map_get(int field);
int cnc_bullet_map_remove_obj_is(const void *expected);
int cnc_bullet_map_submit_obj_is(const void *expected);
void cnc_bullet_set_rule(int homing, int ballistic, int gravity);
void cnc_bullet_set_session_type(int t);
int cnc_bullet_session_type(void);
void cnc_bullet_set_player_ptr(void *h);
void cnc_bullet_register(void *obj);
void cnc_bullet_unregister(void *obj);
void cnc_bullet_reset_registry(void);
void cnc_bullet_set_explosion_victim(void *v);
void cnc_bullet_set_combat_anim(int anim);
void cnc_bullet_logic_clear(void);
void cnc_bullet_logic_add(void *obj);
int cnc_bullet_logic_count(void);
int cnc_bullet_logic_submit_calls(void);
int cnc_bullet_logic_delete_calls(void);
long long cnc_bullet_draw_get(int field);
long long cnc_bullet_draw_fading_kind(void);
long long cnc_bullet_draw_ghost_kind(void);
int cnc_bullet_draw_obj_is(const void *expected);
long long cnc_bullet_explosion_get(int field);
int cnc_bullet_explosion_source_is(void *expected);
int cnc_bullet_glyphx_calls(void);
int cnc_bullet_shorten_calls(void);
long long cnc_bullet_do_atom_get(int field);
int cnc_bullet_anim_count(void);
int cnc_bullet_pool_count(void);
void *cnc_bullet_pool_ptr(int index);
void *cnc_bullet_anim_ptr(int index);
long long cnc_bullet_anim_get(int index, int field);
int cnc_bullet_anim_attached_is(int index, void *expected);
long long cnc_bullet_anim_last_sort_target(int index);
long long cnc_bullet_obj_get(const void *f, int field);
void cnc_bullet_set_enter_cell_result(void *f, int v);
void cnc_bullet_set_fly_speed(void *f, int v);
void cnc_bullet_set_fly_accum(void *f, int v);
void cnc_bullet_set_body_shape(int index, int v);
void *cnc_bullet_anim_make(int anim_type, unsigned coord);
int cnc_bullet_build_target(int kind, int value);
int cnc_bullet_as_target_coord(unsigned coord);
int cnc_bullet_as_target_cell(int cell);
unsigned cnc_bullet_as_coord(int target);
}

namespace {

int failures = 0;
int checks = 0;
int index = 0;

void check_eq(long c, long r, char const *what) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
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
	cnc_bullet_set_frame((int)f);
}

void set_game_active_both(int a) {
	GameActive = (a != 0);
	cnc_bullet_set_game_active(a);
}

/* BulletTypeClass field indices (shared with the Rust ABI). */
enum {
	TF_TYPE=0, TF_ROT=1, TF_ARMING=2, TF_TUMBLE=3, TF_ISHIGH=4, TF_ISSHADOW=5,
	TF_ISARCING=6, TF_ISDROPPING=7, TF_ISINVISIBLE=8, TF_ISPROX=9, TF_ISFLAME=10,
	TF_ISFUELED=11, TF_ISFACELESS=12, TF_ISINACC=13, TF_ISTRANS=14, TF_ISAA=15,
	TF_ISAGROUND=16, TF_ISASUB=17, TF_ISDEGEN=18, TF_ISSubSurf=19, TF_ISPARA=20,
	TF_ISGIGUNDO=21, TF_ISFOOTPRINT=24, TF_ISSENTIENT=25, TF_FIXUP=26
};

struct TypeSpec {
	int type;
	int rot;
	int arming;
	int tumble;
	int is_high, is_shadow, is_arcing, is_dropping, is_invisible, is_prox;
	int is_flame, is_fueled, is_faceless, is_inacc, is_trans, is_aa;
	int is_aground, is_asub, is_degen, is_subsurf, is_para, is_gigundo;
	int is_footprint, is_sentient;
	unsigned fixup;
	size_t image;
	char const * graphic;
	TypeSpec() : type(1), rot(0), arming(0), tumble(0), is_high(0), is_shadow(0),
		is_arcing(0), is_dropping(0), is_invisible(0), is_prox(0), is_flame(0),
		is_fueled(0), is_faceless(0), is_inacc(0), is_trans(0), is_aa(0),
		is_aground(0), is_asub(0), is_degen(0), is_subsurf(0), is_para(0),
		is_gigundo(0), is_footprint(0), is_sentient(0), fixup(0), image(0), graphic("") {}
};

void apply_type_both(int slot_id, TypeSpec const &s) {
	BulletTypeClass *ct = BulletStub_TypeSlot(slot_id);
	void *rt = cnc_bullet_type_slot(slot_id);
	struct { int idx; int val; } fields[] = {
		{TF_TYPE, s.type}, {TF_ROT, s.rot}, {TF_ARMING, s.arming}, {TF_TUMBLE, s.tumble},
		{TF_ISHIGH, s.is_high}, {TF_ISSHADOW, s.is_shadow}, {TF_ISARCING, s.is_arcing},
		{TF_ISDROPPING, s.is_dropping}, {TF_ISINVISIBLE, s.is_invisible}, {TF_ISPROX, s.is_prox},
		{TF_ISFLAME, s.is_flame}, {TF_ISFUELED, s.is_fueled}, {TF_ISFACELESS, s.is_faceless},
		{TF_ISINACC, s.is_inacc}, {TF_ISTRANS, s.is_trans}, {TF_ISAA, s.is_aa},
		{TF_ISAGROUND, s.is_aground}, {TF_ISASUB, s.is_asub}, {TF_ISDEGEN, s.is_degen},
		{TF_ISSubSurf, s.is_subsurf}, {TF_ISPARA, s.is_para}, {TF_ISGIGUNDO, s.is_gigundo},
		{TF_ISFOOTPRINT, s.is_footprint}, {TF_ISSENTIENT, s.is_sentient},
	};
	for (size_t i = 0; i < sizeof(fields)/sizeof(fields[0]); i++) {
		cnc_bullet_type_set_field(rt, fields[i].idx, fields[i].val);
	}
	cnc_bullet_type_set_field(rt, TF_FIXUP, (long long)s.fixup);
	ct->Type = (BulletType)s.type;
	ct->ROT = (unsigned char)s.rot;
	ct->Arming = s.arming;
	ct->Tumble = s.tumble;
	ct->IsHigh = (unsigned)s.is_high;
	ct->IsShadow = (unsigned)s.is_shadow;
	ct->IsArcing = (unsigned)s.is_arcing;
	ct->IsDropping = (unsigned)s.is_dropping;
	ct->IsInvisible = (unsigned)s.is_invisible;
	ct->IsProximityArmed = (unsigned)s.is_prox;
	ct->IsFlameEquipped = (unsigned)s.is_flame;
	ct->IsFueled = (unsigned)s.is_fueled;
	ct->IsFaceless = (unsigned)s.is_faceless;
	ct->IsInaccurate = (unsigned)s.is_inacc;
	ct->IsTranslucent = (unsigned)s.is_trans;
	ct->IsAntiAircraft = (unsigned)s.is_aa;
	ct->IsAntiGround = (unsigned)s.is_aground;
	ct->IsAntiSub = (unsigned)s.is_asub;
	ct->IsDegenerate = (unsigned)s.is_degen;
	ct->IsSubSurface = (unsigned)s.is_subsurf;
	ct->IsParachuted = (unsigned)s.is_para;
	ct->IsGigundo = (unsigned)s.is_gigundo;
	ct->IsFootprint = (unsigned)s.is_footprint;
	ct->IsSentient = (unsigned)s.is_sentient;
	ct->FixupCoord = s.fixup;
	ct->ImageData = (void const *)s.image;
	cnc_bullet_type_set_image(rt, s.image);
	std::strncpy(ct->GraphicName, s.graphic, 15);
	ct->GraphicName[15] = '\0';
	cnc_bullet_type_set_graphic(rt, s.graphic);
}

struct Snapshot {
	long alive;
	long coord, height, strength, active, rtti, id, pool_id, tarcom, maxspeed, warhead;
	long payback_is, facing_cur, facing_des, inacc, toanim, locked;
	long is_down, in_limbo, is_falling, riser;
	long fuse_timer, fuse_arming, fuse_headto, fuse_prox, fly_speed, fly_accum;
	long btype, image_is_zero;
	long obj_mark, obj_limbo, obj_unlimbo, obj_detachall, obj_unselect, obj_hidden;
	long obj_percell, obj_lastpercell, obj_fireout, obj_select, obj_takedmg, obj_redraw;
	long house_gps, house_visionary, house_human, house_type;
	long frame, game_active, scenario_init;
	long pool_alloc, pool_free, pool_freeall, anim_alloc, anim_free;
	long random_calls, glyphx_calls, shorten_calls;
	long expl_calls, expl_coord, expl_strength, expl_warhead, expl_source_is;
	long draw_calls, draw_x, draw_y, draw_num, draw_window, draw_flags, draw_shape;
	long draw_fading_kind, draw_ghost_kind, draw_obj_is;
	long map_nearby_calls, map_last_nearby, map_refresh_calls, map_last_refresh;
	long map_remove_calls, map_submit_calls, map_radar_calls, map_flag_calls;
	long map_cell_calls, map_last_cell, map_sight_calls, map_closest_calls;
	long map_place, map_pick, map_ovup, map_ovdown, map_c2p_calls, map_radar_active;
	long map_remove_layer, map_submit_layer, map_flag_complete, map_remove_obj_is, map_submit_obj_is;
	long logic_count, logic_submit, logic_delete;
	long atom_calls, atom_house, atom_cell;
	long anim_count;
	long dog_unlimbo_calls, dog_last_coord, dog_last_dir, dog_do_calls, dog_last_do;
	long dog_select_calls, dog_mark_calls, dog_deleted;
	long pay_takedmg_calls, pay_last_damage, pay_strength;
	long type_type, type_rot, type_arming, type_tumble;
};

int ptr_kind_c(void const * p) {
	if (p == NULL) return(0);
	if (p == (void const *)DisplayClass::UnitShadow) return(1);
	if (p == (void const *)DisplayClass::FadingShade) return(2);
	return(3);
}

struct Pair {
	BulletClass *c;
	void *r;
	int bullet_type_id;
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
		: c(NULL), r(NULL), bullet_type_id(type_id), ch(NULL), rh(NULL), cty(NULL), rty(NULL),
		  cpay(NULL), rpay(NULL), cdog(NULL), rdog(NULL), cit(NULL), rit(NULL),
		  cair(NULL), rair(NULL), cves(NULL), rves(NULL), cbld(NULL), rbld(NULL), kind(0) {
		ch = new HouseClass();
		ch->Class = new HouseTypeClass(HOUSE_GOOD);
		ch->IsHuman = 0;
		ch->IsGPSActive = 0;
		ch->IsVisionary = 0;
		rh = cnc_bullet_house_make(0, 0, 0, HOUSE_GOOD);
		cty = new TechnoTypeClass();
		cty->ImageData = (void const *)0x7100;
		rty = cnc_bullet_techno_type_make(0x7100, 0, 0);
	}

	~Pair() {
		free_bullet();
		if (cdog) { delete cdog; cdog = NULL; }
		if (rdog) { cnc_bullet_infantry_free(rdog); rdog = NULL; }
		if (cit) { delete cit; cit = NULL; }
		if (rit) { cnc_bullet_infantry_type_free(rit); rit = NULL; }
		if (cair) { delete cair; cair = NULL; }
		if (rair) { cnc_bullet_aircraft_free(rair); rair = NULL; }
		if (cves) { delete cves; cves = NULL; }
		if (rves) { cnc_bullet_vessel_free(rves); rves = NULL; }
		if (cbld) { delete cbld; cbld = NULL; }
		if (rbld) { cnc_bullet_building_free(rbld); rbld = NULL; }
		if (cpay && kind == 1) { delete cpay; cpay = NULL; }
		if (rpay && kind == 1) { cnc_bullet_techno_free(rpay); rpay = NULL; }
		delete cty;
		cnc_bullet_techno_type_free(rty);
		delete ch->Class;
		delete ch;
		cnc_bullet_house_free(rh);
	}

	void free_bullet() {
		if (c != NULL) {
			if (c->IsActive) {
				delete c;
			}
			c = NULL;
		}
		if (r != NULL) {
			cnc_bullet_free(r);
			r = NULL;
		}
	}

	void make_bullet(int type_id, int target, int strength, int warhead, int speed) {
		bullet_type_id = type_id;
		c = new BulletClass((BulletType)type_id, (TARGET)target, (TechnoClass *)cpay,
		                    strength, (WarheadType)warhead, speed);
		r = cnc_bullet_make(type_id, target, rpay, strength, warhead, speed);
	}

	void make_payback_techno(int id, unsigned coord, int height, int strength, int rtti) {
		kind = 1;
		cpay = new TechnoClass((RTTIType)rtti, id);
		cpay->House = ch;
		cpay->Type = cty;
		cpay->Coord = coord;
		cpay->Height = height;
		cpay->Strength = (short)strength;
		cpay->IsActive = 1;
		cpay->ID = id;
		cpay->RTTI = (RTTIType)rtti;
		rpay = cnc_bullet_techno_make(rtti, id, rh, rty, coord, height, strength);
		Stub_RegisterObject((ObjectClass *)cpay);
		cnc_bullet_register((ObjectClass *)rpay);
	}

	void make_payback_infantry(int id, unsigned coord, int height, int strength, int is_dog, int speed_type, int facing, int unlimbo_ok) {
		kind = 2;
		cit = new InfantryTypeClass();
		cit->IsDog = (unsigned)is_dog;
		cit->Speed = (SpeedType)speed_type;
		rit = cnc_bullet_infantry_type_make(is_dog, speed_type);
		cdog = new InfantryClass();
		cdog->House = ch;
		cdog->Type = cty;
		cdog->Class = cit;
		cdog->PrimaryFacing = FacingClass((DirType)facing);
		cdog->Coord = coord;
		cdog->Height = height;
		cdog->Strength = (short)strength;
		cdog->IsActive = 1;
		cdog->ID = id;
		cdog->RTTI = RTTI_INFANTRY;
		cdog->StubUnlimboResult = (unlimbo_ok != 0);
		cpay = (TechnoClass *)cdog;
		rdog = cnc_bullet_infantry_make(id, rh, rty, rit, coord, height, strength, facing);
		cnc_bullet_infantry_set_unlimbo_result(rdog, unlimbo_ok);
		rpay = rdog;
		Stub_RegisterObject((ObjectClass *)cdog);
		cnc_bullet_register((ObjectClass *)rdog);
	}

	void make_payback_aircraft(int id, unsigned coord, int height, int strength, int layer) {
		kind = 3;
		cair = new AircraftClass();
		cair->House = ch;
		cair->Type = cty;
		cair->Coord = coord;
		cair->Height = height;
		cair->Strength = (short)strength;
		cair->IsActive = 1;
		cair->ID = id;
		cair->RTTI = RTTI_AIRCRAFT;
		cair->LayerResult = (LayerType)layer;
		cpay = (TechnoClass *)cair;
		rair = cnc_bullet_aircraft_make(id, rh, rty, coord, height, strength, layer);
		rpay = rair;
		Stub_RegisterObject((ObjectClass *)cair);
		cnc_bullet_register((ObjectClass *)rair);
	}

	void make_payback_vessel(int id, unsigned coord, int height, int strength) {
		kind = 4;
		cves = new VesselClass();
		cves->House = ch;
		cves->Type = cty;
		cves->Coord = coord;
		cves->Height = height;
		cves->Strength = (short)strength;
		cves->IsActive = 1;
		cves->ID = id;
		cves->RTTI = RTTI_VESSEL;
		cpay = (TechnoClass *)cves;
		rves = cnc_bullet_vessel_make(id, rh, rty, coord, height, strength);
		rpay = rves;
		Stub_RegisterObject((ObjectClass *)cves);
		cnc_bullet_register((ObjectClass *)rves);
	}

	void make_payback_building(int id, unsigned coord, int strength, int struct_id, int width, int heightv) {
		kind = 5;
		cbld = new BuildingClass();
		cbld->House = ch;
		cbld->Class = new BuildingTypeClass();
		cbld->Class->WidthVal = width;
		cbld->Class->HeightVal = heightv;
		cbld->Type = cbld->Class;
		cbld->StructId = struct_id;
		cbld->Coord = coord;
		cbld->Strength = (short)strength;
		cbld->IsActive = 1;
		cbld->ID = id;
		cbld->RTTI = RTTI_BUILDING;
		cpay = (TechnoClass *)cbld;
		rbld = cnc_bullet_building_make(id, rh, struct_id, width, heightv, coord, strength);
		rpay = rbld;
		Stub_RegisterObject((ObjectClass *)cbld);
		cnc_bullet_register((ObjectClass *)rbld);
	}

	TechnoClass * pay_c() { return(cpay); }
	void * pay_r() { return(rpay); }

	bool bullet_alive_c() {
		if (c == NULL) return(false);
		for (int i = 0; i < Bullets.Count(); i++) {
			if (Bullets.Ptr(i) == c) return(true);
		}
		return(false);
	}

	bool bullet_alive_r() {
		if (r == NULL) return(false);
		for (int i = 0; i < cnc_bullet_pool_count(); i++) {
			if (cnc_bullet_pool_ptr(i) == r) return(true);
		}
		return(false);
	}

	Snapshot snap_c() {
		Snapshot s;
		s.alive = bullet_alive_c() ? 1 : 0;
		if (c == NULL || !s.alive) {
			s.coord = s.height = s.strength = s.active = s.rtti = s.id = s.pool_id = s.tarcom = -777;
			s.maxspeed = s.warhead = s.payback_is = s.facing_cur = s.facing_des = s.inacc = -777;
			s.toanim = s.locked = s.is_down = s.in_limbo = s.is_falling = s.riser = -777;
			s.fuse_timer = s.fuse_arming = s.fuse_headto = s.fuse_prox = s.fly_speed = s.fly_accum = -777;
			s.btype = s.image_is_zero = -777;
			s.obj_mark = s.obj_limbo = s.obj_unlimbo = s.obj_detachall = s.obj_unselect = s.obj_hidden = -777;
			s.obj_percell = s.obj_lastpercell = s.obj_fireout = s.obj_select = s.obj_takedmg = s.obj_redraw = -777;
		} else {
			s.coord = (long)c->Coord;
			s.height = c->Height;
			s.strength = c->Strength;
			s.active = c->IsActive ? 1 : 0;
			s.rtti = c->RTTI;
			s.id = c->ID;
			s.pool_id = Bullets.ID(c);
			s.tarcom = (long)c->TarCom;
			s.maxspeed = c->MaxSpeed;
			s.warhead = c->Warhead;
			s.payback_is = (c->Payback == cpay) ? 1 : 0;
			s.facing_cur = c->PrimaryFacing.Current();
			s.facing_des = c->PrimaryFacing.Desired();
			s.inacc = c->IsInaccurate ? 1 : 0;
			s.toanim = c->IsToAnimate ? 1 : 0;
			s.locked = c->IsLocked ? 1 : 0;
			s.is_down = c->IsDown ? 1 : 0;
			s.in_limbo = c->IsInLimbo ? 1 : 0;
			s.is_falling = c->IsFalling ? 1 : 0;
			s.riser = c->Riser;
			s.fuse_timer = c->Timer;
			s.fuse_arming = c->Arming;
			s.fuse_headto = (long)c->HeadTo;
			s.fuse_prox = c->Proximity;
			s.fly_speed = c->SpeedAdd;
			s.fly_accum = (long)c->SpeedAccum;
			s.btype = c->Class.Is_Valid() ? (long)(BulletType)(*c) : -777;
			s.image_is_zero = c->Class.Is_Valid() ? ((c->Get_Image_Data() == NULL) ? 1 : 0) : -777;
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
		}
		s.house_gps = ch->IsGPSActive ? 1 : 0;
		s.house_visionary = ch->IsVisionary ? 1 : 0;
		s.house_human = ch->IsHuman ? 1 : 0;
		s.house_type = ch->Class->House;
		s.frame = Frame;
		s.game_active = GameActive ? 1 : 0;
		s.scenario_init = ScenarioInit;
		s.pool_alloc = Bullets.AllocateCalls;
		s.pool_free = Bullets.FreeCalls;
		s.pool_freeall = Bullets.FreeAllCalls;
		s.anim_alloc = Anims.AllocateCalls;
		s.anim_free = Anims.FreeCalls;
		s.random_calls = RandomPickCalls;
		s.glyphx_calls = GlyphXPrintCalls;
		s.shorten_calls = ShortenCalls;
		s.expl_calls = ExplosionCalls;
		s.expl_coord = (long)ExplosionLastCoord;
		s.expl_strength = ExplosionLastStrength;
		s.expl_warhead = ExplosionLastWarhead;
		s.expl_source_is = (ExplosionLastSource == cpay) ? 1 : 0;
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
		s.logic_count = Logic.CountVal;
		s.logic_submit = Logic.SubmitCalls;
		s.logic_delete = Logic.DeleteCalls;
		s.atom_calls = AnimClass::DoAtomDamageCalls;
		s.atom_house = AnimClass::LastAtomHouse;
		s.atom_cell = AnimClass::LastAtomCell;
		s.anim_count = Anims.Count();
		if (cdog) {
			s.dog_unlimbo_calls = cdog->DogUnlimboCalls;
			s.dog_last_coord = (long)cdog->LastUnlimboCoord;
			s.dog_last_dir = cdog->LastUnlimboDir;
			s.dog_do_calls = cdog->DogDoActionCalls;
			s.dog_last_do = cdog->LastDoAction;
			s.dog_select_calls = cdog->DogSelectCalls;
			s.dog_mark_calls = cdog->DogMarkCalls;
			s.dog_deleted = cdog->DeletedCount;
		} else {
			s.dog_unlimbo_calls = s.dog_last_coord = s.dog_last_dir = s.dog_do_calls = -999;
			s.dog_last_do = s.dog_select_calls = s.dog_mark_calls = s.dog_deleted = -999;
		}
		TechnoClass *pay = cpay;
		if (pay) {
			s.pay_takedmg_calls = pay->TakeDamageCalls;
			s.pay_last_damage = pay->LastDamage;
			s.pay_strength = pay->Strength;
		} else {
			s.pay_takedmg_calls = s.pay_last_damage = s.pay_strength = -999;
		}
		BulletTypeClass *ts = BulletStub_TypeSlot(bullet_type_id);
		s.type_type = ts->Type;
		s.type_rot = ts->ROT;
		s.type_arming = ts->Arming;
		s.type_tumble = ts->Tumble;
		return(s);
	}

	Snapshot snap_r() {
		Snapshot s;
		s.alive = bullet_alive_r() ? 1 : 0;
		if (r == NULL || !s.alive) {
			s.coord = s.height = s.strength = s.active = s.rtti = s.id = s.pool_id = s.tarcom = -777;
			s.maxspeed = s.warhead = s.payback_is = s.facing_cur = s.facing_des = s.inacc = -777;
			s.toanim = s.locked = s.is_down = s.in_limbo = s.is_falling = s.riser = -777;
			s.fuse_timer = s.fuse_arming = s.fuse_headto = s.fuse_prox = s.fly_speed = s.fly_accum = -777;
			s.btype = s.image_is_zero = -777;
			s.obj_mark = s.obj_limbo = s.obj_unlimbo = s.obj_detachall = s.obj_unselect = s.obj_hidden = -777;
			s.obj_percell = s.obj_lastpercell = s.obj_fireout = s.obj_select = s.obj_takedmg = s.obj_redraw = -777;
		} else {
			s.coord = (long)cnc_bullet_coord(r);
			s.height = cnc_bullet_height(r);
			s.strength = cnc_bullet_strength(r);
			s.active = cnc_bullet_is_active(r);
			s.rtti = cnc_bullet_rtti(r);
			s.id = cnc_bullet_id(r);
			s.pool_id = cnc_bullet_pool_id(r);
			s.tarcom = cnc_bullet_tarcom(r);
			s.maxspeed = cnc_bullet_max_speed(r);
			s.warhead = cnc_bullet_warhead(r);
			s.payback_is = cnc_bullet_payback_is(r, rpay);
			s.facing_cur = cnc_bullet_primary_facing_current(r);
			s.facing_des = cnc_bullet_primary_facing_desired(r);
			s.inacc = cnc_bullet_is_inaccurate(r);
			s.toanim = cnc_bullet_is_to_animate(r);
			s.locked = cnc_bullet_is_locked(r);
			s.is_down = cnc_bullet_is_down(r);
			s.in_limbo = cnc_bullet_is_in_limbo(r);
			s.is_falling = cnc_bullet_is_falling(r);
			s.riser = cnc_bullet_riser(r);
			s.fuse_timer = cnc_bullet_fuse_timer(r);
			s.fuse_arming = cnc_bullet_fuse_arming(r);
			s.fuse_headto = (long)cnc_bullet_fuse_headto(r);
			s.fuse_prox = cnc_bullet_fuse_proximity(r);
			s.fly_speed = cnc_bullet_fly_speed(r);
			s.fly_accum = cnc_bullet_fly_accum(r);
			s.btype = cnc_bullet_class_is_valid(r) ? (long)cnc_bullet_bullet_type(r) : -777;
			s.image_is_zero = cnc_bullet_class_is_valid(r) ? ((cnc_bullet_image_data(r) == 0) ? 1 : 0) : -777;
			s.obj_mark = (long)cnc_bullet_obj_get(r, 0);
			s.obj_limbo = (long)cnc_bullet_obj_get(r, 1);
			s.obj_unlimbo = (long)cnc_bullet_obj_get(r, 2);
			s.obj_detachall = (long)cnc_bullet_obj_get(r, 3);
			s.obj_unselect = (long)cnc_bullet_obj_get(r, 4);
			s.obj_hidden = (long)cnc_bullet_obj_get(r, 5);
			s.obj_percell = (long)cnc_bullet_obj_get(r, 6);
			s.obj_lastpercell = (long)cnc_bullet_obj_get(r, 7);
			s.obj_fireout = (long)cnc_bullet_obj_get(r, 8);
			s.obj_select = (long)cnc_bullet_obj_get(r, 9);
			s.obj_takedmg = (long)cnc_bullet_obj_get(r, 10);
			s.obj_redraw = (long)cnc_bullet_obj_get(r, 11);
		}
		s.house_gps = cnc_bullet_house_is_gps(rh);
		s.house_visionary = cnc_bullet_house_is_visionary(rh);
		s.house_human = cnc_bullet_house_is_human(rh);
		s.house_type = cnc_bullet_house_type(rh);
		s.frame = cnc_bullet_frame();
		s.game_active = cnc_bullet_game_active();
		s.scenario_init = cnc_bullet_scenario_init();
		s.pool_alloc = cnc_bullet_pool_allocate_calls();
		s.pool_free = cnc_bullet_pool_free_calls();
		s.pool_freeall = cnc_bullet_pool_free_all_calls();
		s.anim_alloc = cnc_bullet_anim_allocate_calls();
		s.anim_free = cnc_bullet_anim_free_calls();
		s.random_calls = cnc_bullet_random_pick_calls();
		s.glyphx_calls = cnc_bullet_glyphx_calls();
		s.shorten_calls = cnc_bullet_shorten_calls();
		s.expl_calls = (long)cnc_bullet_explosion_get(0);
		s.expl_coord = (long)cnc_bullet_explosion_get(1);
		s.expl_strength = (long)cnc_bullet_explosion_get(2);
		s.expl_warhead = (long)cnc_bullet_explosion_get(3);
		s.expl_source_is = cnc_bullet_explosion_source_is(rpay);
		s.draw_calls = (long)cnc_bullet_draw_get(0);
		s.draw_x = (long)cnc_bullet_draw_get(1);
		s.draw_y = (long)cnc_bullet_draw_get(2);
		s.draw_num = (long)cnc_bullet_draw_get(3);
		s.draw_window = (long)cnc_bullet_draw_get(4);
		s.draw_flags = (long)cnc_bullet_draw_get(5);
		s.draw_shape = (long)cnc_bullet_draw_get(6);
		s.draw_fading_kind = (long)cnc_bullet_draw_fading_kind();
		s.draw_ghost_kind = (long)cnc_bullet_draw_ghost_kind();
		s.draw_obj_is = cnc_bullet_draw_obj_is((ObjectClass *)r);
		for (int f = 0; f <= 20; f++) {
			long v = (long)cnc_bullet_map_get(f);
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
			}
		}
		s.map_remove_obj_is = cnc_bullet_map_remove_obj_is((ObjectClass *)r);
		s.map_submit_obj_is = cnc_bullet_map_submit_obj_is((ObjectClass *)r);
		s.logic_count = cnc_bullet_logic_count();
		s.logic_submit = cnc_bullet_logic_submit_calls();
		s.logic_delete = cnc_bullet_logic_delete_calls();
		s.atom_calls = (long)cnc_bullet_do_atom_get(0);
		s.atom_house = (long)cnc_bullet_do_atom_get(1);
		s.atom_cell = (long)cnc_bullet_do_atom_get(2);
		s.anim_count = cnc_bullet_anim_count();
		if (rdog) {
			s.dog_unlimbo_calls = (long)cnc_bullet_infantry_get(rdog, 0);
			s.dog_last_coord = (long)cnc_bullet_infantry_get(rdog, 1);
			s.dog_last_dir = (long)cnc_bullet_infantry_get(rdog, 2);
			s.dog_do_calls = (long)cnc_bullet_infantry_get(rdog, 3);
			s.dog_last_do = (long)cnc_bullet_infantry_get(rdog, 4);
			s.dog_select_calls = (long)cnc_bullet_infantry_get(rdog, 5);
			s.dog_mark_calls = (long)cnc_bullet_infantry_get(rdog, 6);
			s.dog_deleted = (long)cnc_bullet_infantry_get(rdog, 7);
		} else {
			s.dog_unlimbo_calls = s.dog_last_coord = s.dog_last_dir = s.dog_do_calls = -999;
			s.dog_last_do = s.dog_select_calls = s.dog_mark_calls = s.dog_deleted = -999;
		}
		if (rpay) {
			s.pay_takedmg_calls = cnc_bullet_techno_take_damage_calls(rpay);
			s.pay_last_damage = cnc_bullet_techno_last_damage(rpay);
			s.pay_strength = cnc_bullet_techno_strength(rpay);
		} else {
			s.pay_takedmg_calls = s.pay_last_damage = s.pay_strength = -999;
		}
		void *rt = cnc_bullet_type_slot(bullet_type_id);
		s.type_type = (long)cnc_bullet_type_get_field(rt, TF_TYPE);
		s.type_rot = (long)cnc_bullet_type_get_field(rt, TF_ROT);
		s.type_arming = (long)cnc_bullet_type_get_field(rt, TF_ARMING);
		s.type_tumble = (long)cnc_bullet_type_get_field(rt, TF_TUMBLE);
		return(s);
	}

	void snap(char const *where) {
		Snapshot cs = snap_c();
		Snapshot rs = snap_r();
		compare_field(cs.alive, rs.alive, where, "alive");
		compare_field(cs.coord, rs.coord, where, "coord");
		compare_field(cs.height, rs.height, where, "height");
		compare_field(cs.strength, rs.strength, where, "strength");
		compare_field(cs.active, rs.active, where, "active");
		compare_field(cs.rtti, rs.rtti, where, "rtti");
		compare_field(cs.id, rs.id, where, "id");
		compare_field(cs.pool_id, rs.pool_id, where, "pool_id");
		compare_field(cs.tarcom, rs.tarcom, where, "tarcom");
		compare_field(cs.maxspeed, rs.maxspeed, where, "maxspeed");
		compare_field(cs.warhead, rs.warhead, where, "warhead");
		compare_field(cs.payback_is, rs.payback_is, where, "payback_is");
		compare_field(cs.facing_cur, rs.facing_cur, where, "facing_cur");
		compare_field(cs.facing_des, rs.facing_des, where, "facing_des");
		compare_field(cs.inacc, rs.inacc, where, "inacc");
		compare_field(cs.toanim, rs.toanim, where, "toanim");
		compare_field(cs.locked, rs.locked, where, "locked");
		compare_field(cs.is_down, rs.is_down, where, "is_down");
		compare_field(cs.in_limbo, rs.in_limbo, where, "in_limbo");
		compare_field(cs.is_falling, rs.is_falling, where, "is_falling");
		compare_field(cs.riser, rs.riser, where, "riser");
		compare_field(cs.fuse_timer, rs.fuse_timer, where, "fuse_timer");
		compare_field(cs.fuse_arming, rs.fuse_arming, where, "fuse_arming");
		compare_field(cs.fuse_headto, rs.fuse_headto, where, "fuse_headto");
		compare_field(cs.fuse_prox, rs.fuse_prox, where, "fuse_prox");
		compare_field(cs.fly_speed, rs.fly_speed, where, "fly_speed");
		compare_field(cs.fly_accum, rs.fly_accum, where, "fly_accum");
		compare_field(cs.btype, rs.btype, where, "btype");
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
		compare_field(cs.house_gps, rs.house_gps, where, "house_gps");
		compare_field(cs.house_visionary, rs.house_visionary, where, "house_visionary");
		compare_field(cs.house_human, rs.house_human, where, "house_human");
		compare_field(cs.house_type, rs.house_type, where, "house_type");
		compare_field(cs.frame, rs.frame, where, "frame");
		compare_field(cs.game_active, rs.game_active, where, "game_active");
		compare_field(cs.scenario_init, rs.scenario_init, where, "scenario_init");
		compare_field(cs.pool_alloc, rs.pool_alloc, where, "pool_alloc");
		compare_field(cs.pool_free, rs.pool_free, where, "pool_free");
		compare_field(cs.pool_freeall, rs.pool_freeall, where, "pool_freeall");
		compare_field(cs.anim_alloc, rs.anim_alloc, where, "anim_alloc");
		compare_field(cs.anim_free, rs.anim_free, where, "anim_free");
		compare_field(cs.random_calls, rs.random_calls, where, "random_calls");
		compare_field(cs.glyphx_calls, rs.glyphx_calls, where, "glyphx_calls");
		compare_field(cs.shorten_calls, rs.shorten_calls, where, "shorten_calls");
		compare_field(cs.expl_calls, rs.expl_calls, where, "expl_calls");
		compare_field(cs.expl_coord, rs.expl_coord, where, "expl_coord");
		compare_field(cs.expl_strength, rs.expl_strength, where, "expl_strength");
		compare_field(cs.expl_warhead, rs.expl_warhead, where, "expl_warhead");
		compare_field(cs.expl_source_is, rs.expl_source_is, where, "expl_source_is");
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
		compare_field(cs.logic_count, rs.logic_count, where, "logic_count");
		compare_field(cs.logic_submit, rs.logic_submit, where, "logic_submit");
		compare_field(cs.logic_delete, rs.logic_delete, where, "logic_delete");
		compare_field(cs.atom_calls, rs.atom_calls, where, "atom_calls");
		compare_field(cs.atom_house, rs.atom_house, where, "atom_house");
		compare_field(cs.atom_cell, rs.atom_cell, where, "atom_cell");
		compare_field(cs.anim_count, rs.anim_count, where, "anim_count");
		compare_field(cs.dog_unlimbo_calls, rs.dog_unlimbo_calls, where, "dog_unlimbo_calls");
		compare_field(cs.dog_last_coord, rs.dog_last_coord, where, "dog_last_coord");
		compare_field(cs.dog_last_dir, rs.dog_last_dir, where, "dog_last_dir");
		compare_field(cs.dog_do_calls, rs.dog_do_calls, where, "dog_do_calls");
		compare_field(cs.dog_last_do, rs.dog_last_do, where, "dog_last_do");
		compare_field(cs.dog_select_calls, rs.dog_select_calls, where, "dog_select_calls");
		compare_field(cs.dog_mark_calls, rs.dog_mark_calls, where, "dog_mark_calls");
		compare_field(cs.dog_deleted, rs.dog_deleted, where, "dog_deleted");
		compare_field(cs.pay_takedmg_calls, rs.pay_takedmg_calls, where, "pay_takedmg_calls");
		compare_field(cs.pay_last_damage, rs.pay_last_damage, where, "pay_last_damage");
		compare_field(cs.pay_strength, rs.pay_strength, where, "pay_strength");
		compare_field(cs.type_type, rs.type_type, where, "type_type");
		compare_field(cs.type_rot, rs.type_rot, where, "type_rot");
		compare_field(cs.type_arming, rs.type_arming, where, "type_arming");
		compare_field(cs.type_tumble, rs.type_tumble, where, "type_tumble");
		/* Anim pool per-slot comparison. */
		{
			int n = cs.anim_count < rs.anim_count ? (int)cs.anim_count : (int)rs.anim_count;
			for (int i = 0; i < n; i++) {
				AnimClass *ca = Anims.Ptr(i);
				char buf[64];
				std::snprintf(buf, sizeof(buf), "anim%d_type", i);
				compare_field(ca ? (long)ca->Type : -1, (long)cnc_bullet_anim_get(i, 0), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_coord", i);
				compare_field(ca ? (long)ca->Coord : -1, (long)cnc_bullet_anim_get(i, 1), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_owner", i);
				compare_field(ca ? (long)ca->OwnerHouse : -1, (long)cnc_bullet_anim_get(i, 2), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_sorttarget", i);
				compare_field(ca ? (long)ca->SortTarget : -1, (long)cnc_bullet_anim_get(i, 3), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_deleted", i);
				compare_field(ca ? (long)ca->DeletedCount : -1, (long)cnc_bullet_anim_get(i, 4), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_sortabove", i);
				compare_field(ca ? (long)ca->SortAboveCalls : -1, (long)cnc_bullet_anim_get(i, 5), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_attach", i);
				compare_field(ca ? (long)ca->AttachCalls : -1, (long)cnc_bullet_anim_get(i, 6), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_setowner", i);
				compare_field(ca ? (long)ca->SetOwnerCalls : -1, (long)cnc_bullet_anim_get(i, 7), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_lastowner", i);
				compare_field(ca ? (long)ca->LastSetOwner : -1, (long)cnc_bullet_anim_get(i, 8), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_loops", i);
				compare_field(ca ? (long)ca->Loops : -1, (long)cnc_bullet_anim_get(i, 9), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_active", i);
				compare_field(ca ? (long)(ca->IsActive ? 1 : 0) : -1, (long)cnc_bullet_anim_get(i, 10), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_attached_is", i);
				compare_field(ca ? ((ca->AttachedObject == (ObjectClass *)c) ? 1 : 0) : -1,
				              (long)cnc_bullet_anim_attached_is(i, (ObjectClass *)r), where, buf);
				std::snprintf(buf, sizeof(buf), "anim%d_lastsort", i);
				compare_field(ca ? (long)ca->LastSortTarget : -1, (long)cnc_bullet_anim_last_sort_target(i), where, buf);
			}
		}
		index++;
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
	cnc_bullet_cell_set(cell, overlay, land, override_land, visible, bridge, building, (TechnoClass *)rtech);
}

void reset_globals() {
	set_frame_both(0);
	set_game_active_both(0);
	ScenarioInit = 0;
	cnc_bullet_set_explosion_victim(NULL);
	BulletStub_SetExplosionVictim(NULL);
	cnc_bullet_set_combat_anim(-1);
	BulletStub_SetCombatAnim(-1);
	Stub_ResetRegistry();
	cnc_bullet_reset_registry();
	Rule.HomingScatter = 0;
	Rule.BallisticScatter = 0;
	Rule.Gravity = 0;
	cnc_bullet_set_rule(0, 0, 0);
	Session.Type = GAME_NORMAL;
	cnc_bullet_set_session_type(GAME_NORMAL);
	PlayerPtr = NULL;
	cnc_bullet_set_player_ptr(NULL);
	Map.NearbyResult = 0;
	cnc_bullet_set_nearby_result(0);
	Map.RadarActive = false;
	cnc_bullet_set_radar_active(0);
	Map.CoordToPixelResult = true;
	Map.PixelX = 0;
	Map.PixelY = 0;
	cnc_bullet_set_coord_to_pixel(1, 0, 0);
	Map.ClosestResult = 0;
	cnc_bullet_set_closest_result(0);
	Map.LastRemoveLayer = LAYER_NONE;
	Map.LastSubmitLayer = LAYER_NONE;
	cnc_bullet_map_set_last_layers(LAYER_NONE);
	Logic.CountVal = 0;
	for (int i = 0; i < 64; i++) Logic.Items[i] = NULL;
	cnc_bullet_logic_clear();
}

void do_frames(Pair &p, int n, char const *where, bool snap_each) {
	for (int i = 0; i < n; i++) {
		set_frame_both(Frame + 1);
		if (p.c) p.c->AI();
		if (p.r) cnc_bullet_ai(p.r);
		if (snap_each) p.snap(where);
	}
	if (!snap_each) p.snap(where);
}

void do_ai_once(Pair &p, char const *where) {
	if (p.c) p.c->AI();
	if (p.r) cnc_bullet_ai(p.r);
	p.snap(where);
}

void do_unlimbo(Pair &p, unsigned coord, int dir, char const *where) {
	long cr = p.c ? (p.c->Unlimbo((COORDINATE)coord, (DirType)dir) ? 1 : 0) : -1;
	long rr = p.r ? (long)cnc_bullet_unlimbo(p.r, coord, dir) : -1;
	p.answer(cr, rr, where);
	p.snap(where);
}

void do_mark(Pair &p, int mark, char const *where) {
	long cr = p.c ? (p.c->Mark((MarkType)mark) ? 1 : 0) : -1;
	long rr = p.r ? (long)cnc_bullet_mark(p.r, mark) : -1;
	p.answer(cr, rr, where);
	p.snap(where);
}

void do_draw(Pair &p, int x, int y, int window, char const *where) {
	if (p.c) p.c->Draw_It(x, y, (WindowNumberType)window);
	if (p.r) cnc_bullet_draw_it(p.r, x, y, window);
	p.snap(where);
}

void do_explode(Pair &p, int forced, char const *where) {
	if (p.c) p.c->Bullet_Explodes(forced != 0);
	if (p.r) cnc_bullet_bullet_explodes(p.r, forced);
	p.snap(where);
}

void do_detach(Pair &p, int target, int all, char const *where) {
	if (p.c) p.c->Detach((TARGET)target, all != 0);
	if (p.r) cnc_bullet_detach(p.r, target, all);
	p.snap(where);
}

void do_forced(Pair &p, char const *where) {
	unsigned cc = 0xDEADBEEF;
	unsigned rc = 0xDEADBEEF;
	long cr = p.c ? (p.c->Is_Forced_To_Explode(cc) ? 1 : 0) : -1;
	long rr = p.r ? (long)cnc_bullet_is_forced_to_explode(p.r, &rc) : -1;
	p.answer(cr, rr, where);
	check_eq((long)cc, (long)rc, where);
	p.snap(where);
}

void do_occupy(Pair &p, int a0, char const *where) {
	short const *cl = p.c ? p.c->Occupy_List(a0 != 0) : NULL;
	void *rl = p.r ? cnc_bullet_occupy_list(p.r, a0) : NULL;
	short const *rlist = (short const *)rl;
	int i = 0;
	for (;;) {
		long cv = cl ? (long)cl[i] : -777;
		long rv = rlist ? (long)rlist[i] : -777;
		check_eq(cv, rv, where);
		if (cv == REFRESH_EOL || rv == REFRESH_EOL) break;
		i++;
		if (i > 64) break;
	}
	p.snap(where);
}

void do_shape(Pair &p, char const *where) {
	long cr = p.c ? (long)p.c->Shape_Number() : -1;
	long rr = p.r ? (long)cnc_bullet_shape_number(p.r) : -1;
	p.answer(cr, rr, where);
	p.snap(where);
}

void do_coords(Pair &p, char const *where) {
	long cr = p.c ? (long)p.c->Target_Coord() : -1;
	long rr = p.r ? (long)cnc_bullet_target_coord(p.r) : -1;
	p.answer(cr, rr, where);
	long cr2 = p.c ? (long)p.c->Sort_Y() : -1;
	long rr2 = p.r ? (long)cnc_bullet_sort_y(p.r) : -1;
	p.answer(cr2, rr2, where);
	long cr3 = p.c ? (long)p.c->In_Which_Layer() : -1;
	long rr3 = p.r ? (long)cnc_bullet_in_which_layer(p.r) : -1;
	p.answer(cr3, rr3, where);
	p.snap(where);
}

COORDINATE xy_coord(unsigned x, unsigned y) {
	return(XY_Coord((LEPTON)x, (LEPTON)y));
}

} // namespace

int main() {
	std::printf("==> construction state\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		int tgt = Build_Target(RTTI_CELL, 0x1234);
		p.make_bullet(BULLET_CANNON, tgt, 100, WARHEAD_AP, 40);
		p.snap("constructed");
	}

	std::printf("==> Occupy_List variants\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		ts.is_gigundo = 1;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		do_occupy(p, 0, "gigundo occupy");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		p.c->Height = 0;
		cnc_bullet_set_height(p.r, 0);
		do_occupy(p, 0, "ground occupy spillage 10");
		p.c->Height = 300;
		cnc_bullet_set_height(p.r, 300);
		do_occupy(p, 0, "flying occupy merged spillage");
	}

	std::printf("==> Mark gates\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		p.c->IsDown = 1;
		cnc_bullet_set_is_down(p.r, 1);
		do_mark(p, MARK_CHANGE, "mark change down visible type");
		p.c->IsToDisplay = 0;
		ts.is_invisible = 1;
		apply_type_both(BULLET_CANNON, ts);
		p.c->IsToDisplay = 0;
		do_mark(p, MARK_CHANGE_REDRAW, "mark redraw invisible type no refresh");
		p.c->IsDown = 0;
		cnc_bullet_set_is_down(p.r, 0);
		do_mark(p, MARK_CHANGE, "mark change not down fails");
	}

	std::printf("==> Shape_Number and Draw_It\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		ts.is_faceless = 0;
		ts.tumble = 0;
		apply_type_both(BULLET_CANNON, ts);
		for (int i = 0; i < 32; i++) {
			UnitClass::BodyShape[i] = (short)(i * 3 + 1);
			cnc_bullet_set_body_shape(i, i * 3 + 1);
		}
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->PrimaryFacing.Set((DirType)64);
		cnc_bullet_set_primary_facing(p.r, 64);
		do_shape(p, "shape from body table east");
		ts.is_faceless = 1;
		ts.tumble = 7;
		apply_type_both(BULLET_CANNON, ts);
		set_frame_both(23);
		do_shape(p, "shape faceless plus tumble 23%7");
		/* Draw: null image bails. */
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw null image");
		p.c->StubTypeObj.ImageData = (void const *)(uintptr_t)0xB000;
		cnc_bullet_set_image_data(p.r, 0xB000);
		ts.is_faceless = 0;
		ts.tumble = 0;
		ts.is_shadow = 0;
		ts.is_trans = 0;
		ts.is_subsurf = 0;
		apply_type_both(BULLET_CANNON, ts);
		p.c->Height = 0;
		cnc_bullet_set_height(p.r, 0);
		do_draw(p, 10, 20, WINDOW_TACTICAL, "draw plain");
		ts.is_trans = 1;
		apply_type_both(BULLET_CANNON, ts);
		do_draw(p, 11, 21, WINDOW_TACTICAL, "draw translucent ghost");
		ts.is_subsurf = 1;
		apply_type_both(BULLET_CANNON, ts);
		p.c->Height = 100;
		cnc_bullet_set_height(p.r, 100);
		ts.is_shadow = 1;
		apply_type_both(BULLET_CANNON, ts);
		do_draw(p, 12, 22, WINDOW_TACTICAL, "draw shadow subsurface");
		ts.is_para = 1;
		apply_type_both(BULLET_CANNON, ts);
		{
			AnimTypeClass *ats = BulletStub_AnimTypeSlot(ANIM_PARA_BOMB);
			ats->ImageData = (void const *)(uintptr_t)0xB100;
			cnc_bullet_anim_type_set_image(cnc_bullet_anim_type_slot(ANIM_PARA_BOMB), 0xB100);
		}
		do_draw(p, 13, 23, WINDOW_TACTICAL, "draw parachuted shadow");
		ts.is_invisible = 1;
		apply_type_both(BULLET_CANNON, ts);
		do_draw(p, 14, 24, WINDOW_TACTICAL, "draw invisible bails");
	}

	std::printf("==> Target_Coord / Sort_Y / In_Which_Layer\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_TORPEDO;
		apply_type_both(BULLET_TORPEDO, ts);
		Pair p(BULLET_TORPEDO);
		p.make_bullet(BULLET_TORPEDO, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		p.c->Height = 256;
		cnc_bullet_set_height(p.r, 256);
		do_coords(p, "coords at flight level");
		ts.is_subsurf = 1;
		apply_type_both(BULLET_TORPEDO, ts);
		do_coords(p, "subsurface layer");
		p.c->Height = 10;
		cnc_bullet_set_height(p.r, 10);
		do_coords(p, "subsurface low still surface");
	}

	std::printf("==> Is_Forced_To_Explode\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		unsigned coord = xy_coord(0x1080, 0x2080);
		p.c->Coord = coord;
		cnc_bullet_set_coord(p.r, coord);
		int cell = (int)Coord_Cell(coord);
		set_cell_both(cell, OVERLAY_BRICK_WALL, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		{
			OverlayTypeClass *os = BulletStub_OverlaySlot(OVERLAY_BRICK_WALL);
			os->IsHigh = 1;
			cnc_bullet_overlay_set(cnc_bullet_overlay_slot(OVERLAY_BRICK_WALL), 1, OVERLAY_BRICK_WALL);
		}
		do_forced(p, "wall high forces explode");
		ts.is_high = 1;
		apply_type_both(BULLET_CANNON, ts);
		do_forced(p, "high bullet ignores wall");
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		do_forced(p, "clear cell no force");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_TORPEDO;
		ts.is_subsurf = 1;
		apply_type_both(BULLET_TORPEDO, ts);
		Pair p(BULLET_TORPEDO);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_bullet(BULLET_TORPEDO, 0, 100, WARHEAD_AP, 40);
		unsigned coord = xy_coord(0x1080, 0x2080);
		p.c->Coord = coord;
		cnc_bullet_set_coord(p.r, coord);
		int cell = (int)Coord_Cell(coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_WATER, LAND_NONE, 1, 0, 0, NULL, NULL);
		do_forced(p, "torpedo in water no force");
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		do_forced(p, "torpedo on land forces");
		/* Water with the payback techno at the center: no force. */
		set_cell_both(cell, OVERLAY_NONE, LAND_WATER, LAND_NONE, 1, 0, 0, p.cpay, p.rpay);
		do_forced(p, "torpedo water payback techno no force");
		/* Land force with bridge + techno: coord snaps via techno target. */
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 1, 0, p.cpay, p.rpay);
		do_forced(p, "torpedo land bridge snaps to techno");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_AAMISSILE;
		ts.is_aa = 1;
		apply_type_both(BULLET_AAMISSILE, ts);
		Pair p(BULLET_AAMISSILE);
		p.make_payback_aircraft(9, xy_coord(0x1090, 0x2090), 300, 100, LAYER_TOP);
		int tgt = Build_Target(RTTI_AIRCRAFT, 9);
		p.make_bullet(BULLET_AAMISSILE, tgt, 100, WARHEAD_AP, 40);
		unsigned coord = xy_coord(0x1080, 0x2080);
		p.c->Coord = coord;
		cnc_bullet_set_coord(p.r, coord);
		do_forced(p, "AA near aircraft forces");
		p.cair->Coord = xy_coord(0x8080, 0x8080);
		cnc_bullet_techno_set_coord((TechnoClass *)p.rair, xy_coord(0x8080, 0x8080));
		do_forced(p, "AA far aircraft no force");
	}

	std::printf("==> Unlimbo launch setup\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		ts.rot = 0;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		unsigned tcoord = xy_coord(0x2080, 0x3080);
		int tgt = cnc_bullet_as_target_coord(tcoord);
		/* Register a cell target resolves via As_Coord cell branch both sides. */
		p.make_bullet(BULLET_CANNON, tgt, 100, WARHEAD_AP, 40);
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		Rule.HomingScatter = 0x100;
		Rule.BallisticScatter = 0x80;
		cnc_bullet_set_rule(0x100, 0x80, 5);
		unsigned start = xy_coord(0x1080, 0x1080);
		do_unlimbo(p, start, DIR_E, "unlimbo plain homing-off direction to target");
		p.snap("after unlimbo plain");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		ts.is_arcing = 1;
		ts.rot = 5;
		ts.arming = 3;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		unsigned tcoord = xy_coord(0x4080, 0x4080);
		int tgt = cnc_bullet_as_target_coord(tcoord);
		p.make_bullet(BULLET_CANNON, tgt, 100, WARHEAD_AP, 40);
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		Rule.Gravity = 7;
		Rule.BallisticScatter = 0x80;
		Rule.HomingScatter = 0x100;
		cnc_bullet_set_rule(0x100, 0x80, 7);
		p.c->IsInaccurate = 1;
		cnc_bullet_set_is_inaccurate(p.r, 1);
		do_unlimbo(p, xy_coord(0x1080, 0x1080), DIR_N, "unlimbo arcing inaccurate scatter");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_PARACHUTE;
		ts.is_dropping = 1;
		ts.is_para = 1;
		ts.is_high = 1;
		apply_type_both(BULLET_PARACHUTE, ts);
		Pair p(BULLET_PARACHUTE);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		unsigned tcoord = xy_coord(0x2080, 0x3080);
		int tgt = cnc_bullet_as_target_coord(tcoord);
		p.make_bullet(BULLET_PARACHUTE, tgt, 100, WARHEAD_AP, 40);
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		do_unlimbo(p, xy_coord(0x1080, 0x1080), DIR_S, "unlimbo dropping parachuted spawns anim");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		ts.is_invisible = 1;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		unsigned tcoord = xy_coord(0x2080, 0x3080);
		int tgt = cnc_bullet_as_target_coord(tcoord);
		p.make_bullet(BULLET_CANNON, tgt, 100, WARHEAD_AP, 255);
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		do_unlimbo(p, xy_coord(0x1080, 0x1080), DIR_E, "unlimbo lightspeed invisible teleports");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(0);
		do_unlimbo(p, xy_coord(0x1080, 0x1080), DIR_E, "unlimbo game inactive fails");
	}

	std::printf("==> Detach\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_DOG;
		apply_type_both(BULLET_DOG, ts);
		Pair p(BULLET_DOG);
		p.make_payback_infantry(11, xy_coord(0x3080, 0x4080), 0, 100, 1, SPEED_FOOT, DIR_E, 1);
		int dogtgt = Build_Target(RTTI_INFANTRY, 11);
		int mytgt = Build_Target(RTTI_INFANTRY, 12);
		p.make_bullet(BULLET_DOG, mytgt, 100, WARHEAD_AP, 40);
		do_detach(p, dogtgt, 1, "detach dog payback keeps dog");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_DOG;
		apply_type_both(BULLET_DOG, ts);
		Pair p(BULLET_DOG);
		p.make_payback_infantry(11, xy_coord(0x3080, 0x4080), 0, 100, 0, SPEED_FOOT, DIR_E, 1);
		int dogtgt = Build_Target(RTTI_INFANTRY, 11);
		int mytgt = Build_Target(RTTI_INFANTRY, 12);
		p.make_bullet(BULLET_DOG, mytgt, 100, WARHEAD_AP, 40);
		do_detach(p, dogtgt, 1, "detach non-dog payback clears");
		do_detach(p, mytgt, 1, "detach tarcom all clears");
		do_detach(p, mytgt, 0, "detach tarcom not-all keeps");
	}

	std::printf("==> AI flight\n");
	{
		/* Inactive bullet: Object AI falling only, then early return. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->IsActive = 0;
		cnc_bullet_set_active(p.r, 0);
		p.c->IsFalling = 1;
		cnc_bullet_set_is_falling(p.r, 1);
		p.c->Height = 5;
		cnc_bullet_set_height(p.r, 5);
		p.c->Riser = -10;
		cnc_bullet_set_riser(p.r, -10);
		Rule.Gravity = 3;
		cnc_bullet_set_rule(0, 0, 3);
		do_ai_once(p, "inactive falling lands via object AI");
	}
	{
		/* Arcing flight: falls, then forced explosion on landing. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_LOBBED;
		ts.is_arcing = 1;
		apply_type_both(BULLET_LOBBED, ts);
		Pair p(BULLET_LOBBED);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_bullet(BULLET_LOBBED, 0, 50, WARHEAD_HE, 40);
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		Rule.Gravity = 50;
		cnc_bullet_set_rule(0, 0, 50);
		int celltgt = cnc_bullet_as_target_coord(xy_coord(0x8080, 0x8080));
		p.c->TarCom = (TARGET)celltgt;
		cnc_bullet_assign_target(p.r, celltgt);
		do_unlimbo(p, xy_coord(0x1080, 0x2080), DIR_N, "arcing unlimbo");
		BulletStub_SetCombatAnim(ANIM_NONE);
		cnc_bullet_set_combat_anim(ANIM_NONE);
		do_frames(p, 300, "arcing flight to landing explode", false);
	}
	{
		/* Homing facing on odd frames + rotation adjust. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_HEAT_SEEKER;
		ts.rot = 10;
		apply_type_both(BULLET_HEAT_SEEKER, ts);
		Pair p(BULLET_HEAT_SEEKER);
		p.make_payback_aircraft(9, xy_coord(0x4080, 0x1080), 300, 100, LAYER_TOP);
		int tgt = Build_Target(RTTI_AIRCRAFT, 9);
		p.make_bullet(BULLET_HEAT_SEEKER, tgt, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		/* Arm fuse + fly speed through Unlimbo with a far cell target. */
		int celltgt = cnc_bullet_as_target_coord(xy_coord(0x8080, 0x8080));
		p.c->TarCom = (TARGET)celltgt;
		cnc_bullet_assign_target(p.r, celltgt);
		do_unlimbo(p, xy_coord(0x1080, 0x2080), DIR_N, "homing unlimbo arms fuse");
		p.c->TarCom = (TARGET)tgt;
		cnc_bullet_assign_target(p.r, tgt);
		p.snap("homing retargeted to aircraft");
		set_frame_both(1);
		do_ai_once(p, "homing odd frame sets desired");
		set_frame_both(2);
		do_ai_once(p, "homing even frame keeps desired");
		set_frame_both(3);
		do_ai_once(p, "homing odd frame rotates");
	}
	{
		/* Flame-equipped puffs alternate FB1 vs smoke by graphic name. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		ts.is_flame = 1;
		ts.graphic = "FB1";
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		int celltgt = cnc_bullet_as_target_coord(xy_coord(0x8080, 0x8080));
		p.c->TarCom = (TARGET)celltgt;
		cnc_bullet_assign_target(p.r, celltgt);
		do_unlimbo(p, xy_coord(0x1080, 0x2080), DIR_N, "flame unlimbo arms fuse");
		set_frame_both(0);
		do_ai_once(p, "flame frame1 toggles no anim");
		do_ai_once(p, "flame frame2 creates FB1 fade anim");
		ts.graphic = "XX1";
		apply_type_both(BULLET_CANNON, ts);
		do_ai_once(p, "flame frame3 toggles no anim");
		do_ai_once(p, "flame frame4 creates smoke puff anim");
	}
	{
		/* Degenerate strength loss while fuse burns. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		ts.is_degen = 1;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		p.c->IsInLimbo = 1;
		cnc_bullet_set_is_in_limbo(p.r, 1);
		set_game_active_both(1);
		int celltgt = cnc_bullet_as_target_coord(xy_coord(0x8080, 0x8080));
		do_unlimbo(p, xy_coord(0x1080, 0x2080), DIR_E, "degenerate unlimbo far fuse");
		do_frames(p, 3, "degenerate frames lose strength", true);
	}
	{
		/* NUKE_UP far payback deletes itself without exploding. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_NUKE_UP;
		apply_type_both(BULLET_NUKE_UP, ts);
		Pair p(BULLET_NUKE_UP);
		p.make_payback_techno(7, xy_coord(0x8080, 0x8080), 0, 100, RTTI_UNIT);
		p.make_bullet(BULLET_NUKE_UP, 0, 200, WARHEAD_NUKE, 100);
		p.c->Coord = xy_coord(0x1080, 0x1080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x1080));
		p.c->IsDown = 1;
		cnc_bullet_set_is_down(p.r, 1);
		do_ai_once(p, "nuke up far payback self-deletes");
		p.snap("nuke up after delete");
	}
	{
		/* GPS satellite reveal in Bullet_Explodes (player house, normal). */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_GPS_SATELLITE;
		apply_type_both(BULLET_GPS_SATELLITE, ts);
		Pair p(BULLET_GPS_SATELLITE);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		PlayerPtr = p.ch;
		cnc_bullet_set_player_ptr(p.rh);
		Session.Type = GAME_NORMAL;
		cnc_bullet_set_session_type(GAME_NORMAL);
		p.make_bullet(BULLET_GPS_SATELLITE, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		BulletStub_SetCombatAnim(ANIM_NONE);
		cnc_bullet_set_combat_anim(ANIM_NONE);
		do_explode(p, 0, "gps explode reveal for player house");
	}
	{
		/* GPS reveal in multiplayer requires a human payback house. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_GPS_SATELLITE;
		apply_type_both(BULLET_GPS_SATELLITE, ts);
		Pair p(BULLET_GPS_SATELLITE);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		Session.Type = GAME_GLYPHX_MULTIPLAYER;
		cnc_bullet_set_session_type(GAME_GLYPHX_MULTIPLAYER);
		p.make_bullet(BULLET_GPS_SATELLITE, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		BulletStub_SetCombatAnim(ANIM_NONE);
		cnc_bullet_set_combat_anim(ANIM_NONE);
		p.ch->IsHuman = 0;
		cnc_bullet_house_set_human(p.rh, 0);
		do_explode(p, 0, "gps mp nonhuman no reveal but flags set");
		p.ch->IsHuman = 1;
		cnc_bullet_house_set_human(p.rh, 1);
		p.ch->IsGPSActive = 0;
		p.ch->IsVisionary = 0;
		cnc_bullet_house_set_gps(p.rh, 0);
		cnc_bullet_house_set_visionary(p.rh, 0);
		Map.RadarActive = false;
		cnc_bullet_set_radar_active(0);
		do_explode(p, 0, "gps mp human reveal");
	}

	std::printf("==> Bullet_Explodes\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_bullet(BULLET_CANNON, 0, 50, WARHEAD_HE, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		BulletStub_SetCombatAnim(ANIM_VEH_HIT1);
		cnc_bullet_set_combat_anim(ANIM_VEH_HIT1);
		do_explode(p, 0, "explode ground damage and veh hit anim");
		BulletStub_SetCombatAnim(ANIM_NONE);
		cnc_bullet_set_combat_anim(ANIM_NONE);
		do_explode(p, 1, "explode no anim");
		ts.is_invisible = 1;
		apply_type_both(BULLET_CANNON, ts);
		BulletStub_SetCombatAnim(ANIM_VEH_HIT1);
		cnc_bullet_set_combat_anim(ANIM_VEH_HIT1);
		do_explode(p, 0, "explode invisible scatter");
	}
	{
		/* SAM damage path: aircraft target in top layer. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_AAMISSILE;
		apply_type_both(BULLET_AAMISSILE, ts);
		Pair p(BULLET_AAMISSILE);
		p.make_payback_aircraft(9, xy_coord(0x1090, 0x2090), 300, 100, LAYER_TOP);
		int tgt = Build_Target(RTTI_AIRCRAFT, 9);
		p.make_bullet(BULLET_AAMISSILE, tgt, 60, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		BulletStub_SetCombatAnim(ANIM_NONE);
		cnc_bullet_set_combat_anim(ANIM_NONE);
		do_explode(p, 0, "explode SAM top-layer aircraft damage");
	}
	{
		/* Water explosion suppressed near vessel center cell. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_TORPEDO;
		apply_type_both(BULLET_TORPEDO, ts);
		Pair p(BULLET_TORPEDO);
		p.make_payback_vessel(13, xy_coord(0x1080, 0x2080), 0, 100);
		int tgt = Build_Target(RTTI_VESSEL, 13);
		p.make_bullet(BULLET_TORPEDO, tgt, 50, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_WATER, LAND_NONE, 1, 0, 0, NULL, NULL);
		BulletStub_SetCombatAnim(ANIM_WATER_EXP1);
		cnc_bullet_set_combat_anim(ANIM_WATER_EXP1);
		do_explode(p, 0, "explode water near vessel becomes veh hit");
	}
	{
		/* Atom blast with exhausted anim pool: debug print + atom damage. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.make_bullet(BULLET_CANNON, 0, 50, WARHEAD_NUKE, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		for (int i = 0; i < 32; i++) {
			AnimClass *ca = new AnimClass(ANIM_FIRE_SMALL, xy_coord(0x100, 0x100));
			(void)ca;
			void *ra = cnc_bullet_anim_make(ANIM_FIRE_SMALL, xy_coord(0x100, 0x100));
			(void)ra;
		}
		p.snap("atom pool exhausted");
		BulletStub_SetCombatAnim(ANIM_ATOM_BLAST);
		cnc_bullet_set_combat_anim(ANIM_ATOM_BLAST);
		do_explode(p, 0, "explode atom pool-empty fallback damage");
	}
	{
		/* Atom blast anim created: owner set from payback house. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_payback_techno(7, xy_coord(0x3080, 0x4080), 0, 100, RTTI_UNIT);
		p.ch->Class->House = HOUSE_USSR;
		cnc_bullet_house_set_type(p.rh, HOUSE_USSR);
		p.make_bullet(BULLET_CANNON, 0, 50, WARHEAD_NUKE, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		BulletStub_SetCombatAnim(ANIM_ATOM_BLAST);
		cnc_bullet_set_combat_anim(ANIM_ATOM_BLAST);
		do_explode(p, 0, "explode atom anim owner from payback");
	}
	{
		/* Explosion victim deactivation early-returns Bullet_Explodes. */
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 50, WARHEAD_HE, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		int cell = (int)Coord_Cell(p.c->Coord);
		set_cell_both(cell, OVERLAY_NONE, LAND_CLEAR, LAND_NONE, 1, 0, 0, NULL, NULL);
		BulletStub_SetExplosionVictim((void *)p.c);
		cnc_bullet_set_explosion_victim(p.r);
		BulletStub_SetCombatAnim(ANIM_VEH_HIT1);
		cnc_bullet_set_combat_anim(ANIM_VEH_HIT1);
		do_explode(p, 0, "explode victim deactivated early return");
	}

	std::printf("==> Destructor dog payback\n");
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_DOG;
		ts.is_sentient = 1;
		apply_type_both(BULLET_DOG, ts);
		Pair p(BULLET_DOG);
		p.make_payback_infantry(11, xy_coord(0x3080, 0x4080), 0, 100, 1, SPEED_FOOT, DIR_E, 1);
		p.make_bullet(BULLET_DOG, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		p.c->IsDown = 1;
		cnc_bullet_set_is_down(p.r, 1);
		p.cdog->WasSelected = 1;
		cnc_bullet_infantry_set_was_selected(p.rdog, 1);
		set_game_active_both(1);
		Logic.Submit((ObjectClass *)p.c);
		cnc_bullet_logic_add((ObjectClass *)p.r);
		p.free_bullet();
		p.snap("dog unlimboed on bullet death, was selected");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_DOG;
		apply_type_both(BULLET_DOG, ts);
		Pair p(BULLET_DOG);
		p.make_payback_infantry(11, xy_coord(0x3080, 0x4080), 0, 100, 1, SPEED_FOOT, DIR_E, 0);
		p.make_bullet(BULLET_DOG, 0, 100, WARHEAD_AP, 40);
		p.c->Coord = xy_coord(0x1080, 0x2080);
		cnc_bullet_set_coord(p.r, xy_coord(0x1080, 0x2080));
		p.c->IsDown = 1;
		cnc_bullet_set_is_down(p.r, 1);
		set_game_active_both(1);
		Map.NearbyResult = (CELL)XY_Cell(20, 20);
		cnc_bullet_set_nearby_result((int)XY_Cell(20, 20));
		p.c->EnterCellResult = MOVE_NO;
		cnc_bullet_set_enter_cell_result(p.r, MOVE_NO);
		p.free_bullet();
		p.snap("dog deleted after failed unlimbo everywhere");
	}
	{
		reset_globals();
		TypeSpec ts;
		ts.type = BULLET_CANNON;
		apply_type_both(BULLET_CANNON, ts);
		Pair p(BULLET_CANNON);
		p.make_bullet(BULLET_CANNON, 0, 100, WARHEAD_AP, 40);
		p.snap("before init");
		BulletClass::Init();
		cnc_bullet_init();
		p.snap("after init frees pool");
		p.free_bullet();
		p.snap("after freeing init-cleared bullet");
	}

	std::printf("bullet_diff: %d checks, %d failures\n", checks, failures);
	return(failures == 0 ? 0 : 1);
}
