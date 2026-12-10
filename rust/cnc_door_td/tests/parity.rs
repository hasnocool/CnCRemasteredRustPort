//! `DoorClass` from `TIBERIANDAWN/DOOR.CPP`, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed.**
//! The values come from the extracted `TIBERIANDAWN/DOOR.CPP` built beside the
//! translation, not from the Red Alert crate -- the TD twin's clock is different
//! bytes, and its constants are asserted below.
//!
//! The shapes a first reading gets wrong, and what the shipped code actually
//! does (all measured):
//!
//! * `Stages` is `stages - 1`, so a request for five frames advances four and
//!   stops on the fourth.
//! * A one-stage door lands open on its first rate-1 frame and `Door_Stage()`
//!   then answers **-1**, because `IS_OPEN` returns `Stages - 1` and `Stages`
//!   is zero.
//! * `Close_Door()` re-arms the byte countdown (`Set_Rate` sets `Rate` and
//!   `StageTimer` together), so at rate 2 and 3 the descent's first frame does
//!   not advance the stage.
//! * The rate and the stage count are truncated to `unsigned char`:
//!   `Open_Door(256, 5)` opens a door that never advances, and
//!   `Open_Door(1, 258)` stores `Stages == 1`, so one frame lands it open on
//!   frame 0.

use cnc_door_td::{state, Door};

/// Run the door through the frames the game would.
fn frames(d: &mut Door, n: i64) {
    for _ in 0..n {
        d.ai();
    }
}

// ---------------------------------------------------------------------------
// The state machine
// ---------------------------------------------------------------------------

#[test]
fn a_new_door_is_closed() {
    let mut d = Door::new();
    assert!(d.is_door_closed());
    assert!(!d.is_door_open());
    assert!(!d.is_door_opening());
    assert!(!d.is_door_closing());
    assert_eq!(d.stage(), 0, "a new door has advanced no stages");
    assert_eq!(d.stage_timer(), 0, "and carries a stopped byte clock");
    assert_eq!(d.rate(), 0);
    assert_eq!(d.stages(), 0, "the shipped Stages field");
    assert_eq!(d.door_stage(), 0, "and shows frame zero");
}

#[test]
fn the_four_states_are_the_shipped_numbers() {
    assert_eq!(state::IS_CLOSED, 0);
    assert_eq!(state::IS_OPENING, 1);
    assert_eq!(state::IS_OPEN, 2);
    assert_eq!(state::IS_CLOSING, 3);
}

#[test]
fn opening_a_closed_door_succeeds_and_sets_the_stage_count() {
    let mut d = Door::new();
    assert!(d.open_door(2, 5), "a closed door opens");
    assert!(d.is_door_opening());
    assert_eq!(d.stages(), 4, "Stages is stages - 1");
    assert_eq!(d.stage(), 0);
    assert_eq!(d.rate(), 2);
    assert_eq!(d.stage_timer(), 2, "Set_Rate seeds the byte countdown");

    // Rate 2: the first frame counts 2 -> 1 and does not advance.
    frames(&mut d, 1);
    assert_eq!(d.stage(), 0);
    assert_eq!(d.stage_timer(), 1);
    assert_eq!(d.door_stage(), 0);

    // The second frame counts 1 -> 0, advances, and re-seeds the countdown.
    frames(&mut d, 1);
    assert_eq!(d.stage(), 1);
    assert_eq!(d.stage_timer(), 2);
    assert_eq!(d.door_stage(), 1, "opening, the frame is the stage count");
}

#[test]
fn a_door_that_is_already_opening_does_not_restart() {
    let mut d = Door::new();
    assert!(d.open_door(1, 5));
    frames(&mut d, 2);
    assert!(d.is_door_opening());
    assert!(!d.open_door(1, 5), "an opening door does not restart");
    frames(&mut d, 10);
    assert!(d.is_door_open());
    assert!(!d.open_door(1, 5), "and an open door does not reopen");
}

#[test]
fn closing_an_open_door_succeeds() {
    let mut d = Door::new();
    assert!(d.open_door(1, 4));
    frames(&mut d, 3);
    assert!(
        d.is_door_open(),
        "three frames of rate one open a four-stage door"
    );
    assert!(d.close_door(1, 4), "an open door closes");
    assert!(d.is_door_closing());
    assert_eq!(d.stage(), 0, "Close_Door resets the stage driver");
}

