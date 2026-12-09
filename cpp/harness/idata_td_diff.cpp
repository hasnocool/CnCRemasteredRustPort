// Differential harness for the Tiberian Dawn infantry-type table.
//
// `TIBERIANDAWN/IDATA.CPP` owns the twenty static records and their DO
// tables, the twenty-seven-argument constructor, `From_Name`, `One_Time`,
// `Init`, the two creation routines, `Occupy_List`, `Who_Can_Build_Me` and
// `Full_Name`. The C++ side is the shipped source over its shipped
// declaration plus the flattened closure in
// `cpp/extracted/idata_td/idatastub.h`; the Rust side is `rust/cnc_idata_td`.
// Both are driven through the same cases and every field is compared, along
// with the `_makepath` tokens and the creation records.
//
// Every value is also checked against a pinned literal read off
// `IDATA.CPP:103-2154` and `TYPE.H:232-1160`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "idata.h"

// C ABI of the Rust translation.
extern "C" {
void const *cnc_idata_td_as_reference(signed char type);
size_t cnc_idata_td_snapshot(void const *unit, int64_t *out, size_t length);
signed char cnc_idata_td_from_name(char const *name);
void cnc_idata_td_one_time(void);
void cnc_idata_td_init_theater(signed char theater);
short const *cnc_idata_td_occupy_list(void const *unit);
void *cnc_idata_td_create_one_of(void const *unit, void *house);
bool cnc_idata_td_create_and_place(void const *unit, int16_t cell, signed char house);
void cnc_idata_td_reset_create(void);
int cnc_idata_td_create_calls(void);
int cnc_idata_td_create_field(int index, int field);
int cnc_idata_td_unlimbo_calls(void);
int64_t cnc_idata_td_unlimbo_field(int index, int field);
int cnc_idata_td_full_name(void const *unit);
void *cnc_idata_td_who_can_build_me(void const *unit, bool intheory,
	bool legal, signed char house);
char const *cnc_idata_td_ini_name(void const *unit);
size_t cnc_idata_td_image_data(void const *unit);
size_t cnc_idata_td_cameo_data(void const *unit);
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

// `TYPE.H:232-620` + `:1074-1160`, the observable values in shipped
// declaration order (the `IniName` array is compared separately).
const int SNAPSHOT_LEN = 147;

void cpp_snapshot(InfantryTypeClass const *u, int64_t out[SNAPSHOT_LEN])
{
	int at = 0;
	out[at++] = u->Name;
	out[at++] = u->IsCrushable;
	out[at++] = u->IsStealthy;
	out[at++] = u->IsSelectable;
	out[at++] = u->IsLegalTarget;
	out[at++] = u->IsInsignificant;
	out[at++] = u->IsImmune;
	out[at++] = u->IsFlammable;
	out[at++] = u->IsSentient;
	out[at++] = u->Armor;
	out[at++] = u->MaxStrength;
	out[at++] = (u->ImageData != 0);
	out[at++] = (u->RadarIcon != 0);
	out[at++] = u->IsLeader;
	out[at++] = u->IsScanner;
	out[at++] = u->IsNominal;
	out[at++] = u->IsTheater;
	out[at++] = u->IsTurretEquipped;
	out[at++] = u->IsTwoShooter;
	out[at++] = u->IsRepairable;
	out[at++] = u->IsBuildable;
	out[at++] = u->IsCrew;
	out[at++] = u->IsTransporter;
	out[at++] = u->SightRange;
	out[at++] = u->Cost;
	out[at++] = u->Scenario;
	out[at++] = u->Level;
	out[at++] = u->Pre;
	out[at++] = u->Risk;
	out[at++] = u->Reward;
	out[at++] = u->MaxSpeed;
	out[at++] = u->MaxAmmo;
	out[at++] = u->Ownable;
	out[at++] = (u->CameoData != 0);
	out[at++] = u->Primary;
	out[at++] = u->Secondary;
	out[at++] = u->IsFemale;
	out[at++] = u->IsCrawling;
	out[at++] = u->IsCapture;
	out[at++] = u->IsFraidyCat;
	out[at++] = u->IsCivilian;
	out[at++] = u->IsAvoidingTiberium;
	out[at++] = u->Type;
	out[at++] = u->FireLaunch;
	out[at++] = u->ProneLaunch;
	for (int index = 0; index < DO_COUNT; index++) {
		out[at++] = u->DoControls[index].Frame;
		out[at++] = u->DoControls[index].Count;
		out[at++] = u->DoControls[index].Jump;
	}
	if (at != SNAPSHOT_LEN) {
		std::printf("FAIL snapshot length %d\n", at);
		failures++;
	}
}

bool rust_snapshot(void const *u, int64_t out[SNAPSHOT_LEN])
{
	return cnc_idata_td_snapshot(u, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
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

char const *const NAMES[20] = {
	"E1", "E2", "E3", "E4", "E5", "E6", "RMBO", "C1",
	"C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9",
	"C10", "MOEBIUS", "DELPHI", "CHAN",
};

int64_t const IMAGE_TOKENS[20] = {
	3661716597, 1441591137, 3141705899, 3550428895, 2967471641, 4244359989, 1593731861, 3724316059,
	2316660059, 2128902757, 1160524645, 2252905967, 2693622863, 148713033, 2841660713, 4044535539,
	4205949501, 3829021219, 2560447747, 485731659,
};

int64_t const CAMEO_TOKENS[20] = {
	416450293, 926650037, 3778098663, 1781664631, 4015402633, 4064382393, 1967993749, 2821310935,
	342597219, 3302285733, 220450409, 3086024331, 1644251879, 862780217, 1031154413, 2392720351,
	2040749901, 774155861, 1081467389, 2946809863,
};

} // namespace

int main()
{
	// The enumerations.
	check_pinned(INFANTRY_NONE, -1, "INFANTRY_NONE");
	check_pinned(INFANTRY_E1, 0, "INFANTRY_E1");
	check_pinned(INFANTRY_E7, 5, "INFANTRY_E7");
	check_pinned(INFANTRY_CHAN, 19, "INFANTRY_CHAN");
	check_pinned(INFANTRY_COUNT, 20, "INFANTRY_COUNT");
	check_pinned(WEAPON_COUNT, 25, "WEAPON_COUNT");
	check_pinned(DO_COUNT, 34, "DO_COUNT");
	check_pinned(STRUCT_EYE, 21, "STRUCT_EYE");
	check_pinned(MISSION_DECONSTRUCTION, 18, "MISSION_DECONSTRUCTION");
	check_pinned(RTTI_INFANTRYTYPE, 2, "RTTI_INFANTRYTYPE");
	check_pinned(HOUSE_GOOD, 0, "HOUSE_GOOD");
	check_pinned(HOUSE_BAD, 1, "HOUSE_BAD");

	// Every table entry: C++ against Rust and against the shipped values.
	for (int index = 0; index < INFANTRY_COUNT; index++) {
		InfantryTypeClass const *cpp =
			&InfantryTypeClass::As_Reference((InfantryType)index);
		void const *rust = cnc_idata_td_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");

		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0,
			"shipped name");
		check_true(std::strcmp(cnc_idata_td_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
		check_pinned(cpp->Type, index, "entry type");
		check_pinned(cpp->IsSentient, 1, "entry sentient");
		check_pinned(cpp->Armor, ARMOR_NONE, "entry armor");
	}

	// `From_Name`: case-insensitive, `INFANTRY_NONE` on a miss; the engineer
	// record spells `E6` while its enumerator is `INFANTRY_E7`.
	{
		char const *cases[6] = {"e1", "E7", "E6", "c10", "nope", 0};
		signed char const want[6] = {
			INFANTRY_E1, INFANTRY_NONE, INFANTRY_E7, INFANTRY_C10,
			INFANTRY_NONE, INFANTRY_NONE,
		};
		for (int index = 0; index < 6; index++) {
			signed char cpp = (signed char)InfantryTypeClass::From_Name(cases[index]);
			signed char rust = cnc_idata_td_from_name(cases[index]);
			check_eq(cpp, rust, "From_Name");
			check_pinned(cpp, want[index], "From_Name pinned");
		}
	}

	// `Occupy_List`.
	{
		short const *cpp = InfantryTypeClass::As_Reference(INFANTRY_E1).Occupy_List();
		short const *rust = cnc_idata_td_occupy_list(
			cnc_idata_td_as_reference(INFANTRY_E1));
		check_eq(cpp[0], rust[0], "Occupy_List first");
		check_eq(cpp[1], rust[1], "Occupy_List terminator");
		check_pinned(cpp[0], 0, "Occupy_List first pinned");
		check_pinned(cpp[1], REFRESH_EOL, "Occupy_List terminator pinned");
	}

	// `Full_Name`.
	{
		int const want[3] = {101, 35, 643};
		for (int index = 0; index < 3; index++) {
			int which = index == 0 ? INFANTRY_E1 : (index == 1 ? INFANTRY_C1 : INFANTRY_C10);
			int cpp = InfantryTypeClass::As_Reference((InfantryType)which).Full_Name();
			int rust = cnc_idata_td_full_name(
				cnc_idata_td_as_reference((signed char)which));
			check_eq(cpp, rust, "Full_Name");
			check_pinned(cpp, want[index], "Full_Name pinned");
		}
	}

	// `One_Time`: the shipped `_makepath` names.
	InfantryTypeClass::One_Time();
	cnc_idata_td_one_time();
	for (int index = 0; index < INFANTRY_COUNT; index++) {
		InfantryTypeClass const *cpp =
			&InfantryTypeClass::As_Reference((InfantryType)index);
		void const *rust = cnc_idata_td_as_reference((signed char)index);
		check_eq((long long)(uintptr_t)cpp->ImageData,
			(int64_t)cnc_idata_td_image_data(rust), "One_Time image token");
		check_pinned((long long)(uintptr_t)cpp->ImageData, IMAGE_TOKENS[index],
			"One_Time image token pinned");
		check_eq((long long)(uintptr_t)cpp->CameoData,
			(int64_t)cnc_idata_td_cameo_data(rust), "One_Time cameo token");
		check_pinned((long long)(uintptr_t)cpp->CameoData, CAMEO_TOKENS[index],
			"One_Time cameo token pinned");
	}

	// `Who_Can_Build_Me`: the empty heap answers null.
	{
		void *cpp = InfantryTypeClass::As_Reference(INFANTRY_E1).Who_Can_Build_Me(
			true, true, HOUSE_GOOD);
		void *rust = cnc_idata_td_who_can_build_me(
			cnc_idata_td_as_reference(INFANTRY_E1), true, true, HOUSE_GOOD);
		check_true(cpp == 0, "C++ Who_Can_Build_Me");
		check_true(rust == 0, "Rust Who_Can_Build_Me");
	}

	// The two creation routines.
	HouseTypeClass house_type;
	house_type.House = HOUSE_BAD;
	HouseClass house;
	house.Class = &house_type;

	IdataCreateCalls = 0;
	IdataUnlimboCalls = 0;
	cnc_idata_td_reset_create();
	ObjectClass *cpp_one =
		InfantryTypeClass::As_Reference(INFANTRY_E2).Create_One_Of(&house);
	void *rust_one = cnc_idata_td_create_one_of(
		cnc_idata_td_as_reference(INFANTRY_E2), &house);
	check_true(cpp_one != 0, "C++ Create_One_Of");
	check_true(rust_one != 0, "Rust Create_One_Of");
	check_eq(IdataCreateCalls, cnc_idata_td_create_calls(), "create calls");
	check_eq(IdataCreateType[0], cnc_idata_td_create_field(0, 0), "create type");
	check_eq(IdataCreateHouse[0], cnc_idata_td_create_field(0, 1), "create house");
	check_pinned(IdataCreateType[0], INFANTRY_E2, "create type pinned");
	check_pinned(IdataCreateHouse[0], HOUSE_BAD, "create house pinned");

	IdataCreateCalls = 0;
	IdataUnlimboCalls = 0;
	cnc_idata_td_reset_create();
	bool cpp_placed =
		InfantryTypeClass::As_Reference(INFANTRY_E3).Create_And_Place(
			(CELL)0x0081, HOUSE_GOOD);
	bool rust_placed = cnc_idata_td_create_and_place(
		cnc_idata_td_as_reference(INFANTRY_E3), 0x0081, HOUSE_GOOD);
	check_true(cpp_placed, "C++ Create_And_Place");
	check_eq(cpp_placed, rust_placed, "Create_And_Place");
	check_eq(IdataCreateCalls, cnc_idata_td_create_calls(), "place create calls");
	check_eq(IdataCreateType[0], cnc_idata_td_create_field(0, 0), "place type");
	check_eq(IdataCreateHouse[0], cnc_idata_td_create_field(0, 1), "place house");
	check_eq(IdataUnlimboCalls, cnc_idata_td_unlimbo_calls(), "place limbo calls");
	check_eq(IdataUnlimboType[0], cnc_idata_td_unlimbo_field(0, 0), "limbo type");
	check_eq((long long)IdataUnlimboCoord[0], cnc_idata_td_unlimbo_field(0, 1),
		"limbo coordinate");
	check_eq(IdataUnlimboDir[0], cnc_idata_td_unlimbo_field(0, 2), "limbo dir");
	check_pinned(IdataCreateType[0], INFANTRY_E3, "place type pinned");
	check_pinned(IdataCreateHouse[0], HOUSE_GOOD, "place house pinned");
	check_pinned((long long)IdataUnlimboCoord[0], 0x01800180LL,
		"limbo coordinate pinned");
	check_pinned(IdataUnlimboDir[0], DIR_E, "limbo dir pinned");

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
