// Differential harness for the Red Alert building-type table.
//
// `REDALERT/BDATA.CPP` owns the 84 live static records, the constructor, the
// bounded heap `Init_Heap` copies them onto, `One_Time`, `Init`, the factories
// and the type-level queries. The C++ side is the shipped source over its
// shipped declaration plus the flattened closure in `bdatastub.h`; the Rust
// side is `rust/cnc_bdata`. Every case is driven on both sides and compared.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include "bdata.h"

extern "C" {
void cnc_bdata_init_heap();
int cnc_bdata_heap_count();
size_t cnc_bdata_size();
char const *cnc_bdata_name(signed char);
size_t cnc_bdata_snapshot(signed char, int64_t *, size_t);
void cnc_bdata_one_time();
void cnc_bdata_init_theater(signed char);
signed char cnc_bdata_from_name(char const *);
int cnc_bdata_width(signed char);
int cnc_bdata_height(signed char, bool);
void cnc_bdata_dimensions(signed char, int *, int *);
unsigned cnc_bdata_occupy_hash(signed char, bool);
unsigned cnc_bdata_overlap_hash(signed char);
bool cnc_bdata_bib(signed char, short, signed char *, short *);
int cnc_bdata_max_pips(signed char);
int cnc_bdata_raw_cost(signed char);
int cnc_bdata_cost_of(signed char);
bool cnc_bdata_flush(signed char, short);
size_t cnc_bdata_read_ini_snapshot(signed char, int64_t *, size_t);
unsigned cnc_bdata_coord_fixup(signed char, unsigned);
int cnc_bdata_full_name(signed char);
bool cnc_bdata_create_and_place(signed char, short, signed char);
size_t cnc_bdata_create_one_of(signed char);
CNC_BDataRecord const *cnc_bdata_record();
void cnc_bdata_reset_record();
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
	o[0]=(int64_t)b->RTTI; o[1]=(int64_t)b->ID; o[2]=(int64_t)b->FullName;
	o[3]=(int64_t)b->IsCrushable; o[4]=(int64_t)b->IsStealthy; o[5]=(int64_t)b->IsSelectable;
	o[6]=(int64_t)b->IsLegalTarget; o[7]=(int64_t)b->IsInsignificant; o[8]=(int64_t)b->IsImmune;
	o[9]=(int64_t)b->IsSentient; o[10]=(int64_t)b->IsFootprint; o[11]=(int64_t)b->Armor;
	o[12]=(int64_t)b->MaxStrength; o[13]=(int64_t)(uintptr_t)b->ImageData;
	o[14]=(int64_t)(uintptr_t)b->DimensionData; o[15]=(int64_t)(uintptr_t)b->RadarIcon;
	o[16]=(int64_t)b->Remap; o[17]=(int64_t)b->IsDoubleOwned; o[18]=(int64_t)b->IsInvisible;
	o[19]=(int64_t)b->IsLeader; o[20]=(int64_t)b->IsScanner; o[21]=(int64_t)b->IsNominal;
	o[22]=(int64_t)b->IsTheater; o[23]=(int64_t)b->IsTurretEquipped; o[24]=(int64_t)b->IsRepairable;
	o[25]=(int64_t)b->IsCrew; o[26]=(int64_t)b->IsRemappable; o[27]=(int64_t)b->IsCloakable;
	o[28]=(int64_t)b->IsSelfHealing; o[29]=(int64_t)b->IsExploding; o[30]=(int64_t)b->MZone;
	o[31]=(int64_t)b->ThreatRange; o[32]=(int64_t)b->MaxPassengers; o[33]=(int64_t)b->SightRange;
	o[34]=(int64_t)b->Cost; o[35]=(int64_t)b->Level; o[36]=(int64_t)b->Prerequisite;
	o[37]=(int64_t)b->Risk; o[38]=(int64_t)b->Reward; o[39]=(int64_t)b->MaxSpeed;
	o[40]=(int64_t)b->Speed; o[41]=(int64_t)b->MaxAmmo; o[42]=(int64_t)b->Ownable;
	o[43]=(int64_t)(uintptr_t)b->CameoData; o[44]=(int64_t)b->Rotation; o[45]=(int64_t)b->ROT;
	o[46]=(int64_t)(uintptr_t)b->PrimaryWeapon; o[47]=(int64_t)(uintptr_t)b->SecondaryWeapon;
	o[48]=(int64_t)b->HorizontalOffset; o[49]=(int64_t)b->VerticalOffset;
	o[50]=(int64_t)b->PrimaryOffset; o[51]=(int64_t)b->PrimaryLateral;
	o[52]=(int64_t)b->SecondaryOffset; o[53]=(int64_t)b->SecondaryLateral; o[54]=(int64_t)b->Points;
	o[55]=(int64_t)b->IsBase; o[56]=(int64_t)b->IsFake; o[57]=(int64_t)b->IsBibbed;
	o[58]=(int64_t)b->IsWall; o[59]=(int64_t)b->IsSimpleDamage; o[60]=(int64_t)b->IsCaptureable;
	o[61]=(int64_t)b->IsRegulated; o[62]=(int64_t)b->IsPowered; o[63]=(int64_t)b->IsUnsellable;
	o[64]=(int64_t)b->FoundationFace; o[65]=(int64_t)b->Adjacent; o[66]=(int64_t)b->ToBuild;
	o[67]=(int64_t)b->ExitCoordinate;
	o[68]=b->ExitList ? (int64_t)b->ExitList[0] : 0;
	o[69]=(int64_t)b->Type; o[70]=(int64_t)b->StartFace;
	o[71]=(int64_t)b->Capacity; o[72]=(int64_t)b->Power; o[73]=(int64_t)b->Drain;
	o[74]=(int64_t)b->Size;
	for (int i=0;i<6;i++){o[75+i*3]=(int64_t)b->Anims[i].Start;o[76+i*3]=(int64_t)b->Anims[i].Count;o[77+i*3]=(int64_t)b->Anims[i].Rate;}
	o[93]=list_hash(b->OccupyList); o[94]=list_hash(b->OverlapList);
	o[95]=(int64_t)(uintptr_t)b->BuildupData;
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
	for (int i = 0; i < 96; i++) {
		checks++;
		if (cpp[i] != rust[i]) {
			std::printf("FAIL %s[%d]: C++ %lld vs Rust %lld\n", what, i, (long long)cpp[i], (long long)rust[i]);
			failures++;
		}
	}
}
void compare_record(CNC_BDataRecord const & cpp, CNC_BDataRecord const & rust, char const * what)
{
	check_eq(cpp.Constructed, rust.Constructed, what);
	check_eq(cpp.ConstructType, rust.ConstructType, what);
	check_eq(cpp.ConstructHouse, rust.ConstructHouse, what);
	check_eq(cpp.UnlimboCalls, rust.UnlimboCalls, what);
	check_eq(cpp.UnlimboCoord, rust.UnlimboCoord, what);
	check_eq(cpp.UnlimboDir, rust.UnlimboDir, what);
	check_eq(cpp.IncomingCalls, rust.IncomingCalls, what);
}

