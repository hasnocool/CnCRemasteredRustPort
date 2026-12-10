// read off the shipped function, not guessed
//
// `TIBERIANDAWN/TOGGLE.CPP:62-67` and `TOGGLE.H:46-77`, with the base bodies
// read off `CONTROL.CPP:70-74`, `:107-131`, `GADGET.CPP:101-117`, `:351-365`,
// `:668-671` and `:691-700`. The returned pseudo-key, the repaint flag and the
// sticky pointer are pinned to the shipped arithmetic; the cursor stands in for
// the input system so the forced-call path can be driven.

use cnc_toggle_td::{
    reset_stuck_on, set_mouse, Toggle, KN_BUTTON, KN_NONE, LEFT_PRESS, LEFT_RELEASE, STICKY_FLAGS,
};

/// The cursor and `StuckOn` are process-global (the differential needs that),
/// so every test that drives `Action` holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_stuck_on();
    set_mouse(0, 0);
    guard
}

#[test]
fn the_shipped_constructor_is_a_sticky_left_button_gadget() {
    let _serial = serial();
    let toggle = Toggle::new(7, 30, 40, 9, 11);
    assert_eq!(toggle.id(), 7);
    assert_eq!((toggle.x(), toggle.y()), (30, 40));
    assert_eq!((toggle.width(), toggle.height()), (9, 11));
    assert_eq!(toggle.flags(), STICKY_FLAGS);
    assert!(toggle.is_sticky());
    assert!(!toggle.is_disabled());
    assert!(!toggle.is_pressed());
    assert!(!toggle.is_on());
    assert!(!toggle.is_toggle_type());
    assert!(!toggle.is_to_repaint());
}

#[test]
fn the_flags_and_key_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(LEFT_PRESS, 0x0001);
    assert_eq!(LEFT_RELEASE, 0x0004);
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(STICKY_FLAGS, 5);
}

#[test]
fn turn_on_and_turn_off_flag_a_repaint() {
    let _serial = serial();
    let mut toggle = Toggle::new(1, 0, 0, 7, 7);
    toggle.turn_on();
    assert!(toggle.is_on());
    assert!(toggle.is_to_repaint());

    toggle.set_to_repaint(false);
    toggle.turn_off();
    assert!(!toggle.is_on());
    assert!(toggle.is_to_repaint());
}

#[test]
fn a_forced_call_inside_the_region_presses_but_reports_false() {
    let _serial = serial();
    let mut toggle = Toggle::new(1, 10, 20, 7, 7);
    set_mouse(10, 20);
    let mut key = 1234;
    // The forced branch updates the pressed state; the base `Action` still sees
    // zero flags and returns false without touching the key.
    assert!(!toggle.action(0, &mut key));
    assert!(toggle.is_pressed());
    assert!(toggle.is_to_repaint());
    assert_eq!(key, 1234);
}

#[test]
fn a_forced_call_outside_the_region_releases_the_pressed_state() {
    let _serial = serial();
    let mut toggle = Toggle::new(1, 10, 20, 7, 7);
    toggle.set_pressed(true);
    toggle.set_to_repaint(false);
    set_mouse(17, 20); // X + Width, one pixel past the shipped region
    let mut key = 0;
    assert!(!toggle.action(0, &mut key));
    assert!(!toggle.is_pressed());
    assert!(toggle.is_to_repaint());
}

#[test]
fn the_region_test_is_the_shipped_unsigned_offset() {
    let _serial = serial();
    let mut toggle = Toggle::new(1, 10, 20, 7, 7);

    // X + Width - 1 is inside.
    set_mouse(16, 26);
    assert!(!toggle.action(0, &mut 0));
    assert!(toggle.is_pressed());

    // One past it is outside.
    set_mouse(17, 26);
    assert!(!toggle.action(0, &mut 0));
    assert!(!toggle.is_pressed());

    // A cursor before the origin underflows the unsigned subtraction, so it is
    // outside rather than "negative but small".
    toggle.set_pressed(true);
    set_mouse(9, 26);
    assert!(!toggle.action(0, &mut 0));
    assert!(!toggle.is_pressed());

    // A cursor above the origin is the same.
    toggle.set_pressed(true);
    set_mouse(10, 19);
    assert!(!toggle.action(0, &mut 0));
    assert!(!toggle.is_pressed());
}

