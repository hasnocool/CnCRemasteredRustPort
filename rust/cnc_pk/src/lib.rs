//! `PKey` from `REDALERT/PK.CPP` / `PK.H`.
//!
//! The public-key primitive the game's streams are built on: a modulus and an
//! exponent stored in `Int<64>`, and the two block loops that raise each block
//! to the exponent modulo the modulus. `PKey::Generate` is compiled out of the
//! shipped source (`PK.CPP:245-320`, inside `#if (0)`), so a key arrives
//! DER-encoded, which is the shape `from_der` takes.
//!
//! The closure is `pk.cpp`, `int.cpp` (the template statics), `mp.cpp` (the
//! long-precision engine) and `straw.cpp` (`XMP_Randomize` calls
//! `Straw::Get`). `digit` is pinned to `uint32_t` by
//! `tools/prepare_pk_digits.py`: on this host `unsigned long` is 64 bits, and
//! the engine's `precision * sizeof(digit)` arithmetic assumes 32, so an
//! unpinned build decodes the modulus to the wrong width.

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

/// A public or private RSA key and the block protocol that goes with it.
///
/// The original has a default constructor (`Modulus(0), Exponent(0),
/// BitPrecision(0)`) and a DER constructor; `from_der` is the DER one, which
/// is the only way in because key generation is compiled out.
pub struct PKey {
    raw: generated::PKey,
}

impl PKey {
    /// `PKey::PKey(void)`: the default constructor, `Modulus(0)`,
    /// `Exponent(0)`, `BitPrecision(0)`. A zero key has no block size until a
    /// modulus is decoded into it.
    pub fn new() -> Self {
        Self {
            raw: generated::PKey::default(),
        }
    }

    /// `PKey::PKey(void const * exponent, void const * modulus)`: decode both
    /// DER integers and derive the block size from the modulus.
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

    /// `PKey::Generate`: the shipped body is inside `#if (0)`
    /// (`PK.CPP:197-256`), so the compiled function only names its
    /// out-parameters and leaves both keys untouched. The random source the
    /// original takes is unused by that body, so the typed API takes none.
    pub fn generate(bits: i32, fast: &mut PKey, slow: &mut PKey) {
        unsafe {
            generated::PKey::Generate(std::ptr::null_mut(), bits, &mut fast.raw, &mut slow.raw)
        }
    }

    /// `PKey::Fast_Exponent`: the public exponent every fast key uses.
    pub fn fast_exponent() -> u32 {
        unsafe { generated::PKey::Fast_Exponent() }
    }

    /// `PKey::Plain_Block_Size`: `(BitPrecision-1)/8`.
    pub fn plain_block_size(&self) -> i32 {
        unsafe { generated::PKey::Plain_Block_Size(&self.raw) }
    }

    /// `PKey::Crypt_Block_Size`: one byte larger than the plaintext block.
    pub fn crypt_block_size(&self) -> i32 {
        unsafe { generated::PKey::Crypt_Block_Size(&self.raw) }
    }

    /// `PKey::Block_Count`: how many whole plaintext blocks fit in `length`.
    pub fn block_count(&self, plaintext_length: i32) -> i32 {
        unsafe { generated::PKey::Block_Count(&self.raw, plaintext_length) }
    }

    /// `PKey::Encode_Modulus`: DER-encode the modulus.
    pub fn encode_modulus(&self) -> Vec<u8> {
        self.encode_with(generated::PKey::Encode_Modulus)
    }

    /// `PKey::Encode_Exponent`: DER-encode the exponent.
    pub fn encode_exponent(&self) -> Vec<u8> {
        self.encode_with(generated::PKey::Encode_Exponent)
    }

    fn encode_with(
        &self,
        encode: unsafe fn(*const generated::PKey, *mut c_void) -> i32,
    ) -> Vec<u8> {
        let mut buffer = vec![0_u8; self.crypt_block_size().max(0) as usize + 8];
        let n = unsafe { encode(&self.raw, buffer.as_mut_ptr().cast()) };
        buffer.truncate(n.max(0) as usize);
        buffer
    }

    /// `PKey::Decode_Modulus`: replace the modulus and re-derive the block size.
    pub fn decode_modulus(&mut self, der: &[u8]) {
        unsafe { generated::PKey::Decode_Modulus(&mut self.raw, der.as_ptr() as *mut c_void) }
    }

    /// `PKey::Decode_Exponent`: replace the exponent.
    pub fn decode_exponent(&mut self, der: &[u8]) {
        unsafe { generated::PKey::Decode_Exponent(&mut self.raw, der.as_ptr() as *mut c_void) }
    }

