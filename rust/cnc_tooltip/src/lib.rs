//! Red Alert's tooltip unit — `REDALERT/TOOLTIP.CPP`, translated.
//!
//! The whole unit is inside `#if (0)//PG` (`TOOLTIP.CPP:17-294`): every
//! `ToolTipClass` method definition lives under that guard, and
//! `REDALERT/TOOLTIP.H` is likewise wrapped whole in
//! `#ifdef WOLAPI_INTEGRATION` (`TOOLTIP.H:18-74`), a macro neither the
//! protocol defines nor the shipped defines define, so `ToolTipClass` is
//! not declared in the shipped build. Measured with
//! `tools/measure_units.py REDALERT/TOOLTIP.CPP` under both define sets:
//! **0 own live lines**, class set `[]`, and both the umbrella-stripped and
//! full expansions are 0.
//!
//! The live translation is therefore an empty translation unit: no function,
//! no global, no type, and no external closure. The generated module carries
//! only cpp2rust's init marker, and this wrapper exposes exactly that plus
//! the measured live-line count the differential harness compares. The dead
//! `#if (0)` bodies are retained in the extraction
//! (`cpp/extracted/tooltip/`) so the measured fact stays visible at the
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

/// Measured own live lines of `REDALERT/TOOLTIP.CPP`
/// (`tools/measure_units.py REDALERT/TOOLTIP.CPP`): the whole unit is inside
/// `#if (0)//PG` (`TOOLTIP.CPP:17-294`), so the count is zero.
pub const MEASURED_OWN_LIVE_LINES: usize = 0;

/// The unit's whole observable record: there is no state and no live
/// function, so the record is the measured live-line count. The differential
/// harness compares it on both sides.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TooltipRecord {
    /// `tools/measure_units.py REDALERT/TOOLTIP.CPP`: 0 own live lines.
    pub live_lines: i32,
}

/// Snapshot the unit's record.
pub fn record() -> TooltipRecord {
    TooltipRecord {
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
pub unsafe extern "C" fn cnc_tooltip_init_globals() {
    init_globals();
}

#[no_mangle]
pub extern "C" fn cnc_tooltip_live_lines() -> i32 {
    record().live_lines
}

#[no_mangle]
pub extern "C" fn cnc_tooltip_record() -> TooltipRecord {
    record()
}
