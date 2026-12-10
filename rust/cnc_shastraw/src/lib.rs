//! `SHAStraw` from `REDALERT/SHASTRAW.CPP` / `SHASTRAW.H`.
//!
//! A `Straw` filter that passes data through unmodified while hashing it:
//! `Get` pulls from the chain, feeds what it pulled to the SHA engine, and
//! returns it. `Result` produces the running digest, so a caller can verify
//! the bytes that crossed the chain.
//!
//! The closure is three translation units (`shastraw.cpp`, `sha.cpp`,
//! `straw.cpp`), with `sha.cpp` carrying the 32-bit `unsigned long` pinning the
//! SHA post-pass (`tools/patch_sha_output.py`) applies.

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

/// The SHA digest length in bytes.
pub const DIGEST_BYTES: usize = 20;

/// The state a source straw serves from. Shared with the segment through a raw
/// pointer, so it is refcounted: the segment outlives any single borrow.
struct SourceState {
    data: Vec<u8>,
    served: usize,
}

/// Dispatch target for `StrawKind::Source`.
///
/// # Safety
/// `p` must point at a live segment whose `Source` is a live `Rc<SourceState>`.
pub(crate) unsafe fn source_get(p: *mut generated::Straw, target: *mut c_void, len: i32) -> i32 {
    unsafe {
        if (*p).Source.is_null() || len < 0 {
            return 0;
        }
        let state = &mut *(*p).Source.cast::<SourceState>();
        let take = std::cmp::min(len as usize, state.data.len() - state.served);
        std::ptr::copy_nonoverlapping(
            state.data[state.served..].as_ptr(),
            target.cast::<u8>(),
            take,
        );
        state.served += take;
        take as i32
    }
}

/// A straw that serves a fixed byte sequence. Ordinary API, not migrated code:
/// the closure ships no source straw, and `Straw::Get` returns 0 when
/// `ChainTo` is null, so without one nothing can be pulled through the filter.
///
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Straw`
/// through a prefix cast.
#[repr(C)]
pub struct SourceStraw {
    raw: generated::Straw,
    state: std::rc::Rc<SourceState>,
}

impl SourceStraw {
    /// Create a source that serves `data` in order.
    pub fn new(data: Vec<u8>) -> Self {
        let mut raw: generated::Straw = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SourceState { data, served: 0 });

        raw.Source = (std::rc::Rc::into_raw(state.clone()) as *mut SourceState).cast::<c_void>();
        raw.Kind = generated::StrawKind::Source;

        Self { raw, state }
    }
}

impl Drop for SourceStraw {
    fn drop(&mut self) {
        if !self.raw.Source.is_null() {
            unsafe {
                std::rc::Rc::decrement_strong_count(self.raw.Source.cast::<SourceState>());
            }
            self.raw.Source = std::ptr::null_mut();
        }
    }
}

/// A hashing straw segment.
///
/// The segment is held in an `UnsafeCell` because `SHAStraw::Result` is a
/// `const` method in C++ that writes a cache into the engine: obtaining a
/// `*mut` from `&self` is undefined behaviour and miscompiles in release
/// builds -- the same lesson `cnc_sha` documents. The cell makes the
/// interior mutability explicit.
pub struct ShaStraw {
    raw: std::cell::UnsafeCell<generated::SHAStraw>,
}

impl ShaStraw {
    /// Create a segment.
    pub fn new() -> Self {
        let raw = std::cell::UnsafeCell::new(unsafe { std::mem::zeroed() });
        unsafe {
            // `SHAStraw(void) {}` leaves the member `SHAEngine` to its default
            // constructor -- `Init()`, which loads the SHA accumulator values.
            // cpp2rust drops that constructor, so run it explicitly; a zeroed
            // accumulator would hash to the wrong digest.
            generated::SHAStraw::construct(&mut *raw.get());
        }
        Self { raw }
    }

    /// `SHAStraw::Result`: the running digest.
    pub fn result(&self) -> [u8; DIGEST_BYTES] {
        let mut digest = [0u8; DIGEST_BYTES];
        unsafe {
            generated::SHAStraw::Result(&mut *self.raw.get(), digest.as_mut_ptr().cast());
        }
        digest
    }

    /// `Straw::Get`: pull processed bytes through the chain.
    ///
    /// Returns how many bytes were pulled.
    pub fn get(&mut self, out: &mut [u8]) -> i32 {
        unsafe {
            generated::SHAStraw::Get_shim(
                &mut *self.raw.get(),
                out.as_mut_ptr().cast(),
                out.len() as i32,
            )
        }
    }
}

impl ShaStraw {
    /// Draw this segment's input from `from` (`Straw::Get_From`).
    pub fn get_from(&mut self, from: &mut SourceStraw) {
        unsafe {
            generated::Straw::get_from_shim(
                (self.raw.get() as *mut generated::Straw).cast(),
                &from.raw as *const generated::Straw as *mut generated::Straw,
            );
        }
    }
}

impl Default for ShaStraw {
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
pub unsafe extern "C" fn cnc_shastraw_create() -> *mut ShaStraw {
    Box::into_raw(Box::new(ShaStraw::new()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_shastraw_destroy(handle: *mut ShaStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Straw::Get`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_shastraw_get(
    handle: *mut ShaStraw,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(s) => generated::SHAStraw::Get_shim(&mut *s.raw.get(), out, len),
        None => 0,
    }
}

/// `SHAStraw::Result`: the running digest, copied into `out` (20 bytes).
///
/// # Safety
/// `handle` must be live and `out` writable for 20 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_shastraw_result(handle: *const ShaStraw, out: *mut c_void) -> i32 {
    match handle.as_ref() {
        Some(s) => {
            let digest = s.result();
            std::ptr::copy_nonoverlapping(digest.as_ptr(), out.cast::<u8>(), DIGEST_BYTES);
            DIGEST_BYTES as i32
        }
        None => 0,
    }
}

/// Create a source straw that serves `data` in order.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_shastraw_source_create(data: *const u8, len: i32) -> *mut SourceStraw {
    let bytes = std::slice::from_raw_parts(data, len as usize);
    Box::into_raw(Box::new(SourceStraw::new(bytes.to_vec())))
}

/// Destroy a source straw.
///
/// # Safety
/// `handle` must be a live source straw, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_shastraw_source_destroy(handle: *mut SourceStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Straw::Get_From` linking a hasher to a source.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shastraw_get_from(handle: *mut ShaStraw, source: *mut SourceStraw) {
    if let (Some(s), Some(src)) = (handle.as_mut(), source.as_ref()) {
        let src_ptr: *mut generated::Straw =
            &src.raw as *const generated::Straw as *mut generated::Straw;
        generated::Straw::get_from_shim((s.raw.get() as *mut generated::Straw).cast(), src_ptr);
    }
}
