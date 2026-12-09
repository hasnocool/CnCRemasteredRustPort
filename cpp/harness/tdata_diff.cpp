// Differential harness for the Red Alert terrain-type table.
//
// `REDALERT/TDATA.CPP` owns the thirty-five static entries, the fixed heap
// `Init_Heap` copy-constructs them onto, `operator new`/`delete`,
// `As_Reference`, `Init`, `From_Name`, the two creation routines, the two
// offset lists and `Coord_Fixup`. The C++ side is the shipped source over its
// shipped declaration plus the flattened closure in
// `tdatastub.h`/`tdatastub.cpp`; the Rust side is `rust/cnc_tdata`. Both are
// driven through the same cases and every field is compared, along with the
// `_makepath` name token, the radar-icon request and the two creation records.
//
// Every value is also checked against a pinned literal read off
// `TDATA.CPP:74-916`, `TYPE.H:44-267` and `:1534-1612`, so a changed shipped
// default fails even if both sides change together.
//
// Build/run:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/tdata \
//     cpp/harness/tdata_diff.cpp cpp/extracted/tdata/tdata.cpp \
//     cpp/extracted/tdata/tdatastub.cpp \
//     rust/target/release/libcnc_tdata.a -lpthread -ldl -lm \
//     -o /tmp/cnc_tdata_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "tdata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_tdata_as_reference(signed char type);
signed char cnc_tdata_from_name(char const *name);
size_t cnc_tdata_snapshot(void const *terrain, int64_t *out, size_t length);
size_t cnc_tdata_occupy_list(void const *terrain, int32_t *out, size_t length);
size_t cnc_tdata_overlap_list(void const *terrain, int32_t *out, size_t length);
void cnc_tdata_init_heap(void);
int cnc_tdata_heap_count(void);
void *cnc_tdata_heap_ptr(int index);
void cnc_tdata_init(signed char theater);
void cnc_tdata_one_time(void);
void cnc_tdata_set_last_theater(signed char theater);
signed char cnc_tdata_last_theater(void);
bool cnc_tdata_create_and_place(void const *terrain, int16_t cell, signed char house);
void *cnc_tdata_create_one_of(void const *terrain, void *house);
uint32_t cnc_tdata_coord_fixup(void const *terrain, uint32_t coord);
void cnc_tdata_reset_radar(void);
int cnc_tdata_radar_calls(void);
int cnc_tdata_radar_field(int index, int field);
void cnc_tdata_reset_create(void);
int cnc_tdata_create_calls(void);
int64_t cnc_tdata_create_field(int index, int field);
void *cnc_tdata_construct(signed char terrain, int theater, uint32_t centerbase,
	bool is_immune, bool is_water, char const *ininame, int fullname,
	short const *occupy, short const *overlap);
void cnc_tdata_destroy(void *terrain);
char const *cnc_tdata_ini_name(void const *terrain);
size_t cnc_tdata_size(void);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long c, long long r, char const *what)
{
	checks++;
	if (c != r) {
		std::printf("FAIL %s: C++ %lld vs Rust %lld\n", what, c, r);
		failures++;
	}
}

void check_true(bool ok, char const *what)
{
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

void check_pinned(long long got, long long want, char const *what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: got %lld, the shipped value is %lld\n",
			what, got, want);
		failures++;
	}
}

// `TYPE.H:44-267` + `:1534-1612`, the observable values in shipped
// declaration order. `GraphicName` is not written by the constructor and is
// left out.
const int SNAPSHOT_LEN = 20;

