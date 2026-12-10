//! `RandomStraw` from `REDALERT/RNDSTRAW.CPP` / `RNDSTRAW.H`.
//!
//! A `Straw` terminator that serves deterministic pseudo-random bytes: it
//! collects seed bits into `Random[32]` (the game's `RandomClass` array, used
//! here purely as a byte buffer), and once the buffer is full it is repeatedly
//! SHA-hashed into itself by `Scramble_Seed`, which is why `sha.cpp` is part of
//! the closure. `Get` serves bytes from the buffer, wrapping at its end.
//!
//! The closure is four translation units (`rndstraw.cpp`, `random.cpp`,
//! `sha.cpp`, `straw.cpp`). The `random.h` include only declares the byte
//! buffer's type; no code comes from `random.cpp`'s RNG path, but it is
//! translated with the closure so the type is complete.
//!
//! Dispatch note: `Straw::Get` is virtual and the chain links segments through
//! base-class pointers, so `patch_pipe_dispatch.py` gives the base a `Kind`
//! tag and routes calls through `straw_dispatch_Get`.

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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

/// The seed buffer length in bytes (the original's `Random[32]`).
pub const SEED_BUFFER_BYTES: usize = 32;

/// A random-data straw segment.
pub struct RandomStraw {
    raw: generated::RandomStraw,
}

impl RandomStraw {
    /// Create a segment in the cleared state (`RandomStraw()`).
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        // cpp2rust drops default constructors; `RandomStraw()` is `Reset()`
        // (SeedBits = Current = 0, seed buffer zeroed), which zeroing leaves
        // implicit -- make it explicit.
        unsafe {
            generated::RandomStraw::Reset(&mut raw);
        }
        Self { raw }
    }

    /// `RandomStraw::Reset`: drop the accumulated seed.
    pub fn reset(&mut self) {
        unsafe { generated::RandomStraw::Reset(&mut self.raw) };
    }

    /// `RandomStraw::Seed_Bits_Needed`: how many seed bits are still missing.
    pub fn seed_bits_needed(&self) -> i32 {
        unsafe { generated::RandomStraw::Seed_Bits_Needed(&self.raw) }
    }

    /// `RandomStraw::Seed_Bit`: feed one seed bit (its low bit).
    pub fn seed_bit(&mut self, bit: i32) {
        unsafe { generated::RandomStraw::Seed_Bit(&mut self.raw, bit) };
    }

    /// `RandomStraw::Seed_Byte`: feed eight seed bits, low bit first.
    pub fn seed_byte(&mut self, byte: u8) {
        unsafe { generated::RandomStraw::Seed_Byte(&mut self.raw, byte as std::ffi::c_char) };
    }

    /// The shuffled seed buffer: exactly what `Get` serves.
    pub fn seed_buffer(&self) -> Vec<u8> {
        unsafe {
            let ptr = generated::RandomStraw::Random_access(&self.raw);
            std::slice::from_raw_parts(ptr, SEED_BUFFER_BYTES).to_vec()
        }
    }

    /// `Straw::Get`: fill `out` with the next random bytes. A `RandomStraw`
    /// never runs out, so this fills the whole slice.
    pub fn get(&mut self, out: &mut [u8]) -> i32 {
        unsafe {
            generated::RandomStraw::Get_shim(
                &mut self.raw,
                out.as_mut_ptr().cast(),
                out.len() as i32,
            )
        }
    }
}

impl Default for RandomStraw {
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
pub unsafe extern "C" fn cnc_rndstraw_create() -> *mut RandomStraw {
    Box::into_raw(Box::new(RandomStraw::new()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_rndstraw_destroy(handle: *mut RandomStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `RandomStraw::Seed_Byte`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rndstraw_seed_byte(handle: *mut RandomStraw, byte: u8) {
    if let Some(r) = handle.as_mut() {
        r.seed_byte(byte);
    }
}

/// `RandomStraw::Seed_Bits_Needed`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_rndstraw_seed_bits_needed(handle: *const RandomStraw) -> i32 {
    handle.as_ref().map_or(0, |r| r.seed_bits_needed())
}

/// `Straw::Get`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_rndstraw_get(
    handle: *mut RandomStraw,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(r) => generated::RandomStraw::Get_shim(&mut r.raw, out, len),
        None => 0,
    }
}

/// The shuffled seed buffer, `out` receiving `len` bytes at most.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_rndstraw_seed_buffer(
    handle: *const RandomStraw,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_ref() {
        Some(r) => {
            let data = r.seed_buffer();
            let take = std::cmp::min(len as usize, data.len());
            std::ptr::copy_nonoverlapping(data.as_ptr(), out.cast::<u8>(), take);
            take as i32
        }
        None => 0,
    }
}
