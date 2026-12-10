//! `REDALERT/INT.CPP` reference tests.
//!
//! The unit is four static-member definitions and nothing else, so the
//! expectations here are about storage: the type's width, the initial values,
//! and the fact that the four statics are distinct.
//!
//! The width is the one thing a host change would silently break. The shipped
//! `digit` is `unsigned long`, four bytes on Win32 and eight here; the
//! extraction pins it to `uint32_t`, so `bignum` is 64 digits = 256 bytes.
//! `cpp/harness/int_diff.cpp` compares that layout and every value against the
//! shipped C++ statics.

use cnc_int::*;

/// The four statics are process-wide, so tests that touch them cannot run in
/// parallel with each other. The same discipline `cnc_intro` uses.
fn guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // The first guarded test observes the untouched process state; every later
    // one runs after some mutation, so this is the only honest place to pin it.
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        assert_eq!(error(), 0, "`int bignum::Error = 0`");
        assert!(!carry(), "`bool bignum::Carry = false`");
        assert!(!borrow(), "`bool bignum::Borrow = false`");
        assert!(
            remainder_is_zero(),
            "`bignum bignum::Remainder` is zero-initialised"
        );
    });
    lock
}

fn reset() {
    set_error(0);
    set_carry(false);
    set_borrow(false);
    for index in 0..BIGNUM_DIGITS {
        set_remainder_digit(index, 0);
    }
}

/// `bignum` is `Int<MAX_UNIT_PRECISION>` with `MAX_UNIT_PRECISION == 64` and
/// four-byte digits, so `sizeof(bignum) == 256` as on Win32.
#[test]
fn bignum_is_64_32bit_digits() {
    assert_eq!(BIGNUM_DIGITS, 64);
    assert_eq!(bignum_size(), 64 * 4);
}

/// `Error` is a signed code, not a flag: negative values round-trip.
#[test]
fn error_round_trips_signed_values() {
    let _lock = guard();
    for value in [0, 1, -1, i32::MIN, i32::MAX] {
        set_error(value);
        assert_eq!(error(), value, "error {value} round-trips");
    }
}

/// `Carry` and `Borrow` are independent booleans.
#[test]
fn carry_and_borrow_round_trip_independently() {
    let _lock = guard();
    reset();
    set_carry(true);
    assert!(carry());
    assert!(!borrow(), "setting the carry left the borrow alone");
    set_carry(false);
    set_borrow(true);
    assert!(borrow());
    assert!(!carry(), "setting the borrow left the carry alone");
}

/// The four statics are four distinct objects: writing one cannot move another.
#[test]
fn the_four_statics_are_distinct_storage() {
    let _lock = guard();
    reset();
    set_error(0x1234_5678);
    set_carry(true);
    assert_eq!(error(), 0x1234_5678, "the error survived the carry write");
    assert!(!borrow(), "and the borrow is still false");
    assert!(remainder_is_zero(), "and the scratch number is still zero");
}

/// `Remainder` is a 64-digit array: every index is addressable, including the
/// last one, and writes land where reads look.
#[test]
fn every_remainder_digit_round_trips() {
    let _lock = guard();
    reset();
    for index in 0..BIGNUM_DIGITS {
        let value = 0xA5A5_0000 | index as u32;
        set_remainder_digit(index, value);
        assert_eq!(remainder_digit(index), value, "digit {index} round-trips");
    }
    for index in 0..BIGNUM_DIGITS {
        set_remainder_digit(index, 0);
    }
    assert!(remainder_is_zero(), "and zeroing every digit clears it");
}

/// The scratch number starts as 64 zero digits and `remainder_is_zero` sees
/// every one of them, not just the first.
#[test]
fn a_single_set_digit_makes_remainder_nonzero() {
    let _lock = guard();
    reset();
    set_remainder_digit(63, 1);
    assert!(!remainder_is_zero(), "the high digit is part of the value");
    set_remainder_digit(63, 0);
    assert!(remainder_is_zero());
}
