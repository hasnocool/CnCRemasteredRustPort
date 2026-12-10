//! `ShaPipe` from `REDALERT/SHASTRAW.CPP` / `SHASTRAW.H`.
//!
//! A `Pipe` filter that passes data through unmodified while hashing it:
//! `Put` hashes what it is given, then forwards it down the chain. `Result`
//! produces the running digest, so a caller can verify the bytes that crossed
//! the chain.
//!
//! The closure is four translation units (`shapipe.cpp`, `sha.cpp`,
//! `pipe.cpp`, `xpipe.cpp`), with `sha.cpp` carrying the 32-bit
//! `unsigned long` pinning the SHA post-pass (`tools/patch_sha_output.py`)
//! applies. `xpipe` is trimmed to its `BufferPipe` -- the `FilePipe` half
//! needs `FileClass`, whose all-pure-virtual interface was the original E0038
//! blocker; the file layer stays in the C++ core.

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
struct SinkState {
    data: Vec<u8>,
}

/// Dispatch target for `PipeKind::Sink`.
///
/// # Safety
/// `p` must point at a live segment whose `Sink` is a live `Rc<SinkState>`.
pub(crate) unsafe fn sink_put(p: *mut generated::Pipe, source: *const c_void, len: i32) -> i32 {
    unsafe {
        if (*p).Sink.is_null() || len <= 0 {
            return 0;
        }
        let state = &mut *(*p).Sink.cast::<SinkState>();
        let bytes = std::slice::from_raw_parts(source.cast::<u8>(), len as usize);
        state.data.extend_from_slice(bytes);
        len
    }
}

/// Dispatch target for `PipeKind::Sink`: flushing a sink is a no-op.
///
/// # Safety
/// `p` must point at a live segment whose `Sink` is a live `Rc<SinkState>`.
pub(crate) unsafe fn sink_flush(p: *mut generated::Pipe) -> i32 {
    unsafe {
        if (*p).Sink.is_null() {
            return 0;
        }
        0
    }
}

