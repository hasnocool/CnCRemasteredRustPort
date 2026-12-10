//! `FacingClass` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/facing_diff.cpp`), which drives the original C++ and this
//! translation through the same sequences of `Set_Desired`, `Set_Current` and
//! `Rotation_Adjust`, comparing both facings, the difference, and every return.
//!
//! The interesting coverage is where the *arithmetic* and the *32-value mapping*
//! disagree, because that is where a translation of one and not the other shows
//! up: the turn is a `signed char` difference over a `DirType` that wraps at 256,
//! so a turn across the north boundary goes through a short negative difference
//! rather than a long positive one; and `Rotation_Adjust` reports a *redraw*, not
//! a rotation, so a step that stays inside the same 32-valued facing reports false.

use cnc_facing::{dir_to_32, Facing, DIR_E, DIR_N, DIR_NE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_W};

/// Both facings start at north, and nothing is rotating.
#[test]
fn a_fresh_facing_is_north_and_still() {
    let f = Facing::new();
    assert_eq!(f.current(), DIR_N);
    assert_eq!(f.desired(), DIR_N);
    assert!(!f.is_rotating());
    assert_eq!(f.difference(), 0);
}

/// `FacingClass(DirType)`: both facings start where it is told.
#[test]
fn a_facing_constructed_with_a_direction() {
    let f = Facing::facing(DIR_S);
    assert_eq!(f.current(), DIR_S);
    assert_eq!(f.desired(), DIR_S);
    assert!(!f.is_rotating(), "still still, because both are the same");
}

/// Both setters report whether the facing moved -- which is how the game decides
/// a sprite needs redrawing, and why setting the same facing twice reports false
/// the second time.
#[test]
fn the_setters_report_whether_the_facing_moved() {
    let mut f = Facing::new();
    assert!(f.set_current(DIR_NW), "moving to north-west is a change");
    assert!(!f.set_current(DIR_NW), "and doing it again is not");
    assert!(f.set_desired(DIR_W), "the desired one moves too");
    assert!(!f.set_desired(DIR_W), "and again does not");
    // And they move independently.
    assert_eq!(f.current(), DIR_NW);
    assert_eq!(f.desired(), DIR_W);
    assert!(f.is_rotating(), "and now it is turning");
    assert!(f.set_current(DIR_W), "catching up stops the turn");
    assert!(!f.is_rotating());
}

/// `Difference` is a `signed char` over a `DirType` that wraps at 256. That is
/// the shipped arithmetic, and it means the shortest way round is the one the
/// difference reports -- not the one the raw subtraction gives.
#[test]
fn the_difference_is_a_signed_char_over_a_wrapping_type() {
    let mut f = Facing::new();
    // East to west the long way round is +96 (east -> north-west via south), and
    // the short way is -32... but the type wraps at 256, so the subtraction is
    // taken modulo 256 and then read as signed.
    f.set_current(DIR_W); // 6 << 5 == 192
    f.set_desired(DIR_E); // 2 << 5 == 64
                          // 64 - 192 == -128, which is exactly what a signed char holds.
    assert_eq!(
        f.difference(),
        -128,
        "the subtraction wraps and is then read as a signed char"
    );
    f.set_desired(DIR_NW); // 7 << 5 == 224
                           // 224 - 192 == 32.
    assert_eq!(f.difference(), 32);
    f.set_desired(DIR_N); // 0
                          // 0 - 192 == -192, which wraps to 64 as a signed char.
    assert_eq!(f.difference(), 64, "and -192 wraps to 64");
}

