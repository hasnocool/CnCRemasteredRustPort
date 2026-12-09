//! The random-number tables from `TIBERIANDAWN/RAND.CPP`, checked against the
//! shipped source — the Red Alert twin is `cnc_rand`.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! either from the shipped arithmetic or from the differential harness, which
//! runs the real MASM instructions through GNU inline assembly and compares
//! both sides. The values a first reading gets wrong are pinned:
//!
//! * `Fixed_To_Cardinal` keeps only the **low 32 bits** of the `mul edx`
//!   product, so `(0x10000, 0x10000)` is `0`, not the `0xFFFF` clamp. The clamp
//!   runs **after** the `+0x80`: `(0xFFFFFF, 0x100)` is `0xFFFF`, and so is
//!   `(0xFFFF, 0x100)`.
//! * `Sim_Random` increments the **low byte** of the index, so it wraps at 256.
//!   After a reset the first draw is `0xCE` (`table[1]` — the increment happens
//!   first) and the 256th is `0x47` (`table[0]`), not an out-of-bounds read.
//! * The table is a permutation, so 256 consecutive draws return every byte
//!   value exactly once.
//!
//! Everything that touches the shared index lives in **one** test: `cargo test`
//! runs tests in parallel, and the index is a process-wide static.

use cnc_rand_td::*;

/// The shipped six-instruction routine, re-spelled: low-half multiply, `+0x80`,
/// `0xFFFF` when the high byte is set, else `>> 8`.
#[test]
fn fixed_to_cardinal_is_the_assembly_routine() {
    // A plain rounding case: (256 * 256 + 0x80) >> 8 = 256.
    assert_eq!(fixed_to_cardinal(256, 256), 256);
    // The truncation a first reading misses: the product overflows 32 bits, and
    // `mul edx` keeps only the low half, so this is 0 — not a clamp.
    assert_eq!(fixed_to_cardinal(0x10000, 0x10000), 0);
    // The clamp fires *after* the +0x80: 0xFFFFFF00 + 0x80 has bit 31 set.
    assert_eq!(fixed_to_cardinal(0x00FF_FFFF, 0x100), 0xFFFF);
    // And a product just under the clamp still rounds all the way to 0xFFFF.
    assert_eq!(fixed_to_cardinal(0xFFFF, 0x100), 0xFFFF);
    assert_eq!(fixed_to_cardinal(0, 0xFFFF_FFFF), 0);
}

/// The table walk, its byte wrap, and the two consumers.
///
/// One test, deliberately: the index is a global and `cargo test` runs the
/// tests in this binary in parallel.
#[test]
fn the_table_walk_is_the_shipped_permutation() {
    // Draw 1 is table[1] = 0xCE; the walk increments before it reads.
    reset_index();
    assert_eq!(sim_random(), 0xCE);

    reset_index();
    let mut draws = [0i32; 256];
    for d in draws.iter_mut() {
        *d = sim_random();
    }
    assert_eq!(draws[0], 0xCE);
    assert_eq!(draws[254], 0x6A);   // table[255]
    assert_eq!(draws[255], 0x47);   // table[0] -- the byte wrap

    let mut seen = [false; 256];
    for &v in &draws {
        assert!((0..256).contains(&v));
        assert!(!seen[v as usize], "the table is a permutation: {v} twice");
        seen[v as usize] = true;
    }
    assert!(seen.iter().all(|s| *s));

    // The index is the low byte and wraps with it.
    reset_index();
    for _ in 0..600 {
        sim_random();
        assert!((0..256).contains(&index()));
    }
    assert_eq!(index(), 600 % 256);

    // `Sim_IRandom` is `Fixed_To_Cardinal(max - min, draw) + min`. After a
    // reset the first draw is 206, so `(20 - 10)` scales to 8 and the answer is
    // 18. These three were read off the shipped function.
    reset_index();
    assert_eq!(sim_irandom(10, 20), 18);
    reset_index();
    assert_eq!(sim_irandom(0, 255), 205);
    reset_index();
    assert_eq!(sim_irandom(100, 100), 100);
}
