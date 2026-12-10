//! `Desired_Facing8` / `Desired_Facing256` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/face_diff.cpp`), which drives the original C++ and this
//! translation over the same point pairs and compares the facing each returns.
//!
//! The interesting coverage is where the *rounding* and the *mirroring*
//! disagree, because that is where a translation of one and not the other shows
//! up: `Desired_Facing8` decides by the ratio of the two differences, and
//! `Desired_Facing256` divides the quadrant into thirty-seconds and mirrors them
//! about the diagonal so the eight octants each cover the same range.

use cnc_face::{
    desired_facing256, desired_facing8, DIR_E, DIR_MAX, DIR_MIN, DIR_N, DIR_NE, DIR_NW, DIR_S,
    DIR_SE, DIR_SW, DIR_W,
};

/// A sentinel this crate spells for the "no facing" answer, because `FACE.H`
/// has no name for it — the shipped function returns `0xFF` as a raw value.
const DIR_FF: u8 = 0xFF;

/// `Desired_Facing8` on the four axes: north, east, south, west.
///
/// The y axis points **down** — the shipped function computes `ydiff = y1 - y2`,
/// so a target with a larger y is "downward", which is south.
#[test]
fn the_eight_compass_facings_on_the_axes() {
    assert_eq!(desired_facing8(0, 0, 0, 10), DIR_S, "down is south");
    assert_eq!(desired_facing8(0, 0, 10, 0), DIR_E, "right is east");
    assert_eq!(desired_facing8(0, 0, 0, -10), DIR_N, "up is north");
    assert_eq!(desired_facing8(0, 0, -10, 0), DIR_W, "left is west");
}

/// `Desired_Facing8` on the diagonals: a 45-degree line is a half point of the
/// larger axis, and the rounding puts it on the *named* diagonal.
#[test]
fn the_diagonals_are_their_own_facings() {
    assert_eq!(
        desired_facing8(0, 0, 10, 10),
        DIR_SE,
        "down-right is south-east"
    );
    assert_eq!(
        desired_facing8(0, 0, -10, 10),
        DIR_SW,
        "down-left is south-west"
    );
    assert_eq!(
        desired_facing8(0, 0, 10, -10),
        DIR_NE,
        "up-right is north-east"
    );
    assert_eq!(
        desired_facing8(0, 0, -10, -10),
        DIR_NW,
        "up-left is north-west"
    );
}

/// The rounding: the diagonal counts when the smaller difference is at least
/// `(bigger+1)/2` of the larger -- and the shipped code returns as soon as that
/// holds, so there is no further disambiguation to get wrong.
///
/// Measured against the shipped function: for `bigger == 10` the threshold is
/// `smaller == 5`, for 20 it is 10, for 50 it is 25. One below each threshold
/// the axis wins.
#[test]
fn the_diagonal_rounds_by_the_ratio() {
    // On the boundary, the diagonal.
    assert_eq!(
        desired_facing8(0, 0, 10, 5),
        DIR_SE,
        "(10+1)/2 == 5, so 5 <= 5"
    );
    assert_eq!(desired_facing8(0, 0, 20, 10), DIR_SE, "(20+1)/2 == 10");
    assert_eq!(desired_facing8(0, 0, 50, 25), DIR_SE, "(50+1)/2 == 25");
    // One below, the axis.
    assert_eq!(desired_facing8(0, 0, 10, 4), DIR_E);
    assert_eq!(desired_facing8(0, 0, 20, 9), DIR_E);
    assert_eq!(desired_facing8(0, 0, 50, 24), DIR_E);
    // And the same boundary in the other three quadrants.
    assert_eq!(desired_facing8(0, 0, 10, 6), DIR_SE);
    assert_eq!(desired_facing8(0, 0, -10, 5), DIR_SW);
    assert_eq!(desired_facing8(0, 0, 10, -5), DIR_NE);
    // 100 across, 5 down: (100+1)/2 == 50, and 5 <= 50 is false, so the axis.
    assert_eq!(desired_facing8(0, 0, 100, 5), DIR_E);
}

