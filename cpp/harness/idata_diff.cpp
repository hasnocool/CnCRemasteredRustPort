// Differential harness for the Red Alert infantry-type table.
//
// `REDALERT/IDATA.CPP` owns the twenty-four static records, the fixed heap
// `Init_Heap` copies them onto, the heap `operator new`/`delete`,
// `Create_One_Of`, `Create_And_Place`, `Occupy_List`, `From_Name`, `One_Time`,
// `Full_Name`, `As_Reference`, `Read_INI` and `Dimensions`. The C++ side is the
// shipped source over its shipped declaration plus the flattened closure in
// `cpp/extracted/idata/idatastub.h`/`idatastub.cpp`; the Rust side is
// `rust/cnc_idata`. Both are driven through the same cases and every field is
// compared, along with the shape tokens, dimensions, full names, creation
// records and INI overrides.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "idata.h"

extern "C" {
void *cnc_idata_as_reference(signed char type);
signed char cnc_idata_from_name(char const *name);
size_t cnc_idata_snapshot(void const *infantry, int64_t *out, size_t length);
void cnc_idata_init(void);
void cnc_idata_init_heap(void);
int cnc_idata_heap_count(void);
void cnc_idata_one_time(void);
int cnc_idata_full_name(void const *infantry);
bool cnc_idata_read_ini(void *infantry, void *ini);
void cnc_idata_dimensions(void const *infantry, int *width, int *height);
size_t cnc_idata_occupy_list(void const *infantry, int32_t *out, size_t length);
bool cnc_idata_create_and_place(void const *infantry, int16_t cell, signed char house);
void *cnc_idata_create_one_of(void const *infantry, void *house);
void cnc_idata_reset_create(void);
int cnc_idata_create_calls(void);
int cnc_idata_create_field(int index, int field);
int cnc_idata_unlimbo_calls(void);
int64_t cnc_idata_unlimbo_field(int index, int field);
void cnc_idata_reset_ini(void);
int cnc_idata_ini_calls(void);
char const *cnc_idata_ini_section(int index);
char const *cnc_idata_ini_entry(int index);
int cnc_idata_ini_default(int index);
char const *cnc_idata_ini_name(void const *infantry);
void cnc_idata_destroy(void *infantry);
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

const int SNAPSHOT_LEN = 70;

long long controls_checksum(DoInfoStruct const *controls)
{
	if (!controls) return 0;
	long long sum = 0;
	for (int index = 0; index < DO_COUNT; index++) {
		sum = sum * 31 + controls[index].Frame
			+ (long long)controls[index].Count * 1000
			+ (long long)controls[index].Jump * 1000000;
	}
	return sum;
}

int override_remap_id(unsigned char const *pointer)
{
	if (!pointer) return 0;
	unsigned char const *tables[8] = {
		RemapCiv2, RemapCiv4, RemapCiv5, RemapCiv6,
		RemapCiv7, RemapCiv8, RemapCiv9, RemapCiv10,
	};
	for (int index = 0; index < 8; index++) {
		if (pointer == tables[index]) return index + 1;
	}
	return -1;
}

void cpp_snapshot(InfantryTypeClass const *u, int64_t out[SNAPSHOT_LEN])
{
	out[0] = u->RTTI;
	out[1] = u->ID;
	out[2] = u->FullName;
	out[3] = u->IsCrushable;
	out[4] = u->IsStealthy;
	out[5] = u->IsSelectable;
	out[6] = u->IsLegalTarget;
	out[7] = u->IsInsignificant;
	out[8] = u->IsImmune;
	out[9] = u->IsSentient;
	out[10] = u->IsFootprint;
	out[11] = u->Armor;
	out[12] = u->MaxStrength;
	out[13] = (int64_t)(uintptr_t)u->ImageData;
	out[14] = (int64_t)(uintptr_t)u->DimensionData;
	out[15] = (int64_t)(uintptr_t)u->RadarIcon;
	out[16] = u->Remap;
	out[17] = u->IsDoubleOwned;
	out[18] = u->IsInvisible;
	out[19] = u->IsLeader;
	out[20] = u->IsScanner;
	out[21] = u->IsNominal;
	out[22] = u->IsTheater;
	out[23] = u->IsTurretEquipped;
	out[24] = u->IsRepairable;
	out[25] = u->IsCrew;
	out[26] = u->IsRemappable;
	out[27] = u->IsCloakable;
	out[28] = u->IsSelfHealing;
	out[29] = u->IsExploding;
	out[30] = u->MZone;
	out[31] = u->ThreatRange;
	out[32] = u->MaxPassengers;
	out[33] = u->SightRange;
	out[34] = u->Cost;
	out[35] = (int)u->Level;
	out[36] = u->Prerequisite;
	out[37] = u->Risk;
	out[38] = u->Reward;
	out[39] = u->MaxSpeed;
	out[40] = u->Speed;
	out[41] = u->MaxAmmo;
	out[42] = u->Ownable;
	out[43] = (int64_t)(uintptr_t)u->CameoData;
	out[44] = u->Rotation;
	out[45] = u->ROT;
	out[46] = (int64_t)(uintptr_t)u->PrimaryWeapon;
	out[47] = (int64_t)(uintptr_t)u->SecondaryWeapon;
	out[48] = u->HorizontalOffset;
	out[49] = u->VerticalOffset;
	out[50] = u->PrimaryOffset;
	out[51] = u->PrimaryLateral;
	out[52] = u->SecondaryOffset;
	out[53] = u->SecondaryLateral;
	out[54] = u->Points;
	out[55] = u->IsFemale;
	out[56] = u->IsCrawling;
	out[57] = u->IsCapture;
	out[58] = u->IsFraidyCat;
	out[59] = u->IsCivilian;
	out[60] = u->IsBomber;
	out[61] = u->IsDog;
	out[62] = u->IsRemapOverride;
	out[63] = u->Type;
	out[64] = u->Pip;
	out[65] = u->FireLaunch;
	out[66] = u->ProneLaunch;
	out[67] = controls_checksum(u->DoControls);
	out[68] = controls_checksum(u->DoControlsVirtual);
	out[69] = override_remap_id(u->OverrideRemap);
}

bool rust_snapshot(void const *u, int64_t out[SNAPSHOT_LEN])
{
	return cnc_idata_snapshot(u, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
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

char const *const NAMES[24] = {
	"E1", "E2", "E3", "E4", "E6", "E7", "SPY", "THF", "MEDI", "GNRL",
	"DOG", "C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10",
	"EINSTEIN", "DELPHI", "CHAN",
};

int64_t const TEXT_IDS[24] = {
	72, 73, 74, 75, 288, 407, 289, 363, 404, 406, 416, 161, 162, 163,
	164, 165, 166, 167, 168, 169, 300, 170, 308, 323,
};

} // namespace

int main()
{
	check_pinned(INFANTRY_NONE, -1, "INFANTRY_NONE");
	check_pinned(INFANTRY_E1, 0, "INFANTRY_E1");
	check_pinned(INFANTRY_DOG, 10, "INFANTRY_DOG");
	check_pinned(INFANTRY_CHAN, 23, "INFANTRY_CHAN");
	check_pinned(INFANTRY_COUNT, 24, "INFANTRY_COUNT");
	check_pinned(RTTI_INFANTRYTYPE, 14, "RTTI_INFANTRYTYPE");
	check_pinned(SPEED_FOOT, 0, "SPEED_FOOT");
	check_pinned(REMAP_NORMAL, 1, "REMAP_NORMAL");
	check_pinned(PIP_FULL, 1, "PIP_FULL");
	check_pinned(PIP_ENGINEER, 5, "PIP_ENGINEER");
	check_pinned(PIP_CIVILIAN, 6, "PIP_CIVILIAN");
	check_pinned(PIP_COMMANDO, 7, "PIP_COMMANDO");
	check_pinned(DO_COUNT, 21, "DO_COUNT");
	check_pinned(HOUSE_USSR, 2, "HOUSE_USSR");
	check_pinned(HOUSE_GOOD, 8, "HOUSE_GOOD");

	InfantryTypeClass::Init_Heap();
	cnc_idata_init_heap();
	check_eq(InfantryTypes.Count(), cnc_idata_heap_count(), "heap count");
	check_pinned(InfantryTypes.Count(), 24, "heap count pinned");

	for (int index = 0; index < 24; index++) {
		InfantryTypeClass const *cpp =
			&InfantryTypeClass::As_Reference((InfantryType)index);
		void const *rust = cnc_idata_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");
		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0, "shipped name");
		check_true(std::strcmp(cnc_idata_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
		check_pinned(cpp->FullName, TEXT_IDS[index], "entry fullname");
		check_pinned(cpp->Type, index, "entry type");
	}

	{
		char const *cases[5] = {"e1", "DOG", "nope", "C10", 0};
		signed char const want[5] = {
			INFANTRY_E1, INFANTRY_DOG, INFANTRY_NONE, INFANTRY_C10,
			INFANTRY_NONE,
		};
		for (int index = 0; index < 5; index++) {
			signed char cpp =
				(signed char)InfantryTypeClass::From_Name(cases[index]);
			signed char rust = cnc_idata_from_name(cases[index]);
			check_eq(cpp, rust, "From_Name");
			check_pinned(cpp, want[index], "From_Name pinned");
		}
	}

	InfantryTypeClass::One_Time();
	cnc_idata_one_time();
	for (int index = 0; index < 24; index++) {
		InfantryTypeClass const *cpp =
			&InfantryTypeClass::As_Reference((InfantryType)index);
		void const *rust = cnc_idata_as_reference((signed char)index);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_eq(cpp_values[13], rust_values[13], "One_Time image");
		check_eq(cpp_values[43], rust_values[43], "One_Time cameo");
	}

	for (int index = 0; index < 24; index++) {
		InfantryTypeClass const *cpp =
			&InfantryTypeClass::As_Reference((InfantryType)index);
		void const *rust = cnc_idata_as_reference((signed char)index);
		int cpp_w = 0, cpp_h = 0, rust_w = 0, rust_h = 0;
		cpp->Dimensions(cpp_w, cpp_h);
		cnc_idata_dimensions(rust, &rust_w, &rust_h);
		check_eq(cpp_w, rust_w, "Dimensions width");
		check_eq(cpp_h, rust_h, "Dimensions height");
		check_pinned(cpp_w, 14, "Dimensions width pinned");
		check_pinned(cpp_h, 20, "Dimensions height pinned");
		check_eq(cpp->Full_Name(), cnc_idata_full_name(rust), "Full_Name");
	}

	{
		short const *cpp =
			InfantryTypeClass::As_Reference(INFANTRY_E1).Occupy_List();
		int32_t rust_list[4];
		size_t rust_len = cnc_idata_occupy_list(
			cnc_idata_as_reference(INFANTRY_E1), rust_list, 4);
		check_eq(2, (long long)rust_len, "Occupy_List length");
		check_eq(cpp[0], rust_list[0], "Occupy_List 0");
		check_eq(cpp[1], rust_list[1], "Occupy_List 1");
		check_pinned(cpp[0], 0, "Occupy_List 0 pinned");
		check_pinned(cpp[1], REFRESH_EOL, "Occupy_List EOL pinned");
	}

	HouseTypeClass house_type;
	house_type.House = HOUSE_USSR;
	HouseClass house;
	house.Class = &house_type;

	IdataCreateCalls = 0;
	IdataUnlimboCalls = 0;
	cnc_idata_reset_create();
	ObjectClass *cpp_one =
		InfantryTypeClass::As_Reference(INFANTRY_E1).Create_One_Of(&house);
	void *rust_one = cnc_idata_create_one_of(
		cnc_idata_as_reference(INFANTRY_E1), &house);
	check_true(cpp_one != 0, "C++ Create_One_Of");
	check_true(rust_one != 0, "Rust Create_One_Of");
	check_eq(IdataCreateCalls, cnc_idata_create_calls(), "create calls");
	check_eq(IdataCreateType[0], cnc_idata_create_field(0, 0), "create type");
	check_eq(IdataCreateHouse[0], cnc_idata_create_field(0, 1), "create house");
	check_pinned(IdataCreateType[0], INFANTRY_E1, "create type pinned");
	check_pinned(IdataCreateHouse[0], HOUSE_USSR, "create house pinned");

	IdataCreateCalls = 0;
	IdataUnlimboCalls = 0;
	cnc_idata_reset_create();
	bool cpp_placed =
		InfantryTypeClass::As_Reference(INFANTRY_DOG).Create_And_Place(
			(CELL)0x0081, HOUSE_GOOD);
	bool rust_placed = cnc_idata_create_and_place(
		cnc_idata_as_reference(INFANTRY_DOG), 0x0081, HOUSE_GOOD);
	check_true(cpp_placed, "C++ Create_And_Place");
	check_eq(cpp_placed, rust_placed, "Create_And_Place");
	check_eq(IdataCreateCalls, cnc_idata_create_calls(), "place create calls");
	check_eq(IdataCreateType[0], cnc_idata_create_field(0, 0), "place type");
	check_eq(IdataCreateHouse[0], cnc_idata_create_field(0, 1), "place house");
	check_eq(IdataUnlimboCalls, cnc_idata_unlimbo_calls(), "place limbo calls");
	check_eq(IdataUnlimboType[0], cnc_idata_unlimbo_field(0, 0), "limbo type");
	check_eq((long long)IdataUnlimboCoord[0], cnc_idata_unlimbo_field(0, 1),
		"limbo coordinate");
	check_eq(IdataUnlimboDir[0], cnc_idata_unlimbo_field(0, 2), "limbo dir");
	check_pinned(IdataCreateType[0], INFANTRY_DOG, "place type pinned");
	check_pinned(IdataCreateHouse[0], HOUSE_GOOD, "place house pinned");
	check_pinned((long long)IdataUnlimboCoord[0], 0x01800180LL,
		"limbo coordinate pinned");
	check_pinned(IdataUnlimboDir[0], DIR_E, "limbo dir pinned");

	CCINIClass cpp_ini;
	CCINIClass rust_ini;
	IdataIniCalls = 0;
	cnc_idata_reset_ini();
	bool cpp_read =
		InfantryTypeClass::As_Reference(INFANTRY_DOG).Read_INI(cpp_ini);
	bool rust_read = cnc_idata_read_ini(
		cnc_idata_as_reference(INFANTRY_DOG), &rust_ini);
	check_eq(cpp_read, rust_read, "Read_INI");
	check_eq(IdataIniCalls, cnc_idata_ini_calls(), "INI calls");
	check_pinned(IdataIniCalls, 4, "INI calls pinned");
	for (int index = 0; index < 4; index++) {
		check_true(std::strcmp(IdataIniEntry[index],
			cnc_idata_ini_entry(index)) == 0, "INI entry");
		check_eq(IdataIniDefault[index], cnc_idata_ini_default(index),
			"INI default");
	}
	check_true(std::strcmp(IdataIniSection[0], "DOG") == 0, "INI section");
	check_true(std::strcmp(cnc_idata_ini_section(0), "DOG") == 0,
		"Rust INI section");

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