int64_t const PIN_SIZE[4] = {36, 320, 440, 584};
int64_t const PIN_ENUM[9] = {-1, 84, 0, 6, 9, 6, 5, 10, 3};
int64_t const PIN_HEAP[2] = {84, 84};
int64_t const PIN_FIXUP[2] = {302011904, 302011904};
int64_t const PIN_OCCUPYT[2] = {0, 1528165739};
int64_t const PIN_REF[][96] = {
    /* 0 */ {6, 0, 425, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, -1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 4254250419, 0, 0},
    /* 28 */ {6, 28, 412, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 1, 31, 25166187, 256, 28, 0, 0, 0, 0, 6, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1951351499, 1360917283, 0},
    /* 83 */ {6, 83, 457, 0, 1, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, -1, 1, 0, 0, 0, 83, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1528165739, 0, 0},
};
int64_t const PIN_ONE[][96] = {
    /* 0 */ {6, 0, 425, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 4170983351, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, -1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 5, 18, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 4254250419, 0, 2492469849},
    /* 28 */ {6, 28, 412, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 2151483183, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 1, 31, 25166187, 256, 28, 0, 0, 0, 0, 6, 0, 5, 18, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1951351499, 1360917283, 2514951129},
    /* 83 */ {6, 83, 457, 0, 1, 0, 1, 1, 0, 1, 1, 0, 0, 960378579, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, -1, 1, 0, 0, 0, 83, 0, 0, 0, 0, 0, 0, 5, 18, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1528165739, 0, 252835221},
};
int64_t const PIN_THEATER[][96] = {
    /* 0 */ {6, 0, 425, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 4170983351, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, -1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 5, 18, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 4254250419, 0, 2492469849},
    /* 28 */ {6, 28, 412, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 2151483183, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 1, 31, 25166187, 256, 28, 0, 0, 0, 0, 6, 0, 5, 18, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1951351499, 1360917283, 2514951129},
    /* 83 */ {6, 83, 457, 0, 1, 0, 1, 1, 0, 1, 1, 0, 0, 960378579, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, -1, 1, 0, 0, 0, 83, 0, 0, 0, 0, 0, 0, 5, 18, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1528165739, 0, 252835221},
};
int64_t const PIN_METHOD[][9] = {
    /* 0 */ {2, 2, 2, 0, 0, 0, 425, 0, 0},
    /* 28 */ {3, 3, 3, 0, 0, 0, 412, 0, 0},
    /* 83 */ {1, 1, 1, 0, 0, 0, 457, 0, 0},
};
char const *const PIN_NAME[3] = {"ATEK", "SPEN", "BRL3"};
int64_t const PIN_FROM[][2] = {
    /* 0 */ {0, -1},
    /* 28 */ {28, -1},
    /* 83 */ {83, -1},
};
int64_t const PIN_PLACE[][6] = {
    /* 0 */ {1, 1, 0, 1, 159404672, 0},
    /* 28 */ {1, 1, 28, 1, 159404672, 0},
    /* 83 */ {1, 1, 83, 1, 159404672, 0},
};
int64_t const PIN_ONEOF[][4] = {
    /* 0 */ {1, 1, 0, 10},
    /* 28 */ {1, 1, 28, 10},
    /* 83 */ {1, 1, 83, 10},
};
int64_t const PIN_FLUSH[][2] = {
    /* 0 */ {1, 2},
    /* 28 */ {1, 3},
    /* 83 */ {1, 1},
};


