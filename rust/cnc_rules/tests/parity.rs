// read off the shipped function, not guessed
//
// `REDALERT/RULES.CPP:93-291` is the default constructor, `:319-344` is
// `Process`, `:346-...` are the ten section readers, `:70-78` is
// `_Scale_To_256`, and `:1050-1073` is `Is_MCV_Deploy`. Every value below is
// the shipped initialiser spelling, the shipped default, or the result the
// shipped function returns for the given input.

use cnc_rules::{
    crate_tables, fixed_raw, ground_table, is_mcv_deploy, rules_default, rules_process,
    scale_to_256, set_rule_mcv, set_special, stub_ini_clear, stub_ini_set, stub_record,
    AnimType_ANIM_FBALL1, CCINIClass, RulesClass,
};

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ini() -> CCINIClass {
    CCINIClass::default()
}

fn process(rules: &mut RulesClass) {
    let mut ini = ini();
    assert!(unsafe { rules_process(rules, &mut ini) });
}

#[test]
fn the_default_constructor_is_the_shipped_one() {
    let r = rules_default();

    // The fixed-valued initialisers, as their 32-bit raw values. The ASCII
    // ones are `FIXED.CPP:85-...`'s parse of the shipped spelling; the
    // constants are `FIXED.CPP:49-53`'s `(numerator, denominator)` values.
    assert_eq!(fixed_raw(r.TurboBoost), 98304); // "1.5"
    assert_eq!(fixed_raw(r.AttackInterval), 196608); // 3
    assert_eq!(fixed_raw(r.AttackDelay), 327680); // 5
    assert_eq!(fixed_raw(r.PowerEmergencyFraction), 49152); // _3_4
    assert_eq!(fixed_raw(r.AirstripRatio), 7864); // ".12"
    assert_eq!(fixed_raw(r.HelipadRatio), 7864);
    assert_eq!(fixed_raw(r.TeslaRatio), 10485); // ".16"
    assert_eq!(fixed_raw(r.AARatio), 9175); // ".14"
    assert_eq!(fixed_raw(r.DefenseRatio), 32768); // ".5"
    assert_eq!(fixed_raw(r.WarRatio), 6553); // ".1"
    assert_eq!(fixed_raw(r.BarracksRatio), 10485);
    assert_eq!(fixed_raw(r.RefineryRatio), 10485);
    assert_eq!(fixed_raw(r.ChronoDuration), 196608);
    assert_eq!(fixed_raw(r.WaterCrateChance), 13107);
    assert_eq!(fixed_raw(r.PatrolTime), 1048);
    assert_eq!(fixed_raw(r.TeamDelay), 39321);
    assert_eq!(fixed_raw(r.CloakDelay), 0);
    assert_eq!(fixed_raw(r.GameSpeedBias), 65536);
    assert_eq!(fixed_raw(r.NervousBias), 65536);
    assert_eq!(fixed_raw(r.VortexChance), 13107);
    assert_eq!(fixed_raw(r.ExplosionSpread), 32768); // _1_2
    assert_eq!(fixed_raw(r.MessageDelay), 39321);
    assert_eq!(fixed_raw(r.SavourDelay), 1966);
    assert_eq!(fixed_raw(r.BaseDefenseDelay), 16384); // _1_4
    assert_eq!(fixed_raw(r.SuspendDelay), 131072);
    assert_eq!(fixed_raw(r.SurvivorFraction), 32768);
    assert_eq!(fixed_raw(r.ReloadRate), 3276);
    assert_eq!(fixed_raw(r.AutocreateTime), 327680);
    assert_eq!(fixed_raw(r.BuildupTime), 3276);
    assert_eq!(fixed_raw(r.ProneDamageBias), 32768);
    assert_eq!(fixed_raw(r.QuakeDamagePercent), 21626);
    assert_eq!(fixed_raw(r.QuakeChance), 13107);
    assert_eq!(fixed_raw(r.GrowthRate), 131072);
    assert_eq!(fixed_raw(r.ShroudRate), 262144);
    assert_eq!(fixed_raw(r.CrateTime), 655360);
    assert_eq!(fixed_raw(r.TimerWarning), 131072);
    assert_eq!(fixed_raw(r.SonarTime), 917504);
    assert_eq!(fixed_raw(r.ChronoTime), 196608);
    assert_eq!(fixed_raw(r.ParaBombTime), 917504);
    assert_eq!(fixed_raw(r.ParaInfantryTime), 131072);
    assert_eq!(fixed_raw(r.ParaSaboteurTime), 917504);
    assert_eq!(fixed_raw(r.SpyTime), 131072);
    assert_eq!(fixed_raw(r.IronCurtainTime), 917504);
    assert_eq!(fixed_raw(r.GPSTime), 65536);
    assert_eq!(fixed_raw(r.NukeTime), 917504);
    assert_eq!(fixed_raw(r.SpeakDelay), 131072);
    assert_eq!(fixed_raw(r.DamageDelay), 65536);
    assert_eq!(fixed_raw(r.GapRegenInterval), 6553);
    assert_eq!(r.Incoming, 0); // MPH_IMMOBILE
    assert_eq!(fixed_raw(r.RepairPercent), 16384);
    assert_eq!(fixed_raw(r.URepairPercent), 16384);
    assert_eq!(fixed_raw(r.RepairRate), 1048);
    assert_eq!(fixed_raw(r.ConditionGreen), 65536);
    assert_eq!(fixed_raw(r.ConditionYellow), 32768);
    assert_eq!(fixed_raw(r.ConditionRed), 16384);
    assert_eq!(fixed_raw(r.RandomAnimateTime), 5439);
    assert_eq!(fixed_raw(r.RefundPercent), 32768);
    assert_eq!(fixed_raw(r.IronCurtainDuration), 32768);
    assert_eq!(fixed_raw(r.BuildSpeedBias), 65536);
    assert_eq!(fixed_raw(r.C4Delay), 1966);
    assert_eq!(fixed_raw(r.PathDelay), 1048);
    assert_eq!(fixed_raw(r.MovieTime), 16384);

    // The integer initialisers.
    assert_eq!(r.BadgerBombCount, 1);
    assert_eq!(r.AirstripLimit, 5);
    assert_eq!(r.HelipadLimit, 5);
    assert_eq!(r.TeslaLimit, 10);
    assert_eq!(r.AALimit, 10);
    assert_eq!(r.DefenseLimit, 40);
    assert_eq!(r.WarLimit, 2);
    assert_eq!(r.BarracksLimit, 2);
    assert_eq!(r.RefineryLimit, 4);
    assert_eq!(r.BaseSizeAdd, 3);
    assert_eq!(r.PowerSurplus, 50);
    assert_eq!(r.InfantryReserve, 2000);
    assert_eq!(r.InfantryBaseMult, 2);
    assert_eq!(r.SoloCrateMoney, 2000);
    assert_eq!(r.GPSTechLevel, 0);
    assert_eq!(r.UnitCrateType, -1); // UNIT_NONE
    assert_eq!(r.VortexRange, 10 * 256);
    assert_eq!(r.VortexSpeed, 10);
    assert_eq!(r.VortexDamage, 200);
    assert_eq!(r.SupressRadius, 256);
    assert_eq!(r.ParaInfantryTechLevel, 10);
    assert_eq!(r.SpyPlaneTechLevel, 10);
    assert_eq!(r.ParaBombTechLevel, 10);
    assert_eq!(r.MaxIQ, 5);
    assert_eq!(r.IQSuperWeapons, 4);
    assert_eq!(r.IQProduction, 5);
    assert_eq!(r.IQGuardArea, 4);
    assert_eq!(r.IQRepairSell, 3);
    assert_eq!(r.IQCrush, 2);
    assert_eq!(r.IQScatter, 3);
    assert_eq!(r.IQContentScan, 4);
    assert_eq!(r.IQAircraft, 4);
    assert_eq!(r.IQHarvester, 3);
    assert_eq!(r.IQSellBack, 2);
    assert_eq!(r.SilverCrate, 3); // CRATE_HEAL_BASE
    assert_eq!(r.WoodCrate, 0); // CRATE_MONEY
    assert_eq!(r.WaterCrate, 0);
    assert_eq!(r.CrateMinimum, 1);
    assert_eq!(r.CrateMaximum, 255);
    assert_eq!(r.LZScanRadius, 16 * 256);
    assert_eq!(r.MPDefaultMoney, 3000);
    assert_eq!(r.MPMaxMoney, 10000);
    assert_eq!(r.DropZoneRadius, 4 * 256);
    assert_eq!(r.AVMineDamage, 1200);
    assert_eq!(r.APMineDamage, 1000);
    assert_eq!(r.MaxPlayers, 8);
    assert_eq!(r.SuspendPriority, 20);
    assert_eq!(r.OreDumpRate, 2);
    assert_eq!(r.AtomDamage, 1000);
    assert_eq!(r.Gravity, 3);
    assert_eq!(r.GapShroudRadius, 10);
    assert_eq!(r.RadarJamRadius, 10 * 256);
    assert_eq!(r.MinDamage, 1);
    assert_eq!(r.MaxDamage, 1000);
    assert_eq!(r.RepairStep, 5);
    assert_eq!(r.URepairStep, 5);
    assert_eq!(r.BailCount, 28);
    assert_eq!(r.GoldValue, 35);
    assert_eq!(r.GemValue, 110);
    assert_eq!(r.AircraftMax, 100);
    assert_eq!(r.AnimMax, 100);
    assert_eq!(r.BuildingMax, 500);
    assert_eq!(r.BulletMax, 40);
    assert_eq!(r.FactoryMax, 20);
    assert_eq!(r.InfantryMax, 500);
    assert_eq!(r.OverlayMax, 1);
    assert_eq!(r.SmudgeMax, 1);
    assert_eq!(r.TeamMax, 60);
    assert_eq!(r.TeamTypeMax, 60);
    assert_eq!(r.TemplateMax, 1);
    assert_eq!(r.TerrainMax, 500);
    assert_eq!(r.TriggerMax, 60);
    assert_eq!(r.UnitMax, 500);
    assert_eq!(r.VesselMax, 100);
    assert_eq!(r.ProjectileMax, 20);
    assert_eq!(r.WeaponMax, 20);
    assert_eq!(r.WarheadMax, 20);
    assert_eq!(r.TrigTypeMax, 80);
    assert_eq!(r.CloseEnoughDistance, 0x0280);
    assert_eq!(r.StrayDistance, 0x0200);
    assert_eq!(r.CrushDistance, 0x0180);
    assert_eq!(r.CrateRadius, 0x0280);
    assert_eq!(r.HomingScatter, 0x0200);
    assert_eq!(r.BallisticScatter, 0x0100);
    assert_eq!(r.BridgeStrength, 1000);
    assert_eq!(r.RepairThreshhold, 1000);
    assert_eq!(r.ChronoTechLevel, 1);
    assert_eq!(r.TiberiumShortScan, 0x0600);
    assert_eq!(r.TiberiumLongScan, 0x2000);
    assert_eq!(r.HealthBarDisplayMode, 2); // HB_SELECTED
    assert_eq!(r.ResourceBarDisplayMode, 0); // RB_SELECTED

    // The flags.
    assert_eq!(
        [
            r.IsMPShadowGrow,
            r.IsMPBasesOn,
            r.IsMPTiberiumGrow,
            r.IsMPCrates,
            r.IsMPAIPlayers,
            r.IsMPCaptureTheFlag,
        ],
        [1, 1, 1, 1, 0, 0]
    );
    assert!(r.IsComputerParanoid);
    assert!(!r.IsCurleyShuffle);
    assert!(r.IsFlashLowPower);
    assert!(r.IsCompEasyBonus);
    assert!(!r.IsFineDifficulty);
    assert_eq!(r.IsExplosiveHarvester, 0);
    assert_eq!(r.IsMCVDeploy, 0);
    assert_eq!(r.IsAllyReveal, 1);
    assert_eq!(r.IsSeparate, 0);
    assert_eq!(r.IsTreeTarget, 0);
    assert_eq!(r.IsMineAware, 1);
    assert_eq!(r.IsTGrowth, 1);
    assert_eq!(r.IsTSpread, 1);
    assert_eq!(r.IsNamed, 0);
    assert_eq!(r.IsAutoCrush, 0);
    assert_eq!(r.IsSmartDefense, 0);
    assert_eq!(r.IsScatter, 0);
    assert_eq!(r.IsChronoKill, 1);
}

