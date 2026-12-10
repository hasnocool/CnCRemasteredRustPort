//! `PKPipe` and `PKey` from `REDALERT/PKPIPE.CPP` / `PKPIPE.H` and
//! `REDALERT/PK.CPP` / `PK.H`.
//!
//! The write side of the public-key exchange, and the mirror image of
//! `cnc_pkstraw`: data is *pushed* through rather than pulled, the first bytes
//! leaving the segment are the RSA-wrapped blowfish session key, and after the
//! exchange the pipe's embedded `BlowPipe` takes over. `PKey` is the same RSA
//! machinery as the straw side (the same `mp.cpp` engine), and the closure is
//! ten translation units for that reason.
//!
//! Dispatch note: `Pipe::Put` is virtual and the chain links segments through
//! base-class pointers, so `patch_pipe_dispatch.py` gives the base a `Kind` tag
//! and routes calls through `pipe_dispatch_Put`.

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

/// Which direction the pipe crypts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CryptControl {
    Encrypt,
    Decrypt,
}

// ---------------------------------------------------------------------------
// PKey: the RSA half. Same block protocol as the straw side; the crate exposes
// it so a caller can wrap or unwrap a session key without a pipe.
// ---------------------------------------------------------------------------

/// A public or private key, and the block cipher that goes with it.
pub struct PKey {
    raw: generated::PKey,
}

impl PKey {
    /// Build a key from its DER-encoded exponent and modulus -- the shape the
    /// original's `PKey(void const * exponent, void const * modulus)` takes.
    pub fn from_der(exponent: &[u8], modulus: &[u8]) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::PKey::construct_1(
                &mut raw,
                exponent.as_ptr().cast(),
                modulus.as_ptr().cast(),
            );
        }
        Self { raw }
    }

    /// `PKey::Plain_Block_Size`: the plaintext block size this key supports.
    pub fn plain_block_size(&self) -> i32 {
        unsafe { generated::PKey::Plain_Block_Size(&self.raw) }
    }

    /// `PKey::Crypt_Block_Size`: the ciphertext block size (one byte larger).
    pub fn crypt_block_size(&self) -> i32 {
        unsafe { generated::PKey::Crypt_Block_Size(&self.raw) }
    }

    /// `PKey::Encrypt`: encrypt `source`, returning the ciphertext. The
    /// ciphertext is padded to a whole block, so it can be longer than the
    /// input.
    pub fn encrypt(&self, source: &[u8]) -> Vec<u8> {
        let mut dest = vec![0_u8; source.len() + self.crypt_block_size() as usize];
        let n = unsafe {
            generated::PKey::Encrypt(
                &self.raw,
                source.as_ptr().cast(),
                source.len() as i32,
                dest.as_mut_ptr().cast(),
            )
        };
        dest.truncate(n.max(0) as usize);
        dest
    }

    /// `PKey::Decrypt`: decrypt `source`, returning the plaintext.
    pub fn decrypt(&self, source: &[u8]) -> Vec<u8> {
        let mut dest = vec![0_u8; source.len() + self.crypt_block_size() as usize];
        let n = unsafe {
            generated::PKey::Decrypt(
                &self.raw,
                source.as_ptr().cast(),
                source.len() as i32,
                dest.as_mut_ptr().cast(),
            )
        };
        dest.truncate(n.max(0) as usize);
        dest
    }
}

// ---------------------------------------------------------------------------
// RandomStraw: the segment the encryption side draws its session key from.
// ---------------------------------------------------------------------------

/// A random-data straw segment. Only the encrypting side draws from it.
pub struct RandomStraw {
    raw: generated::RandomStraw,
}

