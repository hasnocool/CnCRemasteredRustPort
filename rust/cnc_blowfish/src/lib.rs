//! `BlowfishEngine` from `REDALERT/BLOWFISH.CPP`.
//!
//! The cipher tables are `unsigned long`, 32 bits on the Win32 target the
//! original runs on. `tools/prepare_blowfish.py` pins the module to 32-bit
//! before translation; without it the 18-entry P array and the four 256-entry S
//! boxes silently double in size and every round key is wrong.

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

/// Blowfish block cipher, mirroring `BlowfishEngine`.
pub struct Blowfish {
    engine: generated::BlowfishEngine,
}

impl Blowfish {
    /// Create an engine with the initial (pre-key) tables loaded.
    pub fn new() -> Self {
        Self {
            engine: unsafe { std::mem::zeroed() },
        }
    }

    /// Load a key of at most 56 bytes.
    pub fn submit_key(&mut self, key: &[u8]) {
        unsafe {
            generated::BlowfishEngine::Submit_Key(
                &mut self.engine,
                key.as_ptr().cast(),
                key.len() as i32,
            )
        };
    }

    /// Encrypt `length` bytes of `plaintext` into `cyphertext`, returning the
    /// number of bytes written.
    pub fn encrypt(&mut self, plaintext: &[u8], cyphertext: &mut [u8]) -> i32 {
        unsafe {
            generated::BlowfishEngine::Encrypt(
                &mut self.engine,
                plaintext.as_ptr().cast(),
                plaintext.len() as i32,
                cyphertext.as_mut_ptr().cast(),
            )
        }
    }

    /// Decrypt `length` bytes of `cyphertext` into `plaintext`.
    pub fn decrypt(&mut self, cyphertext: &[u8], plaintext: &mut [u8]) -> i32 {
        unsafe {
            generated::BlowfishEngine::Decrypt(
                &mut self.engine,
                cyphertext.as_ptr().cast(),
                cyphertext.len() as i32,
                plaintext.as_mut_ptr().cast(),
            )
        }
    }
}

impl Default for Blowfish {
    fn default() -> Self {
        Self::new()
    }
}

/// Encrypt `data` with `key` in place in one call.
pub fn encrypt(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut engine = Blowfish::new();
    engine.submit_key(key);
    let mut out = vec![0u8; data.len()];
    engine.encrypt(data, &mut out);
    out
}

/// Decrypt `data` with `key` in one call.
pub fn decrypt(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut engine = Blowfish::new();
    engine.submit_key(key);
    let mut out = vec![0u8; data.len()];
    engine.decrypt(data, &mut out);
    out
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowfish_create() -> *mut Blowfish {
    Box::into_raw(Box::new(Blowfish::new()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowfish_destroy(handle: *mut Blowfish) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowfish_submit_key(
    handle: *mut Blowfish,
    key: *const c_void,
    length: i32,
) {
    if let Some(engine) = handle.as_mut() {
        let bytes = std::slice::from_raw_parts(key.cast::<u8>(), length as usize);
        engine.submit_key(bytes);
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowfish_encrypt(
    handle: *mut Blowfish,
    plaintext: *const c_void,
    length: i32,
    cyphertext: *mut c_void,
) -> i32 {
    match handle.as_mut() {
        Some(engine) => {
            let src = std::slice::from_raw_parts(plaintext.cast::<u8>(), length as usize);
            let dst = std::slice::from_raw_parts_mut(cyphertext.cast::<u8>(), length as usize);
            engine.encrypt(src, dst)
        }
        None => -1,
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowfish_decrypt(
    handle: *mut Blowfish,
    cyphertext: *const c_void,
    length: i32,
    plaintext: *mut c_void,
) -> i32 {
    match handle.as_mut() {
        Some(engine) => {
            let src = std::slice::from_raw_parts(cyphertext.cast::<u8>(), length as usize);
            let dst = std::slice::from_raw_parts_mut(plaintext.cast::<u8>(), length as usize);
            engine.decrypt(src, dst)
        }
        None => -1,
    }
}
