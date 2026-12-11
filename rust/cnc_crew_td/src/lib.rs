//! Tiberian Dawn's crew unit — `TIBERIANDAWN/CREW.CPP`, translated.
//!
//! `TIBERIANDAWN/CREW.CPP` (35 lines) contains no code at all: license and
//! file-header comments plus a single `#include "function.h"` at line 35.
//! Measured decisively with
//! `tools/measure_units.py --defines shipped TIBERIANDAWN/CREW.CPP`:
//! **0 own live lines**, classes `[]`, umbrella-stripped expansion 0
//! (full umbrella expansion 12508 lines, none of them its own).
//!
//! The live translation of the unit is therefore an empty translation
//! unit: no function, no global, no type, and no external closure of its
//! own. The generated module carries only cpp2rust's init marker, and
//! this wrapper exposes exactly that plus the measured live-line count
//! the differential harness compares.
//!
//! `TIBERIANDAWN/CREW.H` does define `CrewClass` inline (`Kills` counter,
//! `Made_A_Kill`). That header is included by other units, and
//! `CrewClass` is generated inside those crates. The wrapper below
//! mirrors the header inline verbatim (`CrewClass` layout and
//! `Made_A_Kill` semantics) so the harness can compare it against the
//! C++ header; it is not part of the generated translation of
//! `CREW.CPP`, which has no live lines to translate. Unlike the Red
//! Alert header, the TD header has no `NoInitClass` constructor.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
pub mod generated {
    include!("generated.rs");
}

pub use generated::*;

/// Measured own live lines of `TIBERIANDAWN/CREW.CPP`
/// (`tools/measure_units.py --defines shipped TIBERIANDAWN/CREW.CPP`): the
/// file is comments plus one `#include "function.h"`, so the count is 0.
pub const MEASURED_OWN_LIVE_LINES: usize = 0;

/// The unit's whole observable record: there is no state and no live
/// function, so the record is the measured live-line count. The differential
/// harness compares it on both sides.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CrewRecord {
    /// `tools/measure_units.py --defines shipped TIBERIANDAWN/CREW.CPP`: 0.
    pub live_lines: i32,
}

/// Snapshot the unit's record.
pub fn record() -> CrewRecord {
    CrewRecord {
        live_lines: MEASURED_OWN_LIVE_LINES as i32,
    }
}

/// Run the generated translation's init marker. The shipped unit defines no
/// global, so this is empty, exactly as generated.
pub fn init_globals() {
    unsafe {
        generated::__cpp2rust_init_globals();
    }
}

/// `TIBERIANDAWN/CREW.H`'s `CrewClass`, mirrored from the header inline:
/// one `unsigned short Kills`, default-constructed to 0.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CrewClass {
    pub Kills: u16,
}

impl CrewClass {
    pub fn new() -> Self {
        CrewClass { Kills: 0 }
    }

    /// `CREW.H`: `Kills++; return (Kills);` — `unsigned short` wraps
    /// modulo 65536, and the wrapped value is returned as `int`.
    pub fn made_a_kill(&mut self) -> i32 {
        self.Kills = self.Kills.wrapping_add(1);
        self.Kills as i32
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// The generated init marker touches no state.
#[no_mangle]
pub unsafe extern "C" fn cnc_crew_td_init_globals() {
    init_globals();
}

#[no_mangle]
pub extern "C" fn cnc_crew_td_live_lines() -> i32 {
    record().live_lines
}

#[no_mangle]
pub extern "C" fn cnc_crew_td_record() -> CrewRecord {
    record()
}

/// `CREW.H`'s `Made_A_Kill` applied to a raw `Kills` field.
///
/// # Safety
/// `kills` must point to a valid `u16` (the `Kills` field of a
/// `CrewClass` on the C++ side).
#[no_mangle]
pub unsafe extern "C" fn cnc_crew_td_made_a_kill(kills: *mut u16) -> i32 {
    let kills = unsafe { &mut *kills };
    *kills = kills.wrapping_add(1);
    *kills as i32
}
