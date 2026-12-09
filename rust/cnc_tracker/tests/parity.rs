//! `Detach_This_From_All` from `REDALERT/TRACKER.CPP`, checked against the
//! shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed** --
//! the sweep order (`TRACKER.CPP:65-96`), the trigger branch
//! (`TRACKER.CPP:101-112`), the two `As_Target` encodings
//! (`TRIGGER.CPP:422-425`, `TRIGTYPE.CPP:167-170`), and the destructor's
//! `ID = -1` (`TRIGGER.CPP:176`) that ends the `index--` re-visit.
//!
//! The model's scenario (the same one `cpp/extracted/tracker/trackerstub.cpp`
//! writes) has:
//!
//!   * ten object collections whose counts are `((kind + scenario) % 4) + 1`;
//!   * three triggers with IDs `10 + scenario*3 + i`, wired to trigger types 0 and 1
//!     in the `i % 2` pattern, so type 0 matches triggers 0 and 2;
//!   * two trigger types, IDs 0 and 1.

use cnc_tracker::*;

/// The module's world is process-global, so the tests take turns.
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn guard() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// `DEFINES.H:421-451`'s enumerators: the zero-based count puts `RTTI_TRIGGER`
/// at 26 and `RTTI_TRIGGERTYPE` at 27.
#[test]
fn the_two_rtti_values_and_the_mantissa_shift_are_the_shipped_ones() {
    assert_eq!(RTTI_TRIGGER, 26);
    assert_eq!(RTTI_TRIGGERTYPE, 27);
    assert_eq!(TARGET_MANTISSA, 24);

    // `Build_Target` (`DEFINES.H:605-613`) packs the mantissa low and the
    // exponent 24 bits up.
    assert_eq!(build_target(27, 0), 27i64 << 24);
    assert_eq!(build_target(27, 0), 0x1B00_0000);
    assert_eq!(build_target(26, 10), 0x1A00_000A);

    // A value of -1 fills all 24 mantissa bits and does not reach the exponent.
    assert_eq!(build_target(26, -1), 0x1AFF_FFFF);
}

/// `TARGET_NONE` fails `Target_Legal` (`TARGET.CPP:471`), so the whole body is
/// skipped -- not one `Detach` call.
#[test]
fn target_none_skips_the_body() {
    let _guard = guard();
    unsafe { setup(0) };
    unsafe { detach_this_from_all(0, true) };
    let record = record();
    assert_eq!(record.Calls, 0, "Target_Legal(0) is false");
    assert_eq!(record.Deletes, 0);
}

/// A legal non-trigger target visits the ten collections in the shipped order,
/// then Map, Logic and the one-argument ChronalVortex, then the trigger and
/// trigger-type collections. Scenario 0's counts are 1,2,3,4,1,2,3,4,1,2.
#[test]
fn a_legal_target_sweeps_in_the_shipped_order() {
    let _guard = guard();
    unsafe { setup(0) };
    unsafe { detach_this_from_all(build_target(28, 3), true) };
    let record = record();

    // 23 object calls + Map + Logic + ChronalVortex + 3 triggers + 2 types.
    assert_eq!(record.Calls, 31);

    let counts = [1, 2, 3, 4, 1, 2, 3, 4, 1, 2];
    let mut slot = 0usize;
    for (kind, count) in counts.iter().enumerate() {
        for index in 0..*count {
            assert_eq!(record.Kind[slot], kind as i32, "collection order");
            assert_eq!(record.Index[slot], index as i32, "index order");
            assert_eq!(record.Target[slot], build_target(28, 3));
            assert_eq!(record.All[slot], 1);
            slot += 1;
        }
    }
    assert_eq!(record.Kind[slot], 10, "Map");
    assert_eq!(record.Index[slot], -1);
    assert_eq!(record.Kind[slot + 1], 11, "Logic");
    assert_eq!(record.Kind[slot + 2], 12, "ChronalVortex");

    // `ChronalVortex.Detach(target)` is the shipped one-argument call; the
    // recorder marks it with `-1` instead of a boolean, and the two-argument
    // calls stay 0/1.
    assert_eq!(record.All[slot + 2], -1, "the vortex call is one-argument");

    assert_eq!(record.Kind[slot + 3], 14, "Triggers");
    assert_eq!(record.Kind[slot + 6], 13, "TriggerTypes");

    assert_eq!(record.Deletes, 0, "no trigger matched");
    assert_eq!(trigger_id(0), 10);
    assert_eq!(trigger_id(1), 11);
    assert_eq!(trigger_id(2), 12);
}

/// The `all` parameter is carried into every two-argument `Detach`, and only
/// the vortex (which has no such parameter) is immune.
#[test]
fn the_all_flag_reaches_every_two_argument_call() {
    let _guard = guard();
    unsafe { setup(0) };
    unsafe { detach_this_from_all(build_target(28, 3), false) };
    let record = record();
    for i in 0..record.Calls as usize {
        if record.Kind[i] == 12 {
            assert_eq!(record.All[i], -1);
        } else {
            assert_eq!(record.All[i], 0, "call {} is two-argument", i);
        }
    }
}

