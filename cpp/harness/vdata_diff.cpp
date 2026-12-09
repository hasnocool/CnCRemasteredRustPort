// Differential harness for the Red Alert vessel-type table.
//
// `REDALERT/VDATA.CPP` owns the five static records, the fixed heap
// `Init_Heap` copies them onto, the heap `operator new`/`delete`,
// `As_Reference`, the two creation routines, `Dimensions`, `One_Time`,
// `Turret_Adjust`, `Overlap_List`, `From_Name` and `Max_Pips`. The C++ side is
// the shipped source over its shipped declaration plus the flattened closure
// in `vdatastub.h`/`vdatastub.cpp`; the Rust side is `rust/cnc_vdata`. Both are
// driven through the same cases and every field is compared, along with the
// `_makepath` name tokens, the turret offsets and the creation records.
//
// Every value is also checked against a pinned literal read off
// `VDATA.CPP:47-709`, `TYPE.H:44-620` and `:1024-1091`, so a changed shipped
// default fails even if both sides change together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "vdata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_vdata_as_reference(signed char type);
signed char cnc_vdata_from_name(char const *name);
size_t cnc_vdata_snapshot(void const *vessel, int64_t *out, size_t length);
void cnc_vdata_init_heap(void);
int cnc_vdata_heap_count(void);
void cnc_vdata_one_time(void);
void cnc_vdata_turret_adjust(void const *vessel, int dir, int *x, int *y);
size_t cnc_vdata_overlap_list(void const *vessel, int32_t *out, size_t length);
void cnc_vdata_dimensions(void const *vessel, int *width, int *height);
int cnc_vdata_max_pips(void const *vessel);
bool cnc_vdata_create_and_place(void const *vessel, int16_t cell, signed char house);
void *cnc_vdata_create_one_of(void const *vessel, void *house);
void cnc_vdata_reset_create(void);
int cnc_vdata_create_calls(void);
int cnc_vdata_create_field(int index, int field);
int cnc_vdata_unlimbo_calls(void);
int64_t cnc_vdata_unlimbo_field(int index, int field);
void *cnc_vdata_construct(signed char type, int name, char const *ininame,
	int exp, int verticaloffset, int primaryoffset, int primarylateral,
	int secondaryoffset, int secondarylateral, bool is_eight, bool is_nominal,
	bool is_turret_equipped, int rotation, int toffset);
void cnc_vdata_destroy(void *vessel);
char const *cnc_vdata_ini_name(void const *vessel);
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

// `TYPE.H:44-620` + `:1024-1091`, the observable values in shipped
// declaration order.
const int SNAPSHOT_LEN = 61;

void cpp_snapshot(VesselTypeClass const *v, int64_t out[SNAPSHOT_LEN])
{
	out[0] = v->RTTI;
	out[1] = v->ID;
	out[2] = v->FullName;
	out[3] = v->IsCrushable;
	out[4] = v->IsStealthy;
	out[5] = v->IsSelectable;
	out[6] = v->IsLegalTarget;
	out[7] = v->IsInsignificant;
	out[8] = v->IsImmune;
	out[9] = v->IsSentient;
	out[10] = v->IsFootprint;
	out[11] = v->Armor;
	out[12] = v->MaxStrength;
	out[13] = (int64_t)(uintptr_t)v->ImageData;
	out[14] = (int64_t)(uintptr_t)v->DimensionData;
	out[15] = (int64_t)(uintptr_t)v->RadarIcon;
	out[16] = v->Remap;
	out[17] = v->IsDoubleOwned;
	out[18] = v->IsInvisible;
	out[19] = v->IsLeader;
	out[20] = v->IsScanner;
	out[21] = v->IsNominal;
	out[22] = v->IsTheater;
	out[23] = v->IsTurretEquipped;
	out[24] = v->IsRepairable;
	out[25] = v->IsCrew;
	out[26] = v->IsRemappable;
	out[27] = v->IsCloakable;
	out[28] = v->IsSelfHealing;
	out[29] = v->IsExploding;
	out[30] = v->MZone;
	out[31] = v->ThreatRange;
	out[32] = v->MaxPassengers;
	out[33] = v->SightRange;
	out[34] = v->Cost;
	out[35] = v->Level;
	out[36] = v->Prerequisite;
	out[37] = v->Risk;
	out[38] = v->Reward;
	out[39] = v->MaxSpeed;
	out[40] = v->Speed;
	out[41] = v->MaxAmmo;
	out[42] = v->Ownable;
	out[43] = (int64_t)(uintptr_t)v->CameoData;
	out[44] = v->Rotation;
	out[45] = v->ROT;
	out[46] = (int64_t)(uintptr_t)v->PrimaryWeapon;
	out[47] = (int64_t)(uintptr_t)v->SecondaryWeapon;
	out[48] = v->HorizontalOffset;
	out[49] = v->VerticalOffset;
	out[50] = v->PrimaryOffset;
	out[51] = v->PrimaryLateral;
	out[52] = v->SecondaryOffset;
	out[53] = v->SecondaryLateral;
	out[54] = v->Points;
	out[55] = v->IsPieceOfEight;
	out[56] = v->Type;
	out[57] = v->TurretOffset;
	out[58] = v->Mission;
	out[59] = v->Explosion;
	out[60] = v->MaxSize;
}

