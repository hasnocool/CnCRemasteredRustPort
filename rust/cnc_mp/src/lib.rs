//! Multiple-precision arithmetic from `REDALERT/MP.CPP`.
//!
//! This is the largest slice so far (2,348 lines of generated Rust) and the one
//! that needed the most normaliser work. Every fix it needed is generic and
//! lives in `tools/normalize_cpp2rust.py` rather than in a per-module patch:
//!
//! * `straw.cpp` is a second translation unit in the closure, because
//!   `Straw::Get_From` is defined there and only declared in `straw.h`.
//! * cpp2rust lowers `*--ptr` in three different broken shapes
//!   (`*(*p.prefix_dec())`, `*p.prefix_dec()`, `*(*p).prefix_dec()`), all routed
//!   through the `PrefixDeref` helper in `cnc_support`.
//! * `libc::bsearch` and the `<ctype.h>` predicates map onto `cnc_support`'s
//!   libc shim.
//!
//! The numbers themselves are little-endian arrays of 64-bit digits with a
//! separate sign encoding, so the public API here is a thin, safe wrapper over
//! the raw pointer entry points.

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

/// The full C ABI surface: one `cnc_mp_<xmp-name>` symbol per generated
/// `XMP_*` function. Written by `tools/gen_mp_abi.py`.
mod abi;

/// A multiple-precision integer: `precision` little-endian 64-bit digits.
///
/// The original stores the sign in the top digit, so `XMP_Is_Negative` is what
/// a caller must consult rather than looking at the array directly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mp {
    digits: Vec<u64>,
}

impl Mp {
    /// Create a number of `precision` digits, initialised to `value`.
    ///
    /// `XMP_Init` zeroes every digit and stores `value` in digit 0, exactly as
    /// the original does.
    pub fn new(value: u64, precision: usize) -> Self {
        let mut digits = vec![0u64; precision];
        unsafe { generated::XMP_Init_25(digits.as_mut_ptr(), value, precision as i32) };
        Self { digits }
    }

    /// `XMP_Digits_To_Bits`.
    pub fn digits_to_bits(digits: i32) -> i32 {
        unsafe { generated::XMP_Digits_To_Bits_1(digits) }
    }

    /// `XMP_Bits_To_Digits`.
    pub fn bits_to_digits(bits: i32) -> i32 {
        unsafe { generated::XMP_Bits_To_Digits_2(bits) }
    }

    /// `XMP_Bits_To_Mask`.
    pub fn bits_to_mask(bits: i32) -> u64 {
        unsafe { generated::XMP_Bits_To_Mask_3(bits) }
    }

    /// `XMP_DER_Length_Encode`: returns the header bytes and their count.
    pub fn der_length_encode(length: u64) -> (Vec<u8>, i32) {
        let mut buffer = [0u8; 16];
        let len = unsafe { generated::XMP_DER_Length_Encode_10(length, buffer.as_mut_ptr()) };
        (buffer[..len as usize].to_vec(), len)
    }

    /// `XMP_DER_Encode`: returns the DER INTEGER bytes and their count.
    pub fn der_encode(&self) -> (Vec<u8>, i32) {
        let mut buffer = vec![0u8; self.precision() * 8 + 8];
        let len = unsafe {
            generated::XMP_DER_Encode_11(
                self.digits.as_ptr(),
                buffer.as_mut_ptr(),
                self.precision() as i32,
            )
        };
        (buffer[..len as usize].to_vec(), len)
    }

    /// `XMP_DER_Decode` into a caller-provided digit array.
    pub fn der_decode_into(input: &[u8], out: &mut [u64]) {
        unsafe { generated::XMP_DER_Decode_13(out.as_mut_ptr(), input.as_ptr(), out.len() as i32) }
    }

    /// `XMP_Encode(to, tobytes, from, precision)`: big-endian bytes,
    /// sign-filled to the requested width. Returns the bytes and the count.
    pub fn encode_to(&self, tobytes: u32) -> (Vec<u8>, u32) {
        let mut buffer = vec![0u8; tobytes as usize];
        let written = unsafe {
            generated::XMP_Encode_15(
                buffer.as_mut_ptr(),
                tobytes,
                self.digits.as_ptr(),
                self.precision() as i32,
            )
        };
        (buffer[..written as usize].to_vec(), written)
    }