/// `Rotation_Adjust` clamps the rate to 127, steps the current facing toward the
/// desired one, and snapsto it when the remaining difference is smaller than the
/// rate.
#[test]
fn a_rotation_steps_toward_the_desired_and_snaps_when_close() {
    // A rate of 32 from north-east toward south-west: the difference is -96, so
    // the current facing steps *down* by 32.
    let mut f = Facing::new();
    f.set_current(DIR_NE); // 32
    f.set_desired(DIR_SW); // 160
    assert_eq!(f.difference(), -128);
    assert!(f.rotation_adjust(32), "and it reports a redraw");
    assert_eq!(
        f.current(),
        0,
        "the step wraps past north, which is what the type does"
    );
    assert_eq!(
        f.difference(),
        -96,
        "160 as a signed char is -96, so that is what is left to turn"
    );

    // And the snap: a rate larger than the remaining difference lands on the
    // desired facing exactly.
    let mut g = Facing::new();
    g.set_current(DIR_E); // 64
    g.set_desired(DIR_SE); // 96
    assert!(g.rotation_adjust(200), "the rate is clamped to 127");
    assert_eq!(g.current(), DIR_SE, "and it snapped to the desired facing");
    assert!(!g.is_rotating(), "so it is no longer turning");
    assert!(!g.rotation_adjust(32), "and a further step reports nothing");
}

/// `Rotation_Adjust` reports a *redraw*, not a rotation: it is true when the
/// 32-valued facing this step produced differs from the one it started with.
/// A small step that stays inside the same 32-value reports false.
#[test]
fn a_rotation_reports_a_redraw_not_a_step() {
    // `Facing32` maps whole runs of facings onto one 32-value -- the first run is
    // facings 0..4 -- so a move inside such a run reports false even though the
    // facing changed. That is the shipped distinction, and it is the one a
    // translation that "tidied" the report would lose.
    // A rate of 3 toward a desired of 5 lands on 3, which is still inside
    // 32-value 0 and still short of the desired facing.
    let mut f = Facing::new();
    f.set_current(0);
    f.set_desired(5);
    assert!(
        !f.rotation_adjust(3),
        "the facing moved but the 32-value did not"
    );
    assert_eq!(f.current(), 3, "and the facing did move");
    assert!(f.is_rotating(), "and the turn is not finished");

    // A step across the first boundary reports true: `Facing32[5]` is 1.
    let mut g = Facing::new();
    g.set_current(0);
    g.set_desired(5);
    assert!(
        g.rotation_adjust(5),
        "across a 32-value boundary, it reports true"
    );
    assert_eq!(g.current(), 5);
}

/// `Dir_To_32` is `CONST.CPP`'s live table, so the mapping is checked against the
/// shipped values rather than against a formula.
#[test]
fn dir_to_32_is_the_shipped_table() {
    // The table's own boundary values: the shields of 8 facings per 32-value, and
    // the wrap at the top.
    assert_eq!(dir_to_32(0), 0);
    // The first run of zeros ends at facing 4, and 32-value 1 begins at 5.
    assert_eq!(dir_to_32(4), 0);
    assert_eq!(dir_to_32(5), 1);
    assert_eq!(dir_to_32(14), 2);
    assert_eq!(dir_to_32(22), 3);
    assert_eq!(dir_to_32(241), 31, "31 begins at facing 241");
    // The top of the table wraps back to 0 rather than to 32.
    assert_eq!(dir_to_32(250), 0);
    assert_eq!(dir_to_32(255), 0);
    // And the whole-grid check: every facing maps onto some 32-value.
    for f in 0..=255u8 {
        let v = dir_to_32(f);
        assert!((0..=31).contains(&v), "facing {} maps onto {}", f, v);
    }
}

/// `Difference(DirType)` is the same arithmetic against a given facing rather
/// than the desired one.
#[test]
fn the_difference_against_a_given_facing() {
    let f = Facing::facing(DIR_N); // 0
    assert_eq!(
        f.difference_to(DIR_S),
        -128,
        "north to south is half a turn, and half a turn wraps to -128"
    );
    assert_eq!(f.difference_to(DIR_N), 0);
    let g = Facing::facing(DIR_SW); // 160
                                    // 32 - 160 == -128, which a signed char holds exactly.
    assert_eq!(g.difference_to(DIR_NE), -128);
    // And the same turn taken the other way round, which is what the wrap buys.
    assert_eq!(g.difference_to(DIR_NW), 64);
}