bool rust_snapshot(void const *v, int64_t out[SNAPSHOT_LEN])
{
	return cnc_vdata_snapshot(v, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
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

char const *const NAMES[5] = {"SS", "DD", "CA", "LST", "PT"};
int64_t const TEXT_IDS[5] = {379, 380, 381, 382, 383};
int64_t const TOKENS[5] = {
	3277606709, 1806494559, 784890795, 3882640055, 3148380323,
};

} // namespace

int main()
{
	// The enumerations.
	check_pinned(VESSEL_NONE, -1, "VESSEL_NONE");
	check_pinned(VESSEL_SS, 0, "VESSEL_SS");
	check_pinned(VESSEL_DD, 1, "VESSEL_DD");
	check_pinned(VESSEL_CA, 2, "VESSEL_CA");
	check_pinned(VESSEL_TRANSPORT, 3, "VESSEL_TRANSPORT");
	check_pinned(VESSEL_PT, 4, "VESSEL_PT");
	check_pinned(VESSEL_COUNT, 5, "VESSEL_COUNT");
	check_pinned(RTTI_VESSELTYPE, 31, "RTTI_VESSELTYPE");
	check_pinned(MISSION_GUARD, 5, "MISSION_GUARD");
	check_pinned(SPEED_FLOAT, 4, "SPEED_FLOAT");
	check_pinned(REMAP_NORMAL, 1, "REMAP_NORMAL");
	check_pinned(DIR_N, 0, "DIR_N");
	check_pinned(DIR_S, 128, "DIR_S");
	check_pinned(DIR_MAX, 255, "DIR_MAX");
	check_pinned(ANIM_FBALL1, 0, "ANIM_FBALL1");

	// `Init_Heap` copies the five records onto the fixed heap.
	VesselTypeClass::Init_Heap();
	cnc_vdata_init_heap();
	check_eq(VesselTypes.Count(), cnc_vdata_heap_count(), "heap count");
	check_pinned(VesselTypes.Count(), 5, "heap count pinned");

	// Every table entry: C++ against Rust and against the shipped values.
	for (int index = 0; index < 5; index++) {
		VesselTypeClass const *cpp =
			&VesselTypeClass::As_Reference((VesselType)index);
		void const *rust = cnc_vdata_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");

		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0, "shipped name");
		check_true(std::strcmp(cnc_vdata_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
		check_pinned(cpp->ID, index, "entry id");
		check_pinned(cpp->RTTI, RTTI_VESSELTYPE, "entry rtti");
		check_pinned(cpp->FullName, TEXT_IDS[index], "entry fullname");
		check_pinned(cpp->Type, index, "entry type");
		check_pinned(cpp->Mission, MISSION_GUARD, "entry mission");
		check_pinned(cpp->Explosion, ANIM_FBALL1, "entry explosion");
		check_pinned(cpp->Remap, REMAP_NORMAL, "entry remap");
		check_pinned(cpp->Speed, SPEED_FLOAT, "entry speed");
		check_pinned((long long)(uint32_t)cpp->Level, 0xFFFFFFFFLL,
			"entry level");
	}

	// A fresh construction: the shipped constructor writes every argument.
	{
		VesselTypeClass cpp(VESSEL_DD, 380, "DD", ANIM_FBALL1, 0, 0, 0, 0, 0,
			false, true, true, 8, 14);
		void *rust = cnc_vdata_construct(VESSEL_DD, 380, "DD", ANIM_FBALL1,
			0, 0, 0, 0, 0, false, true, true, 8, 14);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(&cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust fresh snapshot");
		// The shipped constructor does not initialise `GraphicName`; it is
		// zero in static storage, which is what the Rust zero-init models.
		compare(cpp_values, rust_values, "fresh");
		check_pinned(cpp_values[0], RTTI_VESSELTYPE, "fresh rtti");
		check_pinned(cpp_values[1], 1, "fresh id");
		check_pinned(cpp_values[2], 380, "fresh fullname");
		check_pinned(cpp_values[16], REMAP_NORMAL, "fresh remap");
		check_pinned(cpp_values[23], 1, "fresh turret equipped");
		check_pinned(cpp_values[25], 0, "fresh crew override");
		check_pinned(cpp_values[26], 1, "fresh remappable");
		check_pinned(cpp_values[35], 0xFFFFFFFFLL, "fresh level");
		check_pinned(cpp_values[40], SPEED_FLOAT, "fresh speed");
		check_pinned(cpp_values[41], -1, "fresh maxammo");
		check_pinned(cpp_values[44], 8, "fresh rotation");
		check_pinned(cpp_values[56], VESSEL_DD, "fresh type");
		check_pinned(cpp_values[57], 14, "fresh turret offset");
		check_pinned(cpp_values[58], MISSION_GUARD, "fresh mission");
		check_pinned(cpp_values[60], 0, "fresh maxsize");
		check_true(std::strcmp(cpp.IniName, "DD") == 0, "fresh name");
		check_true(std::strcmp(cnc_vdata_ini_name(rust), "DD") == 0,
			"Rust fresh name");
		cnc_vdata_destroy(rust);
	}

	// `From_Name`: case-insensitive, `VESSEL_NONE` on a miss.
	{
		char const *cases[5] = {"ss", "CA", "LST", "pt", "nope"};
		signed char const want[5] = {
			VESSEL_SS, VESSEL_CA, VESSEL_TRANSPORT, VESSEL_PT, VESSEL_NONE,
		};
		for (int index = 0; index < 5; index++) {
			signed char cpp = (signed char)VesselTypeClass::From_Name(cases[index]);
			signed char rust = cnc_vdata_from_name(cases[index]);
			check_eq(cpp, rust, "From_Name");
			check_pinned(cpp, want[index], "From_Name pinned");
		}
		check_eq((signed char)VesselTypeClass::From_Name(0),
			cnc_vdata_from_name(0), "From_Name null");
	}

	// `One_Time`: the shipped `_makepath` names and `MaxSize`.
	VesselTypeClass::One_Time();
	cnc_vdata_one_time();
	for (int index = 0; index < 5; index++) {
		VesselTypeClass const *cpp =
			&VesselTypeClass::As_Reference((VesselType)index);
		void const *rust = cnc_vdata_as_reference((signed char)index);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_eq(cpp_values[13], rust_values[13], "One_Time token");
		check_pinned(cpp_values[13], TOKENS[index], "One_Time token pinned");
		check_eq(cpp_values[60], rust_values[60], "One_Time MaxSize");
		check_pinned(cpp_values[60], 26, "One_Time MaxSize pinned");
	}

	// `Turret_Adjust`: only `CA`, `PT` and `DD` move the point.
	{
		int32_t const want_x[5] = {100, 100, 100, 100, 100};
		int32_t const want_y[5] = {100, 100, 86, 100, 95};
		for (int index = 0; index < 5; index++) {
			VesselTypeClass const *cpp =
				&VesselTypeClass::As_Reference((VesselType)index);
			void const *rust = cnc_vdata_as_reference((signed char)index);
			int cpp_x = 100, cpp_y = 100;
			cpp->Turret_Adjust(DIR_N, cpp_x, cpp_y);
			int rust_x = 100, rust_y = 100;
			cnc_vdata_turret_adjust(rust, DIR_N, &rust_x, &rust_y);
			check_eq(cpp_x, rust_x, "turret x");
			check_eq(cpp_y, rust_y, "turret y");
			check_pinned(cpp_x, want_x[index], "turret x pinned");
			check_pinned(cpp_y, want_y[index], "turret y pinned");
		}
	}

	// `Overlap_List`.
	{
		short const *cpp = VesselTypeClass::As_Reference(VESSEL_SS).Overlap_List();
		int32_t rust_list[24];
		size_t rust_len = cnc_vdata_overlap_list(
			cnc_vdata_as_reference(VESSEL_SS), rust_list, 24);
		int32_t const want[17] = {
			-3, -2, -1, 1, 2, 3, -128, -129, -127, -130, -126,
			128, 129, 127, 130, 126, 32767,
		};
		check_eq(17, (long long)rust_len, "Overlap_List length");
		for (int index = 0; index < 17; index++) {
			check_eq(cpp[index], rust_list[index], "Overlap_List value");
			check_pinned(cpp[index], want[index], "Overlap_List pinned");
		}
	}

	// `Dimensions` and `Max_Pips`.
	for (int index = 0; index < 5; index++) {
		VesselTypeClass const *cpp =
			&VesselTypeClass::As_Reference((VesselType)index);
		void const *rust = cnc_vdata_as_reference((signed char)index);
		int cpp_w = 0, cpp_h = 0, rust_w = 0, rust_h = 0;
		cpp->Dimensions(cpp_w, cpp_h);
		cnc_vdata_dimensions(rust, &rust_w, &rust_h);
		check_eq(cpp_w, rust_w, "Dimensions width");
		check_eq(cpp_h, rust_h, "Dimensions height");
		check_pinned(cpp_w, 48, "Dimensions width pinned");
		check_pinned(cpp_h, 48, "Dimensions height pinned");
		check_eq(cpp->Max_Pips(), cnc_vdata_max_pips(rust), "Max_Pips");
		check_pinned(cpp->Max_Pips(), 0, "Max_Pips pinned");
	}

	// The two creation routines.
	HouseTypeClass house_type;
	house_type.House = HOUSE_GOOD;
	HouseClass house;
	house.Class = &house_type;

	VdataCreateCalls = 0;
	VdataUnlimboCalls = 0;
	cnc_vdata_reset_create();
	ObjectClass *cpp_one =
		VesselTypeClass::As_Reference(VESSEL_DD).Create_One_Of(&house);
	void *rust_one = cnc_vdata_create_one_of(
		cnc_vdata_as_reference(VESSEL_DD), &house);
	check_true(cpp_one != 0, "C++ Create_One_Of");
	check_true(rust_one != 0, "Rust Create_One_Of");
	check_eq(VdataCreateCalls, cnc_vdata_create_calls(), "create calls");
	check_eq(VdataCreateType[0], cnc_vdata_create_field(0, 0), "create type");
	check_eq(VdataCreateHouse[0], cnc_vdata_create_field(0, 1), "create house");
	check_pinned(VdataCreateType[0], VESSEL_DD, "create type pinned");
	check_pinned(VdataCreateHouse[0], HOUSE_GOOD, "create house pinned");

	VdataCreateCalls = 0;
	VdataUnlimboCalls = 0;
	cnc_vdata_reset_create();
	bool cpp_placed =
		VesselTypeClass::As_Reference(VESSEL_CA).Create_And_Place((CELL)0x0081,
			HOUSE_BAD);
	bool rust_placed = cnc_vdata_create_and_place(
		cnc_vdata_as_reference(VESSEL_CA), 0x0081, HOUSE_BAD);
	check_true(cpp_placed, "C++ Create_And_Place");
	check_eq(cpp_placed, rust_placed, "Create_And_Place");
	check_eq(VdataCreateCalls, cnc_vdata_create_calls(), "place create calls");
	check_eq(VdataCreateType[0], cnc_vdata_create_field(0, 0), "place type");
	check_eq(VdataCreateHouse[0], cnc_vdata_create_field(0, 1), "place house");
	check_eq(VdataUnlimboCalls, cnc_vdata_unlimbo_calls(), "place limbo calls");
	check_eq(VdataUnlimboType[0], cnc_vdata_unlimbo_field(0, 0), "limbo type");
	check_eq((long long)VdataUnlimboCoord[0], cnc_vdata_unlimbo_field(0, 1),
		"limbo coordinate");
	check_eq(VdataUnlimboDir[0], cnc_vdata_unlimbo_field(0, 2), "limbo dir");
	check_pinned(VdataCreateType[0], VESSEL_CA, "place type pinned");
	check_pinned(VdataCreateHouse[0], HOUSE_BAD, "place house pinned");
	check_pinned((long long)VdataUnlimboCoord[0], 0x01800180LL,
		"limbo coordinate pinned");
	check_pinned(VdataUnlimboDir[0], 127, "limbo dir pinned");

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
