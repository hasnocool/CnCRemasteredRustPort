// Differential harness for the Red Alert unit-type table.
//
// `REDALERT/UDATA.CPP` owns the fourteen static entries, the fixed heap
// `Init_Heap` copy-constructs them onto, `operator new`/`delete`,
// `As_Reference`, `From_Name`, `One_Time`, the two creation routines,
// `Dimensions`, `Max_Pips`, `Turret_Adjust` and `Read_INI`. The C++ side is
// the shipped source over its shipped declaration plus the flattened closure
// in `udatastub.h`/`udatastub.cpp`; the Rust side is `rust/cnc_udata`. Both
// are driven through the same cases and every field is compared.
//
// Build/run:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/udata \
//     cpp/harness/udata_diff.cpp cpp/extracted/udata/udata.cpp \
//     cpp/extracted/udata/udatastub.cpp \
//     rust/target/release/libcnc_udata.a -lpthread -ldl -lm \
//     -o /tmp/cnc_udata_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "udata.h"

extern "C" {
void *cnc_udata_as_reference(signed char type);
signed char cnc_udata_from_name(char const *name);
size_t cnc_udata_snapshot(void const *unit, int64_t *out, size_t length);
void cnc_udata_init_heap(void);
int cnc_udata_heap_count(void);
void *cnc_udata_heap_ptr(int index);
void cnc_udata_one_time(void);
void cnc_udata_dimensions(void const *unit, int *width, int *height);
int cnc_udata_max_pips(void const *unit);
void cnc_udata_turret_adjust(void const *unit, int dir, int *x, int *y);
bool cnc_udata_read_ini(void *unit, void *ini);
void cnc_udata_set_techno_read_ini(bool answer);
int cnc_udata_techno_read_ini_calls(void);
void *cnc_udata_ini_new(void);
void cnc_udata_ini_destroy(void *ini);
bool cnc_udata_ini_put(void *ini, char const *section, char const *entry, char const *value);
bool cnc_udata_create_and_place(void const *unit, int16_t cell, signed char house);
void *cnc_udata_create_one_of(void const *unit, void *house);
void *cnc_udata_house_new(signed char house);
void cnc_udata_house_destroy(void *house);
void cnc_udata_reset_create(void);
int cnc_udata_create_calls(void);
int64_t cnc_udata_create_field(int index, int field);
int cnc_udata_unlimbo_calls(void);
int64_t cnc_udata_unlimbo_field(int index, int field);
void *cnc_udata_construct(signed char type, int name, char const *ininame,
	int exp, unsigned char remap, int vo, int po, int pl, int so, int sl,
	bool goodie, bool nominal, bool crusher, bool harvest, bool stealthy,
	bool insignif, bool turret, bool radar, bool fire, bool lock, bool gigundo,
	bool animating, bool jammer, bool gapper, int rotation, int toffset, signed char order);
void cnc_udata_destroy(void *unit);
char const *cnc_udata_ini_name(void const *unit);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long c, long long r, char const *what)
{
	checks++;
	if (c != r) { std::printf("FAIL %s: C++ %lld vs Rust %lld\n", what, c, r); failures++; }
}

void check_true(bool ok, char const *what)
{
	checks++;
	if (!ok) { std::printf("FAIL %s\n", what); failures++; }
}

void check_pinned(long long got, long long want, char const *what)
{
	checks++;
	if (got != want) { std::printf("FAIL %s: got %lld, the shipped value is %lld\n", what, got, want); failures++; }
}

const int SNAPSHOT_LEN = 71;

