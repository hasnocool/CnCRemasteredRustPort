//! `FlyClass` from `TIBERIANDAWN/FLY.CPP`, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed** --
//! from the C++ extraction driven by `cpp/harness/fly_td_diff.cpp`'s oracle runs,
//! or from the shipped arithmetic. Where a first reading disagrees, the measured
//! answer is what is pinned:
//!
//! * The throttle is **not** the Red Alert one. TD uses
//!   `Fixed_To_Cardinal(maximum, speed)` = `(maximum * speed + 0x80) >> 8`, so
//!   setting 128 on a ceiling of 18 is **9**, not 18. A first reading carried
//!   over from `cnc_fly` gets this wrong, and the whole-ceiling quirk is pinned
//!   as *absent* here.
//! * `PIXEL_LEPTON_W` is `256 / 24`, which truncates to **10**, not 256.
//! * The edge mask is the literal `0xC000C000`: the top two bits of *each*
//!   16-bit component. Bit 14 of X is an edge; bit 13 of X is not.
//! * The accumulator's carry wraps back past the pixel on frame 5.

use cnc_coord::*;
use cnc_fly_td::{div, fixed_to_cardinal, impact, Fly, MPH_IMMOBILE, PIXEL_LEPTON_W};

// ---------------------------------------------------------------------------
// `Fly_Speed`: the Tiberian Dawn throttle
// ---------------------------------------------------------------------------

/// The throttle is `Fixed_To_Cardinal(maximum, speed)`, the proportional
/// `(maximum * speed + 0x80) >> 8` -- measured, not carried over from RA.
#[test]
fn the_throttle_is_proportional_not_a_whole_ceiling() {
    // Measured: a ceiling of 18 at setting 128 is 9, and at 127 it is also 9
    // (the +0x80 rounds, but a half is a half -- it is not RA's whole ceiling).
    assert_eq!(fixed_to_cardinal(18, 128), 9, "half a ceiling of 18 is 9");
    assert_eq!(
        fixed_to_cardinal(18, 127),
        9,
        "one below the half is also 9"
    );
    assert_eq!(
        fixed_to_cardinal(18, 255),
        18,
        "setting 255 nearly the ceiling"
    );
    assert_eq!(fixed_to_cardinal(18, 256), 18, "setting 256 is the ceiling");
    assert_ne!(
        fixed_to_cardinal(18, 128),
        18,
        "Red Alert's half-rounds-up-to-the-whole-ceiling is NOT this unit"
    );

    // The largest ceiling: 255 at 128 is 128, at 255 is 254 -- never 255 except
    // at setting 256.
    assert_eq!(fixed_to_cardinal(255, 128), 128);
    assert_eq!(fixed_to_cardinal(255, 255), 254);
    assert_eq!(fixed_to_cardinal(255, 256), 255);

    // And the low end rounds a half up: 1 * 127 + 128 = 255 >> 8 = 0;
    // 1 * 128 + 128 = 256 >> 8 = 1.
    assert_eq!(fixed_to_cardinal(1, 127), 0);
    assert_eq!(fixed_to_cardinal(1, 128), 1);
}

/// The end-to-end throttle over **every** setting and ceiling.
#[test]
fn the_throttle_agrees_everywhere() {
    for speed in 0..=255i32 {
        for maximum in 0..=255i32 {
            let mut f = Fly::new();
            f.fly_speed(speed, maximum as u8);
            let want = ((maximum * speed + 0x80) >> 8) as u8;
            assert_eq!(f.get_speed(), want, "speed {} ceiling {}", speed, maximum);
        }
    }
}

/// A new fly is immobile, and an immobile fly does not move however many frames.
#[test]
fn an_immobile_fly_does_not_move() {
    let mut f = Fly::new();
    assert_eq!(f.get_speed(), MPH_IMMOBILE);
    assert_eq!(f.speed_accum(), 0);
    let mut c = coord(100, 100);
    for _ in 0..40 {
        assert_eq!(f.physics(&mut c, DIR_E) as i32, impact::NONE as i32);
    }
    assert_eq!(c, coord(100, 100));
}

// ---------------------------------------------------------------------------
// `div` and the pixel width
// ---------------------------------------------------------------------------

/// `PIXEL_LEPTON_W` is `256 / 24`, which truncates to 10. Not 256.
#[test]
fn the_pixel_is_ten_leptons() {
    assert_eq!(PIXEL_LEPTON_W, 256 / 24);
    assert_eq!(PIXEL_LEPTON_W, 10);
    assert_ne!(PIXEL_LEPTON_W, 256);
}

/// `div` is the shipped division over every numerator, truncated toward zero.
#[test]
fn div_is_the_shipped_division() {
    for denom in [1, 2, 3, 10, 255] {
        for numer in -400..=400i32 {
            let r = div(numer, denom);
            assert_eq!(r.quot, numer / denom, "{} / {}", numer, denom);
            assert_eq!(r.rem, numer % denom, "{} % {}", numer, denom);
        }
    }
}

// ---------------------------------------------------------------------------
// `Physics`: the frame of movement
// ---------------------------------------------------------------------------

