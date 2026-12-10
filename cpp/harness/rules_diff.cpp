// Differential test: the Red Alert rules table from REDALERT/RULES.CPP
// vs the cpp2rust translation.
//
// `RULES.CPP` includes `function.h` and `vortex.h`, the umbrellas that pull
// in the whole object model. Measured with `tools/measure_units.py
// --defines shipped`, the unit is 615 own live lines reaching six `*Class`
// names; `tools/prepare_rules.py` routes the umbrellas at
// `cpp/extracted/rules/rulesstub.h`, whose closure (the typed INI getters
// over a synthetic table, the type heaps, the theme table, the vortex
// setters, the ground/mission/crate tables, `Special`, `Rule` and the free
// name lookups) is translated with the unit, so both halves run the same
// closure and this harness compares the module's own logic.
//
// What is swept: the shipped default constructor (every field, with each
// `fixed` reduced to its 32-bit raw), then `Process` over the synthetic INI
// table -- empty, the General/AI/MultiplayerDefaults/Recharge/Maximums
// readers, the Powerups comma lists, the land-type ground table, the theme
// control table, the IQ reader, the heap maximums, and the compiled-out
// Difficulty sections -- comparing the full field snapshot, the closure
// recorder, the Ground table and the crate tables after every case. The
// recorder and tables accumulate identically on both sides because every
// case runs on both sides in lockstep. `Is_MCV_Deploy` is swept over every
// Special/Rule combination. Every value is also pinned against the shipped
// initialiser spelling or enum value where one is known.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/rules \
//     -isystem cpp/win32shim cpp/harness/rules_diff.cpp \
//     cpp/extracted/rules/rules.cpp cpp/extracted/rules/rulesstub.cpp \
//     cpp/extracted/rules/fixed.cpp \
//     rust/target/release/libcnc_rules.a -lpthread -ldl -lm \
//     -o /tmp/cnc_rules_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

#include "rules.h"

// C ABI of the Rust translation (`rust/cnc_rules/src/abi.rs`).
extern "C" {
void *cnc_rules_new();
void cnc_rules_free(void *value);
int cnc_rules_process(void *value, void *ini);
int cnc_rules_is_mcv_deploy();
void cnc_rules_ini_clear();
void cnc_rules_ini_set(char const *section, char const *entry,
                       char const *value);
void cnc_rules_set_special(int use_mcv, int is_mcv);
void cnc_rules_set_rule_mcv(int is_mcv);
int cnc_rules_snapshot(void const *value, int64_t *out, int len);
int cnc_rules_stub_snapshot(int64_t *out, int len);
int cnc_rules_ground_snapshot(int64_t *out, int len);
int cnc_rules_crates_snapshot(int64_t *out, int len);
}

// The synthetic INI table and recorder live in `rulesstub.cpp`. The table
// accessors are declared here; the recorder struct is spelled out below
// with the identical layout (all `int`, `rulesstub.cpp:62-96`) so the
// harness can snapshot the C++ side. The variable symbol is the plain
// name `StubRecord`.
void Stub_INI_Clear();
void Stub_INI_Set(char const *section, char const *entry, char const *value);
bool Is_MCV_Deploy();

struct RulesStubRecordMirror {
	int WarheadTypeClassNews;
	int WeaponTypeClassNews;
	int BulletTypeClassNews;
	int UnitTypeClassNews;
	int InfantryTypeClassNews;
	int VesselTypeClassNews;
	int AircraftTypeClassNews;
	int BuildingTypeClassNews;
	int WarheadTypeClassReadINI;
	int WeaponTypeClassReadINI;
	int BulletTypeClassReadINI;
	int UnitTypeClassReadINI;
	int InfantryTypeClassReadINI;
	int VesselTypeClassReadINI;
	int AircraftTypeClassReadINI;
	int BuildingTypeClassReadINI;
	int HouseReadINI;
	int MissionReadINI;
	int ThemeSets;
	int ThemeScenario[THEME_COUNT];
	int ThemeOwners[THEME_COUNT];
	int VortexRange;
	int VortexSpeed;
	int VortexDamage;
	int GroundSets;
	int AnimFromNameCalls;
	int OwnerFromNameCalls;
	int StrTrimCalls;
};