void cpp_snapshot(UnitTypeClass const *unit, int64_t out[SNAPSHOT_LEN])
{
	out[0] = unit->RTTI; out[1] = unit->ID; out[2] = unit->FullName;
	out[3] = unit->IsCrushable; out[4] = unit->IsStealthy; out[5] = unit->IsSelectable;
	out[6] = unit->IsLegalTarget; out[7] = unit->IsInsignificant; out[8] = unit->IsImmune;
	out[9] = unit->IsSentient; out[10] = unit->IsFootprint;
	out[11] = unit->Armor; out[12] = unit->MaxStrength;
	out[13] = (int64_t)(uintptr_t)unit->ImageData;
	out[14] = (int64_t)(uintptr_t)unit->DimensionData;
	out[15] = (int64_t)(uintptr_t)unit->RadarIcon;
	out[16] = unit->Remap;
	out[17] = unit->IsDoubleOwned; out[18] = unit->IsInvisible; out[19] = unit->IsLeader;
	out[20] = unit->IsScanner; out[21] = unit->IsNominal; out[22] = unit->IsTheater;
	out[23] = unit->IsTurretEquipped; out[24] = unit->IsRepairable; out[25] = unit->IsCrew;
	out[26] = unit->IsRemappable; out[27] = unit->IsCloakable; out[28] = unit->IsSelfHealing;
	out[29] = unit->IsExploding;
	out[30] = unit->MZone; out[31] = unit->ThreatRange; out[32] = unit->MaxPassengers;
	out[33] = unit->SightRange; out[34] = unit->Cost; out[35] = unit->Level;
	out[36] = unit->Prerequisite; out[37] = unit->Risk; out[38] = unit->Reward;
	out[39] = unit->MaxSpeed; out[40] = unit->Speed; out[41] = unit->MaxAmmo;
	out[42] = unit->Ownable; out[43] = (int64_t)(uintptr_t)unit->CameoData;
	out[44] = unit->Rotation; out[45] = unit->ROT;
	out[46] = (int64_t)(uintptr_t)unit->PrimaryWeapon;
	out[47] = (int64_t)(uintptr_t)unit->SecondaryWeapon;
	out[48] = unit->HorizontalOffset; out[49] = unit->VerticalOffset;
	out[50] = unit->PrimaryOffset; out[51] = unit->PrimaryLateral;
	out[52] = unit->SecondaryOffset; out[53] = unit->SecondaryLateral;
	out[54] = unit->Points;
	out[55] = unit->IsCrateGoodie; out[56] = unit->IsCrusher; out[57] = unit->IsToHarvest;
	out[58] = unit->IsRadarEquipped; out[59] = unit->IsFireAnim; out[60] = unit->IsLockTurret;
	out[61] = unit->IsGigundo; out[62] = unit->IsAnimating; out[63] = unit->IsJammer;
	out[64] = unit->IsGapper; out[65] = unit->IsNoFireWhileMoving;
	out[66] = unit->Type; out[67] = unit->TurretOffset; out[68] = unit->Mission;
	out[69] = unit->Explosion; out[70] = unit->MaxSize;
}

bool rust_snapshot(void const *unit, int64_t out[SNAPSHOT_LEN])
{
	return cnc_udata_snapshot(unit, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
}

void compare(int64_t const *cpp, int64_t const *rust, char const *what)
{
	for (int index = 0; index < SNAPSHOT_LEN; index++) {
		checks++;
		if (cpp[index] != rust[index]) {
			std::printf("FAIL %s[%d]: C++ %lld vs Rust %lld\n", what, index,
				(long long)cpp[index], (long long)rust[index]);
			failures++;
		}
	}
}

char const *const NAMES[14] = {
	"4TNK", "3TNK", "2TNK", "1TNK", "APC",
	"MNLY", "JEEP", "HARV", "ARTY", "MRJ",
	"MGG", "MCV", "V2RL", "TRUK",
};

int64_t const ROWS[14][71] = {
	{29, 0, 66, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 32, 192, 40, 8, 64, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 14, 6, 0},
	{29, 1, 64, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 64, 128, 24, 128, 24, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 14, 2, 0},
	{29, 2, 65, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 48, 192, 0, 192, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 14, 2, 0},
	{29, 3, 63, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 32, 192, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 14, 2, 0},
	{29, 4, 78, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 48, 48, 0, 48, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 14, 2, 0},
	{29, 5, 429, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 14, 2, 0},
	{29, 6, 68, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 48, 48, 0, 48, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 14, 2, 0},
	{29, 7, 70, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 7, 0, 9, 0, 0},
	{29, 8, 71, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 64, 96, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 14, 6, 0},
	{29, 9, 364, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 9, 0, 14, 2, 0},
	{29, 10, 395, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 10, 0, 14, 2, 0},
	{29, 11, 125, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 11, 0, 14, 0, 0},
	{29, 12, 426, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 12, 0, 14, 2, 0},
	{29, 13, 422, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 13, 0, 5, 2, 0},
};

int64_t const FRESH[71] = {29, 3, 123, 0, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 32, 48, 0, 48, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 3, 5, 14, 2, 0};

int64_t const ONE_TIME[14][3] = {
	{2959910061, 3134381289, 8},
	{3364031443, 1812699239, 8},
	{3830150863, 1412956231, 8},
	{4063928941, 2295337053, 8},
	{556789499, 1489198047, 8},
	{308904551, 3298239787, 8},
	{1179806763, 2928691343, 8},
	{2349556937, 3936985029, 8},
	{1977170215, 528601835, 8},
	{2602255095, 2812018271, 8},
	{567714797, 3971692073, 8},
	{3172643387, 1679013663, 8},
	{1964132377, 4145626537, 8},
	{2970952685, 3890051549, 8},
};

int64_t const SHAPES[4] = {1737906903, 3486221329, 3839504755, 3970604773};

int64_t const DIMS[14][3] = {
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, -1},
	{6, 6, 0},
	{6, 6, 7},
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, 0},
	{6, 6, 0},
};

