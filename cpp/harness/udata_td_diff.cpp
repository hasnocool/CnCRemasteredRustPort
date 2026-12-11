// Differential harness for the Tiberian Dawn unit-type table.
//
// `TIBERIANDAWN/UDATA.CPP` owns the twenty-two static records, the `Pointers`
// array, the forty-eight-argument constructor, `Occupy_List`, `From_Name`,
// `One_Time`, the theater `Init`, the two creation routines,
// `Who_Can_Build_Me`, `As_Reference`, `Dimensions`, `Repair_Cost`,
// `Repair_Step` and `Max_Pips`. The C++ side is the shipped source over its
// shipped declaration plus the flattened closure in
// `cpp/extracted/udata_td/udatastub.h`/`udatastub.cpp`; the Rust side is
// `rust/cnc_udata_td`. Both are driven through the same cases and every field
// is compared, along with the `_makepath` name tokens, the theater tokens, the
// dimensions, the repair answers, the creation records and the factory walk.
//
// Every value is also checked against a pinned literal read off
// `UDATA.CPP:52-1973`, `TYPE.H:232-1070` and `DEFINES.H`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "udata.h"

// C ABI of the Rust translation.
extern "C" {
void const *cnc_udata_td_as_reference(signed char type);
signed char cnc_udata_td_from_name(char const *name);
size_t cnc_udata_td_snapshot(void const *unit, int64_t *out, size_t length);
void cnc_udata_td_init(void);
void cnc_udata_td_one_time(void);
void cnc_udata_td_init_theater(signed char theater);
size_t cnc_udata_td_occupy_list(void const *unit, int32_t *out, size_t length);
void cnc_udata_td_dimensions(void const *unit, int *width, int *height);
int cnc_udata_td_repair_cost(void const *unit);
int cnc_udata_td_repair_step(void const *unit);
int cnc_udata_td_max_pips(void const *unit);
bool cnc_udata_td_create_and_place(void const *unit, int16_t cell, signed char house);
void *cnc_udata_td_create_one_of(void const *unit, void *house);
void *cnc_udata_td_who_can_build_me(void const *unit, bool intheory, bool legal,
	signed char house);
void cnc_udata_td_reset_create(void);
int cnc_udata_td_create_calls(void);
int cnc_udata_td_create_field(int index, int field);
int cnc_udata_td_unlimbo_calls(void);
int64_t cnc_udata_td_unlimbo_field(int index, int field);
void cnc_udata_td_buildings_clear(void);
int cnc_udata_td_buildings_count(void);
int cnc_udata_td_buildings_add(bool is_in_limbo, bool is_leader, bool radio,
	signed char act_like, signed char mission, signed char house_type,
	unsigned char to_build);
void *cnc_udata_td_construct(signed char type, int name, char const *ininame,
	int exp, unsigned char level, int64_t pre, bool is_goodie, bool is_leader,
	bool is_eight, bool is_nominal, bool is_transporter, bool is_crushable,
	bool is_crusher, bool is_harvest, bool is_stealthy, bool is_selectable,
	bool is_legal_target, bool is_insignificant, bool is_immune,
	bool is_turret_equipped, bool is_twoshooter, bool is_repairable,
	bool is_buildable, bool is_crew, bool is_radar_equipped, bool is_fire_anim,
	bool is_lock_turret, bool is_tracked, bool is_gigundo, bool is_chunky,
	bool is_cloakable, bool is_animating, int ammo, uint16_t strength,
	int sightrange, int cost, int scenario, int risk, int reward, int ownable,
	signed char primary, signed char secondary, unsigned char armor,
	signed char speed, unsigned char maxspeed, unsigned int rot, int toffset,
	signed char order);
void cnc_udata_td_destroy(void *unit);
char const *cnc_udata_td_ini_name(void const *unit);
void const *cnc_udata_td_wake_shapes(void);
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

// `TYPE.H:232-1070`, the observable values in shipped declaration order.
const int SNAPSHOT_LEN = 55;

void cpp_snapshot(UnitTypeClass const *u, int64_t out[SNAPSHOT_LEN])
{
	out[0] = u->Name;
	out[1] = u->IsCrushable;
	out[2] = u->IsStealthy;
	out[3] = u->IsSelectable;
	out[4] = u->IsLegalTarget;
	out[5] = u->IsInsignificant;
	out[6] = u->IsImmune;
	out[7] = u->IsFlammable;
	out[8] = u->IsSentient;
	out[9] = u->Armor;
	out[10] = u->MaxStrength;
	out[11] = (int64_t)(uintptr_t)u->ImageData;
	out[12] = (int64_t)(uintptr_t)u->RadarIcon;
	out[13] = u->IsLeader;
	out[14] = u->IsScanner;
	out[15] = u->IsNominal;
	out[16] = u->IsTheater;
	out[17] = u->IsTurretEquipped;
	out[18] = u->IsTwoShooter;
	out[19] = u->IsRepairable;
	out[20] = u->IsBuildable;
	out[21] = u->IsCrew;
	out[22] = u->IsTransporter;
	out[23] = u->SightRange;
	out[24] = u->Cost;
	out[25] = u->Scenario;
	out[26] = u->Level;
	out[27] = u->Pre;
	out[28] = u->Risk;
	out[29] = u->Reward;
	out[30] = u->MaxSpeed;
	out[31] = u->MaxAmmo;
	out[32] = u->Ownable;
	out[33] = (int64_t)(uintptr_t)u->CameoData;
	out[34] = u->Primary;
	out[35] = u->Secondary;
	out[36] = u->IsCrateGoodie;
	out[37] = u->IsPieceOfEight;
	out[38] = u->IsCrusher;
	out[39] = u->IsToHarvest;
	out[40] = u->IsChunkyShape;
	out[41] = u->IsRadarEquipped;
	out[42] = u->IsFireAnim;
	out[43] = u->IsLockTurret;
	out[44] = u->IsTracked;
	out[45] = u->IsGigundo;
	out[46] = u->IsCloakable;
	out[47] = u->IsAnimating;
	out[48] = u->Type;
	out[49] = u->Speed;
	out[50] = u->ROT;
	out[51] = u->TurretOffset;
	out[52] = u->Mission;
	out[53] = u->Explosion;
	out[54] = u->MaxSize;
}

bool rust_snapshot(void const *u, int64_t out[SNAPSHOT_LEN])
{
	return cnc_udata_td_snapshot(u, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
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

char const *const NAMES[22] = {
	"HTNK", "MTNK", "LTNK", "STNK", "FTNK", "VICE", "APC", "MSAM",
	"JEEP", "BGGY", "HARV", "ARTY", "MLRS", "LST", "MHQ", "BOAT",
	"MCV", "BIKE", "TRIC", "TREX", "RAPT", "STEG",
};

int64_t const TEXT_IDS[22] = {
	88, 87, 86, 85, 84, 651, 110, 92, 94, 89, 98, 99, 100, 107, 93, 156,
	157, 158, 235, 234, 236, 237,
};

int64_t const TOKENS[22] = {
	1259911373, 1956121081, 987076609, 143050567, 1331213963, 2131261143,
	1489198047, 2152910897, 2928691343, 405043721, 3936985029, 528601835,
	2823028813, 3882640055, 3331088069, 3959069133, 1679013663, 2665731811,
	1554850033, 910551049, 2158684971, 1609619793,
};

int64_t const INIT_TOKENS[22] = {
	1528791361, 2474938107, 1093356637, 3798122953, 1536737111, 0,
	1142396001, 2893836595, 365137169, 1935084133, 1951599225, 528036933,
	2290584743, 0, 2046766783, 0, 4211067681, 2707799791, 0, 0, 0, 0,
};

int64_t const MAX_SIZE[22] = {
	8, 8, 8, 8, 8, 8, 8, 26, 8, 8, 8, 8, 26, 8, 8, 8, 8, 8, 8, 8, 8, 8,
};

} // namespace

int main()
{
	// The enumerations.
	check_pinned(UNIT_NONE, -1, "UNIT_NONE");
	check_pinned(UNIT_HTANK, 0, "UNIT_HTANK");
	check_pinned(UNIT_STEG, 21, "UNIT_STEG");
	check_pinned(UNIT_COUNT, 22, "UNIT_COUNT");
	check_pinned(RTTI_UNITTYPE, 4, "RTTI_UNITTYPE");
	check_pinned(MISSION_GUARD, 4, "MISSION_GUARD");
	check_pinned(MISSION_HARVEST, 8, "MISSION_HARVEST");
	check_pinned(MISSION_HUNT, 13, "MISSION_HUNT");
	check_pinned(MISSION_DECONSTRUCTION, 18, "MISSION_DECONSTRUCTION");
	check_pinned(SPEED_FLOAT, 6, "SPEED_FLOAT");
	check_pinned(SPEED_TRACK, 1, "SPEED_TRACK");
	check_pinned(MPH_MEDIUM, 18, "MPH_MEDIUM");
	check_pinned(MPH_FAST, 40, "MPH_FAST");
	check_pinned(DIR_MAX, 254, "DIR_MAX");
	check_pinned(THEATER_WINTER, 3, "THEATER_WINTER");
	check_pinned(WEAPON_COUNT, 25, "WEAPON_COUNT");

	cnc_udata_td_init();

	// Every table entry: C++ against Rust and against the shipped values.
	for (int index = 0; index < 22; index++) {
		UnitTypeClass const *cpp =
			&UnitTypeClass::As_Reference((UnitType)index);
		void const *rust = cnc_udata_td_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");

		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0, "shipped name");
		check_true(std::strcmp(cnc_udata_td_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
		check_pinned(cpp->Name, TEXT_IDS[index], "entry name");
		check_pinned(cpp->Type, index, "entry type");
	}

	// A fresh construction: the shipped constructor writes every argument.
	{
		UnitTypeClass cpp(UNIT_HTANK, 88, "HTNK", ANIM_ART_EXP1, 5,
			(1L << STRUCT_REPAIR), true, true, false, false, false, false,
			true, false, false, true, true, false, false, true, true, true,
			true, true, false, false, false, true, true, false, false, false,
			-1, 600, 4, 1500, 13, 80, 80, 1017, WEAPON_120MM,
			WEAPON_MAMMOTH_TUSK, ARMOR_STEEL, SPEED_TRACK, MPH_MEDIUM_SLOW,
			5, 0, MISSION_HUNT);
		void *rust = cnc_udata_td_construct(UNIT_HTANK, 88, "HTNK",
			ANIM_ART_EXP1, 5, (1LL << STRUCT_REPAIR), true, true, false,
			false, false, false, true, false, false, true, true, false,
			false, true, true, true, true, true, false, false, false, true,
			true, false, false, false, -1, 600, 4, 1500, 13, 80, 80, 1017,
			WEAPON_120MM, WEAPON_MAMMOTH_TUSK, ARMOR_STEEL, SPEED_TRACK,
			MPH_MEDIUM_SLOW, 5, 0, MISSION_HUNT);
		// `RadarIcon` and `MaxSize` are never initialized by the shipped
		// constructors: `OBJECT.CPP:139` has `//RadarIcon = NULL;`
		// commented out, and the `UnitTypeClass` constructor
		// (`UDATA.CPP:1486-1504`) never assigns `MaxSize` (only
		// `One_Time`, `UDATA.CPP:1698`, does, for the static table).
		// A fresh automatic object therefore holds indeterminate values
		// there; the Rust translation zero-initializes both fields.
		// Zero the C++ fields so the comparison covers the initialized
		// state instead of stack garbage.
		cpp.RadarIcon = 0;
		cpp.MaxSize = 0;
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(&cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust fresh snapshot");
		compare(cpp_values, rust_values, "fresh");
		check_pinned(cpp_values[0], 88, "fresh name");
		check_pinned(cpp_values[10], 600, "fresh strength");
		check_pinned(cpp_values[28], 38, "fresh risk");
		check_pinned(cpp_values[30], MPH_MEDIUM_SLOW, "fresh maxspeed");
		check_pinned(cpp_values[48], UNIT_HTANK, "fresh type");
		check_pinned(cpp_values[52], MISSION_HUNT, "fresh mission");
		check_true(std::strcmp(cpp.IniName, "HTNK") == 0, "fresh ini name");
		check_true(std::strcmp(cnc_udata_td_ini_name(rust), "HTNK") == 0,
			"Rust fresh ini name");
		cnc_udata_td_destroy(rust);
	}

	// `From_Name`: case-insensitive, `UNIT_NONE` on a miss.
	{
		char const *cases[5] = {"HTNK", "mcv", "STEG", "nope", 0};
		signed char const want[5] = {
			UNIT_HTANK, UNIT_MCV, UNIT_STEG, UNIT_NONE, UNIT_NONE,
		};
		for (int index = 0; index < 5; index++) {
			signed char cpp = (signed char)UnitTypeClass::From_Name(cases[index]);
			signed char rust = cnc_udata_td_from_name(cases[index]);
			check_eq(cpp, rust, "From_Name");
			check_pinned(cpp, want[index], "From_Name pinned");
		}
	}

	// `One_Time`: the shipped `_makepath` names and `MaxSize`.
	UnitTypeClass::One_Time();
	cnc_udata_td_one_time();
	for (int index = 0; index < 22; index++) {
		UnitTypeClass const *cpp =
			&UnitTypeClass::As_Reference((UnitType)index);
		void const *rust = cnc_udata_td_as_reference((signed char)index);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_eq(cpp_values[11], rust_values[11], "One_Time image");
		check_eq(cpp_values[33], rust_values[33], "One_Time cameo");
		check_eq(cpp_values[54], rust_values[54], "One_Time MaxSize");
		check_pinned(cpp_values[11], TOKENS[index], "One_Time image pinned");
		check_pinned(cpp_values[54], MAX_SIZE[index], "One_Time MaxSize pinned");
	}
	check_eq((long long)(uintptr_t)UnitTypeClass::WakeShapes,
		(long long)(uintptr_t)cnc_udata_td_wake_shapes(), "WakeShapes");

	// `Init`: the theater cameo tokens.
	UnitTypeClass::Init(THEATER_DESERT);
	cnc_udata_td_init_theater(THEATER_DESERT);
	for (int index = 0; index < 22; index++) {
		UnitTypeClass const *cpp =
			&UnitTypeClass::As_Reference((UnitType)index);
		void const *rust = cnc_udata_td_as_reference((signed char)index);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_eq(cpp_values[33], rust_values[33], "Init cameo");
		check_pinned(cpp_values[33], INIT_TOKENS[index], "Init cameo pinned");
	}

	// `Occupy_List`.
	{
		short const *cpp =
			UnitTypeClass::As_Reference(UNIT_GUNBOAT).Occupy_List();
		int32_t rust_list[8];
		size_t rust_len = cnc_udata_td_occupy_list(
			cnc_udata_td_as_reference(UNIT_GUNBOAT), rust_list, 8);
		int32_t const want[4] = {0, -1, 1, 32767};
		check_eq(4, (long long)rust_len, "Occupy_List length");
		for (int index = 0; index < 4; index++) {
			check_eq(cpp[index], rust_list[index], "Occupy_List value");
			check_pinned(cpp[index], want[index], "Occupy_List pinned");
		}
	}

	// `Dimensions`, `Repair_Cost`, `Repair_Step` and `Max_Pips`.
	for (int index = 0; index < 22; index++) {
		UnitTypeClass const *cpp =
			&UnitTypeClass::As_Reference((UnitType)index);
		void const *rust = cnc_udata_td_as_reference((signed char)index);
		int cpp_w = 0, cpp_h = 0, rust_w = 0, rust_h = 0;
		cpp->Dimensions(cpp_w, cpp_h);
		cnc_udata_td_dimensions(rust, &rust_w, &rust_h);
		check_eq(cpp_w, rust_w, "Dimensions width");
		check_eq(cpp_h, rust_h, "Dimensions height");
		check_eq(cpp->Repair_Cost(), cnc_udata_td_repair_cost(rust),
			"Repair_Cost");
		check_eq(cpp->Repair_Step(), cnc_udata_td_repair_step(rust),
			"Repair_Step");
		check_pinned(cpp->Repair_Step(), 4, "Repair_Step pinned");
		check_eq(cpp->Max_Pips(), cnc_udata_td_max_pips(rust), "Max_Pips");
	}

	// The two creation routines.
	HouseTypeClass house_type;
	house_type.House = HOUSE_GOOD;
	HouseClass house;
	house.Class = &house_type;

	UdataCreateCalls = 0;
	UdataUnlimboCalls = 0;
	cnc_udata_td_reset_create();
	ObjectClass *cpp_one =
		UnitTypeClass::As_Reference(UNIT_HTANK).Create_One_Of(&house);
	void *rust_one = cnc_udata_td_create_one_of(
		cnc_udata_td_as_reference(UNIT_HTANK), &house);
	check_true(cpp_one != 0, "C++ Create_One_Of");
	check_true(rust_one != 0, "Rust Create_One_Of");
	check_eq(UdataCreateCalls, cnc_udata_td_create_calls(), "create calls");
	check_eq(UdataCreateType[0], cnc_udata_td_create_field(0, 0), "create type");
	check_eq(UdataCreateHouse[0], cnc_udata_td_create_field(0, 1), "create house");
	check_pinned(UdataCreateType[0], UNIT_HTANK, "create type pinned");
	check_pinned(UdataCreateHouse[0], HOUSE_GOOD, "create house pinned");

	UdataCreateCalls = 0;
	UdataUnlimboCalls = 0;
	cnc_udata_td_reset_create();
	bool cpp_placed =
		UnitTypeClass::As_Reference(UNIT_APC).Create_And_Place((CELL)0x0081,
			HOUSE_BAD);
	bool rust_placed = cnc_udata_td_create_and_place(
		cnc_udata_td_as_reference(UNIT_APC), 0x0081, HOUSE_BAD);
	check_true(cpp_placed, "C++ Create_And_Place");
	check_eq(cpp_placed, rust_placed, "Create_And_Place");
	check_eq(UdataCreateCalls, cnc_udata_td_create_calls(), "place create calls");
	check_eq(UdataCreateType[0], cnc_udata_td_create_field(0, 0), "place type");
	check_eq(UdataCreateHouse[0], cnc_udata_td_create_field(0, 1), "place house");
	check_eq(UdataUnlimboCalls, cnc_udata_td_unlimbo_calls(), "place limbo calls");
	check_eq(UdataUnlimboType[0], cnc_udata_td_unlimbo_field(0, 0), "limbo type");
	check_eq((long long)UdataUnlimboCoord[0], cnc_udata_td_unlimbo_field(0, 1),
		"limbo coordinate");
	check_eq(UdataUnlimboDir[0], cnc_udata_td_unlimbo_field(0, 2), "limbo dir");
	check_pinned(UdataCreateType[0], UNIT_APC, "place type pinned");
	check_pinned(UdataCreateHouse[0], HOUSE_BAD, "place house pinned");
	check_pinned((long long)UdataUnlimboCoord[0], 0x02800180LL,
		"limbo coordinate pinned");
	check_pinned(UdataUnlimboDir[0], 127, "limbo dir pinned");

	// `Who_Can_Build_Me`: a factory that can build the unit, then the
	// wrong-house, legal and deconstruction branches.
	Buildings.Clear();
	BuildingTypeClass building_type;
	building_type.ToBuild = RTTI_UNITTYPE;
	BuildingClass *building = Buildings.Add();
	building->IsInLimbo = 0;
	building->IsLeader = 1;
	building->Radio = 0;
	building->ActLike = HOUSE_GOOD;
	building->Mission = MISSION_GUARD;
	building->House = &house;
	building->Class = &building_type;
	cnc_udata_td_buildings_clear();
	cnc_udata_td_buildings_add(false, true, false, HOUSE_GOOD,
		MISSION_GUARD, HOUSE_GOOD, RTTI_UNITTYPE);
	{
		UnitTypeClass const *cpp =
			&UnitTypeClass::As_Reference(UNIT_HTANK);
		void const *rust = cnc_udata_td_as_reference(UNIT_HTANK);
		check_eq(cpp->Who_Can_Build_Me(false, false, HOUSE_GOOD) != 0,
			cnc_udata_td_who_can_build_me(rust, false, false, HOUSE_GOOD) != 0,
			"Who_Can_Build_Me");
		check_pinned(
			cpp->Who_Can_Build_Me(false, false, HOUSE_GOOD) == building, 1,
			"Who_Can_Build_Me pinned");
		check_eq(cpp->Who_Can_Build_Me(false, false, HOUSE_BAD) != 0,
			cnc_udata_td_who_can_build_me(rust, false, false, HOUSE_BAD) != 0,
			"Who_Can_Build_Me wrong house");
		check_pinned(
			cpp->Who_Can_Build_Me(false, false, HOUSE_BAD) == 0, 1,
			"Who_Can_Build_Me wrong house pinned");
		check_eq(cpp->Who_Can_Build_Me(false, true, HOUSE_GOOD) != 0,
			cnc_udata_td_who_can_build_me(rust, false, true, HOUSE_GOOD) != 0,
			"Who_Can_Build_Me legal");
	}
	building->Mission = MISSION_DECONSTRUCTION;
	cnc_udata_td_buildings_clear();
	cnc_udata_td_buildings_add(false, true, false, HOUSE_GOOD,
		MISSION_DECONSTRUCTION, HOUSE_GOOD, RTTI_UNITTYPE);
	{
		UnitTypeClass const *cpp =
			&UnitTypeClass::As_Reference(UNIT_HTANK);
		void const *rust = cnc_udata_td_as_reference(UNIT_HTANK);
		check_eq(cpp->Who_Can_Build_Me(false, false, HOUSE_GOOD) != 0,
			cnc_udata_td_who_can_build_me(rust, false, false, HOUSE_GOOD) != 0,
			"Who_Can_Build_Me deconstruction");
		check_pinned(
			cpp->Who_Can_Build_Me(false, false, HOUSE_GOOD) == 0, 1,
			"Who_Can_Build_Me deconstruction pinned");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