#[test]
fn the_animation_frame_climbs_then_descends() {
    // Measured, rate 1 and 5 stages: the climb is 1, 2, 3, 3 -- `Stages` is 4,
    // so the fourth frame lands the door open and the frame settles one below
    // the stage count.
    let mut d = Door::new();
    assert!(d.open_door(1, 5));
    let mut climb = Vec::new();
    for _ in 0..4 {
        d.ai();
        climb.push(d.door_stage());
    }
    assert_eq!(climb, vec![1, 2, 3, 3], "measured, rate 1 and 5 stages");
    assert!(d.is_door_open());
    assert_eq!(d.stage(), 4);
    assert_eq!(d.rate(), 0, "reaching the last frame stops the driver");

    // `Close_Door()` re-arms the countdown; at rate 1 that still advances on
    // the very next frame. Measured: 2, 1, 0, 0, 0.
    assert!(d.close_door(1, 5));
    assert_eq!(d.door_stage(), 3, "closing starts at Stages - 1");
    let mut descend = Vec::new();
    for _ in 0..5 {
        d.ai();
        descend.push(d.door_stage());
    }
    assert_eq!(descend, vec![2, 1, 0, 0, 0]);
    assert!(d.is_door_closed());
}

#[test]
fn a_door_that_never_opens_is_always_frame_zero() {
    let mut d = Door::new();
    frames(&mut d, 20);
    assert!(d.is_door_closed());
    assert_eq!(d.door_stage(), 0);
    assert_eq!(d.stage(), 0, "the stage did not move, because rate is zero");
}

#[test]
fn a_rate_of_zero_never_advances_the_stage() {
    let mut d = Door::new();
    assert!(d.open_door(0, 5));
    assert!(d.is_door_opening());
    frames(&mut d, 10);
    assert_eq!(d.stage(), 0, "rate zero is the shipped no-advance");
    assert_eq!(d.door_stage(), 0);
}

#[test]
fn the_redraw_flag_follows_the_stage() {
    let mut d = Door::new();
    assert!(!d.time_to_redraw());
    assert!(d.open_door(2, 5));
    d.ai();
    assert!(
        !d.time_to_redraw(),
        "a frame with no stage change does not set it"
    );
    d.ai();
    assert_eq!(d.stage(), 1);
    assert!(d.time_to_redraw(), "a stage change requests a redraw");
    d.clear_redraw_flag();
    assert!(!d.time_to_redraw());
}

// ---------------------------------------------------------------------------
// The shipped quirks
// ---------------------------------------------------------------------------

#[test]
fn a_one_stage_door_lands_open_showing_minus_one() {
    // Rate 1: the first frame advances the stage to 1, `1 >= Stages(0)` fires,
    // the door stops open, and `Door_Stage()` is `Stages - 1` = -1.
    let mut d = Door::new();
    assert!(d.open_door(1, 1));
    assert_eq!(d.stages(), 0, "Stages is stages - 1");
    d.ai();
    assert!(d.is_door_open());
    assert_eq!(d.door_stage(), -1, "the shipped minus-one frame");

    // Rate 2: the same door, one frame later, because the countdown has not
    // reached zero yet.
    let mut d = Door::new();
    assert!(d.open_door(2, 1));
    d.ai();
    assert!(d.is_door_opening());
    assert_eq!(d.door_stage(), 0);
    d.ai();
    assert!(d.is_door_open());
    assert_eq!(d.door_stage(), -1);
}

#[test]
fn close_door_rearms_the_byte_countdown() {
    // Measured on the shipped source: after `Close_Door(3, 6)` the countdown is
    // 3 again, and the stage first moves on the third closing frame.
    let mut d = Door::new();
    assert!(d.open_door(3, 6));
    frames(&mut d, 15);
    assert!(d.is_door_open());
    assert_eq!(d.stage(), 5);
    assert_eq!(d.door_stage(), 4);

    assert!(d.close_door(3, 6));
    assert_eq!(d.stage_timer(), 3, "the re-arm is the quirk");
    assert_eq!(
        d.door_stage(),
        4,
        "and the closing frame starts at Stages - 1"
    );
    frames(&mut d, 2);
    assert_eq!(d.stage(), 0, "two frames not yet three");
    assert_eq!(d.door_stage(), 4);
    frames(&mut d, 1);
    assert_eq!(d.stage(), 1, "the third frame advances");
    assert_eq!(d.door_stage(), 3);
}