    /// `PKey::Encrypt`: process whole plaintext blocks. A partial trailing
    /// block is left unprocessed, exactly as the original does.
    pub fn encrypt(&self, source: &[u8]) -> Vec<u8> {
        let mut dest = vec![0_u8; source.len() + self.crypt_block_size().max(0) as usize];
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

    /// `PKey::Decrypt`: process whole ciphertext blocks.
    pub fn decrypt(&self, source: &[u8]) -> Vec<u8> {
        let mut dest = vec![0_u8; source.len() + self.crypt_block_size().max(0) as usize];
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

impl Default for PKey {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI: what the differential harness drives.
// ---------------------------------------------------------------------------

/// Build a key from DER-encoded exponent and modulus.
///
/// # Safety
/// Both buffers must be readable for their stated lengths.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_create(
    exponent: *const c_void,
    exponent_len: i32,
    modulus: *const c_void,
    modulus_len: i32,
) -> *mut PKey {
    let exp = std::slice::from_raw_parts(exponent.cast::<u8>(), exponent_len as usize);
    let mod_ = std::slice::from_raw_parts(modulus.cast::<u8>(), modulus_len as usize);
    Box::into_raw(Box::new(PKey::from_der(exp, mod_)))
}

/// `PKey::PKey(void)`: a default key with no modulus decoded yet.
#[no_mangle]
pub extern "C" fn cnc_pk_pkey_new() -> *mut PKey {
    Box::into_raw(Box::new(PKey::new()))
}

/// # Safety
/// `handle` must come from [`cnc_pk_pkey_create`] and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_destroy(handle: *mut PKey) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `PKey::Fast_Exponent`.
#[no_mangle]
pub extern "C" fn cnc_pk_pkey_fast_exponent() -> u32 {
    PKey::fast_exponent()
}

/// `PKey::Generate`: the shipped body is inside `#if (0)` (`PK.CPP:245-320`),
/// so the compiled function only names its out-parameters. There is no random
/// source to take: the parameter is unused by the live body.
///
/// # Safety
/// Both key handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_generate(bits: i32, fast: *mut PKey, slow: *mut PKey) {
    if let (Some(fast), Some(slow)) = (fast.as_mut(), slow.as_mut()) {
        generated::PKey::Generate(
            std::ptr::null_mut(),
            bits,
            &mut fast.raw as *mut generated::PKey,
            &mut slow.raw as *mut generated::PKey,
        );
    }
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_plain_block_size(handle: *const PKey) -> i32 {
    handle.as_ref().map_or(0, |k| k.plain_block_size())
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_crypt_block_size(handle: *const PKey) -> i32 {
    handle.as_ref().map_or(0, |k| k.crypt_block_size())
}

/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_block_count(handle: *const PKey, length: i32) -> i32 {
    handle.as_ref().map_or(0, |k| k.block_count(length))
}

/// `PKey::Encrypt`.
///
/// # Safety
/// `handle` live, `source` readable for `slen` bytes, `dest` writable for the
/// whole ciphertext.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_encrypt(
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
/// `handle` live, `source` readable for `slen` bytes, `dest` writable for the
/// whole plaintext.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_decrypt(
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

/// # Safety
/// `handle` live; `dest` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_encode_modulus(
    handle: *const PKey,
    dest: *mut c_void,
    capacity: i32,
) -> i32 {
    encode_into(handle, dest, capacity, PKey::encode_modulus)
}

/// # Safety
/// `handle` live; `dest` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_encode_exponent(
    handle: *const PKey,
    dest: *mut c_void,
    capacity: i32,
) -> i32 {
    encode_into(handle, dest, capacity, PKey::encode_exponent)
}

unsafe fn encode_into(
    handle: *const PKey,
    dest: *mut c_void,
    capacity: i32,
    encode: fn(&PKey) -> Vec<u8>,
) -> i32 {
    let Some(key) = handle.as_ref() else { return 0 };
    let bytes = encode(key);
    if bytes.len() > capacity.max(0) as usize {
        return 0;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest.cast::<u8>(), bytes.len());
    bytes.len() as i32
}

/// # Safety
/// `handle` live; `der` readable for the DER integer it starts with.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_decode_modulus(handle: *mut PKey, der: *const c_void) {
    if let Some(key) = handle.as_mut() {
        // The DER header carries the length; the decoder reads it from the
        // buffer, so the slice only has to cover the tag byte.
        let bytes = der.cast::<u8>();
        key.decode_modulus(std::slice::from_raw_parts(bytes, 1));
    }
}

/// # Safety
/// `handle` live; `der` readable for the DER integer it starts with.
#[no_mangle]
pub unsafe extern "C" fn cnc_pk_pkey_decode_exponent(handle: *mut PKey, der: *const c_void) {
    if let Some(key) = handle.as_mut() {
        let bytes = der.cast::<u8>();
        key.decode_exponent(std::slice::from_raw_parts(bytes, 1));
    }
}
