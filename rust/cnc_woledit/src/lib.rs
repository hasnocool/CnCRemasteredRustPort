//! Red Alert's WOLEdit unit — `REDALERT/WOLEDIT.CPP`, translated.
//!
//! The whole unit is inside `#ifdef WOLAPI_INTEGRATION`: every
//! `WOLEditClass` method definition lives in `WOLEDIT.CPP:16-164` under
//! that guard, and `REDALERT/WOLEDIT.H` is likewise wrapped whole in
//! `#ifdef WOLAPI_INTEGRATION` (`WOLEDIT.H:16-40`), so `WOLEditClass`
//! is not declared or defined in the shipped build.
//! `WOLAPI_INTEGRATION` is never defined anywhere in the tree (only
//! `#ifdef` uses exist). Measured with
//! `tools/measure_units.py REDALERT/WOLEDIT.CPP` (both default and
//! `--defines shipped`): **0 own live lines**, class set `[]`, and both
//! the umbrella-stripped and full expansions are 0.
//!
//! The live translation is therefore an empty translation unit: no
//! function, no global, no type, and no external closure. The generated
//! module carries only cpp2rust's init marker, and this wrapper exposes
//! exactly that plus the measured live-line count the differential
//! harness compares. The dead `#ifdef WOLAPI_INTEGRATION` bodies are
//! retained in the extraction (`cpp/extracted/woledit/`) so the
//! measured fact stays visible at the source.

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

/// Measured own live lines of `REDALERT/WOLEDIT.CPP`
/// (`tools/measure_units.py REDALERT/WOLEDIT.CPP`): the whole unit is
/// inside `#ifdef WOLAPI_INTEGRATION` (`WOLEDIT.CPP:16-164`), so the
/// count is zero.
pub const MEASURED_OWN_LIVE_LINES: usize = 0;

/// The unit's whole observable record: there is no state and no live
/// function, so the record is the measured live-line count. The
/// differential harness compares it on both sides.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WoleditRecord {
    /// `tools/measure_units.py REDALERT/WOLEDIT.CPP`: 0 own live lines.
    pub live_lines: i32,
}

/// Snapshot the unit's record.
pub fn record() -> WoleditRecord {
    WoleditRecord {
        live_lines: MEASURED_OWN_LIVE_LINES as i32,
    }
}

/// Run the generated translation's init marker. The shipped unit defines
/// no global, so this is empty, exactly as generated.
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
pub unsafe extern "C" fn cnc_woledit_init_globals() {
    init_globals();
}

#[no_mangle]
pub extern "C" fn cnc_woledit_live_lines() -> i32 {
    record().live_lines
}

#[no_mangle]
pub extern "C" fn cnc_woledit_record() -> WoleditRecord {
    record()
}