void cpp_snapshot(TerrainTypeClass const *terrain, int64_t out[SNAPSHOT_LEN])
{
	out[0] = terrain->RTTI;
	out[1] = terrain->ID;
	out[2] = terrain->FullName;
	out[3] = terrain->IsCrushable;
	out[4] = terrain->IsStealthy;
	out[5] = terrain->IsSelectable;
	out[6] = terrain->IsLegalTarget;
	out[7] = terrain->IsInsignificant;
	out[8] = terrain->IsImmune;
	out[9] = terrain->IsSentient;
	out[10] = terrain->IsFootprint;
	out[11] = terrain->Armor;
	out[12] = terrain->MaxStrength;
	out[13] = (int64_t)(uintptr_t)terrain->ImageData;
	out[14] = (int64_t)(uintptr_t)terrain->DimensionData;
	out[15] = (int64_t)(uintptr_t)terrain->RadarIcon;
	out[16] = terrain->Type;
	out[17] = terrain->CenterBase;
	out[18] = terrain->Theater;
	out[19] = terrain->IsWaterBased;
}

bool rust_snapshot(void const *terrain, int64_t out[SNAPSHOT_LEN])
{
	return cnc_tdata_snapshot(terrain, out, SNAPSHOT_LEN)
		== (size_t)SNAPSHOT_LEN;
}

void compare(int64_t const *cpp, int64_t const *rust, char const *what)
{
	for (int index = 0; index < SNAPSHOT_LEN; index++) {
		checks++;
		if (cpp[index] != rust[index]) {
			std::printf("FAIL %s[%d]: C++ %lld vs Rust %lld\n",
				what, index, (long long)cpp[index],
				(long long)rust[index]);
			failures++;
		}
	}
}

// `TDATA.CPP:590-640`: the `Init_Heap` order.
char const *const NAMES[35] = {
	"T01", "T02", "T03", "T05", "T06",
	"T07", "T08", "T10", "T11", "T12",
	"T13", "T14", "T15", "T16", "T17",
	"TC01", "TC02", "TC03", "TC04", "TC05",
	"ICE01", "ICE02", "ICE03", "ICE04", "ICE05",
	"BOXES01", "BOXES02", "BOXES03", "BOXES04", "BOXES05",
	"BOXES06", "BOXES07", "BOXES08", "BOXES09", "MINE",
};

// `TDATA.CPP:74-480`: the shipped entry values in the snapshot's order.
int64_t const ROWS[35][20] = {
	{25, 0, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 0, 28639349, 3, 0},
	{25, 1, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 1, 30736501, 3, 0},
	{25, 2, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 2, 31457408, 3, 0},
	{25, 3, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 3, 28639392, 3, 0},
	{25, 4, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 4, 25886891, 3, 0},
	{25, 5, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 5, 28639392, 3, 0},
	{25, 6, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 6, 15401109, 3, 0},
	{25, 7, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 7, 30081291, 3, 0},
	{25, 8, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 8, 30736629, 3, 0},
	{25, 9, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 9, 25165973, 3, 0},
	{25, 10, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 10, 27984075, 3, 0},
	{25, 11, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 11, 27984075, 3, 0},
	{25, 12, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 12, 27984075, 3, 0},
	{25, 13, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 13, 25165963, 3, 0},
	{25, 14, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 14, 30736576, 3, 0},
	{25, 15, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 15, 28639531, 3, 0},
	{25, 16, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 16, 28639637, 3, 0},
	{25, 17, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 17, 24445280, 3, 0},
	{25, 18, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 18, 34275797, 3, 0},
	{25, 19, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 19, 40567307, 3, 0},
	{25, 20, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 20, 16777472, 2, 1},
	{25, 21, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 21, 16777344, 2, 1},
	{25, 22, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 22, 8388864, 2, 1},
	{25, 23, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 23, 8388736, 2, 1},
	{25, 24, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 24, 8388736, 2, 1},
	{25, 25, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 25, 16777344, 4, 0},
	{25, 26, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 26, 16777344, 4, 0},
	{25, 27, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 27, 16777344, 4, 0},
	{25, 28, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 28, 16777344, 4, 0},
	{25, 29, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 29, 16777344, 4, 0},
	{25, 30, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 30, 16777344, 4, 0},
	{25, 31, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 31, 16777344, 4, 0},
	{25, 32, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 32, 16777344, 4, 0},
	{25, 33, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 33, 16777344, 4, 0},
	{25, 34, 505, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 34, 16777344, 3, 0},
};

