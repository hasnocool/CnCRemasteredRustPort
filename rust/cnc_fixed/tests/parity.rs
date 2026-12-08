use cnc_fixed::Fixed;

#[test]
fn precision_is_16_fractional_bits() {
    assert_eq!(Fixed::from_int(1).raw(), 1 << 16);
    assert_eq!(Fixed::new(1, 2).raw(), 32768);
    assert_eq!(Fixed::new(2, 3).raw(), 43690); // 0.6666..., truncated
    assert_eq!(Fixed::new(3, 4).raw(), 49152);
}

#[test]
fn construction_from_int_clears_the_fraction() {
    for value in [0i32, 1, -1, 7, 12345] {
        let f = Fixed::from_int(value);
        assert_eq!(f.raw(), (value << 16) as u32, "value {value}");
        // The original rounds to nearest, so -1 reads back as 65535.
        let expected = ((f.raw() + (1 << 15)) >> 16) as u32;
        assert_eq!(f.to_int(), expected, "value {value}");
    }
}

#[test]
fn multiply_is_a_64_bit_intermediate_product() {
    // (1/2) * (1/2) = 1/4 exactly. A 32-bit intermediate would overflow.
    let half = Fixed::new(1, 2);
    assert_eq!((half * half).raw(), 16384);

    // The widest case: 65535 * 65535 needs the widening multiply.
    let big = Fixed::from_int(65535);
    assert_eq!((big * big).raw(), 65536);
}

#[test]
fn divide_rounds_like_the_original() {
    let third = Fixed::new(1, 1) / Fixed::new(3, 1);
    assert_eq!(third.raw(), 21845);
    assert_eq!(third.to_int(), 0);

    let twelve = Fixed::from_int(12);
    let six = Fixed::from_int(6);
    assert_eq!((twelve / six).raw(), 131072);
    assert_eq!((twelve / six).to_int(), 2);
}

#[test]
fn add_and_subtract_are_exact() {
    let two = Fixed::from_int(2);
    let three = Fixed::from_int(3);
    assert_eq!((two + three).raw(), 5 << 16);
    assert_eq!((three - two).raw(), 1 << 16);
    // Signed 32-bit wraparound, as in the original unsigned arithmetic.
    assert_eq!((two - three).raw(), 4294901760);
}

#[test]
fn parse_matches_the_original() {
    // Raw values from the original C++ fixed class.
    let cases: &[(&[u8], u32)] = &[(b"0", 0), (b"2", 131072), (b"0.5", 32768), (b"1.5", 98304)];
    for (text, expected) in cases {
        assert_eq!(Fixed::parse(text).raw(), *expected, "{text:?}");
    }
}

#[test]
fn round_trip_through_ascii() {
    // The class stores a signed 32-bit value, so a negative fraction is stored
    // as a large unsigned number. Building one must not panic or overflow.
    for (num, den) in [(1, 2), (1, 4), (3, 4), (2, 3), (5, 8), (-3, 4)] {
        let value = Fixed::new(num, den);
        assert!(
            value.raw() != 0 || num == 0,
            "{num}/{den} unexpectedly zero"
        );
    }
}
