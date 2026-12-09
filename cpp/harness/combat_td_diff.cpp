// Differential harness for `TIBERIANDAWN/COMBAT.CPP` (`Modify_Damage` and
// `Explosion_Damage`).
//
// The C++ side is the shipped body over the de-virtualised closure in
// `cpp/extracted/combat_td/combatstub.h`; the Rust side is
// `rust/cnc_combat_td`. Both are driven with the same worlds and every
// observable is compared: the damage return value, the map's overlay/tiberium
// state and its recorded call counts, and each object's `IsToDamage` flag and
// `Take_Damage` arguments.
//
// The warhead table is the shipped `CONST.CPP:111` table on both sides. The
// overlay table is rules input and is configured per scenario.

#define private public
#include "combat.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_combat_td_reset(void);
int cnc_combat_td_modify_damage(int damage, int warhead, int armor, int distance);
void cnc_combat_td_explosion_damage(uint32_t coord, uint32_t strength, void *source, int warhead);
void cnc_combat_td_set_inert(int inert);
void cnc_combat_td_set_overlay_type(int overlay, int is_wall, int is_wooden,
                                    int damage_points, int damage_levels);
void cnc_combat_td_configure_cell(int cell, int overlay, int overlay_data, int land, int owner);
int cnc_combat_td_cell_overlay(int cell);
int cnc_combat_td_cell_overlay_data(int cell);
int cnc_combat_td_cell_recalc_calls(int cell);
int cnc_combat_td_cell_redraw_calls(int cell);
int cnc_combat_td_cell_wall_updates(int cell);
void *cnc_combat_td_add_object(int cell, int rtti, uint32_t center,
                               int is_down, int is_in_limbo, int is_active);
void cnc_combat_td_object_set_next(void *object, void *next);
int cnc_combat_td_object_is_to_damage(void *object);
int cnc_combat_td_object_damage_calls(void *object);
int cnc_combat_td_object_last_damage(void *object);
int cnc_combat_td_object_last_distance(void *object);
int cnc_combat_td_object_last_warhead(void *object);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

struct PairObject {
	ObjectClass *cpp;
	void *rust;
};

PairObject objects[64];
int object_count = 0;
ObjectClass cpp_pool[64];

uint32_t xy_coord(int x, int y)
{
	return (uint32_t)(((uint32_t)y << 24) | ((uint32_t)(x & 0xFF) << 8));
}

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL %s (expected %d, got %d)\n", what, expected, actual);
	}
}

void reset_pair(void)
{
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		Map.Cells[i] = CellClass();
	}
	for (int i = 0; i < OVERLAY_COUNT; i++) {
		OverlayTypes[i] = OverlayTypeClass();
	}
	Special.IsInert = 0;
	object_count = 0;
	for (int i = 0; i < 64; i++) {
		cpp_pool[i] = ObjectClass();
		objects[i].cpp = 0;
		objects[i].rust = 0;
	}
	cnc_combat_td_reset();
}

void add_pair(int cell, int rtti, uint32_t center, int is_down, int is_in_limbo, int is_active)
{
	int index = object_count++;
	ObjectClass *obj = &cpp_pool[index];
	*obj = ObjectClass();
	obj->RTTI = (RTTIType)rtti;
	obj->Center = center;
	obj->IsDown = is_down ? 1u : 0u;
	obj->IsInLimbo = is_in_limbo ? 1u : 0u;
	obj->IsActive = is_active ? 1u : 0u;

	ObjectClass **link = &Map.Cells[cell].OccupierPtr;
	while (*link) {
		link = &(*link)->Next;
	}
	*link = obj;

	objects[index].cpp = obj;
	objects[index].rust = cnc_combat_td_add_object(cell, rtti, center,
		is_down, is_in_limbo, is_active);
}

void set_overlay_pair(int type, int wall, int wooden, int points, int levels)
{
	OverlayTypes[type].IsWall = wall ? 1u : 0u;
	OverlayTypes[type].IsWooden = wooden ? 1u : 0u;
	OverlayTypes[type].DamagePoints = points;
	OverlayTypes[type].DamageLevels = levels;
	cnc_combat_td_set_overlay_type(type, wall, wooden, points, levels);
}

