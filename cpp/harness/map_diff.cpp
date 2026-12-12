// Differential harness: the shipped `MAP.CPP` against the Rust translation
// of the same shipped source.
//
// The C++ side is `REDALERT/MAP.CPP` compiled over `mapstub.h` -- the
// de-virtualised object model recorders in `mapstub.cpp`. The Rust side is
// `cnc_map` generated from the same source, driven through the `cnc_map_*`
// ABI over its global `Map`. Both sides are reset to the same state and
// driven with the same inputs; every return value, recorder snapshot,
// (`-ftrivial-auto-var-init=zero` pins `Validate`'s stack icon map, which
// the shipped swapped `Mem_Copy` leaves otherwise uninitialised),
// map snapshot and sampled cell snapshot is compared after each step.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero -DTRUE_FALSE_DEFINED -Icpp/extracted/map \
//     -isystem cpp/win32shim cpp/harness/map_diff.cpp \
//     cpp/extracted/map/map.cpp cpp/extracted/map/mapstub.cpp \
//     rust/target/release/libcnc_map.a -lpthread -ldl -lm \
//     -o /tmp/cnc_map_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

// The shipped header keeps Crates/Tiberium state protected/private; the
// harness reads them for snapshots (access specifiers do not affect layout,
// and the library TUs compile the header normally).
#define protected public
#define private public
#include "map.h"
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
void cnc_map_stub_reset(void);
int cnc_map_stub_snapshot(long long * out, int len);
void cnc_map_stub_set_random(int const * values, int count);
void cnc_map_stub_set_target_trigger(int flag);
void cnc_map_stub_set_icon_byte(int index, int value);
HouseClass * cnc_map_house(int index);
TriggerClass * cnc_map_trigger_ptr(int index);
void cnc_map_trigger_set_id(int index, int id);
void cnc_map_reset_global(void);
void cnc_map_one_time(void);
void cnc_map_init_clear(void);
void cnc_map_alloc_cells(void);
void cnc_map_free_cells(void);
void cnc_map_init_cells(void);
void cnc_map_set_map_dimensions(int x, int y, int w, int h);
void cnc_map_sight_from(short cell, int range, HouseClass * house, bool incremental);
void cnc_map_shroud_from(short cell, int range, HouseClass * house);
void cnc_map_jam_from(short cell, int range, HouseClass * house);
void cnc_map_unjam_from(short cell, int range, HouseClass * house);
int cnc_map_in_radar(short cell);
void cnc_map_place_down(short cell, ObjectClass * object);
void cnc_map_pick_up(short cell, ObjectClass * object);
void cnc_map_overlap_down(short cell, ObjectClass * object);
void cnc_map_overlap_up(short cell, ObjectClass * object);
int32_t cnc_map_overpass(void);
int cnc_map_write_binary(Pipe * pipe);
int cnc_map_read_binary(Straw * straw);
void cnc_map_logic(void);
int cnc_map_cell_region(short cell);
int cnc_map_cell_threat(short cell, HousesType house);
int cnc_map_place_random_crate(void);
int cnc_map_remove_crate(short cell);
int cnc_map_validate(void);
ObjectClass * cnc_map_close_object(unsigned int coord);
int cnc_map_zone_reset(int method);
int cnc_map_zone_span(short cell, int zone, MZoneType check);
int cnc_map_nearby_location(short cell, SpeedType speed, int zone, MZoneType check, bool checkflagged, int locationmod);
int cnc_map_base_region(short cell, HousesType * house_out, ZoneType * zone_out);
int cnc_map_destroy_bridge_at(short cell);
void cnc_map_detach(int32_t target, bool all);
int cnc_map_intact_bridge_count(void);
int cnc_map_pick_random_location(void);
void cnc_map_shroud_the_map(HouseClass * house);
void cnc_map_set_rule(int gap_radius, int is_tgrowth, int is_tspread, int growth_rate);
void cnc_map_set_session(int type, int tiberium, int goodies);
int cnc_map_session_add_player(int house_type);
void cnc_map_session_clear_players(void);
void cnc_map_set_scen(int theater, int bridge_count, int is_bridge_changed);
void cnc_map_set_special(int is_ctf);
void cnc_map_set_player_ptr(HouseClass * house);
void cnc_map_set_frame(int32_t value);
void cnc_map_set_new_ini_format(int value);
void cnc_map_set_template(int type_id, int width, int height, int is_crate);
void cnc_map_set_overlay(int type_id, int is_crate);
int cnc_map_aircraft_add(AircraftClass * aircraft);
void cnc_map_aircraft_clear(void);
int cnc_map_layer_add(int layer, ObjectClass * object);
void cnc_map_layer_clear(void);
int cnc_map_trigger_add(TriggerClass * trigger);
void cnc_map_trigger_clear(void);
int cnc_map_trigger_count(void);
int cnc_map_aircraft_count(void);
int cnc_map_layer_count(int layer);
void cnc_map_set_house(HouseClass * house, int is_player_control, int is_active, int is_defeated,
	unsigned int center, int id, int is_human, int zone_result);
