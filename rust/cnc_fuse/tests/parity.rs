//! `FuseClass` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/fuse_diff.cpp`), which drives the original C++ and this
//! translation through the same `Arm_Fuse`/`Fuse_Checkup` sequences over the same
//! coordinates, and the same `Fuse_Write`/`Fuse_Read` pair over the same file.
//!
//! Three of the shipped rules below are the opposite of the natural reading, and
//! all three were learned by reading `Fuse_Checkup` rather than by guessing:
//!
//! * **An unarmed fuse reports true.** With `Timer` at zero the `!Timer` guard
//!   fires on the very first checkup -- a fuse that was never armed is a fuse that
//!   has already gone off.
//! * **The timer walks down during arming, and the frame that exhausts arming
//!   returns false.** The `if (Arming) { Arming--; }` branch has no tests in it,
//!   so the exhaustion frame itself does nothing else; the closeness test runs on
//!   the frame *after*.
//! * **The closeness test fires when the distance is *larger* than the one last
//!   recorded, not smaller.** `proximity > Proximity`, with both under
//!   `ICON_LEPTON_W`: a target that was right on top of the fuse and has moved to
//!   within an icon width is a passed-by detection, not an approach one.

use cnc_fuse::{coord_x, coord_y, distance, make_coordinate, FileObject, Fuse, READ, WRITE};

/// A coordinate is two lepton halves, and `COORDINATE` is pinned to 32 bits.
///
/// The shipped `Defines.H` spells it `unsigned long`, which is 32 bits on Win32
/// and 64 on this host. Unpinned the `COORD_COMPOSITE` union offsets would not
/// match the shipped ones and `Coord_X` would read the other half of the
/// coordinate -- which is why the patch asserts the width.
#[test]
fn a_coordinate_is_two_lepton_halves() {
    let coord = make_coordinate(0x1234, 0x5678);
    assert_eq!(std::mem::size_of_val(&coord), 4, "COORDINATE is 32 bits");
    assert_eq!(coord_x(coord), 0x1234, "and X is the low half");
    assert_eq!(coord_y(coord), 0x5678, "and Y is the high half");
    // Every half round-trips.
    for (x, y) in [(0u16, 0u16), (0xFFFF, 0xFFFF), (0x0102, 0x0304)] {
        let c = make_coordinate(x, y);
        assert_eq!((coord_x(c), coord_y(c)), (x, y));
    }
}

/// `Distance` is the shipped near-metric: the larger axis plus half the smaller.
/// It is not Euclidean, and a translation that made it so would fail the
/// differential.
#[test]
fn distance_is_the_shipped_near_metric() {
    let a = make_coordinate(0, 0);
    let b = make_coordinate(0x0064, 0); // 100 lepton east
    assert_eq!(
        distance(a, b),
        100,
        "one axis dominates and it is exactly it"
    );
    // A square: 100 by 100 is 100 + 50, not 141.
    let c = make_coordinate(0x0064, 0x0064);
    assert_eq!(distance(a, c), 150, "the larger axis plus half the smaller");
    // Symmetric.
    assert_eq!(distance(c, a), 150);
    assert_eq!(distance(a, a), 0, "and the same point is zero");
    // Y dominates the same way.
    let d = make_coordinate(0, 0x0064);
    assert_eq!(distance(a, d), 100);
    // An asymmetric case, which is where the "half the smaller" shows: 100 by 20
    // is 100 + 10.
    let e = make_coordinate(0x0064, 0x0014);
    assert_eq!(distance(a, e), 110);
}

/// `Arm_Fuse` clamps: the time is raised to the arming delay when it is shorter,
/// and both are clamped to a byte. So a short time with a long arming delay ends
/// up arming for the arming delay, and its timer is the arming delay too.
#[test]
fn arming_raises_the_time_to_the_arming_delay() {
    let mut f = Fuse::new();
    f.arm_fuse(make_coordinate(0, 0), make_coordinate(0x0400, 0), 5, 40);
    assert_eq!(
        f.timer(),
        40,
        "the shorter time was raised to the arming delay"
    );
    assert_eq!(f.arming(), 40, "and the arming delay itself");
    assert_eq!(f.head_to(), make_coordinate(0x0400, 0));
    // `Proximity` is `Distance(location, target)`, which here is 1024.
    assert_eq!(
        f.proximity(),
        1024,
        "starting at the distance to the target"
    );

    // And a long time stays as it is.
    let mut g = Fuse::new();
    g.arm_fuse(make_coordinate(0, 0), make_coordinate(0x0010, 0), 100, 20);
    assert_eq!(g.timer(), 100, "the longer time is kept");
    assert_eq!(g.arming(), 20);
    assert_eq!(g.proximity(), 16);
}

