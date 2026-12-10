//! Reference-value tests for `cnc_mp`.
//!
//! Every expected value is either (a) computed by hand from the original C++ in
//! `MP.CPP`/`MP.H` where the algorithm is digit-width agnostic, or (b) taken
//! from the compiled C++ reference itself (same build the differential harness
//! uses) where it is not, and marked as such.
//!
//! The width caveat in one paragraph: the original targets 32-bit `digit`s, and
//! the modular family (`XMP_Prepare_Modulus` and everything above it) walks its
//! operands in 16-bit sub-units, assuming one digit is two of them. This
//! translation (and the Linux-compiled reference) use 64-bit digits, so in that
//! family both sides see half the bytes per digit that the algorithm was
//! written for. Both sides therefore agree with each other and disagree with
//! schoolbook arithmetic -- those cases are pinned at the *reference* value,
//! which is what a translation must reproduce. Values below 2^64 (significance 1)
//! additionally make `XMP_Prepare_Modulus` read one digit before its scratch
//! array: defined garbage in C++, a panic here, so they are out of the
//! testable domain and the harness says so too.

// `XMP_Prepare_Modulus` writes five process-wide globals (`_modulus_shift`,
// `_reciprical_high_digit`, ... and the rest) that the whole modular family
// above it -- `xmp_exponent_mod`, `XMP_Inverse_A_Mod_B`, `XMP_Mod_Mult` --
// reads. So the tests that drive those functions cannot run concurrently: one
// preparing (2^64+3) while another expects (2^64+13) reads the wrong modulus.
// They serialise on this lock, which is the same discipline the `OnceLock`
// statics inside the generated code use.
use std::sync::Mutex;

/// Serialises the tests that share the module's modulus state.
static MODULUS_LOCK: Mutex<()> = Mutex::new(());

/// Run one test body with the modulus state locked.
fn with_modulus<R>(body: impl FnOnce() -> R) -> R {
    // A poisoned lock means the last such test panicked, which is itself a
    // failure; recovering keeps the rest of the suite reporting.
    let guard = MODULUS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = body();
    drop(guard);
    out
}

use cnc_mp::Mp;

// ---------------------------------------------------------------------------
// The bit/digit conversions are inlines in mp.h -- width agnostic except for
// the sign extension quirk in Bits_To_Mask.
// ---------------------------------------------------------------------------

#[test]
fn digits_to_bits_is_a_left_shift_by_five() {
    // `digits << LOG_UNITSIZE` with LOG_UNITSIZE == 5.
    assert_eq!(Mp::digits_to_bits(0), 0);
    assert_eq!(Mp::digits_to_bits(1), 32);
    assert_eq!(Mp::digits_to_bits(4), 128);
}

#[test]
fn bits_to_digits_rounds_up() {
    // `(bits + 31) / 32`.
    assert_eq!(Mp::bits_to_digits(0), 0);
    assert_eq!(Mp::bits_to_digits(1), 1);
    assert_eq!(Mp::bits_to_digits(31), 1);
    assert_eq!(Mp::bits_to_digits(32), 1);
    assert_eq!(Mp::bits_to_digits(33), 2);
}

#[test]
fn bits_to_mask_sign_extends_through_32_bit_int() {
    // `bits == 0 ? 0 : 1 << ((bits-1) % 32)` -- but the literal `1` is a
    // 32-bit `int`, so bit 31 sets the sign bit and the conversion to the
    // 64-bit digit sign-extends. Verified against the compiled reference;
    // a "clean" 0x80000000 would be the wrong answer here.
    assert_eq!(Mp::bits_to_mask(0), 0);
    assert_eq!(Mp::bits_to_mask(1), 1);
    assert_eq!(Mp::bits_to_mask(5), 1 << 4);
    assert_eq!(Mp::bits_to_mask(32), 0xFFFF_FFFF_8000_0000);
    assert_eq!(Mp::bits_to_mask(33), 1);
}

