// Differential test: `CellClass` from REDALERT/CELL.CPP vs the
// cpp2rust translation (`rust/cnc_cell`).
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/cell/`; the Rust side is driven through the
// `cnc_cell_*` C ABI in `rust/cnc_cell/src/lib.rs`. Both sides are
// driven with the same fixture state (map cells, ground rows, type
// tables, houses, session/rule globals) and every observable --
// constructor sentinels, cell number/coord identity, spot math, land
// recalculation, tiberium/wall reduction, buildability/moveability,
// occupier/overlapper chains, flag placement, per-player masks,
// concrete/wall imagery, tiberium smoothing/growth, crate goodies and
// template info -- is compared.
//
// RA differences from the TD twin (`cell_td_diff.cpp`) pinned here:
//   * `Cell_Number` reads the `ID` field set by the constructor from
//     `Map.ID(this)`: -1 for a standalone cell and for fresh map cells
//     (storage still null during `new CellClass[4096]`), the array
//     index after a placement-new reset;
//   * `Cell_Occupier` is the inline `return OccupierPtr` (no inactive
//     head skip, no zeroing);
//   * `Is_Clear_To_Move` takes locomotion/zone arguments and consults
//     `Ground[land].Cost[loco]`; there is no `Is_Generally_Clear`;
//   * `Goodie_Check` takes no steel flag, pays via the session/rule
//     globals, and leaves the overlay to `Map.Remove_Crate` (a stub
//     recorder here, so the crate overlay survives on both sides);
//   * `Overlapper` has 10 slots on both sides (SORTDRAW is defined by
//     the stub header); `Overlap_Down` keeps the last empty slot, so
//     slots fill from the end in reverse insertion order;
//   * `Concrete_Calc` is `#ifdef OBSOLETE` in the shipped body, hence
//     a no-op on both sides;
//   * `SmudgeTypeClass::As_Reference` returns a zeroed static on both
//     sides, so `IsBib` never fires in this harness.
//
// Build/run (not yet wired into run.sh):
//   clang++ -std=c++14 -O2 -w -fms-extensions -Wno-non-pod-varargs \
//     -DTRUE_FALSE_DEFINED -Icpp/extracted/cell -Icpp/win32shim \
//     cpp/harness/cell_diff.cpp \
//     cpp/extracted/cell/cell.cpp cpp/extracted/cell/cellstub.cpp \
//     rust/target/release/libcnc_cell.a -lpthread -ldl -lm \
//     -o /tmp/cnc_cell_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#define private public
#include "cell.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_cell_new(void);
void cnc_cell_destroy(void *cell);
void *cnc_cell_map_cell(int cell);
void *cnc_cell_new_object(int rtti);
void *cnc_cell_new_foot(int house);
void cnc_cell_destroy_object(void *object);
void cnc_cell_destroy_foot(void *foot);
void cnc_cell_set_object_next(void *object, void *next);
void cnc_cell_set_object_active(void *object, uint32_t value);
void cnc_cell_set_object_coord(void *object, uint32_t value);
void cnc_cell_set_foot_house(void *foot, int house);
void *cnc_cell_house(int house);
void cnc_cell_set_player_ptr(int house);
void cnc_cell_set_house_class(int house, int type_index);
void cnc_cell_set_housetype_house(int index, int value);
void cnc_cell_set_house_is_human(int house, uint32_t value);
void cnc_cell_set_session_type(int value);
void cnc_cell_set_session_tiberium(int value);
void cnc_cell_set_session_bases(int value);
void cnc_cell_set_scenario_init(int value);
void cnc_cell_set_last_theater(int value);
void cnc_cell_set_rule_solo_crate_money(int value);
void cnc_cell_set_rule_crates(int silver, int wood, int water);
void cnc_cell_set_rule_tgrowth(uint32_t value);
void cnc_cell_set_rule_tspread(uint32_t value);
void cnc_cell_set_ground(int index, bool build);
void cnc_cell_set_ground_cost(int index, int loco, uint32_t raw);
void cnc_cell_set_overlay_type(int index, uint32_t is_wall, uint32_t is_crate, uint32_t is_crushable, int land, int damage_levels, int damage_points);
void cnc_cell_set_template_type(int index, int land);
void cnc_cell_set_template_name(int index, const char *value);
void cnc_cell_set_template_image_data(int index, const void *value);
void cnc_cell_reset_cell(void *cell);
void cnc_cell_set_cell_id(void *cell, int value);
void cnc_cell_set_cell_overlay(void *cell, int value);
int cnc_cell_get_cell_overlay(const void *cell);
void cnc_cell_set_cell_overlay_data(void *cell, int value);
int cnc_cell_get_cell_overlay_data(const void *cell);
void cnc_cell_set_cell_smudge(void *cell, int value);
void cnc_cell_set_cell_ttype(void *cell, int value);
void cnc_cell_set_cell_ticon(void *cell, int value);
void cnc_cell_set_cell_land(void *cell, int value);
int cnc_cell_get_cell_land(const void *cell);
void cnc_cell_set_cell_owner(void *cell, int value);
int cnc_cell_get_cell_owner(const void *cell);
void cnc_cell_set_cell_flag_composite(void *cell, int value);
int cnc_cell_get_cell_flag_composite(const void *cell);
void cnc_cell_set_cell_is_visible(void *cell, uint32_t value);
void cnc_cell_set_cell_is_mapped(void *cell, uint32_t value);
void cnc_cell_set_cell_zone(void *cell, int index, int value);
void cnc_cell_set_cell_jammed(void *cell, int value);
void cnc_cell_set_cell_occupier(void *cell, void *value);
void *cnc_cell_get_cell_occupier(const void *cell);
void *cnc_cell_get_cell_overlapper(const void *cell, int index);
int cnc_cell_cell_number(const void *cell);
uint32_t cnc_cell_cell_coord(const void *cell);
int cnc_cell_cell_color(const void *cell, bool override_);
int cnc_cell_clear_icon(const void *cell);
int cnc_cell_spot_index(uint32_t coord);
uint32_t cnc_cell_closest_free_spot(const void *cell, uint32_t coord, bool any);
uint32_t cnc_cell_free_spot(const void *cell);
bool cnc_cell_is_spot_free(const void *cell, int spot);
int cnc_cell_land_type(const void *cell);
void cnc_cell_override_land_type(void *cell, int value);
void cnc_cell_recalc_attributes(void *cell);
int cnc_cell_reduce_tiberium(void *cell, int levels);
int cnc_cell_reduce_wall(void *cell, int damage);
int64_t cnc_cell_tiberium_adjust(void *cell, bool pregame);
void cnc_cell_concrete_calc(void *cell);
void cnc_cell_wall_update(void *cell);
void cnc_cell_occupy_down(void *cell, void *object);
void cnc_cell_occupy_up(void *cell, void *object);
void cnc_cell_overlap_down(void *cell, void *object);
void cnc_cell_overlap_up(void *cell, void *object);
void *cnc_cell_cell_occupier(const void *cell);
void *cnc_cell_cell_find_object(const void *cell, int rtti);
void *cnc_cell_cell_building(const void *cell);
void *cnc_cell_cell_unit(const void *cell);
void *cnc_cell_cell_vessel(const void *cell);
void *cnc_cell_cell_infantry(const void *cell);
void *cnc_cell_cell_terrain(const void *cell);
void *cnc_cell_cell_object(const void *cell, int x, int y);
void *cnc_cell_cell_techno(const void *cell, int x, int y);
void *cnc_cell_adjacent_cell(const void *cell, int face);
int cnc_cell_as_target(const void *cell);
bool cnc_cell_flag_place(void *cell, int house);
bool cnc_cell_flag_remove(void *cell);
uint32_t cnc_cell_get_is_flagged(const void *cell);
void cnc_cell_set_mapped_house(void *cell, int house, bool set);
bool cnc_cell_is_mapped_house(const void *cell, int house);
void cnc_cell_set_visible_house(void *cell, int house, bool set);
bool cnc_cell_is_visible_house(const void *cell, int house);
bool cnc_cell_is_jamming_house(const void *cell, int house);
uint32_t cnc_cell_get_mapped_mask(const void *cell);
uint32_t cnc_cell_get_visible_mask(const void *cell);
bool cnc_cell_is_clear_to_move(const void *cell, int loco, bool ignoreinfantry, bool ignorevehicles, int zone, int check);
bool cnc_cell_is_clear_to_build(const void *cell, int loco);
bool cnc_cell_is_bridge_here(const void *cell);
bool cnc_cell_can_tiberium_grow(const void *cell);
bool cnc_cell_can_tiberium_spread(const void *cell);
bool cnc_cell_can_tiberium_germinate(const void *cell);
bool cnc_cell_grow_tiberium(void *cell);
bool cnc_cell_spread_tiberium(void *cell, bool forced);
bool cnc_cell_goodie_check(void *cell, void *object);
bool cnc_cell_get_template_info(void *cell, char *name, int *icon, void **image_data);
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

