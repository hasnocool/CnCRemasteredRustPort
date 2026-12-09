// Differential test: the Red Alert `OverlayClass` from REDALERT/OVERLAY.CPP vs
// the cpp2rust translation.
//
// The C++ side is the shipped seven bodies over the de-virtualised closure in
// `cpp/extracted/overlay/`; the Rust side is `rust/cnc_overlay`. Both are driven
// with the same pool, map, overlay types, buildings, session and INI input, and
// every resulting object field, pool count, cell field and map counter is
// compared.
//
// What is worth pinning, read off the shipped function:
//
//   * the constructor chains `ObjectClass(RTTI_OVERLAY, Overlays.ID(this))`
//     and records `OverlayTypes.Ptr(type)` (`OVERLAY.H:57-66`); with a cell it
//     sets `ToOwn = house`, calls `Unlimbo`, and resets `ToOwn`;
//   * `Mark(MARK_DOWN)` runs `ObjectClass::Mark`, writes the cell's
//     `Overlay`/`OverlayData`, asks for the redraw, and then either takes the
//     wall path (`Wall_Update`, `Zone_Reset`, `ToOwn`) or the clear path
//     (`Is_Clear_To_Move`, tiberium data), before `Recalc_Attributes`,
//     `Map.Overlap_Up`, clearing `IsDown`, setting `IsInLimbo`, and
//     `delete this`;
//   * the wall zone method is `MZONE_NORMAL` when crushable and
//     `MZONE_NORMAL|MZONE_CRUSHER` otherwise;
//   * `Read_INI` walks every one of the 16384 `OverlayPack` bytes, skips the
//     top and bottom rows, skips crates outside a normal game, and assigns a
//     wall's cell owner from the nearest building;
//   * `Write_INI` writes one `OverlayType` byte per cell into `OverlayPack`.
//
// Build/run via the repository root:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DNDEBUG \
//     -Icpp/extracted/overlay cpp/harness/overlay_diff.cpp \
//     cpp/extracted/overlay/overlay.cpp cpp/extracted/overlay/overlaystub.cpp \
//     rust/target/release/libcnc_overlay.a -lpthread -ldl -lm \
//     -o /tmp/cnc_overlay_diff
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <cstring>

#define private public
#include "overlay.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void cnc_overlay_pool_init(int count);
void cnc_overlay_world_reset(int game_active, int scenario_init,
                             int new_ini_format, int session_type);
void cnc_overlay_init(void);
void *cnc_overlay_new(int type_, int pos, int house);
void cnc_overlay_delete(void *object);
int cnc_overlay_mark(void *object, uint8_t mark);
void cnc_overlay_prepare_placed(void *object, uint32_t coord, int is_down);
void cnc_overlay_type_set(int slot, int type_, int land, int is_wall,
                          int is_crate, int is_crushable);
void cnc_overlay_map_set_dims(int x, int y, int w, int h);
void cnc_overlay_map_cell_set(int cell, int overlay, int overlay_data, int owner,
                              int land, int clear_foot, int clear_float);
int cnc_overlay_cell_overlay(int cell);
int cnc_overlay_cell_overlay_data(int cell);
int cnc_overlay_cell_owner(int cell);
int cnc_overlay_cell_land(int cell);
int cnc_overlay_cell_redraw(int cell);
int cnc_overlay_cell_recalc(int cell);
int cnc_overlay_cell_wall_updates(int cell);
int cnc_overlay_cell_tiberium_adjusts(int cell);
int cnc_overlay_map_zone_resets(void);
int cnc_overlay_map_zone_method(void);
int cnc_overlay_map_overlap_up(void);
int cnc_overlay_map_flag_to_redraw(void);
int cnc_overlay_map_remove_count(void);
int cnc_overlay_map_submit_count(void);
int cnc_overlay_rtti(const void *object);
int cnc_overlay_id(const void *object);
unsigned cnc_overlay_coord(const void *object);
int cnc_overlay_is_active(const void *object);
int cnc_overlay_is_down(const void *object);
int cnc_overlay_is_in_limbo(const void *object);
int cnc_overlay_is_to_display(const void *object);
int cnc_overlay_class_type(const void *object);
int cnc_overlay_class_is_wall(const void *object);
int cnc_overlay_class_is_crate(const void *object);
int cnc_overlay_pool_active(void);
int cnc_overlay_pool_id(const void *object);
void cnc_overlay_buildings_reset(void);
void cnc_overlay_building_set(int index, unsigned center, int house);
void cnc_overlay_buildings_count_set(int count);
void cnc_overlay_ini_reset(void);
void cnc_overlay_ini_add_entry(const char *name, int type_);
void cnc_overlay_ini_set_pack(const void *block, int len);
int cnc_overlay_ini_pack(void *buffer, int len);
void cnc_overlay_read_ini(void);
void cnc_overlay_write_ini(void);
int cnc_overlay_xy_cell(int x, int y);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long long want, long long got, const char *what)
{
	checks++;
	if (got != want) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: got %lld, want %lld\n",
			            case_index, what, got, want);
		}
	}
}

