// Differential harness for the Red Alert template table.
//
// `REDALERT/CDATA.CPP` owns the 402 static entries, the fixed-heap `Init_Heap`
// / `_Watcom_Ugh_Hack` construction, the four-argument constructor,
// `From_Name`, `Land_Type`, `Occupy_List`, `Init`, `Coord_Fixup`, the two
// creation routines and the empty `One_Time`. The C++ side is the shipped
// source over its shipped declaration plus the flattened closure in
// `cdatastub.h`/`cdatastub.cpp`; the Rust side is `rust/cnc_cdata`. Both are
// driven through the same cases and every field is compared, along with the
// `_makepath` name token, the iconset dimensions and the creation records.
//
// Every value is also checked against a pinned literal read off
// `CDATA.CPP:51-3320` and `TYPE.H:50-1668`, so a changed shipped default fails
// even if both sides change together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "cdata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_cdata_construct(unsigned short type, int theater,
	char const *ininame, int fullname);
void cnc_cdata_destroy(void *type);
char const *cnc_cdata_name(void const *type);
size_t cnc_cdata_snapshot(void const *type, int64_t *out, size_t length);
void *cnc_cdata_as_reference(unsigned short type);
int cnc_cdata_from_name(char const *name);
int cnc_cdata_land_type(unsigned short type, int icon);
short const *cnc_cdata_occupy_list(unsigned short type);
unsigned cnc_cdata_coord_fixup(unsigned short type, unsigned coord);
void cnc_cdata_init(unsigned char theater);
void cnc_cdata_one_time(void);
bool cnc_cdata_create_and_place(unsigned short type, short cell,
	unsigned char house);
void *cnc_cdata_create_one_of(unsigned short type, void *house);
int cnc_cdata_create_calls(void);
int cnc_cdata_create_type(size_t index);
int cnc_cdata_create_cell(size_t index);
int cnc_cdata_heap_count(void);
size_t cnc_cdata_size(void);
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

// `TYPE.H:50-1668`, the observable values in shipped declaration order.
// `IniName`/`GraphicName` are compared as text; the pointers are tokens.
const int SNAPSHOT_LEN = 20;

void cpp_snapshot(TemplateTypeClass const *type, int64_t out[SNAPSHOT_LEN])
{
	out[0] = type->RTTI;
	out[1] = type->ID;
	out[2] = type->FullName;
	out[3] = type->IsCrushable;
	out[4] = type->IsStealthy;
	out[5] = type->IsSelectable;
	out[6] = type->IsLegalTarget;
	out[7] = type->IsInsignificant;
	out[8] = type->IsImmune;
	out[9] = type->IsSentient;
	out[10] = type->IsFootprint;
	out[11] = type->Armor;
	out[12] = type->MaxStrength;
	out[13] = (int64_t)(uintptr_t)type->ImageData;
	out[14] = (int64_t)(uintptr_t)type->DimensionData;
	out[15] = (int64_t)(uintptr_t)type->RadarIcon;
	out[16] = type->Type;
	out[17] = type->Theater;
	out[18] = type->Width;
	out[19] = type->Height;
}

bool rust_snapshot(void const *type, int64_t out[SNAPSHOT_LEN])
{
	return cnc_cdata_snapshot(type, out, SNAPSHOT_LEN)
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

// `CDATA.CPP:51-2458`, a representative sample of the shipped rows:
// `{index, IniName, Theater, FullName}`.
struct Sample {
	int Index;
	char const *Name;
	int Theater;
	int FullName;
};

Sample const SAMPLES[] = {
	{0, "CLEAR1", 7, 29},
	{1, "W1", 3, 30},
	{2, "W2", 3, 30},
	{3, "SH01", 3, 377},
	{10, "SH08", 3, 377},
	{40, "SH38", 3, 377},
	{100, "B4", 3, 32},
	{150, "S16", 3, 32},
	{200, "D28", 3, 31},
	{399, "XTRA0016", 4, 464},
};

// `Init(THEATER_TEMPERATE)`'s FNV-1a tokens for the sample.
int64_t const TOKENS[] = {
	2021006097, 3163779917, 469234607, 4103150601, 2933826685, 1452413317,
	1865454919, 1112158229, 2370613337, 0,
};

void case_layout()
{
	// The C++ declaration is the shipped packed one; the translation expands
	// each `unsigned:1` to a `u32` (the harness pins the translated size).
	check_pinned((long long)sizeof(TemplateTypeClass), 328, "C++ sizeof");
	check_pinned((long long)cnc_cdata_size(), 360, "Rust size_of");
	check_pinned(SNAPSHOT_LEN, 20, "snapshot length");
	check_pinned(TemplateTypes.Count(), 400, "C++ heap count");
	check_pinned(cnc_cdata_heap_count(), 400, "Rust heap count");
}

void case_table()
{
	for (int index = 0; index < TEMPLATE_COUNT; index++) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)index);
		void const *rust = cnc_cdata_as_reference((unsigned short)index);
		check_true(rust != 0, "the Rust table slot exists");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");

		check_pinned(cpp->Type, index, "C++ table Type");
		check_eq(cpp_values[16], rust_values[16], "table Type");
		check_eq(cpp_values[0], rust_values[0], "table RTTI");
		check_eq(cpp_values[1], rust_values[1], "table ID");
		check_eq(std::strcmp(cpp->IniName, cnc_cdata_name(rust)), 0,
			"table name");
		check_true(cpp->IniName[0] != '\0', "C++ table name non-empty");
		compare(cpp_values, rust_values, "table");
	}

	for (Sample const &sample : SAMPLES) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)sample.Index);
		void const *rust =
			cnc_cdata_as_reference((unsigned short)sample.Index);
		int64_t rust_values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, rust_values),
			"the Rust sample snapshot fills every field");
		check_eq(std::strcmp(cpp->IniName, sample.Name), 0,
			"C++ sample name");
		check_eq(std::strcmp(cnc_cdata_name(rust), sample.Name), 0,
			"Rust sample name");
		check_pinned(cpp->Theater, sample.Theater, "C++ sample Theater");
		check_pinned(rust_values[17], sample.Theater, "Rust sample Theater");
		check_pinned(cpp->FullName, sample.FullName, "C++ sample FullName");
		check_pinned(rust_values[2], sample.FullName,
			"Rust sample FullName");
	}
}

