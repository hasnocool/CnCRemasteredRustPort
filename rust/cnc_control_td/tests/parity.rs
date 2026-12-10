// read off the shipped function, not guessed
//
// `TIBERIANDAWN/CONTROL.CPP:70-74,99-122,142-145,165-167,193-199` and
// `CONTROL.H:54-80`, with the base bodies read off `GADGET.CPP:101-117,351-365,
// 383-391,691-700` and `GADGET.H:100-104`. The event flags, the pseudo-key,
// the notification order (peer first, key second) and the base flag gate are
// pinned here; the `KN_BUTTON` value is `WWKEY_BTN_BIT` = 0x8000
// (`WIN32LIB/KEYBOARD.H:44,530,655`).

use cnc_control_td::{
    peer_record, reset_peer_record, reset_stuck, stuck_is_set, Control, Gadget,
    CONTROL_DEFAULT_FLAGS, KN_BUTTON, KN_NONE, LEFT_PRESS, LEFT_RELEASE, RIGHT_PRESS, STICKY_FLAGS,
};

/// The sticky pointer and the peer recorder are process-global (the
/// differential needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

const SENTINEL: i32 = 0x1234;

#[test]
fn the_shipped_constructor_uses_the_default_flags() {
    let _serial = serial();
    reset_stuck();
    reset_peer_record();
    let control = Control::with_defaults(7, 30, 40, 100, 20);

    assert_eq!(control.id(), 7);
    assert_eq!((control.x(), control.y()), (30, 40));
    assert_eq!((control.width(), control.height()), (100, 20));
    assert_eq!(control.flags(), CONTROL_DEFAULT_FLAGS);
    assert_eq!(control.flags(), 0x11);
    assert!(!control.is_sticky());
    assert!(!control.is_disabled());
    assert!(!control.is_to_repaint());
    assert_eq!(control.peer_address(), 0, "the constructor nulls Peer");
}

#[test]
fn the_shipped_flags_keys_and_masks_are_the_pinned_values() {
    let _serial = serial();
    assert_eq!(LEFT_PRESS, 0x0001);
    assert_eq!(LEFT_RELEASE, 0x0004);
    assert_eq!(RIGHT_PRESS, 0x0010);
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(CONTROL_DEFAULT_FLAGS, LEFT_PRESS | RIGHT_PRESS);
    assert_eq!(STICKY_FLAGS, LEFT_PRESS | LEFT_RELEASE);
}

#[test]
fn a_sticky_constructor_or_merges_the_left_button_pair() {
    let _serial = serial();
    reset_stuck();
    let control = Control::new(1, 0, 0, 5, 5, 0, true);
    assert_eq!(control.flags(), STICKY_FLAGS, "the sticky mask is 1|4");
    assert!(control.is_sticky());

    let plain = Control::new(1, 0, 0, 5, 5, 0, false);
    assert_eq!(plain.flags(), 0, "a non-sticky control keeps its flags");
    assert!(!plain.is_sticky());
}

#[test]
fn a_reported_event_writes_the_id_key_and_flags_a_repaint() {
    let _serial = serial();
    reset_stuck();
    reset_peer_record();
    let mut control = Control::new(9, 10, 20, 30, 40, CONTROL_DEFAULT_FLAGS, false);
    assert_eq!(control.id(), 9, "Get_ID returns the shipped ID");

    let mut key = SENTINEL;
    assert!(control.action(LEFT_PRESS, &mut key));
    assert_eq!(key, 9 | KN_BUTTON, "the pseudo-key is ID | 0x8000");
    assert!(control.is_to_repaint(), "the base action flags the repaint");
    assert_eq!(peer_record().Calls, 0, "no peer is linked");
}

#[test]
fn a_zero_id_reports_kn_none() {
    let _serial = serial();
    reset_stuck();
    let mut control = Control::new(0, 0, 0, 1, 1, 0, false);
    let mut key = SENTINEL;
    assert!(control.action(LEFT_PRESS, &mut key));
    assert_eq!(key, KN_NONE, "ID 0 writes the shipped KN_NONE");
}

#[test]
fn a_forced_call_writes_no_key_and_does_not_repaint() {
    let _serial = serial();
    reset_stuck();
    let mut control = Control::new(9, 0, 0, 1, 1, 0, false);
    let mut key = SENTINEL;
    assert!(!control.action(0, &mut key));
    assert_eq!(key, SENTINEL, "a zero-flag call leaves the key alone");
    assert!(!control.is_to_repaint());
}

