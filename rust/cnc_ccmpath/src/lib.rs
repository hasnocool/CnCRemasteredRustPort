//! The Red Alert multiplayer-path unit, translated from `REDALERT/CCMPATH.CPP`.
//!
//! The shipped build pins `MPATH` to 0 (`REDALERT/DEFINES.H:179` -- "Define
//! this to 1 to enable MPath-specific code"), so the whole `#if(MPATH)` unit
//! compiles out and what is left is exactly the four `#else` fallback bodies
//! (measured: 16 own live lines, class set `[]`):
//!
//! * `Init_MPATH` -- `return (1);` (`CCMPATH.CPP:53-93`, `#else` at `:89-91`)
//! * `Shutdown_MPATH` -- empty (`CCMPATH.CPP:111-138`; the whole body is
//!   inside `#if(MPATH)` and ends at `:137`)
//! * `Connect_MPATH` -- `return;` (`CCMPATH.CPP:156-326`, `#else` at
//!   `:322-324`)
//! * `Destroy_MPATH_Connection(id, error)` -- `id = id; error = error;`
//!   (`CCMPATH.CPP:345-415`, `#else` at `:410-414`; both parameters are by
//!   value, so the caller's copies cannot change)
//!
//! The declarations are `REDALERT/FUNCTION.H:783-786`. There is no state, no
//! vtable and no object model anywhere in the live unit, so the wrapper is
//! typed entry points over the four fallbacks and nothing more.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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
mod generated {
    include!("generated.rs");
}

pub use generated::*;

/// `Init_MPATH()`: the shipped fallback answers 1, every time
/// (`CCMPATH.CPP:89-91`).
pub fn init_mpath() -> i32 {
    unsafe { generated::Init_MPATH_0() }
}

/// `Shutdown_MPATH()`: the shipped fallback is empty (`CCMPATH.CPP:137`).
pub fn shutdown_mpath() {
    unsafe { generated::Shutdown_MPATH_1() }
}

/// `Connect_MPATH()`: the shipped fallback returns immediately
/// (`CCMPATH.CPP:322-324`).
pub fn connect_mpath() {
    unsafe { generated::Connect_MPATH_2() }
}

/// `Destroy_MPATH_Connection(id, error)`: the shipped fallback self-assigns
/// both by-value parameters, so the caller's copies cannot change
/// (`CCMPATH.CPP:410-414`).
pub fn destroy_mpath_connection(id: i32, error: i32) {
    unsafe { generated::Destroy_MPATH_Connection_3(id, error) }
}

/// The unit's whole observable record: there is no state, so the record is
/// the shipped `MPATH` macro and the four fallbacks' one observable answer.
/// The differential harness compares it on both sides.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CcmpathRecord {
    /// `REDALERT/DEFINES.H:179`: the shipped macro the unit compiles under.
    pub mpath: i32,
    /// `Init_MPATH()`'s shipped answer (`CCMPATH.CPP:89-91`).
    pub init_answer: i32,
}

/// Snapshot the unit's record. `MPATH` is the shipped 0 and `Init_MPATH`
/// answers what the fallback returns, 1.
pub fn record() -> CcmpathRecord {
    CcmpathRecord {
        mpath: 0,
        init_answer: init_mpath(),
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_ccmpath_init() -> i32 {
    init_mpath()
}

#[no_mangle]
pub extern "C" fn cnc_ccmpath_shutdown() {
    shutdown_mpath()
}

#[no_mangle]
pub extern "C" fn cnc_ccmpath_connect() {
    connect_mpath()
}

/// # Safety
/// `id`/`error` are by-value parameters the shipped fallback cannot change.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccmpath_destroy_connection(id: i32, error: i32) {
    destroy_mpath_connection(id, error)
}

#[no_mangle]
pub extern "C" fn cnc_ccmpath_record() -> CcmpathRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_ccmpath_mpath_macro() -> i32 {
    0
}