#[test]
fn the_diff_records_are_the_static_zero() {
    // `DifficultyClass` has no explicit constructor in `RULES.H:41-58`; `Rule`
    // is a global (`GLOBALS.CPP:316`), so the three records are statically
    // zeroed before the constructor runs.
    let r = rules_default();
    assert_eq!(r.Diff.len(), 3);
    for record in &r.Diff {
        assert_eq!(fixed_raw(record.FirepowerBias), 0);
        assert_eq!(fixed_raw(record.GroundspeedBias), 0);
        assert_eq!(fixed_raw(record.AirspeedBias), 0);
        assert_eq!(fixed_raw(record.ArmorBias), 0);
        assert_eq!(fixed_raw(record.ROFBias), 0);
        assert_eq!(fixed_raw(record.CostBias), 0);
        assert_eq!(fixed_raw(record.BuildSpeedBias), 0);
        assert_eq!(fixed_raw(record.RepairDelay), 0);
        assert_eq!(fixed_raw(record.BuildDelay), 0);
        assert_eq!(
            [
                record.get_IsBuildSlowdown(),
                record.get_IsWallDestroyer(),
                record.get_IsContentScan()
            ],
            [0, 0, 0]
        );
    }
}

#[test]
fn scale_to_256_is_the_shipped_conversion() {
    // `fixed(100, 256)` is 0.390625; the result is the fixed product converted
    // through `operator unsigned`, then capped at 255.
    assert_eq!(scale_to_256(0), 0);
    assert_eq!(scale_to_256(1), 0);
    assert_eq!(scale_to_256(10), 4);
    assert_eq!(scale_to_256(100), 39);
    assert_eq!(scale_to_256(255), 100);
    assert_eq!(scale_to_256(1000), 255);
}