static CellClass *cpp_cell(int index)
{
	return &Map[index];
}

static void reset_cpp(CellClass *cell)
{
	new (cell) CellClass();
}

int main(void)
{
	// --- Constructor sentinels + standalone number (no map storage). ---
	// Must run before any map_cell call creates the map storage.
	{
		CellClass *cpp = new CellClass();
		void *rs = cnc_cell_new();
		CHECK_EQ((int)cpp->Overlay, (int)OVERLAY_NONE);
		CHECK_EQ((int)cpp->Overlay, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ((int)cpp->Smudge, (int)SMUDGE_NONE);
		CHECK_EQ((int)cpp->TType, (int)TEMPLATE_NONE);
		CHECK_EQ((int)cpp->Owner, (int)HOUSE_NONE);
		CHECK_EQ((int)cpp->InfType, (int)HOUSE_NONE);
		CHECK_EQ((int)cpp->OverrideLand, (int)LAND_NONE);
		CHECK_EQ((int)cpp->Land, (int)LAND_CLEAR);
		CHECK_EQ((int)cpp->Cell_Number(), cnc_cell_cell_number(rs));
		CHECK_EQ(-1, cnc_cell_cell_number(rs));
		delete cpp;
		cnc_cell_destroy(rs);
	}

	// --- Map identity: fresh ID, reset ID, coord, clear icon, adjacent. ---
	{
		CellClass *cpp = cpp_cell(100);
		void *rs = cnc_cell_map_cell(100);
		// Fresh map cells: storage was null during array construction.
		CHECK_EQ((int)cpp->Cell_Number(), cnc_cell_cell_number(rs));
		CHECK_EQ(-1, cnc_cell_cell_number(rs));
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		CHECK_EQ((int)cpp->Cell_Number(), cnc_cell_cell_number(rs));
		CHECK_EQ(100, cnc_cell_cell_number(rs));
		CHECK_EQ((long long)cpp->Cell_Coord(), (long long)cnc_cell_cell_coord(rs));
		CHECK_EQ((long long)XY_Coord(36, 1), (long long)cnc_cell_cell_coord(rs));
		CHECK_EQ(cpp->Clear_Icon(), cnc_cell_clear_icon(rs));
		CHECK_EQ(4, cnc_cell_clear_icon(rs));
		CHECK_EQ((int)(cpp->Adjacent_Cell(FACING_E) == cpp_cell(101)), (int)(cnc_cell_adjacent_cell(rs, FACING_E) == cnc_cell_map_cell(101)));
		CHECK_EQ((int)(cpp->Adjacent_Cell(FACING_N) == cpp_cell(36)), (int)(cnc_cell_adjacent_cell(rs, FACING_N) == cnc_cell_map_cell(36)));
		CHECK_EQ((int)(cpp->Adjacent_Cell(FACING_NONE) == cpp), (int)(cnc_cell_adjacent_cell(rs, FACING_NONE) == rs));
		CHECK_EQ((int)(cpp->Adjacent_Cell(FACING_COUNT) == 0), (int)(cnc_cell_adjacent_cell(rs, FACING_COUNT) == 0));
		CHECK_EQ((int)cpp->As_Target(), cnc_cell_as_target(rs));
		CHECK_EQ((int)(((1) << 12) | 100), cnc_cell_as_target(rs));

		CellClass *edge = cpp_cell(0);
		void *redge = cnc_cell_map_cell(0);
		reset_cpp(edge);
		cnc_cell_reset_cell(redge);
		CHECK_EQ((int)(edge->Adjacent_Cell(FACING_N) == 0), (int)(cnc_cell_adjacent_cell(redge, FACING_N) == 0));
		CHECK_EQ((int)(edge->Adjacent_Cell(FACING_W) == 0), (int)(cnc_cell_adjacent_cell(redge, FACING_W) == 0));
	}

	// --- Spot math. ---
	// The stub `Distance` recorder returns 0 on both sides, so
	// `Spot_Index` always takes the center branch here.
	{
		CHECK_EQ(CellClass::Spot_Index(XY_Coord(0x80, 0x80)), cnc_cell_spot_index(XY_Coord(0x80, 0x80)));
		CHECK_EQ(0, cnc_cell_spot_index(XY_Coord(0x80, 0x80)));
		CHECK_EQ(CellClass::Spot_Index(XY_Coord(0x40, 0x40)), cnc_cell_spot_index(XY_Coord(0x40, 0x40)));

		CellClass *cpp = cpp_cell(200);
		void *rs = cnc_cell_map_cell(200);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		CHECK_EQ((long long)cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80)), (long long)cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ((long long)0x00800080LL, (long long)cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ((long long)cpp->Free_Spot(), (long long)cnc_cell_free_spot(rs));
		cpp->Flag.Composite = 0x20;
		cnc_cell_set_cell_flag_composite(rs, 0x20);
		CHECK_EQ((int)cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80)), (int)cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ(0, (int)cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ((int)cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80), true), (int)cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), true));
		cpp->Flag.Composite = 0x01;
		cnc_cell_set_cell_flag_composite(rs, 0x01);
		uint32_t cpp_pick = cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80));
		uint32_t rs_pick = cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), false);
		CHECK_EQ((int)(cpp_pick != 0), (int)(rs_pick != 0));
		CHECK_EQ((int)cpp->Is_Spot_Free(0), (int)cnc_cell_is_spot_free(rs, 0));
		CHECK_EQ(0, (int)cnc_cell_is_spot_free(rs, 0));
		cpp->Flag.Composite = 0x1F;
		cnc_cell_set_cell_flag_composite(rs, 0x1F);
		CHECK_EQ((int)cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80)), (int)cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ(0, (int)cnc_cell_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
	}

	// --- Land type + Recalc_Attributes. ---
	{
		CellClass *cpp = cpp_cell(210);
		void *rs = cnc_cell_map_cell(210);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->Land = LAND_WATER;
		cnc_cell_set_cell_land(rs, LAND_WATER);
		CHECK_EQ((int)cpp->Land_Type(), cnc_cell_land_type(rs));
		cpp->Override_Land_Type(LAND_ROCK);
		cnc_cell_override_land_type(rs, LAND_ROCK);
		CHECK_EQ((int)cpp->Land_Type(), cnc_cell_land_type(rs));
		CHECK_EQ((int)LAND_ROCK, cnc_cell_land_type(rs));

		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		OverlayTypes[OVERLAY_GOLD1].Land = LAND_TIBERIUM;
		cnc_cell_set_overlay_type(OVERLAY_GOLD1, 0, 0, 0, LAND_TIBERIUM, 0, 0);
		cpp->Overlay = OVERLAY_GOLD1;
		cnc_cell_set_cell_overlay(rs, OVERLAY_GOLD1);
		cpp->Recalc_Attributes();
		cnc_cell_recalc_attributes(rs);
		CHECK_EQ((int)cpp->Land, cnc_cell_get_cell_land(rs));
		CHECK_EQ((int)LAND_TIBERIUM, cnc_cell_get_cell_land(rs));

		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		TemplateTypes[TEMPLATE_CLEAR1].Land = LAND_ROAD;
		cnc_cell_set_template_type(TEMPLATE_CLEAR1, LAND_ROAD);
		cpp->TType = TEMPLATE_CLEAR1;
		cnc_cell_set_cell_ttype(rs, TEMPLATE_CLEAR1);
		cpp->Recalc_Attributes();
		cnc_cell_recalc_attributes(rs);
		CHECK_EQ((int)cpp->Land, cnc_cell_get_cell_land(rs));
		CHECK_EQ((int)LAND_ROAD, cnc_cell_get_cell_land(rs));

		// Interior theater: clear template becomes rock.
		LastTheater = THEATER_INTERIOR;
		cnc_cell_set_last_theater(THEATER_INTERIOR);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->Recalc_Attributes();
		cnc_cell_recalc_attributes(rs);
		CHECK_EQ((int)cpp->Land, cnc_cell_get_cell_land(rs));
		CHECK_EQ((int)LAND_ROCK, cnc_cell_get_cell_land(rs));
		LastTheater = THEATER_TEMPERATE;
		cnc_cell_set_last_theater(THEATER_TEMPERATE);

		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->Recalc_Attributes();
		cnc_cell_recalc_attributes(rs);
		CHECK_EQ((int)LAND_CLEAR, cnc_cell_get_cell_land(rs));
	}

	// --- Tiberium / wall reduction. ---
	{
		CellClass *cpp = cpp_cell(220);
		void *rs = cnc_cell_map_cell(220);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->Land = LAND_TIBERIUM;
		cnc_cell_set_cell_land(rs, LAND_TIBERIUM);
		cpp->Overlay = OVERLAY_GOLD1;
		cnc_cell_set_cell_overlay(rs, OVERLAY_GOLD1);
		cpp->OverlayData = 3;
		cnc_cell_set_cell_overlay_data(rs, 3);
		CHECK_EQ(cpp->Reduce_Tiberium(1), cnc_cell_reduce_tiberium(rs, 1));
		CHECK_EQ(2, cnc_cell_get_cell_overlay_data(rs));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_get_cell_overlay_data(rs));
		CHECK_EQ(cpp->Reduce_Tiberium(5), cnc_cell_reduce_tiberium(rs, 5));
		CHECK_EQ((int)cpp->Overlay, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ((int)OVERLAY_NONE, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ(cpp->Reduce_Tiberium(1), cnc_cell_reduce_tiberium(rs, 1));
		cnc_cell_reset_cell(rs);
		OverlayTypes[OVERLAY_BRICK_WALL].IsWall = 1;
		OverlayTypes[OVERLAY_BRICK_WALL].DamageLevels = 2;
		OverlayTypes[OVERLAY_BRICK_WALL].DamagePoints = 100;
		cnc_cell_set_overlay_type(OVERLAY_BRICK_WALL, 1, 0, 0, LAND_WALL, 2, 100);
		cpp->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_set_cell_overlay(rs, OVERLAY_BRICK_WALL);
		CHECK_EQ(cpp->Reduce_Wall(0), cnc_cell_reduce_wall(rs, 0));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_get_cell_overlay_data(rs));
		CHECK_EQ(cpp->Reduce_Wall(100), cnc_cell_reduce_wall(rs, 100));
		// RA destroys at DamageLevels-1 with a clean low nibble, so the
		// first lethal hit already clears the wall (unlike TD).
		CHECK_EQ((int)OVERLAY_NONE, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ(0, cnc_cell_get_cell_overlay_data(rs));
		CHECK_EQ(cpp->Reduce_Wall(100), cnc_cell_reduce_wall(rs, 100));
		CHECK_EQ((int)cpp->Overlay, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ((int)OVERLAY_NONE, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ((int)cpp->Owner, cnc_cell_get_cell_owner(rs));
	}

	// --- Clear to move/build + color. ---
	{
		CellClass *cpp = cpp_cell(230);
		void *rs = cnc_cell_map_cell(230);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		Ground[LAND_CLEAR].Build = true;
		Ground[LAND_CLEAR].Cost[SPEED_TRACK] = fixed(1);
		Ground[LAND_WATER].Build = false;
		Ground[LAND_WATER].Cost[SPEED_TRACK] = fixed(0);
		cnc_cell_set_ground(LAND_CLEAR, true);
		cnc_cell_set_ground_cost(LAND_CLEAR, SPEED_TRACK, 65536);
		cnc_cell_set_ground(LAND_WATER, false);
		cnc_cell_set_ground_cost(LAND_WATER, SPEED_TRACK, 0);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, false, false), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));
		CHECK_EQ(1, (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));
		CHECK_EQ(cpp->Cell_Color(true), cnc_cell_cell_color(rs, true));
		CHECK_EQ((int)TBLACK, cnc_cell_cell_color(rs, true));
		CHECK_EQ(cpp->Cell_Color(false), cnc_cell_cell_color(rs, false));
		cpp->Land = LAND_WATER;
		cnc_cell_set_cell_land(rs, LAND_WATER);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, false, false), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));
		CHECK_EQ(0, (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_WINGED, false, false), (int)cnc_cell_is_clear_to_move(rs, SPEED_WINGED, false, false, -1, MZONE_NORMAL));
		CHECK_EQ(1, (int)cnc_cell_is_clear_to_move(rs, SPEED_WINGED, false, false, -1, MZONE_NORMAL));

		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->Flag.Composite = 0x01;
		cnc_cell_set_cell_flag_composite(rs, 0x01);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, false, false), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));
		CHECK_EQ(0, (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, true, false), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, true, false, -1, MZONE_NORMAL));
		cpp->Flag.Composite = 0x20;
		cnc_cell_set_cell_flag_composite(rs, 0x20);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, true, false), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, true, false, -1, MZONE_NORMAL));
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, true, true), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, true, true, -1, MZONE_NORMAL));

		// Zone check.
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->Zones[MZONE_NORMAL] = 3;
		cnc_cell_set_cell_zone(rs, MZONE_NORMAL, 3);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, false, false, 3), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, 3, MZONE_NORMAL));
		CHECK_EQ(1, (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, 3, MZONE_NORMAL));
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, false, false, 2), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, 2, MZONE_NORMAL));
		CHECK_EQ(0, (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, 2, MZONE_NORMAL));

		// Wall overlay blocks normal movement.
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_set_cell_overlay(rs, OVERLAY_BRICK_WALL);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(SPEED_TRACK, false, false), (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));
		CHECK_EQ(0, (int)cnc_cell_is_clear_to_move(rs, SPEED_TRACK, false, false, -1, MZONE_NORMAL));

		// Is_Clear_To_Build.
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		ScenarioInit = 1;
		cnc_cell_set_scenario_init(1);
		CHECK_EQ((int)cpp->Is_Clear_To_Build(SPEED_TRACK), (int)cnc_cell_is_clear_to_build(rs, SPEED_TRACK));
		CHECK_EQ(1, (int)cnc_cell_is_clear_to_build(rs, SPEED_TRACK));
		ScenarioInit = 0;
		cnc_cell_set_scenario_init(0);
		CHECK_EQ((int)cpp->Is_Clear_To_Build(SPEED_NONE), (int)cnc_cell_is_clear_to_build(rs, SPEED_NONE));
		CHECK_EQ(1, (int)cnc_cell_is_clear_to_build(rs, SPEED_NONE));
		cpp->Overlay = OVERLAY_FLAG_SPOT;
		cnc_cell_set_cell_overlay(rs, OVERLAY_FLAG_SPOT);
		CHECK_EQ((int)cpp->Is_Clear_To_Build(SPEED_TRACK), (int)cnc_cell_is_clear_to_build(rs, SPEED_TRACK));
		CHECK_EQ(0, (int)cnc_cell_is_clear_to_build(rs, SPEED_TRACK));
	}

	// --- Occupy / overlap chains. ---
	{
		Session.Type = GAME_NORMAL;
		cnc_cell_set_session_type(GAME_NORMAL);
		CellClass *cpp = cpp_cell(240);
		void *rs = cnc_cell_map_cell(240);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		ObjectClass *cpp_unit = new ObjectClass();
		cpp_unit->RTTI = RTTI_UNIT;
		cpp_unit->IsActive = 1;
		void *rs_unit = cnc_cell_new_object(RTTI_UNIT);
		cnc_cell_set_object_active(rs_unit, 1);
		ObjectClass *cpp_bldg = new ObjectClass();
		cpp_bldg->RTTI = RTTI_BUILDING;
		cpp_bldg->IsActive = 1;
		void *rs_bldg = cnc_cell_new_object(RTTI_BUILDING);
		cnc_cell_set_object_active(rs_bldg, 1);

		cpp->Occupy_Down(cpp_unit);
		cnc_cell_occupy_down(rs, rs_unit);
		CHECK_EQ((int)(cpp->OccupierPtr == cpp_unit), (int)(cnc_cell_get_cell_occupier(rs) == rs_unit));
		CHECK_EQ((int)cpp->Flag.Composite, cnc_cell_get_cell_flag_composite(rs));
		CHECK_EQ(0x20, cnc_cell_get_cell_flag_composite(rs) & 0x20);
		// RA Occupy_Down has no duplicate guard (unlike TD): a second
		// down of the head object would self-cycle its Next pointer.
		CHECK_EQ((int)(cpp->Cell_Occupier() == cpp_unit), (int)(cnc_cell_cell_occupier(rs) == rs_unit));
		CHECK_EQ((int)(cpp->Cell_Find_Object(RTTI_UNIT) == cpp_unit), (int)(cnc_cell_cell_find_object(rs, RTTI_UNIT) == rs_unit));
		CHECK_EQ((int)(cpp->Cell_Unit() == cpp_unit), (int)(cnc_cell_cell_unit(rs) == rs_unit));
		CHECK_EQ((int)(cpp->Cell_Building() == 0), (int)(cnc_cell_cell_building(rs) == 0));
		cpp->Occupy_Up(cpp_unit);
		cnc_cell_occupy_up(rs, rs_unit);
		CHECK_EQ((int)(cpp->OccupierPtr == 0), (int)(cnc_cell_get_cell_occupier(rs) == 0));
		CHECK_EQ(0, cnc_cell_get_cell_flag_composite(rs) & 0x20);

		cpp->Occupy_Down(cpp_bldg);
		cnc_cell_occupy_down(rs, rs_bldg);
		CHECK_EQ(0x80, cnc_cell_get_cell_flag_composite(rs) & 0x80);
		cpp->Occupy_Up(cpp_bldg);
		cnc_cell_occupy_up(rs, rs_bldg);
		CHECK_EQ(0, cnc_cell_get_cell_flag_composite(rs) & 0x80);

		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		ObjectClass *ca = new ObjectClass();
		ca->RTTI = RTTI_UNIT;
		ca->IsActive = 1;
		ObjectClass *cb = new ObjectClass();
		cb->RTTI = RTTI_UNIT;
		cb->IsActive = 1;
		ObjectClass *cc = new ObjectClass();
		cc->RTTI = RTTI_UNIT;
		cc->IsActive = 1;
		void *ra = cnc_cell_new_object(RTTI_UNIT);
		void *rb = cnc_cell_new_object(RTTI_UNIT);
		void *rc = cnc_cell_new_object(RTTI_UNIT);
		cnc_cell_set_object_active(ra, 1);
		cnc_cell_set_object_active(rb, 1);
		cnc_cell_set_object_active(rc, 1);
		cpp->Overlap_Down(ca);
		cnc_cell_overlap_down(rs, ra);
		cpp->Overlap_Down(cb);
		cnc_cell_overlap_down(rs, rb);
		cpp->Overlap_Down(cc);
		cnc_cell_overlap_down(rs, rc);
		// Slots fill from the end: SORTDRAW gives 10 slots on both
		// sides ([_,_,_,_,_,_,_,c,b,a]).
		CHECK_EQ((int)(cpp->Overlapper[7] == cc && cpp->Overlapper[8] == cb && cpp->Overlapper[9] == ca), 1);
		CHECK_EQ((int)(cnc_cell_get_cell_overlapper(rs, 7) == rc && cnc_cell_get_cell_overlapper(rs, 8) == rb && cnc_cell_get_cell_overlapper(rs, 9) == ra), 1);
		cpp->Overlap_Down(ca);
		cnc_cell_overlap_down(rs, ra);
		CHECK_EQ((int)(cpp->Overlapper[9] == ca), 1);
		CHECK_EQ((int)(cnc_cell_get_cell_overlapper(rs, 9) == ra), 1);
		cpp->Overlap_Up(cb);
		cnc_cell_overlap_up(rs, rb);
		CHECK_EQ((int)(cpp->Overlapper[8] == 0), 1);
		CHECK_EQ((int)(cnc_cell_get_cell_overlapper(rs, 8) == 0), 1);
		// Overlap_Down(0) omitted: the shipped assert fires on the C++
		// side before the null guard (TD stub asserts identically).

		delete cpp_unit;
		delete cpp_bldg;
		delete ca;
		delete cb;
		delete cc;
		cnc_cell_destroy_object(rs_unit);
		cnc_cell_destroy_object(rs_bldg);
		cnc_cell_destroy_object(ra);
		cnc_cell_destroy_object(rb);
		cnc_cell_destroy_object(rc);
	}

	// --- Occupier chain (RA Cell_Occupier returns the head as-is). ---
	{
		CellClass *cpp = cpp_cell(250);
		void *rs = cnc_cell_map_cell(250);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		ObjectClass *first = new ObjectClass();
		first->RTTI = RTTI_UNIT;
		first->IsActive = 0;
		ObjectClass *second = new ObjectClass();
		second->RTTI = RTTI_BUILDING;
		second->IsActive = 1;
		first->Next = second;
		cpp->OccupierPtr = first;
		void *rfirst = cnc_cell_new_object(RTTI_UNIT);
		void *rsecond = cnc_cell_new_object(RTTI_BUILDING);
		cnc_cell_set_object_active(rsecond, 1);
		cnc_cell_set_object_next(rfirst, rsecond);
		cnc_cell_set_cell_occupier(rs, rfirst);
		CHECK_EQ((int)(cpp->Cell_Occupier() == first), (int)(cnc_cell_cell_occupier(rs) == rfirst));
		CHECK_EQ((int)(cpp->OccupierPtr == first), (int)(cnc_cell_get_cell_occupier(rs) == rfirst));
		CHECK_EQ((int)(cpp->Cell_Building() == second), (int)(cnc_cell_cell_building(rs) == rsecond));
		CHECK_EQ((int)(cpp->Cell_Object(0, 0) == 0), (int)(cnc_cell_cell_object(rs, 0, 0) == 0));
		CHECK_EQ((int)(cpp->Cell_Terrain() == 0), (int)(cnc_cell_cell_terrain(rs) == 0));
		CHECK_EQ((int)(cpp->Cell_Infantry() == 0), (int)(cnc_cell_cell_infantry(rs) == 0));
		CHECK_EQ((int)(cpp->Cell_Vessel() == 0), (int)(cnc_cell_cell_vessel(rs) == 0));
		CHECK_EQ((int)(cpp->Cell_Techno(0, 0) == 0), (int)(cnc_cell_cell_techno(rs, 0, 0) == 0));
		delete first;
		delete second;
		cnc_cell_destroy_object(rfirst);
		cnc_cell_destroy_object(rsecond);
	}

	// --- Flags + per-player masks + jamming. ---
	{
		CellClass *cpp = cpp_cell(260);
		void *rs = cnc_cell_map_cell(260);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		Ground[LAND_CLEAR].Build = true;
		Ground[LAND_CLEAR].Cost[SPEED_TRACK] = fixed(1);
		cnc_cell_set_ground(LAND_CLEAR, true);
		cnc_cell_set_ground_cost(LAND_CLEAR, SPEED_TRACK, 65536);
		CHECK_EQ((int)cpp->Flag_Place(HOUSE_GOOD), (int)cnc_cell_flag_place(rs, HOUSE_GOOD));
		CHECK_EQ((int)cpp->IsFlagged, (int)cnc_cell_get_is_flagged(rs));
		CHECK_EQ((int)cpp->Owner, cnc_cell_get_cell_owner(rs));
		CHECK_EQ((int)(cpp->CTFFlag != 0), 1);
		CHECK_EQ((int)cpp->Flag_Place(HOUSE_BAD), (int)cnc_cell_flag_place(rs, HOUSE_BAD));
		CHECK_EQ(0, (int)cnc_cell_flag_place(rs, HOUSE_BAD));
		CHECK_EQ((int)cpp->Flag_Remove(), (int)cnc_cell_flag_remove(rs));
		CHECK_EQ((int)cpp->Owner, cnc_cell_get_cell_owner(rs));
		CHECK_EQ((int)(cpp->CTFFlag == 0), 1);
		CHECK_EQ((int)cpp->Flag_Remove(), (int)cnc_cell_flag_remove(rs));

		cpp->Set_Mapped(HOUSE_GOOD, true);
		cnc_cell_set_mapped_house(rs, HOUSE_GOOD, true);
		CHECK_EQ((int)cpp->IsMappedByPlayerMask, (int)cnc_cell_get_mapped_mask(rs));
		CHECK_EQ(1 << HOUSE_GOOD, (int)cnc_cell_get_mapped_mask(rs));
		CHECK_EQ((int)cpp->Is_Mapped(HOUSE_GOOD), (int)cnc_cell_is_mapped_house(rs, HOUSE_GOOD));
		CHECK_EQ((int)cpp->Is_Mapped((HousesType)1), (int)cnc_cell_is_mapped_house(rs, 1));
		cpp->Set_Mapped(HOUSE_GOOD, false);
		cnc_cell_set_mapped_house(rs, HOUSE_GOOD, false);
		CHECK_EQ(0, (int)cnc_cell_get_mapped_mask(rs));
		cpp->Set_Visible((HousesType)3, true);
		cnc_cell_set_visible_house(rs, 3, true);
		CHECK_EQ((int)cpp->IsVisibleByPlayerMask, (int)cnc_cell_get_visible_mask(rs));
		CHECK_EQ(1 << 3, (int)cnc_cell_get_visible_mask(rs));
		CHECK_EQ((int)cpp->Is_Visible((HousesType)3), (int)cnc_cell_is_visible_house(rs, 3));

		cpp->Jammed = (unsigned short)(1 << 2);
		cnc_cell_set_cell_jammed(rs, 1 << 2);
		CHECK_EQ((int)cpp->Is_Jamming((HousesType)2), (int)cnc_cell_is_jamming_house(rs, 2));
		CHECK_EQ(1, (int)cnc_cell_is_jamming_house(rs, 2));
		CHECK_EQ((int)cpp->Is_Jamming((HousesType)3), (int)cnc_cell_is_jamming_house(rs, 3));

		// Pointer overloads via the PlayerPtr slot (stub As_Pointer).
		PlayerPtr = new HouseClass();
		cnc_cell_set_player_ptr(HOUSE_GOOD);
		HouseTypes[2].House = (HousesType)2;
		cnc_cell_set_housetype_house(2, 2);
		HouseClass *cpp_player = HouseClass::As_Pointer((HousesType)2);
		cpp_player->Class = &HouseTypes[2];
		cpp_player->IsHuman = 1;
		cnc_cell_set_house_class(2, 2);
		cnc_cell_set_house_is_human(2, 1);
		Session.Type = GAME_NORMAL;
		cnc_cell_set_session_type(GAME_NORMAL);
		cpp->Set_Mapped(cpp_player, true);
		cnc_cell_set_mapped_house(rs, 2, true);
		CHECK_EQ((int)cpp->Is_Mapped((HousesType)2), (int)cnc_cell_is_mapped_house(rs, 2));
		CHECK_EQ((int)cpp->IsMapped, 1);
		cpp->Set_Visible(cpp_player, true);
		cnc_cell_set_visible_house(rs, 2, true);
		CHECK_EQ((int)cpp->Is_Visible((HousesType)2), (int)cnc_cell_is_visible_house(rs, 2));
		CHECK_EQ((int)cpp->IsVisible, 1);
		CHECK_EQ((int)cpp->Is_Mapped((HouseClass *)0), 0);
	}

	// --- Concrete (OBSOLETE no-op) / wall imagery. ---
	{
		CellClass *cpp = cpp_cell(270);
		void *rs = cnc_cell_map_cell(270);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		cpp->OverlayData = 9;
		cnc_cell_set_cell_overlay_data(rs, 9);
		cpp->Concrete_Calc();
		cnc_cell_concrete_calc(rs);
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_get_cell_overlay_data(rs));
		CHECK_EQ(9, cnc_cell_get_cell_overlay_data(rs));

		CellClass *a = cpp_cell(280);
		CellClass *b = cpp_cell(281);
		void *ra = cnc_cell_map_cell(280);
		void *rb = cnc_cell_map_cell(281);
		reset_cpp(a);
		reset_cpp(b);
		cnc_cell_reset_cell(ra);
		cnc_cell_reset_cell(rb);
		OverlayTypes[OVERLAY_BRICK_WALL].IsWall = 1;
		OverlayTypes[OVERLAY_BRICK_WALL].DamageLevels = 2;
		OverlayTypes[OVERLAY_BRICK_WALL].DamagePoints = 100;
		cnc_cell_set_overlay_type(OVERLAY_BRICK_WALL, 1, 0, 0, LAND_WALL, 2, 100);
		a->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_set_cell_overlay(ra, OVERLAY_BRICK_WALL);
		b->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_set_cell_overlay(rb, OVERLAY_BRICK_WALL);
		b->OverlayData = 0x20;
		cnc_cell_set_cell_overlay_data(rb, 0x20);
		a->Wall_Update();
		cnc_cell_wall_update(ra);
		CHECK_EQ((int)b->OverlayData, cnc_cell_get_cell_overlay_data(rb));
		CHECK_EQ(0x28, cnc_cell_get_cell_overlay_data(rb));

		CellClass *plain = cpp_cell(282);
		void *rplain = cnc_cell_map_cell(282);
		reset_cpp(plain);
		cnc_cell_reset_cell(rplain);
		plain->Wall_Update();
		cnc_cell_wall_update(rplain);
		CHECK_EQ((int)plain->OverlayData, cnc_cell_get_cell_overlay_data(rplain));
	}

	// --- Tiberium_Adjust. ---
	{
		CellClass *cpp = cpp_cell(290);
		void *rs = cnc_cell_map_cell(290);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		OverlayTypes[OVERLAY_GOLD1].Land = LAND_TIBERIUM;
		cnc_cell_set_overlay_type(OVERLAY_GOLD1, 0, 0, 0, LAND_TIBERIUM, 0, 0);
		cpp->Overlay = OVERLAY_GOLD1;
		cnc_cell_set_cell_overlay(rs, OVERLAY_GOLD1);
		CHECK_EQ((long long)cpp->Tiberium_Adjust(false), (long long)cnc_cell_tiberium_adjust(rs, false));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_get_cell_overlay_data(rs));

		CellClass *east = cpp_cell(291);
		void *reast = cnc_cell_map_cell(291);
		reset_cpp(east);
		cnc_cell_reset_cell(reast);
		east->Overlay = OVERLAY_GOLD1;
		cnc_cell_set_cell_overlay(reast, OVERLAY_GOLD1);
		CHECK_EQ((long long)cpp->Tiberium_Adjust(false), (long long)cnc_cell_tiberium_adjust(rs, false));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_get_cell_overlay_data(rs));
		CHECK_EQ(1, cnc_cell_get_cell_overlay_data(rs));

		reset_cpp(east);
		cnc_cell_reset_cell(reast);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		CHECK_EQ((long long)cpp->Tiberium_Adjust(false), (long long)cnc_cell_tiberium_adjust(rs, false));
	}

	// --- Tiberium growth/spread gates + bridge. ---
	{
		CellClass *cpp = cpp_cell(295);
		void *rs = cnc_cell_map_cell(295);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		Rule.IsTGrowth = 1;
		Rule.IsTSpread = 1;
		cnc_cell_set_rule_tgrowth(1);
		cnc_cell_set_rule_tspread(1);
		Session.Type = GAME_NORMAL;
		cnc_cell_set_session_type(GAME_NORMAL);
		cpp->Land = LAND_TIBERIUM;
		cnc_cell_set_cell_land(rs, LAND_TIBERIUM);
		cpp->Overlay = OVERLAY_GOLD1;
		cnc_cell_set_cell_overlay(rs, OVERLAY_GOLD1);
		cpp->OverlayData = 5;
		cnc_cell_set_cell_overlay_data(rs, 5);
		CHECK_EQ((int)cpp->Can_Tiberium_Grow(), (int)cnc_cell_can_tiberium_grow(rs));
		CHECK_EQ(1, (int)cnc_cell_can_tiberium_grow(rs));
		CHECK_EQ((int)cpp->Can_Tiberium_Spread(), (int)cnc_cell_can_tiberium_spread(rs));
		CHECK_EQ(0, (int)cnc_cell_can_tiberium_spread(rs));
		CHECK_EQ((int)cpp->Grow_Tiberium(), (int)cnc_cell_grow_tiberium(rs));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_get_cell_overlay_data(rs));
		CHECK_EQ(6, cnc_cell_get_cell_overlay_data(rs));
		cpp->OverlayData = 11;
		cnc_cell_set_cell_overlay_data(rs, 11);
		CHECK_EQ((int)cpp->Can_Tiberium_Grow(), (int)cnc_cell_can_tiberium_grow(rs));
		CHECK_EQ(0, (int)cnc_cell_can_tiberium_grow(rs));
		CHECK_EQ((int)cpp->Grow_Tiberium(), (int)cnc_cell_grow_tiberium(rs));
		CHECK_EQ((int)cpp->Can_Tiberium_Spread(), (int)cnc_cell_can_tiberium_spread(rs));
		CHECK_EQ(1, (int)cnc_cell_can_tiberium_spread(rs));
		// Germinate requires Map.In_Radar, a false recorder on both sides.
		CHECK_EQ((int)cpp->Can_Tiberium_Germinate(), (int)cnc_cell_can_tiberium_germinate(rs));
		CHECK_EQ(0, (int)cnc_cell_can_tiberium_germinate(rs));
		CHECK_EQ((int)cpp->Spread_Tiberium(false), (int)cnc_cell_spread_tiberium(rs, false));
		CHECK_EQ((int)cpp->Spread_Tiberium(true), (int)cnc_cell_spread_tiberium(rs, true));

		cpp->TType = TEMPLATE_BRIDGE1;
		cnc_cell_set_cell_ttype(rs, TEMPLATE_BRIDGE1);
		CHECK_EQ((int)cpp->Is_Bridge_Here(), (int)cnc_cell_is_bridge_here(rs));
		CHECK_EQ(1, (int)cnc_cell_is_bridge_here(rs));
		cpp->TType = TEMPLATE_CLEAR1;
		cnc_cell_set_cell_ttype(rs, TEMPLATE_CLEAR1);
		CHECK_EQ((int)cpp->Is_Bridge_Here(), (int)cnc_cell_is_bridge_here(rs));
		CHECK_EQ(0, (int)cnc_cell_is_bridge_here(rs));
	}

	// --- Goodie_Check. ---
	{
		Session.Type = GAME_NORMAL;
		cnc_cell_set_session_type(GAME_NORMAL);
		Rule.SoloCrateMoney = 2000;
		Rule.SilverCrate = CRATE_MONEY;
		Rule.WoodCrate = CRATE_MONEY;
		Rule.WaterCrate = CRATE_MONEY;
		cnc_cell_set_rule_solo_crate_money(2000);
		cnc_cell_set_rule_crates(CRATE_MONEY, CRATE_MONEY, CRATE_MONEY);
		CellClass *cpp = cpp_cell(300);
		void *rs = cnc_cell_map_cell(300);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		FootClass cpp_foot;
		cpp_foot.House = HouseClass::As_Pointer(HOUSE_GOOD);
		HouseTypes[HOUSE_GOOD].House = HOUSE_GOOD;
		cpp_foot.House->Class = &HouseTypes[HOUSE_GOOD];
		void *rs_foot = cnc_cell_new_foot(HOUSE_GOOD);
		cnc_cell_set_housetype_house(HOUSE_GOOD, HOUSE_GOOD);
		cnc_cell_set_house_class(HOUSE_GOOD, HOUSE_GOOD);

		// No crate overlay: RA Goodie_Check still returns true (the
		// shipped body returns true unconditionally at the end).
		CHECK_EQ((int)cpp->Goodie_Check(&cpp_foot), (int)cnc_cell_goodie_check(rs, rs_foot));
		CHECK_EQ(1, (int)cnc_cell_goodie_check(rs, rs_foot));

		OverlayTypes[OVERLAY_STEEL_CRATE].IsCrate = 1;
		cnc_cell_set_overlay_type(OVERLAY_STEEL_CRATE, 0, 1, 0, LAND_CLEAR, 0, 0);
		cpp->Overlay = OVERLAY_STEEL_CRATE;
		cnc_cell_set_cell_overlay(rs, OVERLAY_STEEL_CRATE);
		cpp->OverlayData = 4;
		cnc_cell_set_cell_overlay_data(rs, 4);
		CHECK_EQ((int)cpp->Goodie_Check(&cpp_foot), (int)cnc_cell_goodie_check(rs, rs_foot));
		CHECK_EQ(1, (int)cnc_cell_goodie_check(rs, rs_foot));
		// RA leaves overlay removal to Map.Remove_Crate (stub no-op).
		CHECK_EQ((int)cpp->Overlay, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ((int)OVERLAY_STEEL_CRATE, cnc_cell_get_cell_overlay(rs));

		OverlayTypes[OVERLAY_WOOD_CRATE].IsCrate = 1;
		cnc_cell_set_overlay_type(OVERLAY_WOOD_CRATE, 0, 1, 0, LAND_CLEAR, 0, 0);
		cpp->Overlay = OVERLAY_WOOD_CRATE;
		cnc_cell_set_cell_overlay(rs, OVERLAY_WOOD_CRATE);
		cpp->OverlayData = 2;
		cnc_cell_set_cell_overlay_data(rs, 2);
		CHECK_EQ((int)cpp->Goodie_Check(&cpp_foot), (int)cnc_cell_goodie_check(rs, rs_foot));
		CHECK_EQ((int)cpp->Overlay, cnc_cell_get_cell_overlay(rs));
		CHECK_EQ((int)cpp->Goodie_Check(0), (int)cnc_cell_goodie_check(rs, 0));
		cnc_cell_destroy_foot(rs_foot);
	}

	// --- Get_Template_Info. ---
	{
		CellClass *cpp = cpp_cell(310);
		void *rs = cnc_cell_map_cell(310);
		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		TemplateTypes[TEMPLATE_CLEAR1].Land = LAND_CLEAR;
		TemplateTypes[TEMPLATE_CLEAR1].IniName = "";
		cnc_cell_set_template_type(TEMPLATE_CLEAR1, LAND_CLEAR);
		cnc_cell_set_template_name(TEMPLATE_CLEAR1, "");
		std::memset(&TemplateTypes[5], 0, sizeof(TemplateTypes[5]));
		TemplateTypes[5].IniName = "TEST";
		TemplateTypes[5].ImageData = (void *)(uintptr_t)0x1234;
		cnc_cell_set_template_name(5, "TEST");
		cnc_cell_set_template_image_data(5, (const void *)(uintptr_t)0x1234);
		cpp->TType = (TemplateType)5;
		cnc_cell_set_cell_ttype(rs, 5);
		cpp->TIcon = 7;
		cnc_cell_set_cell_ticon(rs, 7);
		char cpp_name[32] = {0};
		int cpp_icon = -1;
		void *cpp_image = 0;
		char rs_name[32] = {0};
		int rs_icon = -1;
		void *rs_image = 0;
		CHECK_EQ((int)cpp->Get_Template_Info(cpp_name, cpp_icon, cpp_image), (int)cnc_cell_get_template_info(rs, rs_name, &rs_icon, &rs_image));
		CHECK_EQ(cpp_icon, rs_icon);
		CHECK_EQ(7, rs_icon);
		CHECK_EQ((int)(uintptr_t)cpp_image, (int)(uintptr_t)rs_image);
		CHECK_EQ(0, std::strcmp(cpp_name, rs_name));
		CHECK_EQ(0, std::strcmp(rs_name, "TEST"));

		reset_cpp(cpp);
		cnc_cell_reset_cell(rs);
		CHECK_EQ((int)cpp->Get_Template_Info(cpp_name, cpp_icon, cpp_image), (int)cnc_cell_get_template_info(rs, rs_name, &rs_icon, &rs_image));
		CHECK_EQ(cpp_icon, rs_icon);
		CHECK_EQ(cpp->Clear_Icon(), rs_icon);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
