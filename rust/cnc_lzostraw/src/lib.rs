//! `LZOStraw` from `REDALERT/LZOSTRAW.CPP` / `LZOSTRAW.H`.
//!
//! The read-side sibling of `LZOStraw`'s pipe twin: a `Straw` filter that
//! pulls compressed or raw data through it, processing in blocks. `Get`
//! accumulates a whole block from upstream, then decompresses it (a 4-byte
//! header of two `unsigned short` counts followed by the LZO stream) and
//! serves the result from its staging buffer until exhausted.
//!
//! The closure is three translation units (`lzostraw.cpp`, `lzo1x_d.cpp`,
//! `straw.cpp`). The decompressor is the state-machine rewrite checked by
//! `cpp/harness/lzo_diff.cpp` against the original goto-based source.
//!
//! Dispatch note: `Straw::Get` is virtual and the chain links segments through
//! base-class pointers, so `patch_pipe_dispatch.py` gives the base a `Kind`
//! tag and routes calls through `straw_dispatch_Get`. A lone straw returns 0
//! (there is nothing upstream), so tests observe the stream through a
//! `SourceStraw`, which is ordinary API here, not migrated code.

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

/// Which direction the filter processes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompControl {
    Compress,
    Decompress,
}

/// The state a source straw serves from. Shared with the segment through a
/// raw pointer, so it is refcounted: the segment outlives any single borrow.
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

/// A straw that serves a fixed byte sequence, then reports end-of-stream.
///
/// `Straw::Get` returns 0 when `ChainFrom` is null, so without a source the
/// processed stream is unobservable. This is ordinary API, not migrated code.
///
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Straw`
/// through a prefix cast, so `raw` must be the first field at a known offset.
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

/// An LZO-processing straw segment.
pub struct LzoStraw {
    raw: generated::LZOStraw,
}

impl LzoStraw {
    /// Create a segment with the given direction and block size.
    pub fn new(control: CompControl, blocksize: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            let value = match control {
                CompControl::Compress => generated::LZOStraw_CompControl_COMPRESS,
                CompControl::Decompress => generated::LZOStraw_CompControl_DECOMPRESS,
            };
            generated::LZOStraw::construct(&mut raw, value, blocksize);
        }
        Self { raw }
    }

    /// Draw this segment's output from `from` (`Straw::Get_From`).
    pub fn get_from(&mut self, from: &mut SourceStraw) {
        unsafe {
            generated::Straw::get_from_shim(
                (&mut self.raw as *mut generated::LZOStraw).cast::<generated::Straw>(),
                &from.raw as *const generated::Straw as *mut generated::Straw,
            );
        }
    }

    /// Draw this segment's output from any other straw segment.
    pub fn attach<T>(&mut self, other: &mut T) {
        unsafe {
            let other_ptr: *mut generated::Straw =
                (other as *mut T as *mut generated::Straw).cast();
            generated::Straw::get_from_shim(
                (&mut self.raw as *mut generated::LZOStraw).cast::<generated::Straw>(),
                other_ptr,
            );
        }
    }

    /// Detach this segment from the chain.
    pub fn get_off(&mut self) {
        unsafe {
            generated::Straw::get_from_shim(
                (&mut self.raw as *mut generated::LZOStraw).cast::<generated::Straw>(),
                std::ptr::null_mut(),
            );
        }
    }

    /// Read up to `out.len()` processed bytes (`Straw::Get`). Returns how many
    /// bytes were actually served.
    pub fn get(&mut self, out: &mut [u8]) -> i32 {
        unsafe {
            generated::LZOStraw::Get_shim(&mut self.raw, out.as_mut_ptr().cast(), out.len() as i32)
        }
    }
}

impl Drop for LzoStraw {
    fn drop(&mut self) {
        // `~LZOStraw` frees the staging buffers the constructor allocated.
        unsafe {
            generated::LZOStraw::destroy_shim(&mut self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzostraw_create_decompress(blocksize: i32) -> *mut LzoStraw {
    Box::into_raw(Box::new(LzoStraw::new(CompControl::Decompress, blocksize)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzostraw_destroy(handle: *mut LzoStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzostraw_source_create(data: *const u8, len: i32) -> *mut SourceStraw {
    let bytes = std::slice::from_raw_parts(data, len as usize);
    Box::into_raw(Box::new(SourceStraw::new(bytes.to_vec())))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzostraw_source_destroy(handle: *mut SourceStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Straw::Get_From`.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzostraw_get_from(handle: *mut LzoStraw, source: *mut SourceStraw) {
    if let (Some(s), Some(src)) = (handle.as_mut(), source.as_ref()) {
        let src_ptr: *mut generated::Straw =
            &src.raw as *const generated::Straw as *mut generated::Straw;
        generated::Straw::get_from_shim(
            (&mut s.raw as *mut generated::LZOStraw).cast::<generated::Straw>(),
            src_ptr,
        );
    }
}

/// `Straw::Get`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzostraw_get(
    handle: *mut LzoStraw,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(s) => generated::LZOStraw::Get_shim(&mut s.raw, out, len),
        None => 0,
    }
}