#[test]
fn make_peer_links_the_pointer_and_action_notifies_before_writing_the_key() {
    let _serial = serial();
    reset_stuck();
    reset_peer_record();
    let mut control = Control::new(5, 0, 0, 1, 1, 0, false);
    let mut peer = Gadget::new(0, 0, 0, 0, 0, false);

    control.make_peer(&mut peer);
    assert_eq!(control.peer_address(), peer.address());

    let mut key = SENTINEL;
    assert!(control.action(LEFT_PRESS, &mut key));

    let record = peer_record();
    assert_eq!(record.Calls, 1);
    assert_eq!(record.Flags[0], LEFT_PRESS);
    assert_eq!(
        record.Key[0], SENTINEL,
        "the peer sees the incoming key, before `ID | KN_BUTTON` is written"
    );
    assert_eq!(record.FromID[0], 5);
    assert_eq!(
        key,
        5 | KN_BUTTON,
        "the key is written after the notification"
    );
}

#[test]
fn a_zero_flag_action_still_notifies_a_linked_peer() {
    let _serial = serial();
    reset_stuck();
    reset_peer_record();
    let mut control = Control::new(3, 0, 0, 1, 1, 0, false);
    let mut peer = Gadget::new(0, 0, 0, 0, 0, false);
    control.make_peer(&mut peer);

    let mut key = SENTINEL;
    assert!(!control.action(0, &mut key));
    let record = peer_record();
    assert_eq!(record.Calls, 1, "the notification is unconditional");
    assert_eq!(record.Flags[0], 0);
    assert_eq!(record.Key[0], SENTINEL);
    assert_eq!(record.FromID[0], 3);
    assert_eq!(key, SENTINEL);
    assert!(!control.is_to_repaint());
}

#[test]
fn two_actions_accumulate_two_notifications() {
    let _serial = serial();
    reset_stuck();
    reset_peer_record();
    let mut control = Control::new(4, 0, 0, 1, 1, 0, false);
    let mut peer = Gadget::new(0, 0, 0, 0, 0, false);
    control.make_peer(&mut peer);

    let mut key = SENTINEL;
    control.action(LEFT_PRESS, &mut key);
    control.action(LEFT_RELEASE, &mut key);
    let record = peer_record();
    assert_eq!(record.Calls, 2);
    assert_eq!(
        (record.Flags[0], record.Flags[1]),
        (LEFT_PRESS, LEFT_RELEASE)
    );
    assert_eq!(record.FromID[0], 4);
    assert_eq!(record.FromID[1], 4);
}

#[test]
fn the_base_draw_gate_runs_only_when_forced_or_flagged() {
    let _serial = serial();
    reset_stuck();
    let mut control = Control::new(1, 0, 0, 1, 1, 0, false);

    assert!(!control.draw_me(false), "a fresh control is not due");
    control.set_to_repaint(true);
    assert!(control.draw_me(false), "the repaint flag renders once");
    assert!(!control.is_to_repaint(), "the flag is cleared");
    assert!(!control.draw_me(false), "the consumed flag renders nothing");

    assert!(control.draw_me(true), "a forced draw always renders");
    assert!(!control.is_to_repaint());
}

#[test]
fn draw_me_redraws_a_linked_peer_before_the_base_gate() {
    let _serial = serial();
    reset_stuck();
    let mut control = Control::new(1, 0, 0, 1, 1, 0, false);
    let mut peer = Gadget::new(0, 0, 0, 0, 0, false);
    control.make_peer(&mut peer);

    peer.set_to_repaint(true);
    assert!(!control.draw_me(false), "the control itself is not due");
    assert!(!peer.is_to_repaint(), "the peer was drawn through the link");
    assert!(!control.is_to_repaint());

    // A forced control draw also draws the peer, but the peer has no flag.
    assert!(control.draw_me(true));
    assert!(!peer.is_to_repaint());
}

#[test]
fn the_shipped_sticky_pointer_tracks_press_and_release() {
    let _serial = serial();
    reset_stuck();
    reset_peer_record();
    let mut control = Control::new(1, 0, 0, 10, 10, 0, true);
    assert!(!stuck_is_set());

    let mut key = SENTINEL;
    control.action(LEFT_PRESS, &mut key);
    assert!(stuck_is_set(), "a left press sticks the gadget");

    control.action(LEFT_RELEASE, &mut key);
    assert!(!stuck_is_set(), "a left release clears the sticky pointer");
}

#[test]
fn a_non_sticky_control_never_takes_the_pointer() {
    let _serial = serial();
    reset_stuck();
    let mut control = Control::new(1, 0, 0, 10, 10, 0, false);
    let mut key = SENTINEL;
    control.action(LEFT_PRESS, &mut key);
    assert!(!stuck_is_set());
}
