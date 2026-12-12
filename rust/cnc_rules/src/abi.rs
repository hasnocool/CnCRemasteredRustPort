//! The C ABI and the differential-harness snapshots.
//!
//! The harness compares the module's own logic on both sides. The snapshot is
//! the field order of `RulesClass` (`RULES.H:60-895`), with each `fixed`
//! reduced to its 32-bit `Raw` and the three `Diff` records in place; the C++
//! half builds the same array in `cpp/harness/rules_diff.cpp`.

use std::ffi::{c_char, c_void};

use crate::generated::*;
use crate::{fixed_raw, CCINIClass, RulesClass};

/// One `i64` per `RulesClass` scalar (177) plus three `DifficultyClass`
/// records (36).
pub const SNAPSHOT_LEN: usize = 213;

/// One `i64` per `RulesStubRecord` counter/table slot.
pub const STUB_SNAPSHOT_LEN: usize = 88;

fn write_snapshot(out: *mut i64, len: i32, values: &[i64]) -> i32 {
    if out.is_null() || len < values.len() as i32 {
        return 0;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, values.len());
    }
    values.len() as i32
}

/// The shipped constructor, as a fresh object.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_new() -> *mut RulesClass {
    let mut value: RulesClass = std::mem::zeroed();
    RulesClass::construct(&raw mut value);
    Box::into_raw(Box::new(value))
}

/// Release an object from [`cnc_rules_new`].
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_free(value: *mut RulesClass) {
    if !value.is_null() {
        drop(Box::from_raw(value));
    }
}

/// `RulesClass::Process` (`RULES.CPP:319-344`).
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_process(value: *mut RulesClass, ini: *mut CCINIClass) -> i32 {
    unsafe { RulesClass::Process(value, ini) as i32 }
}

/// `Is_MCV_Deploy` (`RULES.CPP:1050-1073`).
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_is_mcv_deploy() -> i32 {
    unsafe { Is_MCV_Deploy_94() as i32 }
}

/// Clear the synthetic INI table.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_ini_clear() {
    unsafe { Stub_INI_Clear_64() }
}

/// Add one synthetic INI entry.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_ini_set(
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) {
    unsafe { Stub_INI_Set_65(section, entry, value) }
}

/// Set the two `Special` fields `Is_MCV_Deploy` consults.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_set_special(use_mcv: i32, is_mcv: i32) {
    let special = unsafe { Special_57_get_mut() };
    special.UseMCVDeploy = use_mcv != 0;
    special.IsMCVDeploy = is_mcv != 0;
}

/// Set `Rule.IsMCVDeploy`, the value `Is_MCV_Deploy` falls back to.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_set_rule_mcv(is_mcv: i32) {
    unsafe { Rule_52_get_mut() }.IsMCVDeploy = is_mcv as u32;
}

