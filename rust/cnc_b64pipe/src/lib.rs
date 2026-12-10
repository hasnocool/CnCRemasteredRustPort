//! `Base64Pipe` from `REDALERT/B64PIPE.CPP` / `B64PIPE.H`.
//!
//! The write-side sibling of `Base64Straw`: a `Pipe` filter that converts the
//! data written through it to or from Base64. `Put` stages the plain bytes and
//! emits whole converted blocks downstream, and `Flush` drains whatever is
//! left in the staging buffer.
//!
//! The closure is three translation units (`b64pipe.cpp`, `base64.cpp`,
//! `pipe.cpp`).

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

/// Which direction the filter converts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeControl {
    Encode,
    Decode,
}

/// A Base64-converting pipe segment.
pub struct Base64Pipe {
    raw: generated::Base64Pipe,
}

impl Base64Pipe {
    /// Create a segment with the given direction.
    pub fn new(control: CodeControl) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            let value = match control {
                CodeControl::Encode => generated::Base64Pipe_CodeControl_ENCODE,
                CodeControl::Decode => generated::Base64Pipe_CodeControl_DECODE,
            };
            generated::Base64Pipe::construct(&mut raw, value);
        }
        Self { raw }
    }

    /// Link this segment in front of `to` (`Pipe::Put_To`).
    pub fn put_to(&mut self, to: &mut Base64Pipe) {
        unsafe {
            generated::Base64Pipe::put_shim_link(
                &mut self.raw,
                &mut to.raw as *mut generated::Base64Pipe,
            );
        }
    }

    /// Detach this segment from the chain.
    pub fn put_off(&mut self) {
        unsafe {
            generated::Base64Pipe::put_shim_link(&mut self.raw, std::ptr::null_mut());
        }
    }

    /// Write `source` through the chain, converting it. Returns how many bytes
    /// were accepted.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::Base64Pipe::Put_shim(
                &mut self.raw,
                source.as_ptr().cast(),
                source.len() as i32,
            )
        }
    }

    /// Drain the staging buffer and forward everything still pending.
    /// Returns how many bytes were flushed.
    pub fn flush(&mut self) -> i32 {
        unsafe { generated::Base64Pipe::Flush_shim(&mut self.raw) }
    }
}

impl Default for Base64Pipe {
    fn default() -> Self {
        Self::new(CodeControl::Encode)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_b64pipe_create_encode() -> *mut Base64Pipe {
    Box::into_raw(Box::new(Base64Pipe::new(CodeControl::Encode)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_b64pipe_create_decode() -> *mut Base64Pipe {
    Box::into_raw(Box::new(Base64Pipe::new(CodeControl::Decode)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_b64pipe_destroy(handle: *mut Base64Pipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Base64Pipe::Put`.
///
/// # Safety
/// `handle` must be live and `source` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_b64pipe_put(
    handle: *mut Base64Pipe,
    source: *const c_void,
    slen: i32,
) -> i32 {
    match handle.as_mut() {
        Some(p) => {
            let bytes = std::slice::from_raw_parts(source.cast::<u8>(), slen as usize);
            p.put(bytes)
        }
        None => 0,
    }
}

/// `Base64Pipe::Flush`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_b64pipe_flush(handle: *mut Base64Pipe) -> i32 {
    match handle.as_mut() {
        Some(p) => p.flush(),
        None => 0,
    }
}

/// Link this segment in front of `next` (`Pipe::Put_To`).
///
/// # Safety
/// Both handles must be live `Base64Pipe` pointers, or `next` may be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_b64pipe_put_to(this: *mut Base64Pipe, next: *mut Base64Pipe) {
    if let Some(p) = this.as_mut() {
        if next.is_null() {
            p.put_off();
        } else {
            p.put_to(&mut *next);
        }
    }
}

/// Detach this segment from the chain.
///
/// # Safety
/// `this` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_b64pipe_put_off(this: *mut Base64Pipe) {
    if let Some(p) = this.as_mut() {
        p.put_off();
    }
}
