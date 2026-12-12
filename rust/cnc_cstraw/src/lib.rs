//! `CacheStraw` from `REDALERT/CSTRAW.CPP` / `CSTRAW.H`.
//!
//! A `Straw` filter that regulates how often the rest of the chain is asked for
//! data: it pulls in whole staging-buffer chunks and serves the caller from
//! those, so a stream of small requests becomes a stream of large ones. It does
//! no translation of its own -- the bytes in are the bytes out -- which makes it
//! the one filter whose whole job is the *shape* of the requests it forwards.
//!
//! The closure is four translation units (`cstraw.cpp`, `straw.cpp`,
//! `buff.cpp`, `xstraw.cpp`), where `xstraw.cpp` supplies the `BufferStraw` the
//! differential harness links behind it as a data source.
//!
//! Dispatch note: `Straw::Get` is virtual and the chain links segments through
//! base-class pointers, so `patch_pipe_dispatch.py` gives the base a `Kind` tag
//! and routes calls through `straw_dispatch_Get`.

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

/// The default staging-buffer size, the original's `CacheStraw(int length)`.
pub const DEFAULT_CAPACITY: usize = 4096;

/// A `CacheStraw` segment.
pub struct CacheStraw {
    raw: generated::CacheStraw,
}

impl CacheStraw {
    /// Create a segment that stages `capacity` bytes at a time
    /// (`CacheStraw(int length)`).
    pub fn with_capacity(capacity: usize) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::CacheStraw::construct_2(&mut raw, capacity as i32);
        }
        Self { raw }
    }

    /// Create a segment with the original's default staging size.
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    /// The staging-buffer size, in bytes.
    pub fn capacity(&self) -> i32 {
        unsafe { generated::CacheStraw::capacity(&self.raw) }
    }

    /// Bytes staged and waiting to be served (0 once the chain is exhausted).
    pub fn staged(&self) -> i32 {
        unsafe { generated::CacheStraw::staged(&self.raw) }
    }

    /// Link this segment in front of `next` (`Straw::Get_From`).
    ///
    /// Any segment sharing the `Straw` prefix works, which is what the C++
    /// base-class call does.
    pub fn attach<T>(&mut self, next: &mut T) {
        unsafe {
            let next_straw: *mut generated::Straw = (next as *mut T).cast();
            generated::CacheStraw::get_from_base_shim(&mut self.raw, next_straw);
        }
    }

    /// Same link, on a raw base pointer. Used where the target is only
    /// borrowed: the chain writes through the pointer, and the C++ `Straw *`
    /// the base class takes is a raw pointer for exactly that reason.
    ///
    /// # Safety
    /// `next` must be null or a live segment sharing the `Straw` prefix.
    pub unsafe fn attach_raw(&mut self, next: *mut generated::Straw) {
        unsafe {
            generated::CacheStraw::get_from_base_shim(&mut self.raw, next);
        }
    }

    /// Detach this segment from the chain.
    pub fn detach(&mut self) {
        unsafe {
            generated::CacheStraw::get_from_shim(&mut self.raw, std::ptr::null_mut());
        }
    }

    /// `CacheStraw::Get`: fill `dest` with the next bytes from the chain.
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        unsafe {
            generated::CacheStraw::Get_shim(
                &mut self.raw,
                dest.as_mut_ptr().cast(),
                dest.len() as i32,
            )
        }
    }
}

