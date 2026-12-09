// Differential harness for the Tiberian Dawn animation-type table.
//
// `TIBERIANDAWN/ADATA.CPP` owns the 85 live static entries, the `Pointers`
// array, the twenty-four-argument constructor and `One_Time`. The C++ side is
// the shipped source over its shipped declaration plus the flattened closure
// in `adatastub.h`/`adatastub.cpp`; the Rust side is `rust/cnc_adata_td`.
// Both are driven through the same cases and every field is compared, along
// with the `_makepath` name and the mixfile image token.
//
// Every value is also checked against a pinned literal read off
// `ADATA.CPP:2440-2629` and `TYPE.H:232-1684`, so a changed shipped default
// fails even if both sides change together.
//
// The flattened `MixFileClass::Retrieve` returns the FNV-1a hash of the
// `_makepath` name (forced odd), so `ImageData` is a name token, never a real
// image and never dereferenced.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#include "adata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_adata_td_construct(
	signed char anim, char const *name, int size, int biggest,
	bool isnormal, bool iswhitetrans, bool isscorcher, bool iscrater,
	bool issticky, bool ground, bool istrans, bool isflame,
	unsigned damage, int delaytime, int start, int loopstart, int loopend,
	int stages, int loops, signed char sound, signed char chainto,
	int virtualstages, int virtualscale, signed char virtualanim);
void cnc_adata_td_destroy(void *anim);
char const *cnc_adata_td_name(void const *anim);
size_t cnc_adata_td_snapshot(void const *anim, int64_t *out, size_t length);
void const *cnc_adata_td_as_reference(signed char anim);
void cnc_adata_td_one_time(void);
size_t cnc_adata_td_size(void);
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

// `TYPE.H:232-1680`, the observable values in shipped declaration order.
// `ImageData` and `RadarIcon` are carried as their integer tokens.
const int SNAPSHOT_LEN = 36;

void cpp_snapshot(AnimTypeClass const *anim, int64_t out[SNAPSHOT_LEN])
{
	out[0] = anim->Name;
	out[1] = anim->IsCrushable;
	out[2] = anim->IsStealthy;
	out[3] = anim->IsSelectable;
	out[4] = anim->IsLegalTarget;
	out[5] = anim->IsInsignificant;
	out[6] = anim->IsImmune;
	out[7] = anim->IsFlammable;
	out[8] = anim->IsSentient;
	out[9] = anim->Armor;
	out[10] = anim->MaxStrength;
	out[11] = (int64_t)(uintptr_t)anim->ImageData;
	out[12] = (int64_t)(uintptr_t)anim->RadarIcon;
	out[13] = anim->IsNormalized;
	out[14] = anim->IsGroundLayer;
	out[15] = anim->IsTranslucent;
	out[16] = anim->IsWhiteTrans;
	out[17] = anim->IsFlameThrower;
	out[18] = anim->IsScorcher;
	out[19] = anim->IsCraterForming;
	out[20] = anim->IsSticky;
	out[21] = anim->Type;
	out[22] = anim->Size;
	out[23] = anim->Biggest;
	out[24] = anim->Damage;
	out[25] = anim->Delay;
	out[26] = anim->Start;
	out[27] = anim->LoopStart;
	out[28] = anim->LoopEnd;
	out[29] = anim->Stages;
	out[30] = anim->Loops;
	out[31] = anim->Sound;
	out[32] = anim->ChainTo;
	out[33] = anim->VirtualStages;
	out[34] = anim->VirtualScale;
	out[35] = anim->VirtualAnim;
}