#[test]
fn the_general_reader_applies_the_shipped_entries() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    stub_ini_clear();
    stub_ini_set("General", "TurboBoost", "2.5");
    stub_ini_set("AI", "AttackInterval", "7");
    stub_ini_set("General", "CurleyShuffle", "true");
    stub_ini_set("General", "VortexRange", "512");
    stub_ini_set("General", "VortexSpeed", "10");
    stub_ini_set("General", "VortexDamage", "300");
    stub_ini_set("General", "UnitCrateType", "UNIT_MCV");
    stub_ini_set("General", "SilverCrate", "CRATE_MONEY");
    stub_ini_set("General", "ConditionRed", ".5");

    let mut r = rules_default();
    process(&mut r);

    assert_eq!(fixed_raw(r.TurboBoost), 163840); // "2.5"
    assert_eq!(fixed_raw(r.AttackInterval), 458752); // 7
    assert!(r.IsCurleyShuffle);
    assert_eq!(r.VortexRange, 512);
    assert_eq!(r.VortexSpeed, 4); // _Scale_To_256(10)
    assert_eq!(r.VortexDamage, 300);
    assert_eq!(r.UnitCrateType, 11); // UNIT_MCV
    assert_eq!(r.SilverCrate, 0); // CRATE_MONEY
    assert_eq!(fixed_raw(r.ConditionRed), 32768); // ".5"

    let record = stub_record();
    assert_eq!(record.VortexRange, 512 / 256);
    assert_eq!(record.VortexSpeed, 4);
    assert_eq!(record.VortexDamage, 300);
}