// ---------------------------------------------------------------------------
// DER encoding: 0x02, length header, big-endian magnitude.
// ---------------------------------------------------------------------------

#[test]
fn der_length_encode_uses_byte_precision_headers() {
    // <= SCHAR_MAX: one byte. Longer: 0x80 | _Byte_Precision(value), then the
    // big-endian bytes. _Byte_Precision(128) is 1 (0x80 fits in one byte), so
    // 128 takes a two-byte form, not the three-byte DER-minimal one.
    assert_eq!(Mp::der_length_encode(5), (vec![5], 1));
    assert_eq!(Mp::der_length_encode(127), (vec![127], 1));
    assert_eq!(Mp::der_length_encode(128), (vec![0x81, 0x80], 2));
    assert_eq!(Mp::der_length_encode(1000), (vec![0x82, 0x03, 0xE8], 3));
}

#[test]
fn der_encode_then_decode_round_trips() {
    // 1 with precision 2: DER INTEGER 01.
    let one = Mp::from_digits(vec![1, 0]);
    let (bytes, len) = one.der_encode();
    assert_eq!(&bytes[..len as usize], &[0x02, 0x01, 0x01]);

    // 0x0100 with precision 2: DER INTEGER 01 00.
    let value = Mp::from_digits(vec![0x100, 0]);
    let (bytes, len) = value.der_encode();
    assert_eq!(&bytes[..len as usize], &[0x02, 0x02, 0x01, 0x00]);

    // Decoding the 0x0100 encoding back at precision 2 reproduces the digits.
    let mut out = vec![0u64; 2];
    Mp::der_decode_into(&bytes[..len as usize], &mut out);
    assert_eq!(out, vec![0x100, 0]);
}

// ---------------------------------------------------------------------------
// Encode: big-endian bytes, sign-filled to the requested width.
// ---------------------------------------------------------------------------

#[test]
fn encode_is_big_endian_and_sign_fills() {
    // 1 with precision 2, 4 bytes: filler 0x00 then 00 00 00 01.
    let one = Mp::from_digits(vec![1, 0]);
    let (bytes, written) = one.encode_to(4);
    assert_eq!(written, 4);
    assert_eq!(bytes, vec![0x00, 0x00, 0x00, 0x01]);

    // -1 (every digit 0xFF), 2 bytes: all filler.
    let minus_one = Mp::from_digits(vec![0xFFFF_FFFF_FFFF_FFFF; 2]);
    let (bytes, written) = minus_one.encode_to(2);
    assert_eq!(written, 2);
    assert_eq!(bytes, vec![0xFF, 0xFF]);
}

// ---------------------------------------------------------------------------
// Arithmetic. These routines are digit-width agnostic, so the expectations are
// hand-computed from the C++ algorithms.
// ---------------------------------------------------------------------------

#[test]
fn add_sub_mul_div_match_hand_computed_values() {
    // 2^64 + 1, precision 2: digits [1, 1].
    let big = Mp::from_digits(vec![1, 1]);
    let two = Mp::from_digits(vec![2, 0]);
    let four = Mp::from_digits(vec![4, 0]);

    assert_eq!(big.add(&big).digits(), &vec![2, 2]); // 2^65 + 2
    assert_eq!(big.sub(&two).digits(), &vec![0xFFFF_FFFF_FFFF_FFFF, 0]); // 2^64 - 1
    assert_eq!(two.mul(&two).digits(), &vec![4, 0]);

    let (quotient, remainder) = four.div(&two);
    assert_eq!(quotient.digits(), &vec![2, 0]);
    assert_eq!(remainder.digits(), &vec![0, 0]);

    // 5 / 3 = 1 remainder 2 (verified against the reference at precision 2).
    let five = Mp::from_digits(vec![5, 0]);
    let three = Mp::from_digits(vec![3, 0]);
    let (quotient, remainder) = five.div(&three);
    assert_eq!(quotient.digits(), &vec![1, 0]);
    assert_eq!(remainder.digits(), &vec![2, 0]);
}

