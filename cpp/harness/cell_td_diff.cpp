// Differential test: `CellClass` from TIBERIANDAWN/CELL.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/cell_td/`; the Rust side is `rust/cnc_cell_td`. Both are
// driven with the same fixture state (map cells, ground rows, type
// tables, houses, GameToPlay) and every observable -- constructor
// sentinels, cell number/coord identity, spot math, land recalculation,
// tiberium/wall reduction, buildability, occupier/overlapper chains,
// flag placement, per-player masks, concrete/wall imagery, tiberium
// smoothing, crate goodies and template info -- is compared.
//
// What is worth pinning, read off the shipped functions:
//
//   * the constructor zeroes the cell and sets the empty sentinels
//     (OVERLAY_NONE/SMUDGE_NONE/TEMPLATE_NONE/HOUSE_NONE/LAND_COUNT);
//   * `Cell_Number` is `Map.ID(this)`: -1 before the map storage exists,
//     the array index inside it; `Validate` is the 0..4095 range check;
//   * `Spot_Index`/`Closest_Free_Spot` follow the shipped center/corner
//     distance table and the vehicle/monolith block;
//   * `Recalc_Attributes` takes the overlay land, then the template
//     AltIcons exception, then the template default;
//   * `Reduce_Tiberium`/`Reduce_Wall` step one level per call and the
//     wall is destroyed exactly at DamageLevels;
//   * `Occupy_Down`/`Overlap_Down` maintain the shipped chains and
//     bits (the overlapper scan keeps the last empty slot, so slots
//     fill from the end; a building bumps a unit out);
//   * `Cell_Occupier` skips inactive heads and zeroes OccupierPtr;
//   * `Flag_Place`/`Flag_Remove` toggle IsFlagged/Owner and the CTF
//     flag animation pointer;
//   * `Concrete_Calc` defaults odd columns to C_RIGHT and even to
//     C_LEFT; `Wall_Update` writes neighbour-facing icon bits;
//   * `Tiberium_Adjust` walks the _adj smoothing table by tiberium
//     neighbour count;
//   * `Goodie_Check` pays the GAME_NORMAL money crate and destroys
//     the steel crate under a steel check.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#define private public
#include "cell.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_cell_td_new(void);
void cnc_cell_td_destroy(void *cell);
void *cnc_cell_td_map_cell(int cell);
void *cnc_cell_td_new_object(int rtti);
void *cnc_cell_td_new_foot(int house);
void cnc_cell_td_destroy_object(void *object);
void cnc_cell_td_set_object_next(void *object, void *next);
void cnc_cell_td_set_object_active(void *object, uint32_t value);
void cnc_cell_td_set_object_coord(void *object, uint32_t value);
void cnc_cell_td_set_foot_house(void *foot, int house);
void *cnc_cell_td_house(int house);
void cnc_cell_td_set_house_class(int house, int type_index);
void cnc_cell_td_set_housetype_house(int index, int value);
void cnc_cell_td_set_housetype_color(int index, int value);
void cnc_cell_td_set_house_is_human(int house, uint32_t value);
void cnc_cell_td_set_house_credits(int house, int64_t value);
int64_t cnc_cell_td_get_house_credits(int house);
void cnc_cell_td_set_game_to_play(int value);
void cnc_cell_td_set_scenario_init(int value);
void cnc_cell_td_set_player_ptr(int house);
void cnc_cell_td_set_mplayer_count(int value);
void cnc_cell_td_set_mplayer_bases(int value);
void cnc_cell_td_set_mplayer_house(int index, int value);
void cnc_cell_td_set_ground(int index, int color, bool build);
void cnc_cell_td_set_overlay_type(int index, uint32_t is_wall, uint32_t is_crate, int land, int damage_levels, int damage_points);
void cnc_cell_td_set_template_type(int index, int land, int alt_land, const char *alt_icons);
void cnc_cell_td_set_template_name(int index, const char *value);
void cnc_cell_td_set_template_image_data(int index, const void *value);
void cnc_cell_td_set_smudge_type(int index, uint32_t is_bib);
void cnc_cell_td_reset_cell(void *cell);
void cnc_cell_td_set_cell_overlay(void *cell, int value);
int cnc_cell_td_get_cell_overlay(const void *cell);
void cnc_cell_td_set_cell_overlay_data(void *cell, int value);
int cnc_cell_td_get_cell_overlay_data(const void *cell);
void cnc_cell_td_set_cell_smudge(void *cell, int value);
void cnc_cell_td_set_cell_ttype(void *cell, int value);
void cnc_cell_td_set_cell_ticon(void *cell, int value);
void cnc_cell_td_set_cell_land(void *cell, int value);
int cnc_cell_td_get_cell_land(const void *cell);
void cnc_cell_td_set_cell_owner(void *cell, int value);
int cnc_cell_td_get_cell_owner(const void *cell);
void cnc_cell_td_set_cell_flag_composite(void *cell, int value);
int cnc_cell_td_get_cell_flag_composite(const void *cell);
void cnc_cell_td_set_cell_is_visible(void *cell, uint32_t value);
void cnc_cell_td_set_cell_is_mapped(void *cell, uint32_t value);
void cnc_cell_td_set_cell_is_trigger(void *cell, uint32_t value);
void cnc_cell_td_set_cell_occupier(void *cell, void *value);
void *cnc_cell_td_get_cell_occupier(const void *cell);
void *cnc_cell_td_get_cell_overlapper(const void *cell, int index);
int cnc_cell_td_validate(const void *cell);
int cnc_cell_td_cell_number(const void *cell);
uint32_t cnc_cell_td_cell_coord(const void *cell);
int cnc_cell_td_cell_color(const void *cell, bool override_);
int cnc_cell_td_clear_icon(const void *cell);
int cnc_cell_td_spot_index(uint32_t coord);
uint32_t cnc_cell_td_closest_free_spot(const void *cell, uint32_t coord, bool any);
bool cnc_cell_td_is_spot_free(const void *cell, int spot);
bool cnc_cell_td_is_generally_clear(const void *cell, bool ignore_cloaked);
bool cnc_cell_td_is_clear_to_move(const void *cell, bool ignoreinfantry, bool ignorevehicles);
int cnc_cell_td_land_type(const void *cell);
void cnc_cell_td_override_land_type(void *cell, int value);
void cnc_cell_td_recalc_attributes(void *cell);
int cnc_cell_td_reduce_tiberium(void *cell, int levels);
int cnc_cell_td_reduce_wall(void *cell, int damage);
int64_t cnc_cell_td_tiberium_adjust(void *cell, bool pregame);
void cnc_cell_td_concrete_calc(void *cell);
void cnc_cell_td_wall_update(void *cell);
void cnc_cell_td_occupy_down(void *cell, void *object);
void cnc_cell_td_occupy_up(void *cell, void *object);
void cnc_cell_td_overlap_down(void *cell, void *object);
void cnc_cell_td_overlap_up(void *cell, void *object);
void *cnc_cell_td_cell_occupier(const void *cell);
void *cnc_cell_td_cell_find_object(const void *cell, int rtti);
void *cnc_cell_td_cell_building(const void *cell);
void *cnc_cell_td_cell_unit(const void *cell);
void *cnc_cell_td_cell_infantry(const void *cell);
void *cnc_cell_td_cell_terrain(const void *cell);
void *cnc_cell_td_cell_object(const void *cell, int x, int y);
void *cnc_cell_td_cell_techno(const void *cell, int x, int y);
void *cnc_cell_td_adjacent_cell(const void *cell, int face);
bool cnc_cell_td_flag_place(void *cell, int house);
bool cnc_cell_td_flag_remove(void *cell);
uint32_t cnc_cell_td_get_is_flagged(const void *cell);
void cnc_cell_td_set_mapped_house(void *cell, int house, bool set);
bool cnc_cell_td_is_mapped_house(const void *cell, int house);
void cnc_cell_td_set_visible_house(void *cell, int house, bool set);
bool cnc_cell_td_is_visible_house(const void *cell, int house);
uint32_t cnc_cell_td_get_mapped_mask(const void *cell);
uint32_t cnc_cell_td_get_visible_mask(const void *cell);
bool cnc_cell_td_goodie_check(void *cell, void *object, bool check_steel);
bool cnc_cell_td_get_template_info(void *cell, char *name, int *icon, void **image_data);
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
	{
		CellClass *cpp = new CellClass();
		void *rs = cnc_cell_td_new();
		CHECK_EQ((int)cpp->Overlay, (int)OVERLAY_NONE);
		CHECK_EQ((int)cpp->Overlay, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ((int)cpp->Smudge, (int)SMUDGE_NONE);
		CHECK_EQ((int)cpp->TType, (int)TEMPLATE_NONE);
		CHECK_EQ((int)cpp->Owner, (int)HOUSE_NONE);
		CHECK_EQ((int)cpp->InfType, (int)HOUSE_NONE);
		CHECK_EQ((int)cpp->OverrideLand, (int)LAND_COUNT);
		CHECK_EQ((int)cpp->Land, (int)LAND_CLEAR);
		CHECK_EQ(cpp->Cell_Number(), cnc_cell_td_cell_number(rs));
		CHECK_EQ(-1, cnc_cell_td_cell_number(rs));
		CHECK_EQ(cpp->Validate(), cnc_cell_td_validate(rs));
		CHECK_EQ(0, cnc_cell_td_validate(rs));
		delete cpp;
		cnc_cell_td_destroy(rs);
	}

	// --- Map identity: number, coord, clear icon, adjacent, target. ---
	{
		CellClass *cpp = cpp_cell(100);
		void *rs = cnc_cell_td_map_cell(100);
		CHECK_EQ(cpp->Cell_Number(), cnc_cell_td_cell_number(rs));
		CHECK_EQ(100, cnc_cell_td_cell_number(rs));
		CHECK_EQ(cpp->Validate(), cnc_cell_td_validate(rs));
		CHECK_EQ(1, cnc_cell_td_validate(rs));
		CHECK_EQ((long long)cpp->Cell_Coord(), (long long)cnc_cell_td_cell_coord(rs));
		CHECK_EQ(cpp->Clear_Icon(), cnc_cell_td_clear_icon(rs));
		CHECK_EQ((int)(cpp->Adjacent_Cell(FACING_E) == cpp_cell(101)), (int)(cnc_cell_td_adjacent_cell(rs, FACING_E) == cnc_cell_td_map_cell(101)));
		CHECK_EQ((int)(cpp->Adjacent_Cell(FACING_NONE) == cpp), (int)(cnc_cell_td_adjacent_cell(rs, FACING_NONE) == rs));
		CHECK_EQ((int)(cpp->Adjacent_Cell(FACING_COUNT) == 0), (int)(cnc_cell_td_adjacent_cell(rs, FACING_COUNT) == 0));
		CHECK_EQ((int)cpp->As_Target(), (int)(((1) << 12) | 100));
	}

	// --- Spot math. ---
	{
		CHECK_EQ(CellClass::Spot_Index(XY_Coord(0x80, 0x80)), cnc_cell_td_spot_index(XY_Coord(0x80, 0x80)));
		CHECK_EQ(0, cnc_cell_td_spot_index(XY_Coord(0x80, 0x80)));
		CHECK_EQ(1, cnc_cell_td_spot_index(XY_Coord(0x40, 0x40)));
		CHECK_EQ(2, cnc_cell_td_spot_index(XY_Coord(0xC0, 0x40)));
		CHECK_EQ(3, cnc_cell_td_spot_index(XY_Coord(0x40, 0xC0)));
		CHECK_EQ(4, cnc_cell_td_spot_index(XY_Coord(0xC0, 0xC0)));

		CellClass *cpp = cpp_cell(200);
		void *rs = cnc_cell_td_map_cell(200);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		CHECK_EQ(cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80)), (long long)cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ((long long)0x00800080LL, (long long)cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		cpp->Flag.Composite = 0x20;
		cnc_cell_td_set_cell_flag_composite(rs, 0x20);
		CHECK_EQ((int)cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80)), (int)cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ(0, (int)cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ((int)cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80), true), (int)cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), true));
		cpp->Flag.Composite = 0x01;
		cnc_cell_td_set_cell_flag_composite(rs, 0x01);
		uint32_t cpp_pick = cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80));
		uint32_t rs_pick = cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), false);
		CHECK_EQ((int)(cpp_pick != 0), (int)(rs_pick != 0));
		CHECK_EQ((int)cpp->Is_Spot_Free(0), (int)cnc_cell_td_is_spot_free(rs, 0));
		cpp->Flag.Composite = 0x1F;
		cnc_cell_td_set_cell_flag_composite(rs, 0x1F);
		CHECK_EQ((int)cpp->Closest_Free_Spot(XY_Coord(0x80, 0x80)), (int)cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
		CHECK_EQ(0, (int)cnc_cell_td_closest_free_spot(rs, XY_Coord(0x80, 0x80), false));
	}

	// --- Land type + Recalc_Attributes. ---
	{
		CellClass *cpp = cpp_cell(210);
		void *rs = cnc_cell_td_map_cell(210);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		cpp->Land = LAND_WATER;
		cnc_cell_td_set_cell_land(rs, LAND_WATER);
		CHECK_EQ((int)cpp->Land_Type(), cnc_cell_td_land_type(rs));
		cpp->Override_Land_Type(LAND_ROCK);
		cnc_cell_td_override_land_type(rs, LAND_ROCK);
		CHECK_EQ((int)cpp->Land_Type(), cnc_cell_td_land_type(rs));
		CHECK_EQ((int)LAND_ROCK, cnc_cell_td_land_type(rs));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		OverlayTypes[OVERLAY_TIBERIUM1].Land = LAND_TIBERIUM;
		cnc_cell_td_set_overlay_type(OVERLAY_TIBERIUM1, 0, 0, LAND_TIBERIUM, 0, 0);
		cpp->Overlay = OVERLAY_TIBERIUM1;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_TIBERIUM1);
		cpp->Recalc_Attributes();
		cnc_cell_td_recalc_attributes(rs);
		CHECK_EQ((int)cpp->Land, cnc_cell_td_get_cell_land(rs));
		CHECK_EQ((int)LAND_TIBERIUM, cnc_cell_td_get_cell_land(rs));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		TemplateTypes[TEMPLATE_CLEAR1].Land = LAND_ROAD;
		TemplateTypes[TEMPLATE_CLEAR1].AltLand = LAND_BEACH;
		TemplateTypes[TEMPLATE_CLEAR1].AltIcons = 0;
		cnc_cell_td_set_template_type(TEMPLATE_CLEAR1, LAND_ROAD, LAND_BEACH, 0);
		cpp->TType = TEMPLATE_CLEAR1;
		cnc_cell_td_set_cell_ttype(rs, TEMPLATE_CLEAR1);
		cpp->Recalc_Attributes();
		cnc_cell_td_recalc_attributes(rs);
		CHECK_EQ((int)cpp->Land, cnc_cell_td_get_cell_land(rs));
		CHECK_EQ((int)LAND_ROAD, cnc_cell_td_get_cell_land(rs));

		static char alt_icons[3] = {5, -1, 0};
		TemplateTypes[TEMPLATE_CLEAR1].AltIcons = alt_icons;
		cnc_cell_td_set_template_type(TEMPLATE_CLEAR1, LAND_ROAD, LAND_BEACH, alt_icons);
		cpp->TIcon = 5;
		cnc_cell_td_set_cell_ticon(rs, 5);
		cpp->Recalc_Attributes();
		cnc_cell_td_recalc_attributes(rs);
		CHECK_EQ((int)LAND_BEACH, cnc_cell_td_get_cell_land(rs));
		cpp->TIcon = 9;
		cnc_cell_td_set_cell_ticon(rs, 9);
		cpp->Recalc_Attributes();
		cnc_cell_td_recalc_attributes(rs);
		CHECK_EQ((int)cpp->Land, cnc_cell_td_get_cell_land(rs));
		CHECK_EQ((int)LAND_ROAD, cnc_cell_td_get_cell_land(rs));
	}

	// --- Tiberium / wall reduction. ---
	{
		CellClass *cpp = cpp_cell(220);
		void *rs = cnc_cell_td_map_cell(220);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		cpp->Land = LAND_TIBERIUM;
		cnc_cell_td_set_cell_land(rs, LAND_TIBERIUM);
		cpp->Overlay = OVERLAY_TIBERIUM1;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_TIBERIUM1);
		cpp->OverlayData = 3;
		cnc_cell_td_set_cell_overlay_data(rs, 3);
		CHECK_EQ(cpp->Reduce_Tiberium(1), cnc_cell_td_reduce_tiberium(rs, 1));
		CHECK_EQ(2, cnc_cell_td_get_cell_overlay_data(rs));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_td_get_cell_overlay_data(rs));
		// Rust side already consumed one level above via the equality
		// call pattern mirrored here on the C++ side: drive both once
		// more in lockstep.
		CHECK_EQ(cpp->Reduce_Tiberium(5), cnc_cell_td_reduce_tiberium(rs, 5));
		CHECK_EQ((int)cpp->Overlay, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ((int)OVERLAY_NONE, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ(cpp->Reduce_Tiberium(1), cnc_cell_td_reduce_tiberium(rs, 1));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		OverlayTypes[OVERLAY_BRICK_WALL].IsWall = 1;
		OverlayTypes[OVERLAY_BRICK_WALL].DamageLevels = 2;
		OverlayTypes[OVERLAY_BRICK_WALL].DamagePoints = 100;
		cnc_cell_td_set_overlay_type(OVERLAY_BRICK_WALL, 1, 0, LAND_WALL, 2, 100);
		cpp->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_BRICK_WALL);
		CHECK_EQ(cpp->Reduce_Wall(0), cnc_cell_td_reduce_wall(rs, 0));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_td_get_cell_overlay_data(rs));
		CHECK_EQ(cpp->Reduce_Wall(100), cnc_cell_td_reduce_wall(rs, 100));
		CHECK_EQ(16, cnc_cell_td_get_cell_overlay_data(rs));
		CHECK_EQ(cpp->Reduce_Wall(100), cnc_cell_td_reduce_wall(rs, 100));
		CHECK_EQ((int)cpp->Overlay, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ((int)OVERLAY_NONE, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ((int)cpp->Owner, cnc_cell_td_get_cell_owner(rs));
	}

	// --- Generally clear + color. ---
	{
		CellClass *cpp = cpp_cell(230);
		void *rs = cnc_cell_td_map_cell(230);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		Ground[LAND_CLEAR].Color = 42;
		Ground[LAND_CLEAR].Build = true;
		Ground[LAND_WATER].Color = 7;
		Ground[LAND_WATER].Build = false;
		cnc_cell_td_set_ground(LAND_CLEAR, 42, true);
		cnc_cell_td_set_ground(LAND_WATER, 7, false);
		CHECK_EQ((int)cpp->Is_Generally_Clear(), (int)cnc_cell_td_is_generally_clear(rs, false));
		CHECK_EQ(cpp->Cell_Color(true), cnc_cell_td_cell_color(rs, true));
		CHECK_EQ((int)TBLACK, cnc_cell_td_cell_color(rs, true));
		CHECK_EQ(cpp->Cell_Color(false), cnc_cell_td_cell_color(rs, false));
		CHECK_EQ(42, cnc_cell_td_cell_color(rs, false));
		cpp->Land = LAND_WATER;
		cnc_cell_td_set_cell_land(rs, LAND_WATER);
		CHECK_EQ((int)cpp->Is_Generally_Clear(), (int)cnc_cell_td_is_generally_clear(rs, false));
		CHECK_EQ(0, (int)cnc_cell_td_is_generally_clear(rs, false));
		CHECK_EQ(7, cnc_cell_td_cell_color(rs, false));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		cpp->Flag.Composite = 0xFF;
		cnc_cell_td_set_cell_flag_composite(rs, 0xFF);
		ScenarioInit = 1;
		cnc_cell_td_set_scenario_init(1);
		CHECK_EQ((int)cpp->Is_Generally_Clear(), (int)cnc_cell_td_is_generally_clear(rs, false));
		CHECK_EQ(1, (int)cnc_cell_td_is_generally_clear(rs, false));
		ScenarioInit = 0;
		cnc_cell_td_set_scenario_init(0);
		CHECK_EQ(0, (int)cnc_cell_td_is_generally_clear(rs, false));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		cpp->Overlay = OVERLAY_FLAG_SPOT;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_FLAG_SPOT);
		CHECK_EQ((int)cpp->Is_Generally_Clear(), (int)cnc_cell_td_is_generally_clear(rs, false));
		CHECK_EQ(0, (int)cnc_cell_td_is_generally_clear(rs, false));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		SmudgeTypes[SMUDGE_BIB1].IsBib = 1;
		cnc_cell_td_set_smudge_type(SMUDGE_BIB1, 1);
		cpp->Smudge = SMUDGE_BIB1;
		cnc_cell_td_set_cell_smudge(rs, SMUDGE_BIB1);
		cpp->Owner = HOUSE_GOOD;
		cnc_cell_td_set_cell_owner(rs, HOUSE_GOOD);
		CHECK_EQ((int)cpp->Is_Generally_Clear(), (int)cnc_cell_td_is_generally_clear(rs, false));
		CHECK_EQ(0, (int)cnc_cell_td_is_generally_clear(rs, false));
	}

	// --- Occupy / overlap chains. ---
	{
		GameToPlay = GAME_NORMAL;
		cnc_cell_td_set_game_to_play(GAME_NORMAL);
		CellClass *cpp = cpp_cell(240);
		void *rs = cnc_cell_td_map_cell(240);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		ObjectClass *cpp_unit = new ObjectClass();
		cpp_unit->RTTI = RTTI_UNIT;
		cpp_unit->IsActive = 1;
		void *rs_unit = cnc_cell_td_new_object(RTTI_UNIT);
		cnc_cell_td_set_object_active(rs_unit, 1);
		ObjectClass *cpp_bldg = new ObjectClass();
		cpp_bldg->RTTI = RTTI_BUILDING;
		cpp_bldg->IsActive = 1;
		void *rs_bldg = cnc_cell_td_new_object(RTTI_BUILDING);
		cnc_cell_td_set_object_active(rs_bldg, 1);

		cpp->Occupy_Down(cpp_unit);
		cnc_cell_td_occupy_down(rs, rs_unit);
		CHECK_EQ((int)(cpp->OccupierPtr == cpp_unit), (int)(cnc_cell_td_get_cell_occupier(rs) == rs_unit));
		CHECK_EQ((int)cpp->Flag.Composite, cnc_cell_td_get_cell_flag_composite(rs));
		CHECK_EQ(0x20, cnc_cell_td_get_cell_flag_composite(rs) & 0x20);
		cpp->Occupy_Down(cpp_unit);
		cnc_cell_td_occupy_down(rs, rs_unit);
		CHECK_EQ((int)(cpp->Cell_Occupier() == cpp_unit), (int)(cnc_cell_td_cell_occupier(rs) == rs_unit));
		CHECK_EQ((int)(cpp->Cell_Find_Object(RTTI_UNIT) == cpp_unit), (int)(cnc_cell_td_cell_find_object(rs, RTTI_UNIT) == rs_unit));
		CHECK_EQ((int)(cpp->Cell_Unit() == cpp_unit), (int)(cnc_cell_td_cell_unit(rs) == rs_unit));
		CHECK_EQ((int)(cpp->Cell_Building() == 0), (int)(cnc_cell_td_cell_building(rs) == 0));
		cpp->Occupy_Up(cpp_unit);
		cnc_cell_td_occupy_up(rs, rs_unit);
		CHECK_EQ((int)(cpp->OccupierPtr == 0), (int)(cnc_cell_td_get_cell_occupier(rs) == 0));
		CHECK_EQ(0, cnc_cell_td_get_cell_flag_composite(rs) & 0x20);

		cpp->Occupy_Down(cpp_bldg);
		cnc_cell_td_occupy_down(rs, rs_bldg);
		CHECK_EQ(0x80, cnc_cell_td_get_cell_flag_composite(rs) & 0x80);
		cpp->Occupy_Up(cpp_bldg);
		cnc_cell_td_occupy_up(rs, rs_bldg);
		CHECK_EQ(0, cnc_cell_td_get_cell_flag_composite(rs) & 0x80);

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		ObjectClass *ca = new ObjectClass();
		ca->RTTI = RTTI_UNIT;
		ca->IsActive = 1;
		ObjectClass *cb = new ObjectClass();
		cb->RTTI = RTTI_UNIT;
		cb->IsActive = 1;
		ObjectClass *cc = new ObjectClass();
		cc->RTTI = RTTI_UNIT;
		cc->IsActive = 1;
		void *ra = cnc_cell_td_new_object(RTTI_UNIT);
		void *rb = cnc_cell_td_new_object(RTTI_UNIT);
		void *rc = cnc_cell_td_new_object(RTTI_UNIT);
		cnc_cell_td_set_object_active(ra, 1);
		cnc_cell_td_set_object_active(rb, 1);
		cnc_cell_td_set_object_active(rc, 1);
		cpp->Overlap_Down(ca);
		cnc_cell_td_overlap_down(rs, ra);
		cpp->Overlap_Down(cb);
		cnc_cell_td_overlap_down(rs, rb);
		cpp->Overlap_Down(cc);
		cnc_cell_td_overlap_down(rs, rc);
		// Slots fill from the end: [c, b, a] on both sides.
		CHECK_EQ((int)(cpp->Overlapper[0] == cc && cpp->Overlapper[1] == cb && cpp->Overlapper[2] == ca), 1);
		CHECK_EQ((int)(cnc_cell_td_get_cell_overlapper(rs, 0) == rc && cnc_cell_td_get_cell_overlapper(rs, 1) == rb && cnc_cell_td_get_cell_overlapper(rs, 2) == ra), 1);
		cpp->Overlap_Down(ca);
		cnc_cell_td_overlap_down(rs, ra);
		CHECK_EQ((int)(cpp->Overlapper[0] == cc && cpp->Overlapper[2] == ca), 1);
		cpp->Overlap_Down(cpp_bldg);
		cnc_cell_td_overlap_down(rs, rs_bldg);
		CHECK_EQ((int)(cpp->Overlapper[0] == cpp_bldg), 1);
		CHECK_EQ((int)(cnc_cell_td_get_cell_overlapper(rs, 0) == rs_bldg), 1);
		cpp->Overlap_Up(cb);
		cnc_cell_td_overlap_up(rs, rb);
		CHECK_EQ((int)(cpp->Overlapper[1] == 0), 1);
		CHECK_EQ((int)(cnc_cell_td_get_cell_overlapper(rs, 1) == 0), 1);
		cpp->Overlap_Down(0);
		cnc_cell_td_overlap_down(rs, 0);
		CHECK_EQ((int)(cpp->Overlapper[1] == 0), 1);

		delete cpp_unit;
		delete cpp_bldg;
		delete ca;
		delete cb;
		delete cc;
		cnc_cell_td_destroy_object(rs_unit);
		cnc_cell_td_destroy_object(rs_bldg);
		cnc_cell_td_destroy_object(ra);
		cnc_cell_td_destroy_object(rb);
		cnc_cell_td_destroy_object(rc);
	}

	// --- Occupier chain + inactive head quirk. ---
	{
		CellClass *cpp = cpp_cell(250);
		void *rs = cnc_cell_td_map_cell(250);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		ObjectClass *first = new ObjectClass();
		first->RTTI = RTTI_UNIT;
		first->IsActive = 0;
		ObjectClass *second = new ObjectClass();
		second->RTTI = RTTI_BUILDING;
		second->IsActive = 1;
		first->Next = second;
		cpp->OccupierPtr = first;
		void *rfirst = cnc_cell_td_new_object(RTTI_UNIT);
		void *rsecond = cnc_cell_td_new_object(RTTI_BUILDING);
		cnc_cell_td_set_object_active(rsecond, 1);
		cnc_cell_td_set_object_next(rfirst, rsecond);
		cnc_cell_td_set_cell_occupier(rs, rfirst);
		CHECK_EQ((int)(cpp->Cell_Occupier() == second), (int)(cnc_cell_td_cell_occupier(rs) == rsecond));
		CHECK_EQ((int)(cpp->OccupierPtr == 0), (int)(cnc_cell_td_get_cell_occupier(rs) == 0));
		cpp->OccupierPtr = first;
		cnc_cell_td_set_cell_occupier(rs, rfirst);
		first->IsActive = 1;
		cnc_cell_td_set_object_active(rfirst, 1);
		CHECK_EQ((int)(cpp->Cell_Building() == second), (int)(cnc_cell_td_cell_building(rs) == rsecond));
		CHECK_EQ((int)(cpp->Cell_Object(0, 0) == 0), (int)(cnc_cell_td_cell_object(rs, 0, 0) == 0));
		CHECK_EQ((int)(cpp->Cell_Terrain() == 0), (int)(cnc_cell_td_cell_terrain(rs) == 0));
		CHECK_EQ((int)(cpp->Cell_Infantry() == 0), (int)(cnc_cell_td_cell_infantry(rs) == 0));
		CHECK_EQ((int)(cpp->Cell_Techno(0, 0) == 0), (int)(cnc_cell_td_cell_techno(rs, 0, 0) == 0));
		delete first;
		delete second;
		cnc_cell_td_destroy_object(rfirst);
		cnc_cell_td_destroy_object(rsecond);
	}

	// --- Flags + per-player masks. ---
	{
		CellClass *cpp = cpp_cell(260);
		void *rs = cnc_cell_td_map_cell(260);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		Ground[LAND_CLEAR].Build = true;
		cnc_cell_td_set_ground(LAND_CLEAR, 42, true);
		CHECK_EQ((int)cpp->Flag_Place(HOUSE_GOOD), (int)cnc_cell_td_flag_place(rs, HOUSE_GOOD));
		CHECK_EQ((int)cpp->IsFlagged, (int)cnc_cell_td_get_is_flagged(rs));
		CHECK_EQ((int)cpp->Owner, cnc_cell_td_get_cell_owner(rs));
		CHECK_EQ((int)(cpp->CTFFlag != 0), 1);
		CHECK_EQ((int)cpp->Flag_Place(HOUSE_BAD), (int)cnc_cell_td_flag_place(rs, HOUSE_BAD));
		CHECK_EQ(0, (int)cnc_cell_td_flag_place(rs, HOUSE_BAD));
		CHECK_EQ((int)cpp->Flag_Remove(), (int)cnc_cell_td_flag_remove(rs));
		CHECK_EQ((int)cpp->Owner, cnc_cell_td_get_cell_owner(rs));
		CHECK_EQ((int)(cpp->CTFFlag == 0), 1);
		CHECK_EQ((int)cpp->Flag_Remove(), (int)cnc_cell_td_flag_remove(rs));

		cpp->Set_Mapped(HOUSE_GOOD, true);
		cnc_cell_td_set_mapped_house(rs, HOUSE_GOOD, true);
		CHECK_EQ((int)cpp->IsMappedByPlayerMask, (int)cnc_cell_td_get_mapped_mask(rs));
		CHECK_EQ(1, (int)cnc_cell_td_get_mapped_mask(rs));
		CHECK_EQ((int)cpp->Is_Mapped(HOUSE_GOOD), (int)cnc_cell_td_is_mapped_house(rs, HOUSE_GOOD));
		CHECK_EQ((int)cpp->Is_Mapped((HousesType)1), (int)cnc_cell_td_is_mapped_house(rs, 1));
		cpp->Set_Mapped(HOUSE_GOOD, false);
		cnc_cell_td_set_mapped_house(rs, HOUSE_GOOD, false);
		CHECK_EQ(0, (int)cnc_cell_td_get_mapped_mask(rs));
		cpp->Set_Visible((HousesType)3, true);
		cnc_cell_td_set_visible_house(rs, 3, true);
		CHECK_EQ((int)cpp->IsVisibleByPlayerMask, (int)cnc_cell_td_get_visible_mask(rs));
		CHECK_EQ(1 << 3, (int)cnc_cell_td_get_visible_mask(rs));
		CHECK_EQ((int)cpp->Is_Visible((HousesType)3), (int)cnc_cell_td_is_visible_house(rs, 3));

		HouseTypes[2].House = (HousesType)2;
		cnc_cell_td_set_housetype_house(2, 2);
		HouseClass *cpp_player = HouseClass::As_Pointer((HousesType)2);
		cpp_player->Class = &HouseTypes[2];
		cpp_player->IsHuman = 1;
		cnc_cell_td_set_house_class(2, 2);
		cnc_cell_td_set_house_is_human(2, 1);
		GameToPlay = GAME_NORMAL;
		cnc_cell_td_set_game_to_play(GAME_NORMAL);
		cpp->Set_Mapped(cpp_player, true);
		cnc_cell_td_set_mapped_house(rs, 2, true);
		// Rust pointer overload goes through the same slot: drive it
		// via the ABI house pointer in the parity suite; here the mask
		// bit for house 2 must be set on both sides.
		CHECK_EQ((int)cpp->Is_Mapped((HousesType)2), (int)cnc_cell_td_is_mapped_house(rs, 2));
		CHECK_EQ((int)cpp->IsMapped, 1);
		cpp->Set_Visible(cpp_player, true);
		cnc_cell_td_set_visible_house(rs, 2, true);
		CHECK_EQ((int)cpp->Is_Visible((HousesType)2), (int)cnc_cell_td_is_visible_house(rs, 2));
		CHECK_EQ((int)cpp->IsVisible, 1);
		CHECK_EQ((int)cpp->Is_Mapped((HouseClass *)0), 0);
	}

	// --- Concrete / wall imagery. ---
	{
		CellClass *cpp = cpp_cell(270);
		void *rs = cnc_cell_td_map_cell(270);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		cpp->OverlayData = 9;
		cnc_cell_td_set_cell_overlay_data(rs, 9);
		cpp->Concrete_Calc();
		cnc_cell_td_concrete_calc(rs);
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_td_get_cell_overlay_data(rs));
		CHECK_EQ(9, cnc_cell_td_get_cell_overlay_data(rs));

		CellClass *cpp_odd = cpp_cell(271);
		void *rs_odd = cnc_cell_td_map_cell(271);
		reset_cpp(cpp_odd);
		cnc_cell_td_reset_cell(rs_odd);
		cpp_odd->Overlay = OVERLAY_CONCRETE;
		cnc_cell_td_set_cell_overlay(rs_odd, OVERLAY_CONCRETE);
		cpp_odd->OverlayData = 9;
		cnc_cell_td_set_cell_overlay_data(rs_odd, 9);
		cpp_odd->Concrete_Calc();
		cnc_cell_td_concrete_calc(rs_odd);
		CHECK_EQ((int)cpp_odd->OverlayData, cnc_cell_td_get_cell_overlay_data(rs_odd));
		CHECK_EQ(1, cnc_cell_td_get_cell_overlay_data(rs_odd));

		CellClass *cpp_even = cpp_cell(272);
		void *rs_even = cnc_cell_td_map_cell(272);
		reset_cpp(cpp_even);
		cnc_cell_td_reset_cell(rs_even);
		cpp_even->Overlay = OVERLAY_CONCRETE;
		cnc_cell_td_set_cell_overlay(rs_even, OVERLAY_CONCRETE);
		cpp_even->OverlayData = 9;
		cnc_cell_td_set_cell_overlay_data(rs_even, 9);
		cpp_even->Concrete_Calc();
		cnc_cell_td_concrete_calc(rs_even);
		CHECK_EQ((int)cpp_even->OverlayData, cnc_cell_td_get_cell_overlay_data(rs_even));
		CHECK_EQ(0, cnc_cell_td_get_cell_overlay_data(rs_even));

		CellClass *a = cpp_cell(280);
		CellClass *b = cpp_cell(281);
		void *ra = cnc_cell_td_map_cell(280);
		void *rb = cnc_cell_td_map_cell(281);
		reset_cpp(a);
		reset_cpp(b);
		cnc_cell_td_reset_cell(ra);
		cnc_cell_td_reset_cell(rb);
		OverlayTypes[OVERLAY_BRICK_WALL].IsWall = 1;
		OverlayTypes[OVERLAY_BRICK_WALL].DamageLevels = 2;
		OverlayTypes[OVERLAY_BRICK_WALL].DamagePoints = 100;
		cnc_cell_td_set_overlay_type(OVERLAY_BRICK_WALL, 1, 0, LAND_WALL, 2, 100);
		a->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_td_set_cell_overlay(ra, OVERLAY_BRICK_WALL);
		b->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_td_set_cell_overlay(rb, OVERLAY_BRICK_WALL);
		b->OverlayData = 0x20;
		cnc_cell_td_set_cell_overlay_data(rb, 0x20);
		a->Wall_Update();
		cnc_cell_td_wall_update(ra);
		CHECK_EQ((int)b->OverlayData, cnc_cell_td_get_cell_overlay_data(rb));
		CHECK_EQ(0x28, cnc_cell_td_get_cell_overlay_data(rb));

		CellClass *plain = cpp_cell(282);
		void *rplain = cnc_cell_td_map_cell(282);
		reset_cpp(plain);
		cnc_cell_td_reset_cell(rplain);
		plain->Wall_Update();
		cnc_cell_td_wall_update(rplain);
		CHECK_EQ((int)plain->OverlayData, cnc_cell_td_get_cell_overlay_data(rplain));
	}

	// --- Tiberium_Adjust + Is_Clear_To_Move. ---
	{
		CellClass *cpp = cpp_cell(290);
		void *rs = cnc_cell_td_map_cell(290);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		OverlayTypes[OVERLAY_TIBERIUM1].Land = LAND_TIBERIUM;
		cnc_cell_td_set_overlay_type(OVERLAY_TIBERIUM1, 0, 0, LAND_TIBERIUM, 0, 0);
		cpp->Overlay = OVERLAY_TIBERIUM1;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_TIBERIUM1);
		CHECK_EQ((long long)cpp->Tiberium_Adjust(false), (long long)cnc_cell_td_tiberium_adjust(rs, false));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_td_get_cell_overlay_data(rs));

		CellClass *east = cpp_cell(291);
		void *reast = cnc_cell_td_map_cell(291);
		reset_cpp(east);
		cnc_cell_td_reset_cell(reast);
		east->Overlay = OVERLAY_TIBERIUM1;
		cnc_cell_td_set_cell_overlay(reast, OVERLAY_TIBERIUM1);
		CHECK_EQ((long long)cpp->Tiberium_Adjust(false), (long long)cnc_cell_td_tiberium_adjust(rs, false));
		CHECK_EQ((int)cpp->OverlayData, cnc_cell_td_get_cell_overlay_data(rs));
		CHECK_EQ(1, cnc_cell_td_get_cell_overlay_data(rs));

		reset_cpp(east);
		cnc_cell_td_reset_cell(reast);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		CHECK_EQ((long long)cpp->Tiberium_Adjust(false), (long long)cnc_cell_td_tiberium_adjust(rs, false));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(false, false), (int)cnc_cell_td_is_clear_to_move(rs, false, false));
		cpp->Flag.Composite = 0x01;
		cnc_cell_td_set_cell_flag_composite(rs, 0x01);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(false, false), (int)cnc_cell_td_is_clear_to_move(rs, false, false));
		CHECK_EQ((int)cpp->Is_Clear_To_Move(true, false), (int)cnc_cell_td_is_clear_to_move(rs, true, false));
		cpp->Flag.Composite = 0x20;
		cnc_cell_td_set_cell_flag_composite(rs, 0x20);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(true, false), (int)cnc_cell_td_is_clear_to_move(rs, true, false));
		CHECK_EQ((int)cpp->Is_Clear_To_Move(true, true), (int)cnc_cell_td_is_clear_to_move(rs, true, true));
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		cpp->Overlay = OVERLAY_BRICK_WALL;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_BRICK_WALL);
		CHECK_EQ((int)cpp->Is_Clear_To_Move(false, false), (int)cnc_cell_td_is_clear_to_move(rs, false, false));
		CHECK_EQ(0, (int)cnc_cell_td_is_clear_to_move(rs, false, false));
	}

	// --- Goodie_Check. ---
	{
		GameToPlay = GAME_NORMAL;
		cnc_cell_td_set_game_to_play(GAME_NORMAL);
		CellClass *cpp = cpp_cell(300);
		void *rs = cnc_cell_td_map_cell(300);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		FootClass cpp_foot;
		cpp_foot.House = HouseClass::As_Pointer(HOUSE_GOOD);
		HouseTypes[HOUSE_GOOD].House = HOUSE_GOOD;
		cpp_foot.House->Class = &HouseTypes[HOUSE_GOOD];
		void *rs_foot = cnc_cell_td_new_foot(HOUSE_GOOD);
		cnc_cell_td_set_housetype_house(HOUSE_GOOD, HOUSE_GOOD);
		cnc_cell_td_set_house_class(HOUSE_GOOD, HOUSE_GOOD);

		CHECK_EQ((int)cpp->Goodie_Check(&cpp_foot, false), (int)cnc_cell_td_goodie_check(rs, rs_foot, false));
		CHECK_EQ(1, (int)cnc_cell_td_goodie_check(rs, rs_foot, false));

		OverlayTypes[OVERLAY_STEEL_CRATE].IsCrate = 1;
		cnc_cell_td_set_overlay_type(OVERLAY_STEEL_CRATE, 0, 1, LAND_CLEAR, 0, 0);
		cpp->Overlay = OVERLAY_STEEL_CRATE;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_STEEL_CRATE);
		cpp->OverlayData = 4;
		cnc_cell_td_set_cell_overlay_data(rs, 4);
		CHECK_EQ((int)cpp->Goodie_Check(&cpp_foot, true), (int)cnc_cell_td_goodie_check(rs, rs_foot, true));
		CHECK_EQ((int)cpp->Overlay, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ((int)OVERLAY_NONE, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ(0, cnc_cell_td_get_cell_overlay_data(rs));

		cpp_foot.House->Credits = 500;
		cnc_cell_td_set_house_credits(HOUSE_GOOD, 500);
		OverlayTypes[OVERLAY_WOOD_CRATE].IsCrate = 1;
		cnc_cell_td_set_overlay_type(OVERLAY_WOOD_CRATE, 0, 1, LAND_CLEAR, 0, 0);
		cpp->Overlay = OVERLAY_WOOD_CRATE;
		cnc_cell_td_set_cell_overlay(rs, OVERLAY_WOOD_CRATE);
		cpp->OverlayData = 2;
		cnc_cell_td_set_cell_overlay_data(rs, 2);
		CHECK_EQ((int)cpp->Goodie_Check(&cpp_foot, false), (int)cnc_cell_td_goodie_check(rs, rs_foot, false));
		CHECK_EQ((int)OVERLAY_NONE, cnc_cell_td_get_cell_overlay(rs));
		CHECK_EQ((long long)cpp_foot.House->Credits, (long long)cnc_cell_td_get_house_credits(HOUSE_GOOD));
		CHECK_EQ(2500, (int)cnc_cell_td_get_house_credits(HOUSE_GOOD));
		CHECK_EQ((int)cpp->Goodie_Check(0, false), (int)cnc_cell_td_goodie_check(rs, 0, false));
		cnc_cell_td_destroy_object(rs_foot);
	}

	// --- Get_Template_Info. ---
	{
		CellClass *cpp = cpp_cell(310);
		void *rs = cnc_cell_td_map_cell(310);
		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		TemplateTypes[TEMPLATE_CLEAR1].Land = LAND_CLEAR;
		TemplateTypes[TEMPLATE_CLEAR1].AltIcons = 0;
		cnc_cell_td_set_template_type(TEMPLATE_CLEAR1, LAND_CLEAR, LAND_CLEAR, 0);
		std::memset(&TemplateTypes[5], 0, sizeof(TemplateTypes[5]));
		std::strcpy(TemplateTypes[5].IniName, "TEST");
		TemplateTypes[5].ImageData = (void *)(uintptr_t)0x1234;
		cnc_cell_td_set_template_name(5, "TEST");
		cnc_cell_td_set_template_image_data(5, (const void *)(uintptr_t)0x1234);
		cpp->TType = (TemplateType)5;
		cnc_cell_td_set_cell_ttype(rs, 5);
		cpp->TIcon = 7;
		cnc_cell_td_set_cell_ticon(rs, 7);
		char cpp_name[32] = {0};
		int cpp_icon = -1;
		void *cpp_image = 0;
		char rs_name[32] = {0};
		int rs_icon = -1;
		void *rs_image = 0;
		CHECK_EQ((int)cpp->Get_Template_Info(cpp_name, cpp_icon, cpp_image), (int)cnc_cell_td_get_template_info(rs, rs_name, &rs_icon, &rs_image));
		CHECK_EQ(cpp_icon, rs_icon);
		CHECK_EQ(7, rs_icon);
		CHECK_EQ((int)(uintptr_t)cpp_image, (int)(uintptr_t)rs_image);
		CHECK_EQ(0, std::strcmp(cpp_name, rs_name));
		CHECK_EQ(0, std::strcmp(rs_name, "TEST"));

		reset_cpp(cpp);
		cnc_cell_td_reset_cell(rs);
		CHECK_EQ((int)cpp->Get_Template_Info(cpp_name, cpp_icon, cpp_image), (int)cnc_cell_td_get_template_info(rs, rs_name, &rs_icon, &rs_image));
		CHECK_EQ(cpp_icon, rs_icon);
		CHECK_EQ(cpp->Clear_Icon(), rs_icon);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