// `TDATA.CPP:670-704`: the `TEM` suffix token of `<IniName>TEM`.
int64_t const TOKENS[35] = {
	2999442923, 1286697769, 1733603637, 1122661239, 1100634741,
	1305620849, 3058747335, 4143090729, 1982061357, 3158025871,
	3582751075, 1886757645, 398340097, 3323300547, 2158162679,
	242798295, 1927436525, 459807329, 3390093551, 3814818755,
	0, 0, 0, 0, 0,
	0, 0, 0, 0, 0,
	0, 0, 0, 0, 157858781,
};

void copy_cpp_list(short const *list, int32_t *out, int *length)
{
	int index = 0;
	while (list[index] != REFRESH_EOL) {
		out[index] = list[index];
		index++;
	}
	*length = index;
}

} // namespace

int main()
{
	// The enumerations and the shipped layout.
	check_pinned(TERRAIN_NONE, -1, "TERRAIN_NONE");
	check_pinned(TERRAIN_TREE1, 0, "TERRAIN_TREE1");
	check_pinned(TERRAIN_CLUMP1, 15, "TERRAIN_CLUMP1");
	check_pinned(TERRAIN_ICE01, 20, "TERRAIN_ICE01");
	check_pinned(TERRAIN_BOXES01, 25, "TERRAIN_BOXES01");
	check_pinned(TERRAIN_MINE, 34, "TERRAIN_MINE");
	check_pinned(TERRAIN_COUNT, 35, "TERRAIN_COUNT");
	check_pinned(THEATER_TEMPERATE, 0, "THEATER_TEMPERATE");
	check_pinned(THEATER_SNOW, 1, "THEATER_SNOW");
	check_pinned(THEATER_INTERIOR, 2, "THEATER_INTERIOR");
	check_pinned(THEATER_COUNT, 3, "THEATER_COUNT");
	check_pinned(ARMOR_NONE, 0, "ARMOR_NONE");
	check_pinned(ARMOR_WOOD, 1, "ARMOR_WOOD");
	check_pinned(ARMOR_STEEL, 3, "ARMOR_STEEL");
	check_pinned(RTTI_TERRAINTYPE, 25, "RTTI_TERRAINTYPE");
	check_pinned((long long)sizeof(TerrainTypeClass), 352, "shipped size");

	TerrainTypeClass::Init_Heap();
	cnc_tdata_init_heap();
	check_eq(TerrainTypes.Count(), cnc_tdata_heap_count(), "heap count");
	check_pinned(TerrainTypes.Count(), 35, "shipped heap count");

	// Every table entry, before `Init` writes `ImageData`.
	for (int index = 0; index < 35; index++) {
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference((TerrainType)index);
		void const *rust = cnc_tdata_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");
		check_true(TerrainTypes.Ptr(index) == cpp, "shipped heap slot");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");

		for (int slot = 0; slot < SNAPSHOT_LEN; slot++) {
			if (slot == 13) continue;
			check_pinned(cpp_values[slot], ROWS[index][slot], "pinned entry");
			check_pinned(rust_values[slot], ROWS[index][slot],
				"Rust pinned entry");
		}
		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0, "shipped name");
		check_true(std::strcmp(cnc_tdata_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
	}

	// `Init` loads the theater tokens; both sides record the same request.
	LastTheater = THEATER_NONE;
	TerrainTypeClass::Init(THEATER_TEMPERATE);
	cnc_tdata_set_last_theater(THEATER_NONE);
	cnc_tdata_reset_radar();
	cnc_tdata_init(THEATER_TEMPERATE);
	check_eq(TdataRadarCalls, cnc_tdata_radar_calls(), "radar calls");
	check_pinned(TdataRadarCalls, 21, "shipped radar calls");
	check_eq(TdataRadarShape[0], cnc_tdata_radar_field(0, 0), "radar shape");
	check_eq(TdataRadarNum[0], cnc_tdata_radar_field(0, 1), "radar num");
	check_eq(TdataRadarFrames[0], cnc_tdata_radar_field(0, 2), "radar frames");
	check_eq(TdataRadarZoom[0], cnc_tdata_radar_field(0, 3), "radar zoom");
	for (int index = 0; index < 35; index++) {
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference((TerrainType)index);
		void const *rust = cnc_tdata_as_reference((signed char)index);
		int64_t rust_values[SNAPSHOT_LEN];
		rust_snapshot(rust, rust_values);
		check_pinned((long long)(uintptr_t)cpp->ImageData, TOKENS[index],
			"shipped token");
		check_eq(rust_values[13], TOKENS[index], "Rust token");
		check_pinned((long long)(uintptr_t)cpp->RadarIcon, 0,
			"shipped radar icon is null");
		check_eq(rust_values[15], 0, "Rust radar icon is null");
	}

	// `Init` is gated by `LastTheater`.
	LastTheater = THEATER_TEMPERATE;
	TdataRadarCalls = 0;
	TerrainTypeClass::Init(THEATER_TEMPERATE);
	cnc_tdata_set_last_theater(THEATER_TEMPERATE);
	cnc_tdata_reset_radar();
	cnc_tdata_init(THEATER_TEMPERATE);
	check_eq(TdataRadarCalls, cnc_tdata_radar_calls(), "gated radar calls");
	check_pinned(TdataRadarCalls, 0, "shipped gated radar calls");
	check_eq(cnc_tdata_last_theater(), THEATER_TEMPERATE, "last theater");

	// `From_Name`: case-insensitive, `TERRAIN_NONE` on a miss.
	check_eq(TerrainTypeClass::From_Name("t01"), 0, "From_Name t01");
	check_eq(cnc_tdata_from_name("t01"), 0, "Rust From_Name t01");
	check_eq(TerrainTypeClass::From_Name("MINE"), 34, "From_Name MINE");
	check_eq(cnc_tdata_from_name("MINE"), 34, "Rust From_Name MINE");
	check_eq(TerrainTypeClass::From_Name("nope"), -1, "From_Name miss");
	check_eq(cnc_tdata_from_name("nope"), -1, "Rust From_Name miss");
	check_eq(TerrainTypeClass::From_Name(0), -1, "From_Name null");
	check_eq(cnc_tdata_from_name(0), -1, "Rust From_Name null");

	// The two offset lists of every entry.
	for (int index = 0; index < 35; index++) {
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference((TerrainType)index);
		void const *rust = cnc_tdata_as_reference((signed char)index);
		int32_t cpp_list[16];
		int32_t rust_list[16];
		int cpp_length = 0;
		copy_cpp_list(cpp->Occupy_List(false), cpp_list, &cpp_length);
		int rust_length = (int)cnc_tdata_occupy_list(rust, rust_list, 16);
		check_eq(cpp_length, rust_length, "occupy length");
		for (int slot = 0; slot < cpp_length; slot++) {
			check_eq(cpp_list[slot], rust_list[slot], "occupy offset");
		}
		copy_cpp_list(cpp->Overlap_List(), cpp_list, &cpp_length);
		rust_length = (int)cnc_tdata_overlap_list(rust, rust_list, 16);
		check_eq(cpp_length, rust_length, "overlap length");
		for (int slot = 0; slot < cpp_length; slot++) {
			check_eq(cpp_list[slot], rust_list[slot], "overlap offset");
		}
	}

	// `Coord_Fixup` keeps the shipped byte pairs.
	{
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference(TERRAIN_TREE1);
		void const *rust = cnc_tdata_as_reference(TERRAIN_TREE1);
		check_eq(cpp->Coord_Fixup(0x12345678), 0x12005600, "Coord_Fixup");
		check_eq(cnc_tdata_coord_fixup(rust, 0x12345678), 0x12005600,
			"Rust Coord_Fixup");
		check_eq(cpp->Coord_Fixup(0xFF00FF00), 0xFF00FF00, "Coord_Fixup mask");
		check_eq(cnc_tdata_coord_fixup(rust, 0xFF00FF00), 0xFF00FF00,
			"Rust Coord_Fixup mask");
	}

	// The two creation routines.
	TdataCreateCalls = 0;
	cnc_tdata_reset_create();
	{
		ObjectClass *one = TerrainTypeClass::As_Reference(TERRAIN_TREE2).Create_One_Of(0);
		void *rust = cnc_tdata_create_one_of(
			cnc_tdata_as_reference(TERRAIN_TREE2), 0);
		check_true(one != 0, "Create_One_Of is null");
		check_true(rust != 0, "Rust Create_One_Of is null");
		check_eq(TdataCreateCalls, cnc_tdata_create_calls(), "create calls");
		check_eq(TdataCreateType[0], cnc_tdata_create_field(0, 0), "create type");
		check_eq(TdataCreateCell[0], cnc_tdata_create_field(0, 1), "create cell");
		check_pinned(TdataCreateType[0], 1, "shipped create type");
		check_pinned(TdataCreateCell[0], -1, "shipped create cell");
	}
	{
		bool placed = TerrainTypeClass::As_Reference(TERRAIN_MINE)
			.Create_And_Place((CELL)0x0081, HOUSE_NONE);
		bool rust = cnc_tdata_create_and_place(
			cnc_tdata_as_reference(TERRAIN_MINE), 0x0081, HOUSE_NONE);
		check_true(placed, "Create_And_Place failed");
		check_true(rust, "Rust Create_And_Place failed");
		check_eq(TdataCreateType[1], cnc_tdata_create_field(1, 0), "place type");
		check_eq(TdataCreateCell[1], cnc_tdata_create_field(1, 1), "place cell");
		check_pinned(TdataCreateType[1], 34, "shipped place type");
		check_pinned(TdataCreateCell[1], 0x0081, "shipped place cell");
	}

	// The heap's `operator new`/`delete` round trip.
	{
		int before = TerrainTypes.Count();
		TerrainTypeClass *cpp = new TerrainTypeClass(
			TerrainTypeClass::As_Reference(TERRAIN_TREE1));
		int during = TerrainTypes.Count();
		check_true(cpp != 0, "operator new returned null");
		check_eq(during, before + 1, "operator new heap count");
		check_true(TerrainTypes.Ptr(before) == cpp, "operator new heap slot");
		check_eq(cnc_tdata_heap_count(), before, "Rust heap count");
		int64_t cpp_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_pinned(cpp_values[16], 0, "copied type");
		check_pinned(cpp_values[17], 28639349, "copied centerbase");
		delete cpp;
		check_pinned(TerrainTypes.Count(), before, "operator delete heap count");
	}

	// A fresh construction: the shipped constructor writes every argument.
	{
		short occupy[2] = {64, REFRESH_EOL};
		short overlap[3] = {0, 65, REFRESH_EOL};
		TerrainTypeClass cpp(TERRAIN_TREE1, THEATERF_INTERIOR, XYP_COORD(3,4),
			true, true, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", 7, occupy, overlap);
		void *rust = cnc_tdata_construct(TERRAIN_TREE1, THEATERF_INTERIOR,
			XYP_COORD(3,4), true, true, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", 7,
			occupy, overlap);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(&cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust fresh snapshot");
		compare(cpp_values, rust_values, "fresh field");
		check_pinned(cpp_values[2], 7, "fresh fullname");
		check_pinned(cpp_values[16], 0, "fresh type");
		check_pinned(cpp_values[17], 2818080, "fresh centerbase");
		check_pinned(cpp_values[18], THEATERF_INTERIOR, "fresh theater");
		check_true(std::strcmp(cpp.IniName, "ABCDEFGHIJKLMNOPQRSTUVW") == 0,
			"fresh name truncation");
		check_true(std::strcmp(cnc_tdata_ini_name(rust), "ABCDEFGHIJKLMNOPQRSTUVW") == 0,
			"Rust fresh name truncation");
		cnc_tdata_destroy(rust);
	}

	TerrainTypeClass::One_Time();
	cnc_tdata_one_time();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
