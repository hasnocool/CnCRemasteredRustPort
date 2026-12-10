//! `TIBERIANDAWN/IPX.CPP` under the shipped define set.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **4 own
//! live lines**, no `*Class` set. The shipped Tiberian Dawn build
//! leaves `NOT_FOR_WIN95` undefined, so the one live function,
//! `IPX_SPX_Installed`, is `return (IPX_Initialise());` -- it forwards
//! the IPX95 entry point's result verbatim. Every DOS body in the file
//! (all 11 `#ifdef NOT_FOR_WIN95` regions) is compiled out and preserved
//! verbatim in `cpp/extracted/ipx_td/ipx.cpp`; they are not resurrected.
//! The header vocabulary (`IPXHEADER`, `ECB`, `RMIType`) reaches the
//! translation through `ipx.h` and is re-exported.
//!
//! `IPX_Initialise` itself lives in IPX95.CPP; here it is the recorder
//! in `cpp/extracted/ipx_td/ipxstub.cpp`, translated with the unit, with
//! a harness-set result ([`set_initialise_result`]).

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{RMIType, ECB, IPXHEADER};

/// `IPX.H`'s name for the packet header struct.
pub type IPXHeaderType = IPXHEADER;
/// `IPX.H`'s name for the event control block struct.
pub type ECBType = ECB;

/// `IPX_SPX_Installed()` -- checks for installation of IPX/SPX.
/// Shipped build: forwards `IPX_Initialise()`'s result (0 = not
/// installed, 1 = IPX only, 2 = IPX and SPX).
pub fn ipx_spx_installed() -> i32 {
    unsafe { generated::IPX_SPX_Installed_7() }
}

/// Set the recorder result `IPX_Initialise()` returns.
pub fn set_initialise_result(result: i32) {
    unsafe { generated::CNC_IPX_Initialise_Set_4(result) }
}

/// Number of `IPX_Initialise()` calls the recorder has seen.
pub fn initialise_calls() -> i32 {
    unsafe { generated::CNC_IPX_Initialise_Calls_5() }
}

/// Reset the `IPX_Initialise` recorder (result 0, calls 0).
pub fn initialise_reset() {
    unsafe { generated::CNC_IPX_Initialise_Reset_6() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `IPX_SPX_Installed()`.
///
/// # Safety
/// No arguments; always callable.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipx_td_spx_installed() -> i32 {
    generated::IPX_SPX_Installed_7()
}

/// Set the recorder result `IPX_Initialise()` returns.
///
/// # Safety
/// No arguments beyond the plain integer result.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipx_td_initialise_set(result: i32) {
    generated::CNC_IPX_Initialise_Set_4(result)
}

/// Number of `IPX_Initialise()` calls the recorder has seen.
///
/// # Safety
/// No arguments; always callable.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipx_td_initialise_calls() -> i32 {
    generated::CNC_IPX_Initialise_Calls_5()
}

/// Reset the `IPX_Initialise` recorder.
///
/// # Safety
/// No arguments; always callable.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipx_td_initialise_reset() {
    generated::CNC_IPX_Initialise_Reset_6()
}
