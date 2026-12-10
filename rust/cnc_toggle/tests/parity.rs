// read off the shipped function, not guessed
//
// `REDALERT/TOGGLE.CPP:62-68,86-90,108-112,137-194` and `TOGGLE.H:46-76`, with
// the base bodies read off `CONTROL.CPP:71-76,122-151` and
// `GADGET.CPP:109-115,391-405,713-716,736-743`. The hit test, the two key
// writes, the flag clearing and the sticky pointer are pinned here, and so are
// the shipped `LEFTPRESS`/`LEFTRELEASE`/`KN_NONE`/`KN_BUTTON` values.

use cnc_toggle::{
    reset_stuck_on, set_mouse, stuck_on_is_set, Toggle, KN_BUTTON, KN_NONE, LEFTPRESS, LEFTRELEASE,
    RIGHTPRESS, TOGGLE_FLAGS,
};

/// The cursor and the sticky pointer are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

const SENTINEL: u32 = 0x1234;

#[test]
fn the_shipped_constructor_is_a_sticky_off_toggle() {
    let _serial = serial();
    reset_stuck_on();
    let toggle = Toggle::new(3, 10, 20, 30, 40);

    assert_eq!(toggle.id(), 3);
    assert_eq!((toggle.x(), toggle.y()), (10, 20));
    assert_eq!((toggle.width(), toggle.height()), (30, 40));
    assert_eq!(toggle.flags(), TOGGLE_FLAGS);
    assert!(toggle.is_sticky());
    assert!(!toggle.is_disabled());
    assert!(!toggle.is_pressed());
    assert!(!toggle.is_on());
    assert!(!toggle.is_toggle_type());
    assert!(!toggle.is_to_repaint());
}

#[test]
fn the_shipped_flags_and_keys_are_the_pinned_values() {
    let _serial = serial();
    assert_eq!(LEFTPRESS, 0x0001);
    assert_eq!(LEFTRELEASE, 0x0004);
    assert_eq!(RIGHTPRESS, 0x0010);
    assert_eq!(TOGGLE_FLAGS, 0x0005);
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
}

#[test]
fn turn_on_and_turn_off_move_the_on_bit_and_flag_a_redraw() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(1, 0, 0, 10, 10);

    toggle.turn_on();
    assert!(toggle.is_on());
    assert!(toggle.is_to_repaint());

    toggle.turn_off();
    assert!(!toggle.is_on());
    assert!(toggle.is_to_repaint());
}

#[test]
fn a_forced_call_over_the_button_presses_it_and_flags_a_redraw() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(1, 10, 20, 30, 40);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(
        !toggle.action(0, &mut key),
        "a forced call never returns true"
    );
    assert!(toggle.is_pressed());
    assert!(toggle.is_to_repaint());
    assert_eq!(key, SENTINEL, "a forced call never writes the key");
}

#[test]
fn a_forced_call_outside_releases_a_pressed_button() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(1, 10, 20, 30, 40);
    set_mouse(15, 25);
    let mut key = SENTINEL;
    assert!(!toggle.action(0, &mut key));
    assert!(toggle.is_pressed());

    set_mouse(100, 100);
    assert!(!toggle.action(0, &mut key));
    assert!(!toggle.is_pressed());
    assert!(toggle.is_to_repaint());
    assert_eq!(key, SENTINEL);
}

#[test]
fn the_shipped_hit_test_has_no_lower_bound_and_is_half_open() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(1, 10, 20, 30, 40);

    // `(mouse - origin) < extent` only: a cursor above or left of the button
    // still counts as over it.
    let mut key = SENTINEL;
    set_mouse(0, 0);
    assert!(!toggle.action(0, &mut key));
    assert!(
        toggle.is_pressed(),
        "negative offsets pass the shipped test"
    );
    assert!(!toggle.action(0, &mut key));
    assert!(toggle.is_pressed());

    // The far edge is exclusive.
    set_mouse(40, 20);
    assert!(!toggle.action(0, &mut key));
    assert!(!toggle.is_pressed(), "x == X + Width is outside");
}

