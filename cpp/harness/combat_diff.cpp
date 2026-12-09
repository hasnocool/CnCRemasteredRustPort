// Differential harness for `REDALERT/COMBAT.CPP` (`Modify_Damage`,
// `Explosion_Damage`, `Combat_Anim`, `Wide_Area_Damage`).
//
// The C++ side is the shipped body over the de-virtualised closure in
// `cpp/extracted/combat/combatstub.h`; the Rust side is `rust/cnc_combat`.
// Both are driven with the same worlds and every observable is compared: the
// damage and animation return values, the map's template/overlay/tiberium
// state and its recorded call counts, each object's `IsToDamage` flag and
// `Take_Damage` arguments, the wall/zone/detach counters, the bridge-destroy
// calls and the smudge log.
//
// The warhead heap is the `WARHEAD.CPP` constructor state on both sides; the
// harness configures the rows. The overlay table is rules input.

#define private public
#include "combat.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_combat_reset(void);
int cnc_combat_modify_damage(int damage, int warhead, int armor, int distance);
void cnc_combat_explosion_damage(uint32_t coord, int strength, void *source, int warhead);
int cnc_combat_combat_anim(int damage, int warhead, int land);
void cnc_combat_wide_area_damage(uint32_t coord, int radius, int rawdamage, void *source, int warhead);
void cnc_combat_set_inert(int inert);
void cnc_combat_set_rule(int min_damage, int max_damage, int bridge_strength);
void cnc_combat_set_map_bounds(int x, int y, int width, int height);
void cnc_combat_set_warhead(int index, int spread_factor, int is_wall_destroyer,
                            int is_wood_destroyer, int is_tiberium_destroyer,
                            int explosion_set);
void cnc_combat_set_warhead_modifier(int index, int armor, uint32_t raw);
void cnc_combat_set_overlay_type(int overlay, int is_wall, int is_wooden,
                                 int is_tiberium, int is_crushable,
                                 int damage_points, int damage_levels);
void cnc_combat_configure_cell(int cell, int ttype, int overlay, int overlay_data,
                               int land, int owner);
int cnc_combat_cell_overlay(int cell);
int cnc_combat_cell_overlay_data(int cell);
int cnc_combat_cell_ttype(int cell);
int cnc_combat_cell_owner(int cell);
int cnc_combat_cell_recalc_calls(int cell);
int cnc_combat_cell_redraw_calls(int cell);
int cnc_combat_cell_wall_updates(int cell);
void *cnc_combat_add_object(int cell, int rtti, uint32_t center,
                            int is_down, int is_in_limbo, int is_active);
void cnc_combat_object_set_next(void *object, void *next);
int cnc_combat_object_is_to_damage(void *object);
int cnc_combat_object_damage_calls(void *object);
int cnc_combat_object_last_damage(void *object);
int cnc_combat_object_last_distance(void *object);
int cnc_combat_object_last_warhead(void *object);
int cnc_combat_detach_calls(void);
int cnc_combat_zone_resets(void);
int cnc_combat_bridge_destroys(void);
int cnc_combat_last_bridge_cell(void);
int cnc_combat_smudge_count(void);
int cnc_combat_smudge_type(int index);
uint32_t cnc_combat_smudge_coord(int index);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

struct PairObject {
	ObjectClass *cpp;
	void *rust;
};

PairObject objects[128];
int object_count = 0;
ObjectClass cpp_pool[128];

uint32_t xy_coord(int x, int y)
{
	return (uint32_t)(((uint32_t)(y & 0x7F) << 24) | ((uint32_t)(x & 0x7F) << 8));
}

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL %s (expected %d, got %d)\n", what, expected, actual);
		}
	}
}

