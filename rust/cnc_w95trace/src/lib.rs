//! `OutputDebugStringW95` -- `REDALERT/W95TRACE.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **3 own
//! live lines**. The whole implementation sits under `#if 0`
//! (`W95TRACE.CPP:29-125` -- the DBWIN shared-memory trace), so the
//! only live code is the empty variadic signature
//! (`W95TRACE.CPP:28-30,126`). The translation keeps that shape: the
//! generated body is empty and touches nothing, whatever the format
//! string or variadic arguments are.
//!
//! **The closure** (`cpp/extracted/w95trace/w95tracestub.h`) is just
//! `LPCTSTR` (the repo windows.h shim does not spell it); `<process.h>`
//! resolves to the empty stub in `cpp/measure_stubs/`. The pre-pass
//! never lifts the `#if 0` guard.
//!
//! cpp2rust lowers the C variadic tail to a boxed `VaArg` slice the
//! empty body ignores; the C ABI entry below takes the format pointer
//! only, which is ABI-compatible for the extra arguments on the
//! harness platform (they are passed and ignored, as the shipped
//! empty body ignores them).
//!
//! **Macro aliases excluded.** `W95TRACE.H:30-47` defines `TRACE`,
//! `TRACE0`-`TRACE3` and `OutputDebugString` as preprocessor aliases
//! for `OutputDebugStringW95`. They are compile-time aliases to the
//! same no-op function, so Rust has no macro counterparts for them;
//! callers use `output_debug_string_w95` (or the C ABI entry below)
//! directly. No behaviour change.
//!
//! **Win32 width adaptations.** Inventory of `src/`: the only
//! 64-bit integers are `VaArg::Int(i64)` / `VaArg::UInt(u64)` in
//! `generated.rs`, inserted by `tools/patch_w95trace_output.py` as
//! cpp2rust's synthetic variadic carrier. They are not Win32
//! `long`/`unsigned long`/`DWORD`-origin (the sole named parameter
//! is `LPCTSTR`, lowered to `*const c_char`), and are deliberately
//! kept 64-bit so the variadic tail can carry 64-bit values; the
//! shipped body is `#if 0`, so no variant is ever constructed or
//! read. No other `i64`/`u64` occurs in `src/`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

use std::ffi::c_char;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// `OutputDebugStringW95` (`W95TRACE.CPP:28-30`): the shipped body is
/// `#if 0`, so this is a no-op for every argument list.
pub fn output_debug_string_w95(fmt: *const c_char) {
    init();
    unsafe { generated::OutputDebugStringW95_0(fmt, Box::new([])) }
}

// --- C ABI for the differential harness ------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_w95trace_output_debug_string_w95(fmt: *const c_char) {
    output_debug_string_w95(fmt)
}