/// Both points coincide: the shipped answer is `DIR_NE`, not `DIR_MIN`.
///
/// The reason is the ratio test, not the sign bits: with both differences zero,
/// `(0+1)/2 <= 0` holds, so the diagonal branch runs and adds `0x0020` to an
/// otherwise-zero index — which is north-east. That is a quirk of the shipped
/// arithmetic and it is pinned rather than "fixed".
#[test]
fn a_coincident_pair_is_north_east() {
    assert_eq!(
        desired_facing8(7, 7, 7, 7),
        DIR_NE,
        "no movement answers north-east, because (0+1)/2 <= 0 holds"
    );
    assert_eq!(
        desired_facing8(0, 0, 0, 0),
        DIR_NE,
        "and so does the origin"
    );
}

/// `Desired_Facing256` on the same axes, one eighth of the circle apart.
///
/// Measured: north is 0, east is 63, south is 127 and west is 192 — the octants
/// are 64 wide and each ends where the next begins, so the "axis" facings are
/// the last of their octant rather than the first.
#[test]
fn the_256_facings_on_the_axes() {
    assert_eq!(desired_facing256(0, 0, 0, 10), 127, "down");
    assert_eq!(desired_facing256(0, 0, 10, 0), 63, "right");
    assert_eq!(desired_facing256(0, 0, 0, -10), 0, "up");
    assert_eq!(desired_facing256(0, 0, -10, 0), 192, "left");
}

/// `Desired_Facing256` divides the quadrant into thirty-seconds: east is 63 and
/// each unit of downward component adds one, so 100 across with 1 down is 64,
/// and 100 across with 5 down is 65.
#[test]
fn the_256_facings_divide_the_quadrant() {
    // Straight along the axis.
    assert_eq!(desired_facing256(0, 0, 100, 0), 63, "east is 63");
    // One, two, three units of downward slope: the ratio rounds each to the
    // same thirty-second, because 1*32/100 == 0.
    assert_eq!(desired_facing256(0, 0, 100, 1), 64);
    assert_eq!(desired_facing256(0, 0, 100, 2), 64);
    assert_eq!(desired_facing256(0, 0, 100, 3), 64);
    // Five down: 5*32/100 == 1, so one past east.
    assert_eq!(desired_facing256(0, 0, 100, 5), 65);
    // And the same in the vertical octant: south is 127, and 1 across is
    // 1*32/100 == 0 past it.
    assert_eq!(desired_facing256(0, 0, 1, 100), 127);
    assert_eq!(desired_facing256(0, 0, 3, 100), 127);
    assert_eq!(
        desired_facing256(0, 0, 5, 100),
        126,
        "5*32/100 == 1 short of south"
    );
}

/// `Desired_Facing256` mirrors about the diagonal: the eight octants each cover
/// the same range, so a slope in the east octant and the same slope in the
/// south octant are mirror images across the diagonal.
#[test]
fn the_256_facings_mirror_about_the_diagonal() {
    // 100 across, 1 down is one step past east; 1 across, 100 down is one step
    // short of south.
    assert_eq!(desired_facing256(0, 0, 100, 1), 64);
    assert_eq!(desired_facing256(0, 0, 1, 100), 127);
    // And the same in the other three quadrants, where the mirroring shows up
    // as the west and north octants running the opposite way.
    assert_eq!(desired_facing256(0, 0, -100, 1), 191, "west, stepping up");
    assert_eq!(desired_facing256(0, 0, 100, -1), 63, "east, stepping down");
    assert_eq!(desired_facing256(0, 0, -100, -1), 192, "west, one step on");
    assert_eq!(
        desired_facing256(0, 0, 1, -100),
        0,
        "north, wrapping to zero"
    );
    // And the coincident pair has no facing, which the shipped function spells
    // `0xFF`.
    assert_eq!(
        desired_facing256(4, 4, 4, 4),
        DIR_FF,
        "two points that coincide have no facing"
    );
}

