//! `SuperClass` from `REDALERT/SUPER.CPP`, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! the differential harness (`cpp/harness/super_diff.cpp`) runs the shipped
//! `SUPER.CPP` against the same closure stub and agrees with the translation
//! over 2,888 checks, and the values pinned below are the ones that harness
//! prints for those inputs.
//!
//! The unit's own arithmetic is the animation stage:
//!
//! ```text
//! stage = 54 * fixed(RechargeTime - Control.Value(), RechargeTime)
//! stage = min(stage, 53)
//! ```
//!
//! `fixed` rounds `numerator/denominator` to a 16.16 value and the integer
//! conversion rounds to the nearest whole, so the stage moves on the first
//! frame and clamps at 53 — 54 is what a *ready* weapon answers, which is why
//! the shipped comment says it "doesn't show complete until really complete".

use cnc_super::{set_frame, Super, NO_SPEAK};

// The voices this file passes, chosen distinct so a mis-stored field shows.
const CHARGING: i8 = 10;
const READY: i8 = 20;
const IMPATIENT: i8 = 30;
const SUSPENDED: i8 = 40;

/// The frame counter is process-wide -- it is the game's clock -- and Rust runs
/// a crate's tests in parallel threads inside one process. So a test that drives
/// the clock, or the voice recorder, takes the lock for its whole body.
static CLOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn take_clock() -> std::sync::MutexGuard<'static, ()> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn weapon(recharge: i32, powered: bool) -> Super {
    Super::new(recharge, powered, CHARGING, READY, IMPATIENT, SUSPENDED)
}

#[test]
fn a_new_weapon_is_absent_unready_and_unarmed() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let s = weapon(100, true);
    assert!(!s.is_present());
    assert!(!s.is_ready());
    assert!(!s.is_one_time());
    assert!(s.is_powered());
    assert_eq!(s.recharge_time(), 100);
    assert_eq!(s.old_stage(), -1, "nothing has been drawn yet");
    assert_eq!(s.anim_stage(), 0);
    assert_eq!(s.control_value(), 0);
    assert!(
        s.control_active(),
        "the timer was armed, but counts from zero"
    );
    assert_eq!(s.charging_voice(), CHARGING);
    assert_eq!(s.ready_voice(), READY);
    assert_eq!(s.impatient_voice(), IMPATIENT);
    assert_eq!(s.suspend_voice(), SUSPENDED);
    assert_eq!(cnc_super::last_speak(), NO_SPEAK);
}

#[test]
fn enable_arms_the_countdown_at_the_current_frame() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(100, true);
    assert!(s.enable(false, false, false));
    assert!(s.is_present());
    assert!(!s.is_ready());
    assert!(!s.is_one_time());
    assert_eq!(
        s.control_value(),
        100,
        "a fresh countdown is the full delay"
    );
    assert_eq!(s.anim_stage(), 0);
    // A second enable does not re-arm.
    assert!(!s.enable(false, false, false));
    assert_eq!(s.control_value(), 100);
    set_frame(20);
    assert_eq!(s.control_value(), 80, "twenty frames of the delay have run");
}

#[test]
fn the_stage_is_fifty_four_times_the_fraction_remaining() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(100, true);
    assert!(s.enable(false, false, false));

    // Measured off the shipped function: the fixed-point arithmetic moves the
    // stage on the first frame and clamps to 53 while the timer is still open.
    for (frame, stage) in [(0, 0), (1, 1), (50, 27), (99, 53), (100, 53)] {
        set_frame(frame);
        assert_eq!(s.anim_stage(), stage, "stage at frame {}", frame);
    }
    // The stage follows `AI`, not the clock read.
    set_frame(100);
    assert!(!s.is_ready(), "nothing has processed the expiry yet");
    assert!(
        s.ai(false),
        "the first AI after the stage clamps reports it"
    );
    assert!(s.is_ready());
    assert_eq!(s.anim_stage(), 54, "a ready weapon answers the full stage");
    assert!(!s.ai(false), "and a ready weapon reports no further redraw");
}