    /// `XMP_Inc`, into a fresh number.
    pub fn inc(&self) -> Mp {
        let mut result = self.clone_digits();
        unsafe { generated::XMP_Inc_17(result.digits.as_mut_ptr(), result.precision() as i32) };
        result
    }

    /// `XMP_Dec`, into a fresh number.
    pub fn dec(&self) -> Mp {
        let mut result = self.clone_digits();
        unsafe { generated::XMP_Dec_18(result.digits.as_mut_ptr(), result.precision() as i32) };
        result
    }

    /// `XMP_Neg` (two's complement), into a fresh number.
    pub fn neg(&self) -> Mp {
        let mut result = self.clone_digits();
        unsafe { generated::XMP_Neg_19(result.digits.as_mut_ptr(), result.precision() as i32) };
        result
    }

    fn clone_digits(&self) -> Mp {
        Self {
            digits: self.digits.clone(),
        }
    }

    /// Create from a little-endian digit array, exactly as stored.
    pub fn from_digits(digits: Vec<u64>) -> Self {
        Self { digits }
    }

    pub fn digits(&self) -> &[u64] {
        &self.digits
    }

    pub fn precision(&self) -> usize {
        self.digits.len()
    }

    /// Whether the stored value is negative (the top digit's sign bit).
    pub fn is_negative(&self) -> bool {
        unsafe { generated::XMP_Is_Negative_4(self.digits.as_ptr(), self.digits.len() as i32) }
    }

    /// The number of significant bits.
    pub fn count_bits(&self) -> u32 {
        unsafe { generated::XMP_Count_Bits_26(self.digits.as_ptr(), self.digits.len() as i32) }
    }

    /// The number of significant bytes.
    pub fn count_bytes(&self) -> i32 {
        unsafe { generated::XMP_Count_Bytes_27(self.digits.as_ptr(), self.digits.len() as i32) }
    }

    /// `-1`, `0` or `1`, the original's three-way comparison.
    pub fn compare(&self, other: &Mp) -> i32 {
        unsafe {
            generated::XMP_Compare_29(
                self.digits.as_ptr(),
                other.digits.as_ptr(),
                self.digits.len() as i32,
            )
        }
    }

    /// `self + other`, written into a fresh number of the same precision.
    pub fn add(&self, other: &Mp) -> Mp {
        let mut result = Mp::new(0, self.precision());
        unsafe {
            generated::XMP_Add_30(
                result.digits.as_mut_ptr(),
                self.digits.as_ptr(),
                other.digits.as_ptr(),
                false,
                self.precision() as i32,
            )
        };
        result
    }

    /// Add a plain integer.
    pub fn add_int(&self, value: i32) -> Mp {
        let mut result = Mp::new(0, self.precision());
        unsafe {
            generated::XMP_Add_Int_31(
                result.digits.as_mut_ptr(),
                self.digits.as_ptr(),
                value as u64,
                false,
                self.precision() as i32,
            )
        };
        result
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `XMP_Compare(left, right, precision)`.
///
/// # Safety
/// Both pointers must reference `precision` readable 64-bit digits.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_compare(
    left: *const u64,
    right: *const u64,
    precision: i32,
) -> i32 {
    generated::XMP_Compare_29(left, right, precision)
}

/// `XMP_Count_Bits(number, precision)`.
///
/// # Safety
/// `number` must reference `precision` readable 64-bit digits.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_count_bits(number: *const u64, precision: i32) -> u32 {
    generated::XMP_Count_Bits_26(number, precision)
}

/// `XMP_Is_Negative(number, precision)`.
///
/// # Safety
/// `number` must reference `precision` readable 64-bit digits.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_is_negative(number: *const u64, precision: i32) -> bool {
    generated::XMP_Is_Negative_4(number, precision)
}

// ---------------------------------------------------------------------------
// Bare straws for the `Straw &` entry points.
//
// `XMP_Rabin_Miller_Test`, `XMP_Randomize` and `XMP_Is_Prime`'s RNG path take
// a `Straw &`. The closure has only the base class, whose `Get` walks the
// chain and returns 0 at its end -- exactly what a bare C++ `Straw` returns.
// These helpers let the harness build one.
// ---------------------------------------------------------------------------

