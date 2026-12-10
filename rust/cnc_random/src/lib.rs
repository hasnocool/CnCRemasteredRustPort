//! `RandomClass` extracted from `REDALERT/RANDOM.CPP` / `RANDOM.H`.
//!
//! The class is a plain 15-bit LCG whose seed is a Win32 `unsigned long`. On
//! x86_64 Linux `unsigned long` is 64 bits, so an unnormalised translation would
//! step the seed in 64-bit strides and produce a different sequence (which would
//! break saved games and replays). `tools/prepare_random.py` pins the field to
//! `uint32_t` before cpp2rust runs; the generated arithmetic already uses
//! `wrapping_mul` / `wrapping_add`, so it now matches the original exactly.
//!
//! See `docs/hybrid-migration.md`.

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

/// The classic CnC linear congruential generator.
///
/// The 15 significant bits are what the game sees; the seed advances by the
/// Knuth-style `Seed = Seed * MULT_CONSTANT + ADD_CONSTANT` step every time a
/// value is drawn.
pub struct Random {
    raw: generated::RandomClass,
}

impl Random {
    /// Create a generator seeded with `seed`.
    pub fn new(seed: u32) -> Self {
        let mut raw = generated::RandomClass::default();
        unsafe { generated::RandomClass::construct(&mut raw, seed) };
        Self { raw }
    }

    /// Draw the next value (`operator()()`).
    pub fn draw(&mut self) -> i32 {
        unsafe { generated::RandomClass::operator_call_3(&mut self.raw) }
    }

    /// Draw a value in the inclusive range `min..=max` (`operator()(int, int)`).
    pub fn range(&mut self, minval: i32, maxval: i32) -> i32 {
        unsafe { generated::RandomClass::operator_call_4(&mut self.raw, minval, maxval) }
    }

    /// Current seed, so callers can observe the LCG state.
    pub fn seed(&self) -> u32 {
        self.raw.Seed
    }
}

impl Default for Random {
    fn default() -> Self {
        Self::new(0)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_random_create(seed: u32) -> *mut Random {
    Box::into_raw(Box::new(Random::new(seed)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_random_destroy(handle: *mut Random) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_random_draw(handle: *mut Random) -> i32 {
    handle.as_mut().map_or(0, |r| r.draw())
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_random_range(handle: *mut Random, minval: i32, maxval: i32) -> i32 {
    handle.as_mut().map_or(minval, |r| r.range(minval, maxval))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_random_seed_of(handle: *const Random) -> u32 {
    handle.as_ref().map_or(0, |r| r.raw.Seed)
}
