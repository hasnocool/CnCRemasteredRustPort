// Differential harness for the Tiberian Dawn bullet-type table.
//
// `TIBERIANDAWN/BBDATA.CPP` owns the nineteen static entries, the `Pointers`
// array, the twenty-argument constructor and `One_Time`. The C++ side is the
// shipped source over its shipped declaration plus the flattened closure in
// `bbdatastub.h`/`bbdatastub.cpp`; the Rust side is `rust/cnc_bbdata_td`.
// Both are driven through the same cases and every field is compared, along
// with the `_makepath` name and the mixfile image token.
//
// Every value is also checked against a pinned literal read off
// `BBDATA.CPP:45-640` and `TYPE.H:232-1310`, so a changed shipped default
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

#include "bbdata.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_bbdata_td_construct(
	signed char type, char const *name,
	bool is_high, bool is_homing, bool is_arcing, bool is_dropping,
	bool is_invisible, bool is_proximity_armed, bool is_flame_equipped,
	bool is_fueled, bool is_faceless, bool is_inaccurate, bool is_translucent,
	bool is_antiaircraft, int arming, int range, unsigned char maxspeed,
	unsigned rot, signed char warhead, signed char explosion);
void cnc_bbdata_td_destroy(void *bullet);
char const *cnc_bbdata_td_name(void const *bullet);
size_t cnc_bbdata_td_snapshot(void const *bullet, int64_t *out, size_t length);
void const *cnc_bbdata_td_as_reference(signed char bullet);
void cnc_bbdata_td_one_time(void);
size_t cnc_bbdata_td_size(void);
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

// `TYPE.H:232-1310`, the observable values in shipped declaration order.
// `ImageData` and `RadarIcon` are carried as their integer tokens.
const int SNAPSHOT_LEN = 32;

void cpp_snapshot(BulletTypeClass const *bullet, int64_t out[SNAPSHOT_LEN])
{
	out[0] = bullet->Name;
	out[1] = bullet->IsCrushable;
	out[2] = bullet->IsStealthy;
	out[3] = bullet->IsSelectable;
	out[4] = bullet->IsLegalTarget;
	out[5] = bullet->IsInsignificant;
	out[6] = bullet->IsImmune;
	out[7] = bullet->IsFlammable;
	out[8] = bullet->IsSentient;
	out[9] = bullet->Armor;
	out[10] = bullet->MaxStrength;
	out[11] = (int64_t)(uintptr_t)bullet->ImageData;
	out[12] = (int64_t)(uintptr_t)bullet->RadarIcon;
	out[13] = bullet->IsHigh;
	out[14] = bullet->IsArcing;
	out[15] = bullet->IsHoming;
	out[16] = bullet->IsDropping;
	out[17] = bullet->IsInvisible;
	out[18] = bullet->IsProximityArmed;
	out[19] = bullet->IsFlameEquipped;
	out[20] = bullet->IsFueled;
	out[21] = bullet->IsFaceless;
	out[22] = bullet->IsInaccurate;
	out[23] = bullet->IsTranslucent;
	out[24] = bullet->IsAntiAircraft;
	out[25] = bullet->Type;
	out[26] = bullet->MaxSpeed;
	out[27] = bullet->Warhead;
	out[28] = bullet->Explosion;
	out[29] = bullet->ROT;
	out[30] = bullet->Arming;
	out[31] = bullet->Range;
}

