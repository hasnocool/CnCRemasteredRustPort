// Differential test: `BulletClass` from TIBERIANDAWN/BULLET.CPP vs the
// cpp2rust translation.
//
// The projectile: pool allocation, occupy/mark lists, AI flight
// (Altitude/Riser arcing+dropping, homing facing, Physics, fuse,
// overlay-high and anti-aircraft forced explosion, inline explosion
// damage + impact animation, Delete_This pool free), Draw_It, Unlimbo
// launch setup, Detach, As_Target, Init. Both halves run their own copy
// of the shipped unit against the same closure stub
// (`cpp/extracted/bullet_td/bulletstub.h`): shipped coord/fly/fuse/
// facing/target/object bodies over recorder fixtures, the Map/Display/
// Radar recorders, the AnimClass pool recorder and the Bullets pool.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/bullet_td cpp/harness/bullet_td_diff.cpp \
//     cpp/extracted/bullet_td/bullet_td.cpp \
//     cpp/extracted/bullet_td/bulletstub.cpp \
//     rust/target/release/libcnc_bullet_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_bullet_td_diff
//
// Delete_This notes: the TD destructor is only `if (GameActive) Limbo()`
// and operator delete sets IsActive=false, so pool-slot fields stay
// readable and comparable after an AI self-delete (no field nulling to
// normalise, unlike the RA dog-payback destructor). Cases that explode
// with GameActive=true use an invisible bullet type: the C++ Limbo's
// virtual Mark then dispatches to BulletClass::Mark, whose refresh is
// skipped for invisible types, matching the de-virtualised Rust seam.
// The Watcom vptr save/restore word in Delete_This and the VTable
// scrape in Init have no Rust analogue and are not compared.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdint.h>

#define private public
#define protected public
#include "bullet_td.h"
#undef private
#undef protected

// Restored EA base layout (`TYPE.H` AbstractTypeClass/ObjectTypeClass):
// pin the C++ offsets/sizeof the Rust parity test mirrors (Rust flattened
// structs drop the vptr word and allocate full bitfield containers, so
// Rust absolute offsets are 8 less before the first pointer-aligned
// field; see rust/cnc_bullet_td/tests/parity.rs).
#include <cstddef>
static_assert(sizeof(AbstractTypeClass) == 24, "AbstractTypeClass sizeof");
static_assert(offsetof(AbstractTypeClass, IniName) == 8, "IniName offset");
static_assert(offsetof(AbstractTypeClass, Name) == 20, "Name offset");
static_assert(sizeof(ObjectTypeClass) == 48, "ObjectTypeClass sizeof");
static_assert(offsetof(ObjectTypeClass, Armor) == 25, "Armor offset");
static_assert(offsetof(ObjectTypeClass, MaxStrength) == 26, "MaxStrength offset");
static_assert(offsetof(ObjectTypeClass, ImageData) == 32, "ImageData offset");
static_assert(offsetof(ObjectTypeClass, RadarIcon) == 40, "RadarIcon offset");
static_assert(sizeof(BulletTypeClass) == 64, "BulletTypeClass sizeof");
static_assert(offsetof(BulletTypeClass, Type) == 50, "BulletTypeClass Type offset");
static_assert(offsetof(BulletTypeClass, MaxSpeed) == 51, "MaxSpeed offset");
static_assert(offsetof(BulletTypeClass, Arming) == 56, "Arming offset");
static_assert(offsetof(BulletTypeClass, Range) == 60, "Range offset");

extern int Frame;
extern bool GameActive;
extern int ScenarioInit;
extern int ShortenCalls;

