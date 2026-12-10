// Differential test: `UnitClass` from TIBERIANDAWN/UNIT.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/unit_td/`; the Rust side is `rust/cnc_unit_td`. Both are
// driven with the same fixture state (unit-type table entries, map cells,
// GameToPlay) and every observable -- constructor fields, type/RTTI
// answers, validate/target identity, sort/target coords, pip/crew counts,
// flag attach/remove, limbo, harvest/attack mission early-outs, the
// tiberium cell check and the recoil/turret pixel adjustments -- is
// compared field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * the constructor copies Ammo/IsCloakable from the type entry and
//     starts Flagged at HOUSE_NONE;
//   * `Validate`/`As_Target` go through `Units.ID` (the stub vector's
//     slot-address comparison answers -1 on both sides);
//   * `Sort_Y` adds the shipped lepton offsets, hover-tethered aside;
//   * `Pip_Count` reads How_Many (transporter) or the harvest fraction,
//     both recorder-backed here;
//   * `Crew_Type` with no weapon answers INFANTRY_C1 (Random_Pick low);
//   * `Flag_Attach`/`Flag_Remove` toggle Flagged exactly once;
//   * `Mission_Harvest` on a non-harvester answers TICKS_PER_SECOND*30
//     and `Mission_Attack` on a non-gunboat defers to TarCom (0);
//   * `Tiberium_Check` rewrites the centre cell and answers
//     OverlayData+1 on a tiberium land cell inside the map bounds;
//   * `Recoil_Adjust`/`Turret_Adjust` are pure per-direction pixel math.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "unit.h"
void Recoil_Adjust(DirType dir, int &x, int &y);
void Turret_Adjust(DirType dir, int &x, int &y);

// C ABI of the Rust translation.
extern "C" {
void *cnc_unit_td_new(int type_, int house);
void cnc_unit_td_destroy(void *unit);
int cnc_unit_td_to_type(void *unit);
int cnc_unit_td_what_am_i(void *unit);
int cnc_unit_td_validate(void *unit);
int cnc_unit_td_as_target(void *unit);
void cnc_unit_td_units_add(void *unit);
void cnc_unit_td_units_clear(void);
int cnc_unit_td_units_count(void);
void cnc_unit_td_set_coord(void *unit, uint32_t value);
uint32_t cnc_unit_td_get_coord(void *unit);
void cnc_unit_td_set_is_tethered(void *unit, uint32_t value);
void cnc_unit_td_set_is_in_limbo(void *unit, uint32_t value);
uint32_t cnc_unit_td_sort_y(void *unit);
uint32_t cnc_unit_td_target_coord(void *unit);
int cnc_unit_td_pip_count(void *unit);
int cnc_unit_td_crew_type(void *unit);
bool cnc_unit_td_can_player_move(void *unit);
bool cnc_unit_td_limbo(void *unit);
bool cnc_unit_td_flag_attach(void *unit, int house);
bool cnc_unit_td_flag_remove(void *unit);
int cnc_unit_td_get_flagged(void *unit);
void cnc_unit_td_set_flagged(void *unit, int value);
int cnc_unit_td_get_ammo(void *unit);
uint32_t cnc_unit_td_get_is_cloakable(void *unit);
int cnc_unit_td_mission_harvest(void *unit);
int cnc_unit_td_mission_attack(void *unit);
int cnc_unit_td_tiberium_check(void *unit, int16_t *center, int x, int y);
void cnc_unit_td_recoil_adjust(int dir, int *x, int *y);
void cnc_unit_td_turret_adjust(int dir, int *x, int *y);
void cnc_unit_td_read_ini(char *buffer);
void cnc_unit_td_set_unittype_type(int index, int value);
void cnc_unit_td_set_unittype_primary(int index, int value);
void cnc_unit_td_set_unittype_maxammo(int index, int value);
void cnc_unit_td_set_unittype_is_cloakable(int index, uint32_t value);
void cnc_unit_td_set_unittype_is_transporter(int index, uint32_t value);
void cnc_unit_td_set_unittype_is_to_harvest(int index, uint32_t value);
void cnc_unit_td_set_map_bounds(int x, int y, int w, int h);
void cnc_unit_td_set_cell_land(int16_t cell, int land);
void cnc_unit_td_set_cell_overlay_data(int16_t cell, int value);
void cnc_unit_td_set_game_to_play(int value);
}

