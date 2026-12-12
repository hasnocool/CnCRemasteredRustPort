// Differential test: TeamClass from TIBERIANDAWN/TEAM.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/team_td -isystem cpp/win32shim \
//   cpp/harness/team_td_diff.cpp cpp/extracted/team_td/team_td.cpp \
//   cpp/extracted/team_td/teamstub.cpp \
//   rust/target/release/libcnc_team_td.a -lpthread -ldl -lm -o /tmp/cnc_team_td_diff
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <cstdint>
#define private public
#include "team_td.h"
#undef private

// The shipped MSVC layout of `TeamClass`. `TEAM.H:68-137` puts ten
// `unsigned ...:1` flags after the `Class`/`House` pointers. MSVC
// allocates that run in a 4-byte `unsigned` unit on the next 4-byte
// boundary, so the flag word follows `House` directly and `Center` lands
// 4 bytes later. clang's default (non-MSVC) bitfield layout packs the
// run into the following bytes instead (`Center` at vptr+34), which is
// not the shipped layout, so the harness is compiled with
// `-mms-bitfields` and these assertions pin the MSVC shape. The Rust
// struct is flattened without the vptr, so every Rust offset is the C++
// offset minus `sizeof(void *)`.
static_assert(offsetof(TeamClass, Class) == sizeof(void *) + 16,
	"Class is not the shipped member after AbstractClass");
static_assert(offsetof(TeamClass, House) == sizeof(void *) + 24,
	"House is not the shipped second member");
static_assert(offsetof(TeamClass, Center) == sizeof(void *) + 36,
	"the flag word does not occupy one unsigned after House");
static_assert(offsetof(TeamClass, Total) == sizeof(void *) + 44,
	"Total is not the shipped member after Center");
