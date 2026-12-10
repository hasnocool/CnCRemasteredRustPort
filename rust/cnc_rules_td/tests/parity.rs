// read off the shipped function, not guessed
//
// `TIBERIANDAWN/RULES.CPP:52-66` and `:104-141` are the two default
// constructors, and `TIBERIANDAWN/RULES.H:40-271` is the shape they initialise.
// Every value below is the shipped initialiser spelling, not a plausible
// default: the ratio/limit pairs are hexadecimal in the source and
// `TeslaRatio`/`TeslaLimit` are absent from the initialiser list, zeroed by
// `Rule`'s static initialisation (`GLOBALS.CPP:316`).

use cnc_rules_td::{
    difficulty_default, rules_default, DiffType_DIFF_COUNT, DiffType_DIFF_EASY, DiffType_DIFF_HARD,
    DiffType_DIFF_NORMAL, DifficultyClass, RulesClass, DIFF_COUNT,
};

fn difficulty_values(d: &DifficultyClass) -> [f32; 12] {
    [
        d.FirepowerBias,
        d.GroundspeedBias,
        d.AirspeedBias,
        d.ArmorBias,
        d.ROFBias,
        d.CostBias,
        d.BuildSpeedBias,
        d.RepairDelay,
        d.BuildDelay,
        d.IsBuildSlowdown as f32,
        d.IsWallDestroyer as f32,
        d.IsContentScan as f32,
    ]
}

#[test]
fn the_difficulty_count_is_the_shipped_three() {
    assert_eq!(DIFF_COUNT, 3);
    assert_eq!(DiffType_DIFF_COUNT, 3);
    assert_eq!(DiffType_DIFF_EASY, 0);
    assert_eq!(DiffType_DIFF_NORMAL, 1);
    assert_eq!(DiffType_DIFF_HARD, 2);
}

#[test]
fn the_difficulty_constructor_is_the_shipped_one() {
    let d = difficulty_default();
    assert_eq!(
        difficulty_values(&d),
        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.02, 0.03, 0.0, 1.0, 0.0]
    );
    assert_eq!(d.RepairDelay, 0.02_f32);
    assert_eq!(d.BuildDelay, 0.03_f32);
}

#[test]
fn the_rules_constructor_is_the_shipped_one() {
    let r = rules_default();
    assert_eq!(r.BaseSizeAdd, 3);
    assert_eq!(r.PowerSurplus, 50);
    assert_eq!(r.AttackInterval, 3);
    assert_eq!(r.AttackDelay, 5);
    assert_eq!(r.PowerEmergencyFraction, 0x00C0);
    assert_eq!(r.HelipadRatio, 0x1E);
    assert_eq!(r.HelipadLimit, 5);
    assert_eq!((r.TeslaRatio, r.TeslaLimit), (0, 0));
    assert_eq!(r.AARatio, 0x0024);
    assert_eq!(r.AALimit, 10);
    assert_eq!(r.DefenseRatio, 0x0066);
    assert_eq!(r.DefenseLimit, 40);
    assert_eq!(r.WarRatio, 0x0019);
    assert_eq!(r.WarLimit, 2);
    assert_eq!(r.BarracksRatio, 0x0028);
    assert_eq!(r.BarracksLimit, 2);
    assert_eq!(r.RefineryLimit, 4);
    assert_eq!(r.RefineryRatio, 0x0028);
    assert_eq!(r.AirstripRatio, 0x001E);
    assert_eq!(r.AirstripLimit, 5);
    assert_eq!(r.MaxIQ, 5);
    assert_eq!(r.IQSuperWeapons, 4);
    assert_eq!(r.IQProduction, 5);
    assert_eq!(r.IQGuardArea, 4);
    assert_eq!(r.IQRepairSell, 1);
    assert_eq!(r.IQCrush, 2);
    assert_eq!(r.IQScatter, 3);
    assert_eq!(r.IQContentScan, 4);
    assert_eq!(r.IQAircraft, 4);
    assert_eq!(r.IQHarvester, 2);
    assert_eq!(r.IQSellBack, 2);
    assert_eq!(r.InfantryReserve, 3000);
    assert_eq!(r.InfantryBaseMult, 1);
    assert!(r.IsComputerParanoid);
    assert!(r.AllowSuperWeapons);
}

#[test]
fn every_diff_record_is_the_difficulty_default() {
    let r = rules_default();
    assert_eq!(r.Diff.len(), DIFF_COUNT);
    assert_eq!(r.Diff.len(), 3);
    let expected = difficulty_values(&difficulty_default());
    for (index, diff) in r.Diff.iter().enumerate() {
        assert_eq!(difficulty_values(diff), expected, "Diff[{index}]");
    }
}

#[test]
fn each_construction_is_independent() {
    let mut _first = rules_default();
    let second = rules_default();
    _first.MaxIQ = 9;
    _first.Diff[0].ArmorBias = 0.5;
    assert_eq!(second.MaxIQ, 5);
    assert_eq!(second.Diff[0].ArmorBias, 1.0);

    let mut _a = difficulty_default();
    let b = difficulty_default();
    _a.CostBias = 4.0;
    assert_eq!(b.CostBias, 1.0);
}

#[test]
fn the_shipped_widths_are_pinned() {
    assert_eq!(std::mem::size_of::<DifficultyClass>(), 48);
    assert_eq!(std::mem::align_of::<DifficultyClass>(), 4);
    assert_eq!(DifficultyClass::default().IsWallDestroyer, 1);
    let _: RulesClass = rules_default();
}
