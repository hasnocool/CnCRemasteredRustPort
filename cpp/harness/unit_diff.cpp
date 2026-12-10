// Differential test: `UnitClass` from REDALERT/UNIT.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/unit/`; the Rust side is `rust/cnc_unit`. Both are
// driven with the same fixture state (unit-type table entries, map
// cells) and every observable -- constructor fields, type/RTTI answers,
// target identity, sort coord, pip/crew counts, flag attach/remove,
// limbo, harvest/move mission early-outs, the tiberium cell check and
// the recoil pixel adjustment -- is compared field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * the constructor copies Ammo/IsCloakable from the type entry and
//     starts Flagged at HOUSE_NONE;
//   * `As_Target` goes through the recorder target build (KIND_CELL);
//   * `Sort_Y` adds the shipped 0x800000 lepton offset;
//   * `Pip_Count` reads Max_Passengers (transporter) or the harvest
//     fraction, both recorder-backed here;
//   * `Crew_Type` with no weapon answers INFANTRY_C7 (Percent_Chance
//     recorder low);
//   * `Flag_Attach`/`Flag_Remove` toggle Flagged exactly once;
//   * `Mission_Harvest` on a non-harvester answers 15*30 and
//     `Mission_Move` defers to the Foot recorder (0);
//   * `Tiberium_Check` rewrites the centre cell before the
//     session/zone answers.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "unit.h"
void Recoil_Adjust(DirType dir, int &x, int &y);

