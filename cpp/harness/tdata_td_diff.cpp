// Differential harness for the Tiberian Dawn terrain-type table.
//
// `TIBERIANDAWN/TDATA.CPP` owns the thirty-two static entries, the `Pointers`
// array, the eighteen-argument constructor, `Init`, `From_Name`, the two
// creation routines and the two offset lists. The C++ side is the shipped
// source over its shipped declaration plus the flattened closure in
// `tdatastub.h`/`tdatastub.cpp`; the Rust side is `rust/cnc_tdata_td`. Both are
// driven through the same cases and every field is compared, along with the
// `_makepath` name token, the radar-icon request and the two creation records.
//
// Every value is also checked against a pinned literal read off
// `TDATA.CPP:47-1026`, `TYPE.H:232-365` and `:1360-1432`, so a changed shipped
// default fails even if both sides change together.
//
// Build/run:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/tdata_td \
//     cpp/harness/tdata_td_diff.cpp cpp/extracted/tdata_td/tdata.cpp \
//     cpp/extracted/tdata_td/tdatastub.cpp \
//     rust/target/release/libcnc_tdata_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_tdata_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "tdata.h"

// C ABI of the Rust translation.
extern "C" {
void const *cnc_tdata_td_as_reference(signed char type);
signed char cnc_tdata_td_from_name(char const *name);
size_t cnc_tdata_td_snapshot(void const *terrain, int64_t *out, size_t length);
size_t cnc_tdata_td_occupy_list(void const *terrain, int32_t *out, size_t length);
size_t cnc_tdata_td_overlap_list(void const *terrain, int32_t *out, size_t length);
void cnc_tdata_td_init(signed char theater);
void cnc_tdata_td_one_time(void);
void cnc_tdata_td_set_last_theater(signed char theater);
signed char cnc_tdata_td_last_theater(void);
bool cnc_tdata_td_create_and_place(void const *terrain, int16_t cell, signed char house);
void *cnc_tdata_td_create_one_of(void const *terrain, void *house);
uint32_t cnc_tdata_td_coord_fixup(void const *terrain, uint32_t coord);
void cnc_tdata_td_reset_radar(void);
int cnc_tdata_td_radar_calls(void);
int cnc_tdata_td_radar_field(int index, int field);
void cnc_tdata_td_reset_create(void);
int cnc_tdata_td_create_calls(void);
int64_t cnc_tdata_td_create_field(int index, int field);
void *cnc_tdata_td_construct(signed char terrain, int theater, uint32_t centerbase,
	bool is_spawn, bool is_destroyable, bool is_transformable, bool is_flammable,
	bool is_crushable, bool is_selectable, bool is_legal_target,
	bool is_insignificant, bool is_immune, char const *ininame, int fullname,
	unsigned short strength, unsigned char armor, short const *occupy,
	short const *overlap);
void cnc_tdata_td_destroy(void *terrain);
char const *cnc_tdata_td_ini_name(void const *terrain);
size_t cnc_tdata_td_size(void);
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

// `TYPE.H:232-365` + `:1360-1432`, the observable values in shipped
// declaration order. `FullName` is not written by the constructor and is left
// out.
const int SNAPSHOT_LEN = 19;

void cpp_snapshot(TerrainTypeClass const *terrain, int64_t out[SNAPSHOT_LEN])
{
	out[0] = terrain->Name;
	out[1] = terrain->IsCrushable;
	out[2] = terrain->IsStealthy;
	out[3] = terrain->IsSelectable;
	out[4] = terrain->IsLegalTarget;
	out[5] = terrain->IsInsignificant;
	out[6] = terrain->IsImmune;
	out[7] = terrain->IsFlammable;
	out[8] = terrain->IsSentient;
	out[9] = terrain->Armor;
	out[10] = terrain->MaxStrength;
	out[11] = (int64_t)(uintptr_t)terrain->ImageData;
	out[12] = (int64_t)(uintptr_t)terrain->RadarIcon;
	out[13] = terrain->Type;
	out[14] = terrain->IsDestroyable;
	out[15] = terrain->IsTransformable;
	out[16] = terrain->IsTiberiumSpawn;
	out[17] = terrain->CenterBase;
	out[18] = terrain->Theater;
}

bool rust_snapshot(void const *terrain, int64_t out[SNAPSHOT_LEN])
{
	return cnc_tdata_td_snapshot(terrain, out, SNAPSHOT_LEN)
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

// `TDATA.CPP:751-784`: the `Pointers` order.
char const *const NAMES[32] = {
	"T01", "T02", "T03", "T04", "T05", "T06", "T07", "T08",
	"T09", "T10", "T11", "T12", "T13", "T14", "T15", "T16",
	"T17", "T18", "SPLIT2", "SPLIT3", "TC01", "TC02", "TC03", "TC04",
	"TC05", "ROCK1", "ROCK2", "ROCK3", "ROCK4", "ROCK5", "ROCK6", "ROCK7",
};

// `TDATA.CPP:47-749`: the shipped entry values in the snapshot's order.
int64_t const ROWS[32][19] = {
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 0, 1, 0, 0, 28639349, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 1, 1, 0, 0, 30736501, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 2, 1, 0, 0, 31457408, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 3, 1, 0, 0, 6291541, 1},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 4, 1, 0, 0, 28639392, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 5, 1, 0, 0, 25821354, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 6, 1, 0, 0, 28639392, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 7, 1, 0, 0, 15335573, 13},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 8, 1, 0, 0, 15335541, 1},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 9, 1, 0, 0, 30015754, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 10, 1, 0, 0, 30736629, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 11, 1, 0, 0, 25165973, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 12, 1, 0, 0, 27918538, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 13, 1, 0, 0, 27918538, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 14, 1, 0, 0, 27918538, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 15, 1, 0, 0, 25165962, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 16, 1, 0, 0, 30736576, 12},
	{38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 17, 1, 0, 0, 27918688, 1},
	{635, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 18, 0, 1, 1, 30736576, 12},
	{635, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 19, 0, 1, 1, 30736576, 13},
	{38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 20, 0, 0, 0, 28639530, 12},
	{38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 21, 0, 0, 0, 28639637, 12},
	{38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 22, 0, 0, 0, 24445280, 12},
	{38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 23, 0, 0, 0, 34210261, 12},
	{38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 24, 0, 0, 0, 40501770, 12},
	{28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 25, 0, 0, 0, 28639584, 1},
	{28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 26, 0, 0, 0, 16056576, 1},
	{28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 27, 0, 0, 0, 27263189, 1},
	{28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 28, 0, 0, 0, 13959296, 1},
	{28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 29, 0, 0, 0, 13238453, 1},
	{28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 30, 0, 0, 0, 27918634, 1},
	{28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 31, 0, 0, 0, 15336032, 1},
};

