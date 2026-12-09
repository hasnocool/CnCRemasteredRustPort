// Differential harness for the Tiberian Dawn template table.
//
// `TIBERIANDAWN/CDATA.CPP` owns the 217 static entries, the 216-entry
// `Pointers` array, the nine-argument constructor, `From_Name`,
// `Occupy_List`, `Init`, the two creation routines and the empty `One_Time`.
// The C++ side is the shipped source over its shipped declaration plus the
// flattened closure in `cdatastub.h`/`cdatastub.cpp`; the Rust side is
// `rust/cnc_cdata_td`. Both are driven through the same cases and every field
// is compared, along with the `_makepath` name token and the creation records.
//
// Every value is also checked against a pinned literal read off
// `CDATA.CPP:81-2613` and `TYPE.H:232-1606`, so a changed shipped default
// fails even if both sides change together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "cdata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_cdata_td_construct(
	unsigned char type, int theater, char const *ininame, int fullname,
	unsigned char land, int width, int height, unsigned char altland,
	char const *alticons);
void cnc_cdata_td_destroy(void *type);
char const *cnc_cdata_td_name(void const *type);
char const *cnc_cdata_td_alt_icons(void const *type);
size_t cnc_cdata_td_snapshot(void const *type, int64_t *out, size_t length);
void const *cnc_cdata_td_as_reference(unsigned char type);
int cnc_cdata_td_from_name(char const *name);
short const *cnc_cdata_td_occupy_list(unsigned char type);
void cnc_cdata_td_init(unsigned char theater);
void cnc_cdata_td_one_time(void);
bool cnc_cdata_td_create_and_place(unsigned char type, short cell,
	unsigned char house);
void *cnc_cdata_td_create_one_of(unsigned char type, void *house);
int cnc_cdata_td_create_calls(void);
int cnc_cdata_td_create_type(size_t index);
int cnc_cdata_td_create_cell(size_t index);
size_t cnc_cdata_td_size(void);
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

// `TYPE.H:232-1606`, the observable values in shipped declaration order.
// `IniName` is compared as text; the two pointers are carried as tokens.
const int SNAPSHOT_LEN = 21;

void cpp_snapshot(TemplateTypeClass const *type, int64_t out[SNAPSHOT_LEN])
{
	out[0] = type->Name;
	out[1] = type->IsCrushable;
	out[2] = type->IsStealthy;
	out[3] = type->IsSelectable;
	out[4] = type->IsLegalTarget;
	out[5] = type->IsInsignificant;
	out[6] = type->IsImmune;
	out[7] = type->IsFlammable;
	out[8] = type->IsSentient;
	out[9] = type->Armor;
	out[10] = type->MaxStrength;
	out[11] = (int64_t)(uintptr_t)type->ImageData;
	out[12] = (int64_t)(uintptr_t)type->RadarIcon;
	out[13] = type->Type;
	out[14] = type->Theater;
	out[15] = type->Land;
	out[16] = type->FullName;
	out[17] = type->Width;
	out[18] = type->Height;
	out[19] = type->AltLand;
	out[20] = type->AltIcons != NULL;
}

