//! `CRCPipe` from `REDALERT/CRCPIPE.CPP` / `CRCPIPE.H`.
//!
//! The write-side sibling of `crc_crcstraw`: a `Pipe` filter that accumulates a
//! CRC over the data written through it. `Put` feeds the data to a `CRCEngine`
//! and then forwards it downstream, and `Result` returns the accumulated value.
//!
//! The closure is three translation units (`crcpipe.cpp`, `crc.cpp`,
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

/// A CRC-accumulating pipe segment.
pub struct CrcPipe {
    raw: generated::CRCPipe,
}

impl CrcPipe {
    /// Create an unlinked segment.
    pub fn new() -> Self {
        Self {
            raw: unsafe { std::mem::zeroed() },
        }
    }

    /// Link this segment in front of `to` (`Pipe::Put_To`).
    pub fn put_to(&mut self, to: &mut CrcPipe) {
        unsafe {
            generated::CRCPipe::put_from_shim(
                &mut self.raw,
                &mut to.raw as *mut generated::CRCPipe,
            );
        }
    }

    /// Detach this segment from the chain.
    pub fn put_off(&mut self) {
        unsafe {
            generated::CRCPipe::put_from_shim(&mut self.raw, std::ptr::null_mut());
        }
    }

    /// Write `source` through the chain, accumulating a CRC. Returns how many
    /// bytes were accepted.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::CRCPipe::put_shim(&mut self.raw, source.as_ptr().cast(), source.len() as i32)
        }
    }

    /// The CRC of everything written so far.
    pub fn result(&self) -> u32 {
        unsafe { generated::CRCPipe::result_shim(&self.raw) as u32 }
    }
}

impl Default for CrcPipe {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_crcpipe_create() -> *mut CrcPipe {
    Box::into_raw(Box::new(CrcPipe::new()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_crcpipe_destroy(handle: *mut CrcPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `CRCPipe::Put`.
///
/// # Safety
/// `handle` must be live and `source` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_crcpipe_put(
    handle: *mut CrcPipe,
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

/// `CRCPipe::Result`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_crcpipe_result(handle: *const CrcPipe) -> i32 {
    handle.as_ref().map_or(0, |p| p.result() as i32)
}
