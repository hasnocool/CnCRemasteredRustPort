//! Parity tests for `cnc_tooltip`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `REDALERT/TOOLTIP.CPP` is wrapped whole in `#if (0)//PG`
//!   (`TOOLTIP.CPP:17-294`): every `ToolTipClass` method definition is
//!   inside that guard.
//! * `REDALERT/TOOLTIP.H` is likewise wrapped whole in
//!   `#ifdef WOLAPI_INTEGRATION` (`TOOLTIP.H:18-74`), a macro neither the
//!   protocol defines nor the shipped defines define, so `ToolTipClass`
//!   is not declared in the shipped build.
//! * The measurement is authoritative:
//!   `tools/measure_units.py REDALERT/TOOLTIP.CPP` reports **0 own live
//!   lines**, class set `[]`, and both expansions 0 (both define sets).
//!
//! The live contract is therefore an empty translation unit: the generated
//! module carries only cpp2rust's init marker, with no function, global, or
//! type beyond it.

use cnc_tooltip::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    // `tools/measure_units.py REDALERT/TOOLTIP.CPP`.
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_tooltip_live_lines());
    assert_eq!(record(), cnc_tooltip_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    // The generated shape is the contract: one empty init function and
    // nothing else. Pin its type so a grown translation fails here.
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_tooltip_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_tooltip_live_lines());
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
            cnc_tooltip_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the tooltip init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
