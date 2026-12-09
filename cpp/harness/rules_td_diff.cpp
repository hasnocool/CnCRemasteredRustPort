// Differential harness for the Tiberian Dawn rules table.
//
// `TIBERIANDAWN/RULES.CPP` owns exactly two members: the default constructors
// of `DifficultyClass` and `RulesClass`. The C++ side is the shipped source
// over its shipped header; the Rust side is `rust/cnc_rules_td`. Both are
// constructed and every field is compared, along with the `Diff` array's three
// records.
//
// The shipped `Rule` is a global (`GLOBALS.CPP:316`), so the C++ object here is
// static too: static zero-initialisation precedes the constructor. That is the
// observable value the translation's zeroing reproduces for `TeslaRatio` and
// `TeslaLimit`, which the shipped initialiser list deliberately omits.
//
// Every value is also checked against a pinned literal read off
// `RULES.CPP:52-66` and `RULES.CPP:104-141`, so a changed shipped default fails
// even if both sides change together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "rules.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_rules_td_difficulty_create(void);
void cnc_rules_td_difficulty_destroy(void *);
void *cnc_rules_td_rules_create(void);
void cnc_rules_td_rules_destroy(void *);
size_t cnc_rules_td_difficulty_snapshot(const void *, int64_t *, size_t);
size_t cnc_rules_td_rules_snapshot(const void *, int64_t *, size_t);
size_t cnc_rules_td_rules_diff_snapshot(const void *, size_t, int64_t *, size_t);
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

void check_eq3(long long got, long long want, char const *what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: got %lld, the shipped value is %lld\n",
			what, got, want);
		failures++;
	}
}

int64_t float_bits(float value)
{
	uint32_t bits;
	std::memcpy(&bits, &value, sizeof(bits));
	return (int64_t)bits;
}

// `DifficultyClass`'s twelve values in declaration order; floats are bits.
void difficulty_values(DifficultyClass const &d, int64_t out[12])
{
	out[0] = float_bits(d.FirepowerBias);
	out[1] = float_bits(d.GroundspeedBias);
	out[2] = float_bits(d.AirspeedBias);
	out[3] = float_bits(d.ArmorBias);
	out[4] = float_bits(d.ROFBias);
	out[5] = float_bits(d.CostBias);
	out[6] = float_bits(d.BuildSpeedBias);
	out[7] = float_bits(d.RepairDelay);
	out[8] = float_bits(d.BuildDelay);
	out[9] = d.IsBuildSlowdown;
	out[10] = d.IsWallDestroyer;
	out[11] = d.IsContentScan;
}

// `RulesClass`'s thirty-six scalar values in declaration order; `Diff` is
// compared per record.
void rules_values(RulesClass const &r, int64_t out[36])
{
	out[0] = r.BaseSizeAdd;
	out[1] = r.PowerSurplus;
	out[2] = r.AttackInterval;
	out[3] = r.AttackDelay;
	out[4] = r.PowerEmergencyFraction;
	out[5] = r.HelipadRatio;
	out[6] = r.HelipadLimit;
	out[7] = r.TeslaRatio;
	out[8] = r.TeslaLimit;
	out[9] = r.AARatio;
	out[10] = r.AALimit;
	out[11] = r.DefenseRatio;
	out[12] = r.DefenseLimit;
	out[13] = r.WarRatio;
	out[14] = r.WarLimit;
	out[15] = r.BarracksRatio;
	out[16] = r.BarracksLimit;
	out[17] = r.RefineryLimit;
	out[18] = r.RefineryRatio;
	out[19] = r.AirstripRatio;
	out[20] = r.AirstripLimit;
	out[21] = r.MaxIQ;
	out[22] = r.IQSuperWeapons;
	out[23] = r.IQProduction;
	out[24] = r.IQGuardArea;
	out[25] = r.IQRepairSell;
	out[26] = r.IQCrush;
	out[27] = r.IQScatter;
	out[28] = r.IQContentScan;
	out[29] = r.IQAircraft;
	out[30] = r.IQHarvester;
	out[31] = r.IQSellBack;
	out[32] = r.InfantryReserve;
	out[33] = r.InfantryBaseMult;
	out[34] = r.IsComputerParanoid;
	out[35] = r.AllowSuperWeapons;
}

char const *DIFFICULTY_NAMES[12] = {
	"FirepowerBias", "GroundspeedBias", "AirspeedBias", "ArmorBias",
	"ROFBias", "CostBias", "BuildSpeedBias", "RepairDelay", "BuildDelay",
	"IsBuildSlowdown", "IsWallDestroyer", "IsContentScan",
};