/// `Arm_Fuse` clamps both values to a byte, so a longer time or arming delay is
/// truncated rather than rejected.
#[test]
fn arming_clamps_to_a_byte() {
    let mut f = Fuse::new();
    f.arm_fuse(
        make_coordinate(0, 0),
        make_coordinate(0x0010, 0),
        0x1FF,
        0x2FF,
    );
    assert_eq!(f.timer(), 0xFF, "the timer is clamped to a byte");
    assert_eq!(f.arming(), 0xFF, "and so is the arming delay");
}

/// **An unarmed fuse reports true.** With `Timer` at zero the `!Timer` guard
/// fires on the very first checkup -- a fuse that was never armed is a fuse that
/// has already gone off. Pinned as shipped, because the natural reading is the
/// opposite and it is the one a caller would rely on.
#[test]
fn an_unarmed_fuse_reports_true() {
    let mut f = Fuse::new();
    assert_eq!(f.timer(), 0);
    assert_eq!(f.arming(), 0);
    assert!(
        f.checkup(make_coordinate(0x0400, 0)),
        "an unarmed fuse has already gone off: `!Timer` fires"
    );
}

/// The timer walks down during arming, and **the frame that exhausts arming
/// returns false** -- the `if (Arming) { Arming--; }` branch has no tests in it.
/// The closeness test runs on the frame *after*.
#[test]
fn the_frame_that_exhausts_arming_returns_false() {
    let mut f = Fuse::new();
    f.arm_fuse(make_coordinate(0, 0), make_coordinate(0, 0), 30, 20);
    for _ in 0..20 {
        assert!(
            !f.checkup(make_coordinate(0, 0)),
            "an arming fuse does not fire however close it is"
        );
    }
    assert_eq!(f.arming(), 0, "and the twentieth frame exhausted it");
    assert_eq!(f.timer(), 30 - 20, "while the timer kept walking down");
    // The frame *after* the exhaustion is the first that can fire, because the
    // `if (Arming) { Arming--; }` branch the exhaustion frame took has no tests
    // in it. Standing on the target, it fires.
    assert!(
        f.checkup(make_coordinate(0, 0)),
        "the frame after the exhaustion, standing on the target, fires"
    );
    assert_eq!(f.timer(), 9, "and the timer walked down on it too");
}

/// A fuse with no arming fires on the timer alone, or on closeness.
#[test]
fn a_fuse_with_no_arming_fires_on_the_timer() {
    let mut f = Fuse::new();
    // Arm against a target far from anywhere the checkups will be, so only the
    // timer can fire it.
    f.arm_fuse(make_coordinate(0, 0), make_coordinate(0x2000, 0x2000), 8, 0);
    for _ in 0..7 {
        assert!(
            !f.checkup(make_coordinate(0x0001, 0x0001)),
            "far from the target, so proximity does not fire it"
        );
    }
    assert_eq!(f.timer(), 1);
    // The eighth frame walks the timer to zero, and the `!Timer` guard fires.
    assert!(
        f.checkup(make_coordinate(0x0001, 0x0001)),
        "the timer running out fires it"
    );
}