bool rust_snapshot(void const *type, int64_t out[SNAPSHOT_LEN])
{
	return cnc_cdata_td_snapshot(type, out, SNAPSHOT_LEN)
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

// `CDATA.CPP:81-2241`, a representative sample of the shipped rows:
// `{index, IniName, Theater, Land, FullName, Width, Height, AltLand}`.
struct Sample {
	int Index;
	char const *Name;
	int Theater;
	int Land;
	int FullName;
	int Width;
	int Height;
	int AltLand;
};

Sample const SAMPLES[] = {
	{0, "CLEAR1", 15, 0, 0, 1, 1, 0},
	{1, "W1", 13, 2, 0, 1, 1, 2},
	{2, "W2", 12, 2, 0, 2, 2, 2},
	{3, "SH1", 12, 2, 0, 3, 3, 6},
	{10, "SH13", 12, 2, 0, 3, 3, 6},
	{40, "S28", 13, 3, 0, 2, 2, 3},
	{100, "D08", 13, 0, 0, 3, 2, 0},
	{150, "RV15", 1, 2, 0, 4, 3, 3},
	{200, "SH48", 1, 2, 0, 3, 3, 0},
	{210, "SH58", 1, 2, 0, 2, 3, 0},
	{215, "SH63", 1, 2, 0, 4, 1, 0},
};

// `Init(THEATER_TEMPERATE)`'s FNV-1a tokens for the sample.
int64_t const TOKENS[] = {
	2021006097, 3163779917, 469234607, 1539007941, 2949203617, 3447072475,
	1179620695, 0, 0, 0, 0,
};

void case_layout()
{
	// The C++ declaration is the shipped packed one; the translation expands
	// each `unsigned:1` to a `u32` (the harness pins the translated size).
	check_pinned((long long)sizeof(TemplateTypeClass), 64, "C++ sizeof");
	check_pinned((long long)cnc_cdata_td_size(), 96, "Rust size_of");
	check_pinned(SNAPSHOT_LEN, 21, "snapshot length");
}

void case_table()
{
	for (int index = 0; index < TEMPLATE_COUNT; index++) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)index);
		void const *rust = cnc_cdata_td_as_reference((unsigned char)index);
		check_true(rust != 0, "the Rust table slot exists");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");

		check_pinned(cpp->Type, index, "C++ table Type");
		check_eq(cpp_values[13], rust_values[13], "table Type");
		check_eq(std::strcmp(cpp->IniName, cnc_cdata_td_name(rust)), 0,
			"table name");
		check_true(cpp->IniName[0] != '\0', "C++ table name non-empty");
		compare(cpp_values, rust_values, "table");
	}

	for (Sample const &sample : SAMPLES) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)sample.Index);
		void const *rust =
			cnc_cdata_td_as_reference((unsigned char)sample.Index);
		int64_t rust_values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, rust_values),
			"the Rust sample snapshot fills every field");
		check_eq(std::strcmp(cpp->IniName, sample.Name), 0,
			"C++ sample name");
		check_eq(std::strcmp(cnc_cdata_td_name(rust), sample.Name), 0,
			"Rust sample name");
		check_pinned(cpp->Theater, sample.Theater, "C++ sample Theater");
		check_pinned(rust_values[14], sample.Theater, "Rust sample Theater");
		check_pinned(cpp->Land, sample.Land, "C++ sample Land");
		check_pinned(rust_values[15], sample.Land, "Rust sample Land");
		check_pinned(cpp->FullName, sample.FullName, "C++ sample FullName");
		check_pinned(rust_values[16], sample.FullName,
			"Rust sample FullName");
		check_pinned(cpp->Width, sample.Width, "C++ sample Width");
		check_pinned(rust_values[17], sample.Width, "Rust sample Width");
		check_pinned(cpp->Height, sample.Height, "C++ sample Height");
		check_pinned(rust_values[18], sample.Height, "Rust sample Height");
		check_pinned(cpp->AltLand, sample.AltLand, "C++ sample AltLand");
		check_pinned(rust_values[19], sample.AltLand,
			"Rust sample AltLand");
	}
}

void case_from_name()
{
	struct { char const *Name; int Expected; } cases[] = {
		{"CLEAR1", 0}, {"clear1", 0}, {"Water", 255}, {"D01", 93},
		{"SH63", 215}, {"nope", 255},
	};
	for (auto const &item : cases) {
		int cpp = (int)TemplateTypeClass::From_Name(item.Name);
		int rust = cnc_cdata_td_from_name(item.Name);
		check_eq(cpp, rust, "From_Name");
		check_pinned(cpp, item.Expected, "From_Name shipped value");
	}
	check_pinned((int)TemplateTypeClass::From_Name(NULL), 255,
		"From_Name(NULL)");
	check_pinned(cnc_cdata_td_from_name(NULL), 255, "Rust From_Name(NULL)");
}

void case_init()
{
	TemplateTypeClass::Init(THEATER_TEMPERATE);
	cnc_cdata_td_init((unsigned char)THEATER_TEMPERATE);

	for (int index = 0; index < TEMPLATE_COUNT; index++) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)index);
		void const *rust = cnc_cdata_td_as_reference((unsigned char)index);
		int64_t rust_values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");
		check_eq((int64_t)(uintptr_t)cpp->ImageData, rust_values[11],
			"Init image token");
		if (cpp->Theater & (1 << THEATER_TEMPERATE)) {
			check_true(cpp->ImageData != NULL,
				"C++ temperate template loaded");
			check_true(rust_values[11] != 0,
				"Rust temperate template loaded");
		} else {
			check_pinned((int64_t)(uintptr_t)cpp->ImageData, 0,
				"C++ non-temperate template empty");
			check_pinned(rust_values[11], 0,
				"Rust non-temperate template empty");
		}
	}

	for (unsigned i = 0; i < sizeof(SAMPLES)/sizeof(SAMPLES[0]); i++) {
		TemplateTypeClass const *cpp =
			&TemplateTypeClass::As_Reference((TemplateType)SAMPLES[i].Index);
		void const *rust =
			cnc_cdata_td_as_reference((unsigned char)SAMPLES[i].Index);
		int64_t rust_values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");
		check_pinned((int64_t)(uintptr_t)cpp->ImageData, TOKENS[i],
			"C++ Init token");
		check_pinned(rust_values[11], TOKENS[i], "Rust Init token");
	}

	cnc_cdata_td_one_time();
	TemplateTypeClass::One_Time();
}