#[test]
fn a_forced_call_with_no_change_reports_false_and_leaves_the_flag() {
    let _serial = serial();
    let mut toggle = Toggle::new(1, 10, 20, 7, 7);
    toggle.set_pressed(true);
    toggle.set_to_repaint(false);
    set_mouse(11, 21);
    assert!(!toggle.action(0, &mut 0));
    assert!(toggle.is_pressed());
    assert!(!toggle.is_to_repaint());
}

#[test]
fn left_press_presses_flags_the_repaint_and_erases_the_key() {
    let _serial = serial();
    let mut toggle = Toggle::new(7, 0, 0, 5, 5);
    let mut key = 0x1234;
    assert!(toggle.action(LEFT_PRESS, &mut key));
    assert!(toggle.is_pressed());
    assert!(toggle.is_to_repaint());
    assert_eq!(key, KN_NONE, "the left press erases the event");
    assert_eq!(toggle.stuck_state(), 1, "the sticky pointer is this gadget");
    assert_eq!(
        toggle.flags(),
        STICKY_FLAGS,
        "the gadget's flags are untouched"
    );
    assert!(!toggle.is_on());
}

#[test]
fn left_release_toggles_only_a_toggle_type() {
    let _serial = serial();
    let mut toggle = Toggle::new(9, 0, 0, 5, 5);
    toggle.set_toggle_type(true);
    toggle.set_pressed(true);
    let mut key = 0x2222;
    assert!(toggle.action(LEFT_RELEASE, &mut key));
    assert!(!toggle.is_pressed());
    assert!(toggle.is_on());
    assert_eq!(key, 9 | KN_BUTTON);
    assert!(toggle.is_to_repaint());
    assert_eq!(toggle.stuck_state(), 0, "the release unsticks the gadget");

    // Turning it off needs another full press/release cycle.
    assert!(toggle.action(LEFT_PRESS, &mut key));
    assert!(toggle.action(LEFT_RELEASE, &mut key));
    assert!(!toggle.is_on());
}

#[test]
fn left_release_leaves_a_plain_button_on_state_alone() {
    let _serial = serial();
    let mut toggle = Toggle::new(3, 0, 0, 5, 5);
    toggle.set_on(true);
    toggle.set_pressed(true);
    let mut key = 0x3333;
    assert!(toggle.action(LEFT_RELEASE, &mut key));
    assert!(toggle.is_on(), "a non-toggle button keeps its on state");
    assert_eq!(key, 3 | KN_BUTTON);
}

#[test]
fn left_release_when_not_pressed_reports_nothing() {
    let _serial = serial();
    let mut toggle = Toggle::new(3, 0, 0, 5, 5);
    let mut key = 0x4444;
    assert!(!toggle.action(LEFT_RELEASE, &mut key));
    assert_eq!(key, 0x4444, "a cleared release does not reach the base");
    assert!(!toggle.is_to_repaint());
}

#[test]
fn press_and_release_in_one_call_reports_the_press() {
    let _serial = serial();
    let mut toggle = Toggle::new(7, 0, 0, 5, 5);
    let mut key = 0x5555;
    assert!(toggle.action(LEFT_PRESS | LEFT_RELEASE, &mut key));
    assert!(toggle.is_pressed());
    assert_eq!(key, KN_NONE, "the press path erases the key last");
    assert_eq!(
        toggle.stuck_state(),
        0,
        "the release in the same call unsticks"
    );
}

#[test]
fn a_zero_id_reports_kn_none_from_the_base() {
    let _serial = serial();
    let mut toggle = Toggle::new(0, 0, 0, 5, 5);
    toggle.set_pressed(true);
    let mut key = 0x6666;
    assert!(toggle.action(LEFT_RELEASE, &mut key));
    assert_eq!(key, KN_NONE, "ID 0 means no pseudo-key at all");
}

#[test]
fn a_non_recognised_flag_still_reports_the_pseudo_key() {
    let _serial = serial();
    let mut toggle = Toggle::new(7, 0, 0, 5, 5);
    let mut key = 0;
    assert!(toggle.action(0x0010, &mut key)); // RIGHTPRESS
    assert_eq!(key, 7 | KN_BUTTON);
    assert!(toggle.is_to_repaint());
    assert!(!toggle.is_pressed());
    assert_eq!(toggle.stuck_state(), 0);
}

#[test]
fn a_non_sticky_gadget_never_sets_the_stuck_pointer() {
    let _serial = serial();
    let mut toggle = Toggle::new(7, 0, 0, 5, 5);
    toggle.set_sticky(false);
    let mut key = 0;
    assert!(toggle.action(LEFT_PRESS, &mut key));
    assert_eq!(key, KN_NONE);
    assert_eq!(toggle.stuck_state(), 0);
}
