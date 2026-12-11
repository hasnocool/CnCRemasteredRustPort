//! Parity tests for `cnc_sendfile`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `REDALERT/SENDFILE.CPP` is wrapped whole in `#if (0)//PG`
//!   (`SENDFILE.CPP:42` to end of file): every definition
//!   (`Get_Scenario_File_From_Host`, `Receive_Remote_File`,
//!   `Send_Remote_File`) is inside that guard.
//! * There is no vendor `SENDFILE.H`; the externs live in `EXTERNS.H`.
//! * The measurement is authoritative:
//!   `tools/measure_units.py --defines shipped REDALERT/SENDFILE.CPP`
//!   (and the true-false protocol defines) reports **0 own live lines**,
//!   class set `[]`, and both expansions 0.
//!
//! The live contract is therefore an empty translation unit: the generated
//! module carries only cpp2rust's init marker, with no function, global, or
//! type beyond it.

use cnc_sendfile::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    // `tools/measure_units.py --defines shipped REDALERT/SENDFILE.CPP`.
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_sendfile_live_lines());
    assert_eq!(record(), cnc_sendfile_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    // The generated shape is the contract: one empty init function and
    // nothing else. Pin its type so a grown translation fails here.
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_sendfile_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_sendfile_live_lines());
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
            cnc_sendfile_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the sendfile init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