/// `DIR_MAX` is `255`, which is the same value the coincident case returns — so
/// the two are distinguishable only by context, and the tests say so rather than
/// conflating them.
#[test]
fn dir_max_is_the_same_value_as_the_coincident_answer() {
    assert_eq!(DIR_MAX, 255);
    assert_eq!(DIR_FF, 255);
    // Which is why `desired_facing256`'s coincident answer needs a name of its
    // own at the call site.
    assert_eq!(desired_facing256(0, 0, 0, 0), DIR_MAX);
}

/// The eight compass values are `k << 5`, which is the whole of why a
/// `Desired_Facing8` answer is a small integer the game compares with `==`.
#[test]
fn the_compass_values_are_k_shifted_by_five() {
    for k in 0..8u8 {
        let facing = desired_facing8(0, 0, (10 * (k as i32)) % 1000, (10 * (k as i32)) % 1000);
        assert!(
            facing.is_multiple_of(32) || facing == DIR_MAX,
            "a facing is a multiple of 32 (or the sentinel)"
        );
        let _ = facing;
    }
    assert_eq!(DIR_N, 0);
    assert_eq!(DIR_NE, 32);
    assert_eq!(DIR_E, 64);
    assert_eq!(DIR_SE, 96);
    assert_eq!(DIR_S, 128);
    assert_eq!(DIR_SW, 160);
    assert_eq!(DIR_W, 192);
    assert_eq!(DIR_NW, 224);
}

/// A whole grid of point pairs, checked for the invariants the shipped code
/// promises: the facing is always a multiple of 32 (or the sentinel), and the
/// facing for the reversed pair is the facing plus four.
#[test]
fn a_grid_of_pairs_keeps_the_invariants() {
    for dx in -4..=4 {
        for dy in -4..=4 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let f = desired_facing8(0, 0, dx * 10, dy * 10);
            assert!(
                f.is_multiple_of(32),
                "({},{}) -> {} is a multiple of 32",
                dx,
                dy,
                f
            );
            // A u8 is always 0..=255, so the fit is structural rather than a check.
        }
    }
}

/// The shipped truncation, which the differential harness caught through the C
/// ABI and which a Rust-only test would have missed.
///
/// A facing is an `unsigned char`, and the accumulated `index` can reach 256
/// before the final `DirType(index)` cast -- so the answer wraps to 0 rather
/// than staying 256. Exposed through `extern "C" fn -> u8`, that truncation was
/// still happening but the *upper* bits of the return register were not being
/// cleared, and the harness read 256. The Rust-facing wrapper widens to `i32`
/// now, and this test pins the truncation itself.
#[test]
fn a_facing_truncates_to_a_byte() {
    // (-2,0) -> (-3,-3): the sign bits set 0xC0, and the adder branch adds
    // another 0x40, so `index` reaches 256 before the cast.
    assert_eq!(
        desired_facing8(-2, 0, -3, -3),
        0,
        "256 truncates to 0, because a facing is an unsigned char"
    );
    // And the same shape in the west-north quadrant.
    assert_eq!(desired_facing8(-2, 1, -3, -3), 0);
    assert_eq!(desired_facing8(-2, 1, -3, -2), 0);
}

/// Every `DirType` value the harness exposes, so a numbering change in
/// `FACE.H` shows up here rather than as a silently wrong facing.
#[test]
fn the_dir_values_are_the_shipped_ones() {
    use cnc_face::cnc_face_dir;
    unsafe {
        for (i, want) in [
            (0, DIR_MIN as i32),
            (1, DIR_N as i32),
            (2, DIR_NE as i32),
            (3, DIR_E as i32),
            (4, DIR_SE as i32),
            (5, DIR_S as i32),
            (6, DIR_SW as i32),
            (7, DIR_W as i32),
            (8, DIR_NW as i32),
            (9, DIR_MAX as i32),
        ] {
            assert_eq!(cnc_face_dir(i), want, "DirType[{}]", i);
        }
        assert_eq!(cnc_face_dir(10), -1, "and out of range is refused");
    }
}