/// The accumulator makes the motion sub-pixel, and frame 5 wraps the carry.
///
/// Measured off the shipped function with `SpeedAdd = 18` (setting 255, ceiling
/// 18): the X lepton component and the carry, frame by frame.
#[test]
fn the_accumulator_carries_and_frame_five_wraps() {
    let mut f = Fly::new();
    f.fly_speed(255, 18);
    assert_eq!(f.get_speed(), 18);
    let mut c = coord(100, 100);
    let measured = [
        (109u16, 8u32),
        (128, 6),
        (147, 4),
        (166, 2),
        (185, 0),
        // Frame 5: the carry wraps back past the pixel, so it is 8 again and
        // the move is smaller than the frame before.
        (194, 8),
    ];
    for (frame, (want_x, want_accum)) in measured.iter().enumerate() {
        assert_eq!(
            f.physics(&mut c, DIR_E) as i32,
            impact::NORMAL as i32,
            "frame {} moves",
            frame
        );
        assert_eq!(f.speed_accum(), *want_accum, "frame {}'s carry", frame);
        assert_eq!(coord_x(c), *want_x, "frame {}'s X", frame);
    }
}

/// Forty frames at every ceiling: the carry stays below the pixel, the impact is
/// one of the three shipped outcomes, and eastward movement never goes backwards.
#[test]
fn forty_frames_at_every_ceiling() {
    for maximum in 0..=255u8 {
        let mut f = Fly::new();
        f.fly_speed(255, maximum);
        let speed_add = f.get_speed() as i32;
        let mut c = coord(0x800, 0x800);
        let mut last_x = coord_x(c);
        for frame in 0..40 {
            let before = c;
            let imp = f.physics(&mut c, DIR_E) as i32;
            assert!(
                imp == impact::NONE as i32
                    || imp == impact::NORMAL as i32
                    || imp == impact::EDGE as i32,
                "ceiling {} frame {}: impact {}",
                maximum,
                frame,
                imp
            );
            assert!(
                (f.speed_accum() as i32) < PIXEL_LEPTON_W,
                "ceiling {} frame {}: carry {} is not below the pixel",
                maximum,
                frame,
                f.speed_accum()
            );
            if imp == impact::NONE as i32 {
                assert_eq!(
                    c, before,
                    "ceiling {} frame {}: no impact, no move",
                    maximum, frame
                );
            }
            assert!(
                coord_x(c) >= last_x,
                "ceiling {} frame {}: eastward motion went backwards",
                maximum,
                frame
            );
            last_x = coord_x(c);
            assert_eq!(f.get_speed() as i32, speed_add, "the speed did not drift");
        }
    }
}

/// The edge is the shipped literal mask `0xC000C000`: bit 14 of either component
/// is an edge, bit 13 is not. The coordinate is **put back**.
#[test]
fn the_edge_is_bit_fourteen_of_each_component() {
    for start in [
        coord(0x100, 0xC100),
        coord(0xC100, 0x100),
        coord(0x4000, 0x100),
        coord(0x100, 0x4000),
    ] {
        let mut f = Fly::new();
        f.fly_speed(255, 255);
        let mut c = start;
        assert_eq!(
            f.physics(&mut c, DIR_E) as i32,
            impact::EDGE as i32,
            "start {:08x} is an edge",
            start
        );
        assert_eq!(c, start, "and the coordinate is put back");
        // And it keeps refusing.
        for _ in 0..10 {
            assert_eq!(f.physics(&mut c, DIR_E) as i32, impact::EDGE as i32);
            assert_eq!(c, start);
        }
    }

    // Bit 13 of either component is not in the mask. Measured: the first frame
    // moves east by 248 leptons, 0x100 -> 0x1F8.
    for (start, want) in [
        (coord(0x100, 0x2000), coord(0x1F8, 0x2000)),
        (coord(0x2000, 0x100), coord(0x20F8, 0x100)),
    ] {
        let mut f = Fly::new();
        f.fly_speed(255, 255);
        let mut c = start;
        assert_eq!(
            f.physics(&mut c, DIR_E) as i32,
            impact::NORMAL as i32,
            "start {:08x} is not an edge",
            start
        );
        assert_eq!(c, want, "and it moved");
    }

    // A slow TD fly on an edge coordinate has not moved a pixel on frame 0, so
    // it reports NONE rather than EDGE: the mask is only tested after a move.
    let mut f = Fly::new();
    f.fly_speed(128, 18);
    let start = coord(0x4000, 0x100);
    let mut c = start;
    assert_eq!(f.physics(&mut c, DIR_E) as i32, impact::NONE as i32);
    assert_eq!(c, start, "no pixel, no edge, no move");
}

/// Every facing moves the fly, and the direction is the shipped one.
///
/// Measured: one frame from `(0x800, 0x800)` at ceiling 255, setting 255.
#[test]
fn every_facing_moves_the_fly() {
    let measured = [
        (DIR_N, coord(0x800, 0x0708)),
        (DIR_NE, coord(0x08AD, 0x0753)),
        (DIR_E, coord(0x08F8, 0x0800)),
        (DIR_SE, coord(0x08AD, 0x08AE)),
        (DIR_S, coord(0x0800, 0x08F7)),
        (DIR_SW, coord(0x0752, 0x08AE)),
        (DIR_W, coord(0x0709, 0x0800)),
        (DIR_NW, coord(0x0752, 0x0753)),
    ];
    for (facing, want) in measured {
        let mut f = Fly::new();
        f.fly_speed(255, 255);
        let start = coord(0x800, 0x800);
        let mut c = start;
        assert_eq!(
            f.physics(&mut c, facing) as i32,
            impact::NORMAL as i32,
            "facing {} moves",
            facing as i32
        );
        assert_ne!(c, start);
        assert_eq!(c, want, "facing {} direction", facing as i32);
    }
}
