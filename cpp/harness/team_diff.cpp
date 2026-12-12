// Differential test: TeamClass from REDALERT/TEAM.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/team -isystem cpp/win32shim \
//   cpp/harness/team_diff.cpp cpp/extracted/team/team.cpp \
//   cpp/extracted/team/teamstub.cpp \
//   rust/target/release/libcnc_team.a -lpthread -ldl -lm -o /tmp/cnc_team_diff
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <cstdint>
#define private public
#include "team.h"
#undef private

// The shipped layout of `TeamClass`. `TEAM.H` puts twelve
// `unsigned ...:1` flags after the `Class`/`House` smart pointers; they
// occupy one 4-byte `unsigned` word, so `Zone` lands immediately after
// it. The Rust struct is flattened without the vptr, so every Rust
// offset is the C++ offset minus `sizeof(void *)`.
static_assert(offsetof(TeamClass, Class) == sizeof(void *) + 16,
	"Class is not the shipped member after AbstractClass");
static_assert(offsetof(TeamClass, House) == sizeof(void *) + 24,
	"House is not the shipped second member");
static_assert(offsetof(TeamClass, Zone) == sizeof(void *) + 36,
	"the flag word does not occupy one unsigned after House");
static_assert(offsetof(TeamClass, Total) == sizeof(void *) + 52,
	"Total is not the shipped member after Zone");
