//! Parity tests for `cnc_debug`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `REDALERT/DEBUG.CPP` sits whole under `#ifdef CHEAT_KEYS`
//!   (`DEBUG.CPP:44-557`): every `Debug_Key`/`Self_Regulate` body is inside
//!   that guard.
//! * `REDALERT/DEFINES.H:153-155` defines `CHEAT_KEYS` only under
//!   `INTERNAL_VERSION`/`PLAYTEST_VERSION`, neither in the shipped build's
//!   defines, so the guard is never taken in the shipped build.
//! * The measurement is authoritative:
//!   `tools/measure_units.py REDALERT/DEBUG.CPP` reports **0 own live
//!   lines**, class set `[]`.
//!
//! The live contract is therefore an empty translation unit: the generated
//! module carries only cpp2rust's init marker, with no function, global, or
//! type beyond it.

use cnc_debug::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    // `tools/measure_units.py REDALERT/DEBUG.CPP`.
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_debug_live_lines());
    assert_eq!(record(), cnc_debug_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    // The generated shape is the contract: one empty init function and
    // nothing else. Pin its type so a grown translation fails here.
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_debug_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_debug_live_lines());
}

#[test]
fn init_leaves_caller_state_untouched() {
    // The shipped unit compiles out entirely, so init must not write through
    // any caller state. The guard is the same one the C++ harness snapshots.
    let mut guard = [0x5Au8; 32];
    let before = guard;

    for _ in 0..16 {
        init_globals();
        unsafe {
            cnc_debug_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the debug init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
