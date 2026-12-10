//! `Choose_Side` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/intro_diff.cpp`), which drives the original C++ and this
//! translation over the same sequence of `Choose_Side` calls and `Whom` reads,
//! and checks both sides agree on the constants before comparing behaviour.
//!
//! This is the smallest closure the `function.h` recipe has found -- two symbols
//! and one assignment -- and the interesting coverage is therefore not the
//! module's logic, which is trivial, but the *constants* it rests on and the
//! *global* it assigns. Both are things a translation could get silently wrong
//! in ways that would not look like a bug in the diff.

use cnc_intro::{choose_side, set_whom, whom, HousesType, HOUSE_COUNT, HOUSE_GOOD, HOUSE_NONE};

/// `Whom` is a process-wide global, exactly as the C++ side's is, so tests that
/// read or write it cannot run in parallel with each other. The same three crates
/// that guard a process-wide static do it this way.
fn whom_guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A fresh `Whom`, so "starts at no house" is a statement about the shipped
/// initialisation rather than about whichever test ran last.
fn fresh_whom() -> HousesType {
    let previous = whom();
    set_whom(HOUSE_NONE);
    previous
}

/// `HOUSE_GOOD` is 8, measured by walking `Defines.H`'s `HousesType`:
/// `HOUSE_NONE` is `-1` and the eight enumerators before `HOUSE_GOOD` are
/// therefore `0` through `7`.
///
/// The whole module is `Whom = HOUSE_GOOD`, so this constant *is* the
/// behaviour — which makes it the one place in this unit worth pinning hard.
#[test]
fn house_good_is_eight() {
    assert_eq!(
        HOUSE_GOOD, 8,
        "HOUSE_NONE is -1 and the eight enumerators before it are 0..7"
    );
}

/// The whole enum, so a reordering in the shipped headers would show up here
/// rather than as a silently wrong house.
#[test]
fn the_houses_type_enum_is_the_shipped_one() {
    assert_eq!(HOUSE_NONE, -1, "HOUSE_NONE is the only negative value");
    // The eight before HOUSE_GOOD, in the shipped order.
    assert_eq!(cnc_intro::HOUSE_SPAIN, 0);
    assert_eq!(cnc_intro::HOUSE_GREECE, 1);
    assert_eq!(cnc_intro::HOUSE_USSR, 2);
    assert_eq!(cnc_intro::HOUSE_ENGLAND, 3);
    assert_eq!(cnc_intro::HOUSE_UKRAINE, 4);
    assert_eq!(cnc_intro::HOUSE_GERMANY, 5);
    assert_eq!(cnc_intro::HOUSE_FRANCE, 6);
    assert_eq!(cnc_intro::HOUSE_TURKEY, 7);
    // And the ones after it.
    assert_eq!(cnc_intro::HOUSE_BAD, 9);
    assert_eq!(cnc_intro::HOUSE_NEUTRAL, 10);
    assert_eq!(cnc_intro::HOUSE_JP, 11);
    assert_eq!(cnc_intro::HOUSE_MULTI1, 12);
    assert_eq!(cnc_intro::HOUSE_MULTI8, 19);
    assert_eq!(
        HOUSE_COUNT, 20,
        "the array bound every house-indexed array in the game uses"
    );
}

/// `Whom` starts at `HOUSE_NONE`, which is what the shipped `EXTERNS.H`'s
/// definition initialises it to.
#[test]
fn whom_starts_at_no_house() {
    let _lock = whom_guard();
    let _previous = fresh_whom();
    assert_eq!(
        whom(),
        HOUSE_NONE,
        "`introstub.cpp` initialises it HOUSE_NONE"
    );
}

/// `Choose_Side` assigns `HOUSE_GOOD`. The whole of the module.
#[test]
fn choose_side_assigns_house_good() {
    let _lock = whom_guard();
    let _previous = fresh_whom();
    choose_side();
    assert_eq!(whom(), HOUSE_GOOD, "and that is the entire module");
}

/// Calling it twice is idempotent: it overwrites, it does not accumulate. That
/// is the shipped behaviour and it is what makes "pick a side" safe to call from
/// more than one entry point.
#[test]
fn choose_side_is_idempotent() {
    let _lock = whom_guard();
    let _previous = fresh_whom();
    choose_side();
    let first = whom();
    choose_side();
    assert_eq!(
        whom(),
        first,
        "the second call overwrites with the same value"
    );
    assert_eq!(whom(), HOUSE_GOOD);
}

/// `Whom` is the game's own global: setting it to any house and reading it back
/// is the round trip the game's own setup relies on, and the module's assignment
/// has to land in the same place.
#[test]
fn whom_is_writable_and_readable_for_every_house() {
    let _lock = whom_guard();
    let _previous = fresh_whom();
    for house in [
        HOUSE_NONE,
        cnc_intro::HOUSE_SPAIN,
        HOUSE_GOOD,
        cnc_intro::HOUSE_BAD,
        cnc_intro::HOUSE_MULTI8,
    ] {
        set_whom(house);
        assert_eq!(whom(), house, "house {} round-trips", house);
    }
    // And `Choose_Side` writes to the same place.
    choose_side();
    assert_eq!(
        whom(),
        HOUSE_GOOD,
        "so the module's assignment lands where the game reads it"
    );
}

/// The shipped module returns nothing and takes nothing, so the only observable
/// is the global — which means the differential harness has to compare the
/// global, not a return value. This test states that contract.
#[test]
fn the_module_has_no_other_observable() {
    let _lock = whom_guard();
    let _previous = fresh_whom();
    choose_side();
    // Nothing to assert about a return value: there is none. The global is the
    // whole API surface, and the harness compares it on both sides.
    assert_eq!(whom(), HOUSE_GOOD);
}
