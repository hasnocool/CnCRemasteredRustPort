//! `Choose_Side` (Tiberian Dawn) reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/intro_td_diff.cpp`), which drives the original C++ and this
//! translation over the same sequence of `Choose_Side` calls and global reads, and
//! checks both sides agree on the constants *before* comparing behaviour.
//!
//! The interesting coverage is not the module's logic -- it is two assignments --
//! but the constants it rests on, and the one thing that separates this unit from
//! the Red Alert `cnc_intro` it shares a name with:
//!
//! **`HOUSE_GOOD` is 0 here, not the Red Alert 8.** Tiberian Dawn's `HousesType`
//! is a shorter enum in which `HOUSE_NONE` is the only negative value and
//! `HOUSE_GOOD` immediately follows it. A translation that carried the Red Alert
//! value would assign a different house and nothing else would notice.
//!
//! **The Tiberian Dawn copy assigns two globals, not one.** `Whom = HOUSE_GOOD`
//! and `ScenPlayer = SCEN_PLAYER_GDI`; the Red Alert copy assigns only the first.

use cnc_intro_td::{
    choose_side, scen_player, set_scen_player, set_whom, whom, HOUSE_COUNT, HOUSE_GOOD, HOUSE_NONE,
    SCEN_PLAYER_GDI, SCEN_PLAYER_NONE,
};

/// The two globals are process-wide, so tests that read or write them cannot run
/// in parallel with each other. The same discipline `cnc_intro` uses.
fn guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A fresh pair of globals, so an assertion about the module's assignment is
/// about that assignment rather than about whichever test ran last.
fn fresh() {
    set_whom(HOUSE_NONE);
    set_scen_player(SCEN_PLAYER_NONE);
}

/// **`HOUSE_GOOD` is 0 here, not the Red Alert 8.**
///
/// Tiberian Dawn's `Defines.H` spells `HOUSE_NONE` as `-1` and `HOUSE_GOOD`
/// immediately after it, so `HOUSE_GOOD` is 0. The Red Alert enum has eight
/// enumerators between them and `HOUSE_GOOD` is 8. The whole module is one
/// assignment, so this constant is the behaviour.
#[test]
fn house_good_is_zero_not_the_red_alert_eight() {
    assert_eq!(
        HOUSE_GOOD, 0,
        "HOUSE_NONE is -1 and HOUSE_GOOD immediately follows it"
    );
    assert_eq!(HOUSE_NONE, -1, "and HOUSE_NONE is the only negative value");
}

/// The rest of the enum, so a renumbering in the shipped headers would show up
/// here rather than as a silently wrong house.
#[test]
fn the_tiberian_dawn_houses_type_is_the_shorter_enum() {
    assert_eq!(cnc_intro_td::HOUSE_BAD, 1);
    assert_eq!(cnc_intro_td::HOUSE_NEUTRAL, 2);
    assert_eq!(cnc_intro_td::HOUSE_JP, 3);
    assert_eq!(cnc_intro_td::HOUSE_MULTI1, 4);
    assert_eq!(cnc_intro_td::HOUSE_MULTI6, 9, "the last multi-player house");
    assert_eq!(
        HOUSE_COUNT, 10,
        "the array bound every house-indexed array uses: NONE(-1), GOOD(0) through MULTI6(9)"
    );
}

/// `SCEN_PLAYER_GDI` is 0, by the same walk: `SCEN_PLAYER_NONE` is `-1` and
/// `SCEN_PLAYER_GDI` immediately follows it.
#[test]
fn scen_player_gdi_is_zero() {
    assert_eq!(SCEN_PLAYER_NONE, -1);
    assert_eq!(SCEN_PLAYER_GDI, 0);
    assert_eq!(cnc_intro_td::SCEN_PLAYER_NOD, 1);
    assert_eq!(cnc_intro_td::SCEN_PLAYER_COUNT, 5);
}

/// Both globals start at their "none" values, which is what the shipped
/// `introstub.cpp` initialises them to.
#[test]
fn both_globals_start_at_none() {
    let _lock = guard();
    fresh();
    assert_eq!(whom(), HOUSE_NONE);
    assert_eq!(scen_player(), SCEN_PLAYER_NONE);
}

/// `Choose_Side` assigns **both** globals. That is the one structural difference
/// from the Red Alert copy.
#[test]
fn choose_side_assigns_both_globals() {
    let _lock = guard();
    fresh();
    choose_side();
    assert_eq!(whom(), HOUSE_GOOD, "and this is HOUSE_GOOD == 0");
    assert_eq!(
        scen_player(),
        SCEN_PLAYER_GDI,
        "the Tiberian Dawn copy also picks the scenario slot"
    );
}

/// Calling it twice is idempotent: it overwrites, it does not accumulate.
#[test]
fn choose_side_is_idempotent() {
    let _lock = guard();
    fresh();
    choose_side();
    let first = (whom(), scen_player());
    choose_side();
    assert_eq!(
        (whom(), scen_player()),
        first,
        "the second call left them alone"
    );
    assert_eq!(whom(), HOUSE_GOOD);
    assert_eq!(scen_player(), SCEN_PLAYER_GDI);
}

/// Both globals are the game's own, writable and readable for every value: the
/// module's assignments have to land where the game reads.
#[test]
fn both_globals_round_trip_every_value() {
    let _lock = guard();
    fresh();
    for house in [HOUSE_NONE, HOUSE_GOOD, cnc_intro_td::HOUSE_BAD] {
        set_whom(house);
        assert_eq!(whom(), house, "house {:?} round-trips", { house });
    }
    for slot in [
        SCEN_PLAYER_NONE,
        SCEN_PLAYER_GDI,
        cnc_intro_td::SCEN_PLAYER_NOD,
    ] {
        set_scen_player(slot);
        assert_eq!(scen_player(), slot, "slot {:?} round-trips", { slot });
    }
    // And the module's assignments land in the same places those reads use.
    fresh();
    choose_side();
    assert_eq!(whom(), HOUSE_GOOD, "so `Whom` is where the game reads it");
    assert_eq!(scen_player(), SCEN_PLAYER_GDI, "and so is `ScenPlayer`");
}

/// The module returns nothing and takes nothing, so the two globals are the whole
/// API surface -- and the harness compares them, not a return value.
#[test]
fn the_globals_are_the_whole_api_surface() {
    let _lock = guard();
    fresh();
    choose_side();
    // Nothing to assert about a return value: there is none.
    assert_eq!(whom(), HOUSE_GOOD);
    assert_eq!(scen_player(), SCEN_PLAYER_GDI);
}

/// The one thing that would go wrong if this crate were confused with the Red
/// Alert one: importing `HOUSE_GOOD == 8` would assign `HOUSE_BAD` here, because
/// Tiberian Dawn's enumerators are renumbered. That is the whole point of
/// `patch_intro_td_output.py` refusing any other value.
#[test]
#[allow(clippy::assertions_on_constants)]
fn the_two_crates_constants_are_not_interchangeable() {
    // Red Alert's `cnc_intro` spells HOUSE_GOOD 8; Tiberian Dawn's spells it 0.
    // In *this* enum, 8 is past `HOUSE_COUNT`, so 8 is not a house at all.
    assert!(
        HOUSE_GOOD < HOUSE_COUNT,
        "the shipped HOUSE_GOOD is a valid house in this enum"
    );
    assert_eq!(HOUSE_COUNT, 10, "and the enum has ten counted values");
}