extern RulesStubRecordMirror StubRecord;

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long got, long long want, char const *what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: C++ %lld vs Rust %lld\n", what, got, want);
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

void compare_arrays(int64_t const *cpp, int64_t const *rust, int len,
                    char const *what)
{
	for (int i = 0; i < len; i++) {
		checks++;
		if (cpp[i] != rust[i]) {
			std::printf("FAIL %s[%d]: C++ %lld vs Rust %lld\n", what, i,
			            (long long)cpp[i], (long long)rust[i]);
			failures++;
		}
	}
}

// `fixed::Data` is private; the value is a single 32-bit union word.
unsigned int fixed_raw_of(fixed const &v)
{
	unsigned int raw;
	std::memcpy(&raw, &v, sizeof(raw));
	return raw;
}

// `RULES.H:60-895` field order, `fixed` reduced to `Data.Raw`, the three
// `Diff` records in place -- the order `cnc_rules_snapshot` emits.
const int SNAPSHOT_LEN = 213;
const int STUB_SNAPSHOT_LEN = 88;
const int GROUND_SNAPSHOT_LEN = 54;
const int CRATES_SNAPSHOT_LEN = 54;

void cpp_snapshot(RulesClass const *r, int64_t out[SNAPSHOT_LEN])
{
	int i = 0;
	out[i++] = fixed_raw_of(r->TurboBoost);
	out[i++] = fixed_raw_of(r->AttackInterval);
	out[i++] = fixed_raw_of(r->AttackDelay);
	out[i++] = fixed_raw_of(r->PowerEmergencyFraction);
	out[i++] = r->BadgerBombCount;
	out[i++] = fixed_raw_of(r->AirstripRatio);
	out[i++] = r->AirstripLimit;
	out[i++] = fixed_raw_of(r->HelipadRatio);
	out[i++] = r->HelipadLimit;
	out[i++] = fixed_raw_of(r->TeslaRatio);
	out[i++] = r->TeslaLimit;
	out[i++] = fixed_raw_of(r->AARatio);
	out[i++] = r->AALimit;
	out[i++] = fixed_raw_of(r->DefenseRatio);
	out[i++] = r->DefenseLimit;
	out[i++] = fixed_raw_of(r->WarRatio);
	out[i++] = r->WarLimit;
	out[i++] = fixed_raw_of(r->BarracksRatio);
	out[i++] = r->BarracksLimit;
	out[i++] = r->RefineryLimit;
	out[i++] = fixed_raw_of(r->RefineryRatio);
	out[i++] = r->BaseSizeAdd;
	out[i++] = r->PowerSurplus;
	out[i++] = r->InfantryReserve;
	out[i++] = r->InfantryBaseMult;
	out[i++] = fixed_raw_of(r->ChronoDuration);
	out[i++] = fixed_raw_of(r->WaterCrateChance);
	out[i++] = r->SoloCrateMoney;
	out[i++] = r->GPSTechLevel;
	out[i++] = r->UnitCrateType;
	out[i++] = fixed_raw_of(r->PatrolTime);
	out[i++] = fixed_raw_of(r->TeamDelay);
	out[i++] = fixed_raw_of(r->CloakDelay);
	out[i++] = fixed_raw_of(r->GameSpeedBias);
	out[i++] = fixed_raw_of(r->NervousBias);
	out[i++] = r->VortexRange;
	out[i++] = r->VortexSpeed;
	out[i++] = r->VortexDamage;
	out[i++] = fixed_raw_of(r->VortexChance);
	out[i++] = fixed_raw_of(r->ExplosionSpread);
	out[i++] = r->SupressRadius;
	out[i++] = r->ParaInfantryTechLevel;
	out[i++] = r->SpyPlaneTechLevel;
	out[i++] = r->ParaBombTechLevel;
	out[i++] = r->MaxIQ;
	out[i++] = r->IQSuperWeapons;
	out[i++] = r->IQProduction;
	out[i++] = r->IQGuardArea;
	out[i++] = r->IQRepairSell;
	out[i++] = r->IQCrush;
	out[i++] = r->IQScatter;
	out[i++] = r->IQContentScan;
	out[i++] = r->IQAircraft;
	out[i++] = r->IQHarvester;
	out[i++] = r->IQSellBack;
	out[i++] = r->SilverCrate;
	out[i++] = r->WoodCrate;
	out[i++] = r->WaterCrate;
	out[i++] = r->CrateMinimum;
	out[i++] = r->CrateMaximum;
	out[i++] = r->LZScanRadius;
	out[i++] = r->MPDefaultMoney;
	out[i++] = r->MPMaxMoney;
	out[i++] = r->IsMPShadowGrow;
	out[i++] = r->IsMPBasesOn;
	out[i++] = r->IsMPTiberiumGrow;
	out[i++] = r->IsMPCrates;
	out[i++] = r->IsMPAIPlayers;
	out[i++] = r->IsMPCaptureTheFlag;
	out[i++] = r->DropZoneRadius;
	out[i++] = fixed_raw_of(r->MessageDelay);
	out[i++] = fixed_raw_of(r->SavourDelay);
	out[i++] = r->AVMineDamage;
	out[i++] = r->APMineDamage;
	out[i++] = r->MaxPlayers;
	out[i++] = fixed_raw_of(r->BaseDefenseDelay);
	out[i++] = r->SuspendPriority;
	out[i++] = fixed_raw_of(r->SuspendDelay);
	out[i++] = fixed_raw_of(r->SurvivorFraction);
	out[i++] = fixed_raw_of(r->ReloadRate);
	out[i++] = fixed_raw_of(r->AutocreateTime);
	out[i++] = fixed_raw_of(r->BuildupTime);
	out[i++] = r->OreDumpRate;
	out[i++] = r->AtomDamage;
	for (int d = 0; d < 3; d++) {
		out[i++] = fixed_raw_of(r->Diff[d].FirepowerBias);
		out[i++] = fixed_raw_of(r->Diff[d].GroundspeedBias);
		out[i++] = fixed_raw_of(r->Diff[d].AirspeedBias);
		out[i++] = fixed_raw_of(r->Diff[d].ArmorBias);
		out[i++] = fixed_raw_of(r->Diff[d].ROFBias);
		out[i++] = fixed_raw_of(r->Diff[d].CostBias);
		out[i++] = fixed_raw_of(r->Diff[d].BuildSpeedBias);
		out[i++] = fixed_raw_of(r->Diff[d].RepairDelay);
		out[i++] = fixed_raw_of(r->Diff[d].BuildDelay);
		out[i++] = r->Diff[d].IsBuildSlowdown;
		out[i++] = r->Diff[d].IsWallDestroyer;
		out[i++] = r->Diff[d].IsContentScan;
	}
	out[i++] = r->IsComputerParanoid;
	out[i++] = r->IsCurleyShuffle;
	out[i++] = r->IsFlashLowPower;
	out[i++] = r->IsCompEasyBonus;
	out[i++] = r->IsFineDifficulty;
	out[i++] = r->IsExplosiveHarvester;
	out[i++] = r->IsMCVDeploy;
	out[i++] = r->IsAllyReveal;
	out[i++] = r->IsSeparate;
	out[i++] = r->IsTreeTarget;
	out[i++] = r->IsMineAware;
	out[i++] = r->IsTGrowth;
	out[i++] = r->IsTSpread;
	out[i++] = r->IsNamed;
	out[i++] = r->IsAutoCrush;
	out[i++] = r->IsSmartDefense;
	out[i++] = r->IsScatter;
	out[i++] = r->IsChronoKill;
	out[i++] = fixed_raw_of(r->ProneDamageBias);
	out[i++] = fixed_raw_of(r->QuakeDamagePercent);
	out[i++] = fixed_raw_of(r->QuakeChance);
	out[i++] = fixed_raw_of(r->GrowthRate);
	out[i++] = fixed_raw_of(r->ShroudRate);
	out[i++] = fixed_raw_of(r->CrateTime);
	out[i++] = fixed_raw_of(r->TimerWarning);
	out[i++] = fixed_raw_of(r->SonarTime);
	out[i++] = fixed_raw_of(r->ChronoTime);
	out[i++] = fixed_raw_of(r->ParaBombTime);
	out[i++] = fixed_raw_of(r->ParaInfantryTime);
	out[i++] = fixed_raw_of(r->ParaSaboteurTime);
	out[i++] = fixed_raw_of(r->SpyTime);
	out[i++] = fixed_raw_of(r->IronCurtainTime);
	out[i++] = fixed_raw_of(r->GPSTime);
	out[i++] = fixed_raw_of(r->NukeTime);
	out[i++] = fixed_raw_of(r->SpeakDelay);
	out[i++] = fixed_raw_of(r->DamageDelay);
	out[i++] = r->Gravity;
	out[i++] = r->GapShroudRadius;
	out[i++] = fixed_raw_of(r->GapRegenInterval);
	out[i++] = r->RadarJamRadius;
	out[i++] = r->Incoming;
	out[i++] = r->MinDamage;
	out[i++] = r->MaxDamage;
	out[i++] = r->RepairStep;
	out[i++] = fixed_raw_of(r->RepairPercent);
	out[i++] = r->URepairStep;
	out[i++] = fixed_raw_of(r->URepairPercent);
	out[i++] = fixed_raw_of(r->RepairRate);
	out[i++] = fixed_raw_of(r->ConditionGreen);
	out[i++] = fixed_raw_of(r->ConditionYellow);
	out[i++] = fixed_raw_of(r->ConditionRed);
	out[i++] = fixed_raw_of(r->RandomAnimateTime);
	out[i++] = r->BailCount;
	out[i++] = r->GoldValue;
	out[i++] = r->GemValue;
	out[i++] = r->AircraftMax;
	out[i++] = r->AnimMax;
	out[i++] = r->BuildingMax;
	out[i++] = r->BulletMax;
	out[i++] = r->FactoryMax;
	out[i++] = r->InfantryMax;
	out[i++] = r->OverlayMax;
	out[i++] = r->SmudgeMax;
	out[i++] = r->TeamMax;
	out[i++] = r->TeamTypeMax;
	out[i++] = r->TemplateMax;
	out[i++] = r->TerrainMax;
	out[i++] = r->TriggerMax;
	out[i++] = r->UnitMax;
	out[i++] = r->VesselMax;
	out[i++] = r->ProjectileMax;
	out[i++] = r->WeaponMax;
	out[i++] = r->WarheadMax;
	out[i++] = r->TrigTypeMax;
	out[i++] = r->CloseEnoughDistance;
	out[i++] = r->StrayDistance;
	out[i++] = r->CrushDistance;
	out[i++] = r->CrateRadius;
	out[i++] = r->HomingScatter;
	out[i++] = r->BallisticScatter;
	out[i++] = fixed_raw_of(r->RefundPercent);
	out[i++] = fixed_raw_of(r->IronCurtainDuration);
	out[i++] = r->BridgeStrength;
	out[i++] = fixed_raw_of(r->BuildSpeedBias);
	out[i++] = fixed_raw_of(r->C4Delay);
	out[i++] = r->RepairThreshhold;
	out[i++] = fixed_raw_of(r->PathDelay);
	out[i++] = fixed_raw_of(r->MovieTime);
	out[i++] = r->ChronoTechLevel;
	out[i++] = r->TiberiumShortScan;
	out[i++] = r->TiberiumLongScan;
	out[i++] = r->HealthBarDisplayMode;
	out[i++] = r->ResourceBarDisplayMode;
	if (i != SNAPSHOT_LEN) {
		std::printf("FAIL snapshot length: built %d, want %d\n", i,
		            SNAPSHOT_LEN);
		failures++;
	}
	checks++;
}

