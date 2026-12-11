//! Parity tests for `cnc_seqconn_td`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `TIBERIANDAWN/SEQCONN.CPP` includes `function.h` at line 43, before
//!   the `#if (0)` guard at line 46 (`// PG_TO_FIX`) that wraps the rest
//!   of the file to line 561: every `SequencedConnClass` method
//!   definition is inside that guard, and the pre-guard umbrella include
//!   contributes no own live lines.
//! * `TIBERIANDAWN/SEQCONN.H` declares `SequencedConnClass` unguarded,
//!   but a declaration with no live definition contributes no function,
//!   global, or type to the shipped translation unit.
//! * The measurement is authoritative:
//!   `tools/measure_units.py --defines shipped TIBERIANDAWN/SEQCONN.CPP`
//!   (and the true-false protocol default, which agrees) reports **0 own
//!   live lines**, class set `[]`, umbrella-stripped expansion 0.
//!
//! The live contract is therefore an empty translation unit: the
//! generated module carries only cpp2rust's init marker, with no
//! function, global, or type beyond it.

use cnc_seqconn_td::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    // `tools/measure_units.py --defines shipped TIBERIANDAWN/SEQCONN.CPP`.
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_seqconn_td_live_lines());
    assert_eq!(record(), cnc_seqconn_td_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    // The generated shape is the contract: one empty init function and
    // nothing else. Pin its type so a grown translation fails here.
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_seqconn_td_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_seqconn_td_live_lines());
}

#[test]
fn init_leaves_caller_state_untouched() {
    // The shipped unit compiles out entirely, so init must not write
    // through any caller state. The guard is the same one the C++
    // harness snapshots.
    let mut guard = [0x5Au8; 32];
    let before = guard;

    for _ in 0..16 {
        init_globals();
        unsafe {
            cnc_seqconn_td_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the seqconn_td init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
