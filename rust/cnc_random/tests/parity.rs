use cnc_random::Random;

const MULT_CONSTANT: u32 = 0x41C6_4E6D;
const ADD_CONSTANT: u32 = 0x0000_3039;

#[test]
fn seed_advances_by_the_lcg_step() {
    let mut rng = Random::new(0x1234_5678);
    let before_seed = rng.seed();
    rng.draw();
    assert_eq!(
        rng.seed(),
        before_seed
            .wrapping_mul(MULT_CONSTANT)
            .wrapping_add(ADD_CONSTANT)
    );
}

#[test]
fn significant_bits_are_15() {
    let mut rng = Random::new(1);
    for _ in 0..1000 {
        let value = rng.draw();
        assert!(
            (0..(1 << 15)).contains(&value),
            "value {value} out of range"
        );
    }
}

#[test]
fn sequence_is_deterministic() {
    let mut a = Random::new(42);
    let mut b = Random::new(42);
    for _ in 0..100 {
        assert_eq!(a.draw(), b.draw());
    }
    // A different seed must give a different sequence.
    let mut c = Random::new(43);
    assert_ne!(Random::new(42).draw(), c.draw());
}

#[test]
fn range_stays_inside_bounds_and_is_deterministic() {
    let mut rng = Random::new(7);
    for (minval, maxval) in [(0, 1), (1, 6), (5, 5), (10, 20), (-5, 5), (100, 101)] {
        for _ in 0..200 {
            let value = rng.range(minval, maxval);
            assert!(
                (minval.min(maxval)..=minval.max(maxval)).contains(&value),
                "{value} outside {minval}..={maxval}"
            );
        }
    }

    // Same seed, same sequence of draws, including the discarded ones.
    let mut a = Random::new(99);
    let mut b = Random::new(99);
    for _ in 0..50 {
        assert_eq!(a.range(1, 100), b.range(1, 100));
    }
}

#[test]
fn known_sequence_matches_original() {
    // Seed 0, first five draws, from the original C++ RandomClass. These guard
    // against a change in the multiply, add, or shift, or in the 32-bit width of
    // the seed (an unpinned `unsigned long` on x86_64 produces a different
    // sequence and breaks saved games).
    let mut rng = Random::new(0);
    let values: Vec<i32> = (0..5).map(|_| rng.draw()).collect();
    assert_eq!(values, vec![12, 30469, 16649, 6471, 27301]);

    let mut rng = Random::new(42);
    let ranged: Vec<i32> = (0..5).map(|_| rng.range(1, 100)).collect();
    assert_eq!(ranged, vec![68, 91, 72, 29, 99]);
}