void cpp_stub_snapshot(int64_t out[STUB_SNAPSHOT_LEN])
{
	int i = 0;
	out[i++] = StubRecord.WarheadTypeClassNews;
	out[i++] = StubRecord.WeaponTypeClassNews;
	out[i++] = StubRecord.BulletTypeClassNews;
	out[i++] = StubRecord.UnitTypeClassNews;
	out[i++] = StubRecord.InfantryTypeClassNews;
	out[i++] = StubRecord.VesselTypeClassNews;
	out[i++] = StubRecord.AircraftTypeClassNews;
	out[i++] = StubRecord.BuildingTypeClassNews;
	out[i++] = StubRecord.WarheadTypeClassReadINI;
	out[i++] = StubRecord.WeaponTypeClassReadINI;
	out[i++] = StubRecord.BulletTypeClassReadINI;
	out[i++] = StubRecord.UnitTypeClassReadINI;
	out[i++] = StubRecord.InfantryTypeClassReadINI;
	out[i++] = StubRecord.VesselTypeClassReadINI;
	out[i++] = StubRecord.AircraftTypeClassReadINI;
	out[i++] = StubRecord.BuildingTypeClassReadINI;
	out[i++] = StubRecord.HouseReadINI;
	out[i++] = StubRecord.MissionReadINI;
	out[i++] = StubRecord.ThemeSets;
	for (int t = 0; t < THEME_COUNT; t++) out[i++] = StubRecord.ThemeScenario[t];
	for (int t = 0; t < THEME_COUNT; t++) out[i++] = StubRecord.ThemeOwners[t];
	out[i++] = StubRecord.VortexRange;
	out[i++] = StubRecord.VortexSpeed;
	out[i++] = StubRecord.VortexDamage;
	out[i++] = StubRecord.GroundSets;
	out[i++] = StubRecord.AnimFromNameCalls;
	out[i++] = StubRecord.OwnerFromNameCalls;
	out[i++] = StubRecord.StrTrimCalls;
	if (i != STUB_SNAPSHOT_LEN) {
		std::printf("FAIL stub snapshot length: built %d, want %d\n", i,
		            STUB_SNAPSHOT_LEN);
		failures++;
	}
	checks++;
}