void cnc_map_set_house_threat(HouseClass * house, int region, int threat);
ObjectClass * cnc_map_new_object(void);
TechnoClass * cnc_map_new_techno(void);
AircraftClass * cnc_map_new_aircraft(void);
void cnc_map_object_set(ObjectClass * obj, int field, long long value);
void cnc_map_object_set_list(ObjectClass * obj, int which, int index, int value);
void cnc_map_techno_set_house(TechnoClass * techno, HouseClass * house);
long long cnc_map_object_get(ObjectClass * obj, int field);
CellClass * cnc_map_cell_ptr(short cell);
void cnc_map_cell_set(short cell, int field, long long value);
void cnc_map_cell_set_zone(short cell, int index, int value);
void cnc_map_cell_set_occupier(short cell, ObjectClass * obj);
void cnc_map_cell_set_overlapper(short cell, int index, ObjectClass * obj);
void cnc_map_cell_set_trigger(short cell, TriggerClass * trigger);
void cnc_map_cell_set_template_name(short cell, char const * name, unsigned long image_data);
int cnc_map_cell_snapshot(short cell, long long * out, int len);
int cnc_map_snapshot(long long * out, int len);
int cnc_map_crate_snapshot(int index, long long * out, int len);
void cnc_map_crate_set(int index, int field, long long value);
Pipe * cnc_map_new_pipe(void);
Straw * cnc_map_new_straw(void);
int cnc_map_pipe_len(Pipe * pipe);
int cnc_map_pipe_bytes(Pipe * pipe, unsigned char * out, int len);
void cnc_map_straw_load(Straw * straw, unsigned char const * data, int len);
int cnc_map_straw_pos(Straw * straw);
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
	cnc_map_stub_snapshot(b, 32);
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
	a[11] = Map.TiberiumGrowthExcess; a[12] = Map.TiberiumSpreadExcess;
	a[13] = Map.Crates[0].Cell; a[14] = Map.Crates[0].InitCount; a[15] = Map.Crates[0].CreateCount;
	cnc_map_snapshot(b, 16);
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
	memset(out, 0, 40 * sizeof(long long));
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
}

static void CheckCell(CELL cell)
{
	long long a[40], b[40];
	CppCellSnapshot(cell, a);
	cnc_map_cell_snapshot(cell, b, 40);
	for (int i = 0; i < 40; i++) {
		char name[40];
		snprintf(name, sizeof(name), "cell%d[%d]", (int)cell, i);
		Check(name, a[i], b[i]);
	}
}

static void CheckCells(const CELL * cells, int count)
{
	for (int i = 0; i < count; i++) CheckCell(cells[i]);
}

static void CheckCrates(void)
{
	for (int idx = 0; idx < 3; idx++) {
		long long b[8];
		cnc_map_crate_snapshot(idx, b, 8);
		long long a[8];
		a[0] = Map.Crates[idx].Cell; a[1] = Map.Crates[idx].InitCount;
		a[2] = Map.Crates[idx].CreateCount; a[3] = Map.Crates[idx].RemoveCount;
		a[4] = Map.Crates[idx].LastCreateCell; a[5] = Map.Crates[idx].ExpiredFlag ? 1 : 0;
		a[6] = Map.Crates[idx].CreateResult ? 1 : 0; a[7] = Map.Crates[idx].RemoveResult ? 1 : 0;
		for (int i = 0; i < 8; i++) {
			char name[40];
			snprintf(name, sizeof(name), "crate%d[%d]", idx, i);
			Check(name, a[i], b[i]);
		}
	}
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
	Map.PendingHouse = HOUSE_NONE;
	Map.CursorSize = 0;
	memset(Map.CursorShapeSave, 0, sizeof(Map.CursorShapeSave));
	Map.PendingObjectPtr = 0; Map.PendingObject = 0;
	for (int i = 0; i < 256; i++) Map.Crates[i] = CrateClass();
	Rule = RulesClass();
	Session = SessionClass();
	Scen = ScenarioClass();
	Special = SpecialClass();
	PlayerPtr = 0; Frame = 0; NewINIFormat = 3; Debug_Force_Crash = false;
	Aircraft.ActiveCount = 0;
	MapTriggers.ActiveCount = 0;
	for (int i = 0; i < LAYER_COUNT; i++) DisplayClass::Layer[i].Clear();
	memset(TemplateTable, 0, sizeof(TemplateTable));
	memset(OverlayTable, 0, sizeof(OverlayTable));
	// Rust side: run the same sequence the C++ side ran above
	// (stub reset, Free_Cells, One_Time, Init_Clear, Free_Cells, stub
	// reset) through the real Rust MapClass entry points, then
	// cnc_map_reset_global() for the manual field resets (Rule/Session/
	// Scen/Special/PlayerPtr/Frame/NewINIFormat/Debug_Force_Crash,
	// Aircraft/MapTriggers active counts, layer clears, template/overlay
	// tables, crate reconstruction, MapCell*/TotalValue/PendingHouse/
	// CursorSize zeroing, XSize/YSize/Size from One_Time).
	cnc_map_stub_reset();
	cnc_map_free_cells();
	cnc_map_one_time();
	cnc_map_init_clear();
	cnc_map_free_cells();
	cnc_map_stub_reset();
	cnc_map_reset_global();
	// Field-by-field equivalence assert: post-reset stub counters, map
	// fields and crates must be identical on both sides.
	CheckStub();
	CheckMap();
	CheckCrates();
}

