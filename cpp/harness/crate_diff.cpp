// Differential test: `CrateClass` from REDALERT/CRATE.CPP vs the cpp2rust
// translation.
//
// The C++ side is the shipped four bodies over the de-virtualised closure in
// `cpp/extracted/crate/`; the Rust side is `rust/cnc_crate`. Both are driven
// with the same map, rules, frame clock and random seed, and the observations
// are compared field by field.
//
// What is worth pinning, read off the shipped function:
//
//   * the overlay numbering the crate chooses between -- WOOD 21, STEEL 22,
//     WATER 24, NONE -1 -- and the locomotion numbering it searches with --
//     TRACK 1, FLOAT 4;
//   * the regen interval `Random_Pick(CrateTime * 450, CrateTime * 1800)`
//     (`TICKS_PER_MINUTE` 900), and its exact value for a fixed seed;
//   * `Create_Crate` clears the tracked crate first, records the cell only when
//     `Put_Crate` answered true, and starts the timer;
//   * `Put_Crate` saves, clears and restores `ScenarioInit`, relocates through
//     `Pick_Random_Location`/`Nearby_Location` when the first cell is blocked,
//     and places a water crate only for a `SPEED_FLOAT`-clear cell;
//   * `Get_Crate` clears only the three crate overlays, zeroes `OverlayData`,
//     requests the redraw, and `Remove_It` then invalidates the record;
//   * `Is_Expired` is `Is_Valid() && Timer == 0`, so it goes true on the frame
//     the countdown reaches zero and not before.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstdint>

#define private public
#include "crate.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_crate_new(void);
void cnc_crate_destroy(void *crate_);
void cnc_crate_init(void *crate_);
int cnc_crate_create(void *crate_, short cell);
int cnc_crate_remove_it(void *crate_);
int cnc_crate_is_here(const void *crate_, short cell);
int cnc_crate_is_expired(const void *crate_);
int cnc_crate_is_valid(const void *crate_);
int cnc_crate_cell(const void *crate_);
unsigned cnc_crate_timer_value(const void *crate_);
unsigned cnc_crate_timer_delay(const void *crate_);
int cnc_crate_timer_started(const void *crate_);

void cnc_crate_set_seed(unsigned seed);
unsigned cnc_crate_get_seed(void);
void cnc_crate_set_frame(int value);
int cnc_crate_get_frame(void);
void cnc_crate_set_scenario_init(int value);
int cnc_crate_get_scenario_init(void);
void cnc_crate_set_rule(int crate_time, int water_num, int water_den);
int cnc_crate_get_crate_time(void);
int cnc_crate_get_water_chance(void);
void cnc_crate_map_reset(void);
void cnc_crate_map_configure(int x, int y, int width, int height);
void cnc_crate_map_set_cell(short cell, int overlay, int overlay_data,
                            int clear_foot, int clear_float);
int cnc_crate_map_get_overlay(short cell);
int cnc_crate_map_get_overlay_data(short cell);
int cnc_crate_map_get_clear_foot(short cell);
int cnc_crate_map_get_clear_float(short cell);
int cnc_crate_map_get_redraw(short cell);
int cnc_crate_map_pick_calls(void);
int cnc_crate_map_nearby_calls(void);
short cnc_crate_xy_cell(int x, int y);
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

} // namespace

// ---------------------------------------------------------------------------
// The world both halves are driven against.
// ---------------------------------------------------------------------------

static void cpp_world(uint32_t seed, int crate_time, int water_num,
                      int water_den, int scenario, int frame_value)
{
	RandomSeed = seed;
	ScenarioInit = scenario;
	Frame = frame_value;

	Rule.CrateTime = fixed(crate_time);
	Rule.WaterCrateChance = fixed(water_num, water_den);

	Map.MapCellX = 0;
	Map.MapCellY = 0;
	Map.MapCellWidth = MAP_CELL_W;
	Map.MapCellHeight = MAP_CELL_H;
	Map.PickRandomCalls = 0;
	Map.NearbyCalls = 0;

	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		Map.Cells[i].Overlay = OVERLAY_NONE;
		Map.Cells[i].OverlayData = 0;
		Map.Cells[i].Smudge = 0;
		Map.Cells[i].IsFlagged = 0;
		Map.Cells[i].ClearFoot = 1;
		Map.Cells[i].ClearFloat = 1;
		Map.Cells[i].RedrawCount = 0;
	}
}

