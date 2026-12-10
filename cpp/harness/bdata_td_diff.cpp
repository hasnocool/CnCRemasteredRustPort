// Differential harness for the Tiberian Dawn building-type table.
//
// `TIBERIANDAWN/BDATA.CPP` owns the 65 live static records, the
// forty-eight-argument constructor, `One_Time`, `From_Name`, the factories,
// `Legal_Placement`, `Who_Can_Build_Me`, `Init`, and the type-level queries.
// The C++ side is the shipped source over its shipped declaration plus the
// flattened closure in `bdatastub.h`; the Rust side is
// `rust/cnc_bdata_td`. Every case is driven on both sides and compared.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include "bdata.h"

extern "C" {
size_t cnc_bdata_td_size();
char const *cnc_bdata_td_name(signed char);
size_t cnc_bdata_td_snapshot(signed char, int64_t *, size_t);
void cnc_bdata_td_one_time();
void cnc_bdata_td_init_theater(signed char);
signed char cnc_bdata_td_from_name(char const *);
int cnc_bdata_td_width(signed char);
int cnc_bdata_td_height(signed char);
void cnc_bdata_td_dimensions(signed char, int *, int *);
int cnc_bdata_td_repair_cost(signed char);
int cnc_bdata_td_repair_step(signed char);
unsigned cnc_bdata_td_occupy_hash(signed char, bool);
unsigned cnc_bdata_td_overlap_hash(signed char);
bool cnc_bdata_td_bib(signed char, signed char *, short *);
int cnc_bdata_td_max_pips(signed char);
int cnc_bdata_td_raw_cost(signed char);
int cnc_bdata_td_cost_of(signed char);
int cnc_bdata_td_full_name(signed char);
unsigned cnc_bdata_td_coord_fixup(signed char, unsigned);
int cnc_bdata_td_legal_placement(signed char, short);
void cnc_bdata_td_setup_who();
bool cnc_bdata_td_who_can_build(signed char, bool, bool, signed char);
bool cnc_bdata_td_create_and_place(signed char, short, signed char);
size_t cnc_bdata_td_create_one_of(signed char);
int cnc_bdata_td_create_calls();
int cnc_bdata_td_create_type(size_t);
int cnc_bdata_td_create_house(size_t);
int cnc_bdata_td_unlimbo_calls();
int cnc_bdata_td_unlimbo_type(size_t);
unsigned cnc_bdata_td_unlimbo_coord(size_t);
int cnc_bdata_td_unlimbo_dir(size_t);
void cnc_bdata_td_reset_record();
}

