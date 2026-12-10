//! `CRCStraw` from `REDALERT/CRCSTRAW.CPP` / `CRCSTRAW.H`.
//!
//! The first of the pipe family to be migrated as a crate. `CRCStraw` is a
//! `Straw` filter that accumulates a CRC over the data it passes through: `Get`
//! forwards the request downstream and feeds the result to a `CRCEngine`, and
//! `Result` returns the accumulated value.
//!
//! The closure is three translation units (`crcstraw.cpp`, `crc.cpp`,
//! `straw.cpp`), because `Straw::Get_From` and `CRCEngine::operator()` are
//! defined in their own `.cpp` files and only declared in headers.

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

/// A CRC-accumulating straw segment.
pub struct CrcStraw {
    raw: generated::CRCStraw,
}

impl CrcStraw {
    /// Create an unlinked segment.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        // The dispatch tag has to be installed explicitly: cpp2rust emits no
        // `construct` for CRCStraw (its only C++ constructor is the default
        // one), and an all-zero segment would dispatch to the base `Straw`.
        unsafe {
            generated::CRCStraw::set_kind_shim(&mut raw);
        }
        Self { raw }
    }

    /// Link this segment in front of `next` (`Straw::Get_From`).
    pub fn get_from(&mut self, next: &mut CrcStraw) {
        unsafe {
            generated::CRCStraw::get_from_shim(&mut self.raw, &mut next.raw as *mut _);
        }
    }

    /// Detach this segment from the chain.
    pub fn get_off(&mut self) {
        unsafe {
            generated::CRCStraw::get_from_shim(&mut self.raw, std::ptr::null_mut());
        }
    }

    /// Fetch `slen` bytes through the chain and accumulate a CRC over them.
    /// Returns how many bytes were actually fetched.
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        unsafe {
            generated::CRCStraw::Get_shim(
                &mut self.raw,
                dest.as_mut_ptr().cast(),
                dest.len() as i32,
            )
        }
    }

    /// The CRC of everything passed through so far.
    pub fn result(&self) -> u32 {
        unsafe { generated::CRCStraw::result_shim(&self.raw) as u32 }
    }
}

impl Default for CrcStraw {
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
pub unsafe extern "C" fn cnc_crcstraw_create() -> *mut CrcStraw {
    Box::into_raw(Box::new(CrcStraw::new()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_crcstraw_destroy(handle: *mut CrcStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `CRCStraw::Get`.
///
/// # Safety
/// `handle` must be live and `buffer` writable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_crcstraw_get(
    handle: *mut CrcStraw,
    buffer: *mut c_void,
    slen: i32,
) -> i32 {
    match handle.as_mut() {
        Some(s) => {
            let bytes = std::slice::from_raw_parts_mut(buffer.cast::<u8>(), slen as usize);
            s.get(bytes)
        }
        None => 0,
    }
}

/// `CRCStraw::Result`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_crcstraw_result(handle: *const CrcStraw) -> i32 {
    handle.as_ref().map_or(0, |s| s.result() as i32)
}

/// Link this segment in front of `next` (`Straw::Get_From`).
///
/// # Safety
/// Both handles must be live `CrcStraw` pointers, or `next` may be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_crcstraw_get_from(this: *mut CrcStraw, next: *mut CrcStraw) {
    if let Some(s) = this.as_mut() {
        s.get_from(&mut *next.cast());
    }
}

/// Detach this segment from the chain.
///
/// # Safety
/// `this` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_crcstraw_get_off(this: *mut CrcStraw) {
    if let Some(s) = this.as_mut() {
        s.get_off();
    }
}