/// A bare `Straw` (`ChainTo = ChainFrom = null`).
///
/// # Safety
/// The returned pointer must be released with `cnc_mp_straw_destroy`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_straw_create() -> *mut generated::Straw {
    Box::into_raw(Box::new(std::mem::zeroed()))
}

/// Destroy a straw created by `cnc_mp_straw_create`.
///
/// # Safety
/// `handle` must be a live straw, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_straw_destroy(handle: *mut generated::Straw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Straw::Get_From`.
///
/// # Safety
/// Both pointers must be live straws, or null for `pipe`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_straw_get_from(
    this: *mut generated::Straw,
    pipe: *mut generated::Straw,
) {
    if let Some(s) = this.as_mut() {
        generated::Straw::Get_From_4(s, pipe);
    }
}

/// `Straw::Get` (the base chain walk; a bare straw returns 0).
///
/// # Safety
/// `this` must be a live straw; `buffer` writable for `slen` bytes.
#[allow(clippy::only_used_in_recursion)]
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_straw_get(
    this: *mut generated::Straw,
    buffer: *mut std::ffi::c_void,
    slen: i32,
) -> i32 {
    // The generated `Straw::Get` is private to the generated module; the walk
    // is two lines, so mirror it here rather than widening the visibility.
    match this.as_mut() {
        Some(s) => {
            if !s.ChainTo.is_null() {
                return cnc_mp_straw_get(s.ChainTo, buffer, slen);
            }
            0
        }
        None => 0,
    }
}

impl Mp {
    /// `self - other`, written into a fresh number of the same precision.
    pub fn sub(&self, other: &Mp) -> Mp {
        let mut result = Mp::new(0, self.precision());
        unsafe {
            generated::XMP_Sub_32(
                result.digits.as_mut_ptr(),
                self.digits.as_ptr(),
                other.digits.as_ptr(),
                false,
                self.precision() as i32,
            )
        };
        result
    }

    /// `self * other` (unsigned), into a fresh number of the same precision.
    pub fn mul(&self, other: &Mp) -> Mp {
        let mut result = Mp::new(0, self.precision());
        unsafe {
            generated::XMP_Unsigned_Mult_34(
                result.digits.as_mut_ptr(),
                self.digits.as_ptr(),
                other.digits.as_ptr(),
                self.precision() as i32,
            )
        };
        result
    }

    /// `self / other` (unsigned); returns `(quotient, remainder)`.
    pub fn div(&self, other: &Mp) -> (Mp, Mp) {
        let mut quotient = Mp::new(0, self.precision());
        let mut remainder = Mp::new(0, self.precision());
        unsafe {
            generated::XMP_Unsigned_Div_39(
                remainder.digits.as_mut_ptr(),
                quotient.digits.as_mut_ptr(),
                self.digits.as_ptr(),
                other.digits.as_ptr(),
                self.precision() as i32,
            )
        };
        (quotient, remainder)
    }

    /// `base^exponent mod modulus`, into a fresh number.
    pub fn exponent_mod(&self, exponent: &Mp, modulus: &Mp) -> Mp {
        let mut result = Mp::new(0, self.precision());
        unsafe {
            generated::xmp_exponent_mod_61(
                result.digits.as_mut_ptr(),
                self.digits.as_ptr(),
                exponent.digits.as_ptr(),
                modulus.digits.as_ptr(),
                self.precision() as i32,
            )
        };
        result
    }

    /// `XMP_Is_Prime`.
    pub fn is_prime(&self) -> bool {
        unsafe { generated::XMP_Is_Prime_70(self.digits.as_ptr(), self.digits.len() as i32) }
    }

    /// `XMP_Inverse_A_Mod_B`, into a fresh number.
    pub fn inverse_mod(&self, modulus: &Mp) -> Mp {
        let mut result = Mp::new(0, self.precision());
        unsafe {
            generated::XMP_Inverse_A_Mod_B_41(
                result.digits.as_mut_ptr(),
                self.digits.as_ptr(),
                modulus.digits.as_ptr(),
                self.precision() as i32,
            )
        };
        result
    }
}