namespace {
int checks = 0;
int failures = 0;

static int64_t list_hash(short const * list)
{
	if (list == NULL) return 0;
	uint32_t hash = 2166136261U;
	for (int i = 0; i < 512; i++) {
		int v = (int)list[i];
		hash ^= (uint32_t)(v & 0xFF); hash *= 16777619U;
		hash ^= (uint32_t)((v >> 8) & 0xFF); hash *= 16777619U;
		if (v == 32767) break;
	}
	return (int64_t)hash;
}

static void snap(BuildingTypeClass const * b, int64_t * o)
{
	o[0]=(int64_t)b->Name;
	o[1]=(int64_t)b->IsCrushable; o[2]=(int64_t)b->IsStealthy; o[3]=(int64_t)b->IsSelectable;
	o[4]=(int64_t)b->IsLegalTarget; o[5]=(int64_t)b->IsInsignificant; o[6]=(int64_t)b->IsImmune;
	o[7]=(int64_t)b->IsFlammable; o[8]=(int64_t)b->IsSentient;
	o[9]=(int64_t)b->Armor; o[10]=(int64_t)b->MaxStrength;
	o[11]=(int64_t)(uintptr_t)b->ImageData; o[12]=(int64_t)(uintptr_t)b->RadarIcon;
	o[13]=(int64_t)b->IsLeader; o[14]=(int64_t)b->IsScanner; o[15]=(int64_t)b->IsNominal;
	o[16]=(int64_t)b->IsTheater; o[17]=(int64_t)b->IsTurretEquipped; o[18]=(int64_t)b->IsTwoShooter;
	o[19]=(int64_t)b->IsRepairable; o[20]=(int64_t)b->IsBuildable; o[21]=(int64_t)b->IsCrew;
	o[22]=(int64_t)b->IsTransporter;
	o[23]=(int64_t)b->SightRange; o[24]=(int64_t)b->Cost; o[25]=(int64_t)b->Scenario;
	o[26]=(int64_t)b->Level; o[27]=(int64_t)b->Pre; o[28]=(int64_t)b->Risk; o[29]=(int64_t)b->Reward;
	o[30]=(int64_t)b->MaxSpeed; o[31]=(int64_t)b->MaxAmmo; o[32]=(int64_t)b->Ownable;
	o[33]=(int64_t)(uintptr_t)b->CameoData; o[34]=(int64_t)b->Primary; o[35]=(int64_t)b->Secondary;
	o[36]=(int64_t)b->IsBibbed; o[37]=(int64_t)b->IsWall; o[38]=(int64_t)b->IsFactory;
	o[39]=(int64_t)b->IsSimpleDamage; o[40]=(int64_t)b->IsSturdy; o[41]=(int64_t)b->IsCaptureable;
	o[42]=(int64_t)b->IsRegulated; o[43]=(int64_t)b->IsUnsellable;
	o[44]=(int64_t)b->ToBuild; o[45]=(int64_t)b->ExitPoint;
	o[46]=b->ExitList ? (int64_t)b->ExitList[0] : 0;
	o[47]=(int64_t)b->Type; o[48]=(int64_t)b->CanEnter; o[49]=(int64_t)b->StartFace;
	o[50]=(int64_t)b->Capacity; o[51]=(int64_t)b->Power; o[52]=(int64_t)b->Drain;
	o[53]=(int64_t)b->Size;
	for (int i=0;i<6;i++){o[54+i*3]=(int64_t)b->Anims[i].Start;o[55+i*3]=(int64_t)b->Anims[i].Count;o[56+i*3]=(int64_t)b->Anims[i].Rate;}
	o[72]=list_hash(b->Occupy_List(false)); o[73]=list_hash(b->Overlap_List());
	o[74]=(int64_t)(uintptr_t)b->Get_Buildup_Data();
}

void check(bool ok, char const * what)
{
	checks++;
	if (!ok) { std::printf("FAIL %s\n", what); failures++; }
}
void check_eq(int64_t a, int64_t b, char const * what)
{
	checks++;
	if (a != b) { std::printf("FAIL %s: C++ %lld vs Rust %lld\n", what, (long long)a, (long long)b); failures++; }
}
void check_pinned(int64_t a, int64_t b, char const * what)
{
	checks++;
	if (a != b) { std::printf("FAIL pinned %s: %lld vs %lld\n", what, (long long)a, (long long)b); failures++; }
}
void compare_snap(int64_t const * cpp, int64_t const * rust, char const * what)
{
	for (int i = 0; i < 75; i++) {
		checks++;
		if (cpp[i] != rust[i]) {
			std::printf("FAIL %s[%d]: C++ %lld vs Rust %lld\n", what, i, (long long)cpp[i], (long long)rust[i]);
			failures++;
		}
	}
}

int64_t const PIN_SIZE[4] = {16, 40, 104, 248};
int64_t const PIN_ENUM[7] = {-1, 65, 0, 9, 6, 5, 4};
char const *const PIN_NAME[4] = {"WEAP", "PROC", "V01", "WOOD"};
int64_t const PIN_REF[][75] = {
    /* 0 */ {171, 0, 0, 1, 1, 0, 0, 0, 1, 2, 400, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 3, 2000, 5, 2, 128, 0, 86, 0, -1, 1017, 0, -1, -1, 1, 0, 1, 0, 0, 1, 0, 0, 4, 27263210, 191, 0, 0, 0, 0, 0, 30, 6, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 209042187, 3414777572, 0},
    /* 7 */ {117, 0, 0, 1, 1, 0, 0, 0, 1, 1, 900, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 4, 2000, 2, 1, 4096, 0, 55, 0, -1, 1019, 0, -1, -1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 7, 0, 0, 1000, 10, 40, 6, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1420510229, 2462674818, 0},
    /* 23 */ {118, 0, 1, 1, 1, 1, 0, 1, 1, 1, 400, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 99, 0, 0, 2, 0, -1, 1020, 0, -1, -1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 3, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 453035746, 628031714, 0},
    /* 64 */ {170, 0, 0, 0, 1, 1, 0, 0, 1, 2, 2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 25, 98, 99, 0, 0, 0, 0, -1, 1021, 0, -1, -1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1528165739, 1360917283, 0},
};
int64_t const PIN_ONE[][75] = {
    /* 0 */ {171, 0, 0, 1, 1, 0, 0, 0, 1, 2, 400, 3652387571, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 3, 2000, 5, 2, 128, 0, 86, 0, -1, 1017, 1915338609, -1, -1, 1, 0, 1, 0, 0, 1, 0, 0, 4, 27263210, 191, 0, 0, 0, 0, 0, 30, 6, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 209042187, 3414777572, 2426257973},
    /* 7 */ {117, 0, 0, 1, 1, 0, 0, 0, 1, 1, 900, 819628035, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 4, 2000, 2, 1, 4096, 0, 55, 0, -1, 1019, 4079592345, -1, -1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 7, 0, 0, 1000, 10, 40, 6, 0, 0, 1, 0, 6, 4, 12, 7, 4, 6, 6, 4, 19, 5, 4, 24, 6, 4, 1420510229, 2462674818, 221852173},
    /* 23 */ {118, 0, 1, 1, 1, 1, 0, 1, 1, 1, 400, 910966665, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 99, 0, 0, 2, 0, -1, 1020, 0, -1, -1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 3, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 453035746, 628031714, 1151203943},
    /* 64 */ {170, 0, 0, 0, 1, 1, 0, 0, 1, 2, 2, 3144897187, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 25, 98, 99, 0, 0, 0, 0, -1, 1021, 3456395553, -1, -1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1528165739, 1360917283, 243498981},
};
int64_t const PIN_THEATER[][75] = {
    /* 0 */ {171, 0, 0, 1, 1, 0, 0, 0, 1, 2, 400, 3652387571, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 3, 2000, 5, 2, 128, 0, 86, 0, -1, 1017, 2421698861, -1, -1, 1, 0, 1, 0, 0, 1, 0, 0, 4, 27263210, 191, 0, 0, 0, 0, 0, 30, 6, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 209042187, 3414777572, 2426257973},
    /* 7 */ {117, 0, 0, 1, 1, 0, 0, 0, 1, 1, 900, 819628035, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 4, 2000, 2, 1, 4096, 0, 55, 0, -1, 1019, 706257075, -1, -1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 7, 0, 0, 1000, 10, 40, 6, 0, 0, 1, 0, 6, 4, 12, 7, 4, 6, 6, 4, 19, 5, 4, 24, 6, 4, 1420510229, 2462674818, 221852173},
    /* 23 */ {118, 0, 1, 1, 1, 1, 0, 1, 1, 1, 400, 651215557, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 99, 0, 0, 2, 0, -1, 1020, 2105648391, -1, -1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 3, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 453035746, 628031714, 1151203943},
    /* 64 */ {170, 0, 0, 0, 1, 1, 0, 0, 1, 2, 2, 3144897187, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 25, 98, 99, 0, 0, 0, 0, -1, 1021, 936640349, -1, -1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1528165739, 1360917283, 243498981},
};
int64_t const PIN_METHOD[][14] = {
    /* 0 */ {58, 58, 3, 3, 5, 5, 0, 171, 2000, 2000, 1, 13, 128, 209042187},
    /* 7 */ {58, 58, 3, 3, 1, 5, 10, 117, 600, 2000, 1, 13, 128, 1420510229},
    /* 23 */ {39, 39, 2, 2, 1, 5, 0, 649, 0, 0, 0, -1, 0, 453035746},
    /* 64 */ {20, 20, 1, 1, 12, 5, 0, 170, 25, 25, 0, -1, 0, 1528165739},
};

void case_layout()
{
	check_pinned((int64_t)sizeof(AbstractTypeClass), PIN_SIZE[0], "abstract size");
	check_pinned((int64_t)sizeof(ObjectTypeClass), PIN_SIZE[1], "object size");
	check_pinned((int64_t)sizeof(TechnoTypeClass), PIN_SIZE[2], "techno size");
	check_pinned((int64_t)sizeof(BuildingTypeClass), PIN_SIZE[3], "building size");
	check_pinned((int64_t)cnc_bdata_td_size(), 360, "rust building size");
	check_pinned((int64_t)STRUCT_NONE, PIN_ENUM[0], "STRUCT_NONE");
	check_pinned((int64_t)STRUCT_COUNT, PIN_ENUM[1], "STRUCT_COUNT");
	check_pinned((int64_t)STRUCT_FIRST, PIN_ENUM[2], "STRUCT_FIRST");
	check_pinned((int64_t)BSIZE_COUNT, PIN_ENUM[3], "BSIZE_COUNT");
	check_pinned((int64_t)BSTATE_COUNT, PIN_ENUM[4], "BSTATE_COUNT");
	check_pinned((int64_t)ARMOR_COUNT, PIN_ENUM[5], "ARMOR_COUNT");
	check_pinned((int64_t)THEATER_COUNT, PIN_ENUM[6], "THEATER_COUNT");
}

void case_table()
{
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[75]; snap(&b, cpp);
		int64_t rust[75] = {0};
		check(cnc_bdata_td_snapshot((signed char)t, rust, 75) == 75, "rust snapshot fills");
		compare_snap(cpp, rust, "ref");
		check(std::strcmp(b.IniName, cnc_bdata_td_name((signed char)t)) == 0, "name");
	}
	int picks[] = {0, 7, 23, 64};
	for (int p = 0; p < 4; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[75]; snap(&b, cpp);
		for (int i = 0; i < 75; i++) check_pinned(cpp[i], PIN_REF[p][i], "ref pin");
		check(std::strcmp(b.IniName, PIN_NAME[p]) == 0, "name pin");
	}
}

