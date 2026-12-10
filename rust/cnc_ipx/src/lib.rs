//! `REDALERT/IPX.CPP` under the shipped define set.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **4 own live
//! lines**, no `*Class` set. The shipped Red Alert build defines `WIN32`,
//! so every DOS/DPMI body in the file (all 11 `#ifndef WIN32` regions --
//! "WIN32 version is in IPX95.CPP") is compiled out, and the one live
//! function, `IPX_SPX_Installed`, returns `false` before a WIN32 branch
//! whose real work sits under `#if (0)//PG`. Net shipped behaviour:
//! `IPX_SPX_Installed()` always returns 0 ("not installed"), which is what
//! `IPXManagerClass`'s constructor keys its `IPXStatus` off.
//!
//! The dead bodies are preserved verbatim in `cpp/extracted/ipx/ipx.cpp`
//! (only the `function.h` umbrella include is routed to `ipxstub.h`); they
//! are not resurrected. The header vocabulary (`IPXHEADER`, `ECB`,
//! `RMIType`) reaches the translation through `ipx.h` and is re-exported.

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
/// Shipped WIN32 build: unconditionally 0 (not installed).
pub fn ipx_spx_installed() -> i32 {
    unsafe { generated::IPX_SPX_Installed_2() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `IPX_SPX_Installed()`.
///
/// # Safety
/// No arguments; always callable.
#[no_mangle]
pub unsafe extern "C" fn cnc_ipx_spx_installed() -> i32 {
    generated::IPX_SPX_Installed_2()
}