impl RandomStraw {
    /// Create a segment in the cleared state (`RandomStraw()`).
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::RandomStraw::Reset(&mut raw);
        }
        Self { raw }
    }

    /// `RandomStraw::Seed_Bits_Needed`: how many seed bits are still missing.
    pub fn seed_bits_needed(&self) -> i32 {
        unsafe { generated::RandomStraw::Seed_Bits_Needed(&self.raw) }
    }

    /// `RandomStraw::Seed_Byte`: feed eight seed bits, low bit first.
    pub fn seed_byte(&mut self, byte: u8) {
        unsafe { generated::RandomStraw::Seed_Byte(&mut self.raw, byte as std::ffi::c_char) }
    }

    /// `RandomStraw::Get`: fill `out` with the next random bytes.
    pub fn get(&mut self, out: &mut [u8]) -> i32 {
        unsafe {
            generated::RandomStraw::Get(&mut self.raw, out.as_mut_ptr().cast(), out.len() as i32)
        }
    }
}

impl Default for RandomStraw {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// PKPipe: the wrapping filter.
// ---------------------------------------------------------------------------

/// A public-key pipe segment.
///
/// The `RandomStraw` it is built with must outlive the segment, exactly as the
/// C++ reference member it is lowered from does.
pub struct PKPipe {
    raw: generated::PKPipe,
    _rnd: *mut generated::RandomStraw,
}

impl PKPipe {
    /// Create a segment in the given direction, drawing its session key from
    /// `rnd` (`PKPipe::PKPipe`).
    pub fn new(control: CryptControl, rnd: &mut RandomStraw) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            let value = match control {
                CryptControl::Encrypt => generated::PKPipe_CryptControl_ENCRYPT,
                CryptControl::Decrypt => generated::PKPipe_CryptControl_DECRYPT,
            };
            generated::PKPipe::construct(&mut raw, value, &mut rnd.raw);
        }
        Self {
            raw,
            _rnd: &mut rnd.raw,
        }
    }

    /// Submit the key that wraps the session key (`PKPipe::Key`).
    ///
    /// The segment stores the pointer, exactly as the C++ object does, so the
    /// key must outlive it -- which is what `PKey const * CipherKey` means.
    pub fn key(&mut self, key: &PKey) {
        unsafe { generated::PKPipe::Key(&mut self.raw, &key.raw) }
    }

    /// Drop the submitted key: the segment becomes a pass-through.
    pub fn clear_key(&mut self) {
        unsafe { generated::PKPipe::Key(&mut self.raw, std::ptr::null()) }
    }

    /// Link this segment in front of `next` (`Pipe::Put_To`).
    ///
    /// Any segment sharing the `Pipe` prefix works, which is what the C++
    /// base-class call does.
    pub fn put_to<T>(&mut self, next: &mut T) {
        unsafe {
            let next_pipe: *mut generated::Pipe = (next as *mut T).cast();
            generated::PKPipe::put_to_shim(&mut self.raw, next_pipe);
        }
    }

    /// Same link, on a raw base pointer. Used where the target is only
    /// borrowed: the chain writes through the pointer, and the C++ `Pipe *` the
    /// base class takes is a raw pointer for exactly that reason.
    ///
    /// # Safety
    /// `next` must be null or a live segment sharing the `Pipe` prefix.
    pub unsafe fn put_to_raw(&mut self, next: *mut generated::Pipe) {
        unsafe { generated::PKPipe::put_to_shim(&mut self.raw, next) }
    }

    /// `PKPipe::Put`: push data through the chain. The first bytes out are the
    /// wrapped session key when a key is set; everything after them is
    /// blowfish-crypted payload.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::PKPipe::Put_shim(&mut self.raw, source.as_ptr().cast(), source.len() as i32)
        }
    }
}