static void SetupDims(int x, int y, int w, int h)
{
	Map.One_Time();
	Map.Set_Map_Dimensions(x, y, w, h);
	cnc_map_one_time();
	cnc_map_set_map_dimensions(x, y, w, h);
	stub_map_reset();
	cnc_map_stub_reset();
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
	cnc_map_set_house(cnc_map_house(idx), is_player, is_active, is_defeated, center, id, is_human, zone);
}

static CELL XY(int x, int y) { return XY_Cell(x, y); }

int main(void)
{
	// --- One_Time / Init_Clear -------------------------------------------
	CurrentStep = "one_time_init_clear";
	ResetAll();
	Map.One_Time();
	cnc_map_one_time();
	CheckStub();
	Map.Init_Clear();
	cnc_map_init_clear();
	CheckStub();
	CheckMap();
	CheckCrates();
	{
		CELL cells[] = {0, XY(64, 64), 16383};
		CheckCells(cells, 3);
	}

	// --- In_Radar / Cell_Region ------------------------------------------
	CurrentStep = "in_radar_region";
	ResetAll();
	SetupDims(10, 10, 20, 20);
	{
		CELL cells[] = {XY(0, 0), XY(9, 9), XY(10, 10), XY(29, 29), XY(30, 10), XY(10, 30), XY(127, 127), XY(15, 15)};
		for (unsigned i = 0; i < sizeof(cells) / sizeof(cells[0]); i++) {
			Check("in_radar", Map.In_Radar(cells[i]) ? 1 : 0, cnc_map_in_radar(cells[i]));
			Check("cell_region", Map.Cell_Region(cells[i]), cnc_map_cell_region(cells[i]));
		}
	}

	// --- Sight/Shroud/Jam/UnJam ------------------------------------------
	CurrentStep = "sight_shroud_jam";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	SetHouseBoth(2, 0, 1, 0, 1, 2, 0, ZONE_NONE);
	{
		HouseClass * h = stub_map_house(2);
		HouseClass * hr = cnc_map_house(2);
		int ranges[] = {0, 1, 2, 5, 10, 11};
		for (unsigned i = 0; i < 6; i++) {
			Map.Sight_From(XY(64, 64), ranges[i], h, false);
			cnc_map_sight_from(XY(64, 64), ranges[i], hr, false);
			CheckStub();
			Map.Sight_From(XY(64, 64), ranges[i], h, true);
			cnc_map_sight_from(XY(64, 64), ranges[i], hr, true);
			CheckStub();
			Map.Shroud_From(XY(64, 64), ranges[i], h);
			cnc_map_shroud_from(XY(64, 64), ranges[i], hr);
			CheckStub();
		}
		Rule.GapShroudRadius = 3;
		cnc_map_set_rule(3, 0, 0, 1);
		PlayerPtr = stub_map_house(1);
		SetHouseBoth(1, 1, 1, 0, 1, 1, 1, ZONE_NONE);
		cnc_map_set_player_ptr(cnc_map_house(1));
		int jranges[] = {0, 2, 3, 4};
		for (unsigned i = 0; i < 4; i++) {
			Map.Jam_From(XY(64, 64), jranges[i], h);
			cnc_map_jam_from(XY(64, 64), jranges[i], hr);
			CheckStub();
			Map.UnJam_From(XY(64, 64), jranges[i], h);
			cnc_map_unjam_from(XY(64, 64), jranges[i], hr);
			CheckStub();
		}
		// Player-control house: no Constrained_Look.
		Map.Jam_From(XY(64, 64), 2, stub_map_house(1));
		cnc_map_jam_from(XY(64, 64), 2, cnc_map_house(1));
		CheckStub();
		// Multiplayer branch.
		Session.Type = GAME_GLYPHX_MULTIPLAYER;
		cnc_map_set_session(GAME_GLYPHX_MULTIPLAYER, 0, 0);
		static NodeNameType node1, node2;
		node1.Player.ID = (HousesType)2;
		node2.Player.ID = (HousesType)1;
		Session.Players.Items[0] = &node1;
		Session.Players.Items[1] = &node2;
		Session.Players.ActiveCount = 2;
		SetHouseBoth(2, 0, 1, 0, 1, 2, 1, ZONE_NONE);
		SetHouseBoth(1, 1, 1, 0, 1, 1, 1, ZONE_NONE);
		cnc_map_session_clear_players();
		cnc_map_session_add_player(2);
		cnc_map_session_add_player(1);
		Map.Jam_From(XY(64, 64), 2, h);
		cnc_map_jam_from(XY(64, 64), 2, hr);
		CheckStub();
	}

	// --- Place/PickUp/Overlap --------------------------------------------
	CurrentStep = "place_pickup_overlap";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		ObjectClass * obj = new ObjectClass();
		obj->Id = 42;
		obj->TypeObj.IsFootprint = true;
		obj->Layer = LAYER_GROUND;
		obj->OccupyList[0] = 0; obj->OccupyList[1] = 1; obj->OccupyList[2] = 128; obj->OccupyList[3] = REFRESH_EOL;
		obj->OverlapList[0] = 0; obj->OverlapList[1] = -1; obj->OverlapList[2] = REFRESH_EOL;
		ObjectClass * robj = cnc_map_new_object();
		cnc_map_object_set(robj, 5, 42);
		cnc_map_object_set(robj, 13, 1);
		cnc_map_object_set(robj, 9, LAYER_GROUND);
		cnc_map_object_set_list(robj, 0, 0, 0);
		cnc_map_object_set_list(robj, 0, 1, 1);
		cnc_map_object_set_list(robj, 0, 2, 128);
		cnc_map_object_set_list(robj, 0, 3, REFRESH_EOL);
		cnc_map_object_set_list(robj, 1, 0, 0);
		cnc_map_object_set_list(robj, 1, 1, -1);
		cnc_map_object_set_list(robj, 1, 2, REFRESH_EOL);
		CELL center = XY(20, 20);
		Map.Place_Down(center, obj);
		cnc_map_place_down(center, robj);
		CELL touched[] = {center, (CELL)(center + 1), (CELL)(center + 128), (CELL)(center - 1)};
		CheckCells(touched, 4);
		Map.Pick_Up(center, obj);
		cnc_map_pick_up(center, robj);
		CheckCells(touched, 4);
		Map.Overlap_Down(center, obj);
		cnc_map_overlap_down(center, robj);
		CheckCells(touched, 4);
		Map.Overlap_Up(center, obj);
		cnc_map_overlap_up(center, robj);
		CheckCells(touched, 4);
		// Non-footprint object: no-op.
		ObjectClass * obj2 = new ObjectClass();
		obj2->Id = 43;
		ObjectClass * robj2 = cnc_map_new_object();
		cnc_map_object_set(robj2, 5, 43);
		Map.Place_Down(center, obj2);
		cnc_map_place_down(center, robj2);
		CheckCells(touched, 4);
		// Null object.
		Map.Place_Down(center, 0);
		cnc_map_place_down(center, 0);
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
				cnc_map_cell_set(c, 15, x * 100 + y);
			}
		}
		Check("overpass", Map.Overpass(), cnc_map_overpass());
		CELL touched[] = {XY(10, 10), XY(13, 12), XY(11, 11)};
		CheckCells(touched, 3);
	}

	// --- Write_Binary / Read_Binary ---------------------------------------
	CurrentStep = "binary_io";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		for (int i = 0; i < MAP_CELL_TOTAL; i++) {
			Map[(CELL)i].TType = (TemplateType)(i % 7);
			Map[(CELL)i].TIcon = (unsigned char)(i % 251);
			cnc_map_cell_set((CELL)i, 1, i % 7);
			cnc_map_cell_set((CELL)i, 2, i % 251);
		}
		Pipe * pipe = new Pipe();
		Pipe * rpipe = cnc_map_new_pipe();
		Check("write_total", Map.Write_Binary(*pipe), cnc_map_write_binary(rpipe));
		Check("pipe_len", pipe->Length, cnc_map_pipe_len(rpipe));
		{
			static unsigned char buf_a[65536], buf_b[65536];
			int n = pipe->Length;
			memcpy(buf_a, pipe->Buffer, n);
			cnc_map_pipe_bytes(rpipe, buf_b, n);
			long long ca = 0, cb = 0;
			for (int i = 0; i < n; i++) { ca = ca * 31 + buf_a[i]; cb = cb * 31 + buf_b[i]; }
			Check("pipe_checksum", ca, cb);
		}
		// Zero cells, read back (separate-pass format).
		for (int i = 0; i < MAP_CELL_TOTAL; i++) {
			Map[(CELL)i].TType = TEMPLATE_NONE; Map[(CELL)i].TIcon = 0; Map[(CELL)i].RecalcCount = 0;
			cnc_map_cell_set((CELL)i, 1, TEMPLATE_NONE);
			cnc_map_cell_set((CELL)i, 2, 0);
		}
		Straw straw;
		memcpy(straw.Buffer, pipe->Buffer, pipe->Length);
		straw.Length = pipe->Length; straw.Pos = 0;
		Straw * rstraw = cnc_map_new_straw();
		cnc_map_straw_load(rstraw, pipe->Buffer, pipe->Length);
		Check("read_ok", Map.Read_Binary(straw) ? 1 : 0, cnc_map_read_binary(rstraw));
		Check("straw_pos", straw.Pos, cnc_map_straw_pos(rstraw));
		CELL samples[] = {0, 1, 100, 797, 4096, 16383};
		CheckCells(samples, 6);
		// Interleaved format (NewINIFormat 1) with a fresh pipe write.
		NewINIFormat = 1;
		cnc_map_set_new_ini_format(1);
		Pipe * pipe2 = new Pipe();
		Pipe * rpipe2 = cnc_map_new_pipe();
		Map.Write_Binary(*pipe2);
		cnc_map_write_binary(rpipe2);
		Straw straw2;
		memcpy(straw2.Buffer, pipe2->Buffer, pipe2->Length);
		straw2.Length = pipe2->Length; straw2.Pos = 0;
		Straw * rstraw2 = cnc_map_new_straw();
		cnc_map_straw_load(rstraw2, pipe2->Buffer, pipe2->Length);
		// Note: Write_Binary always writes separate passes; Read_Binary
		// case 1 reads interleaved, so bytes will differ from the cells.
		// Both sides still consume identically: compare consumption.
		Map.Read_Binary(straw2);
		cnc_map_read_binary(rstraw2);
		Check("straw2_pos", straw2.Pos, cnc_map_straw_pos(rstraw2));
		CheckCells(samples, 6);
	}

	// --- Logic tiberium scan ------------------------------------------------
	CurrentStep = "logic";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		Rule.IsTGrowth = true; Rule.IsTSpread = true; Rule.GrowthRate = 1;
		cnc_map_set_rule(0, 1, 1, 1);
		for (int i = 0; i < 40; i++) {
			Map[(CELL)i].CanGrowFlag = 1;
			Map[(CELL)i].CanSpreadFlag = (i % 3 == 0) ? 1 : 0;
			cnc_map_cell_set((CELL)i, 13, 1);
			cnc_map_cell_set((CELL)i, 14, (i % 3 == 0) ? 1 : 0);
		}
		int seq[64];
		for (int i = 0; i < 64; i++) seq[i] = (i * 7) % 11;
		stub_map_set_random(seq, 64);
		cnc_map_stub_set_random(seq, 64);
		for (int call = 0; call < 4; call++) {
			Map.Logic();
			cnc_map_logic();
			CheckMap();
			CELL samples[] = {0, 1, 2, 3, 5, 10, 39};
			CheckCells(samples, 7);
			long long a[32], b[32];
			stub_map_snapshot(a, 32); cnc_map_stub_snapshot(b, 32);
			Check("logic_random_index", a[25], b[25]);
		}
	}

	// --- Place_Random_Crate / Remove_Crate ----------------------------------
	CurrentStep = "crates";
	ResetAll();
	SetupDims(5, 5, 10, 10);
	{
		for (int i = 0; i < 256; i++) {
			Map.Crates[i].CreateResult = true;
			cnc_map_crate_set(i, 2, 1);
		}
		int seq[8] = {2, 3, 0, 0, 0, 0, 0, 0};
		stub_map_set_random(seq, 8);
		cnc_map_stub_set_random(seq, 8);
		Check("place_crate", Map.Place_Random_Crate() ? 1 : 0, cnc_map_place_random_crate());
		CheckCrates();
		CELL cell = XY(7, 8);
		Map[cell].Overlay = OVERLAY_WOOD_CRATE;
		Map[cell].OverlayData = 9;
		OverlayTable[(int)OVERLAY_WOOD_CRATE + 1].IsCrate = true;
		cnc_map_cell_set(cell, 3, OVERLAY_WOOD_CRATE);
		cnc_map_cell_set(cell, 4, 9);
		cnc_map_set_overlay(OVERLAY_WOOD_CRATE, 1);
		Check("remove_crate_overlay", Map.Remove_Crate(cell) ? 1 : 0, cnc_map_remove_crate(cell));
		CELL touched[] = {cell};
		CheckCells(touched, 1);
		Check("remove_crate_none", Map.Remove_Crate(XY(6, 6)) ? 1 : 0, cnc_map_remove_crate(XY(6, 6)));
	}

	// --- Validate ------------------------------------------------------------
	CurrentStep = "validate";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		Check("validate_ok", Map.Validate(), cnc_map_validate());
		TemplateTable[5].Width = 2; TemplateTable[5].Height = 2;
		cnc_map_set_template(5, 2, 2, 0);
		Map[(CELL)100].TType = (TemplateType)5; Map[(CELL)100].TIcon = 1;
		cnc_map_cell_set(100, 1, 5); cnc_map_cell_set(100, 2, 1);
		Check("validate_icon_ok", Map.Validate(), cnc_map_validate());
		Map[(CELL)100].TIcon = 4;
		cnc_map_cell_set(100, 2, 4);
		Check("validate_icon_bad", Map.Validate(), cnc_map_validate());
		Map[(CELL)100].TIcon = 1;
		cnc_map_cell_set(100, 2, 1);
		Map[(CELL)101].Overlay = (OverlayType)OVERLAY_COUNT;
		cnc_map_cell_set(101, 3, OVERLAY_COUNT);
		Check("validate_overlay_bad", Map.Validate(), cnc_map_validate());
	}

	// --- Close_Object ---------------------------------------------------------
	CurrentStep = "close_object";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		CELL cell = XY(20, 20);
		COORDINATE coord = Cell_Coord(cell);
		ObjectClass * near_obj = new ObjectClass();
		near_obj->Id = 10; near_obj->IsTechnoFlag = true; near_obj->CenterCoord = coord; near_obj->Rtti = RTTI_UNIT;
		ObjectClass * far_obj = new ObjectClass();
		far_obj->Id = 11; far_obj->IsTechnoFlag = false; far_obj->CenterCoord = coord + 0x10000; far_obj->Rtti = RTTI_UNIT;
		near_obj->Next = far_obj;
		Map[cell].OccupierPtr = near_obj;
		ObjectClass * rnear = cnc_map_new_object();
		cnc_map_object_set(rnear, 5, 10);
		cnc_map_object_set(rnear, 6, 1);
		cnc_map_object_set(rnear, 8, coord);
		cnc_map_object_set(rnear, 7, RTTI_UNIT);
		ObjectClass * rfar = cnc_map_new_object();
		cnc_map_object_set(rfar, 5, 11);
		cnc_map_object_set(rfar, 8, coord + 0x10000);
		cnc_map_object_set(rfar, 7, RTTI_UNIT);
		cnc_map_object_set(rnear, 0, (long long)(uintptr_t)rfar);
		cnc_map_cell_set_occupier(cell, rnear);
		Check("close_near", ObjId(Map.Close_Object(coord)), ObjId(cnc_map_close_object(coord)));
		// Cloaked techno is skipped; the non-techno behind it wins.
		near_obj->CloakedFlag = true;
		cnc_map_object_set(rnear, 12, 1);
		Check("close_cloaked", ObjId(Map.Close_Object(coord)), ObjId(cnc_map_close_object(coord)));
		// Aircraft in the air layer.
		near_obj->CloakedFlag = false;
		cnc_map_object_set(rnear, 12, 0);
		AircraftClass * ac = new AircraftClass();
		ac->Id = 12; ac->Layer = LAYER_AIR; ac->CenterCoord = coord; ac->Height = 0; ac->IsTechnoFlag = true;
		AircraftClass * rac = cnc_map_new_aircraft();
		cnc_map_object_set((ObjectClass *)rac, 5, 12);
		cnc_map_object_set((ObjectClass *)rac, 9, LAYER_AIR);
		cnc_map_object_set((ObjectClass *)rac, 8, coord);
		cnc_map_object_set((ObjectClass *)rac, 4, 0);
		cnc_map_object_set((ObjectClass *)rac, 6, 1);
		Aircraft.Add(ac);
		cnc_map_aircraft_add(rac);
		Check("close_aircraft", ObjId(Map.Close_Object(coord)), ObjId(cnc_map_close_object(coord)));
		Check("aircraft_count", Aircraft.Count(), cnc_map_aircraft_count());
	}

	// --- Zone_Reset / Zone_Span -----------------------------------------------
	CurrentStep = "zones";
	ResetAll();
	SetupDims(10, 10, 5, 5);
	{
		Check("zone_reset_ret", Map.Zone_Reset(MZONEF_NORMAL) ? 1 : 0, cnc_map_zone_reset(MZONEF_NORMAL));
		long long za = 0, zb = 0;
		for (int y = 10; y < 15; y++) {
			for (int x = 10; x < 15; x++) {
				CELL c = XY(x, y);
				za = za * 31 + Map[c].Zones[MZONE_NORMAL];
				long long snap[40];
				cnc_map_cell_snapshot(c, snap, 40);
				zb = zb * 31 + snap[34 + MZONE_NORMAL];
			}
		}
		Check("zone_grid_checksum", za, zb);
		Check("zone_span_filled", Map.Zone_Span(XY(11, 11), 7, MZONE_NORMAL), cnc_map_zone_span(XY(11, 11), 7, MZONE_NORMAL));
		CELL touched[] = {XY(10, 10), XY(12, 12), XY(14, 14), XY(9, 10)};
		CheckCells(touched, 4);
		// Blocked cell splits the span.
		ResetAll();
		SetupDims(10, 10, 5, 5);
		Map[XY(12, 12)].ClearToMove = 0;
		cnc_map_cell_set(XY(12, 12), 12, 0);
		Map.Zone_Reset(MZONEF_ALL);
		cnc_map_zone_reset(MZONEF_ALL);
		CELL touched2[] = {XY(12, 12), XY(11, 12), XY(13, 12), XY(12, 11)};
		CheckCells(touched2, 4);
	}

	// --- Nearby_Location --------------------------------------------------------
	CurrentStep = "nearby";
	ResetAll();
	SetupDims(10, 10, 20, 20);
	Frame = 0;
	cnc_map_set_frame(0);
	{
		CELL center = XY(15, 15);
		Check("nearby_center", Map.Nearby_Location(center, SPEED_TRACK, -1, MZONE_NORMAL, false, 0),
			cnc_map_nearby_location(center, SPEED_TRACK, -1, MZONE_NORMAL, false, 0));
		Map[center].ClearToMove = 0;
		cnc_map_cell_set(center, 12, 0);
		Check("nearby_ring", Map.Nearby_Location(center, SPEED_TRACK, -1, MZONE_NORMAL, false, 0),
			cnc_map_nearby_location(center, SPEED_TRACK, -1, MZONE_NORMAL, false, 0));
		Map[XY(14, 14)].IsFlagged = true;
		cnc_map_cell_set(XY(14, 14), 11, 1);
		Check("nearby_flagged", Map.Nearby_Location(center, SPEED_TRACK, -1, MZONE_NORMAL, true, 0),
			cnc_map_nearby_location(center, SPEED_TRACK, -1, MZONE_NORMAL, true, 0));
	}

	// --- Base_Region / Cell_Threat -----------------------------------------------
	CurrentStep = "base_region_threat";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		SetHouseBoth(3, 0, 1, 0, 12345, 3, 0, ZONE_NORTH);
		HousesType house_out = HOUSE_NONE;
		ZoneType zone_out = ZONE_NONE;
		HousesType rhouse_out = HOUSE_NONE;
		ZoneType rzone_out = ZONE_NONE;
		int got = Map.Base_Region(XY(20, 20), house_out, zone_out) ? 1 : 0;
		int rgot = cnc_map_base_region(XY(20, 20), &rhouse_out, &rzone_out);
		Check("base_region_ret", got, rgot);
		Check("base_region_house", house_out, rhouse_out);
		Check("base_region_zone", zone_out, rzone_out);
		// Threat: region value wins; visible fallback gives 1.
		CELL cell = XY(20, 20);
		int region = Map.Cell_Region(cell);
		stub_map_house(3)->Regions[region].Threat = 7;
		cnc_map_set_house_threat(cnc_map_house(3), region, 7);
		Check("threat_value", Map.Cell_Threat(cell, (HousesType)3), cnc_map_cell_threat(cell, (HousesType)3));
		stub_map_house(3)->Regions[region].Threat = 0;
		cnc_map_set_house_threat(cnc_map_house(3), region, 0);
		Map[cell].Set_Visible((HousesType)3, true);
		cnc_map_cell_set(cell, 17, (long long)(1u << ((int)HOUSE_ENGLAND + 1)));
		Check("threat_visible", Map.Cell_Threat(cell, (HousesType)3), cnc_map_cell_threat(cell, (HousesType)3));
	}

	// --- Destroy_Bridge_At ----------------------------------------------------------
	CurrentStep = "destroy_bridge";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		TemplateTable[TEMPLATE_BRIDGE1H].Width = 2; TemplateTable[TEMPLATE_BRIDGE1H].Height = 1;
		TemplateTable[TEMPLATE_BRIDGE1D].Width = 2; TemplateTable[TEMPLATE_BRIDGE1D].Height = 1;
		cnc_map_set_template(TEMPLATE_BRIDGE1H, 2, 1, 0);
		cnc_map_set_template(TEMPLATE_BRIDGE1D, 2, 1, 0);
		CELL cell = XY(20, 20);
		Map[cell].TType = TEMPLATE_BRIDGE1H; Map[cell].TIcon = 0;
		Map[(CELL)(cell + 1)].TType = TEMPLATE_BRIDGE1H; Map[(CELL)(cell + 1)].TIcon = 1;
		cnc_map_cell_set(cell, 1, TEMPLATE_BRIDGE1H); cnc_map_cell_set(cell, 2, 0);
		cnc_map_cell_set((CELL)(cell + 1), 1, TEMPLATE_BRIDGE1H); cnc_map_cell_set((CELL)(cell + 1), 2, 1);
		strcpy(Map[cell].TemplateName, "bridge1d");
		Map[cell].TemplateNameSet = 1;
		strcpy(Map[(CELL)(cell + 1)].TemplateName, "bridge1d");
		Map[(CELL)(cell + 1)].TemplateNameSet = 1;
		cnc_map_cell_set_template_name(cell, "bridge1d", 0);
		cnc_map_cell_set_template_name((CELL)(cell + 1), "bridge1d", 0);
		TechnoClass * victim = new TechnoClass();
		victim->Id = 77; victim->IsTechnoFlag = true; victim->Strength = 50;
		Map[cell].OccupierPtr = victim;
		TechnoClass * rvictim = cnc_map_new_techno();
		cnc_map_object_set((ObjectClass *)rvictim, 5, 77);
		cnc_map_object_set((ObjectClass *)rvictim, 6, 1);
		cnc_map_object_set((ObjectClass *)rvictim, 3, 50);
		cnc_map_cell_set_occupier(cell, rvictim);
		Scen.BridgeCount = 3;
		cnc_map_set_scen(THEATER_NONE, 3, 0);
		Check("bridge_destroyed", Map.Destroy_Bridge_At(cell) ? 1 : 0, cnc_map_destroy_bridge_at(cell));
		CheckStub();
		Check("bridge_count", Scen.BridgeCount, 2);
		Check("victim_damage", victim->DamageTaken, cnc_map_object_get((ObjectClass *)rvictim, 17));
		CELL touched[] = {cell, (CELL)(cell + 1)};
		CheckCells(touched, 2);
		// Multi-part bridge piece: only the template update fires.
		ResetAll();
		SetupDims(0, 0, 128, 128);
		TemplateTable[TEMPLATE_BRIDGE_1A].Width = 1; TemplateTable[TEMPLATE_BRIDGE_1A].Height = 1;
		TemplateTable[TEMPLATE_BRIDGE_1B].Width = 1; TemplateTable[TEMPLATE_BRIDGE_1B].Height = 1;
		cnc_map_set_template(TEMPLATE_BRIDGE_1A, 1, 1, 0);
		cnc_map_set_template(TEMPLATE_BRIDGE_1B, 1, 1, 0);
		CELL cell2 = XY(30, 30);
		Map[cell2].TType = TEMPLATE_BRIDGE_1A; Map[cell2].TIcon = 0;
		cnc_map_cell_set(cell2, 1, TEMPLATE_BRIDGE_1A); cnc_map_cell_set(cell2, 2, 0);
		Check("bridge_1a_ret", Map.Destroy_Bridge_At(cell2) ? 1 : 0, cnc_map_destroy_bridge_at(cell2));
		CheckStub();
		// Non-bridge and CTF-guarded cells are no-ops.
		Check("bridge_none_ret", Map.Destroy_Bridge_At(XY(31, 31)) ? 1 : 0, cnc_map_destroy_bridge_at(XY(31, 31)));
		CheckStub();
		Special.IsCaptureTheFlag = true;
		cnc_map_set_special(1);
		Check("bridge_ctf_ret", Map.Destroy_Bridge_At(cell2) ? 1 : 0, cnc_map_destroy_bridge_at(cell2));
		CheckStub();
	}

	// --- Detach ---------------------------------------------------------------------
	CurrentStep = "detach";
	ResetAll();
	SetupDims(0, 0, 128, 128);
	{
		stub_map_trigger(7)->Id = 7;
		cnc_map_trigger_set_id(7, 7);
		stub_map_trigger(8)->Id = 8;
		cnc_map_trigger_set_id(8, 8);
		MapTriggers.Add(stub_map_trigger(7));
		MapTriggers.Add(stub_map_trigger(8));
		cnc_map_trigger_add(cnc_map_trigger_ptr(7));
		cnc_map_trigger_add(cnc_map_trigger_ptr(8));
		Map[(CELL)100].Trigger = stub_map_trigger(7);
		Map[(CELL)200].Trigger = stub_map_trigger(7);
		Map[(CELL)300].Trigger = stub_map_trigger(8);
		cnc_map_cell_set_trigger(100, cnc_map_trigger_ptr(7));
		cnc_map_cell_set_trigger(200, cnc_map_trigger_ptr(7));
		cnc_map_cell_set_trigger(300, cnc_map_trigger_ptr(8));
		stub_map_set_target_trigger(1);
		cnc_map_stub_set_target_trigger(1);
		Map.Detach((TARGET)7, true);
		cnc_map_detach(7, true);
		Check("trigger_count", MapTriggers.Count(), cnc_map_trigger_count());
		CELL touched[] = {100, 200, 300};
		CheckCells(touched, 3);
		stub_map_set_target_trigger(0);
		cnc_map_stub_set_target_trigger(0);
		Map.Detach((TARGET)8, true);
		cnc_map_detach(8, true);
		Check("trigger_count2", MapTriggers.Count(), cnc_map_trigger_count());
		CheckCells(touched, 3);
	}

	// --- Intact_Bridge_Count / Pick_Random_Location -----------------------------------
	CurrentStep = "bridge_count_random";
	ResetAll();
	SetupDims(4, 6, 10, 10);
	{
		Map[(CELL)10].TType = TEMPLATE_BRIDGE1; Map[(CELL)10].TIcon = 6;
		Map[(CELL)11].TType = TEMPLATE_BRIDGE1H; Map[(CELL)11].TIcon = 6;
		Map[(CELL)12].TType = TEMPLATE_BRIDGE_1A; Map[(CELL)12].TIcon = 5;
		Map[(CELL)13].TType = TEMPLATE_BRIDGE2; Map[(CELL)13].TIcon = 6;
		cnc_map_cell_set(10, 1, TEMPLATE_BRIDGE1); cnc_map_cell_set(10, 2, 6);
		cnc_map_cell_set(11, 1, TEMPLATE_BRIDGE1H); cnc_map_cell_set(11, 2, 6);
		cnc_map_cell_set(12, 1, TEMPLATE_BRIDGE_1A); cnc_map_cell_set(12, 2, 5);
		cnc_map_cell_set(13, 1, TEMPLATE_BRIDGE2); cnc_map_cell_set(13, 2, 6);
		Check("intact_bridges", Map.Intact_Bridge_Count(), cnc_map_intact_bridge_count());
		int seq[4] = {3, 4, 0, 0};
		stub_map_set_random(seq, 4);
		cnc_map_stub_set_random(seq, 4);
		Check("pick_random", Map.Pick_Random_Location(), cnc_map_pick_random_location());
	}

	// --- Shroud_The_Map ------------------------------------------------------------------
	CurrentStep = "shroud_the_map";
	ResetAll();
	SetupDims(10, 10, 3, 3);
	{
		SetHouseBoth(4, 1, 1, 0, 1, 4, 0, ZONE_NONE);
		HouseClass * h = stub_map_house(4);
		CELL inside = XY(11, 11);
		CELL outside = XY(50, 50);
		Map[inside].Set_Mapped(h, true);
		Map[outside].Set_Mapped(h, true);
		Map[outside].Set_Visible(h, true);
		unsigned int bit = 1u << 4;
		cnc_map_cell_set(inside, 16, bit);
		cnc_map_cell_set(outside, 16, bit);
		cnc_map_cell_set(outside, 17, bit);
		TechnoClass * watcher = new TechnoClass();
		watcher->Id = 55; watcher->IsTechnoFlag = true; watcher->House = h;
		DisplayClass::Layer[LAYER_GROUND].Add(watcher);
		TechnoClass * rwatcher = cnc_map_new_techno();
		cnc_map_object_set((ObjectClass *)rwatcher, 5, 55);
		cnc_map_object_set((ObjectClass *)rwatcher, 6, 1);
		cnc_map_techno_set_house(rwatcher, cnc_map_house(4));
		cnc_map_layer_add(LAYER_GROUND, (ObjectClass *)rwatcher);
		Map.Shroud_The_Map(h);
		cnc_map_shroud_the_map(cnc_map_house(4));
		CheckStub();
		CELL touched[] = {inside, outside};
		CheckCells(touched, 2);
		Check("watcher_look", watcher->LookCount, cnc_map_object_get((ObjectClass *)rwatcher, 19));
	}

	printf("map_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
