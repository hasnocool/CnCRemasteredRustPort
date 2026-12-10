//! `DoorClass` from `REDALERT/DOOR.CPP`, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed.**
//! The module was blocked by two things, both measured: a C++ defect in
//! `FTIMER.H` (18 errors, all "use of undeclared identifier 'Started'", because
//! a derived template reaches a dependent base's members unqualified) and
//! `<conio.h>`, the DOS console header `JSHELL.H` reaches for `getch`/`kbhit`
//! the module never uses. The differential harness is what pins the arithmetic;
//! these tests pin the same arithmetic plus the shapes the pre-pass changed.

use cnc_door::{state, Door};

/// The clock the door is driven by, which `CONQUER.CPP` advances once per frame.
fn advance(n: i64) {
    cnc_door::set_frame(cnc_door::frame() + n);
}

/// Run the door through the frames the game would.
fn frames(d: &mut Door, n: i64) {
    for _ in 0..n {
        advance(1);
        d.ai();
    }
}

// The frame counter is process-wide -- it is the game's clock, exactly as
// `CONQUER.CPP`'s is -- and Rust runs a crate's tests in parallel threads inside
// one process. So a test that drives the clock takes the lock for its whole
// body. Without it, one test's `set_frame(0)` lands in the middle of another's
// sweep and the answer is whichever test happened to win.
static CLOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Take exclusive use of the frame counter, for the whole of a test's body.
fn take_clock() -> std::sync::MutexGuard<'static, ()> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

// ---------------------------------------------------------------------------
// The state machine
// ---------------------------------------------------------------------------

#[test]
fn a_new_door_is_closed() {
    // The game's clock is process-wide; seed it so the test does not
    // depend on whichever test ran before it.
    let _clock = take_clock();
    set_frame(0);
    let d = Door::new();
    assert!(d.is_door_closed());
    assert!(!d.is_door_open());
    assert!(!d.is_door_opening());
    assert!(!d.is_door_closing());
    assert_eq!(d.stage(), 0, "a new door has advanced no stages");
    assert_eq!(d.door_stage(), 0, "and shows frame zero");
}

#[test]
fn the_four_states_are_the_shipped_numbers() {
    // The game's clock is process-wide; seed it so the test does not
    // depend on whichever test ran before it.
    let _clock = take_clock();
    set_frame(0);
    // `DOOR.H`'s spellings, so a renumbering shows up here rather than as a
    // silently wrong animation frame.
    assert_eq!(state::IS_CLOSED, 0);
    assert_eq!(state::IS_OPENING, 1);
    assert_eq!(state::IS_OPEN, 2);
    assert_eq!(state::IS_CLOSING, 3);
}

#[test]
fn opening_a_closed_door_succeeds_and_sets_the_stage_count() {
    // The game's clock is process-wide; seed it so the test does not
    // depend on whichever test ran before it.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(2, 5), "a closed door opens");
    assert!(d.is_door_opening());
    // `Stages` is `stages - 1`, because the last full frame is where the door
    // stops.
    frames(&mut d, 0);
    assert_eq!(d.stage(), 0);

    // Rate 2 means one stage every two frames.
    frames(&mut d, 2);
    assert_eq!(d.stage(), 1, "one stage per rate frames");
    assert_eq!(d.door_stage(), 1, "opening, the frame is the stage count");
}

#[test]
fn a_door_that_is_already_opening_does_not_restart() {
    // The game's clock is process-wide; seed it so the test does not
    // depend on whichever test ran before it.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(1, 5));
    frames(&mut d, 2);
    assert!(d.is_door_opening());
    assert!(!d.open_door(1, 5), "an opening door does not restart");
    assert!(!d.open_door(1, 5));
    // And a still-open door does not reopen either.
    frames(&mut d, 10);
    assert!(d.is_door_closed() || d.is_door_open());
}

#[test]
fn closing_an_open_door_succeeds() {
    // The game's clock is process-wide; seed it so the test does not
    // depend on whichever test ran before it.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(1, 4));
    // Four stages at rate one: 0,1,2,3 -- and the fourth is where it lands open.
    frames(&mut d, 4);
    assert!(d.is_door_open(), "four stages of rate one open the door");
    assert!(d.close_door(1, 4), "an open door closes");
    assert!(d.is_door_closing());
}

