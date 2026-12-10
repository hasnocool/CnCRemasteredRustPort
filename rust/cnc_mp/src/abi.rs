//! Generated C ABI for every `XMP_*` function in the `MP.CPP` translation.
//!
//! DO NOT EDIT BY HAND: `tools/gen_mp_abi.py` writes this file from
//! `src/generated.rs`. The symbol for `XMP_Add_30` is `cnc_mp_xmp_add_30` --
//! the generated name lowercased, number suffix included, so the mapping is
//! mechanical and greppable in both directions.
//!
//! The three functions that take a `Straw &` (`XMP_Rabin_Miller_Test`,
//! `XMP_Randomize`) receive it as an opaque pointer; `cnc_mp_straw_*` in
//! `lib.rs` builds bare straws for it, which reproduce the base-class
//! behaviour a caller sees when no data source is chained upstream.

#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]
use super::generated::*;
use std::ffi::c_char;

/// `XMP_Digits_To_Bits_1`.
///
/// # Safety
/// Every pointer parameter must reference `its declared length` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_digits_to_bits_1(digits: i32) -> i32 {
    super::generated::XMP_Digits_To_Bits_1(digits)
}
/// `XMP_Bits_To_Digits_2`.
///
/// # Safety
/// Every pointer parameter must reference `its declared length` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_bits_to_digits_2(bits: i32) -> i32 {
    super::generated::XMP_Bits_To_Digits_2(bits)
}
/// `XMP_Bits_To_Mask_3`.
///
/// # Safety
/// Every pointer parameter must reference `its declared length` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_bits_to_mask_3(bits: i32) -> u64 {
    super::generated::XMP_Bits_To_Mask_3(bits)
}
/// `XMP_Is_Negative_4`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_is_negative_4(r: *const u64, precision: i32) -> bool {
    super::generated::XMP_Is_Negative_4(r, precision)
}
/// `XMP_Test_Eq_Int_5`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_test_eq_int_5(r: *const u64, i: i32, p: i32) -> bool {
    super::generated::XMP_Test_Eq_Int_5(r, i, p)
}
/// `XMP_Set_Bit_7`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_set_bit_7(r: *mut u64, bit: u32) {
    super::generated::XMP_Set_Bit_7(r, bit)
}
/// `XMP_Test_Bit_8`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_test_bit_8(r: *const u64, bit: u32) -> bool {
    super::generated::XMP_Test_Bit_8(r, bit)
}
/// `XMP_DER_Length_Encode_10`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_der_length_encode_10(length: u64, output: *mut u8) -> i32 {
    super::generated::XMP_DER_Length_Encode_10(length, output)
}
/// `XMP_DER_Encode_11`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_der_encode_11(
    from: *const u64,
    output: *mut u8,
    precision: i32,
) -> i32 {
    super::generated::XMP_DER_Encode_11(from, output, precision)
}
/// `XMP_DER_Decode_13`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_der_decode_13(
    result: *mut u64,
    input: *const u8,
    precision: i32,
) {
    super::generated::XMP_DER_Decode_13(result, input, precision)
}
/// `XMP_Encode_15`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_encode_15(
    to: *mut u8,
    tobytes: u32,
    from: *const u64,
    precision: i32,
) -> u32 {
    super::generated::XMP_Encode_15(to, tobytes, from, precision)
}
/// `XMP_Encode_12`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_encode_12(
    to: *mut u8,
    from: *const u64,
    precision: i32,
) -> u32 {
    super::generated::XMP_Encode_12(to, from, precision)
}
/// `XMP_Signed_Decode_14`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_signed_decode_14(
    result: *mut u64,
    from: *const u8,
    frombytes: i32,
    precision: i32,
) {
    super::generated::XMP_Signed_Decode_14(result, from, frombytes, precision)
}
/// `XMP_Unsigned_Decode_16`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_unsigned_decode_16(
    result: *mut u64,
    from: *const u8,
    frombytes: i32,
    precision: i32,
) {
    super::generated::XMP_Unsigned_Decode_16(result, from, frombytes, precision)
}
/// `XMP_Significance_6`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_significance_6(number: *const u64, precision: i32) -> i32 {
    super::generated::XMP_Significance_6(number, precision)
}
/// `XMP_Inc_17`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_inc_17(number: *mut u64, precision: i32) {
    super::generated::XMP_Inc_17(number, precision)
}
/// `XMP_Dec_18`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_dec_18(number: *mut u64, precision: i32) {
    super::generated::XMP_Dec_18(number, precision)
}
/// `XMP_Neg_19`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_neg_19(number: *mut u64, precision: i32) {
    super::generated::XMP_Neg_19(number, precision)
}
/// `XMP_Abs_21`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_abs_21(number: *mut u64, precision: i32) {
    super::generated::XMP_Abs_21(number, precision)
}
/// `XMP_Shift_Right_Bits_22`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_shift_right_bits_22(
    number: *mut u64,
    bits: i32,
    precision: i32,
) {
    super::generated::XMP_Shift_Right_Bits_22(number, bits, precision)
}
/// `XMP_Shift_Left_Bits_23`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_shift_left_bits_23(
    number: *mut u64,
    bits: i32,
    precision: i32,
) {
    super::generated::XMP_Shift_Left_Bits_23(number, bits, precision)
}
/// `XMP_Rotate_Left_24`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_rotate_left_24(
    number: *mut u64,
    carry: bool,
    precision: i32,
) -> bool {
    super::generated::XMP_Rotate_Left_24(number, carry, precision)
}
/// `XMP_Not_20`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_not_20(number: *mut u64, precision: i32) {
    super::generated::XMP_Not_20(number, precision)
}
/// `XMP_Init_25`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_init_25(number: *mut u64, value: u64, precision: i32) {
    super::generated::XMP_Init_25(number, value, precision)
}
/// `XMP_Count_Bits_26`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_count_bits_26(number: *const u64, precision: i32) -> u32 {
    super::generated::XMP_Count_Bits_26(number, precision)
}
/// `XMP_Count_Bytes_27`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_count_bytes_27(number: *const u64, precision: i32) -> i32 {
    super::generated::XMP_Count_Bytes_27(number, precision)
}
/// `XMP_Move_28`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_move_28(dest: *mut u64, source: *const u64, precision: i32) {
    super::generated::XMP_Move_28(dest, source, precision)
}
/// `XMP_Compare_29`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_compare_29(
    left_number: *const u64,
    right_number: *const u64,
    precision: i32,
) -> i32 {
    super::generated::XMP_Compare_29(left_number, right_number, precision)
}
/// `XMP_Add_30`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_add_30(
    result: *mut u64,
    left_number: *const u64,
    right_number: *const u64,
    carry: bool,
    precision: i32,
) -> bool {
    super::generated::XMP_Add_30(result, left_number, right_number, carry, precision)
}
/// `XMP_Add_Int_31`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_add_int_31(
    result: *mut u64,
    left_number: *const u64,
    right_number: u64,
    carry: bool,
    precision: i32,
) -> bool {
    super::generated::XMP_Add_Int_31(result, left_number, right_number, carry, precision)
}
/// `XMP_Sub_32`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_sub_32(
    result: *mut u64,
    left_number: *const u64,
    right_number: *const u64,
    borrow: bool,
    precision: i32,
) -> bool {
    super::generated::XMP_Sub_32(result, left_number, right_number, borrow, precision)
}
/// `XMP_Sub_Int_33`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_sub_int_33(
    result: *mut u64,
    left_number: *const u64,
    right_number: u16,
    borrow: bool,
    precision: i32,
) -> bool {
    super::generated::XMP_Sub_Int_33(result, left_number, right_number, borrow, precision)
}
/// `XMP_Unsigned_Mult_34`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_unsigned_mult_34(
    prod: *mut u64,
    multiplicand: *const u64,
    multiplier: *const u64,
    precision: i32,
) -> i32 {
    super::generated::XMP_Unsigned_Mult_34(prod, multiplicand, multiplier, precision)
}
/// `XMP_Unsigned_Mult_Int_35`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_unsigned_mult_int_35(
    prod: *mut u64,
    multiplicand: *const u64,
    multiplier: i16,
    precision: i32,
) -> i32 {
    super::generated::XMP_Unsigned_Mult_Int_35(prod, multiplicand, multiplier, precision)
}
/// `XMP_Signed_Mult_Int_36`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_signed_mult_int_36(
    prod: *mut u64,
    multiplicand: *const u64,
    multiplier: i16,
    precision: i32,
) -> i32 {
    super::generated::XMP_Signed_Mult_Int_36(prod, multiplicand, multiplier, precision)
}
/// `XMP_Signed_Mult_37`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_signed_mult_37(
    prod: *mut u64,
    multiplicand: *const u64,
    multiplier: *const u64,
    precision: i32,
) -> i32 {
    super::generated::XMP_Signed_Mult_37(prod, multiplicand, multiplier, precision)
}
/// `XMP_Unsigned_Div_Int_38`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_unsigned_div_int_38(
    quotient: *mut u64,
    dividend: *const u64,
    divisor: u16,
    precision: i32,
) -> u16 {
    super::generated::XMP_Unsigned_Div_Int_38(quotient, dividend, divisor, precision)
}
/// `XMP_Unsigned_Div_39`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_unsigned_div_39(
    remainder: *mut u64,
    quotient: *mut u64,
    dividend: *const u64,
    divisor: *const u64,
    precision: i32,
) -> i32 {
    super::generated::XMP_Unsigned_Div_39(remainder, quotient, dividend, divisor, precision)
}
/// `XMP_Signed_Div_40`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_signed_div_40(
    remainder: *mut u64,
    quotient: *mut u64,
    dividend: *const u64,
    divisor: *const u64,
    precision: i32,
) {
    super::generated::XMP_Signed_Div_40(remainder, quotient, dividend, divisor, precision)
}
/// `XMP_Inverse_A_Mod_B_41`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_inverse_a_mod_b_41(
    result: *mut u64,
    number: *const u64,
    modulus: *const u64,
    precision: i32,
) {
    super::generated::XMP_Inverse_A_Mod_B_41(result, number, modulus, precision)
}
/// `XMP_Reciprocal_42`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_reciprocal_42(
    quotient: *mut u64,
    divisor: *const u64,
    precision: i32,
) -> i32 {
    super::generated::XMP_Reciprocal_42(quotient, divisor, precision)
}
/// `XMP_Decode_ASCII_43`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_decode_ascii_43(
    str: *const c_char,
    mpn: *mut u64,
    precision: i32,
) {
    super::generated::XMP_Decode_ASCII_43(str, mpn, precision)
}
/// `XMP_Hybrid_Mul_46`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_hybrid_mul_46(
    prod: *mut u16,
    multiplicand: *mut u16,
    multiplier: u16,
    precision: i32,
) {
    super::generated::XMP_Hybrid_Mul_46(prod, multiplicand, multiplier, precision)
}
/// `XMP_Double_Mul_47`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_double_mul_47(
    prod: *mut u64,
    multiplicand: *const u64,
    multiplier: *const u64,
    precision: i32,
) {
    super::generated::XMP_Double_Mul_47(prod, multiplicand, multiplier, precision)
}
/// `XMP_Prepare_Modulus_57`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_prepare_modulus_57(
    n_modulus: *const u64,
    precision: i32,
) -> i32 {
    super::generated::XMP_Prepare_Modulus_57(n_modulus, precision)
}
/// `XMP_Mod_Mult_58`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_mod_mult_58(
    prod: *mut u64,
    multiplicand: *const u64,
    multiplier: *const u64,
    precision: i32,
) -> i32 {
    super::generated::XMP_Mod_Mult_58(prod, multiplicand, multiplier, precision)
}
/// `XMP_Mod_Mult_Clear_60`.
///
/// # Safety
/// Every pointer parameter must reference `its declared length` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_mod_mult_clear_60(precision: i32) {
    super::generated::XMP_Mod_Mult_Clear_60(precision)
}
/// `xmp_exponent_mod_61`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_exponent_mod_61(
    expout: *mut u64,
    expin: *const u64,
    exponent_ptr: *const u64,
    modulus: *const u64,
    precision: i32,
) -> i32 {
    super::generated::xmp_exponent_mod_61(expout, expin, exponent_ptr, modulus, precision)
}
/// `XMP_Is_Small_Prime_64`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_is_small_prime_64(
    candidate: *const u64,
    precision: i32,
) -> bool {
    super::generated::XMP_Is_Small_Prime_64(candidate, precision)
}
/// `XMP_Small_Divisors_Test_65`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_small_divisors_test_65(
    candidate: *const u64,
    precision: i32,
) -> bool {
    super::generated::XMP_Small_Divisors_Test_65(candidate, precision)
}
/// `XMP_Fermat_Test_66`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_fermat_test_66(
    candidate_prime: *const u64,
    rounds: u32,
    precision: i32,
) -> bool {
    super::generated::XMP_Fermat_Test_66(candidate_prime, rounds, precision)
}
/// `XMP_Rabin_Miller_Test_67`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_rabin_miller_test_67(
    rng: *mut Straw,
    w: *const u64,
    rounds: i32,
    precision: i32,
) -> bool {
    super::generated::XMP_Rabin_Miller_Test_67(rng, w, rounds, precision)
}
/// `XMP_Randomize_69`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_randomize_69(
    result: *mut u64,
    rng: *mut Straw,
    total_bits: i32,
    precision: i32,
) {
    super::generated::XMP_Randomize_69(result, rng, total_bits, precision)
}
/// `XMP_Randomize_68`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_randomize_68(
    result: *mut u64,
    rng: *mut Straw,
    minval: *const u64,
    maxval: *const u64,
    precision: i32,
) {
    super::generated::XMP_Randomize_68(result, rng, minval, maxval, precision)
}
/// `XMP_Is_Prime_70`.
///
/// # Safety
/// Every pointer parameter must reference `precision * 8` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_xmp_is_prime_70(prime: *const u64, precision: i32) -> bool {
    super::generated::XMP_Is_Prime_70(prime, precision)
}
