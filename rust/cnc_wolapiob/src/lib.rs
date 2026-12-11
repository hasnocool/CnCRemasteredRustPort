//! Red Alert's wolapiob unit — `REDALERT/WOLAPIOB.CPP`, translated.
//!
//! The whole body is inside `#ifdef WOLAPI_INTEGRATION`
//! (`WOLAPIOB.CPP:16-3432`), and `REDALERT/WOLAPIOB.H` carries the matching
//! guard (line 16). `WOLAPI_INTEGRATION` is not part of the shipped
//! defines, so none of the `WolapiObject` methods /
//! `HostNameFromGameChannelName` ever reaches the shipped binary. Measured
//! with `tools/measure_units.py REDALERT/WOLAPIOB.CPP`: **0 own live lines**, class
//! set `[]`, and both the umbrella-stripped and full expansions are 0.
//!
//! The live translation is therefore an empty translation unit: no function,
//! no global, no type, and no external closure. The generated module carries
//! only cpp2rust's init marker, and this wrapper exposes exactly that plus
//! the measured live-line count the differential harness compares. The dead
//! guarded bodies are retained in the extraction (`cpp/extracted/wolapiob/`)
//! so the measured fact stays visible at the source.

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

/// Measured own live lines of `REDALERT/WOLAPIOB.CPP`
/// (`tools/measure_units.py REDALERT/WOLAPIOB.CPP`): the whole body is inside
/// `#ifdef WOLAPI_INTEGRATION` (`WOLAPIOB.CPP:16-3432`), so the count is zero.
pub const MEASURED_OWN_LIVE_LINES: usize = 0;

/// The unit's whole observable record: there is no state and no live
/// function, so the record is the measured live-line count. The differential
/// harness compares it on both sides.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WolapiobRecord {
    /// `tools/measure_units.py REDALERT/WOLAPIOB.CPP`: 0 own live lines.
    pub live_lines: i32,
}

/// Snapshot the unit's record.
pub fn record() -> WolapiobRecord {
    WolapiobRecord {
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

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// The generated init marker touches no state.
#[no_mangle]
pub unsafe extern "C" fn cnc_wolapiob_init_globals() {
    init_globals();
}

#[no_mangle]
pub extern "C" fn cnc_wolapiob_live_lines() -> i32 {
    record().live_lines
}

#[no_mangle]
pub extern "C" fn cnc_wolapiob_record() -> WolapiobRecord {
    record()
}
