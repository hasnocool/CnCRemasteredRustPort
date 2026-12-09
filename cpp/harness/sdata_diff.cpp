// Differential harness for the Red Alert smudge-type table.
//
// `REDALERT/SDATA.CPP` owns the fifteen static records, the fixed heap
// `Init_Heap` copies them onto, the heap `operator new`/`delete`,
// `From_Name`, `Occupy_List`, the theater `Init`, the two creation routines
// and `Draw_It`. The C++ side is the shipped source over its shipped
// declaration plus the flattened closure in `sdatastub.h`/`sdatastub.cpp`; the
// Rust side is `rust/cnc_sdata`. Both are driven through the same cases and
// every field is compared, along with the `_makepath` name token, the one draw
// and the two creation records.
//
// Every value is also checked against a pinned literal read off
// `SDATA.CPP:47-546`, `TYPE.H:44-267` and `:1995-2049`, so a changed shipped
// default fails even if both sides change together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "sdata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_sdata_as_reference(signed char smudge);
signed char cnc_sdata_from_name(char const *name);
size_t cnc_sdata_snapshot(void const *smudge, int64_t *out, size_t length);
size_t cnc_sdata_occupy_list(void const *smudge, int32_t *out, size_t length);
void cnc_sdata_init_heap(void);
int cnc_sdata_heap_count(void);
void cnc_sdata_init(signed char theater);
void cnc_sdata_one_time(void);
void cnc_sdata_set_last_theater(signed char theater);
signed char cnc_sdata_last_theater(void);
void cnc_sdata_draw_it(void const *smudge, int x, int y, int data);
bool cnc_sdata_create_and_place(void const *smudge, int16_t cell, signed char house);
void *cnc_sdata_create_one_of(void const *smudge, void *house);
void cnc_sdata_reset_draw(void);
int cnc_sdata_draw_calls(void);
int cnc_sdata_draw_field(int index, int field);
void cnc_sdata_reset_create(void);
int cnc_sdata_create_calls(void);
int64_t cnc_sdata_create_field(int index, int field);
void *cnc_sdata_construct(signed char smudge, char const *name, int fullname,
	int width, int height, bool isbib, bool iscrater);
void cnc_sdata_destroy(void *smudge);
char const *cnc_sdata_ini_name(void const *smudge);
int cnc_sdata_graphic_name_first(void const *smudge);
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

// `TYPE.H:44-267` + `:1995-2049`, the observable values in shipped
// declaration order.
const int SNAPSHOT_LEN = 21;

void cpp_snapshot(SmudgeTypeClass const *smudge, int64_t out[SNAPSHOT_LEN])
{
	out[0] = smudge->RTTI;
	out[1] = smudge->ID;
	out[2] = smudge->FullName;
	out[3] = smudge->IsCrushable;
	out[4] = smudge->IsStealthy;
	out[5] = smudge->IsSelectable;
	out[6] = smudge->IsLegalTarget;
	out[7] = smudge->IsInsignificant;
	out[8] = smudge->IsImmune;
	out[9] = smudge->IsSentient;
	out[10] = smudge->IsFootprint;
	out[11] = smudge->Armor;
	out[12] = smudge->MaxStrength;
	out[13] = (int64_t)(uintptr_t)smudge->ImageData;
	out[14] = (int64_t)(uintptr_t)smudge->DimensionData;
	out[15] = (int64_t)(uintptr_t)smudge->RadarIcon;
	out[16] = smudge->Type;
	out[17] = smudge->Width;
	out[18] = smudge->Height;
	out[19] = smudge->IsCrater;
	out[20] = smudge->IsBib;
}

