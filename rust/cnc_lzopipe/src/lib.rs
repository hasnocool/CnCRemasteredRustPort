//! `LZOPipe` from `REDALERT/LZOPIPE.CPP` / `LZOPIPE.H`.
//!
//! A `Pipe` filter that compresses or decompresses the data written through it
//! with LZO1X in blocks: `Put` accumulates up to `BlockSize` bytes, then
//! compresses a block (a 4-byte header of two `unsigned short` counts followed
//! by the LZO stream) and sends it down the chain; the decompress direction
//! reads such blocks from the chain and emits the reconstructed data.
//!
//! The closure is three translation units (`lzopipe.cpp`, `lzo1x_c.cpp`,
//! `pipe.cpp`). The compressor carried the same forward-goto structure as the
//! decompressor, so its extraction is the state-machine rewrite checked by
//! `cpp/harness/lzo_diff.cpp` against the original goto-based source.
//!
//! Dispatch note: `Pipe::Put`/`Flush` are virtual, and the chain links
//! segments through base-class pointers, so `patch_pipe_dispatch.py` gives the
//! base a `Kind` tag and routes calls through `pipe_dispatch_*`. A lone pipe
//! silently drops output (`Pipe::Put` returns the length when `ChainTo` is
//! null), so write-side tests observe the output through a `SinkPipe`, which
//! is ordinary API here, not migrated code.
//!
//! The `examples/probe.rs` numbers are the regression this crate pins: the
//! compressor allocates its LZO dictionary with `new char[...]` and frees it
//! with `delete[]`, which cpp2rust lowers through `malloc_usable_size`, and the
//! shim once bound that name to itself -- so the path recursed until the stack
//! overflowed instead of compressing.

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

/// The state a sink pipe collects into. Shared with the segment through a raw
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