/// `Build_Target(RTTI_TRIGGERTYPE, 0)` is non-null from `As_TriggerType`, and
/// in scenario 0 triggers 0 and 2 are wired to type 0. Each match does the
/// recursive `Detach_This_From_All(tp->As_Target())` (with the default
/// `all=true`), then `delete tp`, then `index--`; the destructor's `ID = -1`
/// stops the re-read from matching again.
#[test]
fn a_matching_trigger_type_recursively_detaches_and_deletes() {
    let _guard = guard();
    unsafe { setup(0) };
    let outer_target = build_target(27, 0);
    let recursive_target_0 = build_target(26, 10);
    let recursive_target_2 = build_target(26, 12);

    unsafe { detach_this_from_all(outer_target, true) };
    let record = record();

    // 26 calls before the branch + recursive sweeps of 31 then 30 (the second
    // runs after the first delete, so two triggers remain active) + the
    // surviving trigger and type sweep (1 + 2) after the deletes.
    assert_eq!(record.Calls, 90);
    assert_eq!(record.Deletes, 2);
    assert_eq!(&record.DeleteID[..2], &[10, 12]);

    // The recursion's target is `Build_Target(RTTI_TRIGGER, ID)`, and its own
    // `all` argument is the default `true` (`TRACKER.CPP:110`).
    let mut saw_10 = false;
    let mut saw_12 = false;
    for i in 0..record.Calls.min(64) as usize {
        if record.Target[i] == recursive_target_0 {
            saw_10 = true;
            if record.Kind[i] == 12 {
                assert_eq!(record.All[i], -1, "the vortex is still one-argument");
            } else {
                assert_eq!(record.All[i], 1, "the recursive call uses the default true");
            }
        }
        if record.Target[i] == recursive_target_2 {
            saw_12 = true;
        }
    }
    assert!(saw_10 && saw_12, "both recursive targets are reached");

    // The destructor ran on the matching triggers and nothing else.
    assert_eq!(trigger_id(0), -1);
    assert_eq!(trigger_alive(0), 0);
    assert_eq!(trigger_id(1), 11);
    assert_eq!(trigger_alive(1), 1);
    assert_eq!(trigger_id(2), -1);
    assert_eq!(trigger_alive(2), 0);
}

/// Only trigger 1 is wired to type 1 in scenario 0.
#[test]
fn a_second_trigger_type_matches_only_its_own_trigger() {
    let _guard = guard();
    unsafe { setup(0) };
    unsafe { detach_this_from_all(build_target(27, 1), true) };
    let record = record();

    assert_eq!(record.Calls, 61, "one recursive sweep of 31 plus 4 after");
    assert_eq!(record.Deletes, 1);
    assert_eq!(record.DeleteID[0], 11);
    assert_eq!(trigger_id(0), 10);
    assert_eq!(trigger_id(1), -1);
    assert_eq!(trigger_id(2), 12);
}

/// A legal trigger-type target whose index does not name a live type makes
/// `As_TriggerType` answer null (`TARGET.H:123`), so the branch is skipped.
#[test]
fn a_trigger_type_index_past_the_collection_skips_the_branch() {
    let _guard = guard();
    unsafe { setup(0) };
    unsafe { detach_this_from_all(build_target(27, 99), true) };
    let record = record();

    assert_eq!(record.Calls, 31, "the plain sweep");
    assert_eq!(record.Deletes, 0);
    assert_eq!(trigger_id(0), 10);
}

/// The scenario changes the collection counts and the trigger IDs; the same
/// arithmetic must follow. Scenario 1 counts are 2,3,4,1,2,3,4,1,2,3 and its
/// matching triggers are IDs 13 and 15.
#[test]
fn the_scenario_changes_the_counts_and_the_deleted_ids() {
    let _guard = guard();
    unsafe { setup(1) };
    unsafe { detach_this_from_all(build_target(27, 0), true) };
    let record = record();

    // 28 before the branch + recursive sweeps of 33 then 32 + 3 after.
    assert_eq!(record.Calls, 96);
    assert_eq!(record.Deletes, 2);
    assert_eq!(&record.DeleteID[..2], &[13, 15]);
    assert_eq!(trigger_id(0), -1);
    assert_eq!(trigger_id(1), 14);
    assert_eq!(trigger_id(2), -1);
}

/// A target whose RTTI exponent is all ones is not a trigger type; the sweep
/// still runs because the target is legal.
#[test]
fn an_all_ones_target_is_legal_but_not_a_trigger_type() {
    let _guard = guard();
    unsafe { setup(0) };
    unsafe { detach_this_from_all(-1, true) };
    let record = record();
    assert_eq!(record.Calls, 31);
    assert_eq!(record.Deletes, 0);
}