int64_t const PIN_INI_OK[3] = {1, 1, 1};

void case_layout()
{
	check_pinned((int64_t)sizeof(AbstractTypeClass), PIN_SIZE[0], "abstract size");
	check_pinned((int64_t)sizeof(ObjectTypeClass), PIN_SIZE[1], "object size");
	check_pinned((int64_t)sizeof(TechnoTypeClass), PIN_SIZE[2], "techno size");
	check_pinned((int64_t)sizeof(BuildingTypeClass), PIN_SIZE[3], "building size");
	check_pinned((int64_t)cnc_bdata_size(), 704, "rust building size");
	check_pinned((int64_t)STRUCT_NONE, PIN_ENUM[0], "STRUCT_NONE");
	check_pinned((int64_t)STRUCT_COUNT, PIN_ENUM[1], "STRUCT_COUNT");
	check_pinned((int64_t)RTTI_BUILDINGTYPE, PIN_ENUM[3], "RTTI_BUILDINGTYPE");
	check_pinned((int64_t)BSIZE_COUNT, PIN_ENUM[4], "BSIZE_COUNT");
	check_pinned((int64_t)BSTATE_COUNT, PIN_ENUM[5], "BSTATE_COUNT");
	check_pinned((int64_t)ARMOR_COUNT, PIN_ENUM[6], "ARMOR_COUNT");
	check_pinned((int64_t)HOUSE_NEUTRAL, PIN_ENUM[7], "HOUSE_NEUTRAL");
	check_pinned((int64_t)THEATER_COUNT, PIN_ENUM[8], "THEATER_COUNT");
}