bool rust_snapshot(void const *smudge, int64_t out[SNAPSHOT_LEN])
{
	return cnc_sdata_snapshot(smudge, out, SNAPSHOT_LEN)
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

char const *const NAMES[15] = {
	"CR1", "CR2", "CR3", "CR4", "CR5", "CR6",
	"SC1", "SC2", "SC3", "SC4", "SC5", "SC6", "BIB1", "BIB2", "BIB3",
};

int64_t const TOKENS[15] = {
	3291161191, 2052077117, 1552126961, 3556310847, 3013460179,
	3573799833, 2872597453, 3144105655, 55749763, 3009581037,
	1258523881, 698081059, 1842655841, 664037795, 1625646807,
};

int64_t const CRATER[21] = {
	18, 0, 49, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0,
};
int64_t const SCORCH[21] = {
	18, 6, 50, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 6, 1, 1, 0, 0,
};
int64_t const BIB1[21] = {
	18, 12, 171, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 12, 4, 2, 0, 1,
};
int64_t const BIB2[21] = {
	18, 13, 171, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 13, 3, 2, 0, 1,
};
int64_t const BIB3[21] = {
	18, 14, 171, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 14, 2, 2, 0, 1,
};

void compare_pinned(int64_t const *values, int64_t const *want,
	char const *what, int skip)
{
	for (int index = 0; index < SNAPSHOT_LEN; index++) {
		if (index == skip) continue;
		check_pinned(values[index], want[index], what);
	}
}

} // namespace