static void rust_world(uint32_t seed, int crate_time, int water_num,
                       int water_den, int scenario, int frame_value)
{
	cnc_crate_set_seed(seed);
	cnc_crate_set_scenario_init(scenario);
	cnc_crate_set_frame(frame_value);
	cnc_crate_set_rule(crate_time, water_num, water_den);
	cnc_crate_map_reset();
	cnc_crate_map_configure(0, 0, MAP_CELL_W, MAP_CELL_H);
}

static void world(uint32_t seed, int crate_time, int water_num,
                  int water_den, int scenario, int frame_value)
{
	cnc_crate_set_frame(frame_value);
	cnc_crate_set_scenario_init(scenario);
	cpp_world(seed, crate_time, water_num, water_den, scenario, frame_value);
	rust_world(seed, crate_time, water_num, water_den, scenario, frame_value);
	check_same(cnc_crate_get_seed(), (long long)RandomSeed, "seed agrees");
	check_same(cnc_crate_get_frame(), Frame, "frame agrees");
	check_same(cnc_crate_get_scenario_init(), ScenarioInit,
	           "scenario init agrees");
	check_same(cnc_crate_get_crate_time(), (long long)(unsigned)Rule.CrateTime,
	           "crate time agrees");
	check_same(cnc_crate_get_water_chance(),
	           (long long)(unsigned)Rule.WaterCrateChance,
	           "water chance agrees");
}

static void set_frame_both(int value)
{
	Frame = value;
	cnc_crate_set_frame(value);
}

static void set_cell_both(CELL cell, OverlayType overlay, int overlay_data,
                          bool clear_foot, bool clear_float)
{
	CellClass &slot = Map[cell];
	slot.Overlay = overlay;
	slot.OverlayData = (unsigned char)overlay_data;
	slot.ClearFoot = clear_foot ? 1 : 0;
	slot.ClearFloat = clear_float ? 1 : 0;
	slot.RedrawCount = 0;

	cnc_crate_map_set_cell(cell, (int)overlay, overlay_data,
	                       clear_foot ? 1 : 0, clear_float ? 1 : 0);
}

static void set_all_clear_both(bool clear_foot, bool clear_float)
{
	for (int i = 0; i < MAP_CELL_TOTAL; i++) {
		CELL cell = (CELL)i;
		CellClass &slot = Map.Cells[i];
		slot.Overlay = OVERLAY_NONE;
		slot.OverlayData = 0;
		slot.ClearFoot = clear_foot ? 1 : 0;
		slot.ClearFloat = clear_float ? 1 : 0;
		slot.RedrawCount = 0;
		cnc_crate_map_set_cell(cell, (int)OVERLAY_NONE, 0,
		                       clear_foot ? 1 : 0, clear_float ? 1 : 0);
	}
}

// ---------------------------------------------------------------------------
// The two sides.
// ---------------------------------------------------------------------------

struct Pair {
	CrateClass cpp;
	void *rust;

	Pair()
	{
		rust = cnc_crate_new();
	}

	~Pair()
	{
		cnc_crate_destroy(rust);
	}
};

struct Snapshot {
	long long valid;
	long long expired;
	long long cell;
	long long timer_value;
	long long timer_delay;
	long long timer_started;
};

static Snapshot cpp_snapshot(const CrateClass &crate)
{
	Snapshot s;
	s.valid = crate.Is_Valid();
	s.expired = crate.Is_Expired();
	s.cell = crate.Cell;
	s.timer_value = (unsigned long)crate.Timer;
	s.timer_delay = crate.Timer.DelayTime;
	s.timer_started = crate.Timer.Is_Active();
	return s;
}

static Snapshot rust_snapshot(const void *crate)
{
	Snapshot s;
	s.valid = cnc_crate_is_valid(crate);
	s.expired = cnc_crate_is_expired(crate);
	s.cell = cnc_crate_cell(crate);
	s.timer_value = cnc_crate_timer_value(crate);
	s.timer_delay = cnc_crate_timer_delay(crate);
	s.timer_started = cnc_crate_timer_started(crate);
	return s;
}