void case_table()
{
	BuildingTypes.Set_Heap(STRUCT_COUNT);
	BuildingTypeClass::Init_Heap();
	cnc_bdata_init_heap();
	check_pinned((int64_t)BuildingTypes.Count(), PIN_HEAP[0], "cpp heap");
	check_pinned((int64_t)cnc_bdata_heap_count(), PIN_HEAP[1], "rust heap");
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[96]; snap(&b, cpp);
		int64_t rust[96] = {0};
		check(cnc_bdata_snapshot((signed char)t, rust, 96) == 96, "rust snapshot fills");
		compare_snap(cpp, rust, "ref");
		check(std::strcmp(b.IniName, cnc_bdata_name((signed char)t)) == 0, "name");
	}
	int picks[] = {0, 28, 83};
	for (int p = 0; p < 3; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[96]; snap(&b, cpp);
		for (int i = 0; i < 96; i++) check_pinned(cpp[i], PIN_REF[p][i], "ref pin");
		check(std::strcmp(b.IniName, PIN_NAME[p]) == 0, "name pin");
	}
}

void case_methods()
{
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		check_eq(b.Width(), cnc_bdata_width((signed char)t), "width");
		check_eq(b.Height(false), cnc_bdata_height((signed char)t, false), "height");
		check_eq(b.Height(true), cnc_bdata_height((signed char)t, true), "height bib");
		int w = 0, h = 0; b.Dimensions(w, h);
		int rw = 0, rh = 0; cnc_bdata_dimensions((signed char)t, &rw, &rh);
		check_eq(w, rw, "dim width"); check_eq(h, rh, "dim height");
		check_eq(b.Max_Pips(), cnc_bdata_max_pips((signed char)t), "max pips");
		check_eq(b.Raw_Cost(), cnc_bdata_raw_cost((signed char)t), "raw cost");
		check_eq(b.Cost_Of(), cnc_bdata_cost_of((signed char)t), "cost of");
		check_eq(b.Full_Name(), cnc_bdata_full_name((signed char)t), "full name");
		SmudgeType bib = SMUDGE_NONE; CELL cell = 0;
		bool ok = b.Bib_And_Offset(bib, cell);
		signed char rbib = SMUDGE_NONE; short rcell = 0;
		bool rok = cnc_bdata_bib((signed char)t, 0, &rbib, &rcell);
		check_eq(ok, rok, "bib ok"); check_eq(bib, rbib, "bib type"); check_eq(cell, rcell, "bib cell");
		check_eq((int64_t)list_hash(b.Occupy_List(false)), cnc_bdata_occupy_hash((signed char)t, false), "occupy hash");
		check_eq((int64_t)list_hash(b.Occupy_List(true)), cnc_bdata_occupy_hash((signed char)t, true), "occupy hash placement");
		check_eq((int64_t)list_hash(b.Overlap_List()), cnc_bdata_overlap_hash((signed char)t), "overlap hash");
	}
	int picks[] = {0, 28, 83};
	for (int p = 0; p < 3; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		SmudgeType bib = SMUDGE_NONE; CELL cell = 0; bool ok = b.Bib_And_Offset(bib, cell);
		short const *occ = b.Occupy_List(false);
		int64_t row[10] = {b.Width(), b.Height(false), b.Height(true), b.Max_Pips(), b.Raw_Cost(), b.Cost_Of(), b.Full_Name(), (int64_t)ok, (int64_t)occ[0], (int64_t)list_hash(occ)};
		for (int i = 0; i < 9; i++) check_pinned(row[i], PIN_METHOD[p][i], "method pin");
	}
}