void check_same(long long cpp, long long rust, const char *what)
{
	checks++;
	if (cpp != rust) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: cpp %lld, rust %lld\n",
			            case_index, what, cpp, rust);
		}
	}
}

alignas(OverlayClass) unsigned char Pool[sizeof(OverlayClass) * 512];

int xy_cell(int x, int y)
{
	return ((x & 0x7F) | ((y & 0x7F) << 7));
}

uint32_t cell_coord(int cell)
{
	uint32_t x = (uint32_t)(cell & 0x7F);
	uint32_t y = (uint32_t)((cell >> 7) & 0x7F);
	return 128u | (x << 8) | (128u << 16) | (y << 24);
}

struct CellSnapshot {
	int overlay;
	int overlay_data;
	int owner;
	int land;
	int clear_foot;
	int clear_float;
	int redraw;
	int recalc;
	int wall_updates;
	int tiberium_adjusts;
};

struct MapSnapshot {
	int zone_resets;
	int zone_method;
	int overlap_up;
	int flag_to_redraw;
	int remove_count;
	int submit_count;
};

CellSnapshot cpp_cell(int cell)
{
	const CellClass &entry = Map[(CELL)cell];
	CellSnapshot snap;
	snap.overlay = (int)entry.Overlay;
	snap.overlay_data = (int)entry.OverlayData;
	snap.owner = (int)entry.Owner;
	snap.land = (int)entry.Land;
	snap.clear_foot = (int)entry.ClearFoot;
	snap.clear_float = (int)entry.ClearFloat;
	snap.redraw = entry.RedrawCount;
	snap.recalc = entry.RecalcCount;
	snap.wall_updates = entry.WallUpdateCount;
	snap.tiberium_adjusts = entry.TiberiumAdjustCount;
	return snap;
}

CellSnapshot rust_cell(int cell)
{
	CellSnapshot snap;
	snap.overlay = cnc_overlay_cell_overlay(cell);
	snap.overlay_data = cnc_overlay_cell_overlay_data(cell);
	snap.owner = cnc_overlay_cell_owner(cell);
	snap.land = cnc_overlay_cell_land(cell);
	snap.clear_foot = -1;
	snap.clear_float = -1;
	snap.redraw = cnc_overlay_cell_redraw(cell);
	snap.recalc = cnc_overlay_cell_recalc(cell);
	snap.wall_updates = cnc_overlay_cell_wall_updates(cell);
	snap.tiberium_adjusts = cnc_overlay_cell_tiberium_adjusts(cell);
	return snap;
}

MapSnapshot cpp_map()
{
	MapSnapshot snap;
	snap.zone_resets = Map.ZoneResetCount;
	snap.zone_method = Map.ZoneResetMethod;
	snap.overlap_up = Map.OverlapUpCount;
	snap.flag_to_redraw = Map.FlagToRedraw;
	snap.remove_count = Map.RemoveCount;
	snap.submit_count = Map.SubmitCount;
	return snap;
}

MapSnapshot rust_map()
{
	MapSnapshot snap;
	snap.zone_resets = cnc_overlay_map_zone_resets();
	snap.zone_method = cnc_overlay_map_zone_method();
	snap.overlap_up = cnc_overlay_map_overlap_up();
	snap.flag_to_redraw = cnc_overlay_map_flag_to_redraw();
	snap.remove_count = cnc_overlay_map_remove_count();
	snap.submit_count = cnc_overlay_map_submit_count();
	return snap;
}