#[test]
fn ai_reports_a_redraw_only_when_the_stage_moves() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(10, true);
    assert!(s.enable(false, false, false));
    // Frame 9: one tick left, the stage is 49 of 54.
    set_frame(9);
    assert!(s.ai(false));
    assert_eq!(s.old_stage(), 49);
    assert!(!s.is_ready());
    // Frame 10: the countdown reads zero; ready and a redraw.
    set_frame(10);
    assert!(s.ai(false));
    assert!(s.is_ready());
    assert_eq!(s.old_stage(), 49, "the stage does not move to become ready");
    assert!(!s.ai(false));
}

#[test]
fn becoming_ready_speaks_the_ready_voice_for_the_player() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(10, true);
    assert!(s.enable(false, true, false));
    assert_eq!(cnc_super::last_speak(), CHARGING as i32);
    set_frame(10);
    assert!(s.ai(true));
    assert_eq!(cnc_super::last_speak(), READY as i32);
    // A non-player weapon says nothing. It is armed at frame 10, so its
    // countdown expires at 20.
    cnc_super::reset_speak();
    let mut t = weapon(10, true);
    assert!(t.enable(false, false, false));
    assert_eq!(cnc_super::last_speak(), NO_SPEAK);
    set_frame(20);
    assert!(t.ai(false));
    assert!(t.is_ready());
    assert_eq!(cnc_super::last_speak(), NO_SPEAK);
}

#[test]
fn discharging_an_ordinary_weapon_starts_a_new_cycle() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(10, true);
    s.enable(false, false, false);
    set_frame(10);
    s.ai(false);
    assert!(s.is_ready());
    assert!(
        !s.discharged(false),
        "an ordinary discharge answers false and recharges"
    );
    assert!(s.is_present());
    assert!(!s.is_ready());
    assert_eq!(s.control_value(), 10, "the new cycle is armed at the delay");
    assert_eq!(s.anim_stage(), 0);
    assert_eq!(s.old_stage(), -1);
}

#[test]
fn discharging_a_one_time_weapon_removes_it() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(10, true);
    s.enable(true, false, false);
    assert!(s.is_one_time());
    set_frame(10);
    s.ai(false);
    assert!(s.is_ready());
    assert!(
        s.discharged(false),
        "a one-time weapon's discharge removes it"
    );
    assert!(!s.is_present());
    assert!(!s.is_one_time(), "and it is no longer a one-time weapon");
}

#[test]
fn a_quiet_enable_suspends_the_fresh_timer_and_says_nothing() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(20, true);
    assert!(s.enable(false, true, true));
    assert_eq!(s.control_value(), 20);
    assert!(
        !s.control_active(),
        "quiet arms the countdown and then suspends it"
    );
    assert_eq!(cnc_super::last_speak(), NO_SPEAK);
    assert!(s.suspend(false), "the weapon resumes from its frozen ticks");
    assert!(s.control_active());
    assert_eq!(s.control_value(), 20);
}

#[test]
fn suspend_freezes_the_ticks_and_reports_the_stale_stage_once() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(100, true);
    s.enable(false, true, false);
    set_frame(30);
    assert!(s.ai(false));
    assert_eq!(s.control_value(), 70);
    assert_eq!(s.anim_stage(), 16);
    assert_eq!(s.old_stage(), 16);

    assert!(s.suspend(true));
    assert!(!s.control_active());
    assert_eq!(s.control_value(), 70, "a paused timer keeps what is left");
    set_frame(80);
    assert_eq!(s.control_value(), 70, "and does not move while paused");
    assert!(s.ai(false), "the stale stage is reported once");
    assert_eq!(s.old_stage(), -1);
    assert!(!s.ai(false), "and only once");
    assert_eq!(
        s.anim_stage(),
        16,
        "the stage itself is unchanged by the pause"
    );

    assert!(s.suspend(false));
    assert!(s.control_active());
    assert_eq!(s.control_value(), 70, "resuming keeps the frozen ticks");
    set_frame(81);
    assert_eq!(s.control_value(), 69);
    assert_eq!(s.anim_stage(), 17);
}