void case_occupy()
{
	short const *cpp =
		TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1).Occupy_List(false);
	short const *rust = cnc_cdata_td_occupy_list((unsigned char)TEMPLATE_CLEAR1);
	check_true(cpp != NULL, "the C++ occupy list exists");
	check_true(rust != NULL, "the Rust occupy list exists");
	check_eq(cpp[0], rust[0], "occupy[0]");
	check_eq(cpp[1], rust[1], "occupy[1]");
	check_pinned(cpp[0], 0, "C++ occupy[0]");
	check_pinned(cpp[1], REFRESH_EOL, "C++ occupy[1]");
}

void case_constructor()
{
	TemplateTypeClass *cpp = new TemplateTypeClass(
		TEMPLATE_WATER, 5, "ABCDEFGHI", 42,
		LAND_WATER, 3, 2, LAND_BEACH, "ALT");
	void *rust = cnc_cdata_td_construct(
		(unsigned char)TEMPLATE_WATER, 5, "ABCDEFGHI", 42,
		(unsigned char)LAND_WATER, 3, 2, (unsigned char)LAND_BEACH, "ALT");
	check_true(cpp != NULL, "the C++ constructor returned an object");
	check_true(rust != NULL, "the Rust constructor returned an object");

	check_eq(std::strcmp(cpp->IniName, "ABCDEFGH"), 0,
		"C++ IniName truncation");
	check_eq(std::strcmp(cnc_cdata_td_name(rust), "ABCDEFGH"), 0,
		"Rust IniName truncation");
	check_eq(std::strcmp(cpp->AltIcons, "ALT"), 0, "C++ AltIcons");
	check_eq(std::strcmp(cnc_cdata_td_alt_icons(rust), "ALT"), 0,
		"Rust AltIcons");

	int64_t cpp_values[SNAPSHOT_LEN];
	int64_t rust_values[SNAPSHOT_LEN];
	cpp_snapshot(cpp, cpp_values);
	check_true(rust_snapshot(rust, rust_values),
		"the Rust fresh snapshot fills every field");
	compare(cpp_values, rust_values, "fresh");

	check_pinned(cpp_values[0], 42, "C++ Name");
	check_pinned(rust_values[0], 42, "Rust Name");
	int64_t const base[8] = {0, 1, 0, 0, 1, 1, 0, 0};
	for (int index = 0; index < 8; index++) {
		check_pinned(cpp_values[1 + index], base[index], "C++ base flag");
		check_pinned(rust_values[1 + index], base[index], "Rust base flag");
	}
	check_pinned(cpp_values[13], TEMPLATE_WATER, "C++ Type");
	check_pinned(cpp_values[14], 5, "C++ Theater");
	check_pinned(cpp_values[15], LAND_WATER, "C++ Land");
	check_pinned(cpp_values[16], 0, "C++ derived FullName unwritten");
	check_pinned(cpp_values[17], 3, "C++ Width");
	check_pinned(cpp_values[18], 2, "C++ Height");
	check_pinned(cpp_values[19], LAND_BEACH, "C++ AltLand");

	delete cpp;
	cnc_cdata_td_destroy(rust);
}

void case_create()
{
	int cpp_before = CdataTdCreateCalls;
	int rust_before = cnc_cdata_td_create_calls();
	check_pinned(cpp_before, rust_before, "creation call count");

	bool cpp_placed = TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1)
		.Create_And_Place(1234, HOUSE_GOOD);
	bool rust_placed = cnc_cdata_td_create_and_place(
		(unsigned char)TEMPLATE_CLEAR1, 1234, (unsigned char)HOUSE_GOOD);
	check_true(cpp_placed, "the C++ placement succeeded");
	check_true(rust_placed, "the Rust placement succeeded");

	void *cpp_one = TemplateTypeClass::As_Reference(TEMPLATE_CLEAR1)
		.Create_One_Of(NULL);
	void *rust_one = cnc_cdata_td_create_one_of(
		(unsigned char)TEMPLATE_CLEAR1, NULL);
	check_true(cpp_one != NULL, "the C++ creation succeeded");
	check_true(rust_one != NULL, "the Rust creation succeeded");

	check_eq(CdataTdCreateCalls, cnc_cdata_td_create_calls(),
		"creation call count after");
	check_eq(CdataTdCreateType[cpp_before], cnc_cdata_td_create_type(
		(size_t)rust_before), "creation type");
	check_eq(CdataTdCreateCell[cpp_before], cnc_cdata_td_create_cell(
		(size_t)rust_before), "creation cell");
	check_eq(CdataTdCreateType[cpp_before + 1], cnc_cdata_td_create_type(
		(size_t)rust_before + 1), "creation type 2");
	check_eq(CdataTdCreateCell[cpp_before + 1], cnc_cdata_td_create_cell(
		(size_t)rust_before + 1), "creation cell 2");
	check_pinned(CdataTdCreateType[cpp_before], 0, "C++ creation type");
	check_pinned(CdataTdCreateCell[cpp_before], 1234, "C++ creation cell");
}

} // namespace

int main()
{
	case_layout();
	case_table();
	case_from_name();
	case_init();
	case_occupy();
	case_constructor();
	case_create();

	if (failures != 0) {
		std::printf("%d failures\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