void case_methods()
{
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int w = 0, h = 0; b.Dimensions(w, h);
		int rw = 0, rh = 0; cnc_bdata_td_dimensions((signed char)t, &rw, &rh);
		check_eq(w, rw, "dim width"); check_eq(h, rh, "dim height");
		check_eq(b.Width(), cnc_bdata_td_width((signed char)t), "width");
		check_eq(b.Height(), cnc_bdata_td_height((signed char)t), "height");
		check_eq(b.Repair_Cost(), cnc_bdata_td_repair_cost((signed char)t), "repair cost");
		check_eq(b.Repair_Step(), cnc_bdata_td_repair_step((signed char)t), "repair step");
		check_eq(b.Max_Pips(), cnc_bdata_td_max_pips((signed char)t), "max pips");
		check_eq(b.Raw_Cost(), cnc_bdata_td_raw_cost((signed char)t), "raw cost");
		check_eq(b.Cost_Of(), cnc_bdata_td_cost_of((signed char)t), "cost of");
		check_eq(b.Full_Name(), cnc_bdata_td_full_name((signed char)t), "full name");
		SmudgeType bib = SMUDGE_NONE; CELL cell = 0;
		bool ok = b.Bib_And_Offset(bib, cell);
		signed char rbib = SMUDGE_NONE; short rcell = 0;
		bool rok = cnc_bdata_td_bib((signed char)t, &rbib, &rcell);
		check_eq(ok, rok, "bib ok"); check_eq(bib, rbib, "bib type"); check_eq(cell, rcell, "bib cell");
		check_eq((int64_t)list_hash(b.Occupy_List(false)), cnc_bdata_td_occupy_hash((signed char)t, false), "occupy hash");
		check_eq((int64_t)list_hash(b.Occupy_List(true)), cnc_bdata_td_occupy_hash((signed char)t, true), "occupy hash placement");
		check_eq((int64_t)list_hash(b.Overlap_List()), cnc_bdata_td_overlap_hash((signed char)t), "overlap hash");
		check_eq(b.Legal_Placement(0), cnc_bdata_td_legal_placement((signed char)t, 0), "legal 0");
		check_eq(b.Legal_Placement(-1), cnc_bdata_td_legal_placement((signed char)t, -1), "legal -1");
		check_eq(b.Legal_Placement(100), cnc_bdata_td_legal_placement((signed char)t, 100), "legal 100");
	}
	int picks[] = {0, 7, 23, 64};
	for (int p = 0; p < 4; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int w = 0, h = 0; b.Dimensions(w, h);
		SmudgeType bib = SMUDGE_NONE; CELL cell = 0; bool bok = b.Bib_And_Offset(bib, cell);
		int64_t row[14] = {w, h, b.Width(), b.Height(), b.Repair_Cost(), b.Repair_Step(), b.Max_Pips(), b.Full_Name(), b.Raw_Cost(), b.Cost_Of(), (int64_t)bok, (int64_t)bib, (int64_t)cell, (int64_t)(int32_t)list_hash(b.Occupy_List(false))};
		for (int i = 0; i < 14; i++) check_pinned(row[i], PIN_METHOD[p][i], "method pin");
	}
	check_pinned(BuildingTypeClass::As_Reference(STRUCT_WEAP).Legal_Placement(0), 1, "legal pin");
	check_pinned(BuildingTypeClass::As_Reference(STRUCT_WEAP).Legal_Placement(-1), 0, "legal -1 pin");
}