#[test]
fn the_powerups_reader_parses_the_comma_list() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    stub_ini_clear();
    stub_ini_set("Powerups", "Money", "50,FBALL1,.25");
    stub_ini_set("Powerups", "Unit", "10,FRAG1,7");

    let mut r = rules_default();
    process(&mut r);

    let (shares, anims, data) = crate_tables();
    assert_eq!(shares[0], 50); // CRATE_MONEY
    assert_eq!(anims[0], AnimType_ANIM_FBALL1);
    assert_eq!(data[0], 64); // fixed(".25") * 256, through operator unsigned
    assert_eq!(shares[1], 10); // CRATE_UNIT
    assert_eq!(anims[1], 2); // ANIM_FRAG1
    assert_eq!(data[1], 7);
}

#[test]
fn the_land_type_reader_fills_the_ground_table() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    stub_ini_clear();
    stub_ini_set("Clear", "Foot", "2.0");
    stub_ini_set("Clear", "Track", ".5");
    stub_ini_set("Clear", "Wheel", "1.0");
    stub_ini_set("Clear", "Float", "3.0");
    stub_ini_set("Clear", "Buildable", "true");

    let mut r = rules_default();
    process(&mut r);

    let ground = ground_table();
    assert_eq!(ground[0].0[0], 131072); // SPEED_FOOT, "2.0"
    assert_eq!(ground[0].0[1], 32768); // SPEED_TRACK, ".5"
    assert_eq!(ground[0].0[2], 65536); // SPEED_WHEEL, "1.0"
    assert_eq!(ground[0].0[3], 65536); // SPEED_WINGED, fixed(1)
    assert_eq!(ground[0].0[4], 196608); // SPEED_FLOAT, "3.0"
    assert!(ground[0].1);
    assert_eq!(ground[1], ([0_u32; 5], false)); // LAND_ROAD untouched
}