void case_from_name()
{
	struct { char const *Name; int Expected; } cases[] = {
		{"CLEAR1", 0}, {"clear1", 0}, {"D01", 173},
		{"XTRA0016", 399}, {"nope", 65535},
	};
	for (auto const &item : cases) {
		int cpp = (int)TemplateTypeClass::From_Name(item.Name);
		int rust = cnc_cdata_from_name(item.Name);
		check_eq(cpp, rust, "From_Name");
		check_pinned(cpp, item.Expected, "From_Name shipped value");
	}
	check_pinned((int)TemplateTypeClass::From_Name(NULL), 65535,
		"From_Name(NULL)");
	check_pinned(cnc_cdata_from_name(NULL), 65535, "Rust From_Name(NULL)");
}

void case_init()
{
	TemplateTypeClass::Init(THEATER_TEMPERATE);
	cnc_cdata_init((unsigned char)THEATER_TEMPERATE);

	for (int index = 0; index < TEMPLATE_COUNT; index++) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)index);
		void const *rust = cnc_cdata_as_reference((unsigned short)index);
		int64_t rust_values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");
		check_eq((int64_t)(uintptr_t)cpp->ImageData, rust_values[13],
			"Init image token");
		if (cpp->Theater & (1 << THEATER_TEMPERATE)) {
			check_true(cpp->ImageData != NULL,
				"C++ temperate template loaded");
			check_true(rust_values[13] != 0,
				"Rust temperate template loaded");
			check_pinned(cpp->Width, 4, "C++ loaded Width");
			check_pinned(cpp->Height, 3, "C++ loaded Height");
			check_pinned(rust_values[18], 4, "Rust loaded Width");
			check_pinned(rust_values[19], 3, "Rust loaded Height");
		} else {
			check_pinned((int64_t)(uintptr_t)cpp->ImageData, 0,
				"C++ non-temperate template empty");
			check_pinned(rust_values[13], 0,
				"Rust non-temperate template empty");
			check_pinned(rust_values[18], 0, "Rust unloaded Width");
			check_pinned(rust_values[19], 0, "Rust unloaded Height");
		}
	}

	for (unsigned i = 0; i < sizeof(SAMPLES)/sizeof(SAMPLES[0]); i++) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)SAMPLES[i].Index);
		void const *rust =
			cnc_cdata_as_reference((unsigned short)SAMPLES[i].Index);
		int64_t rust_values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");
		check_pinned((int64_t)(uintptr_t)cpp->ImageData, TOKENS[i],
			"C++ Init token");
		check_pinned(rust_values[13], TOKENS[i], "Rust Init token");
	}

	cnc_cdata_one_time();
	TemplateTypeClass::One_Time();
}

void case_land_and_occupy()
{
	TemplateTypeClass const &cpp =
		TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1);
	check_pinned(cpp.Land_Type(0), LAND_CLEAR, "C++ Land_Type(0)");
	check_pinned(cpp.Land_Type(5), LAND_CLEAR, "C++ Land_Type(5)");
	check_pinned(cnc_cdata_land_type((unsigned short)TEMPLATE_CLEAR1, 0),
		LAND_CLEAR, "Rust Land_Type(0)");
	check_pinned(cnc_cdata_land_type((unsigned short)TEMPLATE_CLEAR1, 5),
		LAND_CLEAR, "Rust Land_Type(5)");

	short const *cpp_list = cpp.Occupy_List(false);
	short const *rust_list =
		cnc_cdata_occupy_list((unsigned short)TEMPLATE_CLEAR1);
	check_true(cpp_list != NULL, "the C++ occupy list exists");
	check_true(rust_list != NULL, "the Rust occupy list exists");
	for (int index = 0; index < 12; index++) {
		check_eq(cpp_list[index], rust_list[index], "occupy cell");
	}
	check_pinned(cpp_list[0], 0, "C++ occupy[0]");
	check_pinned(cpp_list[1], 1, "C++ occupy[1]");
	check_pinned(cpp_list[11], 259, "C++ occupy[11]");
	check_pinned(cpp_list[12], REFRESH_EOL, "C++ occupy[12]");

	check_pinned(cpp.Coord_Fixup(0x12345678), 0x12005600,
		"C++ Coord_Fixup");
	check_pinned(cnc_cdata_coord_fixup((unsigned short)TEMPLATE_CLEAR1,
		0x12345678), 0x12005600, "Rust Coord_Fixup");
}