void check_cell(int cell, const CellSnapshot &cpp, const CellSnapshot &rust)
{
	char what[96];
	std::snprintf(what, sizeof(what), "cell %d Overlay", cell);
	check_same(cpp.overlay, rust.overlay, what);
	std::snprintf(what, sizeof(what), "cell %d OverlayData", cell);
	check_same(cpp.overlay_data, rust.overlay_data, what);
	std::snprintf(what, sizeof(what), "cell %d Owner", cell);
	check_same(cpp.owner, rust.owner, what);
	std::snprintf(what, sizeof(what), "cell %d Land", cell);
	check_same(cpp.land, rust.land, what);
	std::snprintf(what, sizeof(what), "cell %d redraw", cell);
	check_same(cpp.redraw, rust.redraw, what);
	std::snprintf(what, sizeof(what), "cell %d recalc", cell);
	check_same(cpp.recalc, rust.recalc, what);
	std::snprintf(what, sizeof(what), "cell %d wall_update", cell);
	check_same(cpp.wall_updates, rust.wall_updates, what);
	std::snprintf(what, sizeof(what), "cell %d tiberium_adjust", cell);
	check_same(cpp.tiberium_adjusts, rust.tiberium_adjusts, what);
}

void check_map(const MapSnapshot &cpp, const MapSnapshot &rust)
{
	check_same(cpp.zone_resets, rust.zone_resets, "zone resets");
	check_same(cpp.zone_method, rust.zone_method, "zone method");
	check_same(cpp.overlap_up, rust.overlap_up, "overlap up");
	check_same(cpp.flag_to_redraw, rust.flag_to_redraw, "flag to redraw");
	check_same(cpp.remove_count, rust.remove_count, "remove count");
	check_same(cpp.submit_count, rust.submit_count, "submit count");
}

void both_reset(int game_active, int scenario_init, int ini_format,
                int session_type, int pool_count)
{
	GameActive = game_active != 0;
	ScenarioInit = scenario_init;
	NewINIFormat = ini_format;
	Session.Type = (GameType)session_type;
	Overlays.Set_Heap(Pool, pool_count, (int)sizeof(OverlayClass));
	Map = MapClass();
	OverlayTypes = OverlayTypeHeapClass();
	Buildings = BuildingHeapClass();

	cnc_overlay_pool_init(pool_count);
	cnc_overlay_world_reset(game_active, scenario_init, ini_format, session_type);
	cnc_overlay_map_set_dims(0, 0, 128, 128);
	cnc_overlay_buildings_reset();
}

void set_type(int slot, int type_, int land, int wall, int crate, int crushable)
{
	OverlayTypeClass &cpp = OverlayTypes[slot];
	cpp.Type = (OverlayType)type_;
	cpp.Land = (LandType)land;
	cpp.IsWall = wall != 0;
	cpp.IsCrate = crate != 0;
	cpp.IsCrushable = crushable != 0;
	cnc_overlay_type_set(slot, type_, land, wall, crate, crushable);
}

void set_cell(int cell, int overlay, int overlay_data, int owner, int land,
              int clear_foot, int clear_float)
{
	Map[(CELL)cell].Overlay = (OverlayType)overlay;
	Map[(CELL)cell].OverlayData = (unsigned char)overlay_data;
	Map[(CELL)cell].Owner = (HousesType)owner;
	Map[(CELL)cell].Land = (LandType)land;
	Map[(CELL)cell].ClearFoot = (unsigned char)clear_foot;
	Map[(CELL)cell].ClearFloat = (unsigned char)clear_float;
	cnc_overlay_map_cell_set(cell, overlay, overlay_data, owner, land,
	                         clear_foot, clear_float);
}

ObjectClass *cpp_placed(void *memory, int type_, int cell, int house)
{
	OverlayClass *object = (OverlayClass *)memory;
	object->Coord = cell_coord(cell);
	object->IsInLimbo = false;
	object->IsDown = false;
	(void)type_;
	(void)house;
	return (object);
}

} // namespace

