//! `FlyClass` from `REDALERT/FLY.CPP`, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! either from the shipped arithmetic or from the probe that drives the shipped
//! code. Where my own first reading disagreed (the accumulator's carry, the edge
//! case's "put it back", the way a slow fly never reaches the edge), the
//! measured answer is what is pinned.
//!
//! The module was recorded as **blocked by MSVC inline assembly**, and the wall
//! was misdiagnosed: `calcx`/`calcy` are the shipped instruction sequence, every
//! step a 16-bit integer operation, which is a pure integer expression — see
//! `cnc_coord`'s parity tests for that arithmetic and its differential harness
//! for the proof against the real instructions.

use cnc_coord::*;
use cnc_fly::{div, impact, Fly, MPH_IMMOBILE};

// ---------------------------------------------------------------------------
// `Fly_Speed`: the throttle
// ---------------------------------------------------------------------------

/// The throttle is `maximum * fixed(speed, 256)` at the shipped 16-bit fraction,
/// converted back to a cardinal **with rounding**.
///
/// The rounding is where a different spelling would change the answer, and it is
/// measured: `fixed(128, 256)` is exactly one half, and the shipped conversion
/// rounds that up to 1 — so speed 128 gives the whole ceiling, and speed 127
/// gives nothing at all.
#[test]
fn the_throttle_is_the_ceiling_times_a_rounded_fraction() {
    let mut f = Fly::new();

    // 128 over 256 is exactly one half, and the shipped conversion rounds a half
    // up. 18 * 1 = 18, and the first frame accumulates 18 - 10 = 8.
    f.fly_speed(128, 18);
    assert_eq!(
        f.get_speed(),
        18,
        "half the ceiling rounds up to the ceiling"
    );
    let mut c = cnc_coord::coord(100, 100);
    assert_eq!(f.physics(&mut c, DIR_E) as i32, impact::NORMAL as i32);
    assert_eq!(f.speed_accum(), 8, "18 leptons is one pixel and 8 over");

    // One below the half: the fraction is just under one half, so it rounds down
    // to zero and the whole throttle is zero.
    let mut g = Fly::new();
    g.fly_speed(127, 18);
    assert_eq!(g.get_speed(), 0, "just under half rounds down to nothing");

    // And 256 over 256 is one, so the whole ceiling.
    let mut h = Fly::new();
    h.fly_speed(256, 18);
    assert_eq!(h.get_speed(), 18, "the whole ceiling");

    // Zero is zero however large the ceiling.
    let mut z = Fly::new();
    z.fly_speed(0, 255);
    assert_eq!(z.get_speed(), 0);

    // And the ceiling itself, at half.
    let mut m = Fly::new();
    m.fly_speed(128, 255);
    assert_eq!(m.get_speed(), 255, "the largest ceiling, at half");
}

/// `div` is the shipped division, and it is truncated toward zero.
#[test]
fn div_is_the_shipped_division() {
    // 18 over 10 is one pixel and 8 left over, which is the accumulator's carry.
    let r = div(18, PIXEL_LEPTON_W_);
    assert_eq!((r.quot, r.rem), (1, 8));
    // And a negative numerator carries the sign into the remainder.
    let n = div(-18, PIXEL_LEPTON_W_);
    assert_eq!((n.quot, n.rem), (-1, -8));
    // And an exact division leaves nothing.
    let e = div(20, PIXEL_LEPTON_W_);
    assert_eq!((e.quot, e.rem), (2, 0));
}

/// `PIXEL_LEPTON_W` is the shipped pixel width in leptons: 256 over 24, which is
/// 10 — and the shipped spelling truncates, so the fraction is 256/24 not 256/24
/// rounded.
const PIXEL_LEPTON_W_: i32 = 256 / 24;

// ---------------------------------------------------------------------------
// `Physics`: the frame of movement
// ---------------------------------------------------------------------------

/// An immobile fly does not move, and says so.
#[test]
fn an_immobile_fly_does_not_move() {
    let mut f = Fly::new();
    assert_eq!(f.get_speed(), MPH_IMMOBILE);
    assert_eq!(f.speed_accum(), 0);
    let mut c = cnc_coord::coord(100, 100);
    assert_eq!(
        f.physics(&mut c, DIR_E) as i32,
        impact::NONE as i32,
        "immobile is no movement"
    );
    assert_eq!(
        c,
        cnc_coord::coord(100, 100),
        "and the coordinate is untouched"
    );
    // However many frames.
    for _ in 0..40 {
        assert_eq!(f.physics(&mut c, DIR_E) as i32, impact::NONE as i32);
    }
    assert_eq!(c, cnc_coord::coord(100, 100));
}

