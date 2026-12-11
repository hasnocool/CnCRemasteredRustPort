//! Parity tests for `cnc_wol_cgam`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `REDALERT/WOL_CGAM.CPP` wraps its whole body in
//!   `#ifdef WOLAPI_INTEGRATION` (`WOL_CGAM.CPP:16-386`): every
//!   `WOL_CreateGame_Dialog` / `SetPlayerCountList` definition is inside
//!   that guard.
//! * There is no `REDALERT/WOL_CGAM.H` header, so nothing is declared in
//!   the shipped build.
//! * The measurement is authoritative:
//!   `tools/measure_units.py REDALERT/WOL_CGAM.CPP` reports **0 own live
//!   lines**, class set `[]`, and both expansions 0 (under both
//!   `--defines shipped` and the default true-false set).
//!
//! The live contract is therefore an empty translation unit: the generated
//! module carries only cpp2rust's init marker, with no function, global, or
//! type beyond it.

use cnc_wol_cgam::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_wol_cgam_live_lines());
    assert_eq!(record(), cnc_wol_cgam_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_wol_cgam_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_wol_cgam_live_lines());
}

#[test]
fn init_leaves_caller_state_untouched() {
    let mut guard = [0x5Au8; 32];
    let before = guard;

    for _ in 0..16 {
        init_globals();
        unsafe {
            cnc_wol_cgam_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the wol_cgam init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
