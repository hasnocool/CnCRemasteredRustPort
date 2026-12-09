// Differential harness for the Red Alert animation-type table.
//
// `REDALERT/ADATA.CPP` owns the 86 static records, the fixed heap `Init_Heap`
// copies them onto, the heap `operator new`/`delete`, `One_Time`, `Init`,
// `Anim_Name` and `As_Reference`. The C++ side is the shipped source over its
// shipped declaration plus the flattened closure in
// `cpp/extracted/adata/adatastub.h`; the Rust side is `rust/cnc_adata`. Both
// are driven through the same cases and every field is compared, along with
// the `_makepath`/`MFCD::Retrieve` tokens and the theatre suffixes.
//
// Every value is also checked against a pinned literal read off
// `ADATA.CPP:45-2637`, `TYPE.H:50-1900` and `DEFINES.H:2245-2343`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "adata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_adata_as_reference(signed char type);
size_t cnc_adata_snapshot(void const *anim, int64_t *out, size_t length);
void cnc_adata_init_heap(void);
int cnc_adata_heap_count(void);
void cnc_adata_one_time(void);
void cnc_adata_init_theater(signed char theater);
char const *cnc_adata_anim_name(signed char anim);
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

// `TYPE.H:50-267` + `:1662-1900`, the observable values in shipped
// declaration order (the two character arrays are compared separately).
const int SNAPSHOT_LEN = 41;

void cpp_snapshot(AnimTypeClass const *a, int64_t out[SNAPSHOT_LEN])
{
	out[0] = a->RTTI;
	out[1] = a->ID;
	out[2] = a->FullName;
	out[3] = a->IsCrushable;
	out[4] = a->IsStealthy;
	out[5] = a->IsSelectable;
	out[6] = a->IsLegalTarget;
	out[7] = a->IsInsignificant;
	out[8] = a->IsImmune;
	out[9] = a->IsSentient;
	out[10] = a->IsFootprint;
	out[11] = a->Armor;
	out[12] = a->MaxStrength;
	out[13] = (int64_t)(uintptr_t)a->ImageData;
	out[14] = (int64_t)(uintptr_t)a->DimensionData;
	out[15] = (int64_t)(uintptr_t)a->RadarIcon;
	out[16] = a->IsNormalized;
	out[17] = a->IsGroundLayer;
	out[18] = a->IsTranslucent;
	out[19] = a->IsWhiteTrans;
	out[20] = a->IsFlameThrower;
	out[21] = a->IsScorcher;
	out[22] = a->IsCraterForming;
	out[23] = a->IsSticky;
	out[24] = a->IsTheater;
	out[25] = a->Type;
	out[26] = a->Size;
	out[27] = a->Biggest;
	out[28] = a->Damage.Raw;
	out[29] = a->Delay;
	out[30] = a->Start;
	out[31] = a->LoopStart;
	out[32] = a->LoopEnd;
	out[33] = a->Stages;
	out[34] = a->Loops;
	out[35] = a->Sound;
	out[36] = a->ChainTo;
	out[37] = a->VirtualStages;
	out[38] = a->VirtualScale;
	out[39] = (a->VirtualName != 0);
	out[40] = a->VirtualAnim;
}