#[test]
fn the_theme_reader_sets_the_theme_data() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    stub_ini_clear();
    stub_ini_set("ThemeControl", "BIGF", "2,Allies");
    stub_ini_set("ThemeControl", "CRUS", "1,Soviet");

    let mut r = rules_default();
    process(&mut r);

    let record = stub_record();
    assert_eq!(record.ThemeScenario[0], 2); // THEME_BIGF
    assert_eq!(record.ThemeOwners[0], 491); // HOUSEF_ALLIES
    assert_eq!(record.ThemeScenario[1], 1); // THEME_CRUS
    assert_eq!(record.ThemeOwners[1], 532); // HOUSEF_SOVIET
}

#[test]
fn the_iq_reader_applies_the_shipped_entries() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    stub_ini_clear();
    stub_ini_set("IQ", "MaxIQLevels", "9");
    stub_ini_set("IQ", "Harvester", "6");

    let mut r = rules_default();
    process(&mut r);

    assert_eq!(r.MaxIQ, 9);
    assert_eq!(r.IQHarvester, 6);
    assert_eq!(r.IQProduction, 5); // untouched
}

#[test]
fn is_mcv_deploy_prefers_special() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_special(true, false);
    set_rule_mcv(1);
    assert!(!is_mcv_deploy());

    set_special(true, true);
    assert!(is_mcv_deploy());

    set_special(false, false);
    assert!(is_mcv_deploy()); // Rule.IsMCVDeploy
    set_rule_mcv(0);
    assert!(!is_mcv_deploy());
}