extern "C" {
void CNC_Team_TargetRegClear(void);
void cnc_team_td_target_reg_clear(void);
void cnc_team_td_init(void);
void *cnc_team_td_new(const void *, void *);
void cnc_team_td_destroy(void *);
unsigned long cnc_team_td_snapshot(const void *, int64_t *, unsigned long);
void cnc_team_td_ai(void *);
int cnc_team_td_add(void *, void *);
int cnc_team_td_remove(void *, void *, int);
void cnc_team_td_detach(void *, unsigned int, int);
void cnc_team_td_assign_mission_target(void *, unsigned int);
void cnc_team_td_took_damage(void *, void *, int, void *);
void cnc_team_td_suspend_teams(int);
void cnc_team_td_calc_center(const void *, int16_t *, int16_t *);
int cnc_team_td_is_a_member(const void *, const void *);
void cnc_team_td_force_active(void *);
void *cnc_team_td_member(const void *);
int cnc_team_td_teams_count(void);
void *cnc_team_td_teams_ptr(int);
int cnc_team_td_teams_id(const void *);
void cnc_team_td_teamtypes_register(void *);
int cnc_team_td_teamtypes_id(const void *);
int cnc_team_td_team_number(int);
int cnc_team_td_team_success(int);
void cnc_team_td_team_success_set(int, int);
void *cnc_team_td_teamtype_new(void);
void cnc_team_td_teamtype_delete(void *);
void cnc_team_td_teamtype_set_mission(void *, int, int, int);
void cnc_team_td_teamtype_set_member(void *, int, int, const void *);
void *cnc_team_td_foot_new(int, int);
void *cnc_team_td_building_new(int);
void *cnc_team_td_technotype_new(int);
void *cnc_team_td_infantrytype_new(void);
void *cnc_team_td_unittype_new(void);
void *cnc_team_td_aircrafttype_new(void);
void *cnc_team_td_buildingtype_new(void);
void *cnc_team_td_housetype_new(int);
void *cnc_team_td_house_as_pointer(int);
void *cnc_team_td_house_pool(int);
void cnc_team_td_register_target(void *);
unsigned int cnc_team_td_as_target_cell(int);
unsigned int cnc_team_td_as_target_coord(unsigned int);
int cnc_team_td_as_cell(unsigned int);
unsigned int cnc_team_td_as_coord(unsigned int);
int cnc_team_td_target_legal(unsigned int);
void *cnc_team_td_as_techno(unsigned int);
unsigned int cnc_team_td_xy_coord(int, int);
int cnc_team_td_xy_cell(int, int);
unsigned int cnc_team_td_cell_coord(int);
int cnc_team_td_coord_cell(unsigned int);
void cnc_team_td_frame_set(int32_t);
int32_t cnc_team_td_frame_get(void);
void cnc_team_td_game_active_set(int);
void cnc_team_td_scenario_init_set(int);
void cnc_team_td_waypoint_set(int, int);
void cnc_team_td_rec_reset(void);
int cnc_team_td_rec_count(void);
int cnc_team_td_rec_kind(int);
void *cnc_team_td_rec_obj(int);
int32_t cnc_team_td_rec_a(int);
int32_t cnc_team_td_rec_b(int);
void *cnc_team_td_map_cell(int);
void cnc_team_td_buildings_register(void *);
void cnc_team_td_buildings_clear(void);
int cnc_team_td_buildings_count(void);
void *cnc_team_td_buildings_ptr(int);
void cnc_team_td_infantry_register(void *);
void cnc_team_td_infantry_clear(void);
int cnc_team_td_infantry_count(void);
void *cnc_team_td_infantry_ptr(int);
void cnc_team_td_units_register(void *);
void cnc_team_td_units_clear(void);
int cnc_team_td_units_count(void);
void *cnc_team_td_units_ptr(int);
void *cnc_team_td_foot_member(void *);
int cnc_team_td_foot_id(const void *);
int cnc_team_td_foot_rtti(const void *);
uint32_t cnc_team_td_foot_coord(const void *);
int cnc_team_td_foot_mission(const void *);
int cnc_team_td_foot_tarcom(const void *);
int cnc_team_td_foot_navcom(const void *);
int cnc_team_td_foot_is_initiated(const void *);
void cnc_team_td_foot_set_coord(void *, uint32_t);
void cnc_team_td_foot_set_strength(void *, int);
void cnc_team_td_foot_set_active(void *, int);
void cnc_team_td_foot_set_limbo(void *, int);
void cnc_team_td_foot_set_house(void *, void *);
void cnc_team_td_foot_set_typeptr(void *, const void *);
void cnc_team_td_foot_set_mission(void *, int);
void cnc_team_td_foot_set_tarcom(void *, unsigned int);
void cnc_team_td_foot_set_navcom(void *, unsigned int);
void cnc_team_td_foot_set_riskval(void *, int);
void cnc_team_td_foot_set_inradio(void *, int);
void cnc_team_td_foot_set_greatest(void *, unsigned int);
void cnc_team_td_foot_set_safety(void *, int);
void cnc_team_td_foot_set_attached(void *, void *);
void cnc_team_td_foot_set_owner(void *, int);
void cnc_team_td_foot_set_next(void *, void *);
void cnc_team_td_foot_set_initiated(void *, int);
void cnc_team_td_foot_set_loaner(void *, int);
void cnc_team_td_infantry_set_type(void *, int);
void cnc_team_td_unit_set_type(void *, int);
void cnc_team_td_building_set_type(void *, int);
void cnc_team_td_infantry_set_class(void *, const void *);
void cnc_team_td_unit_set_class(void *, const void *);
void cnc_team_td_aircraft_set_class(void *, const void *);
void cnc_team_td_building_set_class(void *, const void *);
void cnc_team_td_aircraft_set_altitude(void *, int);
void cnc_team_td_aircraft_set_lzclear(void *, int);
void cnc_team_td_aircraft_set_newlz(void *, unsigned int);
void cnc_team_td_technotype_set_primary(void *, int);
void cnc_team_td_technotype_set_threatrange(void *, int);
void cnc_team_td_technotype_set_maxpass(void *, int);
void cnc_team_td_infantrytype_set_dog(void *, int);
void cnc_team_td_aircrafttype_set_fixedwing(void *, int);
void cnc_team_td_teamtype_set_active(void *, int);
void cnc_team_td_teamtype_set_suicide(void *, int);
void cnc_team_td_teamtype_set_reinforcable(void *, int);
void cnc_team_td_teamtype_set_transient(void *, int);
void cnc_team_td_teamtype_set_priority(void *, int);
void cnc_team_td_teamtype_set_house(void *, int);
void cnc_team_td_teamtype_set_classcount(void *, int);
void cnc_team_td_teamtype_set_missioncount(void *, int);
void cnc_team_td_house_set_class(void *, const void *);
void cnc_team_td_house_set_human(void *, int);
void cnc_team_td_house_set_player(void *, int);
void cnc_team_td_house_set_ally(void *, int);
void cnc_team_td_team_set_flags(void *, int64_t);
size_t cnc_team_td_struct_size(void);
size_t cnc_team_td_field_offset(int field);
void cnc_team_td_team_set_center(void *, int);
void cnc_team_td_team_set_objective_center(void *, int);
void cnc_team_td_team_set_target(void *, unsigned int);
void cnc_team_td_team_set_mission_target(void *, unsigned int);
void cnc_team_td_team_set_current_mission(void *, int);
void cnc_team_td_team_set_suspend_timer(void *, int32_t);
void cnc_team_td_team_set_timeout(void *, int32_t);
void cnc_team_td_cell_set_threat(int, int);
void cnc_team_td_map_clear(void);
void cnc_team_td_teamtypes_clear(void);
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
	Buildings.Clear(); Infantry.Clear(); Units.Clear();
	TeamTypes.N = 0; for (int i = 0; i < 64; i++) TeamTypes.Regs[i] = 0;
	Frame = 0; GameActive = true; ScenarioInit = 0;
	for (int i = 0; i < WAYPT_COUNT; i++) Waypoint[i] = 0;
	for (int i = 0; i < 16384; i++) Map.Cells[i] = CellClass();
	for (int i = 0; i < HOUSE_COUNT; i++) { CNC_Houses[i] = HouseClass(); }
	cnc_team_td_init(); cnc_team_td_rec_reset(); cnc_team_td_target_reg_clear();
	cnc_team_td_buildings_clear(); cnc_team_td_infantry_clear(); cnc_team_td_units_clear();
	cnc_team_td_teamtypes_clear();
	cnc_team_td_frame_set(0); cnc_team_td_game_active_set(1); cnc_team_td_scenario_init_set(0);
	for (int i = 0; i < WAYPT_COUNT; i++) cnc_team_td_waypoint_set(i, 0);
	cnc_team_td_map_clear();
	for (int i = 0; i < HOUSE_COUNT; i++) { void *h = cnc_team_td_house_pool(i); cnc_team_td_house_set_class(h, 0); cnc_team_td_house_set_human(h, 0); cnc_team_td_house_set_player(h, 0); cnc_team_td_house_set_ally(h, 0); }
	NCPP = 0; NRS = 0;
}
static void snap_cpp(TeamClass const *t, int64_t *o) {
	int64_t flags = 0;
	if (t->IsForcedActive) flags |= 1; if (t->IsHasBeen) flags |= 2; if (t->IsFullStrength) flags |= 4;
	if (t->IsUnderStrength) flags |= 8; if (t->IsReforming) flags |= 16; if (t->IsLagging) flags |= 32;
	if (t->IsAltered) flags |= 64; if (t->IsMoving) flags |= 256;
	if (t->IsNextMission) flags |= 512; if (t->Suspended) flags |= 2048;
	if (t->IsActive) flags |= 4096;
	int64_t q = 0; for (int i = 0; i < 5; i++) q |= (int64_t)t->Quantity[i] << (i * 8);
	o[0] = findidx(false, (TeamTypeClass *)t->Class); o[1] = findidx(false, (HouseClass *)t->House);
	o[2] = -1; o[3] = findidx(false, (FootClass *)t->Member);
	o[4] = flags; o[5] = t->Center; o[6] = t->ObjectiveCenter; o[7] = t->MissionTarget; o[8] = t->Target;
	o[9] = t->Total; o[10] = t->Risk; o[11] = 0; o[12] = t->CurrentMission; o[13] = q;
	o[14] = t->RTTI; o[15] = t->ID;
	o[16] = (int64_t)t->SuspendTimer.Time(); o[17] = (int64_t)t->TimeOut.Time();
	o[18] = (int64_t)t->SuspendTimer.DelayTime; o[19] = (int64_t)t->TimeOut.DelayTime;
	o[20] = o[21] = o[22] = o[23] = 0;
}
static void snap_rs(TeamClass const *t, int64_t *o) {
	(void)t; int64_t raw[24]; cnc_team_td_snapshot(t, raw, 24);
	for (int i = 0; i < 24; i++) o[i] = raw[i];
	o[0] = findidx(true, (void *)(uintptr_t)raw[0]); o[1] = findidx(true, (void *)(uintptr_t)raw[1]);
	o[2] = findidx(true, (void *)(uintptr_t)raw[2]); o[3] = findidx(true, (void *)(uintptr_t)raw[3]);
}
static void compare_team(TeamClass *cpp_ptr, void *rs_ptr, const char *tag) {
	int64_t a[24], b[24]; snap_cpp(cpp_ptr, a); snap_rs((TeamClass const *)rs_ptr, b);
	for (int i = 0; i < 24; i++) { checks++; if (a[i] != b[i]) { failures++; std::printf("FAIL %s snap[%d] cpp=%lld rs=%lld\n", tag, i, (long long)a[i], (long long)b[i]); } }
	FootClass *fc = cpp_ptr->Member; void *fr = cnc_team_td_member(rs_ptr); int guard = 0;
	while (fc && fr && guard++ < 64) {
		CHECK(findidx(false, fc) == findidx(true, fr), "chain member identity");
		fc = fc->Member; fr = cnc_team_td_foot_member(fr);
	}
	CHECK((fc == NULL) == (fr == NULL), "chain length");
}
static int rec_map(bool rs, void *p, int kind) {
	(void)kind;
	if (!p) return -1;
	int i = findidx(rs, p); if (i != -777) return i;
	return -777;
}
static void compare_rec(const char *tag) {
	int cn = CNC_RecN, rn = cnc_team_td_rec_count();
	CHECK(cn == rn, tag);
	int n = cn < rn ? cn : rn;
	for (int i = 0; i < n; i++) {
		checks++;
		int ci = rec_map(false, CNC_Rec[i].Obj, CNC_Rec[i].Kind);
		int ri = rec_map(true, cnc_team_td_rec_obj(i), cnc_team_td_rec_kind(i));
		if (CNC_Rec[i].Kind != cnc_team_td_rec_kind(i) || CNC_Rec[i].A != cnc_team_td_rec_a(i) || CNC_Rec[i].B != cnc_team_td_rec_b(i) || ci != ri) {
			failures++; std::printf("FAIL %s rec[%d] cpp(k=%d a=%lld b=%lld obj=%d) rs(k=%d a=%lld b=%lld obj=%d)\n", tag, i, CNC_Rec[i].Kind, (long long)CNC_Rec[i].A, (long long)CNC_Rec[i].B, ci, cnc_team_td_rec_kind(i), (long long)cnc_team_td_rec_a(i), (long long)cnc_team_td_rec_b(i), ri);
		}
	}
}
static void rec_reset_both(void) { CNC_RecN = 0; cnc_team_td_rec_reset(); }
// ---- factories (return table index) ----
static int mk_foot(bool rs, int kind, int id) {
	void *p = rs ? cnc_team_td_foot_new(kind, id) : (kind == RTTI_INFANTRY ? (void *)new InfantryClass(id) : kind == RTTI_UNIT ? (void *)new UnitClass(id) : (void *)new AircraftClass(id));
	if (!rs) CNC_Register((ObjectClass *)p);
	return reg(rs, p);
}
static int mk_building(bool rs, int id) { void *p = rs ? cnc_team_td_building_new(id) : (void *)new BuildingClass(id); if (!rs) CNC_Register((ObjectClass *)p); return reg(rs, p); }
static int mk_teamtype(bool rs) {
	void *p = rs ? cnc_team_td_teamtype_new() : (void *)new TeamTypeClass();
	if (rs) cnc_team_td_teamtypes_register(p); else TeamTypes.Register((TeamTypeClass *)p);
	return reg(rs, p);
}
static int mk_ttype(bool rs, int rtti) {
	void *p;
	if (rs) p = rtti == RTTI_INFANTRYTYPE ? cnc_team_td_infantrytype_new() : rtti == RTTI_UNITTYPE ? cnc_team_td_unittype_new() : rtti == RTTI_AIRCRAFTTYPE ? cnc_team_td_aircrafttype_new() : rtti == RTTI_BUILDINGTYPE ? cnc_team_td_buildingtype_new() : cnc_team_td_technotype_new(rtti);
	else { p = rtti == RTTI_INFANTRYTYPE ? (void *)new InfantryTypeClass() : rtti == RTTI_UNITTYPE ? (void *)new UnitTypeClass() : rtti == RTTI_AIRCRAFTTYPE ? (void *)new AircraftTypeClass() : rtti == RTTI_BUILDINGTYPE ? (void *)new BuildingTypeClass() : (void *)new TechnoTypeClass(); ((TechnoTypeClass *)p)->IRTTI = (RTTIType)rtti; }
	return reg(rs, p);
}
static int mk_team(bool rs, int ttidx, int houseidx) {
	void *p = rs ? cnc_team_td_new(obj(true, ttidx), obj(true, houseidx)) : (void *)new TeamClass((TeamTypeClass const *)obj(false, ttidx), (HouseClass *)obj(false, houseidx));
	return reg(rs, p);
}
static int house_idx(bool rs, int h) { void *p = rs ? cnc_team_td_house_pool(h) : (void *)&CNC_Houses[h]; return reg(rs, p); }
static int mk_housetype(bool rs, int h) { void *p = rs ? cnc_team_td_housetype_new(h) : (void *)new HouseTypeClass(); if (!rs) ((HouseTypeClass *)p)->House = (HousesType)h; return reg(rs, p); }
// ---- dispatch setters ----
static void foot_setup(bool rs, int f, int housei, int tti, int cx, int cy, int risk) {
	void *p = obj(rs, f);
	if (rs) { cnc_team_td_foot_set_active(p, 1); cnc_team_td_foot_set_strength(p, 10); cnc_team_td_foot_set_house(p, obj(true, housei)); cnc_team_td_foot_set_typeptr(p, obj(true, tti)); cnc_team_td_foot_set_coord(p, cnc_team_td_xy_coord(cx * 256 + 128, cy * 256 + 128)); cnc_team_td_foot_set_riskval(p, risk); }
	else { FootClass *q = (FootClass *)p; q->IsActive = 1; q->Strength = 10; q->House = (HouseClass *)obj(false, housei); q->TypePtr = (TechnoTypeClass const *)obj(false, tti); q->Coord = XY(cx * 256 + 128, cy * 256 + 128); q->RiskVal = risk; }
}
static void compare_foot_state(int cf, int rf, const char *tag) {
	FootClass *c = (FootClass *)obj(false, cf); void *r = obj(true, rf);
	CHECK(c->Mission == cnc_team_td_foot_mission(r), tag);
	CHECK(c->TarCom == cnc_team_td_foot_tarcom(r), tag);
	CHECK(c->NavCom == cnc_team_td_foot_navcom(r), tag);
	CHECK((int)c->IsInitiated == cnc_team_td_foot_is_initiated(r), tag);
}
static void tt_setup(bool rs, int tt, int house, int desired, int tti) {
	if (rs) { cnc_team_td_teamtype_set_house(obj(true, tt), house); cnc_team_td_teamtype_set_classcount(obj(true, tt), 1); cnc_team_td_teamtype_set_member(obj(true, tt), 0, desired, obj(true, tti)); }
	else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->House = (HousesType)house; q->ClassCount = 1; q->DesiredNum[0] = (unsigned char)desired; q->Class[0] = (TechnoTypeClass const *)obj(false, tti); }
}
static void scenario_layout(void) {
	// `TEAM.H`'s ten flags share one packed word on the Rust side. The
	// translator would otherwise give each flag its own `u32`, inflating
	// TeamClass by 36 bytes and shifting every following field, which
	// the snapshot comparisons cannot see. The Rust struct omits the
	// vptr, so each C++ offset must exceed the Rust offset by exactly
	// `sizeof(void *)`.
	CHECK(sizeof(TeamClass) - cnc_team_td_struct_size() == sizeof(void *),
		"sizeof TeamClass (minus vptr)");
	static char const *const names[] = { "Class", "House", "Bits", "Center", "Total" };
	size_t const cpp_offsets[] = {
		offsetof(TeamClass, Class),
		offsetof(TeamClass, House),
		offsetof(TeamClass, Center) - 4,
		offsetof(TeamClass, Center),
		offsetof(TeamClass, Total),
	};
	for (int i = 0; i < (int)(sizeof names / sizeof names[0]); ++i) {
		char msg[64];
		std::snprintf(msg, sizeof msg, "offsetof TeamClass.%s (minus vptr)", names[i]);
		CHECK(cpp_offsets[i] - cnc_team_td_field_offset(i) == sizeof(void *), msg);
	}
}

