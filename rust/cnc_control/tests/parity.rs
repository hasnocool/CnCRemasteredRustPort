// read off the shipped function, not guessed
//
// `REDALERT/CONTROL.CPP:71-223` and `CONTROL.H:55-84`, with the base
// behaviours read off `GADGET.CPP:109-117,133-145,391-403,423-432,736-745` and
// the `KeyNumType` values off `KEY.H:535,649`. The tests pin the shipped
// ordering: `Action` assigns the key before it notifies the peer, and
// `Draw_Me` notifies the peer before it consults its own repaint gate.

use cnc_control::{
    clear_stuck_on, peer_record, reset_peer_record, stuck_on_is_null, Control, Peer, DEFAULT_FLAGS,
    KN_BUTTON, KN_NONE, LEFTPRESS, LEFTRELEASE, RIGHTPRESS,
};

/// The peer recorder and `StuckOn` are process-global (the differential needs
/// that), so every test that notifies holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    clear_stuck_on();
    reset_peer_record();
    guard
}

#[test]
fn the_shipped_constants_are_the_enum_values() {
    let _serial = serial();
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(LEFTPRESS, 0x0001);
    assert_eq!(LEFTRELEASE, 0x0004);
    assert_eq!(RIGHTPRESS, 0x0010);
    assert_eq!(DEFAULT_FLAGS, LEFTPRESS | RIGHTPRESS);
}

#[test]
fn the_constructor_records_the_region_the_id_and_a_null_peer() {
    let _serial = serial();
    let control = Control::new(7, 30, 40, 50, 60, DEFAULT_FLAGS, false);
    assert_eq!(control.get_id(), 7);
    assert_eq!(control.id_by_virtual(), 7);
    assert_eq!((control.x(), control.y()), (30, 40));
    assert_eq!((control.width(), control.height()), (50, 60));
    assert_eq!(control.flags(), DEFAULT_FLAGS);
    assert!(!control.is_to_repaint());
    assert!(!control.is_sticky());
    assert!(!control.is_disabled());
    assert!(!control.has_peer());
}

#[test]
fn a_sticky_control_adds_the_left_button_pair_to_its_flags() {
    let _serial = serial();
    let control = Control::new(1, 0, 0, 10, 10, RIGHTPRESS, true);
    assert!(control.is_sticky());
    assert_eq!(control.flags(), RIGHTPRESS | LEFTPRESS | LEFTRELEASE);
}

#[test]
fn the_copy_constructor_copies_the_region_the_id_and_the_peer() {
    let _serial = serial();
    let mut peer = Peer::new(1, 2, 3, 4, LEFTPRESS, true);
    let mut control = Control::new(9, 11, 12, 13, 14, DEFAULT_FLAGS, true);
    control.make_peer(&mut peer);
    control.set_to_repaint(true);

    let copy = control.copy_of();
    assert_eq!(copy.get_id(), 9);
    assert_eq!((copy.x(), copy.y()), (11, 12));
    assert_eq!((copy.width(), copy.height()), (13, 14));
    assert_eq!(copy.flags(), control.flags());
    assert!(copy.is_sticky());
    assert!(copy.is_to_repaint());
    assert!(copy.has_peer(), "the Peer link is copied, not reset");
}

#[test]
fn get_id_answers_the_stored_id_including_zero() {
    let _serial = serial();
    assert_eq!(
        Control::new(0, 0, 0, 1, 1, DEFAULT_FLAGS, false).get_id(),
        0
    );
    assert_eq!(
        Control::new(42, 0, 0, 1, 1, DEFAULT_FLAGS, false).get_id(),
        42
    );
}