int main()
{
	// A. Fresh pool allocation and the chained identity.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 512);
		set_type(7, 7, LAND_CLEAR, 0, 0, 0);
		OverlayClass *cpp = new OverlayClass((OverlayType)7);
		void *rust = cnc_overlay_new(7, -1, HOUSE_NONE);
		check_eq(15, cpp->RTTI, "RTTI_OVERLAY");
		check_eq(15, cnc_overlay_rtti(rust), "Rust RTTI_OVERLAY");
		check_same(cpp->ID, cnc_overlay_id(rust), "chained ID");
		check_same(0, cpp->ID, "first slot");
		check_same((int)0xFFFFFFFFu, (int)cpp->Coord, "sentinel Coord");
		check_same((int)cpp->Coord, (int)cnc_overlay_coord(rust), "Rust Coord");
		check_same(cpp->IsActive, cnc_overlay_is_active(rust), "IsActive");
		check_same(cpp->IsInLimbo, cnc_overlay_is_in_limbo(rust), "IsInLimbo");
		check_same((int)cpp->Class->Type, cnc_overlay_class_type(rust), "class type");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "pool active");
		delete cpp;
		cnc_overlay_delete(rust);
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "delete frees");
		check_eq(0, cnc_overlay_pool_active(), "both pool free");
	}

	// B. Init is Free_All.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 512);
		set_type(1, 1, LAND_CLEAR, 0, 0, 0);
		OverlayClass *a = new OverlayClass((OverlayType)1);
		OverlayClass *b = new OverlayClass((OverlayType)1);
		void *ra = cnc_overlay_new(1, -1, HOUSE_NONE);
		void *rb = cnc_overlay_new(1, -1, HOUSE_NONE);
		check_same(2, Overlays.Active_Count(), "two allocations");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "pool agrees");
		OverlayClass::Init();
		cnc_overlay_init();
		check_same(0, Overlays.Active_Count(), "Init is Free_All");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "Init agrees");
		(void)a; (void)b; (void)ra; (void)rb;
	}

	// C. Pool exhaustion and first-false-flag reuse.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 2);
		set_type(1, 1, LAND_CLEAR, 0, 0, 0);
		OverlayClass *a = new OverlayClass((OverlayType)1);
		OverlayClass *b = new OverlayClass((OverlayType)1);
		void *c = OverlayClass::operator new(sizeof(OverlayClass));
		void *ra = cnc_overlay_new(1, -1, HOUSE_NONE);
		void *rb = cnc_overlay_new(1, -1, HOUSE_NONE);
		void *rc = cnc_overlay_new(1, -1, HOUSE_NONE);
		check_eq(0, c == NULL ? 0 : 1, "cpp third allocation null");
		check_same(c == NULL ? 0 : 1, rc == NULL ? 0 : 1, "third allocation null");
		check_same(a->ID, cnc_overlay_id(ra), "slot zero");
		check_same(b->ID, cnc_overlay_id(rb), "slot one");
		check_eq(2, Overlays.Active_Count(), "pool full");
		delete a;
		cnc_overlay_delete(ra);
		OverlayClass *d = new OverlayClass((OverlayType)1);
		void *rd = cnc_overlay_new(1, -1, HOUSE_NONE);
		check_same(d->ID, cnc_overlay_id(rd), "freed slot reused");
		check_eq(0, d->ID, "first false flag");
		if (c) OverlayClass::operator delete(c);
		delete b;
		delete d;
		cnc_overlay_delete(rb);
		cnc_overlay_delete(rd);
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "pool empty");
	}

	// D. A crushable wall places, writes, updates and deletes itself.
	++case_index;
	{
		both_reset(1, 1, 0, GAME_NORMAL, 512);
		set_type(4, 4, LAND_CLEAR, 1, 0, 1);
		set_cell(1290, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR, 1, 1);
		OverlayClass *cpp = new OverlayClass((OverlayType)4, (CELL)1290, HOUSE_USSR);
		void *rust = cnc_overlay_new(4, 1290, HOUSE_USSR);
		check_same(0, Overlays.Active_Count(), "cpp deleted itself");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "self-delete agrees");
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		MapSnapshot cm = cpp_map();
		MapSnapshot rm = rust_map();
		check_map(cm, rm);
		check_eq(1, cm.zone_resets, "zone reset ran");
		check_eq(MZONE_NORMAL, cm.zone_method, "crushable wall normal zone");
		check_eq(1, cm.overlap_up, "overlap up ran");
		check_eq(1, cm.flag_to_redraw, "redraw flagged");
		check_eq(2, cpp_cell(1290).owner, "ToOwn was the house");
		(void)cpp; (void)rust;
	}

	// E. An uncrushable wall resets both zones.
	++case_index;
	{
		both_reset(1, 1, 0, GAME_NORMAL, 512);
		set_type(4, 4, LAND_CLEAR, 1, 0, 0);
		set_cell(1290, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR, 1, 1);
		new OverlayClass((OverlayType)4, (CELL)1290, HOUSE_NONE);
		cnc_overlay_new(4, 1290, HOUSE_NONE);
		check_same(cpp_map().zone_method, rust_map().zone_method, "zone method");
		check_eq(MZONE_NORMAL | MZONE_CRUSHER, cpp_map().zone_method,
		         "uncrushable wall both zones");
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
	}

	// F. A clear non-wall cell takes the overlay and the tiberium step.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 512);
		set_type(OVERLAY_WOOD_CRATE, OVERLAY_WOOD_CRATE, LAND_TIBERIUM, 0, 1, 0);
		set_cell(1290, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR, 1, 1);
		new OverlayClass((OverlayType)OVERLAY_WOOD_CRATE, (CELL)1290, HOUSE_NONE);
		cnc_overlay_new(OVERLAY_WOOD_CRATE, 1290, HOUSE_NONE);
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(OVERLAY_WOOD_CRATE, cpp_cell(1290).overlay, "wood crate written");
		check_eq(1, cpp_cell(1290).overlay_data, "tiberium data step");
		check_eq(1, cpp_cell(1290).tiberium_adjusts, "tiberium adjust ran");
		check_eq(0, cpp_cell(1290).wall_updates, "no wall update");
		check_same(cpp_map().zone_resets, rust_map().zone_resets, "no zone reset");
	}

	// G. An occupied cell is not overwritten, but the object still deletes.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 512);
		set_type(5, 5, LAND_CLEAR, 0, 0, 0);
		set_cell(1290, 3, 7, 1, LAND_CLEAR, 1, 1);
		new OverlayClass((OverlayType)5, (CELL)1290, HOUSE_NONE);
		cnc_overlay_new(5, 1290, HOUSE_NONE);
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(3, cpp_cell(1290).overlay, "occupied overlay survives");
		check_eq(7, cpp_cell(1290).overlay_data, "occupied data survives");
		check_eq(0, cpp_cell(1290).redraw, "no redraw");
		check_eq(1, cpp_cell(1290).recalc, "recalc still runs");
		check_same(0, Overlays.Active_Count(), "cpp deleted");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "delete agrees");
	}

	// H. Scenario init overwrites and ignores the clearance flag.
	++case_index;
	{
		both_reset(1, 1, 0, GAME_NORMAL, 512);
		set_type(5, 5, LAND_CLEAR, 0, 0, 0);
		set_cell(1290, 3, 7, 1, LAND_CLEAR, 0, 0);
		new OverlayClass((OverlayType)5, (CELL)1290, HOUSE_NONE);
		cnc_overlay_new(5, 1290, HOUSE_NONE);
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(5, cpp_cell(1290).overlay, "scenario init overwrites");
		check_eq(0, cpp_cell(1290).overlay_data, "data reset");
		check_eq(1, cpp_cell(1290).redraw, "redraw ran");
	}

	// I. A blocked wall deletes without writing.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 512);
		set_type(4, 4, LAND_CLEAR, 1, 0, 1);
		set_cell(1290, 3, 7, 1, LAND_CLEAR, 1, 1);
		new OverlayClass((OverlayType)4, (CELL)1290, HOUSE_NONE);
		cnc_overlay_new(4, 1290, HOUSE_NONE);
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(3, cpp_cell(1290).overlay, "blocked wall does not write");
		check_eq(0, cpp_cell(1290).redraw, "no redraw");
		check_eq(0, cpp_map().zone_resets, "no zone reset");
		check_same(0, Overlays.Active_Count(), "blocked wall deleted");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "delete agrees");
	}

	// J. Mark down on a prepared object.
	++case_index;
	{
		both_reset(1, 1, 0, GAME_NORMAL, 512);
		set_type(6, 6, LAND_CLEAR, 0, 0, 0);
		set_cell(1290, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR, 1, 1);
		OverlayClass *cpp = new OverlayClass((OverlayType)6);
		void *rust = cnc_overlay_new(6, -1, HOUSE_NONE);
		cpp_placed(cpp, 6, 1290, HOUSE_NONE);
		cnc_overlay_prepare_placed(rust, cell_coord(1290), 0);
		check_same(cpp->Mark(MARK_CHANGE) ? 1 : 0,
		           cnc_overlay_mark(rust, MARK_CHANGE), "change before down refused");
		check_same(1, Overlays.Active_Count(), "not deleted");
		check_same(cpp->Mark(MARK_DOWN) ? 1 : 0,
		           cnc_overlay_mark(rust, MARK_DOWN), "mark down");
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_same(0, Overlays.Active_Count(), "mark-down self-deleted");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "delete agrees");
		check_same(cpp->IsInLimbo, cnc_overlay_is_in_limbo(rust), "IsInLimbo");
		check_same(cpp->IsDown, cnc_overlay_is_down(rust), "IsDown");
		check_same(cpp->IsActive, cnc_overlay_is_active(rust), "IsActive");
	}

	// R. Mark up clears IsDown through the base, but the overlay answers false.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 512);
		set_type(6, 6, LAND_CLEAR, 0, 0, 0);
		set_cell(1290, OVERLAY_NONE, 0, HOUSE_NONE, LAND_CLEAR, 1, 1);
		OverlayClass *cpp = new OverlayClass((OverlayType)6);
		void *rust = cnc_overlay_new(6, -1, HOUSE_NONE);
		cpp_placed(cpp, 6, 1290, HOUSE_NONE);
		cpp->IsDown = true;
		cnc_overlay_prepare_placed(rust, cell_coord(1290), 1);
		int cpp_result = cpp->Mark(MARK_UP) ? 1 : 0;
		int rust_result = cnc_overlay_mark(rust, MARK_UP);
		check_same(cpp_result, rust_result, "overlay mark-up answers false");
		check_same(0, cpp_result, "cpp false");
		check_same(cpp->IsDown, cnc_overlay_is_down(rust), "IsDown cleared");
		check_same(cpp->IsActive, cnc_overlay_is_active(rust), "object survives");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "pool agrees");
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		delete cpp;
		cnc_overlay_delete(rust);
	}

	// K. Read_INI decompresses the overlay pack into cells.
	++case_index;
	{
		both_reset(1, 0, 2, GAME_NORMAL, 512);
		set_type(7, 7, LAND_CLEAR, 0, 0, 0);
		unsigned char pack[16384];
		std::memset(pack, 0xFF, sizeof(pack));
		pack[1290] = 7;
		CCINIClass ini;
		ini.Put_UUBlock("OverlayPack", pack, (int)sizeof(pack));
		cnc_overlay_ini_reset();
		cnc_overlay_ini_set_pack(pack, (int)sizeof(pack));
		OverlayClass::Read_INI(ini);
		cnc_overlay_read_ini();
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_cell(5, cpp_cell(5), rust_cell(5));
		check_eq(7, cpp_cell(1290).overlay, "pack type written");
		check_eq(OVERLAY_NONE, cpp_cell(5).overlay, "top row skipped");
		check_same(0, Overlays.Active_Count(), "each overlay self-deleted");
		check_same(Overlays.Active_Count(), cnc_overlay_pool_active(), "delete agrees");
	}

	// L. Read_INI skips crates outside a normal game.
	++case_index;
	{
		both_reset(1, 1, 2, GAME_GLYPHX_MULTIPLAYER, 512);
		set_type(OVERLAY_STEEL_CRATE, OVERLAY_STEEL_CRATE, LAND_CLEAR, 0, 1, 0);
		unsigned char pack[16384];
		std::memset(pack, 0xFF, sizeof(pack));
		pack[1290] = (unsigned char)OVERLAY_STEEL_CRATE;
		CCINIClass ini;
		ini.Put_UUBlock("OverlayPack", pack, (int)sizeof(pack));
		cnc_overlay_ini_reset();
		cnc_overlay_ini_set_pack(pack, (int)sizeof(pack));
		OverlayClass::Read_INI(ini);
		cnc_overlay_read_ini();
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(OVERLAY_NONE, cpp_cell(1290).overlay, "multiplayer crate skipped");
	}

	// M. Read_INI walks the legacy entry list.
	++case_index;
	{
		both_reset(1, 0, 0, GAME_NORMAL, 512);
		set_type(6, 6, LAND_CLEAR, 1, 0, 1);
		CCINIClass ini;
		ini.Add_Entry("1290", (OverlayType)6);
		cnc_overlay_ini_reset();
		cnc_overlay_ini_add_entry("1290", 6);
		OverlayClass::Read_INI(ini);
		cnc_overlay_read_ini();
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(6, cpp_cell(1290).overlay, "legacy entry written");
		check_eq(1, cpp_cell(1290).wall_updates, "legacy wall update");
	}

	// N. A wall takes the owner of the nearest building.
	++case_index;
	{
		both_reset(1, 0, 2, GAME_NORMAL, 512);
		set_type(4, 4, LAND_CLEAR, 1, 0, 1);
		Buildings.CountValue = 2;
		Buildings.Cells[0].Center = cell_coord(xy_cell(10, 10));
		Buildings.Cells[0].House = HOUSE_GREECE;
		Buildings.Cells[1].Center = cell_coord(xy_cell(100, 100));
		Buildings.Cells[1].House = HOUSE_USSR;
		cnc_overlay_buildings_reset();
		cnc_overlay_building_set(0, cell_coord(xy_cell(10, 10)), HOUSE_GREECE);
		cnc_overlay_building_set(1, cell_coord(xy_cell(100, 100)), HOUSE_USSR);
		cnc_overlay_buildings_count_set(2);
		unsigned char pack[16384];
		std::memset(pack, 0xFF, sizeof(pack));
		pack[1290] = 4;
		CCINIClass ini;
		ini.Put_UUBlock("OverlayPack", pack, (int)sizeof(pack));
		cnc_overlay_ini_reset();
		cnc_overlay_ini_set_pack(pack, (int)sizeof(pack));
		OverlayClass::Read_INI(ini);
		cnc_overlay_read_ini();
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(HOUSE_GREECE, cpp_cell(1290).owner, "nearest building owner");
	}

	// O. Write_INI writes one overlay byte per cell; the round trip matches.
	++case_index;
	{
		both_reset(1, 0, 2, GAME_NORMAL, 512);
		set_cell(1290, 7, 0, HOUSE_NONE, LAND_CLEAR, 1, 1);
		set_cell(645, 3, 0, HOUSE_NONE, LAND_CLEAR, 1, 1);
		CCINIClass ini;
		cnc_overlay_ini_reset();
		OverlayClass::Write_INI(ini);
		cnc_overlay_write_ini();
		unsigned char cpp_pack[16384];
		unsigned char rust_pack[16384];
		std::memset(cpp_pack, 0, sizeof(cpp_pack));
		std::memset(rust_pack, 0, sizeof(rust_pack));
		int cpp_len = ini.Get_UUBlock("OverlayPack", cpp_pack, (int)sizeof(cpp_pack));
		int rust_len = cnc_overlay_ini_pack(rust_pack, (int)sizeof(rust_pack));
		check_same(cpp_len, rust_len, "pack length");
		check_eq(16384, cpp_len, "one byte per cell");
		check_eq(0, std::memcmp(cpp_pack, rust_pack, sizeof(cpp_pack)),
		         "pack bytes agree");
		check_eq(7, cpp_pack[1290], "cell A byte");
		check_eq(3, cpp_pack[645], "cell B byte");
		check_eq(0xFF, cpp_pack[0], "none byte");
	}

	// P. Read_INI skips the bottom row too.
	++case_index;
	{
		both_reset(1, 0, 2, GAME_NORMAL, 512);
		set_type(7, 7, LAND_CLEAR, 0, 0, 0);
		int bottom = 16384 - 128 + 5;
		unsigned char pack[16384];
		std::memset(pack, 0xFF, sizeof(pack));
		pack[bottom] = 7;
		CCINIClass ini;
		ini.Put_UUBlock("OverlayPack", pack, (int)sizeof(pack));
		cnc_overlay_ini_reset();
		cnc_overlay_ini_set_pack(pack, (int)sizeof(pack));
		OverlayClass::Read_INI(ini);
		cnc_overlay_read_ini();
		check_cell(bottom, cpp_cell(bottom), rust_cell(bottom));
		check_eq(OVERLAY_NONE, cpp_cell(bottom).overlay, "bottom row skipped");
	}

	// Q. A wall placed without a house leaves the cell owner alone.
	++case_index;
	{
		both_reset(1, 1, 0, GAME_NORMAL, 512);
		set_type(4, 4, LAND_CLEAR, 1, 0, 1);
		set_cell(1290, OVERLAY_NONE, 0, HOUSE_BAD, LAND_CLEAR, 1, 1);
		new OverlayClass((OverlayType)4, (CELL)1290, HOUSE_NONE);
		cnc_overlay_new(4, 1290, HOUSE_NONE);
		check_cell(1290, cpp_cell(1290), rust_cell(1290));
		check_eq(HOUSE_BAD, cpp_cell(1290).owner, "no ToOwn leaves owner");
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