void cpp_ground_snapshot(int64_t out[GROUND_SNAPSHOT_LEN])
{
	int i = 0;
	for (int land = 0; land < LAND_COUNT; land++) {
		for (int speed = 0; speed < SPEED_COUNT; speed++) {
			out[i++] = fixed_raw_of(Ground[land].Cost[speed]);
		}
		out[i++] = Ground[land].Build ? 1 : 0;
	}
}

void cpp_crates_snapshot(int64_t out[CRATES_SNAPSHOT_LEN])
{
	for (int c = 0; c < CRATES_SNAPSHOT_LEN / 3; c++) {
		out[c] = CrateShares[c];
		out[CRATES_SNAPSHOT_LEN / 3 + c] = CrateAnims[c];
		out[2 * (CRATES_SNAPSHOT_LEN / 3) + c] = CrateData[c];
	}
}

// The shipped `Diff` records are the static zero (`Rule` is a global), so
// the C++ object is built over zeroed storage, exactly as `cnc_rules_new`
// builds the Rust object over `mem::zeroed`.
RulesClass *make_cpp()
{
	struct Storage {
		alignas(RulesClass) unsigned char bytes[sizeof(RulesClass)];
	};
	static Storage storage;
	std::memset(storage.bytes, 0, sizeof(storage.bytes));
	return new (storage.bytes) RulesClass();
}