// C ABI of the Rust translation.
extern "C" {
void *cnc_unit_new(int type_, int house);
void cnc_unit_destroy(void *unit);
int cnc_unit_to_type(void *unit);
int cnc_unit_what_am_i(void *unit);
int cnc_unit_as_target(void *unit);
void cnc_unit_units_add(void *unit);
void cnc_unit_units_clear(void);
int cnc_unit_units_count(void);
void cnc_unit_set_coord(void *unit, uint32_t value);
uint32_t cnc_unit_get_coord(void *unit);
uint32_t cnc_unit_get_is_in_limbo(void *unit);
uint32_t cnc_unit_sort_y(void *unit);
int cnc_unit_pip_count(void *unit);
int cnc_unit_crew_type(void *unit);
bool cnc_unit_limbo(void *unit);
bool cnc_unit_flag_attach(void *unit, int house);
bool cnc_unit_flag_remove(void *unit);
int cnc_unit_get_flagged(void *unit);
void cnc_unit_set_flagged(void *unit, int value);
int cnc_unit_get_ammo(void *unit);
uint32_t cnc_unit_get_is_cloakable(void *unit);
int cnc_unit_mission_harvest(void *unit);
int cnc_unit_mission_guard(void *unit);
int cnc_unit_mission_move(void *unit);
int cnc_unit_mission_hunt(void *unit);
int cnc_unit_tiberium_check(void *unit, int16_t *center, int x, int y);
void cnc_unit_recoil_adjust(int dir, int *x, int *y);
void cnc_unit_read_ini(void);
void cnc_unit_set_unittype_type(int index, int value);
void cnc_unit_set_unittype_maxammo(int index, int value);
void cnc_unit_set_unittype_max_strength(int index, int value);
void cnc_unit_set_unittype_is_cloakable(int index, uint32_t value);
void cnc_unit_set_unittype_is_to_harvest(int index, uint32_t value);
void cnc_unit_set_unittype_max_passengers(int index, int value);
void cnc_unit_set_map_bounds(int x, int y, int w, int h);
void cnc_unit_set_cell_land(int16_t cell, int land);
void cnc_unit_set_cell_overlay_data(int16_t cell, int value);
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
	// --- Recoil_Adjust: pure per-direction pixel math. ---
	static const DirType dirs[] = {DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W, DIR_NW};
	for (size_t i = 0; i < sizeof(dirs) / sizeof(dirs[0]); i++) {
		int cx = 10, cy = 20, rx = 10, ry = 20;
		Recoil_Adjust(dirs[i], cx, cy);
		cnc_unit_recoil_adjust((int)dirs[i], &rx, &ry);
		CHECK_EQ(cx, rx);
		CHECK_EQ(cy, ry);
	}

	// --- Constructor: Ammo/IsCloakable copied from the type entry. ---
	const int tidx = 3;
	UnitTypes[tidx].Type = UNIT_APC;
	UnitTypes[tidx].MaxAmmo = 7;
	UnitTypes[tidx].IsCloakable = 1;
	UnitTypes[tidx].MaxStrength = 100;
	UnitTypes[tidx].IsToHarvest = 0;
	UnitTypes[tidx].MaxPassengers = 0;
	cnc_unit_set_unittype_type(tidx, UNIT_APC);
	cnc_unit_set_unittype_maxammo(tidx, 7);
	cnc_unit_set_unittype_is_cloakable(tidx, 1);
	cnc_unit_set_unittype_max_strength(tidx, 100);
	cnc_unit_set_unittype_is_to_harvest(tidx, 0);
	cnc_unit_set_unittype_max_passengers(tidx, 0);

	UnitClass *cpp_unit = new UnitClass((UnitType)tidx, HOUSE_GOOD);
	void *rs_unit = cnc_unit_new(tidx, HOUSE_GOOD);

	CHECK_EQ((int)cpp_unit->Ammo, cnc_unit_get_ammo(rs_unit));
	CHECK_EQ(7, cnc_unit_get_ammo(rs_unit));
	CHECK_EQ((int)cpp_unit->IsCloakable, (int)cnc_unit_get_is_cloakable(rs_unit));
	CHECK_EQ(1, (int)cnc_unit_get_is_cloakable(rs_unit));
	CHECK_EQ((int)(UnitType)*cpp_unit, cnc_unit_to_type(rs_unit));
	CHECK_EQ((int)UNIT_APC, cnc_unit_to_type(rs_unit));
	CHECK_EQ((int)cpp_unit->What_Am_I(), cnc_unit_what_am_i(rs_unit));
	CHECK_EQ((int)RTTI_UNIT, cnc_unit_what_am_i(rs_unit));
	CHECK_EQ((int)cpp_unit->Flagged, cnc_unit_get_flagged(rs_unit));
	CHECK_EQ((int)HOUSE_NONE, cnc_unit_get_flagged(rs_unit));

	// --- As_Target through the Units vector fixture. ---
	Units.Clear();
	cnc_unit_units_clear();
	CHECK_EQ((int)cpp_unit->As_Target(), cnc_unit_as_target(rs_unit));
	Units.Add(cpp_unit);
	cnc_unit_units_add(rs_unit);
	CHECK_EQ(Units.Count(), cnc_unit_units_count());
	CHECK_EQ(1, cnc_unit_units_count());

	// --- Sort_Y. ---
	cpp_unit->IsActive = 1;
	cpp_unit->Coord = 0x12345678UL;
	cnc_unit_set_coord(rs_unit, 0x12345678U);
	CHECK_EQ((long long)cpp_unit->Sort_Y(), (long long)cnc_unit_sort_y(rs_unit));
	CHECK_EQ((long long)(0x12345678UL + 0x00800000UL), (long long)cnc_unit_sort_y(rs_unit));
	CHECK_EQ((long long)cpp_unit->Coord, (long long)cnc_unit_get_coord(rs_unit));

	// --- Pip_Count / Crew_Type. ---
	CHECK_EQ(cpp_unit->Pip_Count(), cnc_unit_pip_count(rs_unit));
	UnitTypes[tidx].MaxPassengers = 2;
	cnc_unit_set_unittype_max_passengers(tidx, 2);
	CHECK_EQ(cpp_unit->Pip_Count(), cnc_unit_pip_count(rs_unit));
	UnitTypes[tidx].MaxPassengers = 0;
	cnc_unit_set_unittype_max_passengers(tidx, 0);

	CHECK_EQ((int)cpp_unit->Crew_Type(), cnc_unit_crew_type(rs_unit));
	CHECK_EQ((int)INFANTRY_C7, cnc_unit_crew_type(rs_unit));

	// --- Flag_Attach / Flag_Remove toggle exactly once. ---
	CHECK_EQ((int)cpp_unit->Flag_Attach(HOUSE_GOOD), (int)cnc_unit_flag_attach(rs_unit, HOUSE_GOOD));
	CHECK_EQ((int)cpp_unit->Flagged, cnc_unit_get_flagged(rs_unit));
	CHECK_EQ((int)HOUSE_GOOD, cnc_unit_get_flagged(rs_unit));
	CHECK_EQ((int)cpp_unit->Flag_Attach(HOUSE_BAD), (int)cnc_unit_flag_attach(rs_unit, HOUSE_BAD));
	CHECK_EQ((int)cpp_unit->Flag_Remove(), (int)cnc_unit_flag_remove(rs_unit));
	CHECK_EQ((int)HOUSE_NONE, cnc_unit_get_flagged(rs_unit));
	CHECK_EQ((int)cpp_unit->Flag_Remove(), (int)cnc_unit_flag_remove(rs_unit));
	CHECK_EQ((int)cpp_unit->Flag_Attach(HOUSE_NONE), (int)cnc_unit_flag_attach(rs_unit, HOUSE_NONE));

	// --- Limbo with a flag attached (recorder answers true). ---
	cpp_unit->Flagged = HOUSE_GOOD;
	cnc_unit_set_flagged(rs_unit, HOUSE_GOOD);
	CHECK_EQ((int)cpp_unit->Limbo(), (int)cnc_unit_limbo(rs_unit));
	CHECK_EQ(1, (int)cnc_unit_limbo(rs_unit));
	CHECK_EQ(1, (int)cpp_unit->IsInLimbo);
	CHECK_EQ((int)cpp_unit->IsInLimbo, (int)cnc_unit_get_is_in_limbo(rs_unit));
	CHECK_EQ((int)HOUSE_NONE, (int)cpp_unit->Flagged);
	CHECK_EQ((int)cpp_unit->Flagged, cnc_unit_get_flagged(rs_unit));

	// --- Mission early-outs. ---
	UnitTypes[tidx].IsToHarvest = 0;
	cnc_unit_set_unittype_is_to_harvest(tidx, 0);
	CHECK_EQ(cpp_unit->Mission_Harvest(), cnc_unit_mission_harvest(rs_unit));
	CHECK_EQ(15 * 30, cnc_unit_mission_harvest(rs_unit));
	CHECK_EQ(cpp_unit->Mission_Move(), cnc_unit_mission_move(rs_unit));
	CHECK_EQ(0, cnc_unit_mission_move(rs_unit));
	CHECK_EQ(cpp_unit->Mission_Guard(), cnc_unit_mission_guard(rs_unit));
	CHECK_EQ(cpp_unit->Mission_Hunt(), cnc_unit_mission_hunt(rs_unit));

	// --- Tiberium_Check over the fixture map. ---
	Map.MapCellX = 0;
	Map.MapCellY = 0;
	Map.MapCellWidth = 64;
	Map.MapCellHeight = 64;
	cnc_unit_set_map_bounds(0, 0, 64, 64);
	CELL center_cpp = (CELL)((20 << 6) | 10);
	CELL target_cell = (CELL)((22 << 6) | 11);
	Map[target_cell].Land = LAND_TIBERIUM;
	Map[target_cell].OverlayData = 4;
	cnc_unit_set_cell_land(target_cell, LAND_TIBERIUM);
	cnc_unit_set_cell_overlay_data(target_cell, 4);
	int16_t center_rs = (int16_t)center_cpp;
	CHECK_EQ(cpp_unit->Tiberium_Check(center_cpp, 1, 2),
	         cnc_unit_tiberium_check(rs_unit, &center_rs, 1, 2));
	CHECK_EQ((int)target_cell, (int)center_cpp);
	CHECK_EQ((int)target_cell, (int)center_rs);

	CELL oob_cpp = (CELL)((20 << 6) | 10);
	int16_t oob_rs = (int16_t)oob_cpp;
	CHECK_EQ(cpp_unit->Tiberium_Check(oob_cpp, -100, 0),
	         cnc_unit_tiberium_check(rs_unit, &oob_rs, -100, 0));
	CHECK_EQ((int)oob_cpp, (int)oob_rs);

	// --- Read_INI with an empty profile answer creates nothing. ---
	Units.Clear();
	cnc_unit_units_clear();
	CCINIClass ini;
	UnitClass::Read_INI(ini);
	cnc_unit_read_ini();
	CHECK_EQ(Units.Count(), cnc_unit_units_count());
	CHECK_EQ(0, cnc_unit_units_count());

	delete cpp_unit;
	cnc_unit_destroy(rs_unit);

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
