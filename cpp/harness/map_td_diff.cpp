// Differential harness: the shipped TIBERIANDAWN/MAP.CPP against the Rust
// translation of the same shipped source (64x64 map).
//
// The C++ side is `TIBERIANDAWN/MAP.CPP` compiled over `mapstub.h` -- the
// de-virtualised object model recorders in `mapstub.cpp`. The Rust side is
// `cnc_map_td_td` generated from the same source, driven through the
// `cnc_map_td_td_*` ABI over its global `Map`. Both sides are reset to the
// same state and driven with the same inputs; every return value, recorder
// snapshot, map snapshot and sampled cell snapshot is compared after each
// step. Binary I/O runs over the in-memory CCFileClass store seeded
// identically on both sides.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero -DTRUE_FALSE_DEFINED -Icpp/extracted/map_td \
//     -isystem cpp/win32shim cpp/harness/map_td_diff.cpp \
//     cpp/extracted/map_td/map_td.cpp cpp/extracted/map_td/mapstub.cpp \
//     rust/target/release/libcnc_map_td_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_map_td_td_diff
#include <cstdio>
#include <cstring>

// The shipped header keeps Crates/Tiberium state protected/private; the
// harness reads them for snapshots (access specifiers do not affect layout,
// and the library TUs compile the header normally).
#define protected public
#define private public
#include "map_td.h"
#undef protected
#undef private

extern "C" {
void stub_map_reset(void);
int stub_map_snapshot(long long * out, int len);
void stub_map_set_random(int const * values, int count);
void stub_map_set_target_trigger(int flag);
void stub_map_set_icon_byte(int index, int value);
HouseClass * stub_map_house(int index);
TriggerClass * stub_map_trigger(int index);
}

extern "C" {
void cnc_map_td_stub_reset(void);
int cnc_map_td_stub_snapshot(long long * out, int len);
void cnc_map_td_stub_set_random(int const * values, int count);
void cnc_map_td_stub_set_target_trigger(int flag);
void cnc_map_td_stub_set_icon_byte(int index, int value);
HouseClass * cnc_map_td_house(int index);
TriggerClass * cnc_map_td_trigger_ptr(int index);
void cnc_map_td_trigger_set_id(int index, int id);
void cnc_map_td_reset_global(void);
void cnc_map_td_one_time(void);
void cnc_map_td_init_clear(void);
void cnc_map_td_alloc_cells(void);
void cnc_map_td_free_cells(void);
void cnc_map_td_init_cells(void);
void cnc_map_td_set_map_dimensions(int x, int y, int w, int h);
void cnc_map_td_sight_from(HouseClass * house, short cell, int range, bool incremental);
void cnc_map_td_one_time_editor(void);
int cnc_map_td_cell_distance(short cell1, short cell2);
int cnc_map_td_in_radar(short cell);
void cnc_map_td_place_down(short cell, ObjectClass * object);
void cnc_map_td_pick_up(short cell, ObjectClass * object);
void cnc_map_td_overlap_down(short cell, ObjectClass * object);
void cnc_map_td_overlap_up(short cell, ObjectClass * object);
long cnc_map_td_overpass(void);
int cnc_map_td_write_binary(char const * root);
int cnc_map_td_read_binary(char const * root, unsigned long * crc);
int cnc_map_td_read_binary_file(char const * fname, unsigned long * crc);
void cnc_map_td_clean(void);
void cnc_map_td_file_put(char const * name, unsigned char const * data, int len);
int cnc_map_td_file_get(char const * name, unsigned char * buf, int cap);
void cnc_map_td_file_clear_all(void);
int cnc_map_td_file_exists(char const * name);
void cnc_map_td_logic(void);
int cnc_map_td_cell_region(short cell);
int cnc_map_td_cell_threat(short cell, HousesType house);
int cnc_map_td_place_random_crate(void);
int cnc_map_td_validate(void);
ObjectClass * cnc_map_td_close_object(unsigned int coord);
int cnc_map_td_nearby_location(short cell);
void cnc_map_td_set_special(int is_ctf, int is_tgrowth, int is_tspread, int is_tfast);
void cnc_map_td_set_share_ally_visibility(int value);
void cnc_map_td_set_mplayer_tiberium(int value);
void cnc_map_td_set_scenario_init(int value);
int cnc_map_td_scenario_init(void);
void cnc_map_td_set_game_to_play(int value);
int cnc_map_td_game_to_play(void);
void cnc_map_td_set_player_ptr(HouseClass * house);
void cnc_map_td_set_frame(long value);
void cnc_map_td_set_template(int type_id, int width, int height, int is_crate);
void cnc_map_td_set_overlay(int type_id, int is_crate);
int cnc_map_td_aircraft_add(AircraftClass * aircraft);
void cnc_map_td_aircraft_clear(void);
int cnc_map_td_aircraft_count(void);
void cnc_map_td_set_house(HouseClass * house, int is_player_control, int is_active, int is_defeated,
	unsigned int center, int id, int is_human, int zone_result);
void cnc_map_td_set_house_threat(HouseClass * house, int region, int threat);
ObjectClass * cnc_map_td_new_object(void);
TechnoClass * cnc_map_td_new_techno(void);
AircraftClass * cnc_map_td_new_aircraft(void);
void cnc_map_td_object_set(ObjectClass * obj, int field, long long value);
void cnc_map_td_object_set_list(ObjectClass * obj, int which, int index, int value);
void cnc_map_td_techno_set_house(TechnoClass * techno, HouseClass * house);
long long cnc_map_td_object_get(ObjectClass * obj, int field);
CellClass * cnc_map_td_cell_ptr(short cell);
void cnc_map_td_cell_set(short cell, int field, long long value);
void cnc_map_td_cell_set_zone(short cell, int index, int value);
void cnc_map_td_cell_set_occupier(short cell, ObjectClass * obj);
void cnc_map_td_cell_set_overlapper(short cell, int index, ObjectClass * obj);
void cnc_map_td_cell_set_trigger(short cell, TriggerClass * trigger);
void cnc_map_td_cell_set_template_name(short cell, char const * name, unsigned long image_data);
int cnc_map_td_cell_snapshot(short cell, long long * out, int len);
int cnc_map_td_snapshot(long long * out, int len);
}

