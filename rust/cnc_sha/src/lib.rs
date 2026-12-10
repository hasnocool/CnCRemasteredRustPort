//! `SHAEngine` extracted from `REDALERT/SHA.CPP` / `SHA.H`.
//!
//! The engine is a plain class — no inheritance, no virtuals, no bitfields — so
//! the translation is straightforward. The one thing that had to be pinned is
//! the digest union:

//! ```cpp
//! union {
//!     uint32_t Long[5];
//!     unsigned char Char[20];
//! } SHADigest;
//! ```
//!
//! Five 32-bit words are exactly the 20 bytes the `Char` alias assumes. On x86_64
//! Linux an unpinned `unsigned long` is 64 bits, so the union would be 40 bytes
//! wide and the two aliases would no longer share storage — a silently wrong
//! digest. `tools/prepare_sha.py` pins the module to 32-bit `long`.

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

/// The length of a SHA digest, in bytes.
pub const DIGEST_SIZE: usize = 20;

/// Streaming SHA-1, mirroring `SHAEngine`.
pub struct Sha1 {
    // The C++ `Result() const` caches its digest in a mutable member, so the
    // engine needs interior mutability: writing through a pointer derived from
    // `&self` is undefined behaviour (and miscompiles in release builds).
    engine: std::cell::UnsafeCell<generated::SHAEngine>,
}

impl Sha1 {
    /// Start a new hash.
    pub fn new() -> Self {
        let engine = std::cell::UnsafeCell::new(<generated::SHAEngine as Default>::default());
        unsafe { generated::SHAEngine::Init(engine.get()) };
        Self { engine }
    }

    /// Feed more data into the hash.
    pub fn update(&mut self, data: &[u8]) {
        unsafe {
            generated::SHAEngine::Hash(self.engine.get(), data.as_ptr().cast(), data.len() as i32)
        };
    }

    /// Read the digest out. Repeated calls return the same value without
    /// changing the state, matching the original's caching behaviour.
    pub fn digest(&self) -> [u8; DIGEST_SIZE] {
        let mut digest = [0u8; DIGEST_SIZE];
        unsafe {
            generated::SHAEngine::Result(self.engine.get(), digest.as_mut_ptr().cast());
        }
        digest
    }
}

impl Default for Sha1 {
    fn default() -> Self {
        Self::new()
    }
}

/// Hash a complete buffer in one call.
pub fn digest(data: &[u8]) -> [u8; DIGEST_SIZE] {
    let mut sha = Sha1::new();
    sha.update(data);
    sha.digest()
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct CncSha {
    engine: Sha1,
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_sha_create() -> *mut CncSha {
    Box::into_raw(Box::new(CncSha {
        engine: Sha1::new(),
    }))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_sha_destroy(handle: *mut CncSha) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_sha_update(handle: *mut CncSha, data: *const c_void, len: i64) {
    if let Some(sha) = handle.as_mut() {
        let bytes = std::slice::from_raw_parts(data.cast::<u8>(), len as usize);
        sha.engine.update(bytes);
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_sha_digest(handle: *mut CncSha, out: *mut u8) -> i32 {
    match handle.as_mut() {
        Some(sha) => {
            let bytes = sha.engine.digest();
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, DIGEST_SIZE);
            DIGEST_SIZE as i32
        }
        None => 0,
    }
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_sha_digest_size() -> i32 {
    DIGEST_SIZE as i32
}

// `std::ffi::c_void` used directly in the C ABI above.
use std::ffi::c_void;