void case_tokens()
{
	BuildingTypeClass::One_Time();
	cnc_bdata_td_one_time();
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[75]; snap(&b, cpp);
		int64_t rust[75] = {0};
		cnc_bdata_td_snapshot((signed char)t, rust, 75);
		compare_snap(cpp, rust, "one");
	}
	int picks[] = {0, 7, 23, 64};
	for (int p = 0; p < 4; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[75]; snap(&b, cpp);
		for (int i = 0; i < 75; i++) check_pinned(cpp[i], PIN_ONE[p][i], "one pin");
	}
	BuildingTypeClass::Init(THEATER_TEMPERATE);
	cnc_bdata_td_init_theater(THEATER_TEMPERATE);
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[75]; snap(&b, cpp);
		int64_t rust[75] = {0};
		cnc_bdata_td_snapshot((signed char)t, rust, 75);
		compare_snap(cpp, rust, "theater");
	}
	for (int p = 0; p < 4; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[75]; snap(&b, cpp);
		for (int i = 0; i < 75; i++) check_pinned(cpp[i], PIN_THEATER[p][i], "theater pin");
	}
}

void case_names()
{
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		check_eq(BuildingTypeClass::From_Name(b.IniName), cnc_bdata_td_from_name(b.IniName), "from name");
		check_eq((int)BuildingTypeClass::From_Name("BOGUS"), (int)cnc_bdata_td_from_name("BOGUS"), "from bogus");
	}
	check_pinned(BuildingTypeClass::From_Name("WEAP"), 0, "from weap pin");
	check_pinned(BuildingTypeClass::From_Name("weap"), 0, "from weap lower pin");
	check_pinned(BuildingTypeClass::From_Name("GUN"), 5, "from gun pin");
	check_pinned(BuildingTypeClass::From_Name("WOOD"), 64, "from wood pin");
	check_pinned(BuildingTypeClass::From_Name("nope"), -1, "from nope pin");
}