static void check_snapshot(const Snapshot &cpp, const Snapshot &rust,
                           const char *what)
{
	char label[160];
	std::snprintf(label, sizeof(label), "%s: valid", what);
	check_same(cpp.valid, rust.valid, label);
	std::snprintf(label, sizeof(label), "%s: expired", what);
	check_same(cpp.expired, rust.expired, label);
	std::snprintf(label, sizeof(label), "%s: cell", what);
	check_same(cpp.cell, rust.cell, label);
	std::snprintf(label, sizeof(label), "%s: timer value", what);
	check_same(cpp.timer_value, rust.timer_value, label);
	std::snprintf(label, sizeof(label), "%s: timer delay", what);
	check_same(cpp.timer_delay, rust.timer_delay, label);
	std::snprintf(label, sizeof(label), "%s: timer started", what);
	check_same(cpp.timer_started, rust.timer_started, label);
}

static void check_cell(CELL cell, const char *what)
{
	CellClass &slot = Map[cell];
	char label[160];
	std::snprintf(label, sizeof(label), "%s: overlay", what);
	check_same((long long)slot.Overlay, cnc_crate_map_get_overlay(cell), label);
	std::snprintf(label, sizeof(label), "%s: overlay data", what);
	check_same(slot.OverlayData, cnc_crate_map_get_overlay_data(cell), label);
	std::snprintf(label, sizeof(label), "%s: clear foot", what);
	check_same(slot.ClearFoot, cnc_crate_map_get_clear_foot(cell), label);
	std::snprintf(label, sizeof(label), "%s: clear float", what);
	check_same(slot.ClearFloat, cnc_crate_map_get_clear_float(cell), label);
	std::snprintf(label, sizeof(label), "%s: redraw count", what);
	check_same(slot.RedrawCount, cnc_crate_map_get_redraw(cell), label);
}

static void check_map_counters(const char *what)
{
	char label[160];
	std::snprintf(label, sizeof(label), "%s: pick calls", what);
	check_same(Map.PickRandomCalls, cnc_crate_map_pick_calls(), label);
	std::snprintf(label, sizeof(label), "%s: nearby calls", what);
	check_same(Map.NearbyCalls, cnc_crate_map_nearby_calls(), label);
}

