//! `REDALERT/INT.CPP` / `INT.H` -- the `bignum` static storage.
//!
//! The shipped file is four static-member definitions of the `Int<PRECISION>`
//! template, spelled through the `bignum` typedef (`Int<MAX_UNIT_PRECISION>`,
//! i.e. `Int<64>`):
//!
//! ```cpp
//! int bignum::Error = 0;
//! bool bignum::Carry = false;
//! bool bignum::Borrow = false;
//! bignum bignum::Remainder;
//! ```
//!
//! Measured with `tools/measure_units.py --defines shipped`: **4 own live
//! lines, zero `*Class` names**. There is no function to translate -- the unit
//! is the storage the arithmetic operators keep their out-parameters in.
//!
//! **The width is the whole layout.** `mp.h`'s `digit` is `unsigned long` in
//! the shipped source, which is four bytes on Win32 and eight on this 64-bit
//! host. `cpp/extracted/int/mp.h` pins it to `uint32_t`, so `bignum` is
//! `[u32; 64]` = 256 bytes and every static has the shipped layout.
//!
//! **`Remainder` is a definition, not a declaration.** An explicit
//! specialization of a static data member is a definition only when its
//! declaration carries an initializer, so the shipped `bignum bignum::Remainder;`
//! is spelled `template<> bignum bignum::Remainder = bignum();` by
//! `tools/prepare_int.py`. Without it Clang emits no storage, and the
//! translation loses a quarter of the unit. `bignum()` value-initialises through
//! the same `Int(void)` constructor, so the value is still 64 zero digits.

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
    include!("generated.rs");
}

/// The `bignum` type: `Int<MAX_UNIT_PRECISION>`, `MAX_UNIT_PRECISION == 64`.
pub use generated::Int_64_ as bignum;

/// `MAX_BIT_PRECISION / UNITSIZE` -- the digit count of a `bignum`.
pub const BIGNUM_DIGITS: usize = 64;

/// `bignum::Error`: the error code the signed operators leave behind.
pub fn error() -> i32 {
    unsafe { *generated::Error_9_get() }
}

/// Set `bignum::Error`.
pub fn set_error(value: i32) {
    unsafe { *generated::Error_9_get_mut() = value };
}

/// `bignum::Carry`: the carry flag `operator+=` leaves behind.
pub fn carry() -> bool {
    unsafe { *generated::Carry_10_get() }
}

/// Set `bignum::Carry`.
pub fn set_carry(value: bool) {
    unsafe { *generated::Carry_10_get_mut() = value };
}

/// `bignum::Borrow`: the borrow flag `operator-=` leaves behind.
pub fn borrow() -> bool {
    unsafe { *generated::Borrow_11_get() }
}

/// Set `bignum::Borrow`.
pub fn set_borrow(value: bool) {
    unsafe { *generated::Borrow_11_get_mut() = value };
}

/// One digit of `bignum::Remainder`.
///
/// `Int_64_` is `#[repr(C)]` over one `[u32; 64]` field, so the first digit is
/// at offset zero and the rest are consecutive.
pub fn remainder_digit(index: usize) -> u32 {
    assert!(index < BIGNUM_DIGITS, "digit index out of range");
    unsafe {
        let digits = generated::Remainder_12_get_mut() as *mut bignum as *mut u32;
        *digits.add(index)
    }
}

/// Store one digit of `bignum::Remainder`.
pub fn set_remainder_digit(index: usize, value: u32) {
    assert!(index < BIGNUM_DIGITS, "digit index out of range");
    unsafe {
        let digits = generated::Remainder_12_get_mut() as *mut bignum as *mut u32;
        *digits.add(index) = value;
    }
}

/// Whether `bignum::Remainder` is still the zeroed scratch number.
pub fn remainder_is_zero() -> bool {
    (0..BIGNUM_DIGITS).all(|index| remainder_digit(index) == 0)
}

/// `sizeof(bignum)`: 64 digits of four bytes.
pub fn bignum_size() -> usize {
    std::mem::size_of::<bignum>()
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `bignum::Error`, read.
#[no_mangle]
pub extern "C" fn cnc_int_error() -> i32 {
    error()
}

/// Set `bignum::Error`.
#[no_mangle]
pub extern "C" fn cnc_int_set_error(value: i32) {
    set_error(value)
}

/// `bignum::Carry`, read.
#[no_mangle]
pub extern "C" fn cnc_int_carry() -> i32 {
    carry() as i32
}

/// Set `bignum::Carry`.
#[no_mangle]
pub extern "C" fn cnc_int_set_carry(value: i32) {
    set_carry(value != 0)
}

/// `bignum::Borrow`, read.
#[no_mangle]
pub extern "C" fn cnc_int_borrow() -> i32 {
    borrow() as i32
}

/// Set `bignum::Borrow`.
#[no_mangle]
pub extern "C" fn cnc_int_set_borrow(value: i32) {
    set_borrow(value != 0)
}

/// One digit of `bignum::Remainder`.
#[no_mangle]
pub extern "C" fn cnc_int_remainder_digit(index: i32) -> u32 {
    remainder_digit(index as usize)
}

/// Store one digit of `bignum::Remainder`.
#[no_mangle]
pub extern "C" fn cnc_int_set_remainder_digit(index: i32, value: u32) {
    set_remainder_digit(index as usize, value)
}

/// Whether `bignum::Remainder` is all zeros.
#[no_mangle]
pub extern "C" fn cnc_int_remainder_is_zero() -> i32 {
    remainder_is_zero() as i32
}

/// `sizeof(bignum)`.
#[no_mangle]
pub extern "C" fn cnc_int_bignum_size() -> usize {
    bignum_size()
}

/// The digit count of a `bignum`.
#[no_mangle]
pub extern "C" fn cnc_int_bignum_digits() -> usize {
    BIGNUM_DIGITS
}