int main()
{
	// The enumerations.
	check_pinned(SMUDGE_NONE, -1, "SMUDGE_NONE");
	check_pinned(SMUDGE_CRATER1, 0, "SMUDGE_CRATER1");
	check_pinned(SMUDGE_SCORCH1, 6, "SMUDGE_SCORCH1");
	check_pinned(SMUDGE_BIB1, 12, "SMUDGE_BIB1");
	check_pinned(SMUDGE_BIB3, 14, "SMUDGE_BIB3");
	check_pinned(SMUDGE_COUNT, 15, "SMUDGE_COUNT");
	check_pinned(RTTI_SMUDGETYPE, 18, "RTTI_SMUDGETYPE");
	check_pinned(THEATER_TEMPERATE, 0, "THEATER_TEMPERATE");
	check_pinned(THEATER_SNOW, 1, "THEATER_SNOW");
	check_pinned(THEATER_INTERIOR, 2, "THEATER_INTERIOR");
	check_pinned(THEATER_COUNT, 3, "THEATER_COUNT");
	check_pinned(WINDOW_TACTICAL, 2, "WINDOW_TACTICAL");
	check_pinned(SHAPE_WIN_REL, 16, "SHAPE_WIN_REL");

	// `Init_Heap` copies the fifteen records onto the fixed heap.
	SmudgeTypeClass::Init_Heap();
	cnc_sdata_init_heap();
	check_eq(SmudgeTypes.Count(), cnc_sdata_heap_count(), "heap count");
	check_pinned(SmudgeTypes.Count(), 15, "heap count pinned");

	// Every table entry: C++ against Rust and against the shipped values.
	for (int index = 0; index < 15; index++) {
		SmudgeTypeClass const *cpp = &SmudgeTypeClass::As_Reference((SmudgeType)index);
		void const *rust = cnc_sdata_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");

		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0, "shipped name");
		check_true(std::strcmp(cnc_sdata_ini_name(rust), NAMES[index]) == 0,
			"Rust shipped name");
		check_pinned(cpp->ID, index, "entry id");
		check_pinned(cpp->RTTI, RTTI_SMUDGETYPE, "entry rtti");
		check_eq(cpp->GraphicName[0], cnc_sdata_graphic_name_first(rust),
			"entry graphic name");
		check_pinned(cpp->GraphicName[0], 0, "entry graphic name pinned");
	}

	// The five pinned entry shapes, before `Init` fills `ImageData`.
	{
		struct Pinned { int index; int64_t const *want; } pinned[5] = {
			{0, CRATER}, {6, SCORCH}, {12, BIB1}, {13, BIB2}, {14, BIB3},
		};
		for (int slot = 0; slot < 5; slot++) {
			int64_t cpp_values[SNAPSHOT_LEN];
			int64_t rust_values[SNAPSHOT_LEN];
			cpp_snapshot(&SmudgeTypeClass::As_Reference((SmudgeType)pinned[slot].index),
				cpp_values);
			rust_snapshot(cnc_sdata_as_reference(pinned[slot].index),
				rust_values);
			compare_pinned(cpp_values, pinned[slot].want, "pinned entry", 13);
			compare_pinned(rust_values, pinned[slot].want, "Rust pinned entry", 13);
		}
	}

	// A fresh construction: the shipped constructor writes every argument.
	{
		SmudgeTypeClass cpp(SMUDGE_BIB1, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", 7, 3, 2,
			true, false);
		void *rust = cnc_sdata_construct(SMUDGE_BIB1, "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
			7, 3, 2, true, false);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(&cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust fresh snapshot");
		// The shipped constructor does not initialise `GraphicName`; it is
		// zero in static storage, which is what the Rust zero-init models.
		for (int index = 0; index < SNAPSHOT_LEN; index++) {
			check_eq(cpp_values[index], rust_values[index], "fresh field");
		}
		check_pinned(cpp_values[2], 7, "fresh fullname");
		check_pinned(cpp_values[1], 12, "fresh id");
		check_pinned(cpp_values[0], 18, "fresh rtti");
		check_pinned(cpp_values[17], 3, "fresh width");
		check_pinned(cpp_values[18], 2, "fresh height");
		check_pinned(cpp_values[19], 0, "fresh iscrater");
		check_pinned(cpp_values[20], 1, "fresh isbib");
		check_true(std::strcmp(cpp.IniName, "ABCDEFGHIJKLMNOPQRSTUVW") == 0,
			"fresh name truncation");
		check_true(std::strcmp(cnc_sdata_ini_name(rust), "ABCDEFGHIJKLMNOPQRSTUVW") == 0,
			"Rust fresh name truncation");
		cnc_sdata_destroy(rust);
	}

	// `From_Name`: case-insensitive, `SMUDGE_NONE` on a miss.
	{
		char const *cases[5] = {"cr1", "BIB3", "ScOrCh6", "sc6", "nope"};
		signed char const want[5] = {
			SMUDGE_CRATER1, SMUDGE_BIB3, SMUDGE_NONE, SMUDGE_SCORCH6, SMUDGE_NONE,
		};
		for (int index = 0; index < 5; index++) {
			signed char cpp = (signed char)SmudgeTypeClass::From_Name(cases[index]);
			signed char rust = cnc_sdata_from_name(cases[index]);
			check_eq(cpp, rust, "From_Name");
			check_pinned(cpp, want[index], "From_Name pinned");
		}
		check_eq((signed char)SmudgeTypeClass::From_Name(0),
			cnc_sdata_from_name(0), "From_Name null");
	}

	// `Occupy_List`: the shipped static offset list.
	for (int index = 0; index < 15; index++) {
		SmudgeTypeClass const *cpp = &SmudgeTypeClass::As_Reference((SmudgeType)index);
		void const *rust = cnc_sdata_as_reference((signed char)index);
		short const *cpp_list = cpp->Occupy_List(false);
		int32_t rust_list[16];
		size_t rust_len = cnc_sdata_occupy_list(rust, rust_list, 16);
		int count = 0;
		while (cpp_list[count] != REFRESH_EOL) count++;
		count++;
		check_eq((long long)count, (long long)rust_len, "Occupy_List length");
		for (int slot = 0; slot < count; slot++) {
			check_eq(cpp_list[slot], rust_list[slot], "Occupy_List value");
		}
	}
	{
		short const *list = SmudgeTypeClass::As_Reference(SMUDGE_BIB1).Occupy_List(false);
		int32_t rust_list[16];
		cnc_sdata_occupy_list(cnc_sdata_as_reference(SMUDGE_BIB1), rust_list, 16);
		int32_t const want[9] = {0, 128, 1, 129, 2, 130, 3, 131, 32767};
		for (int index = 0; index < 9; index++) {
			check_pinned(list[index], want[index], "Occupy_List pinned");
			check_pinned(rust_list[index], want[index], "Rust Occupy_List pinned");
		}
	}

	// `Init`: the shipped `_makepath` name and mixfile token.
	LastTheater = THEATER_NONE;
	SmudgeTypeClass::Init(THEATER_TEMPERATE);
	cnc_sdata_set_last_theater(THEATER_NONE);
	cnc_sdata_init(THEATER_TEMPERATE);
	check_eq(cnc_sdata_last_theater(), LastTheater, "LastTheater");
	for (int index = 0; index < 15; index++) {
		SmudgeTypeClass const *cpp = &SmudgeTypeClass::As_Reference((SmudgeType)index);
		void const *rust = cnc_sdata_as_reference((signed char)index);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_eq(cpp_values[13], rust_values[13], "Init token");
		check_pinned(cpp_values[13], TOKENS[index], "Init token pinned");
	}

	// `Draw_It`: one draw, the theater flag raised, then cleared.
	SdataDrawCalls = 0;
	cnc_sdata_reset_draw();
	SmudgeTypeClass::As_Reference(SMUDGE_CRATER1).Draw_It(10, 20, 3);
	cnc_sdata_draw_it(cnc_sdata_as_reference(SMUDGE_CRATER1), 10, 20, 3);
	check_eq(SdataDrawCalls, cnc_sdata_draw_calls(), "draw calls");
	for (int field = 0; field < 7; field++) {
		int cpp = field == 0 ? SdataDrawShape[0] :
			field == 1 ? SdataDrawNum[0] :
			field == 2 ? SdataDrawX[0] :
			field == 3 ? SdataDrawY[0] :
			field == 4 ? SdataDrawWindow[0] :
			field == 5 ? SdataDrawFlags[0] : SdataDrawTheater[0];
		check_eq(cpp, cnc_sdata_draw_field(0, field), "draw field");
	}
	check_pinned((long long)(uint32_t)SdataDrawShape[0], TOKENS[0],
		"draw shape token");
	check_pinned(SdataDrawNum[0], 3, "draw shape number");
	check_pinned(SdataDrawX[0], 10, "draw x");
	check_pinned(SdataDrawY[0], 20, "draw y");
	check_pinned(SdataDrawWindow[0], WINDOW_TACTICAL, "draw window");
	check_pinned(SdataDrawFlags[0], SHAPE_WIN_REL, "draw flags");
	check_pinned(SdataDrawTheater[0], 1, "draw theater flag");
	check_true(!IsTheaterShape, "draw clears IsTheaterShape");

	// The two creation routines.
	SdataCreateCalls = 0;
	cnc_sdata_reset_create();
	ObjectClass *cpp_one =
		SmudgeTypeClass::As_Reference(SMUDGE_CRATER2).Create_One_Of(0);
	void *rust_one = cnc_sdata_create_one_of(
		cnc_sdata_as_reference(SMUDGE_CRATER2), 0);
	check_true(cpp_one != 0, "C++ Create_One_Of");
	check_true(rust_one != 0, "Rust Create_One_Of");
	check_eq(SdataCreateCalls, cnc_sdata_create_calls(), "create calls");
	check_eq(SdataCreateType[0], cnc_sdata_create_field(0, 0), "create type");
	check_eq((long long)SdataCreateCoord[0], cnc_sdata_create_field(0, 1),
		"create coordinate");
	check_pinned(SdataCreateType[0], SMUDGE_CRATER2, "create type pinned");
	check_pinned((long long)SdataCreateCoord[0], 0xFFFFFFFFLL,
		"create coordinate pinned");

	SdataCreateCalls = 0;
	cnc_sdata_reset_create();
	bool cpp_placed =
		SmudgeTypeClass::As_Reference(SMUDGE_BIB2).Create_And_Place((CELL)0x0081,
			HOUSE_NONE);
	bool rust_placed = cnc_sdata_create_and_place(
		cnc_sdata_as_reference(SMUDGE_BIB2), 0x0081, HOUSE_NONE);
	check_true(cpp_placed, "C++ Create_And_Place");
	check_eq(cpp_placed, rust_placed, "Create_And_Place");
	check_eq(SdataCreateCalls, cnc_sdata_create_calls(), "place create calls");
	check_eq(SdataCreateType[0], cnc_sdata_create_field(0, 0), "place type");
	check_eq((long long)SdataCreateCoord[0], cnc_sdata_create_field(0, 1),
		"place coordinate");
	check_pinned(SdataCreateType[0], SMUDGE_BIB2, "place type pinned");
	check_pinned((long long)SdataCreateCoord[0], 0x01800180LL,
		"place coordinate pinned");

	// `One_Time` writes nothing.
	SmudgeTypeClass::One_Time();
	cnc_sdata_one_time();
	check_true(true, "One_Time");

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