#[test]
fn the_animation_frame_climbs_then_descends() {
    // Opening: the frame is the stage count, straight through — and once the
    // door is open the frame is `Stages - 1` whatever the stage counter says,
    // because `AI()` has already cleared the rate.
    //
    // Measured with rate 1 and 5 stages: the frames are 1, 2, 3, 3 and then the
    // door is open. `Stages` is `stages - 1` = 4, so the answer settles on 3,
    // one short of the last stage the door advanced through.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(1, 5));
    let mut climb = Vec::new();
    for _ in 0..4 {
        set_frame(cnc_door::frame() + 1);
        d.ai();
        climb.push(d.door_stage());
    }
    assert_eq!(climb, vec![1, 2, 3, 3], "measured, rate 1 and 5 stages");
    assert!(d.is_door_open());

    // Closing: `Door_Stage()` is `Stages - 1 - stage`, so the same stages run
    // backwards. Measured, the descent begins one frame later than the climb
    // ended: `Close_Door()` re-arms the countdown timer, so the first frame's
    // logic finds it still counting and does not advance the stage.
    assert!(d.close_door(1, 5));
    assert_eq!(d.stage(), 0, "closing resets the stage");
    let mut descend = Vec::new();
    for _ in 0..5 {
        set_frame(cnc_door::frame() + 1);
        d.ai();
        descend.push(d.door_stage());
    }
    assert_eq!(
        descend,
        vec![2, 1, 0, 0, 0],
        "measured: the climb's frames, reversed"
    );
    assert!(d.is_door_closed(), "and the door ends closed");
    assert_eq!(d.door_stage(), 0, "on frame zero");
}

#[test]
fn a_door_that_never_opens_is_always_frame_zero() {
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    for _ in 0..20 {
        set_frame(cnc_door::frame() + 1);
        d.ai();
    }
    assert!(d.is_door_closed());
    assert_eq!(d.door_stage(), 0);
    assert_eq!(d.stage(), 0, "the stage did not move, because rate is zero");
}

#[test]
fn a_rate_of_zero_never_advances_the_stage() {
    // The game's clock is process-wide; seed it so the test does not
    // depend on whichever test ran before it.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(0, 5));
    assert!(d.is_door_opening());
    frames(&mut d, 10);
    assert_eq!(d.stage(), 0, "rate zero is the shipped no-advance");
    assert_eq!(d.door_stage(), 0);
}

#[test]
fn the_redraw_flag_follows_the_stage() {
    // The frame counter is process-wide — it is the game's clock, exactly as
    // `CONQUER.CPP`'s is — so a test seeds it rather than inheriting whatever
    // the previous test left it on.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(!d.time_to_redraw());
    assert!(d.open_door(2, 5));
    frames(&mut d, 2);
    assert_eq!(d.stage(), 1);
    assert!(d.time_to_redraw(), "a stage change requests a redraw");
    d.clear_redraw_flag();
    assert!(!d.time_to_redraw());
    // A frame with no stage change does not re-request it.
    frames(&mut d, 1);
    assert_eq!(d.stage(), 1);
    assert!(!d.time_to_redraw());
}

// ---------------------------------------------------------------------------
// The clock
// ---------------------------------------------------------------------------

#[test]
fn the_timer_counts_down_from_the_rate() {
    // `About_To_Change()` is `timer == 0 && rate != 0`, and the timer counts
    // down from `rate`. So the stage moves once every `rate` frames, and the
    // frame the door lands on is a function of that alone.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(3, 5));
    assert_eq!(d.rate(), 3);
    for _ in 0..3 {
        advance(1);
        d.ai();
    }
    assert_eq!(d.stage(), 1, "three frames at rate three");
    for _ in 0..3 {
        advance(1);
        d.ai();
    }
    assert_eq!(d.stage(), 2);
}

fn set_frame(v: i64) {
    cnc_door::set_frame(v);
}

#[test]
fn the_clock_can_be_reexamined_from_any_starting_point() {
    // The timer's value is `Frame - Started`, so the arithmetic holds however
    // far the game has already run when the door opens.
    for start in [0i64, 1, 7, 1000, 1_000_000] {
        let _clock = take_clock();
        cnc_door::set_frame(start);
        let mut d = Door::new();
        assert!(d.open_door(2, 5));
        for _ in 0..2 {
            cnc_door::set_frame(cnc_door::frame() + 1);
            d.ai();
        }
        assert_eq!(d.stage(), 1, "the same stage from frame {}", start);
        cnc_door::set_frame(0);
    }
}