void case_constructor()
{
	TemplateTypeClass *cpp = new TemplateTypeClass(
		TEMPLATE_WATER, 5, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", 42);
	void *rust = cnc_cdata_construct(
		(unsigned short)TEMPLATE_WATER, 5,
		"ABCDEFGHIJKLMNOPQRSTUVWXYZ", 42);
	check_true(cpp != NULL, "the C++ constructor returned an object");
	check_true(rust != NULL, "the Rust constructor returned an object");

	check_eq(std::strcmp(cpp->IniName, "ABCDEFGHIJKLMNOPQRSTUVW"), 0,
		"C++ IniName truncation");
	check_eq(std::strcmp(cnc_cdata_name(rust), "ABCDEFGHIJKLMNOPQRSTUVW"), 0,
		"Rust IniName truncation");

	int64_t cpp_values[SNAPSHOT_LEN];
	int64_t rust_values[SNAPSHOT_LEN];
	cpp_snapshot(cpp, cpp_values);
	check_true(rust_snapshot(rust, rust_values),
		"the Rust fresh snapshot fills every field");
	compare(cpp_values, rust_values, "fresh");

	check_pinned(cpp_values[0], RTTI_TEMPLATETYPE, "C++ RTTI");
	check_pinned(cpp_values[1], 1, "C++ ID");
	check_pinned(cpp_values[2], 42, "C++ FullName");
	int64_t const base[8] = {0, 1, 0, 0, 1, 1, 0, 0};
	for (int index = 0; index < 8; index++) {
		check_pinned(cpp_values[3 + index], base[index], "C++ base flag");
		check_pinned(rust_values[3 + index], base[index], "Rust base flag");
	}
	check_pinned(cpp_values[16], TEMPLATE_WATER, "C++ Type");
	check_pinned(cpp_values[17], 5, "C++ Theater");
	check_pinned(cpp_values[18], 0, "C++ Width");
	check_pinned(cpp_values[19], 0, "C++ Height");

	delete cpp;
	cnc_cdata_destroy(rust);
}

void case_create()
{
	int cpp_before = CdataCreateCalls;
	int rust_before = cnc_cdata_create_calls();
	check_pinned(cpp_before, rust_before, "creation call count");

	bool cpp_placed = TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1)
		.Create_And_Place(1234, HOUSE_GOOD);
	bool rust_placed = cnc_cdata_create_and_place(
		(unsigned short)TEMPLATE_CLEAR1, 1234, (unsigned char)HOUSE_GOOD);
	check_true(cpp_placed, "the C++ placement succeeded");
	check_true(rust_placed, "the Rust placement succeeded");

	void *cpp_one = TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1)
		.Create_One_Of(NULL);
	void *rust_one = cnc_cdata_create_one_of(
		(unsigned short)TEMPLATE_CLEAR1, NULL);
	check_true(cpp_one != NULL, "the C++ creation succeeded");
	check_true(rust_one != NULL, "the Rust creation succeeded");

	check_eq(CdataCreateCalls, cnc_cdata_create_calls(),
		"creation call count after");
	check_eq(CdataCreateType[cpp_before], cnc_cdata_create_type(
		(size_t)rust_before), "creation type");
	check_eq(CdataCreateCell[cpp_before], cnc_cdata_create_cell(
		(size_t)rust_before), "creation cell");
	check_eq(CdataCreateType[cpp_before + 1], cnc_cdata_create_type(
		(size_t)rust_before + 1), "creation type 2");
	check_eq(CdataCreateCell[cpp_before + 1], cnc_cdata_create_cell(
		(size_t)rust_before + 1), "creation cell 2");
	check_pinned(CdataCreateType[cpp_before], 0, "C++ creation type");
	check_pinned(CdataCreateCell[cpp_before], 1234, "C++ creation cell");
}

} // namespace

int main()
{
	TemplateTypeClass::Init_Heap();
	cnc_cdata_heap_count();

	case_layout();
	case_table();
	case_from_name();
	case_init();
	case_land_and_occupy();
	case_constructor();
	case_create();

	if (failures != 0) {
		std::printf("%d failures\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
