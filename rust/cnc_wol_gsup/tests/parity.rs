//! `bSpecialAftermathScenario` / `ScenarioIndex_From_Filename` reference tests.
//!
//! Every value here is read off the shipped function, not guessed -- the shipped
//! function being the live tail of `REDALERT/WOL_GSUP.CPP`, which the
//! differential harness (`cpp/harness/wol_gsup_diff.cpp`) runs side by side with
//! this translation.
//!
//! Two of my own expectations were wrong on the first reading, and the shipped
//! answers are what is pinned here:
//!
//! * The comparison is **case-sensitive**: the live path calls `strcmp`, and
//!   `_stricmp` appears only inside the `#if (0)`'d-out body of
//!   `ScenarioIndex_From_Filename`.
//! * The ` (Mega 8 players)` suffix is part of every comparison, so a
//!   description that matches only the map's name is not a special map.

use cnc_wol_gsup::{
    b_special_aftermath_scenario, scenario_index_from_filename, SPECIAL_AFTERMATH_DESCRIPTIONS,
};

/// All seven special maps, and each one answers true.
#[test]
fn all_seven_special_descriptions_match() {
    for description in SPECIAL_AFTERMATH_DESCRIPTIONS {
        assert!(
            b_special_aftermath_scenario(description),
            "{description:?} is one of the seven special maps"
        );
    }
    assert_eq!(
        SPECIAL_AFTERMATH_DESCRIPTIONS.len(),
        7,
        "the shipped function compares against exactly seven"
    );
}

/// The comparison is case-sensitive, because the live call is `strcmp`.
#[test]
fn the_comparison_is_case_sensitive() {
    assert!(
        !b_special_aftermath_scenario("booby traps (mega 8 players)"),
        "strcmp, not _stricmp: a lowercased spelling is not the map"
    );
    assert!(b_special_aftermath_scenario("Booby Traps (Mega 8 players)"));
}

/// The suffix is part of the comparison.
#[test]
fn the_mega_suffix_is_required() {
    assert!(
        !b_special_aftermath_scenario("Booby Traps"),
        "the shipped literal carries the ` (Mega 8 players)` suffix"
    );
    assert!(!b_special_aftermath_scenario("Holy Grounds"));
    assert!(b_special_aftermath_scenario(
        "Holy Grounds (Mega 8 players)"
    ));
}

/// A filename is never a scenario index: the shipped lookup is `#if (0)`'d out.
#[test]
fn the_filename_lookup_answers_minus_one() {
    for name in ["", "SCM01EA.INI", "scm01ea.ini", "/some/path/scenario.ini"] {
        assert_eq!(
            scenario_index_from_filename(name),
            -1,
            "{name:?}: the shipped lookup body is #if (0)'d out"
        );
    }
}

/// The seven literals are the shipped spellings, character for character. A
/// mistyped literal is the one bug this unit can have that nothing else notices,
/// so each is pinned.
#[test]
fn the_seven_literals_are_the_shipped_spellings() {
    assert_eq!(
        SPECIAL_AFTERMATH_DESCRIPTIONS,
        [
            "Booby Traps (Mega 8 players)",
            "Central Conflict Extreme (Mega 8 players)",
            "Circles of Death (Mega 8 players)",
            "Holy Grounds (Mega 8 players)",
            "Island Wars Extreme (Mega 8 players)",
            "King of the Hills Extreme (Mega 8 players)",
            "The Hills Have Eyes (Mega 8 players)",
        ]
    );
}
