//! `Base64Straw` from `REDALERT/B64STRAW.CPP` / `B64STRAW.H`.
//!
//! A `Straw` filter that converts the data stream to or from Base64. `Get`
//! pulls a source block through the chain, runs it through the Base64 codec,
//! and hands the converted bytes to the request buffer.
//!
//! The closure is three translation units (`b64straw.cpp`, `base64.cpp`,
//! `straw.cpp`).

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

/// A Base64-converting straw segment.
pub struct Base64Straw {
    raw: generated::Base64Straw,
}

impl Base64Straw {
    /// Create a segment with the given direction.
    pub fn new(control: CodeControl) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            let value = match control {
                CodeControl::Encode => 0,
                CodeControl::Decode => 1,
            };
            generated::Base64Straw::construct(&mut raw, value);
        }
        Self { raw }
    }

    /// Link this segment in front of `next` (`Straw::Get_From`).
    pub fn get_from(&mut self, next: &mut Base64Straw) {
        unsafe {
            generated::Base64Straw::get_from_shim(&mut self.raw, &mut next.raw as *mut _);
        }
    }

    /// Detach this segment from the chain.
    pub fn get_off(&mut self) {
        unsafe {
            generated::Base64Straw::get_from_shim(&mut self.raw, std::ptr::null_mut());
        }
    }

    /// Fetch `slen` bytes through the chain and convert them. Returns how many
    /// bytes were actually produced.
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        unsafe {
            generated::Base64Straw::get_shim(
                &mut self.raw,
                dest.as_mut_ptr().cast(),
                dest.len() as i32,
            )
        }
    }
}

impl Default for Base64Straw {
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
pub unsafe extern "C" fn cnc_b64straw_create_encode() -> *mut Base64Straw {
    Box::into_raw(Box::new(Base64Straw::new(CodeControl::Encode)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_b64straw_create_decode() -> *mut Base64Straw {
    Box::into_raw(Box::new(Base64Straw::new(CodeControl::Decode)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_b64straw_destroy(handle: *mut Base64Straw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Base64Straw::Get`.
///
/// # Safety
/// `handle` must be live and `buffer` writable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_b64straw_get(
    handle: *mut Base64Straw,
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

/// Link this segment in front of `next` (`Straw::Get_From`).
///
/// # Safety
/// Both handles must be live `Base64Straw` pointers, or `next` may be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_b64straw_get_from(this: *mut Base64Straw, next: *mut Base64Straw) {
    if let Some(s) = this.as_mut() {
        s.get_from(&mut *next.cast());
    }
}

/// Detach this segment from the chain.
///
/// # Safety
/// `this` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_b64straw_get_off(this: *mut Base64Straw) {
    if let Some(s) = this.as_mut() {
        s.get_off();
    }
}