void set_warhead_pair(int index, int spread, int wall, int wood, int tib,
                      int explosion, const unsigned mods[5])
{
	Warheads[index].SpreadFactor = spread;
	Warheads[index].IsWallDestroyer = wall != 0;
	Warheads[index].IsWoodDestroyer = wood != 0;
	Warheads[index].IsTiberiumDestroyer = tib != 0;
	Warheads[index].ExplosionSet = explosion;
	for (int armor = 0; armor < ARMOR_COUNT; armor++) {
		Warheads[index].Modifier[armor].Raw = mods[armor];
		cnc_combat_set_warhead_modifier(index, armor, mods[armor]);
	}
	cnc_combat_set_warhead(index, spread, wall, wood, tib, explosion);
}

void reset_pair(void)
{
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		Map.Cells[i] = CellClass();
	}
	for (int i = 0; i < OVERLAY_COUNT; i++) {
		OverlayTypes[i] = OverlayTypeClass();
	}
	for (int i = 0; i < WARHEAD_COUNT; i++) {
		Warheads[i].SpreadFactor = 1;
		Warheads[i].IsWallDestroyer = false;
		Warheads[i].IsWoodDestroyer = false;
		Warheads[i].IsTiberiumDestroyer = false;
		Warheads[i].ExplosionSet = 0;
		for (int armor = 0; armor < ARMOR_COUNT; armor++) {
			Warheads[i].Modifier[armor] = fixed(1);
		}
	}
	Rule.MinDamage = 1;
	Rule.MaxDamage = 1000;
	Rule.BridgeStrength = 1000;
	Special.IsInert = 0;
	Map.MapCellX = 0;
	Map.MapCellY = 0;
	Map.MapCellWidth = MAP_CELL_W;
	Map.MapCellHeight = MAP_CELL_H;
	CombatCount = CombatCounters();
	object_count = 0;
	for (int i = 0; i < 128; i++) {
		cpp_pool[i] = ObjectClass();
		objects[i].cpp = 0;
		objects[i].rust = 0;
	}
	cnc_combat_reset();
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
	objects[index].rust = cnc_combat_add_object(cell, rtti, center, is_down,
		is_in_limbo, is_active);
}

void set_next_pair(int index, int next_index)
{
	objects[index].cpp->Next = objects[next_index].cpp;
	cnc_combat_object_set_next(objects[index].rust, objects[next_index].rust);
}

void set_overlay_pair(int type, int wall, int wooden, int tib, int crushable,
                      int points, int levels)
{
	OverlayTypes[type].IsWall = wall ? 1u : 0u;
	OverlayTypes[type].IsWooden = wooden ? 1u : 0u;
	OverlayTypes[type].IsTiberium = tib ? 1u : 0u;
	OverlayTypes[type].IsCrushable = crushable ? 1u : 0u;
	OverlayTypes[type].DamagePoints = points;
	OverlayTypes[type].DamageLevels = levels;
	cnc_combat_set_overlay_type(type, wall, wooden, tib, crushable, points, levels);
}

void configure_cell_pair(int cell, int ttype, int overlay, int data, int land, int owner)
{
	Map.Cells[cell].TType = (TemplateType)ttype;
	Map.Cells[cell].Overlay = (OverlayType)overlay;
	Map.Cells[cell].OverlayData = (unsigned char)data;
	Map.Cells[cell].Land = (LandType)land;
	Map.Cells[cell].Owner = (HousesType)owner;
	cnc_combat_configure_cell(cell, ttype, overlay, data, land, owner);
}

void set_bounds_pair(int x, int y, int width, int height)
{
	Map.MapCellX = x;
	Map.MapCellY = y;
	Map.MapCellWidth = width;
	Map.MapCellHeight = height;
	cnc_combat_set_map_bounds(x, y, width, height);
}