/// A straw that serves a fixed byte sequence. Ordinary API, not migrated code:
/// the closure ships no source straw, and `Straw::Get` returns 0 when
/// `ChainTo` is null, so without one nothing can be pulled through the filter.
///
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Straw`
/// through a prefix cast.
#[repr(C)]
pub struct SinkPipe {
    raw: generated::Pipe,
    state: std::rc::Rc<SinkState>,
}

impl SinkPipe {
    /// Create a source that serves `data` in order.
    pub fn new() -> Self {
        let mut raw: generated::Pipe = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SinkState { data: Vec::new() });

        raw.Sink = (std::rc::Rc::into_raw(state.clone()) as *mut SinkState).cast::<c_void>();
        raw.Kind = generated::PipeKind::Sink;

        Self { raw, state }
    }
}

impl Default for SinkPipe {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for SinkPipe {
    fn drop(&mut self) {
        if !self.raw.Sink.is_null() {
            unsafe {
                std::rc::Rc::decrement_strong_count(self.raw.Sink.cast::<SinkState>());
            }
            self.raw.Sink = std::ptr::null_mut();
        }
    }
}

impl SinkPipe {
    /// Everything collected so far, cloned.
    pub fn collected(&self) -> Vec<u8> {
        self.state.data.clone()
    }
}

/// A hashing straw segment.
///
/// The segment is held in an `UnsafeCell` because `ShaPipe::Result` is a
/// `const` method in C++ that writes a cache into the engine: obtaining a
/// `*mut` from `&self` is undefined behaviour and miscompiles in release
/// builds -- the same lesson `cnc_sha` documents. The cell makes the
/// interior mutability explicit.
pub struct ShaPipe {
    raw: std::cell::UnsafeCell<generated::SHAPipe>,
}

/// Anything whose first field is a `Pipe`, so it can be linked into a chain
/// through the base-prefix cast.
pub trait HasPipePrefix {
    /// A mutable base-prefix pointer to this segment.
    ///
    /// # Safety
    /// The returned pointer aliases `self`; the caller must not hold any other
    /// reference to it while the chain is being rearranged.
    unsafe fn pipe_prefix(&mut self) -> *mut generated::Pipe;
}

impl HasPipePrefix for ShaPipe {
    unsafe fn pipe_prefix(&mut self) -> *mut generated::Pipe {
        (self.raw.get()).cast::<generated::Pipe>()
    }
}

impl HasPipePrefix for SinkPipe {
    unsafe fn pipe_prefix(&mut self) -> *mut generated::Pipe {
        (&mut self.raw as *mut generated::Pipe).cast()
    }
}

impl ShaPipe {
    /// Create a segment.
    pub fn new() -> Self {
        let raw = std::cell::UnsafeCell::new(unsafe { std::mem::zeroed() });
        unsafe {
            // `ShaPipe(void) {}` leaves the member `SHAEngine` to its default
            // constructor -- `Init()`, which loads the SHA accumulator values.
            // cpp2rust drops that constructor, so run it explicitly; a zeroed
            // accumulator would hash to the wrong digest.
            generated::SHAPipe::construct(&mut *raw.get());
        }
        Self { raw }
    }

    /// `ShaPipe::Result`: the running digest.
    pub fn result(&self) -> [u8; DIGEST_BYTES] {
        let mut digest = [0u8; DIGEST_BYTES];
        unsafe {
            generated::SHAPipe::Result(&mut *self.raw.get(), digest.as_mut_ptr().cast());
        }
        digest
    }

    /// `Pipe::Put`: hash `source`, then forward it down the chain.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::SHAPipe::Put_shim(
                &mut *self.raw.get(),
                source.as_ptr().cast(),
                source.len() as i32,
            )
        }
    }
}

impl ShaPipe {
    /// Attach this segment in front of `to` (`Pipe::Put_To`).
    pub fn put_to<T: HasPipePrefix>(&mut self, to: &mut T) {
        unsafe {
            generated::Pipe::put_to_shim(
                (self.raw.get()).cast::<generated::Pipe>(),
                to.pipe_prefix(),
            );
        }
    }

    /// `Pipe::Flush`: forward the flush down the chain.
    pub fn flush(&mut self) -> i32 {
        unsafe { generated::SHAPipe::Flush_shim(self.raw.get()) }
    }
}

impl Default for ShaPipe {
    fn default() -> Self {
        Self::new()
    }
}
// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// Create a sink pipe that records everything written into it.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_shapipe_sink_create() -> *mut SinkPipe {
    Box::into_raw(Box::new(SinkPipe::new()))
}

/// Destroy a sink pipe.
///
/// # Safety
/// `handle` must be a live sink pipe, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_sink_destroy(handle: *mut SinkPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// Read back `len` collected bytes into `out`.
///
/// # Safety
/// `handle` must be a live sink pipe and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_sink_read(
    handle: *mut SinkPipe,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_ref() {
        Some(s) => {
            let data = s.collected();
            let take = std::cmp::min(len as usize, data.len());
            std::ptr::copy_nonoverlapping(data.as_ptr(), out.cast::<u8>(), take);
            take as i32
        }
        None => 0,
    }
}

/// How many bytes a sink pipe has collected.
///
/// # Safety
/// `handle` must be a live sink pipe, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_sink_count(handle: *const SinkPipe) -> i32 {
    handle.as_ref().map_or(0, |s| s.collected().len() as i32)
}

/// `Pipe::Put_To`: link a segment in front of a sink.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_attach_sink(handle: *mut ShaPipe, sink: *mut SinkPipe) {
    if let (Some(s), Some(k)) = (handle.as_mut(), sink.as_ref()) {
        let sink_ptr: *mut generated::Pipe =
            &k.raw as *const generated::Pipe as *mut generated::Pipe;
        generated::Pipe::put_to_shim((s.raw.get()).cast::<generated::Pipe>(), sink_ptr);
    }
}

/// `Pipe::Put`.
///
/// # Safety
/// `handle` must be live and `source` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_put(
    handle: *mut ShaPipe,
    source: *const c_void,
    slen: i32,
) -> i32 {
    match handle.as_mut() {
        Some(s) => {
            let bytes = std::slice::from_raw_parts(source.cast::<u8>(), slen as usize);
            s.put(bytes)
        }
        None => 0,
    }
}

/// `Pipe::Flush`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_flush(handle: *mut ShaPipe) -> i32 {
    match handle.as_mut() {
        Some(s) => s.flush(),
        None => 0,
    }
}

/// Create a hashing pipe segment.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_shapipe_create() -> *mut ShaPipe {
    Box::into_raw(Box::new(ShaPipe::new()))
}

/// Destroy a hashing pipe segment.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_shapipe_destroy(handle: *mut ShaPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `SHAPipe::Put`.
///
/// # Safety
/// `handle` must be live and `source` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_put_alias(
    handle: *mut ShaPipe,
    source: *const c_void,
    slen: i32,
) -> i32 {
    cnc_shapipe_put(handle, source, slen)
}

/// `SHAPipe::Result`: the running digest, copied into `out` (20 bytes).
///
/// # Safety
/// `handle` must be live and `out` writable for 20 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapipe_result(handle: *mut ShaPipe, out: *mut c_void) -> i32 {
    match handle.as_ref() {
        Some(s) => {
            let digest = s.result();
            std::ptr::copy_nonoverlapping(digest.as_ptr(), out.cast::<u8>(), DIGEST_BYTES);
            DIGEST_BYTES as i32
        }
        None => 0,
    }
}
