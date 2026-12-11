//! Red Alert's WOL main unit — `REDALERT/WOL_MAIN.CPP`, translated.
//!
//! The whole unit is inside `#ifdef WOLAPI_INTEGRATION`
//! (`WOL_MAIN.CPP:16-284`): every definition (`WOL_Main`, `ReregisterWolapiDLL`,
//! `HandleDLLFail`, ...) lives under that guard, and there is no
//! `REDALERT/WOL_MAIN.H`. `WOLAPI_INTEGRATION` is defined by neither the
//! protocol defines nor the shipped defines, so nothing in the unit is
//! declared or defined in the shipped build. Measured with
//! `tools/measure_units.py REDALERT/WOL_MAIN.CPP` under both define sets:
//! **0 own live lines**, class set `[]`, and both the umbrella-stripped and
//! full expansions are 0.
//!
//! The live translation is therefore an empty translation unit: no function,
//! no global, no type, and no external closure. The generated module carries
//! only cpp2rust's init marker, and this wrapper exposes exactly that plus
//! the measured live-line count the differential harness compares. The dead
//! `#ifdef WOLAPI_INTEGRATION` bodies are retained in the extraction
//! (`cpp/extracted/wol_main/`) so the measured fact stays visible at the
//! source.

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

/// Measured own live lines of `REDALERT/WOL_MAIN.CPP`
/// (`tools/measure_units.py REDALERT/WOL_MAIN.CPP`): the whole unit is
/// inside `#ifdef WOLAPI_INTEGRATION` (`WOL_MAIN.CPP:16-284`), so the
/// count is zero.
pub const MEASURED_OWN_LIVE_LINES: usize = 0;

/// The unit's whole observable record: there is no state and no live
/// function, so the record is the measured live-line count. The differential
/// harness compares it on both sides.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WolMainRecord {
    /// `tools/measure_units.py REDALERT/WOL_MAIN.CPP`: 0 own live lines.
    pub live_lines: i32,
}

/// Snapshot the unit's record.
pub fn record() -> WolMainRecord {
    WolMainRecord {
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
pub unsafe extern "C" fn cnc_wol_main_init_globals() {
    init_globals();
}

#[no_mangle]
pub extern "C" fn cnc_wol_main_live_lines() -> i32 {
    record().live_lines
}

#[no_mangle]
pub extern "C" fn cnc_wol_main_record() -> WolMainRecord {
    record()
}
