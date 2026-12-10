// Differential test: `FactoryClass` from TIBERIANDAWN/FACTORY.CPP vs the
// cpp2rust translation.
//
// The TD production head: pool-backed allocation, the 108-step installment
// plan, Start's rate bound (special items: TICKS_PER_MINUTE*5/108), the
// insufficient-funds step-back, Abandon's refund+delete, the completion
// releases, AI factory-count acceleration for human houses, and
// Debug_Instant_Build. Both halves run their own copy of the shipped unit
// against the same closure stub (`cpp/extracted/factory_td/factorystub.h`).
// TD has no RTTI/ID fields, no NoInit ctor, SPC_NONE==0, and Set does not
// flag buildings to rebuild (RA-only).
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/factory_td cpp/harness/factory_td_diff.cpp \
//     cpp/extracted/factory_td/factory.cpp \
//     cpp/extracted/factory_td/factorystub.cpp \
//     rust/target/release/libcnc_factory_td_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_factory_td_td_diff
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define private public
#define protected public
#include "factory.h"
#undef private
#undef protected

// The stub's definitions, shared by the C++ side of this harness.
extern int Frame;
extern bool GameActive;
extern int ScenarioInit;
extern FactoryPoolClass Factories;
extern bool Debug_Instant_Build;

// C ABI of the Rust translation.
extern "C" {
void *cnc_factory_td_make(void);
void cnc_factory_td_free(void *f);
void cnc_factory_td_init(void);
void cnc_factory_td_ai(void *f);
void cnc_factory_td_force_complete(void *f);
int cnc_factory_td_has_changed(void *f);
int cnc_factory_td_suspend(void *f);
int cnc_factory_td_start(void *f);
int cnc_factory_td_abandon(void *f);
int cnc_factory_td_completed(void *f);
int cnc_factory_td_has_completed(const void *f);
int cnc_factory_td_completion(const void *f);
int cnc_factory_td_cost_per_tick(void *f);
int cnc_factory_td_set_type(void *f, const void *ty, void *house);
void cnc_factory_td_set_object(void *f, void *o);
int cnc_factory_td_set_special_type(void *f, int ty, void *house);
void *cnc_factory_td_get_object(const void *f);
int cnc_factory_td_get_special_item(const void *f);
void cnc_factory_td_set_special_item(void *f, int item);
void *cnc_factory_td_get_house(void *f);
int cnc_factory_td_is_building(const void *f);
int cnc_factory_td_is_blocked(void *f);
void cnc_factory_td_set_is_blocked(void *f, int set);
int cnc_factory_td_debug_instant_build(void);
void cnc_factory_td_set_debug_instant_build(int a);
void cnc_factory_td_house_set_factories(void *h, int a, int i, int u, int b, int s);
int cnc_factory_td_house_aircraft_factories(const void *h);
int cnc_factory_td_house_infantry_factories(const void *h);
int cnc_factory_td_house_unit_factories(const void *h);
int cnc_factory_td_house_building_factories(const void *h);
int cnc_factory_td_house_special_factories(const void *h);
int cnc_factory_td_fetch_stage(const void *f);
int cnc_factory_td_fetch_rate(const void *f);
unsigned cnc_factory_td_timer_value(const void *f);
int cnc_factory_td_about_to_change(const void *f);
void cnc_factory_td_poke_stage(void *f, int stage);
int cnc_factory_td_balance(const void *f);
int cnc_factory_td_original_balance(const void *f);
int cnc_factory_td_is_suspended(const void *f);
int cnc_factory_td_is_different(const void *f);
int cnc_factory_td_is_active(const void *f);
int cnc_factory_td_frame(void);
void cnc_factory_td_set_frame(int f);
int cnc_factory_td_game_active(void);
void cnc_factory_td_set_game_active(int a);
int cnc_factory_td_scenario_init(void);
int cnc_factory_td_pool_allocate_calls(void);
int cnc_factory_td_pool_free_calls(void);
int cnc_factory_td_pool_free_all_calls(void);
int cnc_factory_td_pool_id(const void *f);
void *cnc_factory_td_house_make(int is_human, int tiberium, int credits, int bias, int house_type);
void cnc_factory_td_house_free(void *h);
int cnc_factory_td_house_available_money(const void *h);
int cnc_factory_td_house_tiberium(const void *h);
int cnc_factory_td_house_credits(const void *h);
int cnc_factory_td_house_credits_spent(const void *h);
void cnc_factory_td_house_set_tiberium(void *h, int v);
void cnc_factory_td_house_set_credits(void *h, int v);
int cnc_factory_td_house_is_human(const void *h);
unsigned cnc_factory_td_house_cost_bias_raw(const void *h);
int cnc_factory_td_house_type(const void *h);
void *cnc_factory_td_type_make(int cost, int build_time, void *created);
void cnc_factory_td_type_set_created(void *t, void *created);
void cnc_factory_td_type_free(void *t);
int cnc_factory_td_type_cost(const void *t);
int cnc_factory_td_type_create_calls(const void *t);
void *cnc_factory_td_type_last_create_house(const void *t);
int cnc_factory_td_type_time_calls(const void *t);
int cnc_factory_td_type_last_build_house(const void *t);
void *cnc_factory_td_techno_make(void *house, const void *ty, int rtti);
void cnc_factory_td_techno_free(void *o);
int cnc_factory_td_techno_purchase_price(const void *o);
int cnc_factory_td_techno_deleted_count(const void *o);
int cnc_factory_td_techno_is_to_rebuild(const void *o);
void *cnc_factory_td_techno_house(const void *o);
int cnc_factory_td_techno_what_am_i(const void *o);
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

struct Snapshot {
	long stage, rate, timer, about;
	long balance, orig_balance, suspended, different, active, pool_id;
	long special, has_object, house_is;
	long is_building, blocked, completion, has_completed, cost_tick;
	long house_tib, house_cred, house_spent, house_avail, house_human, house_type, bias_whole;
	long obj_price, obj_deleted, obj_rebuild, obj_rtti, obj_house_is;
	long type_cost, type_create_calls, type_create_house_is, type_time_calls, type_last_build;
	long pool_alloc, pool_free, pool_free_all, frame, game_active, scenario_init;
	long debug_build, hf_air, hf_inf, hf_unit, hf_build, hf_spec;
};

void compare_field(long c, long r, char const *where, char const *field) {
	char label[160];
	std::snprintf(label, sizeof(label), "%s [%s]", where, field);
	check_eq(c, r, label);
}

void compare(Snapshot const &c, Snapshot const &r, char const *what) {
	compare_field(c.stage, r.stage, what, "stage");
	compare_field(c.rate, r.rate, what, "rate");
	compare_field(c.timer, r.timer, what, "timer");
	compare_field(c.about, r.about, what, "about");
	compare_field(c.balance, r.balance, what, "balance");
	compare_field(c.orig_balance, r.orig_balance, what, "orig_balance");
	compare_field(c.suspended, r.suspended, what, "suspended");
	compare_field(c.different, r.different, what, "different");
	compare_field(c.active, r.active, what, "active");
	compare_field(c.pool_id, r.pool_id, what, "pool_id");
	compare_field(c.special, r.special, what, "special");
	compare_field(c.has_object, r.has_object, what, "has_object");
	compare_field(c.house_is, r.house_is, what, "house_is");
	compare_field(c.is_building, r.is_building, what, "is_building");
	compare_field(c.blocked, r.blocked, what, "blocked");
	compare_field(c.completion, r.completion, what, "completion");
	compare_field(c.has_completed, r.has_completed, what, "has_completed");
	compare_field(c.cost_tick, r.cost_tick, what, "cost_tick");
	compare_field(c.house_tib, r.house_tib, what, "house_tib");
	compare_field(c.house_cred, r.house_cred, what, "house_cred");
	compare_field(c.house_spent, r.house_spent, what, "house_spent");
	compare_field(c.house_avail, r.house_avail, what, "house_avail");
	compare_field(c.house_human, r.house_human, what, "house_human");
	compare_field(c.house_type, r.house_type, what, "house_type");
	compare_field(c.bias_whole, r.bias_whole, what, "bias_whole");
	compare_field(c.obj_price, r.obj_price, what, "obj_price");
	compare_field(c.obj_deleted, r.obj_deleted, what, "obj_deleted");
	compare_field(c.obj_rebuild, r.obj_rebuild, what, "obj_rebuild");
	compare_field(c.obj_rtti, r.obj_rtti, what, "obj_rtti");
	compare_field(c.obj_house_is, r.obj_house_is, what, "obj_house_is");
	compare_field(c.type_cost, r.type_cost, what, "type_cost");
	compare_field(c.type_create_calls, r.type_create_calls, what, "type_create_calls");
	compare_field(c.type_create_house_is, r.type_create_house_is, what, "type_create_house_is");
	compare_field(c.type_time_calls, r.type_time_calls, what, "type_time_calls");
	compare_field(c.type_last_build, r.type_last_build, what, "type_last_build");
	compare_field(c.pool_alloc, r.pool_alloc, what, "pool_alloc");
	compare_field(c.pool_free, r.pool_free, what, "pool_free");
	compare_field(c.pool_free_all, r.pool_free_all, what, "pool_free_all");
	compare_field(c.frame, r.frame, what, "frame");
	compare_field(c.game_active, r.game_active, what, "game_active");
	compare_field(c.scenario_init, r.scenario_init, what, "scenario_init");
	compare_field(c.debug_build, r.debug_build, what, "debug_build");
	compare_field(c.hf_air, r.hf_air, what, "hf_air");
	compare_field(c.hf_inf, r.hf_inf, what, "hf_inf");
	compare_field(c.hf_unit, r.hf_unit, what, "hf_unit");
	compare_field(c.hf_build, r.hf_build, what, "hf_build");
	compare_field(c.hf_spec, r.hf_spec, what, "hf_spec");
	index++;
}

void set_frame_both(long f) {
	Frame = (int)f;
	cnc_factory_td_set_frame((int)f);
}

void set_game_active_both(int a) {
	GameActive = (a != 0);
	cnc_factory_td_set_game_active(a);
}

/// One differential factory: both halves plus identical fixtures.
struct Pair {
	FactoryClass *c;
	void *r;
	HouseClass *ch;
	void *rh;
	TechnoTypeClass *ct;
	void *rt;
	TechnoClass *co;
	void *ro;

	Pair(int human, int tib, int cred, int bias, int htype, int cost, int build,
	     int obj_rtti, bool null_created)
		: c(NULL), r(NULL), ch(NULL), rh(NULL), ct(NULL), rt(NULL), co(NULL), ro(NULL) {
		ch = new HouseClass();
		ch->Class = new HouseTypeClass((HousesType)htype);
		ch->CostBias = fixed(bias);
		ch->IsHuman = (unsigned)(human != 0);
		ch->Tiberium = tib;
		ch->Credits = cred;
		ch->CreditsSpent = 0;
		ct = new TechnoTypeClass();
		ct->Cost = cost;
		ct->BuildTime = build;
		if (!null_created) {
			co = new TechnoClass();
			co->House = ch;
			co->Type = ct;
			co->RTTI = (RTTIType)obj_rtti;
			ct->CreatedObject = co;
		}
		c = new FactoryClass();

		rh = cnc_factory_td_house_make(human, tib, cred, bias, htype);
		rt = cnc_factory_td_type_make(cost, build, NULL);
		if (!null_created) {
			ro = cnc_factory_td_techno_make(rh, rt, obj_rtti);
			cnc_factory_td_type_set_created(rt, ro);
		}
		r = cnc_factory_td_make();
	}

	~Pair() {
		free_factory();
		if (co != NULL) {
			co->~TechnoClass();
			std::free(co);
		}
		if (ro != NULL) {
			cnc_factory_td_techno_free(ro);
		}
		delete ct;
		cnc_factory_td_type_free(rt);
		delete ch->Class;
		delete ch;
		cnc_factory_td_house_free(rh);
	}

	void free_factory() {
		if (c != NULL) {
			delete c;
			c = NULL;
		}
		if (r != NULL) {
			cnc_factory_td_free(r);
			r = NULL;
		}
	}

	Snapshot c_snapshot() {
		Snapshot s;
		if (c == NULL) {
			s.stage = s.rate = s.timer = s.about = -777;
			s.balance = s.orig_balance = s.suspended = s.different = s.active = -777;
			s.pool_id = s.special = s.has_object = s.house_is = -777;
			s.is_building = s.blocked = s.completion = s.has_completed = s.cost_tick = -777;
			s.debug_build = s.hf_air = s.hf_inf = s.hf_unit = s.hf_build = s.hf_spec = -777;
		} else {
			s.stage = c->Fetch_Stage();
			s.rate = c->Fetch_Rate();
			s.timer = (long)c->Timer.Value();
			s.about = c->About_To_Change() ? 1 : 0;
			s.balance = c->Balance;
			s.orig_balance = c->OriginalBalance;
			s.suspended = c->IsSuspended ? 1 : 0;
			s.different = c->IsDifferent ? 1 : 0;
			s.active = c->IsActive ? 1 : 0;
			s.pool_id = Factories.ID(c);
			s.special = c->Get_Special_Item();
			s.has_object = c->Get_Object() != NULL;
			s.house_is = c->Get_House() == ch;
			s.is_building = c->Is_Building() ? 1 : 0;
			s.blocked = c->Is_Blocked() ? 1 : 0;
			s.completion = c->Completion();
			s.has_completed = c->Has_Completed() ? 1 : 0;
			s.cost_tick = c->Cost_Per_Tick();
		}
		s.debug_build = Debug_Instant_Build ? 1 : 0;
		s.hf_air = ch->AircraftFactories;
		s.hf_inf = ch->InfantryFactories;
		s.hf_unit = ch->UnitFactories;
		s.hf_build = ch->BuildingFactories;
		s.hf_spec = ch->SpecialFactories;
		s.house_tib = ch->Tiberium;
		s.house_cred = ch->Credits;
		s.house_spent = ch->CreditsSpent;
		s.house_avail = ch->Available_Money();
		s.house_human = ch->IsHuman ? 1 : 0;
		s.house_type = ch->Class->House;
		s.bias_whole = (long)(unsigned)ch->CostBias;
		if (co != NULL) {
			s.obj_price = co->PurchasePrice;
			s.obj_deleted = co->DeletedCount;
			s.obj_rebuild = co->IsToRebuild ? 1 : 0;
			s.obj_rtti = co->What_Am_I();
			s.obj_house_is = co->House == ch;
		} else {
			s.obj_price = s.obj_deleted = s.obj_rebuild = s.obj_rtti = s.obj_house_is = -999;
		}
		s.type_cost = ct->Cost_Of();
		s.type_create_calls = ct->CreateCalls;
		s.type_create_house_is = ct->LastCreateHouse == ch;
		s.type_time_calls = ct->TimeCalls;
		s.type_last_build = ct->LastBuildHouse;
		s.pool_alloc = Factories.AllocateCalls;
		s.pool_free = Factories.FreeCalls;
		s.pool_free_all = Factories.FreeAllCalls;
		s.frame = Frame;
		s.game_active = GameActive ? 1 : 0;
		s.scenario_init = ScenarioInit;
		return(s);
	}

	Snapshot r_snapshot() {
		Snapshot s;
		if (r == NULL) {
			s.stage = s.rate = s.timer = s.about = -777;
			s.balance = s.orig_balance = s.suspended = s.different = s.active = -777;
			s.pool_id = s.special = s.has_object = s.house_is = -777;
			s.is_building = s.blocked = s.completion = s.has_completed = s.cost_tick = -777;
			s.debug_build = s.hf_air = s.hf_inf = s.hf_unit = s.hf_build = s.hf_spec = -777;
		} else {
			s.stage = cnc_factory_td_fetch_stage(r);
			s.rate = cnc_factory_td_fetch_rate(r);
			s.timer = (long)cnc_factory_td_timer_value(r);
			s.about = cnc_factory_td_about_to_change(r);
			s.balance = cnc_factory_td_balance(r);
			s.orig_balance = cnc_factory_td_original_balance(r);
			s.suspended = cnc_factory_td_is_suspended(r);
			s.different = cnc_factory_td_is_different(r);
			s.active = cnc_factory_td_is_active(r);
			s.pool_id = cnc_factory_td_pool_id(r);
			s.special = cnc_factory_td_get_special_item(r);
			s.has_object = cnc_factory_td_get_object(r) != NULL;
			s.house_is = cnc_factory_td_get_house(r) == rh;
			s.is_building = cnc_factory_td_is_building(r);
			s.blocked = cnc_factory_td_is_blocked(r);
			s.completion = cnc_factory_td_completion(r);
			s.has_completed = cnc_factory_td_has_completed(r);
			s.cost_tick = cnc_factory_td_cost_per_tick(r);
		}
		s.debug_build = cnc_factory_td_debug_instant_build();
		s.hf_air = cnc_factory_td_house_aircraft_factories(rh);
		s.hf_inf = cnc_factory_td_house_infantry_factories(rh);
		s.hf_unit = cnc_factory_td_house_unit_factories(rh);
		s.hf_build = cnc_factory_td_house_building_factories(rh);
		s.hf_spec = cnc_factory_td_house_special_factories(rh);
		s.house_tib = cnc_factory_td_house_tiberium(rh);
		s.house_cred = cnc_factory_td_house_credits(rh);
		s.house_spent = cnc_factory_td_house_credits_spent(rh);
		s.house_avail = cnc_factory_td_house_available_money(rh);
		s.house_human = cnc_factory_td_house_is_human(rh);
		s.house_type = cnc_factory_td_house_type(rh);
		s.bias_whole = (long)(cnc_factory_td_house_cost_bias_raw(rh) >> 16);
		if (ro != NULL) {
			s.obj_price = cnc_factory_td_techno_purchase_price(ro);
			s.obj_deleted = cnc_factory_td_techno_deleted_count(ro);
			s.obj_rebuild = cnc_factory_td_techno_is_to_rebuild(ro);
			s.obj_rtti = cnc_factory_td_techno_what_am_i(ro);
			s.obj_house_is = cnc_factory_td_techno_house(ro) == rh;
		} else {
			s.obj_price = s.obj_deleted = s.obj_rebuild = s.obj_rtti = s.obj_house_is = -999;
		}
		s.type_cost = cnc_factory_td_type_cost(rt);
		s.type_create_calls = cnc_factory_td_type_create_calls(rt);
		s.type_create_house_is = cnc_factory_td_type_last_create_house(rt) == rh;
		s.type_time_calls = cnc_factory_td_type_time_calls(rt);
		s.type_last_build = cnc_factory_td_type_last_build_house(rt);
		s.pool_alloc = cnc_factory_td_pool_allocate_calls();
		s.pool_free = cnc_factory_td_pool_free_calls();
		s.pool_free_all = cnc_factory_td_pool_free_all_calls();
		s.frame = cnc_factory_td_frame();
		s.game_active = cnc_factory_td_game_active();
		s.scenario_init = cnc_factory_td_scenario_init();
		return(s);
	}

	void snap(char const *where) { compare(c_snapshot(), r_snapshot(), where); }

	void answer(long c_ret, long r_ret, char const *what) { check_eq(c_ret, r_ret, what); }

	void do_set_type(char const *where) {
		long cr = c->Set(*ct, *ch) ? 1 : 0;
		long rr = cnc_factory_td_set_type(r, rt, rh);
		answer(cr, rr, where);
		snap(where);
	}
	void do_set_object(char const *where) {
		c->Set(*co);
		cnc_factory_td_set_object(r, ro);
		snap(where);
	}
	void do_start(char const *where) {
		long cr = c->Start() ? 1 : 0;
		long rr = cnc_factory_td_start(r);
		answer(cr, rr, where);
		snap(where);
	}
	void do_suspend(char const *where) {
		long cr = c->Suspend() ? 1 : 0;
		long rr = cnc_factory_td_suspend(r);
		answer(cr, rr, where);
		snap(where);
	}
	void do_abandon(char const *where) {
		long cr = c->Abandon() ? 1 : 0;
		long rr = cnc_factory_td_abandon(r);
		answer(cr, rr, where);
		snap(where);
	}
	void do_completed(char const *where) {
		long cr = c->Completed() ? 1 : 0;
		long rr = cnc_factory_td_completed(r);
		answer(cr, rr, where);
		snap(where);
	}
	void do_has_changed(char const *where) {
		long cr = c->Has_Changed() ? 1 : 0;
		long rr = cnc_factory_td_has_changed(r);
		answer(cr, rr, where);
		snap(where);
	}
	void do_force_complete(char const *where) {
		c->Force_Complete();
		cnc_factory_td_force_complete(r);
		snap(where);
	}
	void do_frames(int n, char const *where, bool snap_each) {
		for (int i = 0; i < n; i++) {
			set_frame_both(Frame + 1);
			c->AI();
			cnc_factory_td_ai(r);
			if (snap_each) {
				snap(where);
			}
		}
		if (!snap_each) {
			snap(where);
		}
	}
	void do_poke_stage(int v, char const *where) {
		c->Stage = (unsigned)v;
		cnc_factory_td_poke_stage(r, v);
		snap(where);
	}
	void do_poke_special(int v, char const *where) {
		c->SpecialItem = v;
		cnc_factory_td_set_special_item(r, v);
		snap(where);
	}
	void do_set_factories(int a, int i, int u, int b, int s, char const *where) {
		ch->AircraftFactories = a; ch->InfantryFactories = i; ch->UnitFactories = u; ch->BuildingFactories = b; ch->SpecialFactories = s;
		cnc_factory_td_house_set_factories(rh, a, i, u, b, s);
		snap(where);
	}
	void do_set_debug_build(int v, char const *where) {
		Debug_Instant_Build = (v != 0);
		cnc_factory_td_set_debug_instant_build(v);
		snap(where);
	}
	void do_set_special_type(int ty, char const *where) {
		long cr = c->Set(ty, *ch) ? 1 : 0;
		long rr = cnc_factory_td_set_special_type(r, ty, rh);
		answer(cr, rr, where);
		snap(where);
	}
	void do_set_blocked(int v, char const *where) {
		c->Set_Is_Blocked(v != 0);
		cnc_factory_td_set_is_blocked(r, v);
		snap(where);
	}
	void do_top_up_house(int cred, char const *where) {
		ch->Credits += cred;
		cnc_factory_td_house_set_credits(rh, cnc_factory_td_house_credits(rh) + cred);
		snap(where);
	}
};

void reset_globals() {
	set_frame_both(0);
	set_game_active_both(0);
	Debug_Instant_Build = false;
	cnc_factory_td_set_debug_instant_build(0);
}

} // namespace