/// The closeness test fires in two ways, and the second is the one worth pinning.
///
/// Inside sixteen lepton fires outright. And **larger than the last recorded
/// proximity, under an icon width**, fires too -- a target that was right on top
/// of the fuse and has moved to within an icon width is a passed-by detection.
#[test]
fn the_closeness_test_fires_on_near_and_on_moving_away() {
    // Near enough: inside 16 lepton fires outright.
    let mut near = Fuse::new();
    near.arm_fuse(make_coordinate(0, 0), make_coordinate(0x0010, 0), 60, 0);
    assert!(
        near.checkup(make_coordinate(0x0004, 0)),
        "inside 16 lepton fires outright"
    );
    assert_eq!(
        near.proximity(),
        16,
        "and the early return leaves the armed proximity alone"
    );

    // Moving *away* while close fires: the armed proximity was zero (standing on
    // the target), and 200 lepton is larger but still under the icon width of 256.
    let mut passing = Fuse::new();
    passing.arm_fuse(
        make_coordinate(0x0200, 0),
        make_coordinate(0x0200, 0),
        60,
        0,
    );
    assert_eq!(passing.proximity(), 0, "armed standing on the target");
    assert!(
        !passing.checkup(make_coordinate(0x0000, 0)),
        "moving to 512 lepton away does not fire -- that is past the icon width of 256"
    );
    assert_eq!(passing.proximity(), 512, "and records it");
    // And a *smaller* proximity under the width also does not fire, because the
    // rule wants the new one larger than the recorded one.
    assert!(
        !passing.checkup(make_coordinate(0x0100, 0)),
        "256 lepton is at the width, not under it"
    );
    assert_eq!(passing.proximity(), 256);
    // Now within the width and larger than the recorded zero.
    let mut passed = Fuse::new();
    passed.arm_fuse(
        make_coordinate(0x00C8, 0),
        make_coordinate(0x00C8, 0),
        60,
        0,
    );
    assert!(
        passed.checkup(make_coordinate(0x0000, 0)),
        "200 lepton, under the width and larger than zero, fires"
    );
    // The "record only" path: a proximity *smaller* than the recorded one, under
    // the width. The armed proximity is 100 (the arming location was 100 lepton
    // from the target), and 50 is smaller, so it records and does not fire.
    let mut shrinking = Fuse::new();
    shrinking.arm_fuse(make_coordinate(0x0064, 0), make_coordinate(0, 0), 60, 0);
    assert_eq!(shrinking.proximity(), 100);
    assert!(
        !shrinking.checkup(make_coordinate(0x0032, 0)),
        "50 lepton is smaller than the recorded 100, so it only records"
    );
    assert_eq!(shrinking.proximity(), 50, "and the new one replaces it");
    // And now a larger one under the width fires.
    assert!(
        shrinking.checkup(make_coordinate(0x004B, 0)),
        "75 lepton is larger than the recorded 50 and under the width, so it fires"
    );
}

/// `Fuse_Write`/`Fuse_Read` stream the four fields, in the shipped order, through
/// a `FileClass`. The pair is a round trip, so the file layer and the field order
/// are both covered.
#[test]
fn a_fuse_round_trips_through_a_file() {
    let dir = std::env::temp_dir().join("cnc_fuse_roundtrip");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("fuse.bin");
    let name = path.to_str().unwrap();

    // The four fields, ticked a few frames so none of them is at its default.
    let timer;
    let arming;
    let head_to;
    let proximity;
    {
        let mut f = Fuse::new();
        f.arm_fuse(
            make_coordinate(0x0123, 0x0456),
            make_coordinate(0x0ABC, 0x0DEF),
            77,
            33,
        );
        // `Proximity` is `Distance((0x123,0x456), (0xABC,0xDEF))`: both axes are
        // 2457 apart, so it is 2457 + 2457/2.
        assert_eq!(f.proximity(), 3685);
        for _ in 0..5 {
            f.checkup(make_coordinate(0x0ABC, 0x0DEF));
        }
        timer = f.timer();
        arming = f.arming();
        head_to = f.head_to();
        proximity = f.proximity();

        let mut file = FileObject::with_name(name);
        assert!(file.open(WRITE), "the write mode creates the file");
        f.write(&mut file);
        file.close();
        assert_eq!(
            file.size(),
            8,
            "one byte, one byte, four bytes and two bytes"
        );
    }
    // The arming checkups never reach the closeness test, so `Proximity` is still
    // the armed value and the early `return(true)` on closeness was never taken.
    assert_eq!(timer, 77 - 5);
    assert_eq!(arming, 33 - 5);
    assert_eq!(
        proximity, 3685,
        "the closeness test never ran, so it was not updated"
    );

    {
        let mut g = Fuse::new();
        let mut file = FileObject::with_name(name);
        assert!(file.open(READ));
        g.read(&mut file);
        file.close();
        assert_eq!(g.timer(), timer, "the timer survived the round trip");
        assert_eq!(g.arming(), arming, "and so did the arming counter");
        assert_eq!(g.head_to(), head_to, "and the target coordinate");
        assert_eq!(g.proximity(), proximity, "and the closeness");
    }

    let _ = std::fs::remove_dir_all(&dir);
}