#[test]
fn make_peer_establishes_the_link() {
    let _serial = serial();
    let mut peer = Peer::new(0, 0, 1, 1, LEFTPRESS, false);
    let mut control = Control::new(1, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    assert!(!control.has_peer());
    control.make_peer(&mut peer);
    assert!(control.has_peer());
}

#[test]
fn action_with_no_flags_changes_nothing_and_aborts_no_list() {
    let _serial = serial();
    let mut control = Control::new(7, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    let (ret, key) = control.action(0, 1234);
    assert!(!ret, "the base Action returns false for no flags");
    assert_eq!(key, 1234, "no flag means the key is untouched");
    assert!(!control.is_to_repaint(), "no flag does not flag a repaint");
    assert_eq!(peer_record().Calls, 0);
}

#[test]
fn action_with_flags_assigns_id_or_none_and_flags_the_repaint() {
    let _serial = serial();
    let mut control = Control::new(7, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    let (ret, key) = control.action(LEFTPRESS, 0);
    assert!(ret, "the base Action returns true for any flag");
    assert_eq!(
        key,
        KN_BUTTON as i32 | 7,
        "the pseudo-key is ID | KN_BUTTON"
    );
    assert!(control.is_to_repaint());

    let mut zero = Control::new(0, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    let (_, key) = zero.action(LEFTPRESS, 99);
    assert_eq!(key, KN_NONE as i32, "a zero ID reports KN_NONE");
}

#[test]
fn action_notifies_the_peer_after_assigning_the_key() {
    let _serial = serial();
    let mut peer = Peer::new(0, 0, 1, 1, LEFTPRESS, false);
    let mut control = Control::new(7, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    control.make_peer(&mut peer);

    let (_, key) = control.action(RIGHTPRESS, 0);
    assert_eq!(key, KN_BUTTON as i32 | 7);

    let record = peer_record();
    assert_eq!(record.Calls, 1);
    assert_eq!(record.Flags[0], RIGHTPRESS);
    assert_eq!(
        record.Key[0],
        KN_BUTTON as i32 | 7,
        "Red Alert notifies the peer after the key is assigned"
    );
    assert_eq!(record.FromID[0], 7);
}

#[test]
fn action_with_no_flags_still_notifies_the_peer_with_the_original_key() {
    let _serial = serial();
    let mut peer = Peer::new(0, 0, 1, 1, LEFTPRESS, false);
    let mut control = Control::new(7, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    control.make_peer(&mut peer);

    let (_, key) = control.action(0, 4321);
    assert_eq!(key, 4321);
    let record = peer_record();
    assert_eq!(record.Calls, 1, "the peer is notified regardless of flags");
    assert_eq!(record.Flags[0], 0);
    assert_eq!(record.Key[0], 4321);
}

#[test]
fn a_sticky_action_takes_and_releases_the_stuck_on_pointer() {
    let _serial = serial();
    let mut control = Control::new(1, 0, 0, 1, 1, DEFAULT_FLAGS, true);
    assert!(stuck_on_is_null());
    control.action(LEFTPRESS, 0);
    assert!(!stuck_on_is_null(), "LEFTPRESS sticks the gadget");
    control.action(LEFTRELEASE, 0);
    assert!(stuck_on_is_null(), "LEFTRELEASE unsticks it");
}

#[test]
fn draw_me_renders_only_when_forced_or_flagged() {
    let _serial = serial();
    let mut control = Control::new(1, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    assert!(!control.draw_me(false), "nothing to repaint");

    assert!(control.draw_me(true), "a forced draw renders");
    assert!(!control.is_to_repaint(), "and clears the flag");

    control.set_to_repaint(true);
    assert!(control.draw_me(false), "the repaint flag renders once");
    assert!(!control.is_to_repaint(), "and is consumed");
    assert!(!control.draw_me(false), "the next draw renders nothing");
}

#[test]
fn draw_me_notifies_the_peer_before_its_own_gate() {
    let _serial = serial();
    let mut peer = Peer::new(0, 0, 1, 1, LEFTPRESS, false);
    let mut control = Control::new(1, 0, 0, 1, 1, DEFAULT_FLAGS, false);
    control.make_peer(&mut peer);

    peer.set_to_repaint(true);
    assert!(
        !control.draw_me(false),
        "the control itself has nothing to render"
    );
    assert!(
        !peer.is_to_repaint(),
        "but the peer was drawn and its flag cleared first"
    );

    let mut forced_peer = Peer::new(0, 0, 1, 1, LEFTPRESS, false);
    control.make_peer(&mut forced_peer);
    assert!(control.draw_me(true));
    assert!(
        !forced_peer.is_to_repaint(),
        "an unflagged peer is drawn harmlessly"
    );
}
