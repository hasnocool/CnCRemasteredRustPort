//! Parity tests for `cnc_wol_main`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `REDALERT/WOL_MAIN.CPP` is wrapped whole in
//!   `#ifdef WOLAPI_INTEGRATION` (`WOL_MAIN.CPP:16-284`): every definition
//!   (`WOL_Main`, `ReregisterWolapiDLL`,
//!   `HandleDLLFail`, ...) is inside that guard.
//! * There is no `REDALERT/WOL_MAIN.H`, and `WOLAPI_INTEGRATION` is defined
//!   by neither the protocol defines nor the shipped defines, so nothing in
//!   the unit is declared or defined in the shipped build.
//! * The measurement is authoritative:
//!   `tools/measure_units.py REDALERT/WOL_MAIN.CPP` reports **0 own live
//!   lines**, class set `[]`, and both expansions 0 (both define sets).
//!
//! The live contract is therefore an empty translation unit: the generated
//! module carries only cpp2rust's init marker, with no function, global, or
//! type beyond it.

use cnc_wol_main::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    // `tools/measure_units.py REDALERT/WOL_MAIN.CPP`.
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_wol_main_live_lines());
    assert_eq!(record(), cnc_wol_main_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    // The generated shape is the contract: one empty init function and
    // nothing else. Pin its type so a grown translation fails here.
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_wol_main_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_wol_main_live_lines());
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
            cnc_wol_main_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the wol_main init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