#[test]
fn a_left_press_presses_the_button_erases_the_key_and_sticks() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(7, 10, 20, 30, 40);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(toggle.action(LEFTPRESS, &mut key));
    assert!(toggle.is_pressed());
    assert!(toggle.is_to_repaint());
    assert_eq!(key, KN_NONE, "the press branch erases the event");
    assert!(stuck_on_is_set(), "the sticky flag takes the pointer");
}

#[test]
fn a_left_release_clears_the_sticky_pointer() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(7, 10, 20, 30, 40);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(toggle.action(LEFTPRESS, &mut key));
    assert!(stuck_on_is_set());

    assert!(toggle.action(LEFTRELEASE, &mut key));
    assert!(!stuck_on_is_set());
    assert!(!toggle.is_pressed());
}

#[test]
fn a_release_over_a_pressed_toggle_type_turns_it_on_and_returns_the_id_key() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(9, 10, 20, 30, 40);
    toggle.set_toggle_type(true);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(toggle.action(LEFTPRESS, &mut key));
    assert!(!toggle.is_on());

    assert!(toggle.action(LEFTRELEASE, &mut key));
    assert!(toggle.is_on(), "the release toggles the on bit");
    assert!(!toggle.is_pressed());
    assert_eq!(key, 9 | KN_BUTTON, "the base action writes the ID key");
    assert!(!stuck_on_is_set());
}

#[test]
fn a_release_without_a_toggle_type_keeps_the_on_bit() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(9, 10, 20, 30, 40);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(toggle.action(LEFTPRESS, &mut key));
    assert!(toggle.action(LEFTRELEASE, &mut key));
    assert!(!toggle.is_on());
    assert!(!toggle.is_pressed());
    assert_eq!(key, 9 | KN_BUTTON);
}

#[test]
fn a_release_outside_the_button_does_not_toggle() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(9, 10, 20, 30, 40);
    toggle.set_toggle_type(true);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(toggle.action(LEFTPRESS, &mut key));
    set_mouse(100, 100);
    assert!(toggle.action(LEFTRELEASE, &mut key));
    assert!(!toggle.is_on(), "the cursor left before the release");
    assert!(!toggle.is_pressed());
    assert_eq!(key, 9 | KN_BUTTON);
}

#[test]
fn a_release_without_a_press_is_swallowed_and_leaves_the_key_alone() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(9, 10, 20, 30, 40);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(
        !toggle.action(LEFTRELEASE, &mut key),
        "the cleared flag leaves a forced base call"
    );
    assert!(!toggle.is_pressed());
    assert!(!toggle.is_on());
    assert_eq!(key, SENTINEL, "no action flag reaches the base");
    assert!(!toggle.is_to_repaint());
}

#[test]
fn a_combined_press_and_release_handles_only_the_press() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(9, 10, 20, 30, 40);
    toggle.set_toggle_type(true);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(toggle.action(LEFTPRESS | LEFTRELEASE, &mut key));
    assert!(toggle.is_pressed(), "the release bit was not processed");
    assert!(!toggle.is_on());
    assert_eq!(key, KN_NONE);
    // The first `Sticky_Process(flags)` sees both bits: it sets the pointer on
    // LEFTPRESS and clears it again on LEFTRELEASE in the same call.
    assert!(!stuck_on_is_set());
}

#[test]
fn a_zero_id_press_still_returns_kn_none() {
    let _serial = serial();
    reset_stuck_on();
    let mut toggle = Toggle::new(0, 10, 20, 30, 40);
    set_mouse(15, 25);

    let mut key = SENTINEL;
    assert!(toggle.action(LEFTPRESS, &mut key));
    assert_eq!(key, KN_NONE);
}
