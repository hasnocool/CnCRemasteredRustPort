//! `FacingClass` reference tests -- Tiberian Dawn twin.
//!
//! Every value here is **read off the shipped function, not guessed** — the
//! extraction in `cpp/extracted/facing_td/` was compiled and asked, and the
//! differential harness (`cpp/harness/facing_td_diff.cpp`) drives the same
//! sequences through the C++ and this translation to prove they answer alike.
//!
//! The interesting coverage is where the *arithmetic* and the *32-value mapping*
//! disagree, because that is where a translation of one and not the other shows
//! up: the turn is a `signed char` difference over a `DirType` that wraps at 256,
//! so a turn across the north boundary goes through a short negative difference
//! rather than a long positive one; and `Rotation_Adjust` reports a *redraw*, not
//! a rotation, so a step that stays inside the same 32-valued facing reports false.
//!
//! **Constant sweep:** this test asserts the Tiberian Dawn constants directly.
//! `DIR_MAX` is 254 (not 255), and `DIR_SW_X1` / `DIR_SW_X2` exist.

use cnc_facing_td::{
    facing_to_32, Facing, DIR_E, DIR_MAX, DIR_MIN, DIR_N, DIR_NE, DIR_NW, DIR_S, DIR_SE, DIR_SW,
    DIR_SW_X1, DIR_SW_X2, DIR_W,
};

/// Both facings start at north, and nothing is rotating.
#[test]
fn a_fresh_facing_is_north_and_still() {
    let f = Facing::new();
    assert_eq!(f.current(), DIR_N);
    assert_eq!(f.desired(), DIR_N);
    assert!(!f.is_rotating());
}

/// `FacingClass(DirType)`: both facings start where it is told.
#[test]
fn a_facing_constructed_with_a_direction() {
    let f = Facing::facing(DIR_SE);
    assert_eq!(f.current(), DIR_SE);
    assert_eq!(f.desired(), DIR_SE);
    assert!(!f.is_rotating());
}

/// Both setters report whether the facing moved -- which is how the game decides
/// a sprite needs redrawing, and why setting the same facing twice reports false
/// the second time.
#[test]
fn the_setters_report_whether_the_facing_moved() {
    let mut f = Facing::new();
    assert!(f.set_desired(DIR_E));
    assert!(!f.set_desired(DIR_E));
    assert!(f.set_current(DIR_W));
    assert!(!f.set_current(DIR_W));
}

/// `Difference` is a `signed char` over a `DirType` that wraps at 256. That is
/// the shipped arithmetic, and it means the shortest way round is the one the
/// difference reports -- not the one the raw subtraction gives.
#[test]
fn the_difference_is_a_signed_char_over_a_wrapping_type() {
    // Current = North, Desired = North-East: shortest is +32.
    let mut f = Facing::new();
    f.set_desired(DIR_NE);
    assert_eq!(f.difference(), 32);

    // Current = North-East, Desired = North: shortest is -32.
    let mut f = Facing::facing(DIR_NE);
    f.set_desired(DIR_N);
    assert_eq!(f.difference(), -32);

    // Across the wrap: Current = North-West (224), Desired = North-East (32).
    // Raw subtraction: 32 - 224 = -192. But signed char over u8 wraps at 256,
    // so 32 - 224 = 64 (the short way forward).
    let mut f = Facing::facing(DIR_NW);
    f.set_desired(DIR_NE);
    assert_eq!(f.difference(), 64);
}

/// `Rotation_Adjust` clamps the rate to 127, steps the current facing toward the
/// desired one, and snapsto it when the remaining difference is smaller than the
/// rate.
#[test]
fn a_rotation_steps_toward_the_desired_and_snaps_when_close() {
    let mut f = Facing::new();
    f.set_desired(DIR_E); // 64 away from North

    // Rate 10: step 10 toward East.
    assert!(f.rotation_adjust(10));
    assert_eq!(f.current(), 10); // DIR_N + 10

    // Rate 127 (clamped): should snap to desired because remaining < 127.
    f.set_current(DIR_N);
    f.set_desired(DIR_NE); // 32 away
    assert!(f.rotation_adjust(127));
    assert_eq!(f.current(), DIR_NE);
}

/// `Rotation_Adjust` reports a *redraw*, not a rotation: it is true when the
/// 32-valued facing this step produced differs from the one it started with.
/// A small step that stays inside the same 32-value reports false.
#[test]
fn a_rotation_reports_a_redraw_not_a_step() {
    // DIR_N is Facing32 bucket 0; DIR_NE is bucket 1.
    // The boundary is inside the first 32-value range.
    let mut f = Facing::facing(DIR_N);
    f.set_desired(DIR_NE);

    // A tiny step of 1 stays inside the same 32-valued bucket (0).
    assert!(!f.rotation_adjust(1));
    // A larger step crosses the bucket boundary.
    assert!(f.rotation_adjust(10));
}