int main(void)
{
	const CELL CELL_A = 645;      // XY_Cell(5, 5)
	const CELL CELL_B = 1290;     // XY_Cell(10, 10)
	const CELL CELL_C = 2580;     // XY_Cell(20, 20)
	const CELL CELL_FAR = 12900;  // XY_Cell(100, 100)

	std::printf("==> the shipped constants\n");
	{
		case_index++;
		check_eq(21, (int)OVERLAY_WOOD_CRATE, "OVERLAY_WOOD_CRATE is 21");
		check_eq(22, (int)OVERLAY_STEEL_CRATE, "OVERLAY_STEEL_CRATE is 22");
		check_eq(24, (int)OVERLAY_WATER_CRATE, "OVERLAY_WATER_CRATE is 24");
		check_eq(-1, (int)OVERLAY_NONE, "OVERLAY_NONE is -1");
		check_eq(1, (int)SPEED_TRACK, "SPEED_TRACK is 1");
		check_eq(4, (int)SPEED_FLOAT, "SPEED_FLOAT is 4");
		check_eq(900, TICKS_PER_MINUTE, "TICKS_PER_MINUTE is 900");
		check_eq(128, MAP_CELL_W, "the map is 128 cells wide");
		check_eq(128, MAP_CELL_H, "the map is 128 cells high");
		check_eq(645, XY_Cell(5, 5), "a cell packs the two 7-bit coordinates");
	}

	std::printf("==> a fresh crate is invalid and its timer is stopped\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		Pair p;
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "fresh crate");
		check_eq(0, cpp.valid, "a fresh crate tracks no cell");
		check_eq(-1, cpp.cell, "the fresh cell is -1");
		check_eq(0, cpp.timer_delay, "the fresh timer is zero");
		check_eq(0, cpp.timer_started, "the fresh timer is stopped");

		p.cpp.Init();
		cnc_crate_init(p.rust);
		cpp = cpp_snapshot(p.cpp);
		rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "after Init");
		check_eq(0, cpp.valid, "Init leaves no tracked cell");
		check_eq(0, cpp.timer_started, "Init stops the timer");
	}

	std::printf("==> create a wood crate: the interval is CrateTime * [450,1800]\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_A, OVERLAY_NONE, 0, true, false);
		Pair p;
		int cpp_ret = p.cpp.Create_Crate(CELL_A);
		int rust_ret = cnc_crate_create(p.rust, CELL_A);
		check_same(cpp_ret, rust_ret, "create return agrees");
		check_eq(1, cpp_ret, "the clear cell takes a crate");
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "wood crate");
		check_eq(1, cpp.valid, "the crate is valid");
		check_eq(CELL_A, cpp.cell, "the cell is recorded");
		check_eq(0, cpp.expired, "a fresh crate has not expired");
		check_eq(1, cpp.timer_started, "the timer started");
		// Read off the shipped LCG with seed 12345 and the shipped interval.
		check_eq(9275, cpp.timer_delay, "the seeded interval is 9275 ticks");
		check_eq(1, (long long)Map[CELL_A].Overlay == (long long)OVERLAY_WOOD_CRATE,
		         "the wood crate is marked down");
		check_eq(1, Map[CELL_A].RedrawCount, "the mark-down requests one redraw");
		check_cell(CELL_A, "wood cell");
		check_map_counters("wood crate");
	}

	std::printf("==> create a water crate on a float-clear cell\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_A, OVERLAY_NONE, 0, false, true);
		Pair p;
		int cpp_ret = p.cpp.Create_Crate(CELL_A);
		int rust_ret = cnc_crate_create(p.rust, CELL_A);
		check_same(cpp_ret, rust_ret, "water create return agrees");
		check_eq(1, cpp_ret, "the float-clear cell takes a water crate");
		check_snapshot(cpp_snapshot(p.cpp), rust_snapshot(p.rust), "water crate");
		check_eq(24, (int)Map[CELL_A].Overlay, "the water crate is 24");
		check_cell(CELL_A, "water cell");
	}

	std::printf("==> remove the crate: overlay cleared, redraw requested\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_A, OVERLAY_NONE, 0, true, false);
		Pair p;
		p.cpp.Create_Crate(CELL_A);
		cnc_crate_create(p.rust, CELL_A);
		int cpp_ret = p.cpp.Remove_It();
		int rust_ret = cnc_crate_remove_it(p.rust);
		check_same(cpp_ret, rust_ret, "remove return agrees");
		check_eq(1, cpp_ret, "the tracked crate is removed");
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "after remove");
		check_eq(-1, cpp.cell, "the cell is invalidated");
		check_eq(0, cpp.timer_started, "the timer is stopped");
		check_eq(1, (int)Map[CELL_A].Overlay == (int)OVERLAY_NONE,
		         "the overlay is cleared");
		check_eq(0, Map[CELL_A].OverlayData, "OverlayData is zeroed");
		check_eq(2, Map[CELL_A].RedrawCount, "the mark-down and the clear redrew");
		check_cell(CELL_A, "cleared cell");
	}

	std::printf("==> remove an invalid crate answers false and touches nothing\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		Pair p;
		int cpp_ret = p.cpp.Remove_It();
		int rust_ret = cnc_crate_remove_it(p.rust);
		check_same(cpp_ret, rust_ret, "invalid remove return agrees");
		check_eq(0, cpp_ret, "there is nothing to remove");
		check_snapshot(cpp_snapshot(p.cpp), rust_snapshot(p.rust),
		               "invalid remove");
	}

	std::printf("==> Get_Crate clears a steel crate too\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_A, OVERLAY_NONE, 0, true, false);
		Pair p;
		p.cpp.Create_Crate(CELL_A);
		cnc_crate_create(p.rust, CELL_A);
		set_cell_both(CELL_A, OVERLAY_STEEL_CRATE, 7, true, false);
		int cpp_ret = p.cpp.Remove_It();
		int rust_ret = cnc_crate_remove_it(p.rust);
		check_same(cpp_ret, rust_ret, "steel remove return agrees");
		check_eq(1, cpp_ret, "the steel crate is removed");
		check_eq(1, (int)Map[CELL_A].Overlay == (int)OVERLAY_NONE,
		         "the steel overlay is cleared");
		check_cell(CELL_A, "steel cell");
		check_snapshot(cpp_snapshot(p.cpp), rust_snapshot(p.rust),
		               "after steel remove");
	}

	std::printf("==> a blocked cell relocates through the shipped loop\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_A, OVERLAY_SANDBAG_WALL, 0, false, false);
		Pair p;
		int cpp_ret = p.cpp.Create_Crate(CELL_A);
		int rust_ret = cnc_crate_create(p.rust, CELL_A);
		check_same(cpp_ret, rust_ret, "relocated create return agrees");
		check_eq(1, cpp_ret, "the blocked cell still yields a crate");
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "relocated crate");
		check_same(Map.PickRandomCalls, cnc_crate_map_pick_calls(),
		           "one random relocation");
		check_same(Map.NearbyCalls, cnc_crate_map_nearby_calls(),
		           "one nearby search");
		check_eq(1, Map.PickRandomCalls, "the loop ran once");
		check_eq(Map.PickRandomCalls, Map.NearbyCalls,
		         "every relocation searches nearby");
		check_eq(1, cpp.valid, "the relocated crate is valid");
		check_eq(1, (int)Map[CELL_A].Overlay == (int)OVERLAY_SANDBAG_WALL,
		         "the blocked cell keeps its overlay");
		check_eq(0, Map[CELL_A].RedrawCount, "the blocked cell is not redrawn");
		check_eq(1, cpp.cell != CELL_A, "the relocation does not stay put");
		check_eq(24, (int)Map[cpp.cell].Overlay, "the relocation lands a water crate");
		check_cell(cpp.cell, "relocated cell");
	}

	std::printf("==> the water chance picks the float search, zero picks track\n");
	{
		const CELL FLOAT_CELL = 1290;  // XY_Cell(10, 10)
		const CELL TRACK_CELL = 2580;  // XY_Cell(20, 20)

		case_index++;
		world(12345, 10, 1, 1, 0, 0);   // WaterCrateChance 100%
		set_all_clear_both(false, false);
		set_cell_both(CELL_A, OVERLAY_SANDBAG_WALL, 0, false, false);
		set_cell_both(FLOAT_CELL, OVERLAY_NONE, 0, false, true);
		set_cell_both(TRACK_CELL, OVERLAY_NONE, 0, true, false);
		Pair p;
		int cpp_ret = p.cpp.Create_Crate(CELL_A);
		int rust_ret = cnc_crate_create(p.rust, CELL_A);
		check_same(cpp_ret, rust_ret, "float branch return agrees");
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "float branch");
		check_eq(FLOAT_CELL, cpp.cell, "100% water chance lands the float cell");
		check_eq(24, (int)Map[FLOAT_CELL].Overlay, "the float cell gets a water crate");
		check_cell(FLOAT_CELL, "float branch cell");
		check_map_counters("float branch");

		case_index++;
		world(12345, 10, 0, 1, 0, 0);   // WaterCrateChance 0%
		set_all_clear_both(false, false);
		set_cell_both(CELL_A, OVERLAY_SANDBAG_WALL, 0, false, false);
		set_cell_both(FLOAT_CELL, OVERLAY_NONE, 0, false, true);
		set_cell_both(TRACK_CELL, OVERLAY_NONE, 0, true, false);
		Pair q;
		cpp_ret = q.cpp.Create_Crate(CELL_A);
		rust_ret = cnc_crate_create(q.rust, CELL_A);
		check_same(cpp_ret, rust_ret, "track branch return agrees");
		cpp = cpp_snapshot(q.cpp);
		rust = rust_snapshot(q.rust);
		check_snapshot(cpp, rust, "track branch");
		check_eq(TRACK_CELL, cpp.cell, "0% water chance lands the track cell");
		check_eq(21, (int)Map[TRACK_CELL].Overlay, "the track cell gets a wood crate");
		check_cell(TRACK_CELL, "track branch cell");
		check_map_counters("track branch");
	}

	std::printf("==> the countdown expires exactly on its last tick\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_A, OVERLAY_NONE, 0, true, false);
		Pair p;
		p.cpp.Create_Crate(CELL_A);
		cnc_crate_create(p.rust, CELL_A);
		long long delay = (unsigned long)p.cpp.Timer;
		check_eq(9275, delay, "the swept countdown is the seeded 9275");

		for (long long frame_value = 0; frame_value <= delay + 1; frame_value++) {
			set_frame_both((int)frame_value);
			Snapshot cpp = cpp_snapshot(p.cpp);
			Snapshot rust = rust_snapshot(p.rust);
			check_same(cpp.timer_value, rust.timer_value,
			           "the countdown remainder agrees");
			check_same(cpp.expired, rust.expired,
			           "the expiry predicate agrees");
			long long want_value = delay - frame_value;
			if (want_value < 0) want_value = 0;
			check_eq(want_value, cpp.timer_value,
			         "the remainder is DelayTime minus the frame delta");
			check_eq(frame_value >= delay ? 1 : 0, cpp.expired,
			         "expiry turns on at the zero tick");
		}
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "expired crate");
	}

	std::printf("==> a cell outside the radar window is refused\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		Map.MapCellWidth = 10;
		Map.MapCellHeight = 10;
		cnc_crate_map_configure(0, 0, 10, 10);
		Pair p;
		int cpp_ret = p.cpp.Create_Crate(CELL_FAR);
		int rust_ret = cnc_crate_create(p.rust, CELL_FAR);
		check_same(cpp_ret, rust_ret, "out-of-radar return agrees");
		check_eq(0, cpp_ret, "a cell outside the window is refused");
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "out-of-radar create");
		check_eq(0, cpp.valid, "no crate is tracked");
		check_eq(0, cpp.timer_started, "the timer is not armed");
		check_cell(CELL_FAR, "out-of-radar cell");
	}

	std::printf("==> ScenarioInit is cleared for the placement and restored\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 1, 0);
		set_cell_both(CELL_A, OVERLAY_NONE, 0, true, false);
		Pair p;
		int cpp_ret = p.cpp.Create_Crate(CELL_A);
		int rust_ret = cnc_crate_create(p.rust, CELL_A);
		check_same(cpp_ret, rust_ret, "scenario create return agrees");
		check_eq(1, cpp_ret, "the placement succeeds");
		check_same(1, ScenarioInit, "the shipped flag is restored");
		check_same(cnc_crate_get_scenario_init(), ScenarioInit,
		           "the Rust flag is restored");
		check_snapshot(cpp_snapshot(p.cpp), rust_snapshot(p.rust),
		               "scenario create");
	}

	std::printf("==> creating again removes the old crate first\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_B, OVERLAY_NONE, 0, true, false);
		set_cell_both(CELL_C, OVERLAY_NONE, 0, true, false);
		Pair p;
		p.cpp.Create_Crate(CELL_B);
		cnc_crate_create(p.rust, CELL_B);
		int cpp_ret = p.cpp.Create_Crate(CELL_C);
		int rust_ret = cnc_crate_create(p.rust, CELL_C);
		check_same(cpp_ret, rust_ret, "replace return agrees");
		check_eq(1, cpp_ret, "the replacement succeeds");
		Snapshot cpp = cpp_snapshot(p.cpp);
		Snapshot rust = rust_snapshot(p.rust);
		check_snapshot(cpp, rust, "replaced crate");
		check_eq(CELL_C, cpp.cell, "the new cell is tracked");
		check_eq(1, (int)Map[CELL_B].Overlay == (int)OVERLAY_NONE,
		         "the old overlay is cleared");
		check_eq(2, Map[CELL_B].RedrawCount, "the old cell drew down and cleared");
		check_eq(21, (int)Map[CELL_C].Overlay, "the new wood crate is marked down");
		check_cell(CELL_B, "old cell");
		check_cell(CELL_C, "new cell");
	}

	std::printf("==> Is_Here matches only the tracked cell\n");
	{
		case_index++;
		world(12345, 10, 1, 5, 0, 0);
		set_cell_both(CELL_A, OVERLAY_NONE, 0, true, false);
		Pair p;
		p.cpp.Create_Crate(CELL_A);
		cnc_crate_create(p.rust, CELL_A);
		check_same(p.cpp.Is_Here(CELL_A), cnc_crate_is_here(p.rust, CELL_A),
		           "Is_Here on the tracked cell agrees");
		check_same(p.cpp.Is_Here(CELL_B), cnc_crate_is_here(p.rust, CELL_B),
		           "Is_Here on another cell agrees");
		check_eq(1, p.cpp.Is_Here(CELL_A), "the tracked cell answers true");
		check_eq(0, p.cpp.Is_Here(CELL_B), "another cell answers false");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