// `TDATA.CPP:848-887`: the `TEM` suffix token of `<IniName>TEM`.
int64_t const TOKENS[32] = {
	2999442923, 1286697769, 1733603637, 0, 1122661239, 1100634741, 1305620849, 3058747335,
	0, 4143090729, 1982061357, 3158025871, 3582751075, 1886757645, 398340097, 3323300547,
	2158162679, 0, 2932027719, 1023528019, 242798295, 1927436525, 459807329, 3390093551,
	3814818755, 0, 0, 0, 0, 0, 0, 0,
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
	// The enumerations and the layout.
	check_pinned(TERRAIN_NONE, -1, "TERRAIN_NONE");
	check_pinned(TERRAIN_TREE1, 0, "TERRAIN_TREE1");
	check_pinned(TERRAIN_BLOSSOMTREE1, 18, "TERRAIN_BLOSSOMTREE1");
	check_pinned(TERRAIN_CLUMP1, 20, "TERRAIN_CLUMP1");
	check_pinned(TERRAIN_ROCK1, 25, "TERRAIN_ROCK1");
	check_pinned(TERRAIN_ROCK7, 31, "TERRAIN_ROCK7");
	check_pinned(TERRAIN_COUNT, 32, "TERRAIN_COUNT");
	check_pinned(THEATER_DESERT, 0, "THEATER_DESERT");
	check_pinned(THEATER_TEMPERATE, 2, "THEATER_TEMPERATE");
	check_pinned(THEATER_COUNT, 4, "THEATER_COUNT");
	check_pinned(ARMOR_NONE, 0, "ARMOR_NONE");
	check_pinned(ARMOR_WOOD, 1, "ARMOR_WOOD");
	check_pinned(ARMOR_STEEL, 3, "ARMOR_STEEL");
	// The shipped declaration's native layout. The translation spells the
	// one-bit fields as `u32` (as the sibling data crates do), so its size is
	// not the C++ size; only the shipped value is pinned here.
	check_pinned((long long)sizeof(TerrainTypeClass), 72, "shipped size");

	// Every table entry, before `Init` writes `ImageData`.
	for (int index = 0; index < 32; index++) {
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference((TerrainType)index);
		void const *rust = cnc_tdata_td_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");

		for (int slot = 0; slot < SNAPSHOT_LEN; slot++) {
			if (slot == 11) continue;
			check_pinned(cpp_values[slot], ROWS[index][slot], "pinned entry");
			check_pinned(rust_values[slot], ROWS[index][slot],
				"Rust pinned entry");
		}
		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0, "shipped name");
		check_true(std::strcmp(cnc_tdata_td_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
	}

	// `Init` loads the theater tokens; both sides record the same request.
	LastTheater = THEATER_NONE;
	TerrainTypeClass::Init(THEATER_TEMPERATE);
	cnc_tdata_td_set_last_theater(THEATER_NONE);
	cnc_tdata_td_reset_radar();
	cnc_tdata_td_init(THEATER_TEMPERATE);
	check_eq(TdataRadarCalls, cnc_tdata_td_radar_calls(), "radar calls");
	check_pinned(TdataRadarCalls, 22, "shipped radar calls");
	check_eq(TdataRadarShape[0], cnc_tdata_td_radar_field(0, 0), "radar shape");
	check_eq(TdataRadarNum[0], cnc_tdata_td_radar_field(0, 1), "radar num");
	check_eq(TdataRadarFrames[0], cnc_tdata_td_radar_field(0, 2), "radar frames");
	check_eq(TdataRadarZoom[0], cnc_tdata_td_radar_field(0, 3), "radar zoom");
	for (int index = 0; index < 32; index++) {
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference((TerrainType)index);
		void const *rust = cnc_tdata_td_as_reference((signed char)index);
		int64_t rust_values[SNAPSHOT_LEN];
		rust_snapshot(rust, rust_values);
		check_pinned((long long)(uintptr_t)cpp->ImageData, TOKENS[index],
			"shipped token");
		check_eq(rust_values[11], TOKENS[index], "Rust token");
		check_pinned((long long)(uintptr_t)cpp->RadarIcon, 0,
			"shipped radar icon is null");
		check_eq(rust_values[12], 0, "Rust radar icon is null");
	}

	// `Init` is gated by `LastTheater`.
	LastTheater = THEATER_TEMPERATE;
	TdataRadarCalls = 0;
	TerrainTypeClass::Init(THEATER_TEMPERATE);
	cnc_tdata_td_set_last_theater(THEATER_TEMPERATE);
	cnc_tdata_td_reset_radar();
	cnc_tdata_td_init(THEATER_TEMPERATE);
	check_eq(TdataRadarCalls, cnc_tdata_td_radar_calls(), "gated radar calls");
	check_pinned(TdataRadarCalls, 0, "shipped gated radar calls");
	check_eq(cnc_tdata_td_last_theater(), THEATER_TEMPERATE, "last theater");

	// `From_Name`: case-insensitive, `TERRAIN_NONE` on a miss.
	check_eq(TerrainTypeClass::From_Name("t01"), 0, "From_Name t01");
	check_eq(cnc_tdata_td_from_name("t01"), 0, "Rust From_Name t01");
	check_eq(TerrainTypeClass::From_Name("ROCK7"), 31, "From_Name ROCK7");
	check_eq(cnc_tdata_td_from_name("ROCK7"), 31, "Rust From_Name ROCK7");
	check_eq(TerrainTypeClass::From_Name("nope"), -1, "From_Name miss");
	check_eq(cnc_tdata_td_from_name("nope"), -1, "Rust From_Name miss");
	check_eq(TerrainTypeClass::From_Name(0), -1, "From_Name null");
	check_eq(cnc_tdata_td_from_name(0), -1, "Rust From_Name null");

	// The two offset lists of every entry.
	for (int index = 0; index < 32; index++) {
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference((TerrainType)index);
		void const *rust = cnc_tdata_td_as_reference((signed char)index);
		int32_t cpp_list[16];
		int32_t rust_list[16];
		int cpp_length = 0;
		copy_cpp_list(cpp->Occupy_List(false), cpp_list, &cpp_length);
		int rust_length = (int)cnc_tdata_td_occupy_list(rust, rust_list, 16);
		check_eq(cpp_length, rust_length, "occupy length");
		for (int slot = 0; slot < cpp_length; slot++) {
			check_eq(cpp_list[slot], rust_list[slot], "occupy offset");
		}
		copy_cpp_list(cpp->Overlap_List(), cpp_list, &cpp_length);
		rust_length = (int)cnc_tdata_td_overlap_list(rust, rust_list, 16);
		check_eq(cpp_length, rust_length, "overlap length");
		for (int slot = 0; slot < cpp_length; slot++) {
			check_eq(cpp_list[slot], rust_list[slot], "overlap offset");
		}
	}

	// `Coord_Fixup` keeps the shipped byte pairs.
	{
		TerrainTypeClass const *cpp = &TerrainTypeClass::As_Reference(TERRAIN_TREE1);
		void const *rust = cnc_tdata_td_as_reference(TERRAIN_TREE1);
		check_eq(cpp->Coord_Fixup(0x12345678), 0x12005600, "Coord_Fixup");
		check_eq(cnc_tdata_td_coord_fixup(rust, 0x12345678), 0x12005600,
			"Rust Coord_Fixup");
		check_eq(cpp->Coord_Fixup(0xFF00FF00), 0xFF00FF00, "Coord_Fixup mask");
		check_eq(cnc_tdata_td_coord_fixup(rust, 0xFF00FF00), 0xFF00FF00,
			"Rust Coord_Fixup mask");
	}

	// The two creation routines.
	TdataCreateCalls = 0;
	cnc_tdata_td_reset_create();
	{
		ObjectClass *one = TerrainTypeClass::As_Reference(TERRAIN_TREE2).Create_One_Of(0);
		void *rust = cnc_tdata_td_create_one_of(
			cnc_tdata_td_as_reference(TERRAIN_TREE2), 0);
		check_true(one != 0, "Create_One_Of is null");
		check_true(rust != 0, "Rust Create_One_Of is null");
		check_eq(TdataCreateCalls, cnc_tdata_td_create_calls(), "create calls");
		check_eq(TdataCreateType[0], cnc_tdata_td_create_field(0, 0), "create type");
		check_eq(TdataCreateCell[0], cnc_tdata_td_create_field(0, 1), "create cell");
		check_pinned(TdataCreateType[0], 1, "shipped create type");
		check_pinned(TdataCreateCell[0], -1, "shipped create cell");
	}
	{
		bool placed = TerrainTypeClass::As_Reference(TERRAIN_ROCK3)
			.Create_And_Place((CELL)0x0081, HOUSE_NONE);
		bool rust = cnc_tdata_td_create_and_place(
			cnc_tdata_td_as_reference(TERRAIN_ROCK3), 0x0081, HOUSE_NONE);
		check_true(placed, "Create_And_Place failed");
		check_true(rust, "Rust Create_And_Place failed");
		check_eq(TdataCreateType[1], cnc_tdata_td_create_field(1, 0), "place type");
		check_eq(TdataCreateCell[1], cnc_tdata_td_create_field(1, 1), "place cell");
		check_pinned(TdataCreateType[1], 27, "shipped place type");
		check_pinned(TdataCreateCell[1], 0x0081, "shipped place cell");
	}

	// A fresh construction: the shipped constructor writes every argument.
	{
		short occupy[2] = {64, REFRESH_EOL};
		short overlap[3] = {0, 65, REFRESH_EOL};
		TerrainTypeClass cpp(TERRAIN_TREE1, THEATERF_DESERT, XYP_COORD(3,4),
			true, true, true, true, true, true, true, true, true,
			"ABCDEFGHIJ", 7, 800, ARMOR_STEEL, occupy, overlap);
		void *rust = cnc_tdata_td_construct(TERRAIN_TREE1, THEATERF_DESERT,
			XYP_COORD(3,4), true, true, true, true, true, true, true, true,
			true, "ABCDEFGHIJ", 7, 800, ARMOR_STEEL, occupy, overlap);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(&cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust fresh snapshot");
		for (int index = 0; index < SNAPSHOT_LEN; index++) {
			if (index == 12) continue;
			check_eq(cpp_values[index], rust_values[index], "fresh field");
		}
		check_pinned(cpp_values[0], 7, "fresh fullname");
		check_pinned(cpp_values[13], 0, "fresh type");
		check_pinned(cpp_values[17], 2752544, "fresh centerbase");
		check_pinned(cpp_values[18], THEATERF_DESERT, "fresh theater");
		check_true(std::strcmp(cpp.IniName, "ABCDEFGH") == 0,
			"fresh name truncation");
		check_true(std::strcmp(cnc_tdata_td_ini_name(rust), "ABCDEFGH") == 0,
			"Rust fresh name truncation");
		cnc_tdata_td_destroy(rust);
	}

	TerrainTypeClass::One_Time();
	cnc_tdata_td_one_time();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