#[test]
fn suspend_only_changes_a_weapon_whose_state_differs() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(100, true);
    assert!(!s.suspend(true), "an absent weapon cannot be suspended");
    s.enable(false, false, false);
    assert!(s.suspend(true));
    assert!(!s.suspend(true), "a paused weapon is not paused again");
    // A ready weapon is outside the suspend rule entirely. (The paused weapon
    // above cannot become ready; this one is armed and left running.)
    let mut t = weapon(10, true);
    set_frame(200);
    t.enable(false, false, false);
    set_frame(210);
    t.ai(false);
    assert!(t.is_ready());
    assert!(!t.suspend(true));
}

#[test]
fn impatient_click_picks_the_voice_by_the_timer() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(100, true);
    s.enable(false, false, false);
    s.impatient_click();
    assert_eq!(cnc_super::last_speak(), IMPATIENT as i32, "the timer runs");
    s.suspend(true);
    cnc_super::reset_speak();
    s.impatient_click();
    assert_eq!(
        cnc_super::last_speak(),
        SUSPENDED as i32,
        "the timer is paused"
    );
}

#[test]
fn a_one_time_weapon_refuses_an_ordinary_removal() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(10, true);
    s.enable(true, false, false);
    assert!(
        !s.remove(false),
        "only a forced removal takes a one-time weapon"
    );
    assert!(s.is_present());
    assert!(s.remove(true));
    assert!(!s.is_present());
}

#[test]
fn remove_needs_a_present_weapon() {
    let _clock = take_clock();
    set_frame(0);
    cnc_super::reset_speak();
    let mut s = weapon(10, true);
    assert!(!s.remove(false));
    s.enable(false, false, false);
    assert!(s.remove(false));
    assert!(!s.is_present());
    assert!(!s.is_ready());
}

#[test]
fn forced_charge_is_a_zero_countdown() {
    let _clock = take_clock();
    set_frame(5);
    cnc_super::reset_speak();
    let mut s = weapon(100, false);
    s.forced_charge(true);
    assert!(!s.is_ready(), "an absent weapon is not charged");
    assert_eq!(cnc_super::last_speak(), NO_SPEAK);

    s.enable(false, false, false);
    set_frame(7);
    cnc_super::reset_speak();
    s.forced_charge(true);
    assert!(s.is_ready());
    assert_eq!(s.control_value(), 0);
    assert_eq!(cnc_super::last_speak(), READY as i32);
}

#[test]
fn the_frame_clock_wraps_like_the_shipped_thirty_two_bit_long() {
    let _clock = take_clock();
    // `Frame` is the shipped Win32 `long`, and the timer subtracts it from
    // `Started` in 32 bits. -10 is 0xFFFFFFF6 to the timer.
    set_frame(-10);
    cnc_super::reset_speak();
    let mut s = weapon(3, true);
    assert!(s.enable(false, false, false));
    assert_eq!(s.control_value(), 3);
    for (frame, value, stage) in [(-9, 2, 18), (-8, 1, 36)] {
        set_frame(frame);
        assert!(s.ai(false));
        assert_eq!(s.control_value(), value, "at frame {}", frame);
        assert_eq!(s.anim_stage(), stage, "at frame {}", frame);
    }
    set_frame(-7);
    assert!(s.ai(false));
    assert!(s.is_ready(), "the wrapped countdown still expires");
    assert_eq!(s.control_value(), 0);
    assert_eq!(s.anim_stage(), 54);
}

#[test]
fn the_no_init_constructor_is_the_stub_zero_state() {
    // The header's `SuperClass(void) : Control(NoInitClass()) {}` leaves every
    // field but the timer indeterminate in the shipped source. The stub's
    // no-init constructor is deterministic, so this pins the stub's state --
    // not an uninitialised one, and not a claim about the shipped bytes.
    let _clock = take_clock();
    set_frame(123);
    cnc_super::reset_speak();
    let s = Super::no_init();
    assert!(!s.is_present());
    assert!(!s.is_ready());
    assert!(!s.is_one_time());
    assert!(!s.is_powered());
    assert_eq!(s.recharge_time(), 0);
    assert_eq!(s.old_stage(), 0);
    assert_eq!(s.anim_stage(), 0);
    assert_eq!(s.control_value(), 0);
    assert_eq!(s.charging_voice(), 0);
    assert_eq!(s.ready_voice(), 0);
}