bool rust_snapshot(void const *anim, int64_t out[SNAPSHOT_LEN])
{
	return cnc_adata_td_snapshot(anim, out, SNAPSHOT_LEN)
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

// `ADATA.CPP:2440-2535`, the `Pointers` order.
char const *const NAMES[85] = {
	"FBALL1",
	"VEH-HIT2",
	"FRAG1",
	"FRAG3",
	"VEH-HIT1",
	"VEH-HIT2",
	"VEH-HIT3",
	"ART-EXP1",
	"NAPALM1",
	"NAPALM2",
	"NAPALM3",
	"SMOKEY",
	"PIFF",
	"PIFFPIFF",
	"FLAME-N",
	"FLAME-NE",
	"FLAME-E",
	"FLAME-SE",
	"FLAME-S",
	"FLAME-SW",
	"FLAME-W",
	"FLAME-NW",
	"CHEM-N",
	"CHEM-NE",
	"CHEM-E",
	"CHEM-SE",
	"CHEM-S",
	"CHEM-SW",
	"CHEM-W",
	"CHEM-NW",
	"FIRE3",
	"FIRE2",
	"FIRE1",
	"FIRE4",
	"GUNFIRE",
	"SMOKE_M",
	"BURN-S",
	"BURN-M",
	"BURN-L",
	"BURN-S",
	"BURN-M",
	"BURN-L",
	"SAMFIRE",
	"SAMFIRE",
	"SAMFIRE",
	"SAMFIRE",
	"SAMFIRE",
	"SAMFIRE",
	"SAMFIRE",
	"SAMFIRE",
	"MINIGUN",
	"MINIGUN",
	"MINIGUN",
	"MINIGUN",
	"MINIGUN",
	"MINIGUN",
	"MINIGUN",
	"MINIGUN",
	"SMOKLAND",
	"IONSFX",
	"ATOMSFX",
	"DEVIATOR",
	"DOLLAR",
	"EARTH",
	"EMPULSE",
	"INVUN",
	"MINE",
	"RAPID",
	"STEALTH2",
	"MISSILE2",
	"ATOMDOOR",
	"MOVEFLSH",
	"FLMSPT",
	"TRIC",
	"TREX",
	"STEG",
	"RAPT",
	"CHEMBALL",
	"FLAGFLY",
	"MOVEFLSH",
	"FIRE3",
	"FIRE2",
	"FIRE1",
	"FIRE4",
	"BEACON",
};

// `[Name, IsCrushable, IsStealthy, IsSelectable, IsLegalTarget,
// IsInsignificant, IsImmune, IsFlammable, IsSentient, Armor, MaxStrength,
// ImageData, RadarIcon, IsNormalized, IsGroundLayer, IsTranslucent,
// IsWhiteTrans, IsFlameThrower, IsScorcher, IsCraterForming, IsSticky, Type,
// Size, Biggest, Damage, Delay, Start, LoopStart, LoopEnd, Stages, Loops,
// Sound, ChainTo, VirtualStages, VirtualScale, VirtualAnim]`.
int64_t const ENTRIES[85][36] = {
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 67, 6, 0, 1, 0, 0, -1, -1, 1, 81, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 21, 1, 0, 1, 0, 0, -1, -1, 1, 43, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 2, 45, 3, 0, 1, 0, 0, -1, -1, 1, 77, -1, 29, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 3, 41, 3, 0, 1, 0, 0, -1, -1, 1, 78, -1, 29, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 4, 30, 4, 0, 1, 0, 0, -1, -1, 1, 81, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 5, 21, 1, 0, 1, 0, 0, -1, -1, 1, 81, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 6, 19, 3, 0, 1, 0, 0, -1, -1, 1, 81, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 7, 41, 1, 0, 1, 0, 0, -1, -1, 1, 82, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 8, 21, 5, 0, 1, 0, 0, -1, -1, 1, 40, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 9, 41, 5, 0, 1, 0, 0, -1, -1, 1, 40, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 10, 78, 5, 0, 1, 0, 0, -1, -1, 1, 40, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 11, 24, 2, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 12, 13, 1, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 13, 20, 2, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 14, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 15, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 16, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 17, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 18, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 19, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 20, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 21, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 22, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 23, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 25, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 26, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 27, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 28, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 29, 0, 9, 0, 1, 0, 0, -1, -1, 1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 30, 23, 0, 8, 1, 0, 0, -1, -1, 2, -1, -1, -1, 256, 80},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 31, 23, 0, 16, 1, 0, 0, -1, -1, 3, -1, -1, -1, 256, 81},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 32, 23, 0, 16, 1, 0, 0, -1, -1, 3, -1, -1, -1, 256, 82},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 33, 7, 0, 8, 1, 0, 0, -1, -1, 3, -1, -1, -1, 256, 83},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 34, 16, 0, 0, 1, 0, 0, 0, 1, 1, -1, -1, 10, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 35, 28, 30, 0, 1, 0, 67, -1, -1, 6, -1, -1, 105, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 36, 11, 13, 8, 1, 0, 30, 62, -1, 4, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 37, 14, 13, 16, 1, 0, 30, 62, -1, 4, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 38, 23, 13, 24, 1, 0, 30, 62, -1, 4, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 39, 11, 13, 8, 1, 0, 30, 62, -1, 4, -1, 35, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 40, 14, 13, 16, 1, 0, 30, 62, -1, 4, -1, 39, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 41, 23, 13, 24, 1, 0, 30, 62, -1, 4, -1, 40, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 42, 55, 4, 0, 1, 0, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 43, 55, 130, 0, 1, 126, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 44, 55, 112, 0, 1, 108, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 45, 55, 94, 0, 1, 90, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 46, 55, 76, 0, 1, 72, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 47, 55, 58, 0, 1, 54, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 55, 40, 0, 1, 36, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 49, 55, 22, 0, 1, 18, 0, 0, 18, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 50, 18, 0, 0, 1, 0, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 51, 18, 0, 0, 1, 42, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 52, 18, 0, 0, 1, 36, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 53, 18, 0, 0, 1, 30, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 54, 18, 0, 0, 1, 24, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 55, 18, 0, 0, 1, 18, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 56, 18, 0, 0, 1, 12, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 57, 18, 0, 0, 1, 6, 0, 0, 6, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 58, 32, 72, 0, 1, 0, 72, 91, -1, 127, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 59, 48, 11, 0, 1, 0, 0, 0, 15, 0, 49, 7, 32, 512, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 60, 72, 19, 0, 1, 0, 0, 0, -1, 0, 53, -1, 75, 768, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 61, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 62, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 63, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 64, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 65, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 66, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 67, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 68, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 69, 48, 0, 0, 2, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 70, 48, 19, 0, 1, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 71, 24, 0, 0, 1, 0, 0, 0, -1, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 72, 42, 58, 0, 1, 0, 33, 99, 66, 127, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 73, 32, 4, 0, 2, 176, 0, 0, 20, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 74, 48, 4, 0, 2, 144, 0, 0, 40, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 75, 33, 4, 0, 2, 176, 0, 0, 22, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 76, 24, 4, 0, 2, 144, 0, 0, 40, 0, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 77, 21, 5, 0, 1, 0, 0, -1, -1, 1, 40, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 78, 21, 0, 0, 1, 0, 0, -1, -1, -1, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 79, 21, 0, 0, 1, 0, 0, -1, 1, -1, -1, -1, -1, 256, 84},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 80, 23, 0, 0, 1, 0, 10, 21, 29, 2, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 81, 23, 0, 0, 1, 0, 10, 21, 29, 3, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 82, 23, 0, 0, 1, 0, 10, 21, 29, 3, -1, -1, -1, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 83, 7, 0, 0, 1, 0, 10, 21, 29, 3, -1, -1, 30, 256, -1},
	{0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 84, 21, 0, 0, 1, 0, 0, -1, 1, -1, -1, -1, -1, 256, -1},
};