#[test]
fn compare_orders_magnitudes() {
    let zero = Mp::from_digits(vec![0, 0]);
    let one = Mp::from_digits(vec![1, 0]);
    let big = Mp::from_digits(vec![0, 1]); // 2^64
    assert_eq!(zero.compare(&zero), 0);
    assert_eq!(one.compare(&zero), 1);
    assert_eq!(zero.compare(&big), -1);
    assert_eq!(big.compare(&one), 1);
}

#[test]
fn inc_dec_neg_follow_the_digit_encoding() {
    // 0xFFFF...F + 1 at precision 2 carries into the next digit.
    let max_low = Mp::from_digits(vec![0xFFFF_FFFF_FFFF_FFFF, 0]);
    let inc = Mp::inc(&max_low);
    assert_eq!(inc.digits(), &vec![0, 1]);

    let dec = Mp::dec(&inc);
    assert_eq!(dec.digits(), &vec![0xFFFF_FFFF_FFFF_FFFF, 0]);

    // Negate 1 at precision 2: two's complement across all digits.
    let one = Mp::from_digits(vec![1, 0]);
    let neg = Mp::neg(&one);
    assert!(neg.is_negative());
    // Negating back returns to the original.
    assert_eq!(neg.neg().digits(), &vec![1, 0]);
}

// ---------------------------------------------------------------------------
// The modular family. All values below are pinned from the compiled C++
// reference (the same build the differential harness links), not from
// schoolbook arithmetic -- see the width caveat at the top. Moduli need
// significance >= 2 (top digit non-zero) to stay out of the reference's
// out-of-bounds read in `XMP_Prepare_Modulus`.
// ---------------------------------------------------------------------------

/// `2^64 + 3`: significance 2, odd, the smallest modulus in the testable domain.
const MOD_2P64_3: u64 = 3; // low digit; high digit is 1

#[test]
fn exponent_mod_matches_the_compiled_reference() {
    with_modulus(|| {
        // 7^20 mod (2^64+13), precision 2 -- reference value.
        let seven = Mp::from_digits(vec![7, 0]);
        let twenty = Mp::from_digits(vec![20, 0]);
        let modulus = Mp::from_digits(vec![13, 1]);
        assert_eq!(
            seven.exponent_mod(&twenty, &modulus).digits(),
            &vec![0x011B_7AA4_B87E_16E1, 0]
        );

        // (2^64-1)^2 mod (2^64+3) -- reference value (schoolbook says 16; the
        // 16-bit sub-unit walking on 64-bit digits is what both sides run).
        let base = Mp::from_digits(vec![0xFFFF_FFFF_FFFF_FFFF, 0]);
        let two = Mp::from_digits(vec![2, 0]);
        let modulus = Mp::from_digits(vec![MOD_2P64_3, 1]);
        assert_eq!(
            base.exponent_mod(&two, &modulus).digits(),
            &vec![0xFFFF_FFFD_0003_0007, 0xFFFF_FFFF_FFFF_FFFD]
        );

        // x^0 mod m == 1: the early return runs before Prepare_Modulus, so this is
        // exact at any precision.
        let zero = Mp::from_digits(vec![0]);
        let three = Mp::from_digits(vec![3]);
        let seven = Mp::from_digits(vec![7]);
        assert_eq!(three.exponent_mod(&zero, &seven).digits(), &vec![1]);
    });
}

#[test]
fn inverse_mod_matches_the_compiled_reference() {
    with_modulus(|| {
        // inv(5) mod (2^64+3) -- reference value 0x33333334 (schoolbook says
        // 3689348814741910324; same sub-unit artifact as above).
        let five = Mp::from_digits(vec![5, 0]);
        let modulus = Mp::from_digits(vec![MOD_2P64_3, 1]);
        assert_eq!(five.inverse_mod(&modulus).digits(), &vec![0x3333_3334, 0]);
    });
}