static int Checks = 0;
static int Failures = 0;
static char const *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		printf("FAIL [%s] %s: cpp=%lld rust=%lld\n", CurrentStep, field, cpp_value, rust_value);
	}
}

static void CheckStub(void)
{
	long long a[32], b[32];
	stub_map_snapshot(a, 32);
	cnc_map_td_stub_snapshot(b, 32);
	for (int i = 0; i < 32; i++) {
		char name[32];
		snprintf(name, sizeof(name), "stub[%d]", i);
		Check(name, a[i], b[i]);
	}
}

static void CheckMap(void)
{
	long long a[16], b[16];
	// C++ side: Map fields readable here (XSize/YSize/Size are protected in
	// the shipped header; mirror the Rust snapshot slots that are public).
	a[0] = Map.MapCellX; a[1] = Map.MapCellY; a[2] = Map.MapCellWidth; a[3] = Map.MapCellHeight;
	a[4] = Map.XSize; a[5] = Map.YSize; a[6] = Map.Size; a[7] = Map.TotalValue;
	a[8] = Map.TiberiumScan; a[9] = Map.TiberiumGrowthCount; a[10] = Map.TiberiumSpreadCount;
	a[11] = Map.IsForwardScan ? 1 : 0; a[12] = Map.TiberiumGrowth[0]; a[13] = Map.TiberiumSpread[0];
	a[14] = Map.VectorMax; a[15] = Map.IsAllocated;
	cnc_map_td_snapshot(b, 16);
	int slots[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15};
	for (unsigned i = 0; i < sizeof(slots) / sizeof(slots[0]); i++) {
		char name[32];
		snprintf(name, sizeof(name), "map[%d]", slots[i]);
		Check(name, a[slots[i]], b[slots[i]]);
	}
}

static long long ObjId(ObjectClass * o) { return o ? (long long)o->Id : -1; }

