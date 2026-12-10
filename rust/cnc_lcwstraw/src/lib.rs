//! `LCWStraw` from `REDALERT/LCWSTRAW.CPP` / `LCWSTRAW.H`.
//!
//! A `Straw` filter that LCW-compresses or LCW-decompresses the data stream it
//! draws through the chain. Each block carries a two-short header describing
//! the compressed and uncompressed sizes, so the filter pulls a header, then a
//! compressed block, runs `LCW_Uncomp`, and stages the result.
//!
//! The closure is three translation units (`lcwstraw.cpp`, `lcw.cpp`,
//! `straw.cpp`).

use std::ffi::c_void;

pub use cnc_support::postfix;

mod lcw_comp;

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

/// Which direction the filter compresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompControl {
    Compress,
    Decompress,
}

/// The state a source straw serves from. Shared with the segment through a raw
/// pointer, so it is refcounted: the segment outlives any single borrow.
struct SourceState {
    data: Box<[u8]>,
    offset: usize,
}

/// Dispatch target for `StrawKind::Source`.
///
/// # Safety
/// `p` must point at a live segment whose `Source` is a live `Rc<SourceState>`.
pub(crate) unsafe fn source_get(p: *mut generated::Straw, dest: *mut c_void, len: i32) -> i32 {
    unsafe {
        if (*p).Source.is_null() || len <= 0 {
            return 0;
        }
        let state = &mut *(*p).Source.cast::<SourceState>();
        if state.offset >= state.data.len() {
            return 0;
        }
        let take = std::cmp::min(len as usize, state.data.len() - state.offset);
        std::ptr::copy_nonoverlapping(
            state.data.as_ptr().add(state.offset),
            dest.cast::<u8>(),
            take,
        );
        state.offset += take;
        take as i32
    }
}

/// A straw that serves a fixed buffer, then reports end-of-stream.
///
/// The closure ships no source straw, so without one no data can enter a chain
/// and the filter's own behaviour is unobservable. Ordinary API, not migrated
/// code.
///
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Straw`
/// through a prefix cast, so `raw` must be the first field at a known offset.
#[repr(C)]
pub struct SourceStraw {
    raw: generated::Straw,
    state: std::rc::Rc<SourceState>,
}

impl SourceStraw {
    /// Serve `data` once, from the beginning.
    pub fn new(data: Vec<u8>) -> Self {
        let mut raw: generated::Straw = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SourceState {
            data: data.into(),
            offset: 0,
        });

        raw.Source = (std::rc::Rc::into_raw(state.clone()) as *mut SourceState).cast::<c_void>();
        raw.Kind = generated::StrawKind::Source;

        Self { raw, state }
    }

    /// Everything not yet served.
    pub fn remaining(&self) -> usize {
        self.state.data.len() - self.state.offset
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

/// An LCW-compressing or decompressing straw segment.
pub struct LcwStraw {
    raw: generated::LCWStraw,
}

impl LcwStraw {
    /// Create a segment with the given direction and block size.
    pub fn new(control: CompControl, blocksize: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            let value = match control {
                CompControl::Compress => generated::LCWStraw_CompControl_COMPRESS,
                CompControl::Decompress => generated::LCWStraw_CompControl_DECOMPRESS,
            };
            generated::LCWStraw::construct(&mut raw, value, blocksize);
        }
        Self { raw }
    }

    /// Link this segment in front of `next` (`Straw::Get_From`).
    pub fn get_from(&mut self, next: &mut LcwStraw) {
        unsafe {
            generated::LCWStraw::get_from_shim(&mut self.raw, &mut next.raw);
        }
    }

    /// Detach this segment from the chain.
    pub fn get_off(&mut self) {
        unsafe {
            generated::LCWStraw::get_from_shim(&mut self.raw, std::ptr::null_mut());
        }
    }

    /// Attach this segment in front of any other straw segment with the `Straw`
    /// prefix.
    pub fn attach<T>(&mut self, source: &mut T) {
        unsafe {
            let src: *mut generated::Straw = (source as *mut T as *mut generated::Straw).cast();
            generated::LCWStraw::get_from_base_shim(&mut self.raw, src);
        }
    }

    /// Fetch `slen` bytes through the chain and convert them. Returns how many
    /// bytes were actually produced.
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        unsafe {
            generated::LCWStraw::Get_shim(
                &mut self.raw,
                dest.as_mut_ptr().cast(),
                dest.len() as i32,
            )
        }
    }
}

impl Default for LcwStraw {
    fn default() -> Self {
        Self::new(CompControl::Decompress, 8192)
    }
}

impl Drop for LcwStraw {
    fn drop(&mut self) {
        unsafe {
            generated::LCWStraw::destroy_shim(&mut self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lcwstraw_create_compress(blocksize: i32) -> *mut LcwStraw {
    Box::into_raw(Box::new(LcwStraw::new(CompControl::Compress, blocksize)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lcwstraw_create_decompress(blocksize: i32) -> *mut LcwStraw {
    Box::into_raw(Box::new(LcwStraw::new(CompControl::Decompress, blocksize)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lcwstraw_destroy(handle: *mut LcwStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `LCWStraw::Get`.
///
/// # Safety
/// `handle` must be live and `buffer` writable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_lcwstraw_get(
    handle: *mut LcwStraw,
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

/// Create a source straw serving `data` (copied).
///
/// # Safety
/// `data` must be readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_lcwstraw_source_create(
    data: *const c_void,
    length: i32,
) -> *mut SourceStraw {
    let bytes = if data.is_null() || length <= 0 {
        Vec::new()
    } else {
        std::slice::from_raw_parts(data.cast::<u8>(), length as usize).to_vec()
    };
    Box::into_raw(Box::new(SourceStraw::new(bytes)))
}

/// Link a straw in front of a source straw.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_lcwstraw_attach_source(
    handle: *mut LcwStraw,
    source: *mut SourceStraw,
) {
    if let (Some(s), Some(src)) = (handle.as_mut(), source.as_ref()) {
        let src: *mut generated::Straw = (&src.raw as *const generated::Straw).cast_mut();
        generated::LCWStraw::get_from_base_shim(&mut s.raw, src);
    }
}

/// Link a straw in front of another straw segment (`Straw::Get_From`).
///
/// # Safety
/// Both handles must be live straw segments.
#[no_mangle]
pub unsafe extern "C" fn cnc_lcwstraw_attach_segment(handle: *mut LcwStraw, other: *mut c_void) {
    if let Some(s) = handle.as_mut() {
        let other_ptr: *mut generated::Straw = other.cast();
        generated::LCWStraw::get_from_base_shim(&mut s.raw, other_ptr);
    }
}