impl Drop for PKPipe {
    fn drop(&mut self) {
        // The C++ destructor deletes the blowfish engine; the translation keeps
        // the raw allocation, so it is released here.
        unsafe {
            generated::PKPipe::destroy_shim(&mut self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// A sink pipe.
//
// `Pipe::Put` returns 0 when `ChainTo` is null, and this closure contains no
// pipe that *consumes* data. Every filter's own behaviour -- including PKPipe's
// key exchange and its blowfish payload -- is therefore unobservable without
// one, so the crate provides it. It is ordinary API, not migrated code: a
// `Pipe` whose `Kind` is `Sink` and whose `Sink` field points at the buffer to
// fill, with `pipe_dispatch_Put` routing to it like any other segment.
// ---------------------------------------------------------------------------

/// The state a sink pipe fills. Shared with the segment through a raw pointer,
/// so it is refcounted: the segment outlives any single borrow.
struct SinkState {
    data: Box<[u8]>,
    offset: usize,
    total: usize,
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
        let take = std::cmp::min(len as usize, state.data.len() - state.offset);
        std::ptr::copy_nonoverlapping(
            source.cast::<u8>(),
            state.data.as_mut_ptr().add(state.offset),
            take,
        );
        state.offset += take;
        state.total += len as usize;
        take as i32
    }
}

/// A pipe that stores what is pushed through it, then reports end-of-stream.
///
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Pipe`
/// via a prefix cast, so `raw` must be the first field at a known offset.
#[repr(C)]
pub struct SinkPipe {
    pub(crate) raw: generated::Pipe,
    state: std::rc::Rc<SinkState>,
}

impl SinkPipe {
    /// Store up to `capacity` bytes.
    pub fn new(capacity: usize) -> Self {
        let mut raw: generated::Pipe = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SinkState {
            data: vec![0_u8; capacity].into(),
            offset: 0,
            total: 0,
        });

        // The segment holds the second reference; the struct holds the
        // first, so the state lives exactly as long as the segment chain.
        raw.Sink = (std::rc::Rc::into_raw(state.clone()) as *mut SinkState).cast::<c_void>();
        raw.Kind = generated::PipeKind::Sink;

        Self { raw, state }
    }

    /// How many bytes were pushed through in total, including the ones this
    /// pipe could not store.
    pub fn pushed(&self) -> usize {
        self.state.total
    }

    /// Everything stored so far.
    pub fn stored(&self) -> &[u8] {
        &self.state.data[..self.state.offset]
    }

    /// Push bytes in directly, the way another segment would.
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::pipe_dispatch_Put(
                &mut self.raw as *mut generated::Pipe,
                source.as_ptr().cast(),
                source.len() as i32,
            )
        }
    }
}

impl Drop for SinkPipe {
    fn drop(&mut self) {
        if !self.raw.Sink.is_null() {
            // Release the segment's reference; the struct's own `Rc` keeps the
            // state alive until this drop finishes.
            unsafe {
                std::rc::Rc::decrement_strong_count(self.raw.Sink.cast::<SinkState>());
            }
            self.raw.Sink = std::ptr::null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_pkpipe_create_encrypt(rnd: *mut RandomStraw) -> *mut PKPipe {
    match rnd.as_mut() {
        Some(r) => Box::into_raw(Box::new(PKPipe::new(CryptControl::Encrypt, r))),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_pkpipe_create_decrypt(rnd: *mut RandomStraw) -> *mut PKPipe {
    match rnd.as_mut() {
        Some(r) => Box::into_raw(Box::new(PKPipe::new(CryptControl::Decrypt, r))),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_pkpipe_destroy(handle: *mut PKPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `PKPipe::Key`.
///
/// # Safety
/// `handle` must be live and `key` a live `PKey`, or null to detach the key.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_key(handle: *mut PKPipe, key: *mut PKey) {
    if let Some(s) = handle.as_mut() {
        match key.as_ref() {
            Some(k) => s.key(k),
            None => s.clear_key(),
        }
    }
}

/// `PKPipe::Put`.
///
/// # Safety
/// `handle` must be live, `source` readable for `slen` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_put(
    handle: *mut PKPipe,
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

/// Create a sink pipe with room for `capacity` bytes.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_pkpipe_sink_create(capacity: i32) -> *mut SinkPipe {
    Box::into_raw(Box::new(SinkPipe::new(capacity.max(0) as usize)))
}

/// Link a pipe in front of a sink pipe.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_attach_sink(handle: *mut PKPipe, sink: *mut SinkPipe) {
    if let (Some(s), Some(src)) = (handle.as_mut(), sink.as_ref()) {
        // Both segments share the `Pipe` prefix, so the link is made on the
        // base -- exactly what `Pipe::Put_To` does.
        let sink_pipe: *mut generated::Pipe = (&src.raw as *const generated::Pipe).cast_mut();
        unsafe { s.put_to_raw(sink_pipe) };
    }
}

/// Bytes a sink pipe has stored.
///
/// # Safety
/// `handle` must be a live sink pipe, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_sink_stored(handle: *const SinkPipe) -> i32 {
    handle.as_ref().map_or(0, |s| s.stored().len() as i32)
}

/// Copy what a sink pipe has stored into `dest`.
///
/// # Safety
/// `handle` must be a live sink pipe and `dest` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_sink_copy(
    handle: *const SinkPipe,
    dest: *mut c_void,
    capacity: i32,
) -> i32 {
    match handle.as_ref() {
        Some(s) => {
            let take = std::cmp::min(capacity.max(0) as usize, s.stored().len());
            std::ptr::copy_nonoverlapping(s.stored().as_ptr(), dest.cast::<u8>(), take);
            take as i32
        }
        None => 0,
    }
}

/// Link `this` in front of another pipe segment of any type derived from or
/// equal to `Pipe` (`Pipe::Put_To`), so the C++ side can build the same shape
/// it builds natively.
///
/// # Safety
/// Both handles must be live pipe segments.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_attach_segment(handle: *mut PKPipe, other: *mut c_void) {
    if let Some(s) = handle.as_mut() {
        s.put_to(&mut *(other.cast::<u8>()));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_pkpipe_rnd_create() -> *mut RandomStraw {
    Box::into_raw(Box::new(RandomStraw::new()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_pkpipe_rnd_destroy(handle: *mut RandomStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `RandomStraw::Seed_Byte`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_rnd_seed_byte(handle: *mut RandomStraw, byte: u8) {
    if let Some(r) = handle.as_mut() {
        r.seed_byte(byte);
    }
}

/// `RandomStraw::Seed_Bits_Needed`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_rnd_seed_bits_needed(handle: *const RandomStraw) -> i32 {
    handle.as_ref().map_or(0, |r| r.seed_bits_needed())
}

/// Build a key from its DER-encoded exponent and modulus.
///
/// # Safety
/// Both buffers must be readable for their lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_pkey_create(
    exponent: *const c_void,
    exponent_len: i32,
    modulus: *const c_void,
    modulus_len: i32,
) -> *mut PKey {
    let exp = std::slice::from_raw_parts(exponent.cast::<u8>(), exponent_len as usize);
    let mod_ = std::slice::from_raw_parts(modulus.cast::<u8>(), modulus_len as usize);
    Box::into_raw(Box::new(PKey::from_der(exp, mod_)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_pkpipe_pkey_destroy(handle: *mut PKey) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `PKey::Plain_Block_Size`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_pkey_plain_block_size(handle: *const PKey) -> i32 {
    handle.as_ref().map_or(0, |k| k.plain_block_size())
}

/// `PKey::Encrypt`.
///
/// # Safety
/// `handle` must be live, `source` readable for `slen` bytes and `dest`
/// writable for the ciphertext.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_pkey_encrypt(
    handle: *const PKey,
    source: *const c_void,
    slen: i32,
    dest: *mut c_void,
) -> i32 {
    match handle.as_ref() {
        Some(k) => {
            let src = std::slice::from_raw_parts(source.cast::<u8>(), slen as usize);
            let out = k.encrypt(src);
            let n = out.len();
            std::ptr::copy_nonoverlapping(out.as_ptr(), dest.cast::<u8>(), n);
            n as i32
        }
        None => 0,
    }
}

/// `PKey::Decrypt`.
///
/// # Safety
/// `handle` must be live, `source` readable for `slen` bytes and `dest`
/// writable for the plaintext.
#[no_mangle]
pub unsafe extern "C" fn cnc_pkpipe_pkey_decrypt(
    handle: *const PKey,
    source: *const c_void,
    slen: i32,
    dest: *mut c_void,
) -> i32 {
    match handle.as_ref() {
        Some(k) => {
            let src = std::slice::from_raw_parts(source.cast::<u8>(), slen as usize);
            let out = k.decrypt(src);
            let n = out.len();
            std::ptr::copy_nonoverlapping(out.as_ptr(), dest.cast::<u8>(), n);
            n as i32
        }
        None => 0,
    }
}