static void CppCellSnapshot(CELL cell, long long * out)
{
	CellClass & c = Map[cell];
	memset(out, 0, 42 * sizeof(long long));
	out[0] = c.ID; out[1] = c.TType; out[2] = c.TIcon; out[3] = c.Overlay;
	out[4] = c.OverlayData; out[5] = c.Smudge; out[6] = c.SmudgeData;
	out[7] = c.Owner; out[8] = c.InfType; out[9] = c.Land_Type() == c.Land ? c.Land : c.Land;
	out[9] = c.Land; out[10] = c.OverrideLand; out[11] = c.IsFlagged ? 1 : 0;
	out[12] = ObjId(c.Cell_Occupier());
	for (int i = 0; i < 6; i++) out[13 + i] = ObjId(c.Overlapper[i]);
	out[19] = c.IsMappedByPlayerMask; out[20] = c.IsVisibleByPlayerMask;
	out[21] = c.ClearToMove; out[22] = c.CanGrowFlag; out[23] = c.CanSpreadFlag;
	out[24] = c.TiberiumValue; out[25] = c.RecalcCount; out[26] = c.RedrawCount;
	out[27] = c.GrowCount; out[28] = c.SpreadCount; out[29] = c.OccupyDownCount;
	out[30] = c.OccupyUpCount; out[31] = c.OverlapDownCount; out[32] = c.OverlapUpCount;
	out[33] = c.Jammed;
	for (int i = 0; i < 4; i++) out[34 + i] = c.Zones[i];
	out[38] = c.Trigger ? (long long)c.Trigger->Id : -1;
	out[39] = c.TemplateNameSet;
	out[40] = c.HasTerrain ? 1 : 0;
	out[41] = c.TerrainObj.Class ? (c.TerrainObj.Class->IsTiberiumSpawn ? 1 : 0) : -1;
}

static void CheckCell(CELL cell)
{
	long long a[42], b[42];
	CppCellSnapshot(cell, a);
	cnc_map_td_cell_snapshot(cell, b, 42);
	for (int i = 0; i < 42; i++) {
		char name[40];
		snprintf(name, sizeof(name), "cell%d[%d]", (int)cell, i);
		Check(name, a[i], b[i]);
	}
}

static void CheckCells(const CELL * cells, int count)
{
	for (int i = 0; i < count; i++) CheckCell(cells[i]);
}

static void ResetAll(void)
{
	stub_map_reset();
	Map.Free_Cells();
	Map.One_Time();
	Map.Init_Clear();
	Map.Free_Cells();
	stub_map_reset();
	Map.MapCellX = 0; Map.MapCellY = 0; Map.MapCellWidth = 0; Map.MapCellHeight = 0;
	Map.TotalValue = 0;
	Map.TiberiumScan = 0; Map.IsForwardScan = false;
	Map.TiberiumGrowthCount = 0; Map.TiberiumSpreadCount = 0;
	memset(Map.TiberiumGrowth, 0, sizeof(Map.TiberiumGrowth));
	memset(Map.TiberiumSpread, 0, sizeof(Map.TiberiumSpread));
	Map.PendingHouse = HOUSE_NONE;
	Map.CursorSize = 0;
	memset(Map.CursorShapeSave, 0, sizeof(Map.CursorShapeSave));
	Map.PendingObjectPtr = 0; Map.PendingObject = 0;
	Special = SpecialClass();
	PlayerPtr = 0; Frame = 0; Debug_Force_Crash = false;
	ShareAllyVisibility = false; MPlayerTiberium = 0; ScenarioInit = 0;
	GameToPlay = GAME_NORMAL;
	Aircraft.ActiveCount = 0;
	CellTriggers.Clear();
	memset(TemplateTable, 0, sizeof(TemplateTable));
	memset(OverlayTable, 0, sizeof(OverlayTable));
	// Rust side: run the same sequence the C++ side ran above
	// (stub reset, Free_Cells, One_Time, Init_Clear, Free_Cells, stub
	// reset) through the real Rust MapClass entry points, then
	// cnc_map_td_reset_global() for the manual field resets
	// (MapCell*/TotalValue/TiberiumScan/TiberiumGrowth*/TiberiumSpread*/
	// PendingHouse/CursorSize/PendingObject*, Special, PlayerPtr, Frame,
	// Debug_Force_Crash, ShareAllyVisibility, MPlayerTiberium,
	// ScenarioInit, GameToPlay, Aircraft active count, CellTriggers,
	// template/overlay tables, XSize/YSize/Size from One_Time).
	cnc_map_td_stub_reset();
	cnc_map_td_free_cells();
	cnc_map_td_one_time();
	cnc_map_td_init_clear();
	cnc_map_td_free_cells();
	cnc_map_td_stub_reset();
	cnc_map_td_reset_global();
	// Field-by-field equivalence assert: post-reset stub counters and
	// map fields must be identical on both sides.
	CheckStub();
	CheckMap();
}