/// A pipe that collects everything written into it.
///
/// `Pipe::Put` returns the length when `ChainTo` is null, so without a sink
/// the bytes simply vanish and the transformed output is unobservable.
///
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Pipe`
/// through a prefix cast, so `raw` must be the first field at a known offset.
#[repr(C)]
pub struct SinkPipe {
    raw: generated::Pipe,
    state: std::rc::Rc<SinkState>,
}

impl SinkPipe {
    /// Create a sink that records everything written to it.
    pub fn new() -> Self {
        let mut raw: generated::Pipe = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SinkState { data: Vec::new() });

        raw.Sink = (std::rc::Rc::into_raw(state.clone()) as *mut SinkState).cast::<c_void>();
        raw.Kind = generated::PipeKind::Sink;

        Self { raw, state }
    }

    /// Everything collected so far, cloned.
    pub fn collected(&self) -> Vec<u8> {
        self.state.data.clone()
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

/// An LZO-processing pipe segment.
pub struct LzoPipe {
    raw: generated::LZOPipe,
}

impl LzoPipe {
    /// Create a segment with the given direction and block size.
    pub fn new(control: CompControl, blocksize: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            let value = match control {
                CompControl::Compress => generated::LZOPipe_CompControl_COMPRESS,
                CompControl::Decompress => generated::LZOPipe_CompControl_DECOMPRESS,
            };
            generated::LZOPipe::construct(&mut raw, value, blocksize);
        }
        Self { raw }
    }

    /// Link this segment in front of `to` (`Pipe::Put_To`).
    pub fn put_to(&mut self, to: &mut LzoPipe) {
        unsafe {
            generated::Pipe::put_to_shim(
                (&mut self.raw as *mut generated::LZOPipe).cast::<generated::Pipe>(),
                &mut to.raw as *mut generated::LZOPipe as *mut generated::Pipe,
            );
        }
    }

    /// Detach this segment from the chain.
    pub fn put_off(&mut self) {
        unsafe {
            generated::Pipe::put_to_shim(
                (&mut self.raw as *mut generated::LZOPipe).cast::<generated::Pipe>(),
                std::ptr::null_mut(),
            );
        }
    }

    /// Attach this segment in front of a sink, which is how the transformed
    /// output becomes observable (`Pipe::Put_To` on the base prefix).
    pub fn attach_sink(&mut self, sink: &mut SinkPipe) {
        unsafe {
            let sink_ptr: *mut generated::Pipe =
                &sink.raw as *const generated::Pipe as *mut generated::Pipe;
            generated::Pipe::put_to_shim(
                (&mut self.raw as *mut generated::LZOPipe).cast::<generated::Pipe>(),
                sink_ptr,
            );
        }
    }

    /// Attach this segment in front of any other pipe segment.
    pub fn attach<T>(&mut self, other: &mut T) {
        unsafe {
            let other_ptr: *mut generated::Pipe = (other as *mut T as *mut generated::Pipe).cast();
            generated::Pipe::put_to_shim(
                (&mut self.raw as *mut generated::LZOPipe).cast::<generated::Pipe>(),
                other_ptr,
            );
        }
    }

    /// Write `source` through the chain, processing it. Returns how many
    /// bytes were emitted downstream.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::LZOPipe::Put_shim(&mut self.raw, source.as_ptr().cast(), source.len() as i32)
        }
    }

    /// Emit the staged partial block and flush the chain. Returns how many
    /// bytes were flushed.
    pub fn flush(&mut self) -> i32 {
        unsafe { generated::LZOPipe::Flush_shim(&mut self.raw) }
    }
}

impl Drop for LzoPipe {
    fn drop(&mut self) {
        // `~LZOPipe` frees the staging buffers the constructor allocated; the
        // generated `destroy` does the same through `malloc_usable_size`,
        // which sizes the freeing slice exactly as the allocation was.
        unsafe {
            generated::LZOPipe::destroy_shim(&mut self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzopipe_create_compress(blocksize: i32) -> *mut LzoPipe {
    Box::into_raw(Box::new(LzoPipe::new(CompControl::Compress, blocksize)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzopipe_create_decompress(blocksize: i32) -> *mut LzoPipe {
    Box::into_raw(Box::new(LzoPipe::new(CompControl::Decompress, blocksize)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzopipe_destroy(handle: *mut LzoPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `LZOPipe::Put`.
///
/// # Safety
/// `handle` must be live and `source` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzopipe_put(
    handle: *mut LzoPipe,
    source: *const c_void,
    slen: i32,
) -> i32 {
    match handle.as_mut() {
        Some(p) => {
            let bytes = std::slice::from_raw_parts(source.cast::<u8>(), slen as usize);
            p.put(bytes)
        }
        None => 0,
    }
}

/// `LZOPipe::Flush`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzopipe_flush(handle: *mut LzoPipe) -> i32 {
    match handle.as_mut() {
        Some(p) => p.flush(),
        None => 0,
    }
}

/// Create a sink pipe that records everything written into it.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_lzopipe_sink_create() -> *mut SinkPipe {
    Box::into_raw(Box::new(SinkPipe::new()))
}

/// Read back `len` collected bytes into `out`.
///
/// # Safety
/// `handle` must be a live sink pipe and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzopipe_sink_read(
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
pub unsafe extern "C" fn cnc_lzopipe_sink_count(handle: *const SinkPipe) -> i32 {
    handle.as_ref().map_or(0, |s| s.collected().len() as i32)
}

/// Link a pipe segment in front of a sink.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzopipe_attach_sink(handle: *mut LzoPipe, sink: *mut SinkPipe) {
    if let (Some(p), Some(s)) = (handle.as_mut(), sink.as_ref()) {
        let sink_ptr: *mut generated::Pipe =
            &s.raw as *const generated::Pipe as *mut generated::Pipe;
        generated::Pipe::put_to_shim(
            (&mut p.raw as *mut generated::LZOPipe).cast::<generated::Pipe>(),
            sink_ptr,
        );
    }
}

/// Link a pipe segment in front of another pipe segment of any type derived
/// from or equal to `Pipe` (`Pipe::Put_To`). This is what makes a chain of
/// more than one filter possible.
///
/// # Safety
/// Both handles must be live pipe segments.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzopipe_attach_segment(handle: *mut LzoPipe, other: *mut c_void) {
    if let Some(p) = handle.as_mut() {
        let other_ptr: *mut generated::Pipe = other.cast();
        generated::Pipe::put_to_shim(
            (&mut p.raw as *mut generated::LZOPipe).cast::<generated::Pipe>(),
            other_ptr,
        );
    }
}

/// Destroy a sink pipe.
///
/// # Safety
/// `handle` must be a live sink pipe, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzopipe_sink_destroy(handle: *mut SinkPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}