char const *RULES_NAMES[36] = {
	"BaseSizeAdd", "PowerSurplus", "AttackInterval", "AttackDelay",
	"PowerEmergencyFraction", "HelipadRatio", "HelipadLimit", "TeslaRatio",
	"TeslaLimit", "AARatio", "AALimit", "DefenseRatio", "DefenseLimit",
	"WarRatio", "WarLimit", "BarracksRatio", "BarracksLimit",
	"RefineryLimit", "RefineryRatio", "AirstripRatio", "AirstripLimit",
	"MaxIQ", "IQSuperWeapons", "IQProduction", "IQGuardArea", "IQRepairSell",
	"IQCrush", "IQScatter", "IQContentScan", "IQAircraft", "IQHarvester",
	"IQSellBack", "InfantryReserve", "InfantryBaseMult", "IsComputerParanoid",
	"AllowSuperWeapons",
};

} // namespace

int main()
{
	// The shipped `Rule` is a global; the C++ analogue must be static so the
	// constructor sees the zero-initialised storage the game's global has.
	static RulesClass cpp_rules;
	DifficultyClass cpp_difficulty;

	void *rust_rules = cnc_rules_td_rules_create();
	void *rust_difficulty = cnc_rules_td_difficulty_create();
	if (rust_rules == 0 || rust_difficulty == 0) {
		std::printf("FAIL the Rust constructors returned null\n");
		return 1;
	}

	int64_t cpp_d[12], rust_d[12];
	int64_t cpp_r[36], rust_r[36];

	if (cnc_rules_td_difficulty_snapshot(rust_difficulty, rust_d, 12) != 12 ||
		cnc_rules_td_rules_snapshot(rust_rules, rust_r, 36) != 36) {
		std::printf("FAIL the Rust snapshots did not fill their buffers\n");
		return 1;
	}
	difficulty_values(cpp_difficulty, cpp_d);
	rules_values(cpp_rules, cpp_r);

	// The pinned `DifficultyClass` constructor (`RULES.CPP:52-66`).
	int64_t want_d[12] = {
		float_bits(1.0f), float_bits(1.0f), float_bits(1.0f),
		float_bits(1.0f), float_bits(1.0f), float_bits(1.0f),
		float_bits(1.0f), float_bits(0.02f), float_bits(0.03f),
		0, 1, 0,
	};
	for (int i = 0; i < 12; i++) {
		check_eq3(cpp_d[i], want_d[i], DIFFICULTY_NAMES[i]);
		check_eq(cpp_d[i], rust_d[i], DIFFICULTY_NAMES[i]);
	}

	// The pinned `RulesClass` constructor (`RULES.CPP:104-141`). The two Tesla
	// members are absent from the shipped initialiser list and are zero from
	// the global's static initialisation.
	int64_t want_r[36] = {
		3, 50, 3, 5, 0x00C0, 0x1E, 5, 0, 0, 0x0024, 10, 0x0066, 40, 0x0019, 2,
		0x0028, 2, 4, 0x0028, 0x001E, 5, 5, 4, 5, 4, 1, 2, 3, 4, 4, 2, 2,
		3000, 1, 1, 1,
	};
	for (int i = 0; i < 36; i++) {
		check_eq3(cpp_r[i], want_r[i], RULES_NAMES[i]);
		check_eq(cpp_r[i], rust_r[i], RULES_NAMES[i]);
	}

	// The `Diff` array is three records, each the difficulty default.
	check_eq3(DIFF_COUNT, 3, "DIFF_COUNT");
	int64_t diff_d[12];
	for (int index = 0; index < 3; index++) {
		difficulty_values(cpp_rules.Diff[index], diff_d);
		for (int i = 0; i < 12; i++) {
			check_eq3(diff_d[i], want_d[i], DIFFICULTY_NAMES[i]);
		}
		int64_t rust_diff[12];
		if (cnc_rules_td_rules_diff_snapshot(rust_rules, (size_t)index,
				rust_diff, 12) != 12) {
			std::printf("FAIL the Rust Diff[%d] snapshot was short\n", index);
			failures++;
			checks++;
			continue;
		}
		for (int i = 0; i < 12; i++) {
			check_eq(diff_d[i], rust_diff[i], DIFFICULTY_NAMES[i]);
		}
	}

	cnc_rules_td_rules_destroy(rust_rules);
	cnc_rules_td_difficulty_destroy(rust_difficulty);

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d failures in %d checks\n", failures, checks);
	return 1;
}