static void scenario_ctor(void) {
	reset_all();
	int ctm1 = -1, ctm2 = -1, rtm1 = -1, rtm2 = -1, ctt1 = -1, rtt1 = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD); int ht = mk_housetype(rs, HOUSE_GOOD);
		if (rs) cnc_team_td_house_set_class(obj(true, hi), obj(true, ht)); else ((HouseClass *)obj(false, hi))->Class = (HouseTypeClass const *)obj(false, ht);
		int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		tt_setup(rs, tt, HOUSE_GOOD, 2, it);
		if (rs) { cnc_team_td_teamtype_set_missioncount(obj(true, tt), 1); cnc_team_td_teamtype_set_mission(obj(true, tt), 0, TMISSION_GUARD, 0); cnc_team_td_waypoint_set(3, cnc_team_td_xy_cell(5, 7)); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_GUARD; q->MissionList[0].Argument = 0; Waypoint[3] = XY_Cell(5, 7); }
		int tm = mk_team(rs, tt, hi);
		if (rs) { rtm1 = tm; rtt1 = tt; } else { ctm1 = tm; ctt1 = tt; }
		int tt2 = mk_teamtype(rs);
		tt_setup(rs, tt2, HOUSE_GOOD, 1, it);
		int tm2 = mk_team(rs, tt2, hi); if (rs) rtm2 = tm2; else ctm2 = tm2;
	}
	compare_team((TeamClass *)obj(false, ctm1), obj(true, rtm1), "ctor1");
	compare_team((TeamClass *)obj(false, ctm2), obj(true, rtm2), "ctor2");
	CHECK(Teams.Count() == cnc_team_td_teams_count(), "ctor heap count");
	int cid = TeamTypes.ID((TeamTypeClass *)obj(false, ctt1));
	CHECK(TeamClass::Number[cid] == cnc_team_td_team_number(cid), "ctor number1");
	CHECK(TeamClass::Success[cid] == cnc_team_td_team_success(cid), "ctor success1");
	CHECK(TeamClass::Number[cid] == 1, "ctor number is 1");
}
static void scenario_add_remove(void) {
	reset_all();
	int ct = -1, rt = -1; int cf[3], rf[3];
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		tt_setup(rs, tt, HOUSE_GOOD, 3, it);
		int tm = mk_team(rs, tt, hi); if (rs) rt = tm; else ct = tm;
		for (int i = 0; i < 3; i++) { int f = mk_foot(rs, RTTI_INFANTRY, 200 + i); foot_setup(rs, f, hi, it, 10 + i, 10, 3 + i * 2); if (rs) rf[i] = f; else cf[i] = f; }
		rec_reset_both();
		for (int i = 0; i < 3; i++) { int r = rs ? cnc_team_td_add(obj(true, tm), obj(true, rf[i])) : (((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, cf[i])) ? 1 : 0); CHECK(r == 1, "add x3"); }
		// rejections: strength 0, limbo, wrong house, sticky mission, in radio contact
		int bads = mk_foot(rs, RTTI_INFANTRY, 210 + side); foot_setup(rs, bads, hi, it, 10, 10, 1);
		if (rs) cnc_team_td_foot_set_strength(obj(true, bads), 0); else ((FootClass *)obj(false, bads))->Strength = 0;
		CHECK((rs ? cnc_team_td_add(obj(true, tm), obj(true, bads)) : (((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, bads)) ? 1 : 0)) == 0, "add strength0");
		int badl = mk_foot(rs, RTTI_INFANTRY, 220 + side); foot_setup(rs, badl, hi, it, 10, 10, 1);
		if (rs) cnc_team_td_foot_set_limbo(obj(true, badl), 1); else ((FootClass *)obj(false, badl))->IsInLimbo = 1;
		CHECK((rs ? cnc_team_td_add(obj(true, tm), obj(true, badl)) : (((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, badl)) ? 1 : 0)) == 0, "add limbo");
		int badh = mk_foot(rs, RTTI_INFANTRY, 230 + side); int hi2 = house_idx(rs, HOUSE_BAD); foot_setup(rs, badh, hi2, it, 10, 10, 1);
		CHECK((rs ? cnc_team_td_add(obj(true, tm), obj(true, badh)) : (((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, badh)) ? 1 : 0)) == 0, "add house");
		int badm = mk_foot(rs, RTTI_INFANTRY, 240 + side); foot_setup(rs, badm, hi, it, 10, 10, 1);
		if (rs) cnc_team_td_foot_set_mission(obj(true, badm), MISSION_STICKY); else ((FootClass *)obj(false, badm))->Mission = MISSION_STICKY;
		CHECK((rs ? cnc_team_td_add(obj(true, tm), obj(true, badm)) : (((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, badm)) ? 1 : 0)) == 0, "add sticky");
		int badr = mk_foot(rs, RTTI_INFANTRY, 250 + side); foot_setup(rs, badr, hi, it, 10, 10, 1);
		if (rs) cnc_team_td_foot_set_inradio(obj(true, badr), 1); else ((FootClass *)obj(false, badr))->InRadio = true;
		CHECK((rs ? cnc_team_td_add(obj(true, tm), obj(true, badr)) : (((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, badr)) ? 1 : 0)) == 0, "add inradio");
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "add x3");
	compare_rec("add rec");
	for (int i = 0; i < 3; i++) compare_foot_state(cf[i], rf[i], "foot after add");
	{
		TeamClass *t = (TeamClass *)obj(false, ct);
		rec_reset_both();
		CHECK(t->Remove((FootClass *)obj(false, cf[1])), "cpp remove mid");
		CHECK(cnc_team_td_remove(obj(true, rt), obj(true, rf[1]), -1) == 1, "rs remove mid");
		compare_team(t, obj(true, rt), "after mid remove");
		compare_rec("remove mid rec");
		for (int i = 0; i < 3; i++) compare_foot_state(cf[i], rf[i], "foot after mid remove");
		CHECK(t->Remove((FootClass *)obj(false, cf[0])), "cpp remove first");
		CHECK(cnc_team_td_remove(obj(true, rt), obj(true, rf[0]), -1) == 1, "rs remove first");
		compare_team(t, obj(true, rt), "after first remove");
		for (int i = 0; i < 3; i++) compare_foot_state(cf[i], rf[i], "foot after first remove");
		CHECK(t->Remove((FootClass *)obj(false, cf[1])), "cpp remove nonmember");
		CHECK(cnc_team_td_remove(obj(true, rt), obj(true, rf[1]), -1) == 1, "rs remove nonmember");
		compare_team(t, obj(true, rt), "after nonmember remove");
	}
}
static void scenario_assign_target(void) {
	reset_all();
	int ct = -1, rt = -1; int cf = -1, rf = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		tt_setup(rs, tt, HOUSE_GOOD, 2, it);
		int tm = mk_team(rs, tt, hi); int f = mk_foot(rs, RTTI_INFANTRY, 300 + side); foot_setup(rs, f, hi, it, 10, 10, 1);
		unsigned int oldt = rs ? cnc_team_td_as_target_cell(cnc_team_td_xy_cell(20, 20)) : As_Target(XY_Cell(20, 20));
		unsigned int newt = rs ? cnc_team_td_as_target_cell(cnc_team_td_xy_cell(30, 30)) : As_Target(XY_Cell(30, 30));
		if (rs) { rf = f; rt = tm; cnc_team_td_add(obj(true, tm), obj(true, f)); cnc_team_td_foot_set_tarcom(obj(true, f), oldt); cnc_team_td_foot_set_navcom(obj(true, f), oldt); cnc_team_td_team_set_target(obj(true, tm), oldt); cnc_team_td_team_set_mission_target(obj(true, tm), oldt); }
		else { cf = f; ct = tm; TeamClass *t = (TeamClass *)obj(false, tm); t->Add((FootClass *)obj(false, f)); ((FootClass *)obj(false, f))->TarCom = (TARGET)oldt; ((FootClass *)obj(false, f))->NavCom = (TARGET)oldt; t->Target = (TARGET)oldt; t->MissionTarget = (TARGET)oldt; }
		rec_reset_both();
		if (rs) cnc_team_td_assign_mission_target(obj(true, tm), newt); else ((TeamClass *)obj(false, tm))->Assign_Mission_Target((TARGET)newt);
		unsigned int ovr = rs ? cnc_team_td_as_target_cell(cnc_team_td_xy_cell(40, 40)) : As_Target(XY_Cell(40, 40));
		if (rs) cnc_team_td_team_set_target(obj(true, tm), ovr); else ((TeamClass *)obj(false, tm))->Target = (TARGET)ovr;
		rec_reset_both();
		unsigned int new2 = rs ? cnc_team_td_as_target_cell(cnc_team_td_xy_cell(50, 50)) : As_Target(XY_Cell(50, 50));
		if (rs) cnc_team_td_assign_mission_target(obj(true, tm), new2); else ((TeamClass *)obj(false, tm))->Assign_Mission_Target((TARGET)new2);
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "assign_target");
	compare_foot_state(cf, rf, "assign foot");
	compare_rec("assign rec");
}
static void scenario_calc_center(void) {
	reset_all();
	int16_t cc = 0, cm = 0, rc = 0, rm = 0;
	int ct = -1, rt = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		tt_setup(rs, tt, HOUSE_GOOD, 3, it);
		if (rs) { cnc_team_td_teamtype_set_missioncount(obj(true, tt), 1); cnc_team_td_teamtype_set_mission(obj(true, tt), 0, TMISSION_GUARD, 0); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_GUARD; q->MissionList[0].Argument = 0; }
		int tm = mk_team(rs, tt, hi); if (rs) rt = tm; else ct = tm;
		int f1 = mk_foot(rs, RTTI_INFANTRY, 400 + side); foot_setup(rs, f1, hi, it, 10, 10, 1);
		int f2 = mk_foot(rs, RTTI_INFANTRY, 410 + side); foot_setup(rs, f2, hi, it, 14, 10, 1);
		int f3 = mk_foot(rs, RTTI_INFANTRY, 420 + side); foot_setup(rs, f3, hi, it, 100, 100, 1);
		if (rs) { cnc_team_td_add(obj(true, tm), obj(true, f1)); cnc_team_td_add(obj(true, tm), obj(true, f2)); cnc_team_td_add(obj(true, tm), obj(true, f3)); cnc_team_td_foot_set_initiated(obj(true, f2), 1); cnc_team_td_team_set_target(obj(true, tm), cnc_team_td_as_target_cell(cnc_team_td_xy_cell(20, 10))); }
		else { TeamClass *t = (TeamClass *)obj(false, tm); t->Add((FootClass *)obj(false, f1)); t->Add((FootClass *)obj(false, f2)); t->Add((FootClass *)obj(false, f3)); ((FootClass *)obj(false, f2))->IsInitiated = 1; t->Target = As_Target(XY_Cell(20, 10)); }
		if (rs) cnc_team_td_calc_center(obj(true, tm), &rc, &rm); else ((TeamClass const *)obj(false, tm))->Calc_Center(cc, cm);
		if (rs) CHECK(rc == cc && rm == cm, "calc_center values");
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "calc_center team");
}
static void scenario_ai(void) {
	reset_all();
	int ct = -1, rt = -1; int cf[2], rf[2];
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		tt_setup(rs, tt, HOUSE_GOOD, 2, it);
		if (rs) { cnc_team_td_teamtype_set_missioncount(obj(true, tt), 1); cnc_team_td_teamtype_set_mission(obj(true, tt), 0, TMISSION_GUARD, 0); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_GUARD; q->MissionList[0].Argument = 0; }
		int tm = mk_team(rs, tt, hi); if (rs) rt = tm; else ct = tm;
		for (int i = 0; i < 2; i++) { int f = mk_foot(rs, RTTI_INFANTRY, 500 + i); foot_setup(rs, f, hi, it, 12 + i * 2, 12, 2); if (rs) { rf[i] = f; cnc_team_td_infantry_register(obj(true, f)); cnc_team_td_infantry_set_class(obj(true, f), obj(true, it)); } else { cf[i] = f; Infantry.Register((InfantryClass *)obj(false, f)); ((InfantryClass *)obj(false, f))->Class = (InfantryTypeClass const *)obj(false, it); } }
		if (rs) { cnc_team_td_team_set_flags(obj(true, tm), 2048 | 512 | 64 | 8); cnc_team_td_team_set_suspend_timer(obj(true, tm), 1000); }
		else { TeamClass *t = (TeamClass *)obj(false, tm); t->Suspended = 1; t->IsNextMission = 1; t->IsAltered = 1; t->IsUnderStrength = 1; t->SuspendTimer = 1000; }
		if (rs) cnc_team_td_ai(obj(true, tm)); else ((TeamClass *)obj(false, tm))->AI();
		if (rs) { cnc_team_td_frame_set(2000); cnc_team_td_ai(obj(true, tm)); cnc_team_td_ai(obj(true, tm)); cnc_team_td_ai(obj(true, tm)); cnc_team_td_ai(obj(true, tm)); }
		else { Frame = 2000; ((TeamClass *)obj(false, tm))->AI(); ((TeamClass *)obj(false, tm))->AI(); ((TeamClass *)obj(false, tm))->AI(); ((TeamClass *)obj(false, tm))->AI(); }
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "ai team");
	for (int i = 0; i < 2; i++) compare_foot_state(cf[i], rf[i], "ai foot");
	compare_rec("ai rec");
}
static void scenario_missions(void) {
	reset_all();
	int ct = -1, rt = -1; int cf = -1, rf = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		tt_setup(rs, tt, HOUSE_GOOD, 1, it);
		if (rs) { cnc_team_td_teamtype_set_missioncount(obj(true, tt), 1); cnc_team_td_teamtype_set_mission(obj(true, tt), 0, TMISSION_ATTACKBASE, 10); cnc_team_td_waypoint_set(5, cnc_team_td_xy_cell(30, 30)); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_ATTACKBASE; q->MissionList[0].Argument = 10; Waypoint[5] = XY_Cell(30, 30); }
		int tm = mk_team(rs, tt, hi); int f = mk_foot(rs, RTTI_INFANTRY, 600 + side); foot_setup(rs, f, hi, it, 10, 10, 1);
		if (rs) { rf = f; rt = tm; cnc_team_td_add(obj(true, tm), obj(true, f)); cnc_team_td_foot_set_initiated(obj(true, f), 1); cnc_team_td_foot_set_greatest(obj(true, f), cnc_team_td_as_target_cell(cnc_team_td_xy_cell(15, 15))); cnc_team_td_team_set_flags(obj(true, tm), 256 | 4 | 2 | 512); cnc_team_td_team_set_current_mission(obj(true, tm), -1); cnc_team_td_team_set_center(obj(true, tm), cnc_team_td_xy_cell(10, 10)); }
		else { cf = f; ct = tm; TeamClass *t = (TeamClass *)obj(false, tm); t->Add((FootClass *)obj(false, f)); ((FootClass *)obj(false, f))->IsInitiated = 1; ((FootClass *)obj(false, f))->GreatestThreatVal = As_Target(XY_Cell(15, 15)); t->IsMoving = 1; t->IsFullStrength = 1; t->IsHasBeen = 1; t->IsNextMission = 1; t->IsUnderStrength = 0; t->IsAltered = 0; t->IsReforming = 0; t->Suspended = 0; t->IsForcedActive = 0; t->IsLagging = 0; t->CurrentMission = -1; t->Center = XY_Cell(10, 10); }
		// ATTACKBASE: mission advance, greatest-threat target, Coordinate_Attack
		if (rs) cnc_team_td_ai(obj(true, tm)); else ((TeamClass *)obj(false, tm))->AI();
		// UNLOAD: attached member unloads
		if (rs) { cnc_team_td_teamtype_set_mission(obj(true, tt), 0, TMISSION_UNLOAD, 10); cnc_team_td_foot_set_attached(obj(true, f), obj(true, f)); }
		else { ((TeamTypeClass *)obj(false, tt))->MissionList[0].Mission = TMISSION_UNLOAD; ((TeamTypeClass *)obj(false, tt))->MissionList[0].Argument = 10; ((FootClass *)obj(false, f))->Attached = (FootClass *)obj(false, f); }
		if (rs) cnc_team_td_ai(obj(true, tm)); else ((TeamClass *)obj(false, tm))->AI();
		// MOVE: waypoint target via mission advance, Coordinate_Move
		if (rs) { cnc_team_td_teamtype_set_mission(obj(true, tt), 0, TMISSION_MOVE, 5); cnc_team_td_team_set_flags(obj(true, tm), 256 | 4 | 2 | 512); cnc_team_td_team_set_current_mission(obj(true, tm), -1); cnc_team_td_foot_set_attached(obj(true, f), 0); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->MissionList[0].Mission = TMISSION_MOVE; q->MissionList[0].Argument = 5; TeamClass *t = (TeamClass *)obj(false, tm); t->IsMoving = 1; t->IsFullStrength = 1; t->IsHasBeen = 1; t->IsNextMission = 1; t->IsUnderStrength = 0; t->IsAltered = 0; t->IsReforming = 0; t->Suspended = 0; t->IsForcedActive = 0; t->IsLagging = 0; t->CurrentMission = -1; ((FootClass *)obj(false, f))->Attached = 0; }
		if (rs) cnc_team_td_ai(obj(true, tm)); else ((TeamClass *)obj(false, tm))->AI();
	}
	compare_team((TeamClass *)obj(false, ct), obj(true, rt), "missions team");
	compare_foot_state(cf, rf, "missions foot");
	compare_rec("missions rec");
}
static void scenario_misc(void) {
	reset_all();
	int ct = -1, rt = -1; int cf = -1, rf = -1; int cs = -1, rsx = -1;
	for (int side = 0; side < 2; side++) {
		bool rs = side == 1;
		int hi = house_idx(rs, HOUSE_GOOD); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		int tt = mk_teamtype(rs);
		tt_setup(rs, tt, HOUSE_GOOD, 1, it);
		if (rs) { cnc_team_td_teamtype_set_missioncount(obj(true, tt), 1); cnc_team_td_teamtype_set_mission(obj(true, tt), 0, TMISSION_MOVE, 5); }
		else { TeamTypeClass *q = (TeamTypeClass *)obj(false, tt); q->MissionCount = 1; q->MissionList[0].Mission = TMISSION_MOVE; q->MissionList[0].Argument = 5; }
		int tm = mk_team(rs, tt, hi); int f = mk_foot(rs, RTTI_INFANTRY, 700 + side); foot_setup(rs, f, hi, it, 10, 10, 1);
		int src = mk_foot(rs, RTTI_UNIT, 710 + side); foot_setup(rs, src, hi, it, 15, 15, 1);
		if (rs) { rf = f; rt = tm; rsx = src; cnc_team_td_add(obj(true, tm), obj(true, f)); cnc_team_td_team_set_flags(obj(true, tm), 256); cnc_team_td_team_set_target(obj(true, tm), cnc_team_td_as_target_cell(cnc_team_td_xy_cell(9, 9))); cnc_team_td_team_set_mission_target(obj(true, tm), cnc_team_td_as_target_cell(cnc_team_td_xy_cell(9, 9))); }
		else { cf = f; ct = tm; cs = src; TeamClass *t = (TeamClass *)obj(false, tm); t->Add((FootClass *)obj(false, f)); t->IsMoving = 1; t->IsForcedActive = 0; t->IsHasBeen = 0; t->IsFullStrength = 0; t->IsUnderStrength = 0; t->IsReforming = 0; t->IsLagging = 0; t->IsAltered = 0; t->IsNextMission = 0; t->Suspended = 0; t->Target = As_Target(XY_Cell(9, 9)); t->MissionTarget = As_Target(XY_Cell(9, 9)); }
		// Detach matching target clears Target/MissionTarget
		unsigned int dt = rs ? cnc_team_td_as_target_cell(cnc_team_td_xy_cell(9, 9)) : As_Target(XY_Cell(9, 9));
		if (rs) cnc_team_td_detach(obj(true, tm), dt, 1); else ((TeamClass *)obj(false, tm))->Detach((TARGET)dt, true);
		// Took_Damage: enemy source becomes Target when moving (source not a member)
		rec_reset_both();
		if (rs) cnc_team_td_took_damage(obj(true, tm), obj(true, f), RESULT_LIGHT, obj(true, src)); else ((TeamClass *)obj(false, tm))->Took_Damage((FootClass *)obj(false, f), RESULT_LIGHT, (TechnoClass *)obj(false, src));
		// Is_A_Member via took_damage with member source: no retarget
		if (rs) { cnc_team_td_team_set_target(obj(true, tm), 0); rec_reset_both(); cnc_team_td_took_damage(obj(true, tm), obj(true, f), RESULT_LIGHT, obj(true, f)); }
		else { ((TeamClass *)obj(false, tm))->Target = TARGET_NONE; rec_reset_both(); ((TeamClass *)obj(false, tm))->Took_Damage((FootClass *)obj(false, f), RESULT_LIGHT, (TechnoClass *)obj(false, f)); }
		// RESULT_NONE: no change
		if (rs) cnc_team_td_took_damage(obj(true, tm), obj(true, f), RESULT_NONE, obj(true, src)); else ((TeamClass *)obj(false, tm))->Took_Damage((FootClass *)obj(false, f), RESULT_NONE, (TechnoClass *)obj(false, src));
		(void)cs; (void)rsx;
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
		int hi = house_idx(rs, HOUSE_GOOD); int it = mk_ttype(rs, RTTI_INFANTRYTYPE);
		for (int k = 0; k < 2; k++) {
			int tt = mk_teamtype(rs);
			tt_setup(rs, tt, HOUSE_GOOD, 1, it);
			if (rs) cnc_team_td_teamtype_set_priority(obj(true, tt), k == 0 ? 3 : 9);
			else ((TeamTypeClass *)obj(false, tt))->RecruitPriority = k == 0 ? 3 : 9;
			int tm = mk_team(rs, tt, hi);
			int f = mk_foot(rs, RTTI_INFANTRY, 800 + side * 10 + k); foot_setup(rs, f, hi, it, 10, 10, 1);
			if (rs) { if (k == 0) rt1 = tm; else rt2 = tm; cnc_team_td_add(obj(true, tm), obj(true, f)); }
			else { if (k == 0) ct1 = tm; else ct2 = tm; ((TeamClass *)obj(false, tm))->Add((FootClass *)obj(false, f)); }
		}
		if (rs) cnc_team_td_suspend_teams(5);
		else TeamClass::Suspend_Teams(5);
	}
	compare_team((TeamClass *)obj(false, ct1), obj(true, rt1), "suspend low team");
	compare_team((TeamClass *)obj(false, ct2), obj(true, rt2), "suspend high team");
	compare_rec("suspend rec");
}
int main(void) {
	scenario_layout();
	scenario_ctor();
	scenario_add_remove();
	scenario_assign_target();
	scenario_calc_center();
	scenario_ai();
	scenario_missions();
	scenario_misc();
	scenario_suspend();
	std::printf("checks=%d failures=%d\n", checks, failures);
	return failures ? 1 : 0;
}