int main() {
	// RTTI values (TD DEFINES.H): BUILDING 7, UNIT 3, INFANTRY 1, AIRCRAFT 5.
	std::printf("==> construction state\n");
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.snap("constructed");
	}

	std::printf("==> Set from a type, Start, and the AI installment plan\n");
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("after set_type");
		p.do_has_changed("has_changed consumes the flag");
		p.do_has_changed("second has_changed is false");
		p.do_start("after start");
		p.do_frames(9, "AI before the first step", true);
		p.do_frames(1, "AI first step", true);
		p.do_frames(1070, "AI to completion", false);
		p.do_completed("after completed");
		p.do_completed("second completed is false");
		p.do_abandon("abandon after completion is false");
	}

	std::printf("==> Set with null creation, and the TD no-rebuild-flag matrix\n");
	{
		reset_globals();
		Pair p(true, 0, 1000, 1, 0, 10800, 1080, 3, true);
		p.do_set_type("set_type with null creation fails");
		/* Start would dereference the null House here (shipped UB on a
		** factory whose creation failed); the suspended AI gate is the
		** safe observable instead. */
		p.do_frames(5, "suspended AI is a no-op", true);
		p.do_abandon("abandon with nothing created");
	}
	{
		reset_globals();
		Pair p(false, 0, 100000, 1, 2, 10800, 1080, 7, false);
		p.do_set_type("non-human building (TD Set does not flag rebuild)");
	}
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 2, 10800, 1080, 7, false);
		p.do_set_type("human building not flagged");
	}
	{
		reset_globals();
		Pair p(false, 0, 100000, 1, 2, 10800, 1080, 3, false);
		p.do_set_type("non-human unit not flagged");
	}

	std::printf("==> Start gates and rate bounds\n");
	{
		reset_globals();
		Pair p(false, 0, 50, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("poor non-human set");
		p.do_start("poor non-human cannot start");
	}
	{
		reset_globals();
		Pair p(true, 0, 0, 1, 0, 10800, 10, 3, false);
		p.do_set_type("fast build set");
		p.do_start("rate bounds at 1");
	}
	{
		reset_globals();
		Pair p(true, 0, 0, 1, 0, 10800, 30000, 3, false);
		p.do_set_type("slow build set");
		p.do_start("rate bounds at 255");
		p.do_start("second start is false");
	}

	std::printf("==> insufficient funds step-back, tiberium-first spend\n");
	{
		reset_globals();
		Pair p(false, 0, 250, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("set");
		p.do_start("start");
		p.do_frames(20, "two affordable steps", true);
		p.do_frames(30, "unaffordable steps handed back", true);
		p.do_top_up_house(10000, "house topped up");
		p.do_frames(10, "stepping again", true);
	}
	{
		reset_globals();
		Pair p(true, 150, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("set");
		p.do_start("start");
		p.do_frames(20, "tiberium drawn first", true);
	}

	std::printf("==> suspend/resume, abandon refund+delete\n");
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("set");
		p.do_start("start");
		p.do_suspend("suspend");
		p.do_suspend("second suspend is false");
		p.do_start("resume");
		p.do_frames(20, "two steps", false);
		p.do_abandon("abandon refunds and deletes");
		p.do_abandon("second abandon is false");
	}

	std::printf("==> Set of a built object, Force_Complete, cost edges\n");
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_object("set_object files it completed");
		p.do_start("completed object cannot start");
		p.do_completed("completed releases without deleting");
	}
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_force_complete("fresh factory force-complete (TD SPC_NONE==0 falsy, no-op)");
		p.do_completed("fresh completed is false");
		p.do_set_type("set after fresh force-complete");
		p.do_force_complete("suspended force-complete is a no-op");
		p.do_start("start");
		p.do_force_complete("running force-complete jumps");
	}
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("set");
		p.do_poke_stage(54, "stage poked to 54");
		p.do_poke_stage(108, "stage poked to 108");
	}

	std::printf("==> special-item branches and the blocked flag\n");
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_poke_special(1, "special poked to SPC_ION_CANNON");
		p.do_poke_stage(108, "stage poked to 108");
		p.do_completed("special completes");
		p.do_abandon("special-only abandon is false");
		p.do_set_blocked(1, "blocked set");
		p.do_set_blocked(0, "blocked cleared");
	}

	std::printf("==> destructor gate and pool init/reuse\n");
	{
		reset_globals();
		set_game_active_both(1);
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("set");
		p.do_start("start");
		p.do_frames(20, "two steps", false);
		p.free_factory();
		p.snap("after free with GameActive");
	}
	{
		reset_globals();
		set_game_active_both(0);
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("set");
		p.do_start("start");
		p.do_frames(20, "two steps", false);
		p.free_factory();
		p.snap("after free without GameActive");
	}
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.snap("before init");
		FactoryClass::Init();
		cnc_factory_td_init();
		p.snap("after init frees the pool");
		p.free_factory();
		p.snap("after freeing an init-cleared factory");
		Pair p2(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		(void)p2;
		/* p2's factory took the reused first slot; compare through a fresh
		** pair snapshot by reusing p's (now factory-less) fixture view is
		** not meaningful, so just check both new factories agree. */
		{
			Pair q(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
			q.snap("second factory after init reuse");
		}
	}


	std::printf("==> TD: AI factory-count acceleration and Debug_Instant_Build\n");
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("accel set");
		p.do_start("accel start");
		p.do_set_factories(0, 0, 3, 0, 0, "unit factories = 3");
		p.do_frames(50, "accel frames", true);
		p.do_set_factories(2, 4, 0, 1, 0, "factory counts changed");
		p.do_frames(50, "accel frames 2", true);
	}
	{
		reset_globals();
		Pair p(false, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("non-human accel set");
		p.do_start("non-human accel start");
		p.do_set_factories(0, 0, 5, 0, 0, "non-human counts ignored?");
		p.do_frames(30, "non-human accel frames", true);
	}
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_type("instant set");
		p.do_start("instant start");
		p.do_set_debug_build(1, "debug instant build on");
		p.do_frames(20, "instant-build frames", true);
		p.do_set_debug_build(0, "debug instant build off");
	}
	{
		reset_globals();
		Pair p(true, 0, 100000, 1, 0, 10800, 1080, 3, false);
		p.do_set_special_type(1, "set special ion cannon");
		p.do_start("special start rate 41");
		p.do_frames(50, "special frames", true);
		p.do_set_special_type(0, "set special none fails");
	}

	std::printf("factory_td_diff: %d checks, %d failures\n", checks, failures);
	return(failures == 0 ? 0 : 1);
}