void compare_world(const char *label)
{
	char what[256];
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		std::snprintf(what, sizeof(what), "%s: cell %d ttype", label, i);
		check_eq((int)Map.Cells[i].TType, cnc_combat_cell_ttype(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d overlay", label, i);
		check_eq((int)Map.Cells[i].Overlay, cnc_combat_cell_overlay(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d overlay data", label, i);
		check_eq((int)Map.Cells[i].OverlayData, cnc_combat_cell_overlay_data(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d owner", label, i);
		check_eq((int)Map.Cells[i].Owner, cnc_combat_cell_owner(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d recalc", label, i);
		check_eq(Map.Cells[i].RecalcCalls, cnc_combat_cell_recalc_calls(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d redraw", label, i);
		check_eq(Map.Cells[i].RedrawCalls, cnc_combat_cell_redraw_calls(i), what);
		std::snprintf(what, sizeof(what), "%s: cell %d wall updates", label, i);
		check_eq(Map.Cells[i].WallUpdates, cnc_combat_cell_wall_updates(i), what);
	}
	for (int i = 0; i < object_count; i++) {
		std::snprintf(what, sizeof(what), "%s: object %d damaged", label, i);
		check_eq((int)objects[i].cpp->IsToDamage,
			cnc_combat_object_is_to_damage(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d damage calls", label, i);
		check_eq(objects[i].cpp->DamageCalls,
			cnc_combat_object_damage_calls(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d last damage", label, i);
		check_eq(objects[i].cpp->LastDamage,
			cnc_combat_object_last_damage(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d last distance", label, i);
		check_eq(objects[i].cpp->LastDistance,
			cnc_combat_object_last_distance(objects[i].rust), what);
		std::snprintf(what, sizeof(what), "%s: object %d last warhead", label, i);
		check_eq((int)objects[i].cpp->LastWarhead,
			cnc_combat_object_last_warhead(objects[i].rust), what);
	}

	std::snprintf(what, sizeof(what), "%s: detach calls", label);
	check_eq(CombatCount.DetachCalls, cnc_combat_detach_calls(), what);
	std::snprintf(what, sizeof(what), "%s: zone resets", label);
	check_eq(CombatCount.ZoneResets, cnc_combat_zone_resets(), what);
	std::snprintf(what, sizeof(what), "%s: bridge destroys", label);
	check_eq(CombatCount.BridgeDestroys, cnc_combat_bridge_destroys(), what);
	std::snprintf(what, sizeof(what), "%s: last bridge cell", label);
	check_eq(CombatCount.LastBridgeCell, cnc_combat_last_bridge_cell(), what);
	std::snprintf(what, sizeof(what), "%s: smudge count", label);
	check_eq(CombatCount.SmudgeCount, cnc_combat_smudge_count(), what);
	for (int i = 0; i < CombatCount.SmudgeCount && i < 64; i++) {
		std::snprintf(what, sizeof(what), "%s: smudge %d type", label, i);
		check_eq((int)CombatCount.SmudgeTypeLog[i], cnc_combat_smudge_type(i), what);
		std::snprintf(what, sizeof(what), "%s: smudge %d coord", label, i);
		check_eq((int)CombatCount.SmudgeCoordLog[i], (int)cnc_combat_smudge_coord(i), what);
	}
}

void run_explosion(uint32_t coord, int strength, int warhead, int source_index)
{
	TechnoClass *source = 0;
	void *rust_source = 0;
	if (source_index >= 0) {
		source = (TechnoClass *)objects[source_index].cpp;
		rust_source = objects[source_index].rust;
	}
	Explosion_Damage(coord, strength, source, (WarheadType)warhead);
	cnc_combat_explosion_damage(coord, strength, rust_source, warhead);
}

void run_wide(uint32_t coord, int radius, int rawdamage, int warhead, int source_index)
{
	TechnoClass *source = 0;
	void *rust_source = 0;
	if (source_index >= 0) {
		source = (TechnoClass *)objects[source_index].cpp;
		rust_source = objects[source_index].rust;
	}
	Wide_Area_Damage(coord, (LEPTON)radius, rawdamage, source, (WarheadType)warhead);
	cnc_combat_wide_area_damage(coord, radius, rawdamage, rust_source, warhead);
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
		static int const distances[] = {0, 1, 7, 8, 15, 16, 64, 383, 1024, 65535};
		begin("Modify_Damage over the configured warhead heap");
		for (int i = 0; i < WARHEAD_COUNT; i++) {
			unsigned mods[5] = {
				(unsigned)(0x10000 >> (i % 4)),
				(unsigned)(0x8000 >> (i % 3)),
				(unsigned)(0x4000 >> (i % 3)),
				(unsigned)(0x2000 >> (i % 3)),
				(unsigned)(0x1000 >> (i % 3)),
			};
			set_warhead_pair(i, i % 3, i & 1, (i >> 1) & 1, (i >> 2) & 1, i, mods);
		}
		for (int inert = 0; inert < 2; inert++) {
			Special.IsInert = inert;
			cnc_combat_set_inert(inert);
			for (int warhead = WARHEAD_NONE; warhead < WARHEAD_COUNT; warhead++) {
				for (int armor = 0; armor < ARMOR_COUNT; armor++) {
					for (unsigned d = 0; d < sizeof(distances) / sizeof(distances[0]); d++) {
						for (int damage = -5; damage <= 1000; damage += 251) {
							int cpp = Modify_Damage(damage, (WarheadType)warhead,
								(ArmorType)armor, distances[d]);
							int rust = cnc_combat_modify_damage(damage, warhead,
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
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		begin("the shipped arithmetic");
		set_warhead_pair(WARHEAD_HE, 2, 1, 1, 1, 6, mods);
		check_eq(100, Modify_Damage(100, WARHEAD_HE, ARMOR_NONE, 0), "HE none full");
		check_eq(100, cnc_combat_modify_damage(100, WARHEAD_HE, ARMOR_NONE, 0), "Rust 100");
		check_eq(25, Modify_Damage(100, WARHEAD_HE, ARMOR_STEEL, 0), "HE steel quarter");
		check_eq(25, cnc_combat_modify_damage(100, WARHEAD_HE, ARMOR_STEEL, 0), "Rust 25");
		check_eq(4, Modify_Damage(100, WARHEAD_HE, ARMOR_STEEL, 64), "HE steel distance 6");
		check_eq(4, cnc_combat_modify_damage(100, WARHEAD_HE, ARMOR_STEEL, 64), "Rust 4");
		check_eq(25, Modify_Damage(100, WARHEAD_HE, ARMOR_STEEL, 16), "HE steel distance 1");
		check_eq(-100, Modify_Damage(-100, WARHEAD_SA, ARMOR_NONE, 3), "SA heals none");
		check_eq(-100, cnc_combat_modify_damage(-100, WARHEAD_SA, ARMOR_NONE, 3), "Rust heal");
		check_eq(-100, Modify_Damage(-100, WARHEAD_MECHANICAL, ARMOR_STEEL, 3), "mech heals armor");
		check_eq(0, Modify_Damage(-100, WARHEAD_MECHANICAL, ARMOR_NONE, 3), "mech cannot heal none");
		check_eq(0, Modify_Damage(-100, WARHEAD_SA, ARMOR_STEEL, 3), "SA cannot heal armor");
		check_eq(0, Modify_Damage(-100, WARHEAD_SA, ARMOR_NONE, 8), "heal out of reach");
		check_eq(0, Modify_Damage(0, WARHEAD_HE, ARMOR_NONE, 0), "zero damage");
		check_eq(0, Modify_Damage(100, WARHEAD_NONE, ARMOR_NONE, 0), "no warhead");
	}

	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		begin("the Rule caps");
		set_warhead_pair(WARHEAD_HE, 1, 0, 0, 0, 0, mods);
		Rule.MinDamage = 7;
		Rule.MaxDamage = 5;
		cnc_combat_set_rule(7, 5, 1000);
		check_eq(5, Modify_Damage(100, WARHEAD_HE, ARMOR_NONE, 0), "MaxDamage caps");
		check_eq(5, cnc_combat_modify_damage(100, WARHEAD_HE, ARMOR_NONE, 0), "Rust caps");
		Rule.MaxDamage = 1000;
		Rule.MinDamage = 7;
		cnc_combat_set_rule(7, 1000, 1000);
		check_eq(7, Modify_Damage(10, WARHEAD_HE, ARMOR_STEEL, 15), "MinDamage lifts");
		check_eq(7, cnc_combat_modify_damage(10, WARHEAD_HE, ARMOR_STEEL, 15), "Rust lifts");
	}

	// --- Combat_Anim over every explosion set ------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		static LandType const lands[] = {LAND_NONE, LAND_WATER, LAND_CLEAR, LAND_ROAD};
		begin("Combat_Anim over the explosion sets");
		for (int set = 0; set < 8; set++) {
			set_warhead_pair(WARHEAD_HE, 1, 0, 0, 0, set, mods);
			for (int damage = 0; damage <= 200; damage += 7) {
				for (unsigned l = 0; l < sizeof(lands) / sizeof(lands[0]); l++) {
					int cpp = Combat_Anim(damage, WARHEAD_HE, lands[l]);
					int rust = cnc_combat_combat_anim(damage, WARHEAD_HE, lands[l]);
					check_eq(cpp, rust, "Combat_Anim agrees");
				}
			}
		}
		for (int damage = 0; damage <= 200; damage += 41) {
			check_eq(Combat_Anim(damage, WARHEAD_NONE, LAND_CLEAR),
				cnc_combat_combat_anim(damage, WARHEAD_NONE, LAND_CLEAR),
				"Combat_Anim agrees for WARHEAD_NONE");
		}
	}

	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		begin("the pinned animation spellings");
		set_warhead_pair(WARHEAD_HE, 1, 0, 0, 0, 6, mods);
		check_eq(ANIM_ATOM_BLAST, Combat_Anim(1, WARHEAD_HE, LAND_CLEAR), "set 6 atom blast");
		set_warhead_pair(WARHEAD_HE, 1, 0, 0, 0, 2, mods);
		check_eq(ANIM_PIFFPIFF, Combat_Anim(16, WARHEAD_HE, LAND_CLEAR), "set 2 piffpiff");
		check_eq(ANIM_PIFF, Combat_Anim(15, WARHEAD_HE, LAND_CLEAR), "set 2 piff");
		set_warhead_pair(WARHEAD_HE, 1, 0, 0, 0, 4, mods);
		check_eq(ANIM_FLAK, Combat_Anim(90, WARHEAD_HE, LAND_NONE), "set 4 flak");
		check_eq(ANIM_WATER_EXP1, Combat_Anim(90, WARHEAD_HE, LAND_WATER), "set 4 water last");
		check_eq(ANIM_FBALL1, Combat_Anim(90, WARHEAD_HE, LAND_CLEAR), "set 4 ground last");
		set_warhead_pair(WARHEAD_HE, 1, 0, 0, 0, 3, mods);
		check_eq(ANIM_NAPALM3, Combat_Anim(150, WARHEAD_HE, LAND_CLEAR), "set 3 fire last");
		set_warhead_pair(WARHEAD_HE, 1, 0, 0, 0, 1, mods);
		check_eq(ANIM_PIFF, Combat_Anim(1, WARHEAD_HE, LAND_CLEAR), "set 1 piff");
		check_eq(ANIM_NONE, Combat_Anim(0, WARHEAD_HE, LAND_CLEAR), "zero damage no anim");
		check_eq(ANIM_NONE, Combat_Anim(1, WARHEAD_NONE, LAND_CLEAR), "no warhead no anim");
	}

	// --- a direct building hit at distance zero ---------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("a direct building hit at distance zero");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("building");
		check_eq(1, objects[0].cpp->DamageCalls, "building took damage once");
		check_eq(100, objects[0].cpp->LastDamage, "building took the full strength");
		check_eq(0, objects[0].cpp->LastDistance, "building distance is zero");
	}

	// --- high explosive does not double against aircraft -------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("high explosive does not double against aircraft");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_AIRCRAFT, coord, 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("aircraft HE");
		check_eq(100, objects[0].cpp->LastDamage, "aircraft damage is unchanged");
	}

	// --- down, limbo and far objects --------------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("down, limbo and out-of-range objects are skipped");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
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
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("the source is never damaged");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		run_explosion(coord, 100, WARHEAD_HE, 0);
		compare_world("source");
		check_eq(0, objects[0].cpp->DamageCalls, "the source is skipped");
	}

	// --- an object reached through two cells ------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("an overlapping object is damaged once");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		add_pair(cell + 1, RTTI_BUILDING, xy_coord(11, 10), 1, 0, 1);
		set_next_pair(1, 0);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("overlap");
		check_eq(1, objects[0].cpp->DamageCalls, "no double jeopardy");
		check_eq(1, objects[1].cpp->DamageCalls, "the overlapping object is damaged once");
	}

	// --- the 32-object list cap -------------------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("the damage list stops at thirty-two objects");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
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

	// --- tiberium ----------------------------------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("tiberium is reduced by strength / 10");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 1, 0, mods);
		set_overlay_pair(OVERLAY_GOLD1, 0, 0, 1, 0, 0, 0);
		configure_cell_pair(cell, 0, OVERLAY_GOLD1, 5, LAND_TIBERIUM, HOUSE_NONE);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("tiberium low");
		check_eq(OVERLAY_NONE, (int)Map.Cells[cell].Overlay, "overlay cleared");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "data cleared");
		check_eq(1, Map.Cells[cell].RecalcCalls, "recalc once");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("tiberium above the requested levels keeps its overlay");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 1, 0, mods);
		set_overlay_pair(OVERLAY_GOLD1, 0, 0, 1, 0, 0, 0);
		configure_cell_pair(cell, 0, OVERLAY_GOLD1, 25, LAND_TIBERIUM, HOUSE_NONE);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("tiberium high");
		check_eq(OVERLAY_GOLD1, (int)Map.Cells[cell].Overlay, "overlay kept");
		check_eq(15, (int)Map.Cells[cell].OverlayData, "data reduced by ten");
		check_eq(0, Map.Cells[cell].RecalcCalls, "no recalc");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("a non-tiberium warhead leaves tiberium alone");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		set_overlay_pair(OVERLAY_GOLD1, 0, 0, 1, 0, 0, 0);
		configure_cell_pair(cell, 0, OVERLAY_GOLD1, 25, LAND_TIBERIUM, HOUSE_NONE);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("tiberium immune");
		check_eq(25, (int)Map.Cells[cell].OverlayData, "data untouched");
	}

	// --- walls -------------------------------------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("HE destroys a wall and updates four neighbours");
		set_warhead_pair(WARHEAD_HE, 2, 1, 1, 0, 0, mods);
		set_overlay_pair(OVERLAY_SANDBAG_WALL, 1, 0, 0, 0, 20, 1);
		configure_cell_pair(cell, 0, OVERLAY_SANDBAG_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("wall destroy");
		check_eq(OVERLAY_NONE, (int)Map.Cells[cell].Overlay, "wall gone");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "wall data cleared");
		check_eq(HOUSE_NONE, (int)Map.Cells[cell].Owner, "owner cleared");
		check_eq(1, Map.Cells[cell].RecalcCalls, "wall recalc");
		check_eq(1, Map.Cells[cell].RedrawCalls, "wall redraw");
		check_eq(1, Map.Cells[cell - MAP_CELL_W].WallUpdates, "north wall update");
		check_eq(1, Map.Cells[cell - 1].WallUpdates, "west wall update");
		check_eq(1, Map.Cells[cell + MAP_CELL_W].WallUpdates, "south wall update");
		check_eq(1, Map.Cells[cell + 1].WallUpdates, "east wall update");
		check_eq(1, CombatCount.DetachCalls, "detach recorded");
		check_eq(1, CombatCount.ZoneResets, "zone reset recorded");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("fire damages a wooden wall");
		set_warhead_pair(WARHEAD_FIRE, 2, 0, 1, 0, 0, mods);
		set_overlay_pair(OVERLAY_WOOD_WALL, 1, 1, 0, 0, 20, 4);
		configure_cell_pair(cell, 0, OVERLAY_WOOD_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_FIRE, -1);
		compare_world("wooden wall fire");
		check_eq(OVERLAY_WOOD_WALL, (int)Map.Cells[cell].Overlay, "wood wall survives");
		check_eq(16, (int)Map.Cells[cell].OverlayData, "one damage stage");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("small arms leave a wooden wall alone");
		set_warhead_pair(WARHEAD_SA, 2, 0, 0, 0, 0, mods);
		set_overlay_pair(OVERLAY_WOOD_WALL, 1, 1, 0, 0, 20, 4);
		configure_cell_pair(cell, 0, OVERLAY_WOOD_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_SA, -1);
		compare_world("wooden wall SA");
		check_eq(OVERLAY_WOOD_WALL, (int)Map.Cells[cell].Overlay, "wood wall untouched");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "no stage");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("fire leaves a stone wall alone");
		set_warhead_pair(WARHEAD_FIRE, 2, 0, 1, 0, 0, mods);
		set_overlay_pair(OVERLAY_SANDBAG_WALL, 1, 0, 0, 0, 20, 4);
		configure_cell_pair(cell, 0, OVERLAY_SANDBAG_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_FIRE, -1);
		compare_world("stone wall fire");
		check_eq(OVERLAY_SANDBAG_WALL, (int)Map.Cells[cell].Overlay, "stone wall untouched");
		check_eq(0, (int)Map.Cells[cell].OverlayData, "no stage");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(0, 0);
		int cell = (int)Coord_Cell(coord);
		begin("wall updates skip cells outside the map");
		set_warhead_pair(WARHEAD_HE, 2, 1, 1, 0, 0, mods);
		set_overlay_pair(OVERLAY_SANDBAG_WALL, 1, 0, 0, 0, 20, 1);
		configure_cell_pair(cell, 0, OVERLAY_SANDBAG_WALL, 0, LAND_CLEAR, HOUSE_GOOD);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("edge wall");
		check_eq(OVERLAY_NONE, (int)Map.Cells[0].Overlay, "edge wall gone");
		check_eq(1, Map.Cells[1].WallUpdates, "east neighbour only");
		check_eq(1, Map.Cells[MAP_CELL_W].WallUpdates, "south neighbour only");
	}

	// --- bridges -----------------------------------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("high explosive can destroy a bridge");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		configure_cell_pair(cell, TEMPLATE_BRIDGE1, OVERLAY_NONE, 0, LAND_WATER, HOUSE_NONE);
		run_explosion(coord, 1000, WARHEAD_HE, -1);
		compare_world("bridge he");
		check_eq(1, CombatCount.BridgeDestroys, "bridge destroyed");
		check_eq(cell, CombatCount.LastBridgeCell, "bridge cell recorded");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("small arms leave a bridge alone");
		set_warhead_pair(WARHEAD_SA, 2, 0, 0, 0, 0, mods);
		configure_cell_pair(cell, TEMPLATE_BRIDGE1, OVERLAY_NONE, 0, LAND_WATER, HOUSE_NONE);
		run_explosion(coord, 1000, WARHEAD_SA, -1);
		compare_world("bridge sa");
		check_eq(0, CombatCount.BridgeDestroys, "bridge untouched");
	}

	// --- early returns -----------------------------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t far = xy_coord(0, 64);
		int cell = (int)Coord_Cell(far);
		begin("the far map corner is a valid cell");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, Cell_Coord((CELL)cell), 1, 0, 1);
		check_eq(8192, cell, "the far corner's cell number");
		run_explosion(far, 100, WARHEAD_HE, -1);
		compare_world("far corner");
		check_eq(1, objects[0].cpp->DamageCalls, "the far corner's building is hit");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("inert, zero strength and WARHEAD_NONE return early");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, coord, 1, 0, 1);
		Special.IsInert = 1;
		cnc_combat_set_inert(1);
		run_explosion(coord, 100, WARHEAD_HE, -1);
		compare_world("inert");
		Special.IsInert = 0;
		cnc_combat_set_inert(0);
		run_explosion(coord, 0, WARHEAD_HE, -1);
		compare_world("zero strength");
		run_explosion(coord, 100, WARHEAD_NONE, -1);
		compare_world("no warhead");
		check_eq(0, objects[0].cpp->DamageCalls, "all three returns skip damage");
	}

	// --- Wide_Area_Damage --------------------------------------------------
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("wide area at radius zero damages one cell");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, Cell_Coord((CELL)cell), 1, 0, 1);
		run_wide(coord, 0, 100, WARHEAD_HE, -1);
		compare_world("wide zero");
		check_eq(1, objects[0].cpp->DamageCalls, "one explosion");
		check_eq(100, objects[0].cpp->LastDamage, "full raw damage at the centre");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("wide area at radius 128 sweeps the nine-cell square");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		for (int y = -1; y <= 1; y++) {
			for (int x = -1; x <= 1; x++) {
				int tcell = XY_Cell(Cell_X((CELL)cell) + x, Cell_Y((CELL)cell) + y);
				add_pair(tcell, RTTI_BUILDING, Cell_Coord((CELL)tcell), 1, 0, 1);
			}
		}
		run_wide(coord, 128, 100, WARHEAD_HE, -1);
		compare_world("wide one");
		int damaged = 0;
		for (int i = 0; i < object_count; i++) {
			damaged += objects[i].cpp->DamageCalls;
		}
		check_eq(33, damaged, "every cell is hit, with the overlap counted");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("wide area skips cells outside the radar bounds");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		set_bounds_pair(11, 10, 1, 1);
		add_pair(cell, RTTI_BUILDING, Cell_Coord((CELL)cell), 1, 0, 1);
		add_pair(XY_Cell(11, 10), RTTI_BUILDING, Cell_Coord(XY_Cell(11, 10)), 1, 0, 1);
		run_wide(coord, 128, 100, WARHEAD_HE, -1);
		compare_world("wide radar");
		check_eq(1, objects[0].cpp->DamageCalls, "the centre is reached by its neighbour");
		check_eq(1, objects[1].cpp->DamageCalls, "the one radar cell is hit");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(10, 10);
		int cell = (int)Coord_Cell(coord);
		begin("wide fire above 100 leaves a scorch smudge");
		set_warhead_pair(WARHEAD_FIRE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, Cell_Coord((CELL)cell), 1, 0, 1);
		run_wide(coord, 0, 200, WARHEAD_FIRE, -1);
		compare_world("wide smudge");
		check_eq(1, CombatCount.SmudgeCount, "one smudge");
		check_eq(SMUDGE_SCORCH1, (int)CombatCount.SmudgeTypeLog[0], "low scorch");
	}
	{
		static const unsigned mods[5] = {0x10000, 0x8000, 0x9000, 0x4000, 0x4000};
		uint32_t coord = xy_coord(0, 5);
		int cell = (int)Coord_Cell(coord);
		begin("wide area clips negative cells at the map edge");
		set_warhead_pair(WARHEAD_HE, 2, 0, 0, 0, 0, mods);
		add_pair(cell, RTTI_BUILDING, Cell_Coord((CELL)cell), 1, 0, 1);
		run_wide(coord, 128, 100, WARHEAD_HE, -1);
		compare_world("wide edge");
		check_eq(4, objects[0].cpp->DamageCalls, "the centre is hit by the in-map ring");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