void case_tokens()
{
	BuildingTypeClass::One_Time();
	cnc_bdata_one_time();
	int picks[] = {0, 28, 83};
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[96]; snap(&b, cpp);
		int64_t rust[96] = {0};
		cnc_bdata_snapshot((signed char)t, rust, 96);
		compare_snap(cpp, rust, "one");
	}
	for (int p = 0; p < 3; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[96]; snap(&b, cpp);
		for (int i = 0; i < 96; i++) check_pinned(cpp[i], PIN_ONE[p][i], "one pin");
	}
	BuildingTypeClass::Init(THEATER_TEMPERATE);
	cnc_bdata_init_theater(THEATER_TEMPERATE);
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[96]; snap(&b, cpp);
		int64_t rust[96] = {0};
		cnc_bdata_snapshot((signed char)t, rust, 96);
		compare_snap(cpp, rust, "theater");
	}
	for (int p = 0; p < 3; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		int64_t cpp[96]; snap(&b, cpp);
		for (int i = 0; i < 96; i++) check_pinned(cpp[i], PIN_THEATER[p][i], "theater pin");
	}
}

void case_names()
{
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		check_eq(BuildingTypeClass::From_Name(b.IniName), cnc_bdata_from_name(b.IniName), "from name");
		check_eq((int)BuildingTypeClass::From_Name("BOGUS"), (int)cnc_bdata_from_name("BOGUS"), "from bogus");
	}
	int picks[] = {0, 28, 83};
	for (int p = 0; p < 3; p++) {
		int t = picks[p];
		BuildingTypeClass const & b = BuildingTypeClass::As_Reference((StructType)t);
		check_pinned((int64_t)BuildingTypeClass::From_Name(b.IniName), PIN_FROM[p][0], "from pin");
		check_pinned((int64_t)BuildingTypeClass::From_Name("BOGUS"), PIN_FROM[p][1], "from bogus pin");
	}
}

void case_ini()
{
	int picks[] = {0, 28, 83};
	for (int t = 0; t < STRUCT_COUNT; t++) {
		BuildingTypeClass copy = BuildingTypeClass::As_Reference((StructType)t);
		CCINIClass ini;
		bool ok = copy.Read_INI(ini);
		int64_t cpp[96]; snap(&copy, cpp);
		int64_t rust[96] = {0};
		size_t got = cnc_bdata_read_ini_snapshot((signed char)t, rust, 96);
		check(got == 96, "rust ini snapshot fills");
		check_eq(ok, got == 96, "ini ok");
		compare_snap(cpp, rust, "ini");
	}
	for (int p = 0; p < 3; p++) {
		int t = picks[p];
		BuildingTypeClass copy = BuildingTypeClass::As_Reference((StructType)t);
		CCINIClass ini;
		bool ok = copy.Read_INI(ini);
		check_pinned((int64_t)ok, PIN_INI_OK[p], "ini ok pin");
	}
}

