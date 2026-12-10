//! Red Alert's ending-movie entry points — `REDALERT/ENDING.CPP`, translated.
//!
//! The unit defines `GDI_Ending` and `Nod_Ending`, and both bodies are inside
//! the shipped `#ifdef NEVER` guard. Measured with `tools/measure_units.py`:
//! 6 own live lines and an empty class set. The live translation is therefore
//! two nullary functions with no statements, no globals, and no external
//! closure.
//!
//! The measurement is the whole contract: the functions have no arguments, no
//! return value, and no observable effect. The C++ differential harness calls
//! both shipped definitions against this crate's C ABI, and the parity tests
//! pin the same empty shape on the Rust side. The guards are retained in the
//! extraction instead of being deleted, so the measured fact is visible at the
//! source.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;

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

/// `GDI_Ending`: the shipped body is compiled out by `#ifdef NEVER`.
pub fn gdi_ending() {
    unsafe {
        generated::GDI_Ending_0();
    }
}

/// `Nod_Ending`: the shipped body is compiled out by `#ifdef NEVER`.
pub fn nod_ending() {
    unsafe {
        generated::Nod_Ending_1();
    }
}

/// C ABI for the differential harness: `GDI_Ending`, empty as shipped.
#[no_mangle]
pub unsafe extern "C" fn cnc_ending_gdi_ending() {
    gdi_ending();
}

/// C ABI for the differential harness: `Nod_Ending`, empty as shipped.
#[no_mangle]
pub unsafe extern "C" fn cnc_ending_nod_ending() {
    nod_ending();
}
