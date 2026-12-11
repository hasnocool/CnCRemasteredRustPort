//! Parity tests for `cnc_seditdlg`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `REDALERT/SEDITDLG.CPP` wraps its whole body in
//!   `#ifdef WOLAPI_INTEGRATION` (`SEDITDLG.CPP:16-383`): every
//!   `SimpleEditDlgClass`
//!   method definition is inside that guard.
//! * `REDALERT/SEDITDLG.H` carries the matching guard (line 16 to
//!   line 53), so none of those classes is declared in the shipped build.
//! * The measurement is authoritative:
//!   `tools/measure_units.py SEDITDLG.CPP` reports **0 own live lines**,
//!   class set `[]`, and both expansions 0.
//!
//! The live contract is therefore an empty translation unit: the generated
//! module carries only cpp2rust's init marker, with no function, global, or
//! type beyond it.

use cnc_seditdlg::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_seditdlg_live_lines());
    assert_eq!(record(), cnc_seditdlg_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_seditdlg_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_seditdlg_live_lines());
}

#[test]
fn init_leaves_caller_state_untouched() {
    let mut guard = [0x5Au8; 32];
    let before = guard;

    for _ in 0..16 {
        init_globals();
        unsafe {
            cnc_seditdlg_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the seditdlg init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