void configure_cell_pair(int cell, int overlay, int data, int land, int owner)
{
	Map.Cells[cell].Overlay = (OverlayType)overlay;
	Map.Cells[cell].OverlayData = (unsigned char)data;
	Map.Cells[cell].Land = (LandType)land;
	Map.Cells[cell].Owner = (HousesType)owner;
	cnc_combat_td_configure_cell(cell, overlay, data, land, owner);
}

void compare_world(const char *label)
{
	char what[256];
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		std::snprintf(what, sizeof(what), "%s: cell %d overlay", label, i);
		check_eq((int)Map.Cells[i].Overlay, cnc_combat_td_cell_overlay(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d overlay data", label, i);
		check_eq((int)Map.Cells[i].OverlayData, cnc_combat_td_cell_overlay_data(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d recalc", label, i);
		check_eq(Map.Cells[i].RecalcCalls, cnc_combat_td_cell_recalc_calls(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d redraw", label, i);
		check_eq(Map.Cells[i].RedrawCalls, cnc_combat_td_cell_redraw_calls(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d wall updates", label, i);
		check_eq(Map.Cells[i].WallUpdates, cnc_combat_td_cell_wall_updates(i), what);
	}
	for (int i = 0; i < object_count; i++) {
		std::snprintf(what, sizeof(what), "%s: object %d damaged", label, i);
		check_eq((int)objects[i].cpp->IsToDamage,
			cnc_combat_td_object_is_to_damage(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d damage calls", label, i);
		check_eq(objects[i].cpp->DamageCalls,
			cnc_combat_td_object_damage_calls(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d last damage", label, i);
		check_eq(objects[i].cpp->LastDamage,
			cnc_combat_td_object_last_damage(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d last distance", label, i);
		check_eq(objects[i].cpp->LastDistance,
			cnc_combat_td_object_last_distance(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d last warhead", label, i);
		check_eq((int)objects[i].cpp->LastWarhead,
			cnc_combat_td_object_last_warhead(objects[i].rust), what);
	}
}

void run_explosion(uint32_t coord, uint32_t strength, int warhead, int source_index)
{
	TechnoClass *source = 0;
	void *rust_source = 0;
	if (source_index >= 0) {
		source = (TechnoClass *)objects[source_index].cpp;
		rust_source = objects[source_index].rust;
	}
	Explosion_Damage(coord, strength, source, (WarheadType)warhead);
	cnc_combat_td_explosion_damage(coord, strength, rust_source, warhead);
}

void begin(const char *name)
{
	std::printf("==> %s\n", name);
	reset_pair();
}

} // namespace

int main(void)
{
	// --- Modify_Damage over every warhead/armor/distance -------------------
	{
		static int const distances[] = {0, 1, 15, 64, 383, 1024, 65535};
		begin("Modify_Damage over the shipped warhead table");
		for (int inert = 0; inert < 2; inert++) {
			Special.IsInert = inert;
			cnc_combat_td_set_inert(inert);
			for (int warhead = WARHEAD_NONE; warhead < WARHEAD_COUNT; warhead++) {
				for (int armor = 0; armor < ARMOR_COUNT; armor++) {
					for (unsigned d = 0; d < sizeof(distances) / sizeof(distances[0]); d++) {
						for (int damage = -5; damage <= 1000; damage += 251) {
							int cpp = Modify_Damage(damage, (WarheadType)warhead,
								(ArmorType)armor, distances[d]);
							int rust = cnc_combat_td_modify_damage(damage, warhead,
								armor, distances[d]);
							check_eq(cpp, rust, "Modify_Damage agrees");
						}
					}
				}
			}
		}
	}

	// The pinned values, checked from both sides.
	{
		begin("the shipped arithmetic");
		Special.IsInert = 0;
		cnc_combat_td_set_inert(0);
		check_eq(25, Modify_Damage(100, WARHEAD_HE, ARMOR_STEEL, 0), "HE steel fixed 25");
		check_eq(25, cnc_combat_td_modify_damage(100, WARHEAD_HE, ARMOR_STEEL, 0), "Rust 25");
		check_eq(88, Modify_Damage(100, WARHEAD_HE, ARMOR_NONE, 0), "HE none fixed 88");
		check_eq(88, cnc_combat_td_modify_damage(100, WARHEAD_HE, ARMOR_NONE, 0), "Rust 88");
		check_eq(12, Modify_Damage(100, WARHEAD_HE, ARMOR_STEEL, 64), "HE steel distance 12");
		check_eq(12, cnc_combat_td_modify_damage(100, WARHEAD_HE, ARMOR_STEEL, 64), "Rust 12");
		check_eq(50, Modify_Damage(100, WARHEAD_LASER, ARMOR_STEEL, 16), "LASER distance 50");
		check_eq(50, cnc_combat_td_modify_damage(100, WARHEAD_LASER, ARMOR_STEEL, 16), "Rust 50");
		check_eq(0, Modify_Damage(100, WARHEAD_SPORE, ARMOR_STEEL, 0), "SPORE rounds to 0");
		check_eq(0, cnc_combat_td_modify_damage(100, WARHEAD_SPORE, ARMOR_STEEL, 0), "Rust SPORE 0");
	}

	// --- a direct building hit at distance zero ---------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("a direct building hit at distance zero");
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("building");
		check_eq(1, objects[0].cpp->DamageCalls, "building took damage once");
		check_eq(100, objects[0].cpp->LastDamage, "building took the full strength");
		check_eq(0, objects[0].cpp->LastDistance, "building distance is zero");
	}

	// --- HE doubles against aircraft, other warheads do not ---------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("HE doubles against aircraft");
		add_pair(cell, RTTI_AIRCRAFT, coord, 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("aircraft HE");
		check_eq(200, objects[0].cpp->LastDamage, "aircraft HE damage doubles");
	}
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("LASER does not double against aircraft");
		add_pair(cell, RTTI_AIRCRAFT, coord, 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_LASER, -1);
		compare_world("aircraft LASER");
		check_eq(100, objects[0].cpp->LastDamage, "LASER aircraft damage is unchanged");
	}

	// --- down, limbo and far objects --------------------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("down, limbo and out-of-range objects are skipped");
		add_pair(cell, RTTI_BUILDING, coord, 0, 0, 1);
		add_pair(cell, RTTI_BUILDING, coord, 1, 1, 1);
		add_pair(cell, RTTI_BUILDING, xy_coord(20, 10), 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("skipped objects");
		check_eq(0, objects[0].cpp->DamageCalls, "not down");
		check_eq(0, objects[1].cpp->DamageCalls, "in limbo");
		check_eq(0, objects[2].cpp->DamageCalls, "outside the radius");
	}

	// --- the source is skipped --------------------------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("the source is never damaged");
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_HE, 0);
		compare_world("source");
		check_eq(0, objects[0].cpp->DamageCalls, "the source is skipped");
	}

	// --- an object reached through two cells ------------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("an overlapping object is damaged once");
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		add_pair(cell + 1, RTTI_BUILDING, xy_coord(11, 10), 1, 0, 1);
		objects[1].cpp->Next = objects[0].cpp;
		cnc_combat_td_object_set_next(objects[1].rust, objects[0].rust);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("overlap");
		check_eq(1, objects[0].cpp->DamageCalls, "no double jeopardy");
		check_eq(1, objects[1].cpp->DamageCalls, "the overlapping object is damaged once");
	}

	// --- the 32-object list cap -------------------------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("the damage list stops at thirty-two objects");
		for (int i = 0; i < 40; i++) {
			add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		}
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("list cap");
		int damaged = 0;
		for (int i = 0; i < object_count; i++) {
			damaged += objects[i].cpp->DamageCalls;
		}
		check_eq(32, damaged, "exactly thirty-two objects are damaged");
	}

	// --- tiberium reduction -----------------------------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("tiberium is reduced by strength / 10");
		configure_cell_pair(cell, 6, 5, LAND_TIBERIUM, HOUSE_NONE);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("tiberium low");
		check_eq(OVERLAY_NONE, (int)Map.Cells[cell].Overlay, "overlay cleared");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "data cleared");
		check_eq(1, Map.Cells[cell].RecalcCalls, "recalc once");
	}
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("tiberium above the requested levels keeps its overlay");
		configure_cell_pair(cell, 6, 25, LAND_TIBERIUM, HOUSE_NONE);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("tiberium high");
		check_eq(6, (int)Map.Cells[cell].Overlay, "overlay kept");
		check_eq(15, (int)Map.Cells[cell].OverlayData, "data reduced by ten");
		check_eq(0, Map.Cells[cell].RecalcCalls, "no recalc");
	}

	// --- walls -------------------------------------------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("HE destroys a wall and updates four neighbours");
		set_overlay_pair(OVERLAY_SANDBAG_WALL, 1, 0, 20, 1);
		configure_cell_pair(cell, OVERLAY_SANDBAG_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("wall destroy");
		check_eq(OVERLAY_NONE, (int)Map.Cells[cell].Overlay, "wall gone");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "wall data cleared");
		check_eq(1, Map.Cells[cell].RecalcCalls, "wall recalc");
		check_eq(1, Map.Cells[cell].RedrawCalls, "wall redraw");
		check_eq(1, Map.Cells[cell - 64].WallUpdates, "north wall update");
		check_eq(1, Map.Cells[cell - 1].WallUpdates, "west wall update");
		check_eq(1, Map.Cells[cell + 64].WallUpdates, "south wall update");
		check_eq(1, Map.Cells[cell + 1].WallUpdates, "east wall update");
	}
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("fire damages a wooden wall one stage");
		set_overlay_pair(OVERLAY_WOOD_WALL, 1, 1, 20, 4);
		configure_cell_pair(cell, OVERLAY_WOOD_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_FIRE, -1);
		compare_world("wooden wall fire");
		check_eq(OVERLAY_WOOD_WALL, (int)Map.Cells[cell].Overlay, "wood wall survives");
		check_eq(16, (int)Map.Cells[cell].OverlayData, "one damage stage");
	}
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("small arms leave a wooden wall alone");
		set_overlay_pair(OVERLAY_WOOD_WALL, 1, 1, 20, 4);
		configure_cell_pair(cell, OVERLAY_WOOD_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_SA, -1);
		compare_world("wooden wall SA");
		check_eq(OVERLAY_WOOD_WALL, (int)Map.Cells[cell].Overlay, "wood wall untouched");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "no stage");
	}
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("fire leaves a stone wall alone");
		set_overlay_pair(OVERLAY_SANDBAG_WALL, 1, 0, 20, 4);
		configure_cell_pair(cell, OVERLAY_SANDBAG_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_FIRE, -1);
		compare_world("stone wall fire");
		check_eq(OVERLAY_SANDBAG_WALL, (int)Map.Cells[cell].Overlay, "stone wall untouched");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "no stage");
	}

	// --- map edge wall updates --------------------------------------------
	{
		uint32_t coord = xy_coord(0, 0);
		int cell = (int)Coord_Cell(coord);
		begin("wall updates skip cells outside the map");
		set_overlay_pair(OVERLAY_SANDBAG_WALL, 1, 0, 20, 1);
		configure_cell_pair(cell, OVERLAY_SANDBAG_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("edge wall");
		check_eq(OVERLAY_NONE, (int)Map.Cells[0].Overlay, "edge wall gone");
		check_eq(1, Map.Cells[1].WallUpdates, "east neighbour only");
		check_eq(1, Map.Cells[64].WallUpdates, "south neighbour only");
	}

	// --- early returns -----------------------------------------------------
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("an out-of-range cell returns before any damage");
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		uint32_t invalid = xy_coord(0, 64);
		check_eq(4096, (int)Coord_Cell(invalid), "the first invalid cell");
		run_explosion(invalid, 100, WARHEAD_HE, -1);
		compare_world("out-of-range");
		check_eq(0, objects[0].cpp->DamageCalls, "no damage from an invalid cell");
	}
	{
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("inert, zero strength and WARHEAD_NONE return early");
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		Special.IsInert = 1;
		cnc_combat_td_set_inert(1);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("inert");
		Special.IsInert = 0;
		cnc_combat_td_set_inert(0);
		run_explosion(coord, 0, WARHEAD_HE, -1);
		compare_world("zero strength");
		run_explosion(coord, 100, WARHEAD_NONE, -1);
		compare_world("no warhead");
		check_eq(0, objects[0].cpp->DamageCalls, "all three returns skip damage");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
