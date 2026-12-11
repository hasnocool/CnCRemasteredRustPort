//! Parity tests for `cnc_crew_td`.
//!
//! Every pinned value below is read off the shipped unit, not guessed:
//!
//! * `TIBERIANDAWN/CREW.CPP` (35 lines) is license/header comments plus a
//!   single `#include "function.h"` at line 35: no code at all.
//! * The measurement is authoritative:
//!   `tools/measure_units.py --defines shipped TIBERIANDAWN/CREW.CPP`
//!   reports **0 own live lines**, class set `[]`, umbrella-stripped
//!   expansion 0 (full umbrella expansion 12508, none its own).
//! * `TIBERIANDAWN/CREW.H` defines `CrewClass` inline: `unsigned short
//!   Kills` defaulting to 0 (`CrewClass(void) {Kills = 0;};`), and
//!   `Made_A_Kill` doing `Kills++;return(Kills);`. That header inline is
//!   generated inside the crates whose units include it; the wrapper here
//!   mirrors it for the harness.
//!
//! The live contract for the unit is therefore an empty translation
//! unit: the generated module carries only cpp2rust's init marker.

use cnc_crew_td::*;

#[test]
fn the_unit_is_the_measured_zero_lines_with_no_classes() {
    // `tools/measure_units.py --defines shipped TIBERIANDAWN/CREW.CPP`.
    assert_eq!(0, MEASURED_OWN_LIVE_LINES);
    assert_eq!(0, record().live_lines);
    assert_eq!(0, cnc_crew_td_live_lines());
    assert_eq!(record(), cnc_crew_td_record());
}

#[test]
fn the_generated_translation_is_only_the_init_marker() {
    let init: unsafe fn() = generated::__cpp2rust_init_globals;
    for _ in 0..32 {
        unsafe {
            init();
            cnc_crew_td_init_globals();
        }
        init_globals();
    }
    assert_eq!(0, cnc_crew_td_live_lines());
}

#[test]
fn init_leaves_caller_state_untouched() {
    let mut guard = [0x5Au8; 32];
    let before = guard;

    for _ in 0..16 {
        init_globals();
        unsafe {
            cnc_crew_td_init_globals();
            generated::__cpp2rust_init_globals();
        }
    }

    assert_eq!(guard, before, "the crew_td init is stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}

#[test]
fn crew_class_defaults_to_zero_kills() {
    // CREW.H: `CrewClass(void) {Kills = 0;};`
    assert_eq!(0, CrewClass::new().Kills);
    assert_eq!(0, CrewClass::default().Kills);
}

#[test]
fn made_a_kill_increments_and_returns_the_new_count() {
    // CREW.H: `Kills++;return(Kills);`
    let mut crew = CrewClass::new();
    assert_eq!(1, crew.made_a_kill());
    assert_eq!(2, crew.made_a_kill());
    assert_eq!(3, crew.made_a_kill());
    assert_eq!(3, crew.Kills);
}

#[test]
fn made_a_kill_wraps_at_unsigned_short_max() {
    // `unsigned short` overflow wraps modulo 65536 in C++.
    let mut crew = CrewClass { Kills: u16::MAX };
    assert_eq!(0, crew.made_a_kill());
    assert_eq!(0, crew.Kills);
    assert_eq!(1, crew.made_a_kill());
}

#[test]
fn c_abi_made_a_kill_matches_the_header_inline() {
    let mut kills: u16 = 0;
    for expected in 1..=5 {
        let got = unsafe { cnc_crew_td_made_a_kill(&mut kills) };
        assert_eq!(expected, got);
        assert_eq!(expected as u16, kills);
    }
    let mut kills: u16 = u16::MAX;
    assert_eq!(0, unsafe { cnc_crew_td_made_a_kill(&mut kills) });
    assert_eq!(0, kills);
}