void case_factories()
{
	int picks[] = {0, 28, 83};
	for (int t = 0; t < STRUCT_COUNT; t++) {
		CNC_BData_Record = {};
		bool ok = BuildingTypeClass::As_Reference((StructType)t).Create_And_Place(1234, HOUSE_GOOD);
		CNC_BDataRecord cpp = CNC_BData_Record;
		cnc_bdata_reset_record();
		bool rok = cnc_bdata_create_and_place((signed char)t, 1234, HOUSE_GOOD);
		CNC_BDataRecord rust = *cnc_bdata_record();
		check_eq(ok, rok, "place ok");
		compare_record(cpp, rust, "place");
		CNC_BData_Record = {};
		bool ok2 = BuildingTypeClass::As_Reference((StructType)t).Create_One_Of(&CNC_DefaultHouse) != NULL;
		CNC_BDataRecord cpp2 = CNC_BData_Record;
		cnc_bdata_reset_record();
		bool rok2 = cnc_bdata_create_one_of((signed char)t) != 0;
		CNC_BDataRecord rust2 = *cnc_bdata_record();
		check_eq(ok2, rok2, "oneof ok");
		compare_record(cpp2, rust2, "oneof");
		CNC_BData_Record = {};
		bool ok3 = BuildingTypeClass::As_Reference((StructType)t).Flush_For_Placement(5, &CNC_DefaultHouse);
		CNC_BDataRecord cpp3 = CNC_BData_Record;
		cnc_bdata_reset_record();
		bool rok3 = cnc_bdata_flush((signed char)t, 5);
		CNC_BDataRecord rust3 = *cnc_bdata_record();
		check_eq(ok3, rok3, "flush ok");
		compare_record(cpp3, rust3, "flush");
	}
	for (int p = 0; p < 3; p++) {
		int t = picks[p];
		CNC_BData_Record = {};
		bool ok = BuildingTypeClass::As_Reference((StructType)t).Create_And_Place(1234, HOUSE_GOOD);
		int64_t row[6] = {(int64_t)ok, CNC_BData_Record.Constructed, CNC_BData_Record.ConstructType, CNC_BData_Record.UnlimboCalls, CNC_BData_Record.UnlimboCoord, CNC_BData_Record.UnlimboDir};
		for (int i = 0; i < 6; i++) check_pinned(row[i], PIN_PLACE[p][i], "place pin");
		CNC_BData_Record = {};
		bool ok2 = BuildingTypeClass::As_Reference((StructType)t).Create_One_Of(&CNC_DefaultHouse) != NULL;
		int64_t row2[4] = {(int64_t)ok2, CNC_BData_Record.Constructed, CNC_BData_Record.ConstructType, CNC_BData_Record.ConstructHouse};
		for (int i = 0; i < 4; i++) check_pinned(row2[i], PIN_ONEOF[p][i], "oneof pin");
		CNC_BData_Record = {};
		bool ok3 = BuildingTypeClass::As_Reference((StructType)t).Flush_For_Placement(5, &CNC_DefaultHouse);
		int64_t row3[2] = {(int64_t)ok3, CNC_BData_Record.IncomingCalls};
		for (int i = 0; i < 2; i++) check_pinned(row3[i], PIN_FLUSH[p][i], "flush pin");
	}
}

void case_fixup()
{
	COORDINATE c = 0x12345678U;
	COORDINATE cpp = BuildingTypeClass::As_Reference(STRUCT_PILLBOX).Coord_Fixup(c);
	COORDINATE rust = (COORDINATE)cnc_bdata_coord_fixup(STRUCT_PILLBOX, c);
	check_eq(cpp, rust, "coord fixup");
	check_pinned(cpp, PIN_FIXUP[0], "fixup pin");
	check_pinned((int64_t)Coord_Whole(c), PIN_FIXUP[1], "coord whole pin");
	short const *op = BuildingTypeClass::As_Reference(STRUCT_PILLBOX).Occupy_List(true);
	check_pinned((int64_t)op[0], PIN_OCCUPYT[0], "occupy first pin");
	check_eq((int64_t)list_hash(op), PIN_OCCUPYT[1], "occupy hash pin");
	check_eq((int64_t)list_hash(op), (int64_t)cnc_bdata_occupy_hash(STRUCT_PILLBOX, true), "occupy rust hash");
}
} // namespace

int main()
{
	case_layout();
	case_table();
	case_methods();
	case_tokens();
	case_names();
	case_ini();
	case_factories();
	case_fixup();
	if (failures != 0) {
		std::printf("%d failures\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