#[test]
fn the_descent_for_several_rate_and_stage_pairs() {
    // (rate, stages, frames to reach open, measured closing frames)
    let cases: &[(i32, i32, i64, Vec<i32>)] = &[
        (1, 5, 4, vec![2, 1, 0, 0, 0]),
        (1, 4, 3, vec![1, 0, 0]),
        (2, 5, 8, vec![3, 2, 2, 1, 1, 0, 0, 0]),
        (3, 6, 15, vec![4, 4, 3, 3, 3, 2, 2, 2, 1, 1, 1, 0, 0, 0, 0]),
    ];
    for (rate, stages, opened, expected) in cases {
        let mut d = Door::new();
        assert!(d.open_door(*rate, *stages));
        frames(&mut d, *opened);
        assert!(
            d.is_door_open(),
            "rate {} stages {} opens in {} frames",
            rate,
            stages,
            opened
        );
        assert!(d.close_door(*rate, *stages));
        let mut got = Vec::new();
        for _ in 0..expected.len() {
            d.ai();
            got.push(d.door_stage());
        }
        assert_eq!(&got, expected, "rate {} stages {}", rate, stages);
        assert!(d.is_door_closed());
    }
}

#[test]
fn opening_and_closing_visit_the_same_frames_in_opposite_order() {
    // Measured, rate 1 and 4 stages: up is 1, 2, 2 and down is 1, 0, 0. They
    // are not mirror images because the last open frame repeats, and the
    // closing side reaches the closed frame twice.
    let mut d = Door::new();
    assert!(d.open_door(1, 4));
    let mut up = Vec::new();
    for _ in 0..3 {
        d.ai();
        up.push(d.door_stage());
    }
    assert_eq!(up, vec![1, 2, 2]);
    assert!(d.is_door_open());

    assert!(d.close_door(1, 4));
    let mut down = Vec::new();
    for _ in 0..3 {
        d.ai();
        down.push(d.door_stage());
    }
    assert_eq!(down, vec![1, 0, 0]);
    assert!(d.is_door_closed());
}

// ---------------------------------------------------------------------------
// The TD widths, which are where a Red Alert copy goes wrong
// ---------------------------------------------------------------------------

#[test]
fn the_rate_truncates_to_unsigned_char() {
    // 256 as an `unsigned char` is 0: the door is "opening" forever and never
    // advances, which is what the shipped `Control.Set_Rate(rate)` does.
    let mut d = Door::new();
    assert!(d.open_door(256, 5));
    assert_eq!(d.rate(), 0, "256 truncates to 0");
    assert_eq!(d.stage_timer(), 0);
    frames(&mut d, 20);
    assert!(d.is_door_opening());
    assert_eq!(d.stage(), 0);
    assert_eq!(d.door_stage(), 0);

    // 257 truncates to 1: one stage per frame.
    let mut d = Door::new();
    assert!(d.open_door(257, 5));
    assert_eq!(d.rate(), 1);
    frames(&mut d, 2);
    assert_eq!(d.stage(), 2);
    assert_eq!(d.door_stage(), 2);
}

#[test]
fn the_stage_count_truncates_to_unsigned_char() {
    // `Stages = stages - 1` stores an `unsigned char`: 258 - 1 = 257 -> 1.
    let mut d = Door::new();
    assert!(d.open_door(1, 258));
    assert_eq!(d.stages(), 1, "257 truncates to 1");
    d.ai();
    assert!(d.is_door_open());
    assert_eq!(d.door_stage(), 0, "Stages - 1 = 0");
}

#[test]
fn the_stage_driver_can_be_seeded_and_reset() {
    let mut d = Door::new();
    assert!(d.open_door(1, 5));
    d.set_stage(2);
    assert_eq!(d.stage(), 2);
    assert_eq!(d.door_stage(), 2, "opening, the frame follows the stage");
    d.set_stage(0);
    assert_eq!(d.door_stage(), 0);
}