bool rust_snapshot(void const *bullet, int64_t out[SNAPSHOT_LEN])
{
	return cnc_bbdata_td_snapshot(bullet, out, SNAPSHOT_LEN)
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

// `BBDATA.CPP:45-300`: the `Pointers` order, including the shipped quirk that
// `ClassSniper` and `ClassBullet` both spell `BULLET_BULLET`.
char const *const NAMES[19] = {
	"50cal", "50cal", "120mm", "120mm", "DRAGON", "DRAGON", "MISSILE",
	"DRAGON", "FLAME", "FLAME", "BOMBLET", "BOMB", "Laser", "ATOMICUP",
	"ATOMICDN", "MISSILE", "50cal", "GORE", "CHEW",
};

signed char const TYPES[19] = {
	1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
};

// `[IsHigh, IsArcing, IsHoming, IsDropping, IsInvisible, IsProximityArmed,
// IsFlameEquipped, IsFueled, IsFaceless, IsInaccurate, IsTranslucent,
// IsAntiAircraft, MaxSpeed, Warhead, Explosion, ROT, Arming, Range]`.
int64_t const ENTRIES[19][18] = {
	{0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 8, 12, 0, 0, 0},
	{0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 0, 12, 0, 0, 0},
	{0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 100, 2, 6, 0, 0, 0},
	{1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 30, 1, 7, 0, 0, 0},
	{1, 0, 1, 0, 0, 1, 1, 1, 0, 1, 1, 1, 60, 1, 2, 5, 7, 0},
	{1, 0, 1, 0, 0, 1, 1, 1, 0, 1, 1, 1, 60, 1, 2, 7, 9, 0},
	{1, 0, 1, 0, 0, 1, 1, 1, 0, 0, 0, 1, 100, 2, 4, 10, 0, 0},
	{1, 0, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 60, 2, 5, 5, 3, 0},
	{0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 40, 3, -1, 0, 12, 12},
	{0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 40, 1, -1, 0, 12, 12},
	{1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 12, 3, 9, 0, 24, 24},
	{1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 12, 1, 5, 0, 0, 0},
	{1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 4, -1, 0, 0, 0},
	{1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 100, 1, 2, 0, 0, 0},
	{1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 100, 1, 60, 0, 0, 0},
	{1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 40, 3, 10, 10, 10, 0},
	{1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 1, 13, 0, 0, 0},
	{0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 10, -1, 0, 0, 0},
	{0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 11, -1, 0, 0, 0},
};

// `One_Time`'s `MixFileClass::Retrieve` tokens; the invisible entries keep
// their null `ImageData`.
int64_t const TOKENS[19] = {
	0, 0, 1769255359, 1769255359, 2023107465, 2023107465, 2781207669,
	2023107465, 0, 0, 120675521, 1807674547, 0, 389130839, 4024279377,
	2781207669, 0, 0, 0,
};

void case_layout()
{
	// The C++ declaration is the shipped packed one; the translation expands
	// each `unsigned:1` to a `u32` (the harness pins the translated size).
	check_pinned((long long)sizeof(BulletTypeClass), 56, "C++ sizeof");
	check_pinned((long long)cnc_bbdata_td_size(), 136, "Rust size_of");
}

void case_table()
{
	for (int index = 0; index < 19; index++) {
		BulletTypeClass const *cpp =
			&BulletTypeClass::As_Reference((BulletType)index);
		void const *rust = cnc_bbdata_td_as_reference((signed char)index);
		check_true(rust != 0, "the Rust table slot exists");

		int64_t cpp_values[SNAPSHOT_LEN];
		int64_t rust_values[SNAPSHOT_LEN];
		cpp_snapshot(cpp, cpp_values);
		check_true(rust_snapshot(rust, rust_values),
			"the Rust snapshot fills every field");

		check_pinned(cpp->Type, TYPES[index], "C++ table Type");
		check_eq(cpp_values[25], rust_values[25], "table Type");
		check_eq(std::strcmp(cpp->IniName, NAMES[index]), 0, "C++ table name");
		check_eq(std::strcmp(cnc_bbdata_td_name(rust), NAMES[index]), 0,
			"Rust table name");

		compare(cpp_values, rust_values, "table");

		for (int slot = 0; slot < 18; slot++) {
			int at = slot < 12 ? 13 + slot : 26 + (slot - 12);
			check_pinned(cpp_values[at], ENTRIES[index][slot],
				"C++ table field");
			check_pinned(rust_values[at], ENTRIES[index][slot],
				"Rust table field");
		}
		check_pinned(cpp_values[11], 0, "C++ no image before One_Time");
		check_pinned(rust_values[11], 0, "Rust no image before One_Time");
	}
}

void case_constructor()
{
	BulletTypeClass *cpp = new BulletTypeClass(
		BULLET_HE, "ABCDEFGHI",
		true, false, true, false, true, false, true, false,
		true, false, true, false, 7, 9, MPH_FAST, 5,
		WARHEAD_FIRE, ANIM_FRAG1);
	void *rust = cnc_bbdata_td_construct(
		(signed char)BULLET_HE, "ABCDEFGHI",
		true, false, true, false, true, false, true, false,
		true, false, true, false, 7, 9, (unsigned char)MPH_FAST, 5,
		(signed char)WARHEAD_FIRE, (signed char)ANIM_FRAG1);
	check_true(cpp != 0, "the C++ constructor returned an object");
	check_true(rust != 0, "the Rust constructor returned an object");

	check_eq(std::strcmp(cpp->IniName, "ABCDEFGH"), 0, "C++ IniName truncation");
	check_eq(std::strcmp(cnc_bbdata_td_name(rust), "ABCDEFGH"), 0,
		"Rust IniName truncation");

	int64_t cpp_values[SNAPSHOT_LEN];
	int64_t rust_values[SNAPSHOT_LEN];
	cpp_snapshot(cpp, cpp_values);
	check_true(rust_snapshot(rust, rust_values),
		"the Rust fresh snapshot fills every field");
	compare(cpp_values, rust_values, "fresh");

	// The shipped base constructor's fixed flags.
	int64_t const base[8] = {0, 1, 0, 0, 1, 1, 0, 1};
	for (int index = 0; index < 8; index++) {
		check_pinned(cpp_values[1 + index], base[index],
			"C++ base flag");
		check_pinned(rust_values[1 + index], base[index],
			"Rust base flag");
	}
	int64_t const derived[12] = {1, 1, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0};
	for (int index = 0; index < 12; index++) {
		check_pinned(cpp_values[13 + index], derived[index],
			"C++ derived flag");
		check_pinned(rust_values[13 + index], derived[index],
			"Rust derived flag");
	}
	check_pinned(cpp_values[25], 3, "C++ BULLET_HE");
	check_pinned(cpp_values[26], 40, "C++ MPH_FAST");
	check_pinned(cpp_values[27], 3, "C++ WARHEAD_FIRE");
	check_pinned(cpp_values[28], 2, "C++ ANIM_FRAG1");
	check_pinned(cpp_values[29], 5, "C++ ROT");
	check_pinned(cpp_values[30], 7, "C++ Arming");
	check_pinned(cpp_values[31], 9, "C++ Range");

	delete cpp;
	cnc_bbdata_td_destroy(rust);
}

void case_one_time()
{
	BulletTypeClass::One_Time();
	cnc_bbdata_td_one_time();

	for (int index = 0; index < 19; index++) {
		BulletTypeClass const *cpp =
			&BulletTypeClass::As_Reference((BulletType)index);
		void const *rust = cnc_bbdata_td_as_reference((signed char)index);
		int64_t cpp_token = (int64_t)(uintptr_t)cpp->ImageData;
		int64_t rust_token;
		int64_t values[SNAPSHOT_LEN];
		check_true(rust_snapshot(rust, values),
			"the Rust snapshot fills every field");
		rust_token = values[11];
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