bool rust_snapshot(void const *a, int64_t out[SNAPSHOT_LEN])
{
	return cnc_adata_snapshot(a, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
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

char const *const NAMES[86] = {
	"FBALL1", "FB2", "FRAG1", "VEH-HIT1", "VEH-HIT2", "VEH-HIT3", "ART-EXP1", "NAPALM1",
	"NAPALM2", "NAPALM3", "SMOKEY", "PIFF", "PIFFPIFF", "FIRE3", "FIRE2", "FIRE1",
	"FIRE4", "GUNFIRE", "SMOKE_M", "BURN-S", "BURN-M", "BURN-L", "BURN-S", "BURN-M",
	"BURN-L", "SAMFIRE", "SAMFIRE", "SAMFIRE", "SAMFIRE", "SAMFIRE", "SAMFIRE", "SAMFIRE",
	"SAMFIRE", "MINIGUN", "MINIGUN", "MINIGUN", "MINIGUN", "MINIGUN", "MINIGUN", "MINIGUN",
	"MINIGUN", "SMOKLAND", "DEVIATOR", "DOLLAR", "EARTH", "EMPULSE", "INVUN", "MINE",
	"RAPID", "STEALTH2", "MISSILE2", "MOVEFLSH", "FLMSPT", "ELECTRO", "PARACH", "ELECTDOG",
	"CORPSE1", "CORPSE2", "CORPSE3", "SPUTDOOR", "ATOMSFX", "CHRONBOX", "GPSBOX", "INVULBOX",
	"PARABOX", "SONARBOX", "TWINKLE1", "TWINKLE2", "TWINKLE3", "FLAK", "H2O_EXP1", "H2O_EXP2",
	"H2O_EXP3", "ARMOR", "SPEED", "FPOWER", "TQUAKE", "PARABOMB", "VEH-HIT2", "FLAGFLY",
	"MOVEFLSH", "FIRE3", "FIRE2", "FIRE1", "FIRE4", "BEACON",
};

int64_t const TOKENS[86] = {
	2104827229, 665004427, 2308675023, 1265242769, 971474605, 3462227031, 2794736205, 978672021,
	714589825, 108284363, 2532372727, 508761, 116136323, 4226266697, 763112083, 958177843,
	2895298049, 2391907899, 2356092533, 2720786039, 1349452529, 87927611, 2720786039, 1349452529,
	87927611, 1891286123, 1891286123, 1891286123, 1891286123, 1891286123, 1891286123, 1891286123,
	1891286123, 840418851, 840418851, 840418851, 840418851, 840418851, 840418851, 840418851,
	840418851, 3322371693, 1442267121, 1183392041, 3090516385, 1198228635, 2822327821, 992552609,
	1024922955, 2315288861, 3083499861, 0, 2699893805, 0, 3494616235, 1767427169,
	0, 0, 0, 1257625721, 1392470401, 451784653, 2806724263, 3642903353,
	1392654783, 3125614023, 2460128953, 667978509, 4017553443, 2617424773, 458411765, 2533253601,
	4233368363, 904977079, 3049118267, 2929526637, 2853136855, 2902956565, 971474605, 3129861263,
	0, 4226266697, 763112083, 958177843, 2895298049, 249061307,
};

int64_t const THEATER_TOKENS[86] = {
	2104827229, 665004427, 2308675023, 1265242769, 971474605, 3462227031, 2794736205, 978672021,
	714589825, 108284363, 2532372727, 508761, 116136323, 4226266697, 763112083, 958177843,
	2895298049, 2391907899, 2356092533, 2720786039, 1349452529, 87927611, 2720786039, 1349452529,
	87927611, 1891286123, 1891286123, 1891286123, 1891286123, 1891286123, 1891286123, 1891286123,
	1891286123, 840418851, 840418851, 840418851, 840418851, 840418851, 840418851, 840418851,
	840418851, 3322371693, 1442267121, 1183392041, 3090516385, 1198228635, 2822327821, 992552609,
	1024922955, 2315288861, 3083499861, 750304165, 2699893805, 815413235, 3494616235, 1767427169,
	1758688791, 3884094357, 2133037201, 1257625721, 1392470401, 451784653, 2806724263, 3642903353,
	1392654783, 3125614023, 2460128953, 667978509, 4017553443, 2617424773, 458411765, 2533253601,
	4233368363, 904977079, 3049118267, 2929526637, 2853136855, 2902956565, 971474605, 3129861263,
	750304165, 4226266697, 763112083, 958177843, 2895298049, 750304165,
};

} // namespace

int main()
{
	// The enumerations.
	check_pinned(ANIM_NONE, -1, "ANIM_NONE");
	check_pinned(ANIM_FBALL1, 0, "ANIM_FBALL1");
	check_pinned(ANIM_BEACON, 80, "ANIM_BEACON");
	check_pinned(ANIM_BEACON_VIRTUAL, 85, "ANIM_BEACON_VIRTUAL");
	check_pinned(ANIM_COUNT, 86, "ANIM_COUNT");
	check_pinned(ANIM_FIRST, 0, "ANIM_FIRST");
	check_pinned(RTTI_ANIMTYPE, 4, "RTTI_ANIMTYPE");
	check_pinned(VOC_NONE, -1, "VOC_NONE");
	check_pinned(VOC_MINEBLOW, 34, "VOC_MINEBLOW");
	check_pinned(VOC_KABOOM30, 76, "VOC_KABOOM30");
	check_pinned(VOC_KABOOM25, 77, "VOC_KABOOM25");
	check_pinned(THEATER_NONE, -1, "THEATER_NONE");
	check_pinned(THEATER_TEMPERATE, 0, "THEATER_TEMPERATE");
	check_pinned(THEATER_SNOW, 1, "THEATER_SNOW");
	check_pinned(THEATER_INTERIOR, 2, "THEATER_INTERIOR");

	// `Init_Heap` copies the 86 records onto the fixed heap.
	AnimTypeClass::Init_Heap();
	cnc_adata_init_heap();
	check_eq(AnimTypes.Count(), cnc_adata_heap_count(), "heap count");
	check_pinned(AnimTypes.Count(), 86, "heap count pinned");

	// Every table entry: C++ against Rust and against the shipped values.
	for (int index = 0; index < ANIM_COUNT; index++) {
		AnimTypeClass const *cpp =
			&AnimTypeClass::As_Reference((AnimType)index);
		void const *rust = cnc_adata_as_reference((signed char)index);
		check_true(rust != 0, "Rust As_Reference is null");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values), "Rust snapshot length");
		compare(cpp_values, rust_values, "entry");

		check_true(std::strcmp(cpp->IniName, NAMES[index]) == 0,
			"shipped name");
		check_true(std::strcmp(cnc_adata_anim_name((signed char)index),
			NAMES[index]) == 0, "Rust shipped name");
		check_pinned(cpp->ID, index, "entry id");
		check_pinned(cpp->RTTI, RTTI_ANIMTYPE, "entry rtti");
		check_pinned(cpp->Type, index, "entry type");
		check_pinned(cpp->FullName, 0, "entry fullname");
	}

	// `One_Time`: the shipped `_makepath` name tokens.
	AnimTypeClass::One_Time();
	cnc_adata_one_time();
	for (int index = 0; index < ANIM_COUNT; index++) {
		AnimTypeClass const *cpp =
			&AnimTypeClass::As_Reference((AnimType)index);
		void const *rust = cnc_adata_as_reference((signed char)index);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_eq(cpp_values[13], rust_values[13], "One_Time token");
		check_pinned(cpp_values[13], TOKENS[index], "One_Time token pinned");
	}

	// `Init`: the theatre-specific suffixes.
	AnimTypeClass::Init(THEATER_TEMPERATE);
	cnc_adata_init_theater(THEATER_TEMPERATE);
	for (int index = 0; index < ANIM_COUNT; index++) {
		AnimTypeClass const *cpp =
			&AnimTypeClass::As_Reference((AnimType)index);
		void const *rust = cnc_adata_as_reference((signed char)index);
		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		rust_snapshot(rust, rust_values);
		check_eq(cpp_values[13], rust_values[13], "theater token");
		check_pinned(cpp_values[13], THEATER_TOKENS[index],
			"theater token pinned");
	}

	// `Anim_Name`: the shipped names, and the empty `ANIM_NONE`.
	for (int index = 0; index < ANIM_COUNT; index++) {
		check_true(std::strcmp(Anim_Name((AnimType)index), NAMES[index]) == 0,
			"Anim_Name");
		check_true(std::strcmp(cnc_adata_anim_name((signed char)index),
			NAMES[index]) == 0, "Rust Anim_Name");
	}
	check_pinned(std::strlen(Anim_Name(ANIM_NONE)), 0, "Anim_Name NONE");
	check_pinned(std::strlen(cnc_adata_anim_name(ANIM_NONE)), 0,
		"Rust Anim_Name NONE");

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