/// The full `RulesClass` snapshot, field order as `RULES.H`.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_snapshot(p: *const RulesClass, out: *mut i64, len: i32) -> i32 {
    if p.is_null() {
        return 0;
    }
    let values: [i64; SNAPSHOT_LEN] = [
        fixed_raw((*p).TurboBoost) as i64,
        fixed_raw((*p).AttackInterval) as i64,
        fixed_raw((*p).AttackDelay) as i64,
        fixed_raw((*p).PowerEmergencyFraction) as i64,
        (*p).BadgerBombCount as i64,
        fixed_raw((*p).AirstripRatio) as i64,
        (*p).AirstripLimit as i64,
        fixed_raw((*p).HelipadRatio) as i64,
        (*p).HelipadLimit as i64,
        fixed_raw((*p).TeslaRatio) as i64,
        (*p).TeslaLimit as i64,
        fixed_raw((*p).AARatio) as i64,
        (*p).AALimit as i64,
        fixed_raw((*p).DefenseRatio) as i64,
        (*p).DefenseLimit as i64,
        fixed_raw((*p).WarRatio) as i64,
        (*p).WarLimit as i64,
        fixed_raw((*p).BarracksRatio) as i64,
        (*p).BarracksLimit as i64,
        (*p).RefineryLimit as i64,
        fixed_raw((*p).RefineryRatio) as i64,
        (*p).BaseSizeAdd as i64,
        (*p).PowerSurplus as i64,
        (*p).InfantryReserve as i64,
        (*p).InfantryBaseMult as i64,
        fixed_raw((*p).ChronoDuration) as i64,
        fixed_raw((*p).WaterCrateChance) as i64,
        (*p).SoloCrateMoney as i64,
        (*p).GPSTechLevel as i64,
        (*p).UnitCrateType as i64,
        fixed_raw((*p).PatrolTime) as i64,
        fixed_raw((*p).TeamDelay) as i64,
        fixed_raw((*p).CloakDelay) as i64,
        fixed_raw((*p).GameSpeedBias) as i64,
        fixed_raw((*p).NervousBias) as i64,
        (*p).VortexRange as i64,
        (*p).VortexSpeed as i64,
        (*p).VortexDamage as i64,
        fixed_raw((*p).VortexChance) as i64,
        fixed_raw((*p).ExplosionSpread) as i64,
        (*p).SupressRadius as i64,
        (*p).ParaInfantryTechLevel as i64,
        (*p).SpyPlaneTechLevel as i64,
        (*p).ParaBombTechLevel as i64,
        (*p).MaxIQ as i64,
        (*p).IQSuperWeapons as i64,
        (*p).IQProduction as i64,
        (*p).IQGuardArea as i64,
        (*p).IQRepairSell as i64,
        (*p).IQCrush as i64,
        (*p).IQScatter as i64,
        (*p).IQContentScan as i64,
        (*p).IQAircraft as i64,
        (*p).IQHarvester as i64,
        (*p).IQSellBack as i64,
        (*p).SilverCrate as i64,
        (*p).WoodCrate as i64,
        (*p).WaterCrate as i64,
        (*p).CrateMinimum as i64,
        (*p).CrateMaximum as i64,
        (*p).LZScanRadius as i64,
        (*p).MPDefaultMoney as i64,
        (*p).MPMaxMoney as i64,
        (*p).IsMPShadowGrow as i64,
        (*p).IsMPBasesOn as i64,
        (*p).IsMPTiberiumGrow as i64,
        (*p).IsMPCrates as i64,
        (*p).IsMPAIPlayers as i64,
        (*p).IsMPCaptureTheFlag as i64,
        (*p).DropZoneRadius as i64,
        fixed_raw((*p).MessageDelay) as i64,
        fixed_raw((*p).SavourDelay) as i64,
        (*p).AVMineDamage as i64,
        (*p).APMineDamage as i64,
        (*p).MaxPlayers as i64,
        fixed_raw((*p).BaseDefenseDelay) as i64,
        (*p).SuspendPriority as i64,
        fixed_raw((*p).SuspendDelay) as i64,
        fixed_raw((*p).SurvivorFraction) as i64,
        fixed_raw((*p).ReloadRate) as i64,
        fixed_raw((*p).AutocreateTime) as i64,
        fixed_raw((*p).BuildupTime) as i64,
        (*p).OreDumpRate as i64,
        (*p).AtomDamage as i64,
        fixed_raw((*p).Diff[0].FirepowerBias) as i64,
        fixed_raw((*p).Diff[0].GroundspeedBias) as i64,
        fixed_raw((*p).Diff[0].AirspeedBias) as i64,
        fixed_raw((*p).Diff[0].ArmorBias) as i64,
        fixed_raw((*p).Diff[0].ROFBias) as i64,
        fixed_raw((*p).Diff[0].CostBias) as i64,
        fixed_raw((*p).Diff[0].BuildSpeedBias) as i64,
        fixed_raw((*p).Diff[0].RepairDelay) as i64,
        fixed_raw((*p).Diff[0].BuildDelay) as i64,
        (*p).Diff[0].get_IsBuildSlowdown() as i64,
        (*p).Diff[0].get_IsWallDestroyer() as i64,
        (*p).Diff[0].get_IsContentScan() as i64,
        fixed_raw((*p).Diff[1].FirepowerBias) as i64,
        fixed_raw((*p).Diff[1].GroundspeedBias) as i64,
        fixed_raw((*p).Diff[1].AirspeedBias) as i64,
        fixed_raw((*p).Diff[1].ArmorBias) as i64,
        fixed_raw((*p).Diff[1].ROFBias) as i64,
        fixed_raw((*p).Diff[1].CostBias) as i64,
        fixed_raw((*p).Diff[1].BuildSpeedBias) as i64,
        fixed_raw((*p).Diff[1].RepairDelay) as i64,
        fixed_raw((*p).Diff[1].BuildDelay) as i64,
        (*p).Diff[1].get_IsBuildSlowdown() as i64,
        (*p).Diff[1].get_IsWallDestroyer() as i64,
        (*p).Diff[1].get_IsContentScan() as i64,
        fixed_raw((*p).Diff[2].FirepowerBias) as i64,
        fixed_raw((*p).Diff[2].GroundspeedBias) as i64,
        fixed_raw((*p).Diff[2].AirspeedBias) as i64,
        fixed_raw((*p).Diff[2].ArmorBias) as i64,
        fixed_raw((*p).Diff[2].ROFBias) as i64,
        fixed_raw((*p).Diff[2].CostBias) as i64,
        fixed_raw((*p).Diff[2].BuildSpeedBias) as i64,
        fixed_raw((*p).Diff[2].RepairDelay) as i64,
        fixed_raw((*p).Diff[2].BuildDelay) as i64,
        (*p).Diff[2].get_IsBuildSlowdown() as i64,
        (*p).Diff[2].get_IsWallDestroyer() as i64,
        (*p).Diff[2].get_IsContentScan() as i64,
        (*p).IsComputerParanoid as i64,
        (*p).IsCurleyShuffle as i64,
        (*p).IsFlashLowPower as i64,
        (*p).IsCompEasyBonus as i64,
        (*p).IsFineDifficulty as i64,
        (*p).IsExplosiveHarvester as i64,
        (*p).IsMCVDeploy as i64,
        (*p).IsAllyReveal as i64,
        (*p).IsSeparate as i64,
        (*p).IsTreeTarget as i64,
        (*p).IsMineAware as i64,
        (*p).IsTGrowth as i64,
        (*p).IsTSpread as i64,
        (*p).IsNamed as i64,
        (*p).IsAutoCrush as i64,
        (*p).IsSmartDefense as i64,
        (*p).IsScatter as i64,
        (*p).IsChronoKill as i64,
        fixed_raw((*p).ProneDamageBias) as i64,
        fixed_raw((*p).QuakeDamagePercent) as i64,
        fixed_raw((*p).QuakeChance) as i64,
        fixed_raw((*p).GrowthRate) as i64,
        fixed_raw((*p).ShroudRate) as i64,
        fixed_raw((*p).CrateTime) as i64,
        fixed_raw((*p).TimerWarning) as i64,
        fixed_raw((*p).SonarTime) as i64,
        fixed_raw((*p).ChronoTime) as i64,
        fixed_raw((*p).ParaBombTime) as i64,
        fixed_raw((*p).ParaInfantryTime) as i64,
        fixed_raw((*p).ParaSaboteurTime) as i64,
        fixed_raw((*p).SpyTime) as i64,
        fixed_raw((*p).IronCurtainTime) as i64,
        fixed_raw((*p).GPSTime) as i64,
        fixed_raw((*p).NukeTime) as i64,
        fixed_raw((*p).SpeakDelay) as i64,
        fixed_raw((*p).DamageDelay) as i64,
        (*p).Gravity as i64,
        (*p).GapShroudRadius as i64,
        fixed_raw((*p).GapRegenInterval) as i64,
        (*p).RadarJamRadius as i64,
        (*p).Incoming as i64,
        (*p).MinDamage as i64,
        (*p).MaxDamage as i64,
        (*p).RepairStep as i64,
        fixed_raw((*p).RepairPercent) as i64,
        (*p).URepairStep as i64,
        fixed_raw((*p).URepairPercent) as i64,
        fixed_raw((*p).RepairRate) as i64,
        fixed_raw((*p).ConditionGreen) as i64,
        fixed_raw((*p).ConditionYellow) as i64,
        fixed_raw((*p).ConditionRed) as i64,
        fixed_raw((*p).RandomAnimateTime) as i64,
        (*p).BailCount as i64,
        (*p).GoldValue as i64,
        (*p).GemValue as i64,
        (*p).AircraftMax as i64,
        (*p).AnimMax as i64,
        (*p).BuildingMax as i64,
        (*p).BulletMax as i64,
        (*p).FactoryMax as i64,
        (*p).InfantryMax as i64,
        (*p).OverlayMax as i64,
        (*p).SmudgeMax as i64,
        (*p).TeamMax as i64,
        (*p).TeamTypeMax as i64,
        (*p).TemplateMax as i64,
        (*p).TerrainMax as i64,
        (*p).TriggerMax as i64,
        (*p).UnitMax as i64,
        (*p).VesselMax as i64,
        (*p).ProjectileMax as i64,
        (*p).WeaponMax as i64,
        (*p).WarheadMax as i64,
        (*p).TrigTypeMax as i64,
        (*p).CloseEnoughDistance as i64,
        (*p).StrayDistance as i64,
        (*p).CrushDistance as i64,
        (*p).CrateRadius as i64,
        (*p).HomingScatter as i64,
        (*p).BallisticScatter as i64,
        fixed_raw((*p).RefundPercent) as i64,
        fixed_raw((*p).IronCurtainDuration) as i64,
        (*p).BridgeStrength as i64,
        fixed_raw((*p).BuildSpeedBias) as i64,
        fixed_raw((*p).C4Delay) as i64,
        (*p).RepairThreshhold as i64,
        fixed_raw((*p).PathDelay) as i64,
        fixed_raw((*p).MovieTime) as i64,
        (*p).ChronoTechLevel as i64,
        (*p).TiberiumShortScan as i64,
        (*p).TiberiumLongScan as i64,
        (*p).HealthBarDisplayMode as i64,
        (*p).ResourceBarDisplayMode as i64,
    ];
    write_snapshot(out, len, &values)
}