// `One_Time`'s `MixFileClass::Retrieve` tokens.
int64_t const TOKENS[85] = {
	2104827229,
	971474605,
	2308675023,
	775576805,
	1265242769,
	971474605,
	3462227031,
	2794736205,
	978672021,
	714589825,
	108284363,
	2532372727,
	508761,
	116136323,
	2020676365,
	1896933261,
	2995470561,
	159180125,
	2867485359,
	3362959299,
	534479291,
	556406023,
	3912512217,
	1380230345,
	717763853,
	694523505,
	1869370035,
	3669410311,
	3672203911,
	1045760611,
	4226266697,
	763112083,
	958177843,
	2895298049,
	2391907899,
	2356092533,
	2720786039,
	1349452529,
	87927611,
	2720786039,
	1349452529,
	87927611,
	1891286123,
	1891286123,
	1891286123,
	1891286123,
	1891286123,
	1891286123,
	1891286123,
	1891286123,
	840418851,
	840418851,
	840418851,
	840418851,
	840418851,
	840418851,
	840418851,
	840418851,
	3322371693,
	2616440359,
	1392470401,
	1442267121,
	1183392041,
	3090516385,
	1198228635,
	2822327821,
	992552609,
	1024922955,
	2315288861,
	3083499861,
	1825222211,
	548616039,
	2699893805,
	1554850033,
	910551049,
	1609619793,
	2158684971,
	233925339,
	3129861263,
	548616039,
	4226266697,
	763112083,
	958177843,
	2895298049,
	548616039,
};

// The fresh construction `ADATA.CPP:2562-2594` over a zeroed object.
int64_t const FRESH[36] = {
	0, 0, 1, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 1, 84, 7, 9, 4660, 5, 11, 12, 13, 14, 15, 81, 78, 33, 512, 79,
};