extern "C" {
void CNC_Team_TargetRegClear(void);
void cnc_team_target_reg_clear(void);
void cnc_team_init(void);
void *cnc_team_new(const void *, void *);
void cnc_team_destroy(void *);
unsigned long cnc_team_snapshot(const void *, int64_t *, unsigned long);
void cnc_team_ai(void *);
int cnc_team_add(void *, void *);
int cnc_team_can_add(const void *, void *, int *);
int cnc_team_remove(void *, void *, int);
void cnc_team_detach(void *, int32_t, int);
void cnc_team_assign_mission_target(void *, int32_t);
void cnc_team_took_damage(void *, void *, int, void *);
int cnc_team_is_leaving_map(const void *);
int cnc_team_has_entered_map(const void *);
void cnc_team_scan_limit(void *);
void cnc_team_suspend_teams(int, const void *);
void cnc_team_calc_center(const void *, int32_t *, int32_t *);
int cnc_team_is_a_member(const void *, const void *);
void cnc_team_force_active(void *);
int cnc_team_is_empty(const void *);
void *cnc_team_member(const void *);
int cnc_team_teams_count(void);
void *cnc_team_teams_ptr(int);
int cnc_team_teams_id(const void *);
void *cnc_teamtype_new(void);
void cnc_teamtype_delete(void *);
void cnc_teamtype_set_mission(void *, int, int, int);
void cnc_teamtype_set_member(void *, int, int, const void *);
void cnc_teamtype_set_trigger_type(void *, void *);
void *cnc_teamtype_trigger_type(const void *);
void *cnc_team_foot_new(int, int);
void *cnc_team_building_new(int);
void *cnc_team_technotype_new(int);
void *cnc_team_infantrytype_new(void);
void *cnc_team_unittype_new(void);
void *cnc_team_aircrafttype_new(void);
void *cnc_team_vesseltype_new(void);
void *cnc_team_buildingtype_new(void);
void *cnc_team_weapon_new(void);
void *cnc_team_housetype_new(int);
void *cnc_team_house_as_pointer(int);
void *cnc_team_house_pool(int);
void *cnc_team_trigger_new(void);
void cnc_team_register_target(void *);
int32_t cnc_team_as_target_cell(int);
int32_t cnc_team_as_target_coord(uint32_t);
int cnc_team_as_cell(int32_t);
uint32_t cnc_team_as_coord(int32_t);
int cnc_team_target_legal(int32_t);
void *cnc_team_as_techno(int32_t);
uint32_t cnc_team_xy_coord(int, int);
int cnc_team_xy_cell(int, int);
uint32_t cnc_team_cell_coord(int);
int cnc_team_coord_cell(uint32_t);
void cnc_team_frame_set(int32_t);
int32_t cnc_team_frame_get(void);
void cnc_team_game_active_set(int);
void cnc_team_scenario_init_set(int);
void cnc_team_session_type_set(int);
void cnc_team_rule_set(int, int, int, int);
void cnc_team_mission_recruitable_set(int, int);
void cnc_team_mission_recruitable_reset(void);
void cnc_team_scen_waypoint_set(int, int);
void cnc_team_rec_reset(void);
int cnc_team_rec_count(void);
int cnc_team_rec_kind(int);
void *cnc_team_rec_obj(int);
int32_t cnc_team_rec_a(int);
int32_t cnc_team_rec_b(int);
void *cnc_team_map_cell(int);
void *cnc_team_team_form_data(int);
void cnc_team_buildings_register(void *);
void cnc_team_buildings_clear(void);
int cnc_team_buildings_count(void);
void *cnc_team_buildings_ptr(int);
void cnc_team_infantry_register(void *);
void cnc_team_infantry_clear(void);
int cnc_team_infantry_count(void);
void *cnc_team_infantry_ptr(int);
void cnc_team_units_register(void *);
void cnc_team_units_clear(void);
int cnc_team_units_count(void);
void *cnc_team_units_ptr(int);
void cnc_team_aircraft_register(void *);
void cnc_team_aircraft_clear(void);
int cnc_team_aircraft_count(void);
void *cnc_team_aircraft_ptr(int);
void cnc_team_vessels_register(void *);
void cnc_team_vessels_clear(void);
int cnc_team_vessels_count(void);
void *cnc_team_vessels_ptr(int);
void cnc_team_logictriggers_register(void *);
void cnc_team_logictriggers_clear(void);
int cnc_team_logictriggers_count(void);
void *cnc_team_logictriggers_ptr(int);
void *cnc_team_foot_member(void *);
int cnc_team_foot_id(const void *);
int cnc_team_foot_rtti(const void *);
uint32_t cnc_team_foot_coord(const void *);
int cnc_team_foot_mission(const void *);
int32_t cnc_team_foot_tarcom(const void *);
int32_t cnc_team_foot_navcom(const void *);
int cnc_team_foot_is_initiated(const void *);
int cnc_team_foot_group(const void *);
int cnc_team_foot_xoff(const void *);
int cnc_team_foot_yoff(const void *);
int cnc_team_foot_is_formation_move(const void *);
int cnc_team_foot_iron(const void *);
int cnc_team_foot_is_scan_limited(const void *);
void cnc_team_foot_set_coord(void *, uint32_t);
void cnc_team_foot_set_strength(void *, int);
void cnc_team_foot_set_active(void *, int);
void cnc_team_foot_set_limbo(void *, int);
void cnc_team_foot_set_locked(void *, int);
void cnc_team_foot_set_house(void *, void *);
void cnc_team_foot_set_typeptr(void *, const void *);
void cnc_team_foot_set_mission(void *, int);
void cnc_team_foot_set_tarcom(void *, int32_t);
void cnc_team_foot_set_navcom(void *, int32_t);
void cnc_team_foot_set_riskval(void *, int);
void cnc_team_foot_set_ammo(void *, int);
void cnc_team_foot_set_inradio(void *, int);
void cnc_team_foot_set_weapon(void *, int);
void cnc_team_foot_set_greatest(void *, int32_t);
void cnc_team_foot_set_canenter(void *, int);
void cnc_team_foot_set_safety(void *, int);
void cnc_team_foot_set_adjust(void *, int);
void cnc_team_foot_set_attached(void *, void *);
void cnc_team_foot_set_owner(void *, int);
void cnc_team_foot_set_next(void *, void *);
void cnc_team_foot_set_initiated(void *, int);
void cnc_team_infantry_set_type(void *, int);
void cnc_team_unit_set_type(void *, int);
void cnc_team_vessel_set_type(void *, int);
void cnc_team_building_set_type(void *, int);
void cnc_team_infantry_set_class(void *, const void *);
void cnc_team_unit_set_class(void *, const void *);
void cnc_team_aircraft_set_class(void *, const void *);
void cnc_team_vessel_set_class(void *, const void *);
void cnc_team_building_set_class(void *, const void *);
void cnc_team_aircraft_set_height(void *, int);
void cnc_team_technotype_set_weapon(void *, void *);
void cnc_team_technotype_set_speed(void *, int);
void cnc_team_technotype_set_maxspeed(void *, int);
void cnc_team_technotype_set_threatrange(void *, int);
void cnc_team_technotype_set_maxpass(void *, int);
void cnc_team_infantrytype_set_dog(void *, int);
void cnc_team_aircrafttype_set_fixedwing(void *, int);
void cnc_team_teamtype_set_active(void *, int);
void cnc_team_teamtype_set_suicide(void *, int);
void cnc_team_teamtype_set_reinforcable(void *, int);
void cnc_team_teamtype_set_priority(void *, int);
void cnc_team_teamtype_set_house(void *, int);
void cnc_team_teamtype_set_origin(void *, int);
void cnc_team_teamtype_set_classcount(void *, int);
void cnc_team_teamtype_set_missioncount(void *, int);
int cnc_team_teamtype_number(const void *);
void cnc_team_house_set_class(void *, const void *);
void cnc_team_house_set_human(void *, int);
void cnc_team_house_set_player(void *, int);
void cnc_team_house_set_ally(void *, int);
void cnc_team_trigger_set_attachcount(void *, int);
void cnc_team_trigger_set_spring(void *, int);
void cnc_team_trigger_set_target(void *, int32_t);
void cnc_team_team_set_flags(void *, int64_t);
size_t cnc_team_struct_size(void);
size_t cnc_team_field_offset(int field);
void cnc_team_team_set_zone(void *, int32_t);
void cnc_team_team_set_target(void *, int32_t);
void cnc_team_team_set_mission_target(void *, int32_t);
void cnc_team_team_set_closest(void *, int32_t);
void cnc_team_team_set_current_mission(void *, int);
void cnc_team_team_set_formation(void *, int);
void cnc_team_team_set_suspend_timer(void *, uint32_t);
void cnc_team_team_set_timeout(void *, uint32_t);
void cnc_team_team_set_trigger(void *, void *);
void *cnc_team_team_trigger(const void *);
void cnc_team_cell_set_ttype(int, int);
void cnc_team_cell_set_obj(int, void *);
void cnc_team_cell_set_bldg(int, void *);
void cnc_team_cell_set_threat(int, int);
void cnc_team_cell_set_inradar(int, int);
void cnc_team_map_clear(void);
int cnc_team_team_form_speed(int, int);
int cnc_team_team_form_maxspeed(int, int);
void cnc_team_team_form_clear(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static void *CPP[512]; static void *RS[512]; static int NCPP = 0, NRS = 0;
static int reg(bool rs, void *p) { if (rs) { RS[NRS] = p; return NRS++; } CPP[NCPP] = p; return NCPP++; }
static void *obj(bool rs, int i) { return rs ? RS[i] : CPP[i]; }
static int findidx(bool rs, const void *p) { void **t = rs ? RS : CPP; int n = rs ? NRS : NCPP; if (!p) return -1; for (int i = 0; i < n; i++) if (t[i] == p) return i; return -777; }
static unsigned long XY(int x, int y) { return XY_Coord(x, y); }
static void reset_all(void) {
	TeamClass::Init(); CNC_RecN = 0; CNC_Team_TargetRegClear();
	Buildings.Clear(); Infantry.Clear(); Units.Clear(); Aircraft.Clear(); Vessels.Clear(); LogicTriggers.Clear();
	for (int i = 0; i < 64; i++) CNC_MissionRecruitable[i] = true;
	Frame = 0; GameActive = true; ScenarioInit = 0; Session.Type = GAME_NORMAL;
	Rule = RulesClass(); Scen = ScenarioClass();
	for (int i = 0; i < 16384; i++) Map.Cells[i] = CellClass();
	std::memset(TeamFormData, 0, sizeof(TeamFormData));
	for (int i = 0; i < HOUSE_COUNT; i++) { CNC_Houses[i] = HouseClass(); }
	cnc_team_init(); cnc_team_rec_reset(); cnc_team_target_reg_clear();
	cnc_team_buildings_clear(); cnc_team_infantry_clear(); cnc_team_units_clear(); cnc_team_aircraft_clear(); cnc_team_vessels_clear(); cnc_team_logictriggers_clear();
	cnc_team_mission_recruitable_reset(); cnc_team_frame_set(0); cnc_team_game_active_set(1); cnc_team_scenario_init_set(0); cnc_team_session_type_set(0);
	cnc_team_rule_set(2, 0, 1, 0);
	for (int i = 0; i < 256; i++) cnc_team_scen_waypoint_set(i, 0);
	cnc_team_map_clear(); cnc_team_team_form_clear();
	for (int i = 0; i < HOUSE_COUNT; i++) { void *h = cnc_team_house_pool(i); cnc_team_house_set_class(h, 0); cnc_team_house_set_human(h, 0); cnc_team_house_set_player(h, 0); cnc_team_house_set_ally(h, 0); }
	NCPP = 0; NRS = 0;
}
static void snap_cpp(TeamClass const *t, int64_t *o) {
	int64_t flags = 0;
	if (t->IsForcedActive) flags |= 1; if (t->IsHasBeen) flags |= 2; if (t->IsFullStrength) flags |= 4;
	if (t->IsUnderStrength) flags |= 8; if (t->IsReforming) flags |= 16; if (t->IsLagging) flags |= 32;
	if (t->IsAltered) flags |= 64; if (t->JustAltered) flags |= 128; if (t->IsMoving) flags |= 256;
	if (t->IsNextMission) flags |= 512; if (t->IsLeaveMap) flags |= 1024; if (t->Suspended) flags |= 2048;
	if (t->IsActive) flags |= 4096;
	int64_t q = 0; for (int i = 0; i < 5; i++) q |= (int64_t)t->Quantity[i] << (i * 8);
	o[0] = findidx(false, (TeamTypeClass *)t->Class); o[1] = findidx(false, (HouseClass *)t->House);
	o[2] = findidx(false, (TriggerClass *)t->Trigger); o[3] = findidx(false, (FootClass *)t->Member);
	o[4] = flags; o[5] = t->Zone; o[6] = t->ClosestMember; o[7] = t->MissionTarget; o[8] = t->Target;
	o[9] = t->Total; o[10] = t->Risk; o[11] = t->Formation; o[12] = t->CurrentMission; o[13] = q;
	o[14] = t->RTTI; o[15] = t->ID;
	o[16] = (int64_t)(unsigned long)t->SuspendTimer; o[17] = (int64_t)(unsigned long)t->TimeOut;
	o[18] = (int64_t)t->SuspendTimer.DelayTime; o[19] = (int64_t)t->TimeOut.DelayTime;
	o[20] = o[21] = o[22] = o[23] = 0;
}
static void snap_rs(TeamClass const *t, int64_t *o) {
	(void)t; int64_t raw[24]; cnc_team_snapshot(t, raw, 24);
	for (int i = 0; i < 24; i++) o[i] = raw[i];
	o[0] = findidx(true, (void *)(uintptr_t)raw[0]); o[1] = findidx(true, (void *)(uintptr_t)raw[1]);
	o[2] = findidx(true, (void *)(uintptr_t)raw[2]); o[3] = findidx(true, (void *)(uintptr_t)raw[3]);
}
static void compare_team(TeamClass *cpp_ptr, void *rs_ptr, const char *tag) {
	int64_t a[24], b[24]; snap_cpp(cpp_ptr, a); snap_rs((TeamClass const *)rs_ptr, b);
	for (int i = 0; i < 24; i++) { checks++; if (a[i] != b[i]) { failures++; std::printf("FAIL %s snap[%d] cpp=%lld rs=%lld\n", tag, i, (long long)a[i], (long long)b[i]); } }
	// member chains
	FootClass *fc = cpp_ptr->Member; void *fr = cnc_team_member(rs_ptr); int guard = 0;
	while (fc && fr && guard++ < 64) {
		CHECK(findidx(false, fc) == findidx(true, fr), "chain member identity");
		fc = fc->Member; fr = cnc_team_foot_member(fr);
	}
	CHECK((fc == NULL) == (fr == NULL), "chain length");
}
static int rec_map(bool rs, void *p, int kind) {
	if (!p) return -1;
	int i = findidx(rs, p); if (i != -777) return i;
	if (kind == 10) return -2;
	if (kind == 20) return -3;
	return -777;
}
static void compare_rec(const char *tag) {
	int cn = CNC_RecN, rn = cnc_team_rec_count();
	CHECK(cn == rn, tag);
	int n = cn < rn ? cn : rn;
	for (int i = 0; i < n; i++) {
		checks++;
		int ci = rec_map(false, CNC_Rec[i].Obj, CNC_Rec[i].Kind);
		int ri = rec_map(true, cnc_team_rec_obj(i), cnc_team_rec_kind(i));
		if (CNC_Rec[i].Kind != cnc_team_rec_kind(i) || CNC_Rec[i].A != cnc_team_rec_a(i) || CNC_Rec[i].B != cnc_team_rec_b(i) || ci != ri) {
			failures++; std::printf("FAIL %s rec[%d] cpp(k=%d a=%lld b=%lld obj=%d) rs(k=%d a=%lld b=%lld obj=%d)\n", tag, i, CNC_Rec[i].Kind, (long long)CNC_Rec[i].A, (long long)CNC_Rec[i].B, ci, cnc_team_rec_kind(i), (long long)cnc_team_rec_a(i), (long long)cnc_team_rec_b(i), ri);
		}
	}
}
static void rec_reset_both(void) { CNC_RecN = 0; cnc_team_rec_reset(); }
// ---- factories (return table index) ----
static int mk_foot(bool rs, int kind, int id) {
	void *p = rs ? cnc_team_foot_new(kind, id) : (kind == RTTI_INFANTRY ? (void *)new InfantryClass(id) : kind == RTTI_UNIT ? (void *)new UnitClass(id) : kind == RTTI_AIRCRAFT ? (void *)new AircraftClass(id) : (void *)new VesselClass(id));
	if (!rs) CNC_Register((ObjectClass *)p);
	return reg(rs, p);
}
static int mk_building(bool rs, int id) { void *p = rs ? cnc_team_building_new(id) : (void *)new BuildingClass(id); if (!rs) CNC_Register((ObjectClass *)p); return reg(rs, p); }
static int mk_teamtype(bool rs) { void *p = rs ? cnc_teamtype_new() : (void *)new TeamTypeClass(); return reg(rs, p); }
static int mk_ttype(bool rs, int rtti) {
	void *p;
	if (rs) p = rtti == RTTI_INFANTRYTYPE ? cnc_team_infantrytype_new() : rtti == RTTI_UNITTYPE ? cnc_team_unittype_new() : rtti == RTTI_AIRCRAFT ? cnc_team_aircrafttype_new() : rtti == RTTI_VESSELTYPE ? cnc_team_vesseltype_new() : rtti == RTTI_BUILDINGTYPE ? cnc_team_buildingtype_new() : cnc_team_technotype_new(rtti);
	else { p = rtti == RTTI_INFANTRYTYPE ? (void *)new InfantryTypeClass() : rtti == RTTI_UNITTYPE ? (void *)new UnitTypeClass() : rtti == RTTI_AIRCRAFT ? (void *)new AircraftTypeClass() : rtti == RTTI_VESSELTYPE ? (void *)new VesselTypeClass() : rtti == RTTI_BUILDINGTYPE ? (void *)new BuildingTypeClass() : (void *)new TechnoTypeClass(); ((TechnoTypeClass *)p)->IRTTI = (RTTIType)rtti; }
	return reg(rs, p);
}
static int mk_team(bool rs, int ttidx, int houseidx) {
	void *p = rs ? cnc_team_new(obj(true, ttidx), obj(true, houseidx)) : (void *)new TeamClass((TeamTypeClass const *)obj(false, ttidx), (HouseClass *)obj(false, houseidx));
	return reg(rs, p);
}
static int house_idx(bool rs, int h) { void *p = rs ? cnc_team_house_pool(h) : (void *)&CNC_Houses[h]; return reg(rs, p); }
static int mk_trigger(bool rs) { void *p = rs ? cnc_team_trigger_new() : (void *)new TriggerClass(); return reg(rs, p); }
static int mk_weapon(bool rs) { void *p = rs ? cnc_team_weapon_new() : (void *)new WeaponTypeClass(); return reg(rs, p); }
static int mk_housetype(bool rs, int h) { void *p = rs ? cnc_team_housetype_new(h) : (void *)new HouseTypeClass(); if (!rs) ((HouseTypeClass *)p)->House = (HousesType)h; return reg(rs, p); }
// ---- dispatch setters ----
static void foot_setup(bool rs, int f, int housei, int tti, int cx, int cy, int risk) {
	void *p = obj(rs, f);
	if (rs) { cnc_team_foot_set_active(p, 1); cnc_team_foot_set_strength(p, 10); cnc_team_foot_set_house(p, obj(true, housei)); cnc_team_foot_set_typeptr(p, obj(true, tti)); cnc_team_foot_set_coord(p, cnc_team_xy_coord(cx * 256 + 128, cy * 256 + 128)); cnc_team_foot_set_riskval(p, risk); }
	else { FootClass *q = (FootClass *)p; q->IsActive = 1; q->Strength = 10; q->House = (HouseClass *)obj(false, housei); q->TypePtr = (TechnoTypeClass const *)obj(false, tti); q->Coord = XY(cx * 256 + 128, cy * 256 + 128); q->RiskVal = risk; }
}
static void compare_foot_state(int cf, int rf, const char *tag) {
	FootClass *c = (FootClass *)obj(false, cf); void *r = obj(true, rf);
	CHECK(c->Mission == cnc_team_foot_mission(r), tag);
	CHECK(c->TarCom == cnc_team_foot_tarcom(r), tag);
	CHECK(c->NavCom == cnc_team_foot_navcom(r), tag);
	CHECK((int)c->IsInitiated == cnc_team_foot_is_initiated(r), tag);
	CHECK(c->Group == cnc_team_foot_group(r), tag);
	CHECK(c->XFormOffset == cnc_team_foot_xoff(r), tag);
	CHECK(c->YFormOffset == cnc_team_foot_yoff(r), tag);
	CHECK((int)c->IsFormationMove == cnc_team_foot_is_formation_move(r), tag);
	CHECK(c->IronCurtainCountDown == cnc_team_foot_iron(r), tag);
	CHECK((int)c->IsScanLimited == cnc_team_foot_is_scan_limited(r), tag);
}
static void scenario_layout(void) {
	// `TEAM.H`'s twelve flags share one packed word on the Rust side. The
	// translator would otherwise give each flag its own `u32`, inflating
	// TeamClass by 44 bytes and shifting every following field, which
	// the snapshot comparisons cannot see. The Rust struct omits the
	// vptr, so each C++ offset must exceed the Rust offset by exactly
	// `sizeof(void *)`.
	CHECK(sizeof(TeamClass) - cnc_team_struct_size() == sizeof(void *),
		"sizeof TeamClass (minus vptr)");
	static char const *const names[] = { "Class", "House", "Bits", "Zone", "Total" };
	size_t const cpp_offsets[] = {
		offsetof(TeamClass, Class),
		offsetof(TeamClass, House),
		offsetof(TeamClass, Zone) - 4,
		offsetof(TeamClass, Zone),
		offsetof(TeamClass, Total),
	};
	for (int i = 0; i < (int)(sizeof names / sizeof names[0]); ++i) {
		char msg[64];
		std::snprintf(msg, sizeof msg, "offsetof TeamClass.%s (minus vptr)", names[i]);
		CHECK(cpp_offsets[i] - cnc_team_field_offset(i) == sizeof(void *), msg);
	}
}

static void scenario_ctor(void) {
	reset_all();
	int ctm1 = -1, ctm2 = -1, rtm1 = -1, rtm2 = -1, ctt1 = -1, rtt1 = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int ht = mk_housetype(rs, HOUSE_SPAIN);
		if (rs) cnc_team_house_set_class(obj(true, hi), obj(true, ht)); else ((HouseClass *)obj(false, hi))->Class = (HouseTypeClass const *)obj(false, ht);
		int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 2, obj(true, it)); cnc_team_teamtype_set_missioncount(obj(true, tt), 1); cnc_teamtype_set_mission(obj(true, tt), 0, TMISSION_GUARD, 0); cnc_team_scen_waypoint_set(3, cnc_team_xy_cell(5, 7)); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 2; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_GUARD; q->MissionList[0].Data.Value = 0; Scen.Waypoint[3] = XY_Cell(5, 7); }
		int tm = mk_team(rs, tt, hi);
		if (rs) { rtm1 = tm; rtt1 = tt; } else { ctm1 = tm; ctt1 = tt; }
		// second team with Origin waypoint
		int tt2 = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt2), HOUSE_SPAIN); cnc_team_teamtype_set_origin(obj(true, tt2), 3); cnc_team_teamtype_set_classcount(obj(true, tt2), 1); cnc_teamtype_set_member(obj(true, tt2), 0, 1, obj(true, it)); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt2); q->House = HOUSE_SPAIN; q->Origin = 3; q->ClassCount = 1; q->Members[0].Quantity = 1; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); }
		int tm2 = mk_team(rs, tt2, hi); if (rs) rtm2 = tm2; else ctm2 = tm2;
	}
	compare_team((TeamClass *)obj(false, ctm1), obj(true, rtm1), "ctor1");
	compare_team((TeamClass *)obj(false, ctm2), obj(true, rtm2), "ctor2");
	CHECK(Teams.Count() == cnc_team_teams_count(), "ctor heap count");
	CHECK(((TeamTypeClass *)obj(false, ctt1))->Number == cnc_team_teamtype_number(obj(true, rtt1)), "ctor number1");
}
static void scenario_can_add(void) {
	reset_all();
	int c_team = -1, r_team = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 1, obj(true, it)); cnc_team_teamtype_set_priority(obj(true, tt), 7); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 1; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); }
		int tm = mk_team(rs, tt, hi); if (rs) r_team = tm; else c_team = tm;
		int good = mk_foot(rs, RTTI_INFANTRY, 100 + side); foot_setup(rs, good, hi, it, 10, 10, 3);
		int badact = mk_foot(rs, RTTI_INFANTRY, 110 + side); foot_setup(rs, badact, hi, it, 10, 10, 3); if (rs) cnc_team_foot_set_active(obj(true, badact), 0); else ((FootClass *)obj(false, badact))->IsActive = 0;
		int badlimbo = mk_foot(rs, RTTI_INFANTRY, 120 + side); foot_setup(rs, badlimbo, hi, it, 10, 10, 3); if (rs) cnc_team_foot_set_limbo(obj(true, badlimbo), 1); else ((FootClass *)obj(false, badlimbo))->IsInLimbo = 1;
		int badhouse = mk_foot(rs, RTTI_INFANTRY, 130 + side); int hi2 = house_idx(rs, HOUSE_USSR); foot_setup(rs, badhouse, hi2, it, 10, 10, 3);
		int badmission = mk_foot(rs, RTTI_INFANTRY, 140 + side); foot_setup(rs, badmission, hi, it, 10, 10, 3); if (rs) { cnc_team_foot_set_mission(obj(true, badmission), MISSION_ATTACK); cnc_team_mission_recruitable_set(MISSION_ATTACK, 0); } else { ((FootClass *)obj(false, badmission))->Mission = MISSION_ATTACK; CNC_MissionRecruitable[MISSION_ATTACK] = false; }
		int badtype = mk_foot(rs, RTTI_INFANTRY, 150 + side); int ut = mk_ttype(rs, RTTI_UNITTYPE); foot_setup(rs, badtype, hi, ut, 10, 10, 3);
		int ac = mk_foot(rs, RTTI_AIRCRAFT, 160 + side); int at = mk_ttype(rs, RTTI_AIRCRAFT); int wp = mk_weapon(rs);
		foot_setup(rs, ac, hi, at, 10, 10, 3);
		if (rs) { cnc_team_technotype_set_weapon(obj(true, at), obj(true, wp)); cnc_team_foot_set_ammo(obj(true, ac), 0); } else { ((TechnoTypeClass *)obj(false, at))->PrimaryWeapon = (WeaponTypeClass *)obj(false, wp); ((FootClass *)obj(false, ac))->Ammo = 0; }
		// run checks
		int cidx = -9, ridx = -9; bool cok, rok;
		if (rs) { rok = cnc_team_can_add(obj(true, tm), obj(true, good), &ridx) != 0; }
		else { cok = ((TeamClass *)obj(false, tm))->Can_Add((FootClass *)obj(false, good), cidx); rok = cok; }
		CHECK(rok && (rs ? ridx : cidx) == 0, "can_add good");
		int ti;
		#define TRY(fidx, msg) do { if (rs) { int v = cnc_team_can_add(obj(true, tm), obj(true, fidx), &ti); CHECK(v == 0, msg); } else { int v2 = ((TeamClass *)obj(false, tm))->Can_Add((FootClass *)obj(false, fidx), ti) ? 1 : 0; CHECK(v2 == 0, msg); } } while (0)
		TRY(badact, "can_add inactive"); TRY(badlimbo, "can_add limbo"); TRY(badhouse, "can_add house"); TRY(badmission, "can_add mission"); TRY(badtype, "can_add type"); TRY(ac, "can_add aircraft ammo");
		#undef TRY
		// fill quantity then second good must fail
		int g2 = mk_foot(rs, RTTI_INFANTRY, 170 + side); foot_setup(rs, g2, hi, it, 11, 11, 4);
		if (rs) { CHECK(cnc_team_add(obj(true, tm), obj(true, good)) == 1, "add good"); CHECK(cnc_team_can_add(obj(true, tm), obj(true, g2), &ti) == 0, "can_add full"); }
		else { CHECK(((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, good)), "add good"); CHECK(!((TeamClass *)obj(false, tm))->Can_Add((FootClass *)obj(false, g2), ti), "can_add full"); }
	}
	compare_team((TeamClass *)obj(false, c_team), obj(true, r_team), "can_add team");
	compare_rec("can_add rec");
}
static void scenario_add_remove(void) {
	reset_all();
	int ct = -1, rt = -1; int cf[3], rf[3];
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 3, obj(true, it)); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 3; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); }
		int tm = mk_team(rs, tt, hi); if (rs) rt = tm; else ct = tm;
		for (int i = 0; i < 3; i++) { int f = mk_foot(rs, RTTI_INFANTRY, 200 + i); foot_setup(rs, f, hi, it, 10 + i, 10, 3 + i * 2); if (rs) rf[i] = f; else cf[i] = f; }
		rec_reset_both();
		for (int i = 0; i < 3; i++) { int r = rs ? cnc_team_add(obj(true, tm), obj(true, rf[i])) : (((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, cf[i])) ? 1 : 0); CHECK(r == 1, "add x3"); }
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "add x3");
	compare_rec("add rec");
	for (int i = 0; i < 3; i++) compare_foot_state(cf[i], rf[i], "foot after add");
	// remove middle-added, then first-added (initiated captain), then non-member
	{
		TeamClass *t = (TeamClass *)obj(false, ct);
		rec_reset_both();
		CHECK(t->Remove((FootClass *)obj(false, cf[1])), "cpp remove mid");
		CHECK(cnc_team_remove(obj(true, rt), obj(true, rf[1]), -1) == 1, "rs remove mid");
		compare_team(t, obj(true, rt), "after mid remove");
		compare_rec("remove mid rec");
		for (int i = 0; i < 3; i++) compare_foot_state(cf[i], rf[i], "foot after mid remove");
		CHECK(t->Remove((FootClass *)obj(false, cf[0])), "cpp remove first");
		CHECK(cnc_team_remove(obj(true, rt), obj(true, rf[0]), -1) == 1, "rs remove first");
		compare_team(t, obj(true, rt), "after first remove");
		for (int i = 0; i < 3; i++) compare_foot_state(cf[i], rf[i], "foot after first remove");
		CHECK(t->Remove((FootClass *)obj(false, cf[1])), "cpp remove nonmember");
		CHECK(cnc_team_remove(obj(true, rt), obj(true, rf[1]), -1) == 1, "rs remove nonmember");
		compare_team(t, obj(true, rt), "after nonmember remove");
	}
}
static void scenario_assign_target(void) {
	reset_all();
	int ct = -1, rt = -1; int cf = -1, rf = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 2, obj(true, it)); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 2; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); }
		int tm = mk_team(rs, tt, hi); int f = mk_foot(rs, RTTI_INFANTRY, 300 + side); foot_setup(rs, f, hi, it, 10, 10, 1);
		int64_t oldt = rs ? cnc_team_as_target_cell(cnc_team_xy_cell(20, 20)) : As_Target(XY_Cell(20, 20));
		int64_t newt = rs ? cnc_team_as_target_cell(cnc_team_xy_cell(30, 30)) : As_Target(XY_Cell(30, 30));
		if (rs) { rf = f; rt = tm; cnc_team_add(obj(true, tm), obj(true, f)); cnc_team_foot_set_tarcom(obj(true, f), oldt); cnc_team_foot_set_navcom(obj(true, f), oldt); cnc_team_team_set_target(obj(true, tm), oldt); cnc_team_team_set_mission_target(obj(true, tm), oldt); }
		else { cf = f; ct = tm; TeamClass *t = (TeamClass *)obj(false, tm); t->Add((FootClass *)obj(false, f)); ((FootClass *)obj(false, f))->TarCom = oldt; ((FootClass *)obj(false, f))->NavCom = oldt; t->Target = oldt; t->MissionTarget = oldt; }
		rec_reset_both();
		if (rs) cnc_team_assign_mission_target(obj(true, tm), newt); else ((TeamClass *)obj(false, tm))->Assign_Mission_Target(newt);
		// override case: Target=legal cell != MissionTarget
		int64_t ovr = rs ? cnc_team_as_target_cell(cnc_team_xy_cell(40, 40)) : As_Target(XY_Cell(40, 40));
		if (rs) cnc_team_team_set_target(obj(true, tm), ovr); else ((TeamClass *)obj(false, tm))->Target = ovr;
		rec_reset_both();
		int64_t new2 = rs ? cnc_team_as_target_cell(cnc_team_xy_cell(50, 50)) : As_Target(XY_Cell(50, 50));
		if (rs) cnc_team_assign_mission_target(obj(true, tm), new2); else ((TeamClass *)obj(false, tm))->Assign_Mission_Target(new2);
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "assign_target");
	compare_foot_state(cf, rf, "assign foot");
	compare_rec("assign rec");
}
static void scenario_calc_center(void) {
	reset_all();
	int32_t cc = 0, cm = 0, rc = 0, rm = 0;
	int ct = -1, rt = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 3, obj(true, it)); cnc_team_teamtype_set_missioncount(obj(true, tt), 1); cnc_teamtype_set_mission(obj(true, tt), 0, TMISSION_GUARD, 0); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 3; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_GUARD; }
		int tm = mk_team(rs, tt, hi); if (rs) rt = tm; else ct = tm;
		int f1 = mk_foot(rs, RTTI_INFANTRY, 400 + side); foot_setup(rs, f1, hi, it, 10, 10, 1);
		int f2 = mk_foot(rs, RTTI_INFANTRY, 410 + side); foot_setup(rs, f2, hi, it, 14, 10, 1);
		int f3 = mk_foot(rs, RTTI_INFANTRY, 420 + side); foot_setup(rs, f3, hi, it, 100, 100, 1);
		if (rs) { cnc_team_add(obj(true, tm), obj(true, f1)); cnc_team_add(obj(true, tm), obj(true, f2)); cnc_team_add(obj(true, tm), obj(true, f3)); cnc_team_foot_set_initiated(obj(true, f2), 1); cnc_team_team_set_target(obj(true, tm), cnc_team_as_target_cell(cnc_team_xy_cell(20, 10))); }
		else { TeamClass *t = (TeamClass *)obj(false, tm); t->Add((FootClass *)obj(false, f1)); t->Add((FootClass *)obj(false, f2)); t->Add((FootClass *)obj(false, f3)); ((FootClass *)obj(false, f2))->IsInitiated = 1; t->Target = As_Target(XY_Cell(20, 10)); }
		if (rs) cnc_team_calc_center(obj(true, tm), &rc, &rm); else ((TeamClass const *)obj(false, tm))->Calc_Center(cc, cm);
		if (rs) CHECK(rc == cc && rm == cm, "calc_center values");
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "calc_center team");
}
static void scenario_ai(void) {
	reset_all();
	int ct = -1, rt = -1; int cf[2], rf[2];
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		if (rs) cnc_team_technotype_set_maxspeed(obj(true, it), MPH_SLOW_ISH);
		else ((TechnoTypeClass *)obj(false, it))->MaxSpeed = MPH_SLOW_ISH;
		int tt = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 2, obj(true, it)); cnc_team_teamtype_set_missioncount(obj(true, tt), 2); cnc_teamtype_set_mission(obj(true, tt), 0, TMISSION_FORMATION, FORMATION_WEDGE_N); cnc_teamtype_set_mission(obj(true, tt), 1, TMISSION_GUARD, 0); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 2; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); q->MissionCount = 2; q->MissionList[0].Mission = TMISSION_FORMATION; q->MissionList[0].Data.Formation = FORMATION_WEDGE_N; q->MissionList[1].Mission = TMISSION_GUARD; q->MissionList[1].Data.Value = 0; }
		int tm = mk_team(rs, tt, hi); if (rs) rt = tm; else ct = tm;
		for (int i = 0; i < 2; i++) { int f = mk_foot(rs, RTTI_INFANTRY, 500 + i); foot_setup(rs, f, hi, it, 12 + i * 2, 12, 2); if (rs) { rf[i] = f; cnc_team_infantry_register(obj(true, f)); cnc_team_foot_set_owner(obj(true, f), HOUSE_SPAIN); cnc_team_infantry_set_class(obj(true, f), obj(true, it)); } else { cf[i] = f; Infantry.Register((InfantryClass *)obj(false, f)); ((FootClass *)obj(false, f))->OwnerHouse = HOUSE_SPAIN; ((InfantryClass *)obj(false, f))->Class = (InfantryTypeClass const *)obj(false, it); } }
		if (rs) { cnc_team_foot_set_owner(obj(true, rf[0]), HOUSE_SPAIN); cnc_team_foot_set_owner(obj(true, rf[1]), HOUSE_SPAIN); }
		// suspended gate: suspend with timer, AI no-op
		if (rs) { cnc_team_team_set_flags(obj(true, tm), 2048 | 512 | 64 | 8); cnc_team_team_set_suspend_timer(obj(true, tm), 1000); }
		else { TeamClass *t = (TeamClass *)obj(false, tm); t->Suspended = 1; t->IsAltered = 1; t->SuspendTimer = 1000; }
		if (rs) cnc_team_ai(obj(true, tm)); else ((TeamClass *)obj(false, tm))->AI();
		// expire timer, run AI twice (recruit, then altered->full->formation)
		if (rs) { cnc_team_frame_set(2000); cnc_team_ai(obj(true, tm)); cnc_team_ai(obj(true, tm)); cnc_team_ai(obj(true, tm)); cnc_team_ai(obj(true, tm)); }
		else { Frame = 2000; ((TeamClass *)obj(false, tm))->AI(); ((TeamClass *)obj(false, tm))->AI(); ((TeamClass *)obj(false, tm))->AI(); ((TeamClass *)obj(false, tm))->AI(); }
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "ai team");
	for (int i = 0; i < 2; i++) compare_foot_state(cf[i], rf[i], "ai foot");
	compare_rec("ai rec");
	// formation data for house SPAIN (0), group = team ID+10
	int gid = ((TeamClass *)obj(false, ct))->ID;
	CHECK(TeamFormData[HOUSE_SPAIN].TeamSpeed[gid + 10] == cnc_team_team_form_speed(HOUSE_SPAIN, gid + 10), "form speed");
	CHECK(TeamFormData[HOUSE_SPAIN].TeamMaxSpeed[gid + 10] == cnc_team_team_form_maxspeed(HOUSE_SPAIN, gid + 10), "form maxspeed");
}
static void scenario_misc(void) {
	reset_all();
	int ct = -1, rt = -1; int cf = -1, rf = -1; int cs = -1, rsx = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 1, obj(true, it)); cnc_team_teamtype_set_missioncount(obj(true, tt), 1); cnc_teamtype_set_mission(obj(true, tt), 0, TMISSION_MOVE, 5); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 1; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_MOVE; q->MissionList[0].Data.Value = 5; }
		int tm = mk_team(rs, tt, hi); int f = mk_foot(rs, RTTI_INFANTRY, 600 + side); foot_setup(rs, f, hi, it, 10, 10, 1);
		int trg = mk_trigger(rs);
		if (rs) { rf = f; rt = tm; rsx = trg; cnc_team_add(obj(true, tm), obj(true, f)); cnc_team_trigger_set_target(obj(true, trg), cnc_team_as_target_cell(cnc_team_xy_cell(9, 9))); cnc_team_team_set_trigger(obj(true, tm), obj(true, trg)); cnc_team_team_set_flags(obj(true, tm), 256 | 512); cnc_team_team_set_current_mission(obj(true, tm), 0); cnc_team_team_set_target(obj(true, tm), cnc_team_as_target_cell(cnc_team_xy_cell(9, 9))); cnc_team_team_set_mission_target(obj(true, tm), cnc_team_as_target_cell(cnc_team_xy_cell(9, 9))); cnc_team_scen_waypoint_set(5, cnc_team_xy_cell(30, 30)); }
		else { cf = f; ct = tm; cs = trg; TeamClass *t = (TeamClass *)obj(false, tm); t->Add((FootClass *)obj(false, f)); ((TriggerClass *)obj(false, trg))->TargetVal = As_Target(XY_Cell(9, 9)); t->Trigger = (TriggerClass *)obj(false, trg); t->IsMoving = 1; t->IsNextMission = 1; t->CurrentMission = 0; t->Target = As_Target(XY_Cell(9, 9)); t->MissionTarget = As_Target(XY_Cell(9, 9)); Scen.Waypoint[5] = XY_Cell(30, 30); }
		// Is_Leaving_Map: waypoint cell not in radar -> true (cell default InRadar false)
		int lv = rs ? cnc_team_is_leaving_map(obj(true, tm)) : (((TeamClass const *)obj(false, tm))->Is_Leaving_Map() ? 1 : 0);
		CHECK(lv == 1, "is_leaving true");
		// Has_Entered_Map: foot IsLocked false -> false; then locked -> true
		int he1 = rs ? cnc_team_has_entered_map(obj(true, tm)) : (((TeamClass const *)obj(false, tm))->Has_Entered_Map() ? 1 : 0);
		CHECK(he1 == 0, "has_entered false");
		if (rs) cnc_team_foot_set_locked(obj(true, f), 1); else ((FootClass *)obj(false, f))->IsLocked = 1;
		int he2 = rs ? cnc_team_has_entered_map(obj(true, tm)) : (((TeamClass const *)obj(false, tm))->Has_Entered_Map() ? 1 : 0);
		CHECK(he2 == 1, "has_entered true");
		// Detach matching target clears Target/MissionTarget/Trigger
		int64_t dt = rs ? cnc_team_as_target_cell(cnc_team_xy_cell(9, 9)) : As_Target(XY_Cell(9, 9));
		if (rs) cnc_team_detach(obj(true, tm), dt, 1); else ((TeamClass *)obj(false, tm))->Detach(dt, true);
		// Scan_Limit
		rec_reset_both();
		if (rs) cnc_team_scan_limit(obj(true, tm)); else ((TeamClass *)obj(false, tm))->Scan_Limit();
		// Took_Damage: enemy source changes Target when moving
		int src = mk_foot(rs, RTTI_UNIT, 610); foot_setup(rs, src, hi, it, 15, 15, 1);
		if (rs) { cnc_team_team_set_flags(obj(true, tm), 256); cnc_team_team_set_target(obj(true, tm), 0); rec_reset_both(); cnc_team_took_damage(obj(true, tm), obj(true, f), RESULT_LIGHT, obj(true, src)); }
		else { TeamClass *t = (TeamClass *)obj(false, tm); t->IsMoving = 1; t->IsForcedActive = 0; t->IsHasBeen = 0; t->IsFullStrength = 0; t->IsUnderStrength = 0; t->IsReforming = 0; t->IsLagging = 0; t->IsAltered = 0; t->JustAltered = 0; t->IsNextMission = 0; t->IsLeaveMap = 0; t->Suspended = 0; t->Target = TARGET_NONE; rec_reset_both(); t->Took_Damage((FootClass *)obj(false, f), RESULT_LIGHT, (TechnoClass *)obj(false, src)); }
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "misc team");
	compare_foot_state(cf, rf, "misc foot");
	compare_rec("misc rec");
}
static void scenario_suspend(void) {
	reset_all();
	int ct1 = -1, ct2 = -1, rt1 = -1, rt2 = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_SPAIN); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		for (int k = 0; k < 2; k++) {
			int tt = mk_teamtype(rs);
			if (rs) { cnc_team_teamtype_set_house(obj(true, tt), HOUSE_SPAIN); cnc_team_teamtype_set_classcount(obj(true, tt), 1); cnc_teamtype_set_member(obj(true, tt), 0, 1, obj(true, it)); cnc_team_teamtype_set_priority(obj(true, tt), k == 0 ? 3 : 9); }
			else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = HOUSE_SPAIN; q->ClassCount = 1; q->Members[0].Quantity = 1; q->Members[0].Class = (TechnoTypeClass const *)obj(false, it); q->RecruitPriority = k == 0 ? 3 : 9; }
			int tm = mk_team(rs, tt, hi);
			int f = mk_foot(rs, RTTI_INFANTRY, 700 + side * 10 + k); foot_setup(rs, f, hi, it, 10, 10, 1);
			if (rs) { if (k == 0) rt1 = tm; else rt2 = tm; cnc_team_add(obj(true, tm), obj(true, f)); }
			else { if (k == 0) ct1 = tm; else ct2 = tm; ((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, f)); }
		}
		if (rs) { cnc_team_rule_set(2, 3, 1, 0); cnc_team_suspend_teams(5, obj(true, hi)); }
		else { Rule.SuspendDelay = 3; TeamClass::Suspend_Teams(5, (HouseClass const *)obj(false, hi)); }
	}
	compare_team((TeamClass *)obj(false, ct1), obj(true, rt1), "suspend low team");
	compare_team((TeamClass *)obj(false, ct2), obj(true, rt2), "suspend high team");
	compare_rec("suspend rec");
}
int main(void) {
	scenario_layout();
	scenario_ctor();
	scenario_can_add();
	scenario_add_remove();
	scenario_assign_target();
	scenario_calc_center();
	scenario_ai();
	scenario_misc();
	scenario_suspend();
	std::printf("checks=%d failures=%d\n", checks, failures);
	return failures ? 1 : 0;
}