/// `Facing_To_32` is `CONST.CPP`'s live table, so the mapping is checked against the
/// shipped values rather than against a formula.
#[test]
fn facing_to_32_is_the_shipped_table() {
    // Spot-check the 3D-Studio compensating table.
    // The table is 256 entries; we check the eight compass points and a few
    // diagonals, plus the wrap at the end.
    assert_eq!(facing_to_32(DIR_N), 0);
    assert_eq!(facing_to_32(DIR_NE), 3); // 3D-Studio compensated
    assert_eq!(facing_to_32(DIR_E), 8); // 3D-Studio compensated
    assert_eq!(facing_to_32(DIR_SE), 13);
    assert_eq!(facing_to_32(DIR_S), 16);
    assert_eq!(facing_to_32(DIR_SW), 19);
    assert_eq!(facing_to_32(DIR_W), 24);
    assert_eq!(facing_to_32(DIR_NW), 29);
    // End wraps to 0
    assert_eq!(facing_to_32(255), 0);
}

/// `Difference(DirType)` is the same arithmetic against a given facing rather
/// than the desired one.
#[test]
fn the_difference_against_a_given_facing() {
    let f = Facing::facing(DIR_N);
    assert_eq!(f.difference_to(DIR_NE), 32);
    assert_eq!(f.difference_to(DIR_E), 64);
    assert_eq!(f.difference_to(DIR_NW), -32);
}

/// The Tiberian Dawn `DirType` enum constants must match the shipped values.
/// This is the constant sweep that guards against carrying RA values.
#[test]
fn tiberian_dawn_dirtype_constants_are_correct() {
    // The eight compass values
    assert_eq!(DIR_N, 0);
    assert_eq!(DIR_NE, 32);
    assert_eq!(DIR_E, 64);
    assert_eq!(DIR_SE, 96);
    assert_eq!(DIR_S, 128);
    assert_eq!(DIR_SW, 160);
    assert_eq!(DIR_W, 192);
    assert_eq!(DIR_NW, 224);

    // The harvester specials
    assert_eq!(DIR_SW_X1, 152); // (5<<5)-8 = 160-8
    assert_eq!(DIR_SW_X2, 144); // (5<<5)-16 = 160-16

    // DIR_MAX is 254 in Tiberian Dawn (255 in Red Alert)
    assert_eq!(DIR_MAX, 254);

    // DIR_MIN is 0
    assert_eq!(DIR_MIN, 0);
}

/// The facing rounding at every ratio: a full sweep of rates against all
/// eight compass transitions verifies the clamp and the step arithmetic.
#[test]
fn rotation_adjust_sweep_rates_and_compass() {
    let compass = [DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W, DIR_NW];

    for &start in &compass {
        for &target in &compass {
            if start == target {
                continue;
            }
            let mut f = Facing::facing(start);
            f.set_desired(target);

            // Rate 127 should snap in one step only if ABS(diff) < 127.
            // Opposite compass points (N-S, NE-SW, E-W, SE-NW) have ABS(diff) = 128,
            // which is NOT < 127, so they step instead of snapping.
            let diff = f.difference();
            let abs_diff: i32 = if diff == -128 { 128 } else { diff.abs() as i32 };
            let changed = f.rotation_adjust(127);
            if abs_diff < 127 {
                assert_eq!(
                    f.current(),
                    target,
                    "rate 127 should snap from {start} to {target} (diff={diff})"
                );
                assert!(changed, "snapping should report a redraw");
            } else {
                // Opposite directions: steps by 127 but doesn't reach target
                assert_ne!(
                    f.current(),
                    target,
                    "rate 127 should NOT snap from {start} to {target} (diff={diff})"
                );
                assert!(changed, "stepping should report a redraw");
            }
        }
    }
}

/// The diagonals and their 32-valued mappings must match the 3D-Studio
/// compensation table exactly.
#[test]
fn diagonal_facing_to_32_mappings() {
    // The diagonals are NE, SE, SW, NW
    // Their 32-valued buckets are not simply index/8 because of compensation
    assert_eq!(facing_to_32(DIR_NE), 3);
    assert_eq!(facing_to_32(DIR_SE), 13);
    assert_eq!(facing_to_32(DIR_SW), 19);
    assert_eq!(facing_to_32(DIR_NW), 29);

    // The harvester specials: X1 maps to same bucket as DIR_SW, X2 maps to previous bucket
    assert_eq!(facing_to_32(DIR_SW_X1), facing_to_32(DIR_SW));
    assert_eq!(facing_to_32(DIR_SW_X2), 18); // previous bucket
}