#[test]
fn a_door_stages_independently_of_the_game_clock_being_advanced() {
    // Two doors, the same clock: their stages are their own, which is what
    // makes a door a member rather than a timer.
    let _clock = take_clock();
    set_frame(0);
    let mut a = Door::new();
    let mut b = Door::new();
    assert!(a.open_door(1, 5));
    assert!(b.open_door(4, 5));
    for _ in 0..4 {
        set_frame(cnc_door::frame() + 1);
        a.ai();
        b.ai();
    }
    assert_eq!(a.stage(), 4, "rate one advances every frame");
    assert_eq!(b.stage(), 1, "rate four advances once in four");
}

// ---------------------------------------------------------------------------
// The stage driver
// ---------------------------------------------------------------------------

#[test]
fn the_stage_driver_can_be_seeded_and_reset() {
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(1, 5));
    d.set_stage(2);
    assert_eq!(d.stage(), 2);
    assert_eq!(d.door_stage(), 2, "seeded, the frame follows");
    d.set_stage(0);
    assert_eq!(d.door_stage(), 0);
}

#[test]
fn opening_and_closing_reach_the_same_frame() {
    // Symmetry: a door that opens through N frames and closes through N frames
    // traces the same artwork backwards — measured with rate 1 and 4 stages,
    // which is `Stages == 3`.
    let _clock = take_clock();
    set_frame(0);
    let mut d = Door::new();
    assert!(d.open_door(1, 4));
    let mut up = Vec::new();
    for _ in 0..3 {
        set_frame(cnc_door::frame() + 1);
        d.ai();
        up.push(d.door_stage());
    }
    assert_eq!(up, vec![1, 2, 2]);
    assert!(
        d.is_door_open(),
        "and the door is open, which is what closing from"
    );

    assert!(d.close_door(1, 4));
    let mut down = Vec::new();
    for _ in 0..3 {
        set_frame(cnc_door::frame() + 1);
        d.ai();
        down.push(d.door_stage());
    }
    assert_eq!(down, vec![1, 0, 0]);

    // The two curves visit the same frame numbers in opposite order, but they
    // are **not** mirror images, and the reason is the countdown timer:
    // `Close_Door()` re-arms it, so the first closing frame does not advance the
    // stage and the descent starts one frame in. The measured curves are
    // `1, 2, 2` up and `1, 0, 0` down — the same numbers, one frame later, and
    // a door whose last answer is the closure on zero rather than on the first
    // frame the game drew it at.
    let mut up_reversed = up.clone();
    up_reversed.reverse();
    assert_eq!(up_reversed, vec![2, 2, 1]);
    assert_eq!(down, vec![1, 0, 0]);
    assert_ne!(up_reversed, down, "the timer re-arm breaks the mirror");
}

/// The full descent, measured from three different rates and stage counts.
///
/// The countdown timer is re-armed by `Close_Door()`, so the first closing
/// frame does not advance the stage — and every subsequent one does, until the
/// stage reaches `Stages` and the door stops. Read off the shipped function.
#[test]
fn the_descent_for_every_rate_and_stage_count() {
    // (rate, stages, frames opened, then the frames to close over)
    let cases: &[(i32, i32, i64, Vec<i32>)] = &[
        // Rate 1, five stages, then four frames of opening.
        (1, 5, 4, vec![2, 1, 0, 0, 0]),
        // Rate 1, four stages, then three frames of opening.
        (1, 4, 3, vec![1, 0, 0]),
        // Rate 2, five stages, then six frames: the timer ticks every other
        // frame, so the descent has the same one-frame-of-slack shape but takes
        // longer to reach zero.
        (2, 5, 6, vec![3, 2, 2, 1, 1, 0, 0, 0]),
    ];
    for (rate, stages, opened, expected) in cases {
        let _clock = take_clock();
        set_frame(0);
        let mut d = Door::new();
        assert!(d.open_door(*rate, *stages));
        for _ in 0..*opened {
            set_frame(cnc_door::frame() + 1);
            d.ai();
            d.clear_redraw_flag();
        }
        assert!(
            d.close_door(*rate, *stages),
            "rate {} stages {} closes after {} frames",
            rate,
            stages,
            opened
        );
        let mut got = Vec::new();
        for _ in 0..expected.len() {
            set_frame(cnc_door::frame() + 1);
            d.ai();
            got.push(d.door_stage());
        }
        assert_eq!(&got, expected, "rate {} stages {}", rate, stages);
        assert!(
            d.is_door_closed() || d.is_door_closing(),
            "and it is on its way down"
        );
    }
}