struct Entry {
	char const *section;
	char const *entry;
	char const *value;
};

void run_process_case(char const *name, Entry const *entries, int count)
{
	Stub_INI_Clear();
	cnc_rules_ini_clear();
	for (int e = 0; e < count; e++) {
		Stub_INI_Set(entries[e].section, entries[e].entry, entries[e].value);
		cnc_rules_ini_set(entries[e].section, entries[e].entry,
		                  entries[e].value);
	}

	RulesClass *cpp = make_cpp();
	void *rust = cnc_rules_new();
	checks++;
	if (rust == 0) {
		std::printf("FAIL %s: Rust object is null\n", name);
		failures++;
		return;
	}

	CCINIClass ini;
	bool c_ret = cpp->Process(ini);
	alignas(8) static unsigned char ini_dummy[16];
	int r_ret = cnc_rules_process(rust, ini_dummy);
	check_eq(c_ret ? 1 : 0, r_ret, name);

	int64_t c_snap[SNAPSHOT_LEN];
	int64_t r_snap[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c_snap);
	check_eq(cnc_rules_snapshot(rust, r_snap, SNAPSHOT_LEN), SNAPSHOT_LEN,
	         "Rust snapshot length");
	compare_arrays(c_snap, r_snap, SNAPSHOT_LEN, name);

	int64_t c_stub[STUB_SNAPSHOT_LEN];
	int64_t r_stub[STUB_SNAPSHOT_LEN];
	cpp_stub_snapshot(c_stub);
	check_eq(cnc_rules_stub_snapshot(r_stub, STUB_SNAPSHOT_LEN),
	         STUB_SNAPSHOT_LEN, "Rust stub snapshot length");
	compare_arrays(c_stub, r_stub, STUB_SNAPSHOT_LEN, "stub recorder");

	int64_t c_ground[GROUND_SNAPSHOT_LEN];
	int64_t r_ground[GROUND_SNAPSHOT_LEN];
	cpp_ground_snapshot(c_ground);
	check_eq(cnc_rules_ground_snapshot(r_ground, GROUND_SNAPSHOT_LEN),
	         GROUND_SNAPSHOT_LEN, "Rust ground snapshot length");
	compare_arrays(c_ground, r_ground, GROUND_SNAPSHOT_LEN, "Ground table");

	int64_t c_crates[CRATES_SNAPSHOT_LEN];
	int64_t r_crates[CRATES_SNAPSHOT_LEN];
	cpp_crates_snapshot(c_crates);
	check_eq(cnc_rules_crates_snapshot(r_crates, CRATES_SNAPSHOT_LEN),
	         CRATES_SNAPSHOT_LEN, "Rust crates snapshot length");
	compare_arrays(c_crates, r_crates, CRATES_SNAPSHOT_LEN, "crate tables");

	cnc_rules_free(rust);
	std::printf("case %s done\n", name);
}

} // namespace