void case_layout()
{
	check_pinned((long long)sizeof(AbstractTypeClass), 16, "C++ Abstract size");
	check_pinned((long long)sizeof(ObjectTypeClass), 40, "C++ Object size");
	check_pinned((long long)sizeof(AnimTypeClass), 96, "C++ Anim size");
	check_pinned((long long)cnc_adata_td_size(), 160, "Rust size_of");
}

void case_table()
{
	for (int index = 0; index < 85; index++) {
		AnimTypeClass const *cpp =
			&AnimTypeClass::As_Reference((AnimType)index);
		void const *rust = cnc_adata_td_as_reference((signed char)index);
		check_true(rust != 0, "the Rust table slot exists");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");

		check_eq(std::strcmp(cpp->IniName, NAMES[index]), 0,
			"C++ table name");
		check_eq(std::strcmp(cnc_adata_td_name(rust), NAMES[index]), 0,
			"Rust table name");
		check_pinned(cpp_values[21], index, "C++ table Type");
		check_pinned(rust_values[21], index, "Rust table Type");
		compare(cpp_values, rust_values, "table");

		for (int slot = 0; slot < SNAPSHOT_LEN; slot++) {
			check_pinned(cpp_values[slot], ENTRIES[index][slot],
				"C++ table field");
			check_pinned(rust_values[slot], ENTRIES[index][slot],
				"Rust table field");
		}
		check_pinned(cpp_values[11], 0, "C++ no image before One_Time");
		check_pinned(rust_values[11], 0, "Rust no image before One_Time");
	}
}

void case_constructor()
{
	// Zero the storage first so the shipped `RadarIcon` (which the base
	// constructor leaves untouched) is deterministic on both sides.
	alignas(AnimTypeClass) unsigned char storage[sizeof(AnimTypeClass)] = {};
	AnimTypeClass *cpp = new (storage) AnimTypeClass(
		ANIM_BEACON_VIRTUAL, "ABCDEFGHI", 7, 9, true, false, true, false,
		true, false, true, false, 0x1234, 5, 11, 12, 13, 14, 15,
		VOC_XPLOS, ANIM_FLAG, 33, 0x200, ANIM_BEACON);
	void *rust = cnc_adata_td_construct(
		(signed char)ANIM_BEACON_VIRTUAL, "ABCDEFGHI", 7, 9,
		true, false, true, false, true, false, true, false,
		0x1234, 5, 11, 12, 13, 14, 15, (signed char)VOC_XPLOS,
		(signed char)ANIM_FLAG, 33, 0x200, (signed char)ANIM_BEACON);
	check_true(cpp != 0, "the C++ constructor returned an object");
	check_true(rust != 0, "the Rust constructor returned an object");

	check_eq(std::strcmp(cpp->IniName, "ABCDEFGH"), 0,
		"C++ IniName truncation");
	check_eq(std::strcmp(cnc_adata_td_name(rust), "ABCDEFGH"), 0,
		"Rust IniName truncation");

	int64_t cpp_values[SNAPSHOT_LEN];
	int64_t rust_values[SNAPSHOT_LEN];
	cpp_snapshot(cpp, cpp_values);
	check_true(rust_snapshot(rust, rust_values),
		"the Rust fresh snapshot fills every field");
	compare(cpp_values, rust_values, "fresh");

	for (int slot = 0; slot < SNAPSHOT_LEN; slot++) {
		check_pinned(cpp_values[slot], FRESH[slot], "C++ fresh field");
		check_pinned(rust_values[slot], FRESH[slot], "Rust fresh field");
	}

	cnc_adata_td_destroy(rust);
}

void case_one_time()
{
	AnimTypeClass::One_Time();
	cnc_adata_td_one_time();

	for (int index = 0; index < 85; index++) {
		AnimTypeClass const *cpp =
			&AnimTypeClass::As_Reference((AnimType)index);
		void const *rust = cnc_adata_td_as_reference((signed char)index);
		int64_t cpp_token = (int64_t)(uintptr_t)cpp->ImageData;
		int64_t rust_values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");
		int64_t rust_token = rust_values[11];
		check_eq(cpp_token, rust_token, "One_Time image token");
		check_pinned(cpp_token, TOKENS[index], "C++ image token");
		check_pinned(rust_token, TOKENS[index], "Rust image token");
	}
}

} // namespace

int main()
{
	case_layout();
	case_table();
	case_constructor();
	case_one_time();

	if (failures != 0) {
		std::printf("%d failures\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