// C ABI of the Rust translation.
extern "C" {
void *cnc_bullet_td_make(int id);
void *cnc_bullet_td_make_default(void);
void cnc_bullet_td_free(void *f);
void cnc_bullet_td_init(void);
void cnc_bullet_td_ai(void *f);
int cnc_bullet_td_mark(void *f, int mark);
void *cnc_bullet_td_occupy_list(const void *f);
void cnc_bullet_td_draw_it(void *f, int x, int y, int window);
int cnc_bullet_td_unlimbo(void *f, unsigned coord, int dir);
void cnc_bullet_td_detach(void *f, int target, int all);
int cnc_bullet_td_as_target(const void *f);
int cnc_bullet_td_in_which_layer(const void *f);
int cnc_bullet_td_what_am_i(const void *f);
void cnc_bullet_td_assign_target(void *f, int target);
void *cnc_bullet_td_overlap_list(const void *f);
unsigned cnc_bullet_td_coord(const void *f);
void cnc_bullet_td_set_coord(void *f, unsigned v);
int cnc_bullet_td_height(const void *f);
void cnc_bullet_td_set_height(void *f, int v);
int cnc_bullet_td_strength(const void *f);
void cnc_bullet_td_set_strength(void *f, int v);
int cnc_bullet_td_is_active(const void *f);
void cnc_bullet_td_set_active(void *f, int v);
int cnc_bullet_td_rtti(const void *f);
int cnc_bullet_td_id(const void *f);
int cnc_bullet_td_tarcom(const void *f);
int cnc_bullet_td_altitude(const void *f);
void cnc_bullet_td_set_altitude(void *f, int v);
int cnc_bullet_td_payback_is(const void *f, void *techno);
void cnc_bullet_td_set_payback(void *f, void *techno);
int cnc_bullet_td_primary_facing_current(const void *f);
int cnc_bullet_td_primary_facing_desired(const void *f);
void cnc_bullet_td_set_primary_facing(void *f, int dir);
int cnc_bullet_td_is_inaccurate(const void *f);
void cnc_bullet_td_set_is_inaccurate(void *f, int v);
int cnc_bullet_td_is_to_animate(const void *f);
void cnc_bullet_td_set_is_to_animate(void *f, int v);
int cnc_bullet_td_is_locked(const void *f);
int cnc_bullet_td_is_down(const void *f);
void cnc_bullet_td_set_is_down(void *f, int v);
int cnc_bullet_td_is_in_limbo(const void *f);
void cnc_bullet_td_set_is_in_limbo(void *f, int v);
int cnc_bullet_td_is_falling(const void *f);
void cnc_bullet_td_set_is_falling(void *f, int v);
int cnc_bullet_td_riser(const void *f);
void cnc_bullet_td_set_riser(void *f, int v);
int cnc_bullet_td_fall_riser(const void *f);
void cnc_bullet_td_set_fall_riser(void *f, int v);
int cnc_bullet_td_fuse_timer(const void *f);
int cnc_bullet_td_fuse_arming(const void *f);
unsigned cnc_bullet_td_fuse_headto(const void *f);
int cnc_bullet_td_fuse_proximity(const void *f);
int cnc_bullet_td_fly_speed(const void *f);
int cnc_bullet_td_fly_accum(const void *f);
int cnc_bullet_td_bullet_type(const void *f);
int cnc_bullet_td_class_is_valid(const void *f);
size_t cnc_bullet_td_image_data(const void *f);
void cnc_bullet_td_set_image_data(void *f, size_t image);
int cnc_bullet_td_frame(void);
void cnc_bullet_td_set_frame(int v);
int cnc_bullet_td_game_active(void);
void cnc_bullet_td_set_game_active(int v);
int cnc_bullet_td_scenario_init(void);
void cnc_bullet_td_set_scenario_init(int v);
int cnc_bullet_td_anim_free_all(void);
int cnc_bullet_td_pool_allocate_calls(void);
int cnc_bullet_td_pool_free_calls(void);
int cnc_bullet_td_pool_free_all_calls(void);
int cnc_bullet_td_pool_id(const void *f);
int cnc_bullet_td_anim_allocate_calls(void);
int cnc_bullet_td_anim_free_calls(void);
int cnc_bullet_td_random_pick_calls(void);
void *cnc_bullet_td_house_make(int is_human, int house_type);
void cnc_bullet_td_house_free(void *h);
int cnc_bullet_td_house_is_human(const void *h);
int cnc_bullet_td_house_type(const void *h);
void cnc_bullet_td_house_set_type(void *h, int house_type);
void cnc_bullet_td_house_set_human(void *h, int v);
void *cnc_bullet_td_techno_type_make(size_t image, int sentient, int footprint);
void cnc_bullet_td_techno_type_free(void *t);
void *cnc_bullet_td_techno_make(int rtti, int id, void *house, void *ty, unsigned coord, int height, int strength);
void cnc_bullet_td_techno_free(void *o);
void cnc_bullet_td_techno_set_damage_result(void *o, int result);
int cnc_bullet_td_techno_take_damage_calls(const void *o);
int cnc_bullet_td_techno_last_damage(const void *o);
int cnc_bullet_td_techno_strength(const void *o);
void cnc_bullet_td_techno_set_coord(void *o, unsigned coord);
void cnc_bullet_td_techno_set_height(void *o, int height);
void cnc_bullet_td_techno_set_strength(void *o, int strength);
void cnc_bullet_td_techno_set_in_range_result(void *o, int v);
void cnc_bullet_td_techno_set_weapon_range(void *o, int which, int v);
long long cnc_bullet_td_techno_get(const void *o, int field);
void *cnc_bullet_td_aircraft_make(int id, void *house, void *ty, unsigned coord, int height, int strength, int layer);
void cnc_bullet_td_aircraft_free(void *o);
void *cnc_bullet_td_type_slot(int id);
void cnc_bullet_td_type_set_field(void *slot, int field, long long value);
long long cnc_bullet_td_type_get_field(const void *slot, int field);
void cnc_bullet_td_type_set_image(void *slot, size_t image);
void *cnc_bullet_td_overlay_slot(int overlay);
void cnc_bullet_td_overlay_set(void *slot, int is_high, int overlay_type);
void cnc_bullet_td_cell_set(int cell, int overlay, int land, int override_land, int visible, int bridge, int building, void *techno);
long long cnc_bullet_td_cell_get(int cell, int field);
int cnc_bullet_td_cell_techno_is(int cell, void *techno);
void cnc_bullet_td_cell_clear(int cell);
void cnc_bullet_td_set_nearby_result(int cell);
void cnc_bullet_td_set_radar_active(int v);
void cnc_bullet_td_set_coord_to_pixel(int result, int x, int y);
void cnc_bullet_td_set_closest_result(unsigned coord);
void cnc_bullet_td_map_set_last_layers(int layer);
long long cnc_bullet_td_map_get(int field);
int cnc_bullet_td_map_remove_obj_is(const void *expected);
int cnc_bullet_td_map_submit_obj_is(const void *expected);
void cnc_bullet_td_set_rule(int homing, int ballistic, int gravity);
void cnc_bullet_td_set_session_type(int t);
int cnc_bullet_td_session_type(void);
void cnc_bullet_td_set_player_ptr(void *h);
void cnc_bullet_td_register(void *obj);
void cnc_bullet_td_unregister(void *obj);
void cnc_bullet_td_reset_registry(void);
void cnc_bullet_td_set_explosion_victim(void *v);
void cnc_bullet_td_logic_clear(void);
void cnc_bullet_td_logic_add(void *obj);
int cnc_bullet_td_logic_count(void);
int cnc_bullet_td_logic_submit_calls(void);
int cnc_bullet_td_logic_delete_calls(void);
long long cnc_bullet_td_draw_get(int field);
long long cnc_bullet_td_draw_fading_kind(void);
long long cnc_bullet_td_draw_ghost_kind(void);
int cnc_bullet_td_draw_obj_is(const void *expected);
long long cnc_bullet_td_explosion_get(int field);
int cnc_bullet_td_explosion_source_is(void *expected);
int cnc_bullet_td_glyphx_calls(void);
int cnc_bullet_td_shorten_calls(void);
int cnc_bullet_td_anim_count(void);
int cnc_bullet_td_pool_count(void);
void *cnc_bullet_td_pool_ptr(int index);
void *cnc_bullet_td_anim_ptr(int index);
long long cnc_bullet_td_anim_get(int index, int field);
int cnc_bullet_td_anim_attached_is(int index, void *expected);
long long cnc_bullet_td_anim_last_sort_target(int index);
long long cnc_bullet_td_obj_get(const void *f, int field);
void cnc_bullet_td_set_enter_cell_result(void *f, int v);
void cnc_bullet_td_set_fly_speed(void *f, int v);
void cnc_bullet_td_set_fly_accum(void *f, int v);
void cnc_bullet_td_set_body_shape(int index, int v);
void *cnc_bullet_td_anim_make(int anim_type, unsigned coord);
int cnc_bullet_td_build_target(int kind, int value);
int cnc_bullet_td_as_target_cell(int cell);
unsigned cnc_bullet_td_as_coord(int target);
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

unsigned XY(unsigned x, unsigned y) { return x | (y << 16); }

void set_frame_both(long f) {
	Frame = (int)f;
	cnc_bullet_td_set_frame((int)f);
}

void set_game_active_both(int a) {
	GameActive = (a != 0);
	cnc_bullet_td_set_game_active(a);
}

/* BulletTypeClass field indices (shared with the Rust ABI). */
enum {
	TF_TYPE=0, TF_ROT=1, TF_ARMING=2, TF_RANGE=3, TF_ISHIGH=4, TF_ISARCING=5,
	TF_ISHOMING=6, TF_ISDROPPING=7, TF_ISINVISIBLE=8, TF_ISPROX=9, TF_ISFLAME=10,
	TF_ISFUELED=11, TF_ISFACELESS=12, TF_ISINACC=13, TF_ISTRANS=14, TF_ISAA=15,
	TF_MAXSPEED=16, TF_WARHEAD=17, TF_EXPLOSION=18,
	TF_ISSENTIENT=25, TF_MAXSTRENGTH=27
};

struct TypeSpec {
	int type;
	int rot;
	int arming;
	int range;
	int is_high, is_arcing, is_homing, is_dropping, is_invisible, is_prox;
	int is_flame, is_fueled, is_faceless, is_inacc, is_trans, is_aa;
	int maxspeed;
	int warhead;
	int explosion;
	int is_sentient;
	int maxstrength;
	size_t image;
	TypeSpec() : type(4), rot(0), arming(0), range(0), is_high(0), is_arcing(0),
		is_homing(0), is_dropping(0), is_invisible(0), is_prox(0), is_flame(0),
		is_fueled(0), is_faceless(0), is_inacc(0), is_trans(0), is_aa(0),
		maxspeed(40), warhead(1), explosion(-1), is_sentient(0),
		maxstrength(100), image(0x7100) {}
};

void apply_type_both(int slot_id, TypeSpec const &s) {
	BulletTypeClass *ct = BulletStub_TypeSlot(slot_id);
	void *rt = cnc_bullet_td_type_slot(slot_id);
	struct { int idx; int val; } fields[] = {
		{TF_TYPE, s.type}, {TF_ROT, s.rot}, {TF_ARMING, s.arming}, {TF_RANGE, s.range},
		{TF_ISHIGH, s.is_high}, {TF_ISARCING, s.is_arcing}, {TF_ISHOMING, s.is_homing},
		{TF_ISDROPPING, s.is_dropping}, {TF_ISINVISIBLE, s.is_invisible}, {TF_ISPROX, s.is_prox},
		{TF_ISFLAME, s.is_flame}, {TF_ISFUELED, s.is_fueled}, {TF_ISFACELESS, s.is_faceless},
		{TF_ISINACC, s.is_inacc}, {TF_ISTRANS, s.is_trans}, {TF_ISAA, s.is_aa},
		{TF_MAXSPEED, s.maxspeed}, {TF_WARHEAD, s.warhead}, {TF_EXPLOSION, s.explosion},
		{TF_ISSENTIENT, s.is_sentient},
		{TF_MAXSTRENGTH, s.maxstrength},
	};
	for (size_t i = 0; i < sizeof(fields)/sizeof(fields[0]); i++) {
		cnc_bullet_td_type_set_field(rt, fields[i].idx, fields[i].val);
	}
	ct->Type = (BulletType)s.type;
	ct->ROT = (unsigned char)s.rot;
	ct->Arming = s.arming;
	ct->Range = s.range;
	ct->IsHigh = (unsigned)s.is_high;
	ct->IsArcing = (unsigned)s.is_arcing;
	ct->IsHoming = (unsigned)s.is_homing;
	ct->IsDropping = (unsigned)s.is_dropping;
	ct->IsInvisible = (unsigned)s.is_invisible;
	ct->IsProximityArmed = (unsigned)s.is_prox;
	ct->IsFlameEquipped = (unsigned)s.is_flame;
	ct->IsFueled = (unsigned)s.is_fueled;
	ct->IsFaceless = (unsigned)s.is_faceless;
	ct->IsInaccurate = (unsigned)s.is_inacc;
	ct->IsTranslucent = (unsigned)s.is_trans;
	ct->IsAntiAircraft = (unsigned)s.is_aa;
	ct->MaxSpeed = (MPHType)s.maxspeed;
	ct->Warhead = (WarheadType)s.warhead;
	ct->Explosion = (AnimType)s.explosion;
	ct->IsSentient = (unsigned)s.is_sentient;
	ct->MaxStrength = (unsigned short)s.maxstrength;
	ct->ImageData = (void const *)s.image;
	cnc_bullet_td_type_set_image(rt, s.image);
}

struct Snapshot {
	long alive;
	long coord, height, strength, active, rtti, id, pool_id, tarcom;
	long altitude, riser, fall_riser;
	long payback_is, facing_cur, facing_des, inacc, toanim, locked;
	long is_down, in_limbo, is_falling, class_valid, btype, what_am_i, layer, image_zero;
	long fuse_timer, fuse_arming, fuse_headto, fuse_prox, fly_speed, fly_accum;
	long obj_mark, obj_limbo, obj_unlimbo, obj_detachall, obj_unselect, obj_hidden;
	long obj_percell, obj_lastpercell, obj_fireout, obj_select, obj_takedmg, obj_redraw;
	long obj_todisplay, obj_selected, obj_animattached, obj_entercell;
	long house_human, house_type;
	long frame, game_active, scenario_init;
	long pool_alloc, pool_free, pool_freeall, anim_alloc, anim_free;
	long pool_count, anim_count;
	long random_calls, glyphx_calls, shorten_calls;
	long expl_calls, expl_coord, expl_strength, expl_warhead, expl_source_is;
	long draw_calls, draw_x, draw_y, draw_num, draw_window, draw_flags, draw_shape_kind;
	long draw_fading_kind, draw_ghost_kind, draw_obj_is;
	long map_nearby_calls, map_last_nearby, map_refresh_calls, map_last_refresh;
	long map_remove_calls, map_submit_calls, map_radar_calls, map_flag_calls;
	long map_cell_calls, map_last_cell, map_sight_calls, map_closest_calls;
	long map_place, map_pick, map_ovup, map_ovdown, map_c2p_calls, map_radar_active;
	long map_remove_layer, map_submit_layer, map_flag_complete, map_remove_obj_is, map_submit_obj_is;
	long logic_count, logic_submit, logic_delete;
	long anim0_type, anim0_coord, anim0_owner, anim0_sorttarget, anim0_deleted;
	long anim0_sortabove, anim0_attach, anim0_setowner, anim0_lastsetowner, anim0_loops, anim0_active;
	long air_takedmg, air_lastdmg, air_strength;
	long pay_inrange_calls, pay_weaponrange_calls, pay_inrange_result, pay_wr0, pay_wr1;
	long type_type, type_rot, type_arming, type_range, type_maxspeed, type_warhead, type_explosion, type_maxstrength;
};

int ptr_kind_c(void const * p) {
	if (p == NULL) return(0);
	if (p == (void const *)DisplayClass::UnitShadow) return(1);
	if (p == (void const *)DisplayClass::FadingShade) return(2);
	return(3);
}

long shape_kind_c(void const * p) {
	if (p == NULL) return(0);
	if (p == (void const *)0x7100) return(1);
	return(2);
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
	AircraftClass *cair;
	void *rair;

	Pair(int type_id)
		: c(NULL), r(NULL), bullet_type_id(type_id), ch(NULL), rh(NULL), cty(NULL), rty(NULL),
		  cpay(NULL), rpay(NULL), cair(NULL), rair(NULL) {
		ch = new HouseClass();
		ch->Class = new HouseTypeClass(HOUSE_GOOD);
		ch->IsHuman = 0;
		rh = cnc_bullet_td_house_make(0, HOUSE_GOOD);
		cty = new TechnoTypeClass();
		cty->ImageData = (void const *)0x7100;
		rty = cnc_bullet_td_techno_type_make(0x7100, 0, 0);
		cpay = new TechnoClass((RTTIType)RTTI_UNIT, 7);
		cpay->House = ch;
		cpay->Type = cty;
		cpay->Coord = XY(0x4080, 0x1080);
		cpay->Height = 0;
		cpay->Strength = 100;
		cpay->IsActive = 1;
		cpay->IsRecentlyCreated = 1;
		Stub_RegisterObject((ObjectClass *)cpay);
		rpay = cnc_bullet_td_techno_make(RTTI_UNIT, 7, rh, rty, XY(0x4080, 0x1080), 0, 100);
		cnc_bullet_td_register(rpay);
		cair = new AircraftClass();
		cair->House = ch;
		cair->Type = cty;
		cair->Coord = XY(0x4080, 0x1080);
		cair->Height = 0;
		cair->Strength = 100;
		cair->IsActive = 1;
		cair->IsRecentlyCreated = 1;
		cair->ID = 9;
		cair->RTTI = RTTI_AIRCRAFT;
		cair->LayerResult = LAYER_TOP;
		Stub_RegisterObject((ObjectClass *)cair);
		rair = cnc_bullet_td_aircraft_make(9, rh, rty, XY(0x4080, 0x1080), 0, 100, LAYER_TOP);
		cnc_bullet_td_register(rair);
	}

	~Pair() {
		free_bullet();
		if (cair) { delete cair; cair = NULL; }
		if (rair) { cnc_bullet_td_aircraft_free(rair); rair = NULL; }
		if (cpay) { delete cpay; cpay = NULL; }
		if (rpay) { cnc_bullet_td_techno_free(rpay); rpay = NULL; }
		delete cty;
		cnc_bullet_td_techno_type_free(rty);
		delete ch->Class;
		delete ch;
		cnc_bullet_td_house_free(rh);
	}

	void free_bullet() {
		if (c != NULL) {
			if (c->IsActive) {
				delete c;
			}
			c = NULL;
		}
		if (r != NULL) {
			cnc_bullet_td_free(r);
			r = NULL;
		}
	}

	void make_bullet() {
		c = new BulletClass((BulletType)bullet_type_id);
		r = cnc_bullet_td_make(bullet_type_id);
	}

	void make_bullet_default() {
		c = new BulletClass();
		r = cnc_bullet_td_make_default();
	}

	void set_payback_both() {
		c->Payback = cpay;
		cnc_bullet_td_set_payback(r, rpay);
	}

	void set_coord_both(unsigned coord) {
		c->Coord = coord;
		cnc_bullet_td_set_coord(r, coord);
	}

	void set_facing_both(int dir) {
		c->PrimaryFacing.Set((DirType)dir);
		cnc_bullet_td_set_primary_facing(r, dir);
	}

	void set_in_limbo_both(int v) {
		c->IsInLimbo = (unsigned)v;
		cnc_bullet_td_set_is_in_limbo(r, v);
	}

	void set_payback_range_both(int inrange, int wr0, int wr1) {
		cpay->InRangeResult = (inrange != 0);
		cpay->WeaponRange0 = wr0;
		cpay->WeaponRange1 = wr1;
		cnc_bullet_td_techno_set_in_range_result(rpay, inrange);
		cnc_bullet_td_techno_set_weapon_range(rpay, 0, wr0);
		cnc_bullet_td_techno_set_weapon_range(rpay, 1, wr1);
	}

	void set_air_coord_both(unsigned coord) {
		cair->Coord = coord;
		cnc_bullet_td_techno_set_coord((TechnoClass *)rair, coord);
	}

	Snapshot snap_c() {
		Snapshot s;
		std::memset(&s, 0, sizeof(s));
		if (c == NULL) {
			s.alive = -777; s.coord = -777;
			return(s);
		}
		s.alive = c->IsActive ? 1 : 0;
		s.coord = (long)c->Coord;
		s.height = c->Height;
		s.strength = c->Strength;
		s.active = c->IsActive;
		s.rtti = c->RTTI;
		s.id = c->ID;
		s.pool_id = Bullets.ID(c);
		s.tarcom = c->TarCom;
		s.altitude = c->Altitude;
		s.riser = c->Riser;
		s.fall_riser = c->FallRiser;
		s.payback_is = (c->Payback == cpay) ? 1 : 0;
		s.facing_cur = c->PrimaryFacing.Current();
		s.facing_des = c->PrimaryFacing.Desired();
		s.inacc = c->IsInaccurate;
		s.toanim = c->IsToAnimate;
		s.locked = c->IsLocked;
		s.is_down = c->IsDown;
		s.in_limbo = c->IsInLimbo;
		s.is_falling = c->IsFalling;
		s.class_valid = (c->Class != NULL) ? 1 : 0;
		s.btype = c->Class ? (long)c->Class->Type : -777;
		s.what_am_i = c->What_Am_I();
		s.layer = c->In_Which_Layer();
		s.image_zero = (c->Class && c->Class->Get_Image_Data() == NULL) ? 1 : 0;
		s.fuse_timer = c->Timer;
		s.fuse_arming = c->Arming;
		s.fuse_headto = (long)c->HeadTo;
		s.fuse_prox = c->Proximity;
		s.fly_speed = c->SpeedAdd;
		s.fly_accum = (long)c->SpeedAccum;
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
		s.obj_todisplay = c->IsToDisplay;
		s.obj_selected = c->IsSelected;
		s.obj_animattached = c->IsAnimAttached;
		s.obj_entercell = c->EnterCellResult;
		s.house_human = ch->IsHuman;
		s.house_type = ch->Class->House;
		s.frame = Frame;
		s.game_active = GameActive ? 1 : 0;
		s.scenario_init = ScenarioInit;
		s.pool_alloc = Bullets.AllocateCalls;
		s.pool_free = Bullets.FreeCalls;
		s.pool_freeall = Bullets.FreeAllCalls;
		s.anim_alloc = Anims.AllocateCalls;
		s.anim_free = Anims.FreeCalls;
		s.pool_count = Bullets.Count();
		s.anim_count = Anims.Count();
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
		s.draw_shape_kind = shape_kind_c(DrawShapeLastShape);
		s.draw_fading_kind = ptr_kind_c(DrawShapeLastFading);
		s.draw_ghost_kind = ptr_kind_c(DrawShapeLastGhost);
		s.draw_obj_is = (DrawShapeLastObj == (ObjectClass const *)c) ? 1 : 0;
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
		s.map_remove_obj_is = (Map.LastRemoveObj == (ObjectClass const *)c) ? 1 : 0;
		s.map_submit_obj_is = (Map.LastSubmitObj == (ObjectClass const *)c) ? 1 : 0;
		s.logic_count = Logic.CountVal;
		s.logic_submit = Logic.SubmitCalls;
		s.logic_delete = Logic.DeleteCalls;
		AnimClass *a0 = Anims.Count() > 0 ? Anims.Ptr(0) : NULL;
		if (a0) {
			s.anim0_type = a0->Type;
			s.anim0_coord = (long)a0->Coord;
			s.anim0_owner = a0->OwnerHouse;
			s.anim0_sorttarget = a0->SortTarget;
			s.anim0_deleted = a0->DeletedCount;
			s.anim0_sortabove = a0->SortAboveCalls;
			s.anim0_attach = a0->AttachCalls;
			s.anim0_setowner = a0->SetOwnerCalls;
			s.anim0_lastsetowner = a0->LastSetOwner;
			s.anim0_loops = a0->Loops;
			s.anim0_active = a0->IsActive;
		} else {
			s.anim0_type = s.anim0_coord = s.anim0_owner = s.anim0_sorttarget = -777;
			s.anim0_deleted = s.anim0_sortabove = s.anim0_attach = s.anim0_setowner = -777;
			s.anim0_lastsetowner = s.anim0_loops = s.anim0_active = -777;
		}
		s.air_takedmg = cair->TakeDamageCalls;
		s.air_lastdmg = cair->LastDamage;
		s.air_strength = cair->Strength;
		s.pay_inrange_calls = cpay->InRangeCalls;
		s.pay_weaponrange_calls = cpay->WeaponRangeCalls;
		s.pay_inrange_result = cpay->InRangeResult ? 1 : 0;
		s.pay_wr0 = cpay->WeaponRange0;
		s.pay_wr1 = cpay->WeaponRange1;
		BulletTypeClass *ct = BulletStub_TypeSlot(bullet_type_id);
		s.type_type = ct->Type;
		s.type_rot = ct->ROT;
		s.type_arming = ct->Arming;
		s.type_range = ct->Range;
		s.type_maxspeed = ct->MaxSpeed;
		s.type_warhead = ct->Warhead;
		s.type_explosion = ct->Explosion;
		s.type_maxstrength = ct->MaxStrength;
		return(s);
	}

	Snapshot snap_r() {
		Snapshot s;
		std::memset(&s, 0, sizeof(s));
		if (r == NULL) {
			s.alive = -777; s.coord = -777;
			return(s);
		}
		s.alive = cnc_bullet_td_is_active(r);
		s.coord = (long)cnc_bullet_td_coord(r);
		s.height = cnc_bullet_td_height(r);
		s.strength = cnc_bullet_td_strength(r);
		s.active = cnc_bullet_td_is_active(r);
		s.rtti = cnc_bullet_td_rtti(r);
		s.id = cnc_bullet_td_id(r);
		s.pool_id = cnc_bullet_td_pool_id(r);
		s.tarcom = cnc_bullet_td_tarcom(r);
		s.altitude = cnc_bullet_td_altitude(r);
		s.riser = cnc_bullet_td_riser(r);
		s.fall_riser = cnc_bullet_td_fall_riser(r);
		s.payback_is = cnc_bullet_td_payback_is(r, rpay);
		s.facing_cur = cnc_bullet_td_primary_facing_current(r);
		s.facing_des = cnc_bullet_td_primary_facing_desired(r);
		s.inacc = cnc_bullet_td_is_inaccurate(r);
		s.toanim = cnc_bullet_td_is_to_animate(r);
		s.locked = cnc_bullet_td_is_locked(r);
		s.is_down = cnc_bullet_td_is_down(r);
		s.in_limbo = cnc_bullet_td_is_in_limbo(r);
		s.is_falling = cnc_bullet_td_is_falling(r);
		s.class_valid = cnc_bullet_td_class_is_valid(r);
		s.btype = s.class_valid ? cnc_bullet_td_bullet_type(r) : -777;
		s.what_am_i = cnc_bullet_td_what_am_i(r);
		s.layer = cnc_bullet_td_in_which_layer(r);
		s.image_zero = (s.class_valid && cnc_bullet_td_image_data(r) == 0) ? 1 : 0;
		s.fuse_timer = cnc_bullet_td_fuse_timer(r);
		s.fuse_arming = cnc_bullet_td_fuse_arming(r);
		s.fuse_headto = (long)cnc_bullet_td_fuse_headto(r);
		s.fuse_prox = cnc_bullet_td_fuse_proximity(r);
		s.fly_speed = cnc_bullet_td_fly_speed(r);
		s.fly_accum = cnc_bullet_td_fly_accum(r);
		s.obj_mark = (long)cnc_bullet_td_obj_get(r, 0);
		s.obj_limbo = (long)cnc_bullet_td_obj_get(r, 1);
		s.obj_unlimbo = (long)cnc_bullet_td_obj_get(r, 2);
		s.obj_detachall = (long)cnc_bullet_td_obj_get(r, 3);
		s.obj_unselect = (long)cnc_bullet_td_obj_get(r, 4);
		s.obj_hidden = (long)cnc_bullet_td_obj_get(r, 5);
		s.obj_percell = (long)cnc_bullet_td_obj_get(r, 6);
		s.obj_lastpercell = (long)cnc_bullet_td_obj_get(r, 7);
		s.obj_fireout = (long)cnc_bullet_td_obj_get(r, 8);
		s.obj_select = (long)cnc_bullet_td_obj_get(r, 9);
		s.obj_takedmg = (long)cnc_bullet_td_obj_get(r, 10);
		s.obj_redraw = (long)cnc_bullet_td_obj_get(r, 11);
		s.obj_todisplay = (long)cnc_bullet_td_obj_get(r, 12);
		s.obj_selected = (long)cnc_bullet_td_obj_get(r, 13);
		s.obj_animattached = (long)cnc_bullet_td_obj_get(r, 14);
		s.obj_entercell = (long)cnc_bullet_td_obj_get(r, 15);
		s.house_human = cnc_bullet_td_house_is_human(rh);
		s.house_type = cnc_bullet_td_house_type(rh);
		s.frame = cnc_bullet_td_frame();
		s.game_active = cnc_bullet_td_game_active();
		s.scenario_init = cnc_bullet_td_scenario_init();
		s.pool_alloc = cnc_bullet_td_pool_allocate_calls();
		s.pool_free = cnc_bullet_td_pool_free_calls();
		s.pool_freeall = cnc_bullet_td_pool_free_all_calls();
		s.anim_alloc = cnc_bullet_td_anim_allocate_calls();
		s.anim_free = cnc_bullet_td_anim_free_calls();
		s.pool_count = cnc_bullet_td_pool_count();
		s.anim_count = cnc_bullet_td_anim_count();
		s.random_calls = cnc_bullet_td_random_pick_calls();
		s.glyphx_calls = cnc_bullet_td_glyphx_calls();
		s.shorten_calls = cnc_bullet_td_shorten_calls();
		s.expl_calls = (long)cnc_bullet_td_explosion_get(0);
		s.expl_coord = (long)cnc_bullet_td_explosion_get(1);
		s.expl_strength = (long)cnc_bullet_td_explosion_get(2);
		s.expl_warhead = (long)cnc_bullet_td_explosion_get(3);
		s.expl_source_is = cnc_bullet_td_explosion_source_is(rpay);
		s.draw_calls = (long)cnc_bullet_td_draw_get(0);
		s.draw_x = (long)cnc_bullet_td_draw_get(1);
		s.draw_y = (long)cnc_bullet_td_draw_get(2);
		s.draw_num = (long)cnc_bullet_td_draw_get(3);
		s.draw_window = (long)cnc_bullet_td_draw_get(4);
		s.draw_flags = (long)cnc_bullet_td_draw_get(5);
		long shp = (long)cnc_bullet_td_draw_get(6);
		s.draw_shape_kind = (shp == 0) ? 0 : (shp == 0x7100 ? 1 : 2);
		s.draw_fading_kind = (long)cnc_bullet_td_draw_fading_kind();
		s.draw_ghost_kind = (long)cnc_bullet_td_draw_ghost_kind();
		s.draw_obj_is = cnc_bullet_td_draw_obj_is(r);
		s.map_nearby_calls = (long)cnc_bullet_td_map_get(0);
		s.map_last_nearby = (long)cnc_bullet_td_map_get(1);
		s.map_refresh_calls = (long)cnc_bullet_td_map_get(2);
		s.map_last_refresh = (long)cnc_bullet_td_map_get(3);
		s.map_remove_calls = (long)cnc_bullet_td_map_get(4);
		s.map_submit_calls = (long)cnc_bullet_td_map_get(5);
		s.map_radar_calls = (long)cnc_bullet_td_map_get(6);
		s.map_flag_calls = (long)cnc_bullet_td_map_get(7);
		s.map_cell_calls = (long)cnc_bullet_td_map_get(8);
		s.map_last_cell = (long)cnc_bullet_td_map_get(9);
		s.map_sight_calls = (long)cnc_bullet_td_map_get(10);
		s.map_closest_calls = (long)cnc_bullet_td_map_get(11);
		s.map_place = (long)cnc_bullet_td_map_get(12);
		s.map_pick = (long)cnc_bullet_td_map_get(13);
		s.map_ovup = (long)cnc_bullet_td_map_get(14);
		s.map_ovdown = (long)cnc_bullet_td_map_get(15);
		s.map_c2p_calls = (long)cnc_bullet_td_map_get(16);
		s.map_radar_active = (long)cnc_bullet_td_map_get(17);
		s.map_remove_layer = (long)cnc_bullet_td_map_get(18);
		s.map_submit_layer = (long)cnc_bullet_td_map_get(19);
		s.map_flag_complete = (long)cnc_bullet_td_map_get(20);
		s.map_remove_obj_is = cnc_bullet_td_map_remove_obj_is(r);
		s.map_submit_obj_is = cnc_bullet_td_map_submit_obj_is(r);
		s.logic_count = cnc_bullet_td_logic_count();
		s.logic_submit = cnc_bullet_td_logic_submit_calls();
		s.logic_delete = cnc_bullet_td_logic_delete_calls();
		s.anim0_type = (long)cnc_bullet_td_anim_get(0, 0);
		s.anim0_coord = (long)cnc_bullet_td_anim_get(0, 1);
		s.anim0_owner = (long)cnc_bullet_td_anim_get(0, 2);
		s.anim0_sorttarget = (long)cnc_bullet_td_anim_get(0, 3);
		s.anim0_deleted = (long)cnc_bullet_td_anim_get(0, 4);
		s.anim0_sortabove = (long)cnc_bullet_td_anim_get(0, 5);
		s.anim0_attach = (long)cnc_bullet_td_anim_get(0, 6);
		s.anim0_setowner = (long)cnc_bullet_td_anim_get(0, 7);
		s.anim0_lastsetowner = (long)cnc_bullet_td_anim_get(0, 8);
		s.anim0_loops = (long)cnc_bullet_td_anim_get(0, 9);
		s.anim0_active = (long)cnc_bullet_td_anim_get(0, 10);
		s.air_takedmg = cnc_bullet_td_techno_take_damage_calls((TechnoClass *)rair);
		s.air_lastdmg = cnc_bullet_td_techno_last_damage((TechnoClass *)rair);
		s.air_strength = cnc_bullet_td_techno_strength((TechnoClass *)rair);
		s.pay_inrange_calls = (long)cnc_bullet_td_techno_get(rpay, 0);
		s.pay_weaponrange_calls = (long)cnc_bullet_td_techno_get(rpay, 1);
		s.pay_inrange_result = (long)cnc_bullet_td_techno_get(rpay, 2);
		s.pay_wr0 = (long)cnc_bullet_td_techno_get(rpay, 3);
		s.pay_wr1 = (long)cnc_bullet_td_techno_get(rpay, 4);
		void *rt = cnc_bullet_td_type_slot(bullet_type_id);
		s.type_type = (long)cnc_bullet_td_type_get_field(rt, TF_TYPE);
		s.type_rot = (long)cnc_bullet_td_type_get_field(rt, TF_ROT);
		s.type_arming = (long)cnc_bullet_td_type_get_field(rt, TF_ARMING);
		s.type_range = (long)cnc_bullet_td_type_get_field(rt, TF_RANGE);
		s.type_maxspeed = (long)cnc_bullet_td_type_get_field(rt, TF_MAXSPEED);
		s.type_warhead = (long)cnc_bullet_td_type_get_field(rt, TF_WARHEAD);
		s.type_explosion = (long)cnc_bullet_td_type_get_field(rt, TF_EXPLOSION);
		s.type_maxstrength = (long)cnc_bullet_td_type_get_field(rt, TF_MAXSTRENGTH);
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
		compare_field(cs.altitude, rs.altitude, where, "altitude");
		compare_field(cs.riser, rs.riser, where, "riser");
		compare_field(cs.fall_riser, rs.fall_riser, where, "fall_riser");
		compare_field(cs.payback_is, rs.payback_is, where, "payback_is");
		compare_field(cs.facing_cur, rs.facing_cur, where, "facing_cur");
		compare_field(cs.facing_des, rs.facing_des, where, "facing_des");
		compare_field(cs.inacc, rs.inacc, where, "inacc");
		compare_field(cs.toanim, rs.toanim, where, "toanim");
		compare_field(cs.locked, rs.locked, where, "locked");
		compare_field(cs.is_down, rs.is_down, where, "is_down");
		compare_field(cs.in_limbo, rs.in_limbo, where, "in_limbo");
		compare_field(cs.is_falling, rs.is_falling, where, "is_falling");
		compare_field(cs.class_valid, rs.class_valid, where, "class_valid");
		compare_field(cs.btype, rs.btype, where, "btype");
		compare_field(cs.what_am_i, rs.what_am_i, where, "what_am_i");
		compare_field(cs.layer, rs.layer, where, "layer");
		compare_field(cs.image_zero, rs.image_zero, where, "image_zero");
		compare_field(cs.fuse_timer, rs.fuse_timer, where, "fuse_timer");
		compare_field(cs.fuse_arming, rs.fuse_arming, where, "fuse_arming");
		compare_field(cs.fuse_headto, rs.fuse_headto, where, "fuse_headto");
		compare_field(cs.fuse_prox, rs.fuse_prox, where, "fuse_prox");
		compare_field(cs.fly_speed, rs.fly_speed, where, "fly_speed");
		compare_field(cs.fly_accum, rs.fly_accum, where, "fly_accum");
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
		compare_field(cs.obj_todisplay, rs.obj_todisplay, where, "obj_todisplay");
		compare_field(cs.obj_selected, rs.obj_selected, where, "obj_selected");
		compare_field(cs.obj_animattached, rs.obj_animattached, where, "obj_animattached");
		compare_field(cs.obj_entercell, rs.obj_entercell, where, "obj_entercell");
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
		compare_field(cs.pool_count, rs.pool_count, where, "pool_count");
		compare_field(cs.anim_count, rs.anim_count, where, "anim_count");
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
		compare_field(cs.draw_shape_kind, rs.draw_shape_kind, where, "draw_shape_kind");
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
		compare_field(cs.anim0_type, rs.anim0_type, where, "anim0_type");
		compare_field(cs.anim0_coord, rs.anim0_coord, where, "anim0_coord");
		compare_field(cs.anim0_owner, rs.anim0_owner, where, "anim0_owner");
		compare_field(cs.anim0_sorttarget, rs.anim0_sorttarget, where, "anim0_sorttarget");
		compare_field(cs.anim0_deleted, rs.anim0_deleted, where, "anim0_deleted");
		compare_field(cs.anim0_sortabove, rs.anim0_sortabove, where, "anim0_sortabove");
		compare_field(cs.anim0_attach, rs.anim0_attach, where, "anim0_attach");
		compare_field(cs.anim0_setowner, rs.anim0_setowner, where, "anim0_setowner");
		compare_field(cs.anim0_lastsetowner, rs.anim0_lastsetowner, where, "anim0_lastsetowner");
		compare_field(cs.anim0_loops, rs.anim0_loops, where, "anim0_loops");
		compare_field(cs.anim0_active, rs.anim0_active, where, "anim0_active");
		compare_field(cs.air_takedmg, rs.air_takedmg, where, "air_takedmg");
		compare_field(cs.air_lastdmg, rs.air_lastdmg, where, "air_lastdmg");
		compare_field(cs.air_strength, rs.air_strength, where, "air_strength");
		compare_field(cs.pay_inrange_calls, rs.pay_inrange_calls, where, "pay_inrange_calls");
		compare_field(cs.pay_weaponrange_calls, rs.pay_weaponrange_calls, where, "pay_weaponrange_calls");
		compare_field(cs.pay_inrange_result, rs.pay_inrange_result, where, "pay_inrange_result");
		compare_field(cs.pay_wr0, rs.pay_wr0, where, "pay_wr0");
		compare_field(cs.pay_wr1, rs.pay_wr1, where, "pay_wr1");
		compare_field(cs.type_type, rs.type_type, where, "type_type");
		compare_field(cs.type_rot, rs.type_rot, where, "type_rot");
		compare_field(cs.type_arming, rs.type_arming, where, "type_arming");
		compare_field(cs.type_range, rs.type_range, where, "type_range");
		compare_field(cs.type_maxspeed, rs.type_maxspeed, where, "type_maxspeed");
		compare_field(cs.type_warhead, rs.type_warhead, where, "type_warhead");
		compare_field(cs.type_explosion, rs.type_explosion, where, "type_explosion");
		compare_field(cs.type_maxstrength, rs.type_maxstrength, where, "type_maxstrength");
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
	cnc_bullet_td_cell_set(cell, overlay, land, override_land, visible, bridge, building, (TechnoClass *)rtech);
}

void reset_globals() {
	set_frame_both(0);
	set_game_active_both(0);
	ScenarioInit = 0;
	cnc_bullet_td_set_scenario_init(0);
	cnc_bullet_td_set_explosion_victim(NULL);
	BulletStub_SetExplosionVictim(NULL);
	Stub_ResetRegistry();
	cnc_bullet_td_reset_registry();
	Rule.HomingScatter = 0;
	Rule.BallisticScatter = 0;
	Rule.Gravity = 0;
	cnc_bullet_td_set_rule(0, 0, 0);
	Session.Type = GAME_NORMAL;
	cnc_bullet_td_set_session_type(GAME_NORMAL);
	PlayerPtr = NULL;
	cnc_bullet_td_set_player_ptr(NULL);
	Map.NearbyResult = 0;
	cnc_bullet_td_set_nearby_result(0);
	Map.RadarActive = false;
	cnc_bullet_td_set_radar_active(0);
	Map.CoordToPixelResult = true;
	Map.PixelX = 0;
	Map.PixelY = 0;
	cnc_bullet_td_set_coord_to_pixel(1, 0, 0);
	Map.ClosestResult = 0;
	cnc_bullet_td_set_closest_result(0);
	Map.LastRemoveLayer = LAYER_NONE;
	Map.LastSubmitLayer = LAYER_NONE;
	cnc_bullet_td_map_set_last_layers(LAYER_NONE);
	Logic.CountVal = 0;
	for (int i = 0; i < 64; i++) Logic.Items[i] = NULL;
	cnc_bullet_td_logic_clear();
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		StubMapCells[i] = CellClass();
		cnc_bullet_td_cell_clear(i);
	}
	BulletClass::Init();
	cnc_bullet_td_init();
	Anims.Free_All();
	cnc_bullet_td_anim_free_all();
}

void do_frames(Pair &p, int n, char const *where, bool snap_each) {
	for (int i = 0; i < n; i++) {
		set_frame_both(Frame + 1);
		if (p.c) p.c->AI();
		if (p.r) cnc_bullet_td_ai(p.r);
		if (snap_each) p.snap(where);
	}
	if (!snap_each) p.snap(where);
}

void do_ai_once(Pair &p, char const *where) {
	if (p.c) p.c->AI();
	if (p.r) cnc_bullet_td_ai(p.r);
	p.snap(where);
}

void do_unlimbo(Pair &p, unsigned coord, int dir, char const *where) {
	long cr = p.c ? (p.c->Unlimbo((COORDINATE)coord, (DirType)dir) ? 1 : 0) : -1;
	long rr = p.r ? (long)cnc_bullet_td_unlimbo(p.r, coord, dir) : -1;
	p.answer(cr, rr, where);
	p.snap(where);
}

void do_mark(Pair &p, int mark, char const *where) {
	long cr = p.c ? (p.c->Mark((MarkType)mark) ? 1 : 0) : -1;
	long rr = p.r ? (long)cnc_bullet_td_mark(p.r, mark) : -1;
	p.answer(cr, rr, where);
	p.snap(where);
}

void do_draw(Pair &p, int x, int y, int window, char const *where) {
	if (p.c) p.c->Draw_It(x, y, (WindowNumberType)window);
	if (p.r) cnc_bullet_td_draw_it(p.r, x, y, window);
	p.snap(where);
}

void do_detach(Pair &p, int target, int all, char const *where) {
	if (p.c) p.c->Detach((TARGET)target, all != 0);
	if (p.r) cnc_bullet_td_detach(p.r, target, all);
	p.snap(where);
}

void compare_list_values(short const *cl, short const *rl, char const *where) {
	int i = 0;
	for (;;) {
		long cv = (i < 64 && cl) ? (long)cl[i] : -777;
		long rv = (i < 64 && rl) ? (long)rl[i] : -777;
		char label[160];
		std::snprintf(label, sizeof(label), "%s [list %d]", where, i);
		check_eq(cv, rv, label);
		if (cv == REFRESH_EOL || rv == REFRESH_EOL) break;
		i++;
		if (i >= 64) break;
	}
}

void compare_occupy(Pair &p, char const *where) {
	compare_list_values(p.c ? p.c->Occupy_List() : NULL, p.r ? (short const *)cnc_bullet_td_occupy_list(p.r) : NULL, where);
	p.snap(where);
}

void compare_overlap(Pair &p, char const *where) {
	compare_list_values(p.c ? p.c->Overlap_List() : NULL, p.r ? (short const *)cnc_bullet_td_overlap_list(p.r) : NULL, where);
	p.snap(where);
}

void begin_case() {
	reset_globals();
	index++;
}

} // namespace