int main()
{
	// The shipped enumeration values the unit spells.
	check_pinned(UNIT_NONE, -1, "UNIT_NONE");
	check_pinned(UNIT_HTANK, 0, "UNIT_HTANK");
	check_pinned(UNIT_MCV, 11, "UNIT_MCV");
	check_pinned(UNIT_COUNT, 14, "UNIT_COUNT");
	check_pinned(CRATE_MONEY, 0, "CRATE_MONEY");
	check_pinned(CRATE_HEAL_BASE, 3, "CRATE_HEAL_BASE");
	check_pinned(CRATE_COUNT, 18, "CRATE_COUNT");
	check_pinned(LAND_NONE, -1, "LAND_NONE");
	check_pinned(LAND_COUNT, 9, "LAND_COUNT");
	check_pinned(SPEED_NONE, -1, "SPEED_NONE");
	check_pinned(SPEED_FOOT, 0, "SPEED_FOOT");
	check_pinned(SPEED_COUNT, 5, "SPEED_COUNT");
	check_pinned(THEME_NONE, -1, "THEME_NONE");
	check_pinned(THEME_BIGF, 0, "THEME_BIGF");
	check_pinned(THEME_COUNT, 31, "THEME_COUNT");
	check_pinned(MISSION_NONE, -1, "MISSION_NONE");
	check_pinned(MISSION_SLEEP, 0, "MISSION_SLEEP");
	check_pinned(MISSION_COUNT, 23, "MISSION_COUNT");
	check_pinned(HOUSE_NONE, -1, "HOUSE_NONE");
	check_pinned(HOUSE_COUNT, 20, "HOUSE_COUNT");
	check_pinned(DIFF_EASY, 0, "DIFF_EASY");
	check_pinned(DIFF_COUNT, 3, "DIFF_COUNT");
	check_pinned(MPH_IMMOBILE, 0, "MPH_IMMOBILE");
	check_pinned(ANIM_NONE, -1, "ANIM_NONE");
	check_pinned(ANIM_FBALL1, 0, "ANIM_FBALL1");
	check_pinned(ANIM_FRAG1, 2, "ANIM_FRAG1");
	check_pinned(ANIM_COUNT, 7, "ANIM_COUNT");
	check_pinned(CELL_LEPTON_W, 256, "CELL_LEPTON_W");
	check_pinned((long long)sizeof(fixed), 4, "sizeof(fixed)");
	check_pinned(HOUSEF_ALLIES, 491, "HOUSEF_ALLIES");
	check_pinned(HOUSEF_SOVIET, 532, "HOUSEF_SOVIET");

	// The shipped default constructor, field for field.
	{
		RulesClass *cpp = make_cpp();
		void *rust = cnc_rules_new();
		checks++;
		if (rust == 0) {
			std::printf("FAIL default constructor: Rust object is null\n");
			failures++;
		} else {
			int64_t c_snap[SNAPSHOT_LEN];
			int64_t r_snap[SNAPSHOT_LEN];
			cpp_snapshot(cpp, c_snap);
			check_eq(cnc_rules_snapshot(rust, r_snap, SNAPSHOT_LEN),
			         SNAPSHOT_LEN, "Rust snapshot length");
			compare_arrays(c_snap, r_snap, SNAPSHOT_LEN,
			               "default constructor");
			cnc_rules_free(rust);
		}
		// Pinned shipped initialisers (`RULES.CPP:93-291` spellings).
		check_pinned(fixed_raw_of(cpp->TurboBoost), 98304, "TurboBoost 1.5");
		check_pinned(fixed_raw_of(cpp->AirstripRatio), 7864, "AirstripRatio .12");
		check_pinned(fixed_raw_of(cpp->PowerEmergencyFraction), 49152,
		             "PowerEmergencyFraction _3_4");
		check_pinned(fixed_raw_of(cpp->ExplosionSpread), 32768,
		             "ExplosionSpread _1_2");
		check_pinned(cpp->VortexRange, 2560, "VortexRange 10 cells");
		check_pinned(cpp->UnitCrateType, UNIT_NONE, "UnitCrateType");
		check_pinned(cpp->BadgerBombCount, 1, "BadgerBombCount");
		check_pinned(cpp->MaxPlayers, 8, "MaxPlayers");
		check_pinned(fixed_raw_of(cpp->Diff[0].FirepowerBias), 0,
		             "Diff static zero");
		check_pinned(cpp->Diff[2].IsContentScan, 0, "Diff flag zero");
	}

	// Snapshot length guards on the Rust ABI.
	{
		int64_t buf[4];
		check_eq(cnc_rules_snapshot(0, buf, SNAPSHOT_LEN), 0,
		         "snapshot null object");
		void *rust = cnc_rules_new();
		check_eq(cnc_rules_snapshot(rust, buf, 4), 0,
		         "snapshot short buffer");
		check_eq(cnc_rules_snapshot(rust, 0, SNAPSHOT_LEN), 0,
		         "snapshot null buffer");
		cnc_rules_free(rust);
	}

	// Process over the synthetic INI table. Each case runs on both sides
	// in lockstep; the recorder, Ground and crate tables accumulate
	// identically.
	run_process_case("empty INI", 0, 0);

	{
		Entry const entries[] = {
			{"General", "TurboBoost", "2.5"},
			{"General", "BadgerBombCount", "3"},
			{"General", "CurleyShuffle", "true"},
			{"General", "FlashLowPower", "false"},
			{"General", "VortexRange", "512"},
			{"General", "VortexSpeed", "10"},
			{"General", "VortexDamage", "300"},
			{"General", "UnitCrateType", "UNIT_MCV"},
			{"General", "SilverCrate", "CRATE_MONEY"},
			{"General", "WoodCrate", "CRATE_VORTEX"},
			{"General", "ConditionRed", ".5"},
			{"General", "Incoming", "7"},
			{"General", "MCVUndeploy", "true"},
			{"AI", "AttackInterval", "7"},
			{"AI", "PowerSurplus", "99"},
			{"AI", "Paranoid", "false"},
			{"MultiplayerDefaults", "Money", "5000"},
			{"MultiplayerDefaults", "CaptureTheFlag", "true"},
			{"Recharge", "Sonar", "20"},
			{"Recharge", "GPS", "2"},
			{"Maximums", "Players", "4"},
			{"Maximums", "Aircraft", "42"},
			{"Maximums", "Anim", "50"},
		};
		run_process_case("General/AI/Multiplayer/Recharge/Maximums",
		                 entries,
		                 (int)(sizeof(entries) / sizeof(entries[0])));
	}

	{
		Entry const entries[] = {
			{"Powerups", "Money", "50,FBALL1,.25"},
			{"Powerups", "Unit", "10,FRAG1,7"},
			{"Powerups", "HealBase", " 20 , FBALL_FADE , 9"},
			{"Powerups", "Cloak", "5,BOGUS,3"},
			{"Powerups", "Explosion", "100"},
		};
		run_process_case("Powerups comma lists", entries,
		                 (int)(sizeof(entries) / sizeof(entries[0])));
	}

	{
		Entry const entries[] = {
			{"Clear", "Foot", "2.0"},
			{"Clear", "Track", ".5"},
			{"Clear", "Wheel", "1.0"},
			{"Clear", "Float", "3.0"},
			{"Clear", "Buildable", "true"},
			{"Road", "Foot", ".25"},
			{"Water", "Float", "2.5"},
			{"Water", "Buildable", "false"},
		};
		run_process_case("land types", entries,
		                 (int)(sizeof(entries) / sizeof(entries[0])));
	}

	{
		Entry const entries[] = {
			{"ThemeControl", "BIGF", "2,Allies"},
			{"ThemeControl", "CRUS", "1,Soviet"},
			{"ThemeControl", "FAC1", "3,Others"},
			{"ThemeControl", "FAC2", "4,Bogus"},
			{"ThemeControl", "HELL", "5"},
		};
		run_process_case("theme control", entries,
		                 (int)(sizeof(entries) / sizeof(entries[0])));
	}

	{
		Entry const entries[] = {
			{"IQ", "MaxIQLevels", "9"},
			{"IQ", "Harvester", "6"},
			{"IQ", "Production", "8"},
		};
		run_process_case("IQ reader", entries,
		                 (int)(sizeof(entries) / sizeof(entries[0])));
	}

	{
		// `Difficulty()` is compiled out (`#if 0` in `RULES.CPP`), so the
		// Diff records stay at the static zero on both sides.
		Entry const entries[] = {
			{"Easy", "FirePower", ".5"},
			{"Easy", "Armor", "2"},
			{"Normal", "FirePower", "1.5"},
			{"Difficult", "Cost", ".75"},
		};
		run_process_case("compiled-out difficulty sections", entries,
		                 (int)(sizeof(entries) / sizeof(entries[0])));
	}

	// `Is_MCV_Deploy`: Special overrides Rule when UseMCVDeploy is set.
	{
		struct Combo {
			int use;
			int special;
			int rule;
			int want;
		};
		Combo const combos[] = {
			{1, 0, 1, 0}, {1, 1, 1, 1}, {1, 0, 0, 0}, {1, 1, 0, 1},
			{0, 0, 1, 1}, {0, 1, 1, 1}, {0, 0, 0, 0}, {0, 1, 0, 0},
		};
		for (int c = 0; c < (int)(sizeof(combos) / sizeof(combos[0])); c++) {
			Special.UseMCVDeploy = combos[c].use != 0;
			Special.IsMCVDeploy = combos[c].special != 0;
			Rule.IsMCVDeploy = combos[c].rule;
			cnc_rules_set_special(combos[c].use, combos[c].special);
			cnc_rules_set_rule_mcv(combos[c].rule);
			int cpp_ret = Is_MCV_Deploy() ? 1 : 0;
			int rust_ret = cnc_rules_is_mcv_deploy();
			check_eq(cpp_ret, rust_ret, "Is_MCV_Deploy C++ vs Rust");
			check_pinned(cpp_ret, combos[c].want, "Is_MCV_Deploy shipped");
		}
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