int64_t const TURRET_N[14][2] = {
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 96},
	{100, 100},
	{100, 100},
	{100, 100},
	{101, 102},
	{100, 100},
	{100, 100},
	{100, 100},
};

int64_t const TURRET_160[14][2] = {
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 100},
	{100, 96},
	{100, 100},
	{100, 100},
	{100, 100},
	{103, 95},
	{100, 100},
	{100, 100},
	{100, 100},
};

} // namespace

int main()
{
	check_pinned(UNIT_NONE, -1, "UNIT_NONE");
	check_pinned(UNIT_HTANK, 0, "UNIT_HTANK");
	check_pinned(UNIT_TRUCK, 13, "UNIT_TRUCK");
	check_pinned(UNIT_COUNT, 14, "UNIT_COUNT");
	check_pinned(RTTI_UNITTYPE, 29, "RTTI_UNITTYPE");
	check_pinned((long long)sizeof(UnitTypeClass), 440, "shipped size");

	UnitTypeClass::Init_Heap();
	cnc_udata_init_heap();
	check_eq(UnitTypes.Count(), cnc_udata_heap_count(), "heap count");
	check_pinned(UnitTypes.Count(), 14, "shipped heap count");

	for (int index = 0; index < 14; index++) {
		UnitTypeClass const *cpp = &UnitTypeClass::As_Reference((UnitType)index);
		void const *rust = cnc_udata_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");
		for (int slot = 0; slot < SNAPSHOT_LEN; slot++) {
			if (slot == 13 || slot == 43 || slot == 70) continue;
			check_pinned(cpp_values[slot], ROWS[index][slot], "pinned entry");
			check_pinned(rust_values[slot], ROWS[index][slot], "Rust pinned entry");
		}
		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0, "shipped name");
		check_true(std::strcmp(cnc_udata_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
	}

	UnitTypeClass::One_Time();
	cnc_udata_one_time();
	for (int index = 0; index < 14; index++) {
		UnitTypeClass const *cpp = &UnitTypeClass::As_Reference((UnitType)index);
		void const *rust = cnc_udata_as_reference((signed char)index);
		int64_t rust_values[SNAPSHOT_LEN];
		rust_snapshot(rust, rust_values);
		check_pinned((long long)(uintptr_t)cpp->CameoData, ONE_TIME[index][0], "cameo");
		check_pinned(rust_values[43], ONE_TIME[index][0], "Rust cameo");
		check_pinned((long long)(uintptr_t)cpp->ImageData, ONE_TIME[index][1], "image");
		check_pinned(rust_values[13], ONE_TIME[index][1], "Rust image");
		check_pinned(cpp->MaxSize, ONE_TIME[index][2], "maxsize");
		check_pinned(rust_values[70], ONE_TIME[index][2], "Rust maxsize");
	}
	check_pinned((long long)(uintptr_t)TechnoTypeClass::WakeShapes, SHAPES[0], "wake");
	check_pinned((long long)(uintptr_t)TechnoTypeClass::TurretShapes, SHAPES[1], "turret");
	check_pinned((long long)(uintptr_t)TechnoTypeClass::SamShapes, SHAPES[2], "sam");
	check_pinned((long long)(uintptr_t)TechnoTypeClass::MGunShapes, SHAPES[3], "mgun");

	for (int index = 0; index < 14; index++) {
		UnitTypeClass const *cpp = &UnitTypeClass::As_Reference((UnitType)index);
		void const *rust = cnc_udata_as_reference((signed char)index);
		int width = 0, height = 0;
		cpp->Dimensions(width, height);
		check_pinned(width, DIMS[index][0], "width");
		check_pinned(height, DIMS[index][1], "height");
		int rust_width = 0, rust_height = 0;
		cnc_udata_dimensions(rust, &rust_width, &rust_height);
		check_eq(rust_width, width, "Rust width");
		check_eq(rust_height, height, "Rust height");
		check_pinned(cpp->Max_Pips(), DIMS[index][2], "pips");
		check_eq(cnc_udata_max_pips(rust), DIMS[index][2], "Rust pips");

		for (int which = 0; which < 2; which++) {
			DirType dir = which == 0 ? DIR_N : (DirType)160;
			int x = 100, y = 100;
			cpp->Turret_Adjust(dir, x, y);
			int rx = 100, ry = 100;
			cnc_udata_turret_adjust(rust, dir, &rx, &ry);
			check_eq(rx, x, "Rust turret x");
			check_eq(ry, y, "Rust turret y");
			check_pinned(x, which == 0 ? TURRET_N[index][0] : TURRET_160[index][0], "turret x");
			check_pinned(y, which == 0 ? TURRET_N[index][1] : TURRET_160[index][1], "turret y");
		}
	}

	check_eq(UnitTypeClass::From_Name("v2rl"), 12, "From_Name v2rl");
	check_eq(cnc_udata_from_name("v2rl"), 12, "Rust From_Name v2rl");
	check_eq(UnitTypeClass::From_Name("TRUK"), 13, "From_Name TRUK");
	check_eq(cnc_udata_from_name("TRUK"), 13, "Rust From_Name TRUK");
	check_eq(UnitTypeClass::From_Name("nope"), -1, "From_Name miss");
	check_eq(cnc_udata_from_name("nope"), -1, "Rust From_Name miss");

	// The two creation routines.
	UdataCreateCalls = 0;
	UdataUnlimboCalls = 0;
	cnc_udata_reset_create();
	{
		HouseTypeClass ht; ht.House = HOUSE_USSR;
		HouseClass hc; hc.Class = &ht;
		ObjectClass *one = UnitTypeClass::As_Reference(UNIT_LTANK).Create_One_Of(&hc);
		void *house = cnc_udata_house_new(HOUSE_USSR);
		void *rust = cnc_udata_create_one_of(
			cnc_udata_as_reference(UNIT_LTANK), house);
		check_true(one != 0, "Create_One_Of is null");
		check_true(rust != 0, "Rust Create_One_Of is null");
		check_eq(UdataCreateType[0], cnc_udata_create_field(0, 0), "create type");
		check_eq(UdataCreateHouse[0], cnc_udata_create_field(0, 1), "create house");
		check_pinned(UdataCreateType[0], 3, "shipped create type");
		check_pinned(UdataCreateHouse[0], 2, "shipped create house");
		cnc_udata_house_destroy(house);
	}
	{
		bool placed = UnitTypeClass::As_Reference(UNIT_APC)
			.Create_And_Place((CELL)0x0081, HOUSE_GREECE);
		bool rust = cnc_udata_create_and_place(
			cnc_udata_as_reference(UNIT_APC), 0x0081, HOUSE_GREECE);
		check_true(placed, "Create_And_Place failed");
		check_true(rust, "Rust Create_And_Place failed");
		check_eq(UdataCreateType[1], cnc_udata_create_field(1, 0), "place type");
		check_eq(UdataCreateHouse[1], cnc_udata_create_field(1, 1), "place house");
		check_pinned(UdataCreateType[1], 4, "shipped place type");
		check_pinned(UdataCreateHouse[1], 1, "shipped place house");
		check_eq(UdataUnlimboCalls, cnc_udata_unlimbo_calls(), "limbo calls");
		check_eq(UdataUnlimboType[0], cnc_udata_unlimbo_field(0, 0), "limbo type");
		check_eq(UdataUnlimboCoord[0], cnc_udata_unlimbo_field(0, 1), "limbo coord");
		check_eq(UdataUnlimboDir[0], cnc_udata_unlimbo_field(0, 2), "limbo dir");
		check_pinned(UdataUnlimboCoord[0], 25166208, "shipped limbo coord");
		check_pinned(UdataUnlimboDir[0], 127, "shipped limbo dir");
	}

	// `Read_INI`: both branches, on fresh copies.
	{
		CCINIClass cpp_ini;
		void *rust_ini = cnc_udata_ini_new();
		UnitTypeClass cpp(UNIT_LTANK, 0, "1TNK", ANIM_FRAG1, REMAP_ALTERNATE,
			0, 0, 0, 0, 0, false, false, false, false, false, false, false,
			false, false, false, false, false, false, false, 32, 0, MISSION_HUNT);
		void *rust = cnc_udata_construct(UNIT_LTANK, 0, "1TNK", ANIM_FRAG1,
			REMAP_ALTERNATE, 0, 0, 0, 0, 0, false, false, false, false, false,
			false, false, false, false, false, false, false, false, false, 32, 0,
			MISSION_HUNT);

		TechnoReadIniAnswer = false;
		cnc_udata_set_techno_read_ini(false);
		check_true(!cpp.Read_INI(cpp_ini), "base false");
		check_true(!cnc_udata_read_ini(rust, rust_ini), "Rust base false");

		TechnoReadIniAnswer = true;
		cnc_udata_set_techno_read_ini(true);
		check_true(cpp.Read_INI(cpp_ini), "base true");
		check_true(cnc_udata_read_ini(rust, rust_ini), "Rust base true");

		cpp_ini.Put_String("1TNK", "NoMovingFire", "yes");
		cpp_ini.Put_String("1TNK", "Tracked", "yes");
		cnc_udata_ini_put(rust_ini, "1TNK", "NoMovingFire", "yes");
		cnc_udata_ini_put(rust_ini, "1TNK", "Tracked", "yes");
		check_true(cpp.Read_INI(cpp_ini), "keys");
		check_true(cnc_udata_read_ini(rust, rust_ini), "Rust keys");
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(&cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_pinned(cpp_values[65], 1, "shipped NoMovingFire");
		check_pinned(rust_values[65], 1, "Rust NoMovingFire");
		check_pinned(cpp_values[40], 1, "shipped Tracked");
		check_pinned(rust_values[40], 1, "Rust Tracked");
		check_eq(TechnoReadIniCalls, cnc_udata_techno_read_ini_calls(),
			"base call count");

		cpp.MZone = MZONE_NORMAL;
		cpp.IsCrusher = true;
		cpp.Read_INI(cpp_ini);
		check_pinned(cpp.MZone, MZONE_CRUSHER, "shipped crusher zone");
		cnc_udata_ini_destroy(rust_ini);
		cnc_udata_destroy(rust);
	}

	// The heap round trip.
	{
		int before = UnitTypes.Count();
		UnitTypeClass *cpp = new UnitTypeClass(
			UnitTypeClass::As_Reference(UNIT_LTANK));
		int during = UnitTypes.Count();
		check_true(cpp != 0, "operator new returned null");
		check_eq(during, before + 1, "operator new heap count");
		check_true(UnitTypes.Ptr(before) == cpp, "operator new heap slot");
		int64_t cpp_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_pinned(cpp_values[66], 3, "copied type");
		delete cpp;
		check_pinned(UnitTypes.Count(), before, "operator delete heap count");
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