static int checks = 0;
static int failures = 0;

#define CHECK_EQ(a, b) do { \
	checks++; \
	auto _a = (a); \
	auto _b = (b); \
	if (!(_a == _b)) { \
		failures++; \
		if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); \
	} \
} while (0)

int main(void)
{
	// --- Recoil_Adjust / Turret_Adjust: pure per-direction pixel math. ---
	static const DirType dirs[] = {DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W, DIR_NW};
	for (size_t i = 0; i < sizeof(dirs) / sizeof(dirs[0]); i++) {
		int cx = 10, cy = 20, rx = 10, ry = 20;
		Recoil_Adjust(dirs[i], cx, cy);
		cnc_unit_td_recoil_adjust((int)dirs[i], &rx, &ry);
		CHECK_EQ(cx, rx);
		CHECK_EQ(cy, ry);

		int tx = -5, ty = 7, ux = -5, uy = 7;
		Turret_Adjust(dirs[i], tx, ty);
		cnc_unit_td_turret_adjust((int)dirs[i], &ux, &uy);
		CHECK_EQ(tx, ux);
		CHECK_EQ(ty, uy);
	}

	// --- Constructor: Ammo/IsCloakable copied from the type entry. ---
	const int tidx = 3;
	UnitTypes[tidx].Type = UNIT_APC;
	UnitTypes[tidx].MaxAmmo = 7;
	UnitTypes[tidx].IsCloakable = 1;
	UnitTypes[tidx].Primary = WEAPON_NONE;
	UnitTypes[tidx].IsTransporter = 0;
	UnitTypes[tidx].IsToHarvest = 0;
	cnc_unit_td_set_unittype_type(tidx, UNIT_APC);
	cnc_unit_td_set_unittype_maxammo(tidx, 7);
	cnc_unit_td_set_unittype_is_cloakable(tidx, 1);
	cnc_unit_td_set_unittype_primary(tidx, WEAPON_NONE);
	cnc_unit_td_set_unittype_is_transporter(tidx, 0);
	cnc_unit_td_set_unittype_is_to_harvest(tidx, 0);

	UnitClass *cpp_unit = new UnitClass((UnitType)tidx, HOUSE_GOOD);
	void *rs_unit = cnc_unit_td_new(tidx, HOUSE_GOOD);

	CHECK_EQ((int)cpp_unit->Ammo, cnc_unit_td_get_ammo(rs_unit));
	CHECK_EQ(7, cnc_unit_td_get_ammo(rs_unit));
	CHECK_EQ((int)cpp_unit->IsCloakable, (int)cnc_unit_td_get_is_cloakable(rs_unit));
	CHECK_EQ(1, (int)cnc_unit_td_get_is_cloakable(rs_unit));
	CHECK_EQ((int)(UnitType)*cpp_unit, cnc_unit_td_to_type(rs_unit));
	CHECK_EQ((int)UNIT_APC, cnc_unit_td_to_type(rs_unit));
	CHECK_EQ((int)cpp_unit->What_Am_I(), cnc_unit_td_what_am_i(rs_unit));
	CHECK_EQ((int)RTTI_UNIT, cnc_unit_td_what_am_i(rs_unit));
	CHECK_EQ((int)cpp_unit->Flagged, cnc_unit_td_get_flagged(rs_unit));
	CHECK_EQ((int)HOUSE_NONE, cnc_unit_td_get_flagged(rs_unit));

	// --- Validate / As_Target through the Units vector. ---
	Units.Clear();
	cnc_unit_td_units_clear();
	CHECK_EQ(cpp_unit->Validate(), cnc_unit_td_validate(rs_unit));
	CHECK_EQ((int)cpp_unit->As_Target(), cnc_unit_td_as_target(rs_unit));
	Units.Add(cpp_unit);
	cnc_unit_td_units_add(rs_unit);
	CHECK_EQ(Units.Count(), cnc_unit_td_units_count());
	CHECK_EQ(1, cnc_unit_td_units_count());
	CHECK_EQ(cpp_unit->Validate(), cnc_unit_td_validate(rs_unit));
	CHECK_EQ((int)cpp_unit->As_Target(), cnc_unit_td_as_target(rs_unit));

	// --- Sort_Y / Target_Coord. ---
	cpp_unit->Coord = 0x12345678UL;
	cnc_unit_td_set_coord(rs_unit, 0x12345678U);
	CHECK_EQ((long long)cpp_unit->Sort_Y(), (long long)cnc_unit_td_sort_y(rs_unit));
	CHECK_EQ((long long)(0x12345678UL + 0x00800000UL), (long long)cnc_unit_td_sort_y(rs_unit));
	CHECK_EQ((long long)cpp_unit->Target_Coord(), (long long)cnc_unit_td_target_coord(rs_unit));
	CHECK_EQ((long long)0x12345678UL, (long long)cnc_unit_td_target_coord(rs_unit));

	UnitTypes[tidx].Type = UNIT_HOVER;
	cnc_unit_td_set_unittype_type(tidx, UNIT_HOVER);
	cpp_unit->IsTethered = 1;
	cnc_unit_td_set_is_tethered(rs_unit, 1);
	CHECK_EQ((long long)cpp_unit->Sort_Y(), (long long)cnc_unit_td_sort_y(rs_unit));
	CHECK_EQ((long long)((0x12345678UL + 0xFF800000UL) & 0xFFFFFFFFUL), (long long)cnc_unit_td_sort_y(rs_unit));
	cpp_unit->IsTethered = 0;
	cnc_unit_td_set_is_tethered(rs_unit, 0);
	UnitTypes[tidx].Type = UNIT_APC;
	cnc_unit_td_set_unittype_type(tidx, UNIT_APC);

	// --- Pip_Count / Crew_Type / Can_Player_Move. ---
	CHECK_EQ(cpp_unit->Pip_Count(), cnc_unit_td_pip_count(rs_unit));
	UnitTypes[tidx].IsTransporter = 1;
	cnc_unit_td_set_unittype_is_transporter(tidx, 1);
	CHECK_EQ(cpp_unit->Pip_Count(), cnc_unit_td_pip_count(rs_unit));
	UnitTypes[tidx].IsTransporter = 0;
	UnitTypes[tidx].IsToHarvest = 1;
	cnc_unit_td_set_unittype_is_transporter(tidx, 0);
	cnc_unit_td_set_unittype_is_to_harvest(tidx, 1);
	CHECK_EQ(cpp_unit->Pip_Count(), cnc_unit_td_pip_count(rs_unit));
	CHECK_EQ(0, cnc_unit_td_pip_count(rs_unit));

	CHECK_EQ((int)cpp_unit->Crew_Type(), cnc_unit_td_crew_type(rs_unit));
	CHECK_EQ((int)INFANTRY_C1, cnc_unit_td_crew_type(rs_unit));
	UnitTypes[tidx].Primary = (WeaponType)0;
	cnc_unit_td_set_unittype_primary(tidx, 0);
	CHECK_EQ((int)cpp_unit->Crew_Type(), cnc_unit_td_crew_type(rs_unit));

	CHECK_EQ((int)cpp_unit->Can_Player_Move(), (int)cnc_unit_td_can_player_move(rs_unit));

	// --- Flag_Attach / Flag_Remove toggle exactly once. ---
	CHECK_EQ((int)cpp_unit->Flag_Attach(HOUSE_GOOD), (int)cnc_unit_td_flag_attach(rs_unit, HOUSE_GOOD));
	CHECK_EQ(1, (int)cnc_unit_td_flag_attach(rs_unit, HOUSE_GOOD) == false);
	CHECK_EQ((int)cpp_unit->Flagged, cnc_unit_td_get_flagged(rs_unit));
	CHECK_EQ((int)HOUSE_GOOD, cnc_unit_td_get_flagged(rs_unit));
	CHECK_EQ((int)cpp_unit->Flag_Attach(HOUSE_BAD), (int)cnc_unit_td_flag_attach(rs_unit, HOUSE_BAD));
	CHECK_EQ((int)cpp_unit->Flag_Remove(), (int)cnc_unit_td_flag_remove(rs_unit));
	CHECK_EQ((int)HOUSE_NONE, cnc_unit_td_get_flagged(rs_unit));
	CHECK_EQ((int)cpp_unit->Flag_Remove(), (int)cnc_unit_td_flag_remove(rs_unit));
	CHECK_EQ((int)cpp_unit->Flag_Attach(HOUSE_NONE), (int)cnc_unit_td_flag_attach(rs_unit, HOUSE_NONE));

	// --- Limbo with IsInLimbo preset (recorder answers true). ---
	cpp_unit->IsInLimbo = 1;
	cnc_unit_td_set_is_in_limbo(rs_unit, 1);
	CHECK_EQ((int)cpp_unit->Limbo(), (int)cnc_unit_td_limbo(rs_unit));
	CHECK_EQ(1, (int)cnc_unit_td_limbo(rs_unit));

	// --- Mission early-outs. ---
	UnitTypes[tidx].IsToHarvest = 0;
	cnc_unit_td_set_unittype_is_to_harvest(tidx, 0);
	CHECK_EQ(cpp_unit->Mission_Harvest(), cnc_unit_td_mission_harvest(rs_unit));
	CHECK_EQ(TICKS_PER_SECOND * 30, cnc_unit_td_mission_harvest(rs_unit));
	CHECK_EQ(cpp_unit->Mission_Attack(), cnc_unit_td_mission_attack(rs_unit));
	CHECK_EQ(0, cnc_unit_td_mission_attack(rs_unit));

	// --- Tiberium_Check over the fixture map. ---
	GameToPlay = (GameType)1;
	cnc_unit_td_set_game_to_play(1);
	Map.MapCellX = 0;
	Map.MapCellY = 0;
	Map.MapCellWidth = 64;
	Map.MapCellHeight = 64;
	cnc_unit_td_set_map_bounds(0, 0, 64, 64);
	CELL center_cpp = (CELL)((20 << 6) | 10);
	CELL target_cell = (CELL)((22 << 6) | 11);
	Map[target_cell].Land = LAND_TIBERIUM;
	Map[target_cell].OverlayData = 4;
	cnc_unit_td_set_cell_land(target_cell, LAND_TIBERIUM);
	cnc_unit_td_set_cell_overlay_data(target_cell, 4);
	int16_t center_rs = (int16_t)center_cpp;
	CHECK_EQ(cpp_unit->Tiberium_Check(center_cpp, 1, 2),
	         cnc_unit_td_tiberium_check(rs_unit, &center_rs, 1, 2));
	CHECK_EQ((int)target_cell, (int)center_cpp);
	CHECK_EQ((int)target_cell, (int)center_rs);

	CELL oob_cpp = (CELL)((20 << 6) | 10);
	int16_t oob_rs = (int16_t)oob_cpp;
	CHECK_EQ(cpp_unit->Tiberium_Check(oob_cpp, -100, 0),
	         cnc_unit_td_tiberium_check(rs_unit, &oob_rs, -100, 0));
	CHECK_EQ((int)oob_cpp, (int)oob_rs);

	// --- Read_INI with an empty profile answer creates nothing. ---
	Units.Clear();
	cnc_unit_td_units_clear();
	char buf_cpp[8192];
	char buf_rs[8192];
	std::memset(buf_cpp, 0, sizeof(buf_cpp));
	std::memset(buf_rs, 0, sizeof(buf_rs));
	std::strcpy(buf_cpp, "UNITS");
	std::strcpy(buf_rs, "UNITS");
	UnitClass::Read_INI(buf_cpp);
	cnc_unit_td_read_ini(buf_rs);
	CHECK_EQ(Units.Count(), cnc_unit_td_units_count());
	CHECK_EQ(0, cnc_unit_td_units_count());

	delete cpp_unit;
	cnc_unit_td_destroy(rs_unit);

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