int main() {
	// 1: parameterized construction.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.maxstrength = 100;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.snap("param_construct");
	}

	// 2: default construction (Class null).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet_default();
		p.snap("default_construct");
	}

	// 3: unlimbo homing aircraft target, odd/even frame AI.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SAM; s.rot = 10; s.maxspeed = 40; s.is_homing = 1; s.warhead = WARHEAD_HE;
		Pair p(BULLET_SAM);
		apply_type_both(BULLET_SAM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		p.set_air_coord_both(XY(0x4080, 0x1080));
		set_game_active_both(1);
		p.c->Assign_Target(Build_Target(KIND_AIRCRAFT, 9));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_build_target(KIND_AIRCRAFT, 9));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "unlimbo_homing");
		set_frame_both(1);
		do_ai_once(p, "homing_ai_odd");
		set_frame_both(2);
		do_ai_once(p, "homing_ai_even");
	}

	// 4: unlimbo inaccurate cell+AP scatter with payback range clamp.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.maxspeed = 40; s.warhead = WARHEAD_AP;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_payback_range_both(0, 0x0100, 0x0080);
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "unlimbo_inaccurate_ap");
	}

	// 5: unlimbo arcing grenade (inaccurate scatter, altitude/riser), AI ticks.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_GRENADE; s.is_arcing = 1; s.maxspeed = 50; s.warhead = WARHEAD_HE;
		Pair p(BULLET_GRENADE);
		apply_type_both(BULLET_GRENADE, s);
		p.make_bullet();
		p.set_payback_both();
		p.c->IsInaccurate = 1;
		cnc_bullet_td_set_is_inaccurate(p.r, 1);
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (40 << 7) | 40;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "unlimbo_arcing_grenade");
		do_frames(p, 3, "arcing_ai", true);
	}

	// 6: unlimbo dropping napalm (altitude pixel lepton, no fly speed).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_NAPALM; s.is_dropping = 1; s.maxspeed = 40;
		Pair p(BULLET_NAPALM);
		apply_type_both(BULLET_NAPALM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "unlimbo_dropping");
		do_ai_once(p, "dropping_ai");
	}

	// 7: unlimbo light-speed invisible (coord teleports to target).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_LASER; s.maxspeed = 255; s.is_invisible = 1; s.warhead = WARHEAD_HE;
		Pair p(BULLET_LASER);
		apply_type_both(BULLET_LASER, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "unlimbo_lightspeed_invisible");
	}

	// 8: unlimbo fails while GameActive is false.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "unlimbo_fail_inactive");
	}

	// 9: occupy list, flame type (spillage 25).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_FLAME;
		Pair p(BULLET_FLAME);
		apply_type_both(BULLET_FLAME, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		compare_occupy(p, "occupy_flame");
	}

	// 10: occupy list, nuke-up type (spillage 48).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_NUKE_UP;
		Pair p(BULLET_NUKE_UP);
		apply_type_both(BULLET_NUKE_UP, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		compare_occupy(p, "occupy_nuke_up");
	}

	// 11: occupy list with altitude (shadow spillage append).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.c->Altitude = 0x0100;
		cnc_bullet_td_set_altitude(p.r, 0x0100);
		compare_occupy(p, "occupy_altitude");
	}

	// 12: occupy list plain (spillage 10) + overlap list equality.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		compare_occupy(p, "occupy_plain");
		compare_overlap(p, "overlap_plain");
	}

	// 13: mark sequence visible then invisible type.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.c->IsActive = 1;
		cnc_bullet_td_set_active(p.r, 1);
		do_mark(p, MARK_DOWN, "mark_down_visible");
		do_mark(p, MARK_CHANGE, "mark_change_visible");
		do_mark(p, MARK_UP, "mark_up_visible");
	}
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.is_invisible = 1;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.c->IsActive = 1;
		cnc_bullet_td_set_active(p.r, 1);
		do_mark(p, MARK_DOWN, "mark_down_invisible");
		do_mark(p, MARK_UP, "mark_up_invisible");
	}

	// 14: AI bullet-strength degradation (BULLET_BULLET only, >5).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_BULLET; s.maxspeed = 40; s.maxstrength = 100; s.warhead = WARHEAD_HE;
		Pair p(BULLET_BULLET);
		apply_type_both(BULLET_BULLET, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "degrade_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "degrade_ai_100");
		p.c->Strength = 5;
		cnc_bullet_td_set_strength(p.r, 5);
		do_ai_once(p, "degrade_ai_5");
	}

	// 15: AI fuse-ready ground explosion (no explosion anim), Delete_This.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.maxspeed = 40; s.range = 1; s.warhead = WARHEAD_HE; s.explosion = ANIM_NONE;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "explode_ground_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "explode_ground_ai");
	}

	// 16: AI anti-aircraft close aircraft damage, TOW bonus (strength/3).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_TOW; s.is_aa = 1; s.maxspeed = 40; s.warhead = WARHEAD_HE; s.maxstrength = 90;
		Pair p(BULLET_TOW);
		apply_type_both(BULLET_TOW, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_air_coord_both(XY(0x10C0, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		p.c->Assign_Target(Build_Target(KIND_AIRCRAFT, 9));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_build_target(KIND_AIRCRAFT, 9));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "aa_tow_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "aa_tow_ai");
	}

	// 17: AI anti-aircraft close aircraft damage, non-TOW bonus (strength/2).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SAM; s.is_aa = 1; s.maxspeed = 40; s.warhead = WARHEAD_HE; s.maxstrength = 90;
		Pair p(BULLET_SAM);
		apply_type_both(BULLET_SAM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_air_coord_both(XY(0x10C0, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		p.c->Assign_Target(Build_Target(KIND_AIRCRAFT, 9));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_build_target(KIND_AIRCRAFT, 9));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "aa_sam_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "aa_sam_ai");
	}

	// 18: AI anti-aircraft far aircraft: fuse-ready explode, no damage.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SAM; s.is_aa = 1; s.maxspeed = 40; s.range = 1; s.warhead = WARHEAD_HE;
		Pair p(BULLET_SAM);
		apply_type_both(BULLET_SAM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_air_coord_both(XY(0x4080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		p.c->Assign_Target(Build_Target(KIND_AIRCRAFT, 9));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_build_target(KIND_AIRCRAFT, 9));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "aa_far_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "aa_far_ai");
	}

	// 19: AI overlay-high forced explosion at the impact cell.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.maxspeed = 40; s.warhead = WARHEAD_HE;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "overlay_unlimbo");
		// Impact cell is the start cell (one 40-lepton step east).
		int icell = (16 << 7) | 16;
		// start coord XY(0x1080,0x2080): cell x=0x10=16 (0x1080>>8=16), y=0x20=32.
		icell = (32 << 7) | 16;
		set_cell_both(icell, OVERLAY_CONCRETE, LAND_CLEAR, LAND_COUNT, 0, 0, 0, NULL, NULL);
		{
			OverlayTypeClass *co = BulletStub_OverlaySlot(OVERLAY_CONCRETE);
			co->IsHigh = 1;
			co->Type = OVERLAY_CONCRETE;
			void *ro = cnc_bullet_td_overlay_slot(OVERLAY_CONCRETE);
			cnc_bullet_td_overlay_set(ro, 1, OVERLAY_CONCRETE);
		}
		set_game_active_both(0);
		do_ai_once(p, "overlay_ai");
	}

	// 20: AI impact-edge deletion (no explosion).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.maxspeed = 40; s.warhead = WARHEAD_HE;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x7FF0, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 120;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x7FF0, 0x2080), 0, "edge_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "edge_ai");
	}

	// 21: AI arcing altitude exhaustion forces explosion.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_HE; s.is_arcing = 1; s.maxspeed = 50; s.warhead = WARHEAD_HE; s.explosion = ANIM_FBALL1;
		Pair p(BULLET_HE);
		apply_type_both(BULLET_HE, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (40 << 7) | 40;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "arcing_fall_unlimbo");
		p.c->Altitude = 2;
		p.c->Riser = -5;
		cnc_bullet_td_set_altitude(p.r, 2);
		cnc_bullet_td_set_riser(p.r, -5);
		set_game_active_both(0);
		do_ai_once(p, "arcing_fall_ai");
	}

	// 22: AI flame-equipped smoke puff toggle.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.is_flame = 1; s.maxspeed = 40; s.warhead = WARHEAD_HE;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "flame_unlimbo");
		do_ai_once(p, "flame_ai_1");
		do_ai_once(p, "flame_ai_2");
	}

	// 23: Draw_It invisible bail.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.is_invisible = 1;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw_invisible");
	}

	// 24: Draw_It faceless shapenum 0.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.is_faceless = 1;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_facing_both(DIR_E);
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw_faceless");
	}

	// 25: Draw_It facing shapenum from UnitClass::BodyShape.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		UnitClass::BodyShape[Facing_To_32(DIR_E)] = 7;
		cnc_bullet_td_set_body_shape(Facing_To_32(DIR_E), 7);
		p.set_facing_both(DIR_E);
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw_facing_shape");
	}

	// 26: Draw_It napalm/greade tumbling offsets.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_NAPALM; s.is_faceless = 1;
		Pair p(BULLET_NAPALM);
		apply_type_both(BULLET_NAPALM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		set_frame_both(13);
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw_napalm");
	}
	begin_case();
	{
		TypeSpec s; s.type = BULLET_GRENADE; s.is_faceless = 1;
		Pair p(BULLET_GRENADE);
		apply_type_both(BULLET_GRENADE, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		set_frame_both(13);
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw_grenade");
	}

	// 27: Draw_It altitude shadow + translucent ghost flags.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.is_trans = 1;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.c->Altitude = 100;
		cnc_bullet_td_set_altitude(p.r, 100);
		do_draw(p, 100, 200, WINDOW_TACTICAL, "draw_altitude_translucent");
	}

	// 28: Detach payback/tarcom clearing.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		int tgt = Build_Target(KIND_UNIT, 7);
		int rtgt = cnc_bullet_td_build_target(KIND_UNIT, 7);
		p.c->Assign_Target(tgt);
		cnc_bullet_td_assign_target(p.r, rtgt);
		do_detach(p, Build_Target(KIND_CELL, 5), 0, "detach_other");
		do_detach(p, tgt, 1, "detach_payback_all");
	}

	// 29: As_Target / Assign_Target / What_Am_I / layer.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		long cr = p.c->As_Target();
		long rr = cnc_bullet_td_as_target(p.r);
		p.answer(cr, rr, "as_target_value");
		p.snap("assign_layer_whatami");
	}

	// 30: Init frees the pool (alloc+delete of a default bullet).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.snap("init_before");
		BulletClass::Init();
		cnc_bullet_td_init();
		p.snap("init_after");
	}

	// 31: Atom-blast explosion anim owner from payback house.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.maxspeed = 40; s.range = 1; s.warhead = WARHEAD_HE; s.explosion = ANIM_ATOM_BLAST;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "atom_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "atom_ai");
	}

	// 32: Invisible explosion scatter + destructor Limbo (GameActive on).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.is_invisible = 1; s.maxspeed = 40; s.range = 1; s.warhead = WARHEAD_HE; s.explosion = ANIM_FBALL1;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "invisible_explode_unlimbo");
		do_ai_once(p, "invisible_explode_ai");
	}

	// 33: Object AI falling branch (via Bullet AI's ObjectClass::AI call).
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.c->IsFalling = 1;
		p.c->FallRiser = -2;
		p.c->Height = 10;
		cnc_bullet_td_set_is_falling(p.r, 1);
		cnc_bullet_td_set_fall_riser(p.r, -2);
		cnc_bullet_td_set_height(p.r, 10);
		do_ai_once(p, "falling_ai_1");
		p.c->FallRiser = -20;
		cnc_bullet_td_set_fall_riser(p.r, -20);
		do_ai_once(p, "falling_ai_2");
	}

	// 34: Fuse-target position adjust on non-forced explosion.
	begin_case();
	{
		TypeSpec s; s.type = BULLET_SSM; s.maxspeed = 40; s.range = 1; s.warhead = WARHEAD_HE; s.explosion = ANIM_FBALL1;
		Pair p(BULLET_SSM);
		apply_type_both(BULLET_SSM, s);
		p.make_bullet();
		p.set_payback_both();
		p.set_coord_both(XY(0x1080, 0x2080));
		p.set_in_limbo_both(1);
		set_game_active_both(1);
		int cell = (32 << 7) | 32;
		p.c->Assign_Target(As_Target((CELL)cell));
		cnc_bullet_td_assign_target(p.r, cnc_bullet_td_as_target_cell(cell));
		do_unlimbo(p, XY(0x1080, 0x2080), 0, "fuse_target_unlimbo");
		set_game_active_both(0);
		do_ai_once(p, "fuse_target_ai");
	}

	std::printf("%d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