/// The accumulator is what makes the motion sub-pixel.
///
/// Measured: a ceiling of 18 at half throttle moves 18 leptons a frame, which is
/// one pixel and 8 over — so the *fraction* carries, and the coordinate advances
/// by a whole pixel only once `PIXEL_LEPTON_W` leptons have accumulated.
#[test]
fn the_accumulator_makes_the_motion_sub_pixel() {
    // Measured against the shipped function: the X lepton component and the
    // accumulator, frame by frame, for a ceiling of 18 at half throttle.
    let mut f = Fly::new();
    f.fly_speed(128, 18);
    assert_eq!(f.get_speed(), 18);
    let mut c = cnc_coord::coord(100, 100);
    let measured = [
        (109u16, 8u32),
        (128, 6),
        (147, 4),
        (166, 2),
        (185, 0),
        // Frame 5: the accumulator wrapped back past the pixel, so the carry is
        // 8 again and the move is one pixel rather than two.
        (194, 8),
    ];
    for (index, (want_x, want_accum)) in measured.iter().enumerate() {
        assert_eq!(
            f.physics(&mut c, DIR_E) as i32,
            impact::NORMAL as i32,
            "frame {} moves",
            index
        );
        assert_eq!(f.speed_accum(), *want_accum, "frame {}'s carry", index);
        assert_eq!(
            cnc_coord::coord_x(c),
            *want_x,
            "frame {}'s X lepton component",
            index
        );
    }
}

/// A ceiling large enough that every frame moves a whole pixel.
///
/// Measured: with `SpeedAdd` at or above `PIXEL_LEPTON_W`, the quotient is
/// non-zero on the first frame, so the fly moves on frame zero and on every
/// frame after.
#[test]
fn a_large_ceiling_moves_every_frame() {
    for maximum in [
        15u8, 30, 45, 60, 75, 90, 105, 120, 135, 150, 165, 180, 195, 210, 225, 240, 255,
    ] {
        let mut f = Fly::new();
        f.fly_speed(128, maximum);
        let mut c = cnc_coord::coord(100, 100);
        assert_eq!(
            f.physics(&mut c, DIR_E) as i32,
            impact::NORMAL as i32,
            "ceiling {} moves on the first frame",
            maximum
        );
        // And it keeps moving.
        for _ in 0..39 {
            assert_eq!(
                f.physics(&mut c, DIR_E) as i32,
                impact::NORMAL as i32,
                "ceiling {} keeps moving",
                maximum
            );
        }
    }
}

/// The edge, which is the case where the coordinate is **put back**.
///
/// `HIGH_COORD_MASK` is the top four bits of the coordinate's Y component, and
/// `Physics` refuses a move that sets them — putting the coordinate back to
/// where it was and answering `IMPACT_EDGE`. The caller learns about the edge by
/// finding the object unmoved, which is the detail that makes this testable
/// without the map.
#[test]
fn the_edge_puts_the_coordinate_back() {
    let mut f = Fly::new();
    f.fly_speed(255, 255);
    // A coordinate whose Y component's top nibble is set: the mask fires on any
    // move at all.
    let start = cnc_coord::coord(0x100, 0xF100);
    let mut c = start;
    assert_eq!(
        f.physics(&mut c, DIR_E) as i32,
        impact::EDGE as i32,
        "the move sets the mask"
    );
    assert_eq!(c, start, "and the coordinate is put back, not moved");
    // And it keeps refusing, frame after frame.
    for _ in 0..10 {
        assert_eq!(f.physics(&mut c, DIR_E) as i32, impact::EDGE as i32);
        assert_eq!(c, start, "still unmoved");
    }
}

/// A slow fly never reaches the edge in forty frames.
#[test]
fn a_slow_fly_never_reaches_the_edge() {
    let mut f = Fly::new();
    f.fly_speed(1, 5);
    // SpeedAdd is 0 at setting 1 (a fifth of five is one, rounded), so this fly
    // is immobile in practice.
    let mut c = cnc_coord::coord(100, 100);
    let mut edges = 0;
    let mut moved = 0;
    for _ in 0..40 {
        let before = c;
        if f.physics(&mut c, DIR_E) as i32 == impact::EDGE as i32 {
            edges += 1;
        }
        if c != before {
            moved += 1;
        }
    }
    assert_eq!(edges, 0, "no edge impacts in forty frames");
    assert_eq!(moved, 0, "and no movement either");
}

/// Every facing moves the fly, and the direction is the shipped one.
#[test]
fn every_facing_moves_the_fly() {
    for facing in [DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W, DIR_NW] {
        let mut f = Fly::new();
        f.fly_speed(255, 255);
        let start = cnc_coord::coord(0x800, 0x800);
        let mut c = start;
        assert_eq!(
            f.physics(&mut c, facing) as i32,
            impact::NORMAL as i32,
            "facing {} moves",
            facing as i32
        );
        assert_ne!(c, start, "and the coordinate changed");
    }
}