#[test]
fn mod_mult_matches_the_compiled_reference() {
    with_modulus(|| {
        // (2^64-1)*(2^64-2) mod (2^64+3) after Prepare_Modulus -- reference value.
        // Driven through the C ABI, which is the crate's public surface.
        extern "C" {
            fn cnc_mp_xmp_prepare_modulus_57(n: *const u64, precision: i32) -> i32;
            fn cnc_mp_xmp_mod_mult_58(
                prod: *mut u64,
                a: *const u64,
                b: *const u64,
                precision: i32,
            ) -> i32;
            fn cnc_mp_xmp_mod_mult_clear_60(precision: i32);
        }
        let a = Mp::from_digits(vec![0xFFFF_FFFF_FFFF_FFFF, 0]);
        let b = Mp::from_digits(vec![0xFFFF_FFFF_FFFF_FFFE, 0]);
        let modulus = Mp::from_digits(vec![MOD_2P64_3, 1]);
        unsafe {
            let precision = 2i32;
            assert_eq!(
                cnc_mp_xmp_prepare_modulus_57(modulus.digits().as_ptr(), precision),
                0
            );
            let mut prod = vec![0u64; 2];
            cnc_mp_xmp_mod_mult_58(
                prod.as_mut_ptr(),
                a.digits().as_ptr(),
                b.digits().as_ptr(),
                precision,
            );
            cnc_mp_xmp_mod_mult_clear_60(precision);
            assert_eq!(prod, vec![0xFFFF_FFFD_0003_0008, 0xFFFF_FFFF_FFFF_FFFC]);
        }
    });
}

// ---------------------------------------------------------------------------
// Primality. Two documented behaviours of the original on a 64-bit-digit
// build: the small-prime bsearch dereferences the *pointer* as the key
// (`bsearch(&candidate, ...)` against a comparator that reads
// `*(unsigned short *)pkey`), so the fast path never fires; and candidates
// below 2^64 (significance 1) are out of the testable domain. Both sides
// therefore report every candidate in this table as composite, and the
// differential harness pins the same values against the compiled reference.
// ---------------------------------------------------------------------------

#[test]
fn is_prime_matches_the_compiled_reference() {
    let prime = |hi: u64, lo: u64| Mp::from_digits(vec![lo, hi]);

    assert!(!prime(0, 2).is_prime(), "the even check runs first");
    assert!(!prime(0, 9).is_prime(), "small divisor 3");
    assert!(!prime(2, 13).is_prime(), "2^65+13, small divisor 3");
    // 2^65 + 0x83 -- a real prime, and both sides still report composite
    // (Fermat never confirms anything on a 64-bit-digit build). Pinned from
    // the reference.
    assert!(!prime(2, 0x83).is_prime());
}

#[test]
fn bare_straw_randomize_produces_zero() {
    // A bare straw's Get walks the chain and returns 0 at the end, so
    // XMP_Randomize fills with zeros -- on both sides, by construction.
    extern "C" {
        fn cnc_mp_straw_create() -> *mut std::ffi::c_void;
        fn cnc_mp_straw_destroy(handle: *mut std::ffi::c_void);
        fn cnc_mp_xmp_randomize_69(
            result: *mut u64,
            rng: *mut std::ffi::c_void,
            total_bits: i32,
            precision: i32,
        );
    }
    unsafe {
        let straw = cnc_mp_straw_create();
        let mut result = vec![0xAAAA_AAAA_AAAA_AAAAu64; 2];
        cnc_mp_xmp_randomize_69(result.as_mut_ptr(), straw, 64, 2);
        cnc_mp_straw_destroy(straw);
        assert_eq!(result, vec![0, 0]);
    }
}