void case_factories()
{
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BdataCreateCalls = 0; BdataUnlimboCalls = 0;
		bool ok = BuildingTypeClass::As_Reference((StructType)t).Create_And_Place(1234, HOUSE_GOOD);
		int cpp_calls = BdataCreateCalls, cpp_type = BdataCreateType[0], cpp_house = BdataCreateHouse[0];
		int cpp_ucalls = BdataUnlimboCalls, cpp_utype = BdataUnlimboType[0];
		unsigned cpp_ucoord = BdataUnlimboCoord[0]; int cpp_udir = BdataUnlimboDir[0];
		cnc_bdata_td_reset_record();
		bool rok = cnc_bdata_td_create_and_place((signed char)t, 1234, HOUSE_GOOD);
		check_eq(ok, rok, "place ok");
		check_eq(cpp_calls, cnc_bdata_td_create_calls(), "place calls");
		check_eq(cpp_type, cnc_bdata_td_create_type(0), "place type");
		check_eq(cpp_house, cnc_bdata_td_create_house(0), "place house");
		check_eq(cpp_ucalls, cnc_bdata_td_unlimbo_calls(), "unlimbo calls");
		check_eq(cpp_utype, cnc_bdata_td_unlimbo_type(0), "unlimbo type");
		check_eq(cpp_ucoord, cnc_bdata_td_unlimbo_coord(0), "unlimbo coord");
		check_eq(cpp_udir, cnc_bdata_td_unlimbo_dir(0), "unlimbo dir");
		if (t == 0) check_pinned(cpp_ucoord, 310383488, "unlimbo coord pin");
		BdataCreateCalls = 0; BdataUnlimboCalls = 0;
		bool ok2 = BuildingTypeClass::As_Reference((StructType)t).Create_One_Of(0) != NULL;
		int cpp2_calls = BdataCreateCalls, cpp2_type = BdataCreateType[0], cpp2_house = BdataCreateHouse[0];
		cnc_bdata_td_reset_record();
		bool rok2 = cnc_bdata_td_create_one_of((signed char)t) != 0;
		check_eq(ok2, rok2, "oneof ok");
		check_eq(cpp2_calls, cnc_bdata_td_create_calls(), "oneof calls");
		check_eq(cpp2_type, cnc_bdata_td_create_type(0), "oneof type");
		check_eq(cpp2_house, cnc_bdata_td_create_house(0), "oneof house");
	}
	Buildings.Clear(); Buildings.Add();
	cnc_bdata_td_setup_who();
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		check_eq(b.Who_Can_Build_Me(true, false, HOUSE_GOOD) != NULL, cnc_bdata_td_who_can_build((signed char)t, true, false, HOUSE_GOOD), "who theory");
		check_eq(b.Who_Can_Build_Me(false, false, HOUSE_GOOD) != NULL, cnc_bdata_td_who_can_build((signed char)t, false, false, HOUSE_GOOD), "who concrete");
	}
	check_pinned(BuildingTypeClass::As_Reference(STRUCT_WEAP).Who_Can_Build_Me(true, false, HOUSE_GOOD) != NULL, 1, "who pin");
}

void case_fixup()
{
	COORDINATE c = 0x12345678U;
	COORDINATE cpp = BuildingTypeClass::As_Reference(STRUCT_WEAP).Coord_Fixup(c);
	COORDINATE rust = (COORDINATE)cnc_bdata_td_coord_fixup(STRUCT_WEAP, c);
	check_eq(cpp, rust, "coord fixup");
	check_pinned(cpp, 302011904, "fixup pin");
}
} // namespace

int main()
{
	case_layout();
	case_table();
	case_methods();
	case_tokens();
	case_names();
	case_factories();
	case_fixup();
	if (failures != 0) {
		std::printf("FAILED: %d checks, %d failures\n", checks, failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