/// The closure recorder's snapshot.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_stub_snapshot(out: *mut i64, len: i32) -> i32 {
    let r = unsafe { StubRecord_43_get() };
    let values: [i64; STUB_SNAPSHOT_LEN] = [
        (*r).WarheadTypeClassNews as i64,
        (*r).WeaponTypeClassNews as i64,
        (*r).BulletTypeClassNews as i64,
        (*r).UnitTypeClassNews as i64,
        (*r).InfantryTypeClassNews as i64,
        (*r).VesselTypeClassNews as i64,
        (*r).AircraftTypeClassNews as i64,
        (*r).BuildingTypeClassNews as i64,
        (*r).WarheadTypeClassReadINI as i64,
        (*r).WeaponTypeClassReadINI as i64,
        (*r).BulletTypeClassReadINI as i64,
        (*r).UnitTypeClassReadINI as i64,
        (*r).InfantryTypeClassReadINI as i64,
        (*r).VesselTypeClassReadINI as i64,
        (*r).AircraftTypeClassReadINI as i64,
        (*r).BuildingTypeClassReadINI as i64,
        (*r).HouseReadINI as i64,
        (*r).MissionReadINI as i64,
        (*r).ThemeSets as i64,
        (*r).ThemeScenario[0] as i64,
        (*r).ThemeScenario[1] as i64,
        (*r).ThemeScenario[2] as i64,
        (*r).ThemeScenario[3] as i64,
        (*r).ThemeScenario[4] as i64,
        (*r).ThemeScenario[5] as i64,
        (*r).ThemeScenario[6] as i64,
        (*r).ThemeScenario[7] as i64,
        (*r).ThemeScenario[8] as i64,
        (*r).ThemeScenario[9] as i64,
        (*r).ThemeScenario[10] as i64,
        (*r).ThemeScenario[11] as i64,
        (*r).ThemeScenario[12] as i64,
        (*r).ThemeScenario[13] as i64,
        (*r).ThemeScenario[14] as i64,
        (*r).ThemeScenario[15] as i64,
        (*r).ThemeScenario[16] as i64,
        (*r).ThemeScenario[17] as i64,
        (*r).ThemeScenario[18] as i64,
        (*r).ThemeScenario[19] as i64,
        (*r).ThemeScenario[20] as i64,
        (*r).ThemeScenario[21] as i64,
        (*r).ThemeScenario[22] as i64,
        (*r).ThemeScenario[23] as i64,
        (*r).ThemeScenario[24] as i64,
        (*r).ThemeScenario[25] as i64,
        (*r).ThemeScenario[26] as i64,
        (*r).ThemeScenario[27] as i64,
        (*r).ThemeScenario[28] as i64,
        (*r).ThemeScenario[29] as i64,
        (*r).ThemeScenario[30] as i64,
        (*r).ThemeOwners[0] as i64,
        (*r).ThemeOwners[1] as i64,
        (*r).ThemeOwners[2] as i64,
        (*r).ThemeOwners[3] as i64,
        (*r).ThemeOwners[4] as i64,
        (*r).ThemeOwners[5] as i64,
        (*r).ThemeOwners[6] as i64,
        (*r).ThemeOwners[7] as i64,
        (*r).ThemeOwners[8] as i64,
        (*r).ThemeOwners[9] as i64,
        (*r).ThemeOwners[10] as i64,
        (*r).ThemeOwners[11] as i64,
        (*r).ThemeOwners[12] as i64,
        (*r).ThemeOwners[13] as i64,
        (*r).ThemeOwners[14] as i64,
        (*r).ThemeOwners[15] as i64,
        (*r).ThemeOwners[16] as i64,
        (*r).ThemeOwners[17] as i64,
        (*r).ThemeOwners[18] as i64,
        (*r).ThemeOwners[19] as i64,
        (*r).ThemeOwners[20] as i64,
        (*r).ThemeOwners[21] as i64,
        (*r).ThemeOwners[22] as i64,
        (*r).ThemeOwners[23] as i64,
        (*r).ThemeOwners[24] as i64,
        (*r).ThemeOwners[25] as i64,
        (*r).ThemeOwners[26] as i64,
        (*r).ThemeOwners[27] as i64,
        (*r).ThemeOwners[28] as i64,
        (*r).ThemeOwners[29] as i64,
        (*r).ThemeOwners[30] as i64,
        (*r).VortexRange as i64,
        (*r).VortexSpeed as i64,
        (*r).VortexDamage as i64,
        (*r).GroundSets as i64,
        (*r).AnimFromNameCalls as i64,
        (*r).OwnerFromNameCalls as i64,
        (*r).StrTrimCalls as i64,
    ];
    write_snapshot(out, len, &values)
}

/// The `Ground` table (`DEFINES.H:3516-3523`), five costs plus `Build`.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_ground_snapshot(out: *mut i64, len: i32) -> i32 {
    let ground = unsafe { Ground_53_get_mut() };
    let mut values = [0_i64; 9 * 6];
    for land in 0..9 {
        for speed in 0..5 {
            values[land * 6 + speed] = fixed_raw((*ground)[land].Cost[speed]) as i64;
        }
        values[land * 6 + 5] = (*ground)[land].Build as i64;
    }
    write_snapshot(out, len, &values)
}

/// The crate tables the `Powerups` reader fills.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_crates_snapshot(out: *mut i64, len: i32) -> i32 {
    let shares = unsafe { CrateShares_60_get_mut() };
    let anims = unsafe { CrateAnims_61_get_mut() };
    let data = unsafe { CrateData_58_get_mut() };
    let mut values = [0_i64; 18 * 3];
    for i in 0..18 {
        values[i] = shares[i] as i64;
        values[18 + i] = anims[i] as i64;
        values[36 + i] = data[i] as i64;
    }
    write_snapshot(out, len, &values)
}

/// Unused import guard for the C++-visible `c_void`.
#[allow(dead_code)]
fn _assert_c_void(_: *mut c_void) {}
