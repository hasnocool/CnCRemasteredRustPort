//! The `Pipe` base class from `REDALERT/PIPE.CPP` / `PIPE.H`.
//!
//! `Pipe` is the write-side twin of `Straw`: every encoder (`LCWPipe`,
//! `Base64Pipe`, `SHAPipe`, ...) derives from it, and chains are wired with
//! `Put_To`. It is migrated on its own for the same reason `Straw` is — the
//! derived filters are the part that needs the flatten-the-base work.

use std::ffi::c_void;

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

/// One link in a `Pipe` chain. `repr(C)` so a pointer to it and a pointer to
/// its `raw` member are the same address, which is what the C ABI relies on.
#[repr(C)]
pub struct Pipe {
    raw: generated::Pipe,
}

impl Pipe {
    /// A fresh, unlinked link.
    pub fn new() -> Self {
        Self {
            raw: unsafe { std::mem::zeroed() },
        }
    }

    /// Link this pipe in front of `to`, which is exactly `Pipe::Put_To`.
    pub fn put_to(&mut self, to: &mut Pipe) {
        unsafe { generated::Pipe::put_to_shim(&mut self.raw, &mut to.raw) };
    }

    /// Detach this link from the chain.
    pub fn put_off(&mut self) {
        unsafe { generated::Pipe::put_to_shim(&mut self.raw, std::ptr::null_mut()) };
    }

    /// The base `Put`: forward `slen` bytes downstream, returning how many were
    /// accepted.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe { generated::Pipe::put_shim(&mut self.raw, source) }
    }

    /// Flush the whole chain, returning how many bytes were flushed.
    pub fn flush(&mut self) -> i32 {
        unsafe { generated::Pipe::flush_shim(&mut self.raw) }
    }
}

impl Default for Pipe {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `Pipe::Put_To(this, to)`.
///
/// # Safety
/// Both handles must reference live `Pipe` objects, or `to` may be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_pipe_put_to(this: *mut Pipe, to: *mut Pipe) {
    unsafe {
        let raw = to as *mut generated::Pipe;
        generated::Pipe::put_to_shim(&mut (*this).raw, raw);
    }
}

/// `Pipe::Put(this, buffer, slen)`.
///
/// # Safety
/// `this` must be live and `buffer` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_pipe_put(this: *mut Pipe, buffer: *const c_void, slen: i32) -> i32 {
    unsafe {
        generated::Pipe::put_shim(
            &mut (*this).raw,
            std::slice::from_raw_parts(buffer.cast::<u8>(), slen as usize),
        )
    }
}

/// `Pipe::Flush(this)`.
///
/// # Safety
/// `this` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pipe_flush(this: *mut Pipe) -> i32 {
    unsafe { generated::Pipe::flush_shim(&mut (*this).raw) }
}