impl Default for CacheStraw {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CacheStraw {
    fn drop(&mut self) {
        // The C++ destructor frees the staging buffer the allocating
        // constructor created; the translation keeps the allocation, so it is
        // released here.
        unsafe {
            generated::CacheStraw::destroy_shim(&mut self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// A source straw.
//
// `Straw::Get` returns 0 when `ChainTo` is null, and this closure contains no
// straw that *supplies* data. Every filter's own behaviour -- including
// CacheStraw's request regulation -- is therefore unobservable without one, so
// the crate provides it. It is ordinary API, not migrated code: a `Straw` whose
// `Kind` is `Source` and whose `Source` field points at an owned buffer, with
// `straw_dispatch_Get` routing to it like any other segment.
// ---------------------------------------------------------------------------

/// The state a source straw serves from. Shared with the segment through a raw
/// pointer, so it is refcounted: the segment outlives any single borrow.
struct SourceState {
    data: Box<[u8]>,
    offset: usize,
    /// How many bytes were requested (`Get` calls), which is how a filter's
    /// request shaping becomes observable.
    requests: usize,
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
        state.requests += 1;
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
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Straw`
/// via a prefix cast, so `raw` must be the first field at a known offset.
#[repr(C)]
pub struct SourceStraw {
    pub(crate) raw: generated::Straw,
    state: std::rc::Rc<SourceState>,
}

impl SourceStraw {
    /// Serve `data` once, from the beginning.
    pub fn new(data: Vec<u8>) -> Self {
        let mut raw: generated::Straw = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SourceState {
            data: data.into(),
            offset: 0,
            requests: 0,
        });

        // The segment holds the second reference; the struct holds the
        // first, so the state lives exactly as long as the segment chain.
        raw.Source = (std::rc::Rc::into_raw(state.clone()) as *mut SourceState).cast::<c_void>();
        raw.Kind = generated::StrawKind::Source;

        Self { raw, state }
    }

    /// Everything not yet served.
    pub fn remaining(&self) -> usize {
        self.state.data.len() - self.state.offset
    }

    /// Everything this source holds.
    pub fn total_len(&self) -> usize {
        self.state.data.len()
    }

    /// How many times the chain has asked this source for data. This is what
    /// makes `CacheStraw`'s regulation observable: without it a chain of small
    /// requests reaches the source as a chain of small requests.
    pub fn requests(&self) -> usize {
        self.state.requests
    }

    /// Serve the next bytes directly (`Straw::Get` through the dispatch).
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        unsafe {
            generated::straw_dispatch_Get(
                &mut self.raw as *mut generated::Straw,
                dest.as_mut_ptr().cast(),
                dest.len() as i32,
            )
        }
    }
}

impl Drop for SourceStraw {
    fn drop(&mut self) {
        if !self.raw.Source.is_null() {
            // Release the segment's reference; the struct's own `Rc` keeps the
            // state alive until this drop finishes.
            unsafe {
                std::rc::Rc::decrement_strong_count(self.raw.Source.cast::<SourceState>());
            }
            self.raw.Source = std::ptr::null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cstraw_create(capacity: i32) -> *mut CacheStraw {
    // Pass the value through, exactly as the original's `CacheStraw(int
    // length=4096)` does: a capacity of zero leaves the staging buffer null, and
    // `Is_Valid()` then makes the segment serve nothing at all.
    Box::into_raw(Box::new(CacheStraw::with_capacity(capacity as usize)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_cstraw_destroy(handle: *mut CacheStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// The staging-buffer size, in bytes.
///
/// # Safety
/// `handle` must be a live segment, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cstraw_capacity(handle: *const CacheStraw) -> i64 {
    handle.as_ref().map_or(0, |s| i64::from(s.capacity()))
}

/// Bytes staged and waiting to be served.
///
/// # Safety
/// `handle` must be a live segment, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cstraw_staged(handle: *const CacheStraw) -> i32 {
    handle.as_ref().map_or(0, |s| s.staged())
}

/// `CacheStraw::Get`.
///
/// # Safety
/// `handle` must be live and `buffer` writable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_cstraw_get(
    handle: *mut CacheStraw,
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
pub unsafe extern "C" fn cnc_cstraw_source_create(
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

/// Bytes a source straw has not served yet.
///
/// # Safety
/// `handle` must be a live source straw, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cstraw_source_remaining(handle: *const SourceStraw) -> i32 {
    handle.as_ref().map_or(0, |s| s.remaining() as i32)
}

/// How many times the chain has asked a source straw for data.
///
/// # Safety
/// `handle` must be a live source straw, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_cstraw_source_requests(handle: *const SourceStraw) -> i32 {
    handle.as_ref().map_or(0, |s| s.requests() as i32)
}

/// Link a straw in front of a source straw.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cstraw_attach_source(
    handle: *mut CacheStraw,
    source: *mut SourceStraw,
) {
    if let (Some(s), Some(src)) = (handle.as_mut(), source.as_ref()) {
        // Both segments share the `Straw` prefix, so the link is made on the
        // base -- exactly what `Straw::Get_From` does.
        let src_straw: *mut generated::Straw = (&src.raw as *const generated::Straw).cast_mut();
        unsafe { s.attach_raw(src_straw) };
    }
}

/// Link `this` in front of another straw segment of any type derived from or
/// equal to `Straw` (`Straw::Get_From`). This is what makes a chain of more than
/// one filter possible, so the C++ side can build the same shape it builds
/// natively.
///
/// # Safety
/// Both handles must be live straw segments.
#[no_mangle]
pub unsafe extern "C" fn cnc_cstraw_attach_segment(handle: *mut CacheStraw, other: *mut c_void) {
    if let Some(s) = handle.as_mut() {
        unsafe { s.attach_raw(other.cast::<generated::Straw>()) };
    }
}