static void SetupDims(int x, int y, int w, int h)
{
	Map.One_Time();
	Map.Set_Map_Dimensions(x, y, w, h);
	cnc_map_td_one_time();
	cnc_map_td_set_map_dimensions(x, y, w, h);
	stub_map_reset();
	cnc_map_td_stub_reset();
}

static void SetHouseBoth(int idx, int is_player, int is_active, int is_defeated,
	unsigned int center, int id, int is_human, int zone)
{
	HouseClass * hc = stub_map_house(idx);
	hc->IsPlayerControl = is_player != 0;
	hc->IsActive = is_active != 0;
	hc->IsDefeated = is_defeated != 0;
	hc->Center = center;
	hc->Id = id;
	hc->IsHuman = is_human != 0;
	hc->ZoneResult = (ZoneType)zone;
	cnc_map_td_set_house(cnc_map_td_house(idx), is_player, is_active, is_defeated, center, id, is_human, zone);
}

static CELL XY(int x, int y) { return XY_Cell(x, y); }

int main(void)
{
	// --- One_Time / Init_Clear -------------------------------------------
	CurrentStep = "one_time_init_clear";
	ResetAll();
	Map.One_Time();
	cnc_map_td_one_time();
	CheckStub();
	Map.Init_Clear();
	cnc_map_td_init_clear();
	CheckStub();
	CheckMap();
	{
		CELL cells[] = {0, XY(32, 32), 4095};
		CheckCells(cells, 3);
	}

	// --- In_Radar / Cell_Region ------------------------------------------
	CurrentStep = "in_radar_region";
	ResetAll();
	SetupDims(10, 10, 20, 20);
	{
		CELL cells[] = {XY(0, 0), XY(9, 9), XY(10, 10), XY(29, 29), XY(30, 10), XY(10, 30), XY(63, 63), XY(15, 15)};
		for (unsigned i = 0; i < sizeof(cells) / sizeof(cells[0]); i++) {
			Check("in_radar", Map.In_Radar(cells[i]) ? 1 : 0, cnc_map_td_in_radar(cells[i]));
			Check("cell_region", Map.Cell_Region(cells[i]), cnc_map_td_cell_region(cells[i]));
		}
	}

	// --- Sight_From ---------------------------------------------------------
	CurrentStep = "sight_from";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	SetHouseBoth(2, 0, 1, 0, 1, 2, 1, ZONE_NONE);
	{
		HouseClass * h = stub_map_house(2);
		HouseClass * hr = cnc_map_td_house(2);
		int ranges[] = {0, 1, 2, 5, 10, 11};
		for (unsigned i = 0; i < 6; i++) {
			Map.Sight_From(h, XY(32, 32), ranges[i], false);
			cnc_map_td_sight_from(hr, XY(32, 32), ranges[i], false);
			CheckStub();
			Map.Sight_From(h, XY(32, 32), ranges[i], true);
			cnc_map_td_sight_from(hr, XY(32, 32), ranges[i], true);
			CheckStub();
		}
		// TD gate: non-human house sights nothing until ShareAllyVisibility.
		SetHouseBoth(3, 0, 1, 0, 1, 3, 0, ZONE_NONE);
		Map.Sight_From(stub_map_house(3), XY(32, 32), 2, false);
		cnc_map_td_sight_from(cnc_map_td_house(3), XY(32, 32), 2, false);
		CheckStub();
		ShareAllyVisibility = true;
		cnc_map_td_set_share_ally_visibility(1);
		Map.Sight_From(stub_map_house(3), XY(32, 32), 2, false);
		cnc_map_td_sight_from(cnc_map_td_house(3), XY(32, 32), 2, false);
		CheckStub();
		// Null house with visibility sharing off: no-op.
		ShareAllyVisibility = false;
		cnc_map_td_set_share_ally_visibility(0);
		Map.Sight_From(NULL, XY(32, 32), 2, false);
		cnc_map_td_sight_from(NULL, XY(32, 32), 2, false);
		CheckStub();
	}

	// --- Place/PickUp/Overlap --------------------------------------------
	CurrentStep = "place_pickup_overlap";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	{
		ObjectClass * obj = new ObjectClass();
		obj->Id = 42;
		obj->TypeObj.IsFootprint = true;
		obj->Layer = LAYER_GROUND;
		obj->OccupyList[0] = 0; obj->OccupyList[1] = 1; obj->OccupyList[2] = 64; obj->OccupyList[3] = REFRESH_EOL;
		obj->OverlapList[0] = 0; obj->OverlapList[1] = -1; obj->OverlapList[2] = REFRESH_EOL;
		ObjectClass * robj = cnc_map_td_new_object();
		cnc_map_td_object_set(robj, 5, 42);
		cnc_map_td_object_set(robj, 13, 1);
		cnc_map_td_object_set(robj, 9, LAYER_GROUND);
		cnc_map_td_object_set_list(robj, 0, 0, 0);
		cnc_map_td_object_set_list(robj, 0, 1, 1);
		cnc_map_td_object_set_list(robj, 0, 2, 64);
		cnc_map_td_object_set_list(robj, 0, 3, REFRESH_EOL);
		cnc_map_td_object_set_list(robj, 1, 0, 0);
		cnc_map_td_object_set_list(robj, 1, 1, -1);
		cnc_map_td_object_set_list(robj, 1, 2, REFRESH_EOL);
		CELL center = XY(20, 20);
		Map.Place_Down(center, obj);
		cnc_map_td_place_down(center, robj);
		CELL touched[] = {center, (CELL)(center + 1), (CELL)(center + 64), (CELL)(center - 1)};
		CheckCells(touched, 4);
		Map.Pick_Up(center, obj);
		cnc_map_td_pick_up(center, robj);
		CheckCells(touched, 4);
		Map.Overlap_Down(center, obj);
		cnc_map_td_overlap_down(center, robj);
		CheckCells(touched, 4);
		Map.Overlap_Up(center, obj);
		cnc_map_td_overlap_up(center, robj);
		CheckCells(touched, 4);
		// Non-footprint object: no-op.
		ObjectClass * obj2 = new ObjectClass();
		obj2->Id = 43;
		ObjectClass * robj2 = cnc_map_td_new_object();
		cnc_map_td_object_set(robj2, 5, 43);
		Map.Place_Down(center, obj2);
		cnc_map_td_place_down(center, robj2);
		CheckCells(touched, 4);
		// Null object.
		Map.Place_Down(center, 0);
		cnc_map_td_place_down(center, 0);
		CheckCells(touched, 4);
	}

	// --- Overpass ----------------------------------------------------------
	CurrentStep = "overpass";
	ResetAll();
	SetupDims(10, 10, 4, 3);
	{
		for (int y = 10; y < 13; y++) {
			for (int x = 10; x < 14; x++) {
				CELL c = XY(x, y);
				Map[c].TiberiumValue = x * 100 + y;
				cnc_map_td_cell_set(c, 15, x * 100 + y);
			}
		}
		Check("overpass", Map.Overpass(), cnc_map_td_overpass());
		CELL touched[] = {XY(10, 10), XY(13, 12), XY(11, 11)};
		CheckCells(touched, 3);
	}

	// --- Write_Binary / Read_Binary / Read_Binary_File ----------------------
	CurrentStep = "binary_io";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	{
		TemplateTable[2].Width = 2; TemplateTable[2].Height = 2;
		cnc_map_td_set_template(2, 2, 2, 0);
		for (int i = 0; i < MAP_CELL_TOTAL; i++) {
			Map[(CELL)i].TType = (TemplateType)(i % 7);
			Map[(CELL)i].TIcon = (unsigned char)(i % 251);
			cnc_map_td_cell_set((CELL)i, 1, i % 7);
			cnc_map_td_cell_set((CELL)i, 2, i % 251);
		}
		CNC_Map_FileClearAll();
		cnc_map_td_file_clear_all();
		Check("write_ok", Map.Write_Binary("tdtest") ? 1 : 0, cnc_map_td_write_binary("tdtest"));
		Check("file_exists", CNC_Map_FileExists("tdtest.BIN"), cnc_map_td_file_exists("tdtest.BIN"));
		{
			static unsigned char buf_a[32768], buf_b[32768];
			int na = CNC_Map_FileGet("tdtest.BIN", buf_a, sizeof(buf_a));
			int nb = cnc_map_td_file_get("tdtest.BIN", buf_b, sizeof(buf_b));
			Check("file_len", na, nb);
			long long ca = 0, cb = 0;
			int n = na < nb ? na : nb;
			for (int i = 0; i < n; i++) { ca = ca * 31 + buf_a[i]; cb = cb * 31 + buf_b[i]; }
			Check("file_checksum", ca, cb);
		}
		for (int i = 0; i < MAP_CELL_TOTAL; i++) {
			Map[(CELL)i].TType = TEMPLATE_NONE; Map[(CELL)i].TIcon = 0;
			cnc_map_td_cell_set((CELL)i, 1, TEMPLATE_NONE);
			cnc_map_td_cell_set((CELL)i, 2, 0);
		}
		unsigned long crc_a = 0, crc_b = 0;
		Check("read_ok", Map.Read_Binary("tdtest", &crc_a) ? 1 : 0, cnc_map_td_read_binary("tdtest", &crc_b));
		Check("read_crc", (long long)crc_a, (long long)crc_b);
		CELL samples[] = {0, 1, 100, 254, 4095};
		CheckCells(samples, 5);
		// Read_Binary_File over a seeded interleaved file.
		{
			static unsigned char seed[8192];
			for (int i = 0; i < MAP_CELL_TOTAL; i++) {
				seed[2 * i] = (unsigned char)(i % 7);
				seed[2 * i + 1] = (unsigned char)(i % 251);
			}
			CNC_Map_FilePut("tdfile.bin", seed, sizeof(seed));
			cnc_map_td_file_put("tdfile.bin", seed, sizeof(seed));
			for (int i = 0; i < MAP_CELL_TOTAL; i++) {
				Map[(CELL)i].TType = TEMPLATE_NONE; Map[(CELL)i].TIcon = 0;
				cnc_map_td_cell_set((CELL)i, 1, TEMPLATE_NONE);
				cnc_map_td_cell_set((CELL)i, 2, 0);
			}
			unsigned long fcrc_a = 0, fcrc_b = 0;
			Check("read_file_ok", Map.Read_Binary_File("tdfile.bin", &fcrc_a) ? 1 : 0,
				cnc_map_td_read_binary_file("tdfile.bin", &fcrc_b));
			Check("read_file_crc", (long long)fcrc_a, (long long)fcrc_b);
			CheckCells(samples, 5);
		}
		Check("read_missing", Map.Read_Binary("absent", &crc_a) ? 1 : 0, cnc_map_td_read_binary("absent", &crc_b));
		Check("read_file_missing", Map.Read_Binary_File("absent.bin", &crc_a) ? 1 : 0,
			cnc_map_td_read_binary_file("absent.bin", &crc_b));
	}

	// --- Logic tiberium scan ------------------------------------------------
	CurrentStep = "logic";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	Map.Init_Clear();
	cnc_map_td_init_clear();
	stub_map_reset();
	cnc_map_td_stub_reset();
	{
		Special.IsTGrowth = true; Special.IsTSpread = true; Special.IsTFast = false;
		cnc_map_td_set_special(0, 1, 1, 0);
		for (int i = 0; i < 40; i++) {
			Map[(CELL)i].Land = LAND_TIBERIUM;
			Map[(CELL)i].OverlayData = (i % 3 == 0) ? 8 : 0;
			cnc_map_td_cell_set((CELL)i, 9, LAND_TIBERIUM);
			cnc_map_td_cell_set((CELL)i, 4, (i % 3 == 0) ? 8 : 0);
		}
		int seq[64];
		for (int i = 0; i < 64; i++) seq[i] = (i * 7) % 11;
		stub_map_set_random(seq, 64);
		cnc_map_td_stub_set_random(seq, 64);
		for (int call = 0; call < 4; call++) {
			Map.Logic();
			cnc_map_td_logic();
			CheckMap();
			CELL samples[] = {0, 1, 2, 3, 5, 10, 39};
			CheckCells(samples, 7);
			long long a[32], b[32];
			stub_map_snapshot(a, 32); cnc_map_td_stub_snapshot(b, 32);
			Check("logic_random_index", a[25], b[25]);
		}
		// Run the scan to completion: growth increments recorded cells and
		// spread attempts create overlays (or skip bridges).
		for (int call = 0; call < 140; call++) {
			Map.Logic();
			cnc_map_td_logic();
		}
		CheckMap();
		CheckStub();
		CELL samples2[] = {0, 1, 2, 3, 5, 10, 39, 63, 64, 65};
		CheckCells(samples2, 10);
	}

	// --- Place_Random_Crate ---------------------------------------------------
	CurrentStep = "random_crate";
	ResetAll();
	SetupDims(5, 5, 10, 10);
	{
		ScenarioInit = 1;
		cnc_map_td_set_scenario_init(1);
		int seq[8] = {2, 3, 0, 0, 0, 0, 0, 0};
		stub_map_set_random(seq, 8);
		cnc_map_td_stub_set_random(seq, 8);
		Check("place_crate", Map.Place_Random_Crate() ? 1 : 0, cnc_map_td_place_random_crate());
		Check("scenario_init_restored", ScenarioInit, cnc_map_td_scenario_init());
		CELL touched[] = {XY(7, 8)};
		CheckCells(touched, 1);
	}

	// --- Validate ------------------------------------------------------------
	CurrentStep = "validate";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	{
		Check("validate_ok", Map.Validate(), cnc_map_td_validate());
		TemplateTable[5].Width = 2; TemplateTable[5].Height = 2;
		cnc_map_td_set_template(5, 2, 2, 0);
		Map[(CELL)100].TType = (TemplateType)5; Map[(CELL)100].TIcon = 1;
		cnc_map_td_cell_set(100, 1, 5); cnc_map_td_cell_set(100, 2, 1);
		Check("validate_icon_ok", Map.Validate(), cnc_map_td_validate());
		Map[(CELL)100].TIcon = 4;
		cnc_map_td_cell_set(100, 2, 4);
		Check("validate_icon_bad", Map.Validate(), cnc_map_td_validate());
		Map[(CELL)100].TIcon = 1;
		cnc_map_td_cell_set(100, 2, 1);
		Map[(CELL)101].Overlay = (OverlayType)OVERLAY_COUNT;
		cnc_map_td_cell_set(101, 3, OVERLAY_COUNT);
		Check("validate_overlay_bad", Map.Validate(), cnc_map_td_validate());
	}

	// --- Close_Object ---------------------------------------------------------
	CurrentStep = "close_object";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	{
		CELL cell = XY(20, 20);
		COORDINATE coord = Cell_Coord(cell);
		ObjectClass * near_obj = new ObjectClass();
		near_obj->Id = 10; near_obj->IsTechnoFlag = true; near_obj->CenterCoord = coord; near_obj->Rtti = RTTI_UNIT;
		ObjectClass * far_obj = new ObjectClass();
		far_obj->Id = 11; far_obj->IsTechnoFlag = false; far_obj->CenterCoord = coord + 0x10000; far_obj->Rtti = RTTI_UNIT;
		near_obj->Next = far_obj;
		Map[cell].OccupierPtr = near_obj;
		ObjectClass * rnear = cnc_map_td_new_object();
		cnc_map_td_object_set(rnear, 5, 10);
		cnc_map_td_object_set(rnear, 6, 1);
		cnc_map_td_object_set(rnear, 8, coord);
		cnc_map_td_object_set(rnear, 7, RTTI_UNIT);
		ObjectClass * rfar = cnc_map_td_new_object();
		cnc_map_td_object_set(rfar, 5, 11);
		cnc_map_td_object_set(rfar, 8, coord + 0x10000);
		cnc_map_td_object_set(rfar, 7, RTTI_UNIT);
		cnc_map_td_object_set(rnear, 0, (long long)(uintptr_t)rfar);
		cnc_map_td_cell_set_occupier(cell, rnear);
		Check("close_near", ObjId(Map.Close_Object(coord)), ObjId(cnc_map_td_close_object(coord)));
		// Cloaked techno is skipped; the non-techno behind it wins.
		near_obj->CloakedFlag = true;
		cnc_map_td_object_set(rnear, 12, 1);
		Check("close_cloaked", ObjId(Map.Close_Object(coord)), ObjId(cnc_map_td_close_object(coord)));
		// Aircraft in the air layer.
		near_obj->CloakedFlag = false;
		cnc_map_td_object_set(rnear, 12, 0);
		AircraftClass * ac = new AircraftClass();
		ac->Id = 12; ac->Layer = LAYER_AIR; ac->CenterCoord = coord; ac->Height = 0; ac->IsTechnoFlag = true;
		AircraftClass * rac = cnc_map_td_new_aircraft();
		cnc_map_td_object_set((ObjectClass *)rac, 5, 12);
		cnc_map_td_object_set((ObjectClass *)rac, 9, LAYER_AIR);
		cnc_map_td_object_set((ObjectClass *)rac, 8, coord);
		cnc_map_td_object_set((ObjectClass *)rac, 4, 0);
		cnc_map_td_object_set((ObjectClass *)rac, 6, 1);
		Aircraft.Add(ac);
		cnc_map_td_aircraft_add(rac);
		Check("close_aircraft", ObjId(Map.Close_Object(coord)), ObjId(cnc_map_td_close_object(coord)));
		Check("aircraft_count", Aircraft.Count(), cnc_map_td_aircraft_count());
	}

	// --- Nearby_Location --------------------------------------------------------
	CurrentStep = "nearby";
	ResetAll();
	SetupDims(10, 10, 20, 20);
	Frame = 0;
	cnc_map_td_set_frame(0);
	{
		CELL center = XY(15, 15);
		Check("nearby_center", Map.Nearby_Location(center), cnc_map_td_nearby_location(center));
		Map[center].ClearToMove = 0;
		cnc_map_td_cell_set(center, 12, 0);
		Check("nearby_ring", Map.Nearby_Location(center), cnc_map_td_nearby_location(center));
		Frame = 3;
		cnc_map_td_set_frame(3);
		Check("nearby_frame3", Map.Nearby_Location(center), cnc_map_td_nearby_location(center));
	}

	// --- Cell_Threat ------------------------------------------------------------
	CurrentStep = "cell_threat";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	{
		SetHouseBoth(3, 0, 1, 0, 12345, 3, 0, ZONE_NORTH);
		CELL cell = XY(20, 20);
		int region = Map.Cell_Region(cell);
		stub_map_house(3)->Regions[region].Threat = 7;
		cnc_map_td_set_house_threat(cnc_map_td_house(3), region, 7);
		Check("threat_value", Map.Cell_Threat(cell, (HousesType)3), cnc_map_td_cell_threat(cell, (HousesType)3));
		stub_map_house(3)->Regions[region].Threat = 0;
		cnc_map_td_set_house_threat(cnc_map_td_house(3), region, 0);
		Map[cell].Set_Visible((HousesType)3, true);
		cnc_map_td_cell_set(cell, 17, (long long)(1u << ((int)HOUSE_MULTI1 + 1)));
		Check("threat_visible", Map.Cell_Threat(cell, (HousesType)3), cnc_map_td_cell_threat(cell, (HousesType)3));
		Check("cell_region_eq", Map.Cell_Region(cell), cnc_map_td_cell_region(cell));
		Check("cell_distance_eq", Map.Cell_Distance(XY(10, 10), XY(13, 14)), cnc_map_td_cell_distance(XY(10, 10), XY(13, 14)));
	}

	// --- Clean ------------------------------------------------------------------
	CurrentStep = "clean";
	ResetAll();
	SetupDims(0, 0, 64, 64);
	{
		ObjectClass * obj = new ObjectClass();
		obj->Id = 9;
		ObjectClass * robj = cnc_map_td_new_object();
		cnc_map_td_object_set(robj, 5, 9);
		// obj->IsActive stays false on both sides.
		Map[(CELL)200].Overlapper[1] = obj;
		cnc_map_td_cell_set_overlapper(200, 1, robj);
		Map.Clean();
		cnc_map_td_clean();
		CheckStub();
		CELL touched[] = {200};
		CheckCells(touched, 1);
		// Limbo overlapper in slot 2.
		obj->IsActive = true; obj->IsInLimbo = true;
		cnc_map_td_object_set(robj, 11, 1);
		cnc_map_td_object_set(robj, 1, 1);
		Map[(CELL)201].Overlapper[2] = obj;
		cnc_map_td_cell_set_overlapper(201, 2, robj);
		Map.Clean();
		cnc_map_td_clean();
		CheckStub();
		CELL touched2[] = {201};
		CheckCells(touched2, 1);
	}

	// --- One_Time_Editor ---------------------------------------------------------
	CurrentStep = "one_time_editor";
	ResetAll();
	{
		Map.One_Time_Editor();
		cnc_map_td_one_time_editor();
		CheckStub();
		CheckMap();
		CELL cells[] = {0, XY(32, 32), 4095};
		CheckCells(cells, 3);
	}

	printf("map_td_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
