//! `BlowPipe` from `REDALERT/BLOWPIPE.CPP` / `BLOWPIPE.H`.
//!
//! The write-side sibling of `BlowStraw`: a `Pipe` filter that encrypts or
//! decrypts the data written through it with Blowfish in 8-byte blocks. Until
//! `Key` is called the engine is null and the data passes through unchanged;
//! after that, whole blocks are transformed as they pass, a partial block is
//! held in the staging buffer, and `Flush` emits it verbatim.
//!
//! The closure is three translation units (`blowpipe.cpp`, `blowfish.cpp`,
//! `pipe.cpp`).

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

/// Which direction the filter crypts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CryptControl {
    Encrypt,
    Decrypt,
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

/// A pipe that collects everything written into it, then reports end-of-stream.
///
/// `Pipe::Put` returns the length when `ChainTo` is null, so without a sink the
/// bytes simply vanish and the transformed output is unobservable. This is
/// ordinary API, not migrated code -- the closure ships no sink pipe.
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

/// A Blowfish-crypting pipe segment.
pub struct BlowPipe {
    raw: generated::BlowPipe,
}

impl BlowPipe {
    /// Create a segment with no key submitted (pass-through).
    pub fn new(control: CryptControl) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            let value = match control {
                CryptControl::Encrypt => generated::BlowPipe_CryptControl_ENCRYPT,
                CryptControl::Decrypt => generated::BlowPipe_CryptControl_DECRYPT,
            };
            generated::BlowPipe::construct(&mut raw, value);
        }
        Self { raw }
    }

    /// Submit the key that drives the engine (`BlowPipe::Key`).
    pub fn key(&mut self, key: &[u8]) {
        unsafe {
            generated::BlowPipe::key_shim(&mut self.raw, key.as_ptr().cast(), key.len() as i32)
        }
    }

    /// Link this segment in front of `to` (`Pipe::Put_To`).
    pub fn put_to(&mut self, to: &mut BlowPipe) {
        unsafe {
            generated::BlowPipe::put_from_shim(&mut self.raw, &mut to.raw);
        }
    }

    /// Detach this segment from the chain.
    pub fn put_off(&mut self) {
        unsafe {
            generated::BlowPipe::put_from_shim(&mut self.raw, std::ptr::null_mut());
        }
    }

    /// Attach this segment in front of a sink, which is how the transformed
    /// output becomes observable (`Pipe::Put_To` on the base prefix).
    pub fn attach_sink(&mut self, sink: &mut SinkPipe) {
        unsafe {
            let sink_ptr: *mut generated::Pipe =
                &sink.raw as *const generated::Pipe as *mut generated::Pipe;
            generated::BlowPipe::get_from_base_shim(&mut self.raw, sink_ptr);
        }
    }

    /// Attach this segment in front of any other pipe segment.
    pub fn attach<T>(&mut self, other: &mut T) {
        unsafe {
            let other_ptr: *mut generated::Pipe = (other as *mut T as *mut generated::Pipe).cast();
            generated::BlowPipe::get_from_base_shim(&mut self.raw, other_ptr);
        }
    }

    /// Write `source` through the chain, crypting it. Returns how many bytes
    /// were emitted downstream.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::BlowPipe::Put_shim(
                &mut self.raw,
                source.as_ptr().cast(),
                source.len() as i32,
            )
        }
    }

    /// Emit the staged partial block and flush the chain. Returns how many
    /// bytes were flushed.
    pub fn flush(&mut self) -> i32 {
        unsafe { generated::BlowPipe::Flush_shim(&mut self.raw) }
    }
}

impl Default for BlowPipe {
    fn default() -> Self {
        Self::new(CryptControl::Encrypt)
    }
}

impl Drop for BlowPipe {
    fn drop(&mut self) {
        unsafe {
            generated::BlowPipe::destroy_shim(&mut self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowpipe_create_encrypt() -> *mut BlowPipe {
    Box::into_raw(Box::new(BlowPipe::new(CryptControl::Encrypt)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowpipe_create_decrypt() -> *mut BlowPipe {
    Box::into_raw(Box::new(BlowPipe::new(CryptControl::Decrypt)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowpipe_destroy(handle: *mut BlowPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `BlowPipe::Key`.
///
/// # Safety
/// `handle` must be live and `key` readable for `length` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_blowpipe_key(handle: *mut BlowPipe, key: *const c_void, length: i32) {
    if let Some(p) = handle.as_mut() {
        let bytes = std::slice::from_raw_parts(key.cast::<u8>(), length as usize);
        p.key(bytes);
    }
}

/// `BlowPipe::Put`.
///
/// # Safety
/// `handle` must be live and `source` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_blowpipe_put(
    handle: *mut BlowPipe,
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

/// `BlowPipe::Flush`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_blowpipe_flush(handle: *mut BlowPipe) -> i32 {
    match handle.as_mut() {
        Some(p) => p.flush(),
        None => 0,
    }
}

/// Create a sink pipe that records everything written into it.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_blowpipe_sink_create() -> *mut SinkPipe {
    Box::into_raw(Box::new(SinkPipe::new()))
}

/// Read back `len` collected bytes into `out`.
///
/// # Safety
/// `handle` must be a live sink pipe and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_blowpipe_sink_read(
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
pub unsafe extern "C" fn cnc_blowpipe_sink_count(handle: *const SinkPipe) -> i32 {
    handle.as_ref().map_or(0, |s| s.collected().len() as i32)
}

/// Link a pipe segment in front of a sink.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_blowpipe_attach_sink(handle: *mut BlowPipe, sink: *mut SinkPipe) {
    if let (Some(p), Some(s)) = (handle.as_mut(), sink.as_ref()) {
        let sink_ptr: *mut generated::Pipe =
            &s.raw as *const generated::Pipe as *mut generated::Pipe;
        generated::BlowPipe::get_from_base_shim(&mut p.raw, sink_ptr);
    }
}

/// Link a pipe segment in front of another pipe segment of any type derived
/// from or equal to `Pipe` (`Pipe::Put_To`). This is what makes a chain of more
/// than one filter possible.
///
/// # Safety
/// Both handles must be live pipe segments.
#[no_mangle]
pub unsafe extern "C" fn cnc_blowpipe_attach_segment(handle: *mut BlowPipe, other: *mut c_void) {
    if let Some(p) = handle.as_mut() {
        p.attach(&mut *(other.cast::<u8>()));
    }
}
