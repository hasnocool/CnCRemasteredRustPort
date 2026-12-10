//! `RadioClass` reference tests -- Red Alert.
//!
//! Every value here is **read off the shipped function, not guessed** -- the
//! pinned values come from the extraction and from the differential harness:
//! `cpp/extracted/radio/` is the shipped `REDALERT/RADIO.CPP`/`RADIO.H` with the
//! umbrella routed at the measured closure, and the differential harness
//! (`cpp/harness/radio_diff.cpp`) drives the same sequences through the C++ and
//! this translation to prove they answer alike.
//!
//! **Two constant sweeps.** `REDALERT/DEFINES.H` fixes the message values:
//! `RADIO_CANT` is 30, `RADIO_ALL_DONE` 31, `RADIO_NEED_REPAIR` 32,
//! `RADIO_ON_DEPOT` 33 and `RADIO_COUNT` 34 -- and the shipped initialiser
//! spells all 34 strings (the Tiberian Dawn twin's 33-of-35 table is a
//! different table, asserted against here).
//!
//! **The history is three deep.** `Receive_Message` shifts `Old[2] = Old[1]`,
//! `Old[1] = Old[0]`, `Old[0] = message`, and skips the shift when the message
//! repeats `Old[0]`.
//!
//! The global `LParam` and `GameActive` are process-wide, so the tests that
//! drive the radio take a serialising lock: the shipped semantics are
//! single-instance and the assertions are about ordering, not parallelism.

use std::ffi::CStr;
use std::sync::{Mutex, MutexGuard};

use cnc_radio::{
    game_active, lparam, message, message_count, set_game_active, set_lparam, Radio,
    RADIO_ALL_DONE, RADIO_CANT, RADIO_COUNT, RADIO_HELLO, RADIO_NEGATIVE, RADIO_OVER_OUT,
    RADIO_REDRAW, RADIO_ROGER, RADIO_STATIC,
};

/// The globals `LParam` and `GameActive` are shared by the whole process.
static TEST_LOCK: Mutex<()> = Mutex::new(());

fn lock() -> MutexGuard<'static, ()> {
    TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Start every test from the same global state.
fn reset_globals() {
    set_game_active(false);
    set_lparam(0);
}

fn text(pointer: *const std::ffi::c_char) -> &'static str {
    if pointer.is_null() {
        return "";
    }
    unsafe { CStr::from_ptr(pointer) }.to_str().unwrap_or("")
}

/// The enumerators are `REDALERT/DEFINES.H`'s values, read off the shipped
/// enum. `RADIO_COUNT` is 34, the number of messages before it.
#[test]
fn the_message_values_are_the_shipped_enumerators() {
    let _guard = lock();

    assert_eq!(RADIO_STATIC, 0);
    assert_eq!(RADIO_ROGER, 1);
    assert_eq!(RADIO_HELLO, 2);
    assert_eq!(RADIO_OVER_OUT, 3);
    assert_eq!(RADIO_NEGATIVE, 10);
    assert_eq!(RADIO_REDRAW, 13);
    assert_eq!(RADIO_CANT, 30, "RADIO_CANT replaces the twin's RADIO_KICK");
    assert_eq!(RADIO_ALL_DONE, 31);
    assert_eq!(RADIO_COUNT, 34, "RADIO_COUNT is the enum's count, 34");
    assert_eq!(message_count(), 34);
}

/// The table is bound at 34 and the shipped initialiser spells all 34 strings.
/// The first and last strings are pinned, and so are the two combat messages
/// the twin does not have.
#[test]
fn the_table_spells_all_thirty_four_strings() {
    let _guard = lock();

    assert_eq!(
        text(message(RADIO_STATIC as usize)),
        "static (no message)",
        "slot 0 is the non-message"
    );
    assert_eq!(text(message(1)), "Roger.");
    assert_eq!(text(message(2)), "Come in.");
    assert_eq!(text(message(3)), "Over and out.");
    assert_eq!(text(message(10)), "Am unable to comply.");
    assert_eq!(text(message(13)), "We bumped, redraw yourself please.");
    assert_eq!(
        text(message(RADIO_CANT as usize)),
        "Circumstances prevent success."
    );
    assert_eq!(
        text(message(RADIO_ALL_DONE as usize)),
        "All done with the request."
    );
    assert_eq!(text(message(32)), "Do you need service depot work?");
    assert_eq!(text(message(33)), "Are you sitting on service depot?");

    let mut strings = 0;
    for index in 0..RADIO_COUNT {
        assert!(!message(index).is_null(), "slot {index} is null");
        strings += 1;
    }
    assert_eq!(strings, 34, "the shipped initialiser spells 34 strings");
    assert!(message(RADIO_COUNT).is_null(), "past the bound is null");
}

/// `RadioClass(void)`: no contact, the three history slots at `RADIO_STATIC`,
/// no strength, neither flag, no recorded `Mark`.
#[test]
fn a_fresh_radio_is_quiet() {
    let _guard = lock();
    reset_globals();

    let radio = Radio::new();
    assert!(!radio.in_radio_contact());
    assert_eq!(radio.radio_target(), std::ptr::null_mut());
    for index in 0..3 {
        assert_eq!(radio.old_message(index), RADIO_STATIC);
    }
    assert_eq!(
        radio.old_message(3),
        RADIO_STATIC,
        "outside the shipped depth"
    );
    assert_eq!(radio.strength(), 0);
    assert!(!radio.is_in_limbo());
    assert!(!radio.is_to_display());
    assert_eq!(radio.mark_calls(), 0);
}

/// No target means `RADIO_STATIC`, and nothing changes.
#[test]
fn transmitting_with_no_target_answers_static() {
    let _guard = lock();
    reset_globals();

    let mut radio = Radio::new();
    let mut param = 0i64;
    assert_eq!(
        radio.transmit_message(RADIO_HELLO, &mut param, std::ptr::null_mut()),
        RADIO_STATIC
    );
    assert_eq!(radio.old_message(0), RADIO_STATIC);
    assert!(!radio.in_radio_contact());
}

/// `RADIO_HELLO` to a live receiver establishes both ends, and the receiver
/// records the message it heard while the caller only transmitted.
#[test]
fn hello_to_a_live_receiver_establishes_contact() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;
    let receiver_ptr = &mut receiver as *mut Radio;
    receiver.set_strength(1);

    let mut param = 0i64;
    assert_eq!(
        caller.transmit_message(RADIO_HELLO, &mut param, receiver_ptr),
        RADIO_ROGER
    );
    assert!(caller.in_radio_contact());
    assert!(receiver.in_radio_contact());
    assert_eq!(caller.radio_target(), receiver_ptr);
    assert_eq!(receiver.radio_target(), caller_ptr);
    assert_eq!(receiver.old_message(0), RADIO_HELLO);
    assert_eq!(receiver.old_message(1), RADIO_STATIC);
    assert_eq!(
        caller.old_message(0),
        RADIO_STATIC,
        "the caller only transmitted"
    );
}

/// The `Strength` gate: a receiver with no strength does not answer `HELLO`,
/// and the base's answer (`RADIO_STATIC`) makes the caller report `NEGATIVE`.
#[test]
fn hello_to_a_dead_receiver_is_refused() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let receiver_ptr = &mut receiver as *mut Radio;
    caller.set_strength(1);

    let mut param = 0i64;
    assert_eq!(
        caller.transmit_message(RADIO_HELLO, &mut param, receiver_ptr),
        RADIO_NEGATIVE
    );
    assert!(!caller.in_radio_contact());
    assert!(!receiver.in_radio_contact());
    assert_eq!(
        receiver.old_message(0),
        RADIO_HELLO,
        "the receiver heard it, even though it did not answer ROGER"
    );
}

/// A receiver already in contact with a third object answers `NEGATIVE` and
/// keeps the contact it had.
#[test]
fn hello_to_a_busy_receiver_is_refused() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let mut third = Radio::new();
    let third_ptr = &mut third as *mut Radio;
    let receiver_ptr = &mut receiver as *mut Radio;
    receiver.set_strength(1);
    receiver.set_radio(third_ptr);

    let mut param = 0i64;
    assert_eq!(
        caller.transmit_message(RADIO_HELLO, &mut param, receiver_ptr),
        RADIO_NEGATIVE
    );
    assert!(!caller.in_radio_contact());
    assert_eq!(receiver.radio_target(), third_ptr);
}

/// A second `HELLO` over an established pair breaks the old contact first and
/// then re-establishes it. The receiver's history shows both messages, newest
/// first: the shipped `Transmit_Message` sends `OVER_OUT` before asking, and
/// only a `ROGER` answer re-tunes.
#[test]
fn hello_over_an_existing_pair_re_establishes() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;
    let receiver_ptr = &mut receiver as *mut Radio;
    caller.set_radio(receiver_ptr);
    receiver.set_radio(caller_ptr);
    receiver.set_strength(1);

    let mut param = 0i64;
    assert_eq!(
        caller.transmit_message(RADIO_HELLO, &mut param, receiver_ptr),
        RADIO_ROGER
    );
    assert_eq!(caller.radio_target(), receiver_ptr);
    assert_eq!(receiver.radio_target(), caller_ptr);
    assert_eq!(receiver.old_message(0), RADIO_HELLO);
    assert_eq!(
        receiver.old_message(1),
        RADIO_OVER_OUT,
        "the shipped sequence sent OVER_OUT first"
    );
    assert_eq!(receiver.old_message(2), RADIO_STATIC);
}

/// `RADIO_OVER_OUT` from the object the radio is tuned to answers `ROGER` and
/// drops the contact.
#[test]
fn over_out_from_the_contact_ends_the_conversation() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;
    let receiver_ptr = &mut receiver as *mut Radio;
    caller.set_radio(receiver_ptr);
    receiver.set_radio(caller_ptr);

    let mut param = 0i64;
    assert_eq!(
        receiver.receive_message(caller_ptr, RADIO_OVER_OUT, &mut param),
        RADIO_ROGER
    );
    assert!(!receiver.in_radio_contact());
    assert_eq!(receiver.old_message(0), RADIO_OVER_OUT);
    assert_eq!(
        caller.radio_target(),
        receiver_ptr,
        "the sender is untouched"
    );
    assert_eq!(
        receiver.mark_calls(),
        0,
        "the base was consulted, and it only marks on REDRAW"
    );
}

/// `RADIO_OVER_OUT` from a stranger is not the terminator: it falls through to
/// the base, which answers `RADIO_STATIC`, and the contact is kept.
#[test]
fn over_out_from_a_stranger_is_static() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let mut friend = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;
    let friend_ptr = &mut friend as *mut Radio;

    receiver.set_radio(friend_ptr);
    let mut param = 0i64;
    assert_eq!(
        receiver.receive_message(caller_ptr, RADIO_OVER_OUT, &mut param),
        RADIO_STATIC
    );
    assert_eq!(receiver.radio_target(), friend_ptr);
    assert_eq!(receiver.old_message(0), RADIO_OVER_OUT);
}

/// `RADIO_REDRAW` is the one message the flattened base answers: it records a
/// `Mark` and returns `RADIO_ROGER`.
#[test]
fn redraw_is_the_bases_roger() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;

    let mut param = 0i64;
    assert_eq!(
        receiver.receive_message(caller_ptr, RADIO_REDRAW, &mut param),
        RADIO_ROGER
    );
    assert_eq!(receiver.old_message(0), RADIO_REDRAW);
    assert_eq!(receiver.mark_calls(), 1, "one MARK_CHANGE");
    assert!(!receiver.in_radio_contact());
}

/// Every other message is carried to the base, which answers `RADIO_STATIC`
/// unless it is `RADIO_REDRAW` -- the whole carrier contract, including Red
/// Alert's `RADIO_CANT`/`RADIO_ALL_DONE`/depot messages.
#[test]
fn other_messages_are_static() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;

    let mut param = 0i64;
    for wire in 4..RADIO_COUNT as u8 {
        if wire == RADIO_HELLO || wire == RADIO_OVER_OUT || wire == RADIO_REDRAW {
            continue;
        }
        assert_eq!(
            receiver.receive_message(caller_ptr, wire, &mut param),
            RADIO_STATIC,
            "message {wire} is not handled"
        );
        assert_eq!(receiver.old_message(0), wire);
        assert_eq!(receiver.mark_calls(), 0);
    }
}

/// The history is three deep, newest first, and a repeated `Old[0]` is not
/// shifted in again -- the shipped condition is `message != Old[0]`.
#[test]
fn the_history_is_three_deep_and_ignores_a_repeat() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;
    let mut param = 0i64;

    for wire in [5u8, 6, 7] {
        receiver.receive_message(caller_ptr, wire, &mut param);
    }
    assert_eq!(receiver.old_message(0), 7);
    assert_eq!(receiver.old_message(1), 6);
    assert_eq!(receiver.old_message(2), 5);

    receiver.receive_message(caller_ptr, 7, &mut param);
    assert_eq!(receiver.old_message(0), 7, "a repeat is not recorded");
    assert_eq!(receiver.old_message(1), 6);
    assert_eq!(receiver.old_message(2), 5);

    receiver.receive_message(caller_ptr, 8, &mut param);
    assert_eq!(receiver.old_message(0), 8);
    assert_eq!(receiver.old_message(1), 7);
    assert_eq!(receiver.old_message(2), 6, "the oldest slot fell off");
}

/// `Limbo` first breaks radio contact -- even when the base then refuses to
/// limbo -- and only the base guard sets the flags.
#[test]
fn limbo_breaks_contact_before_the_guard() {
    let _guard = lock();
    reset_globals();

    let mut object = Radio::new();
    let mut partner = Radio::new();
    let object_ptr = &mut object as *mut Radio;
    let partner_ptr = &mut partner as *mut Radio;
    object.set_radio(partner_ptr);
    partner.set_radio(object_ptr);
    set_game_active(false);

    assert!(!object.limbo(), "not GameActive, so the base refuses");
    assert!(
        !object.in_radio_contact(),
        "but the OVER_OUT went out first"
    );
    assert!(!object.is_in_limbo());
    assert_eq!(object.mark_calls(), 0);
    assert_eq!(partner.old_message(0), RADIO_OVER_OUT);
    assert!(!partner.in_radio_contact());
}

/// A live `GameActive` limbo sets the two flags, records `MARK_UP`, answers
/// true -- and a second limbo is refused without another `Mark`.
#[test]
fn a_live_limbo_sets_the_flags_once() {
    let _guard = lock();
    reset_globals();

    let mut object = Radio::new();
    let object_ptr = &mut object as *mut Radio;
    let mut partner = Radio::new();
    let partner_ptr = &mut partner as *mut Radio;
    object.set_radio(partner_ptr);
    partner.set_radio(object_ptr);
    set_game_active(true);

    assert!(object.limbo());
    assert!(!object.in_radio_contact());
    assert!(object.is_in_limbo());
    assert!(!object.is_to_display());
    assert_eq!(object.mark_calls(), 1, "one MARK_UP");
    assert_eq!(partner.old_message(0), RADIO_OVER_OUT);
    assert!(!partner.in_radio_contact());

    assert!(!object.limbo(), "already limboed");
    assert_eq!(object.mark_calls(), 1, "no second Mark");
    assert!(object.is_in_limbo());
}

/// `Limbo` with no contact still limboes when the game is active; the transmit
/// has no target and answers `RADIO_STATIC` silently.
#[test]
fn limbo_without_contact_still_limboes() {
    let _guard = lock();
    reset_globals();

    let mut object = Radio::new();
    set_game_active(true);
    assert!(object.limbo());
    assert!(object.is_in_limbo());
    assert!(!object.is_to_display());
    assert_eq!(object.mark_calls(), 1);
    assert_eq!(object.old_message(0), RADIO_STATIC);
}

/// The second overload forwards the global `LParam` by reference. Nothing in
/// the reached bodies writes it, so it is unchanged on return -- and the
/// receiver still handles the message.
#[test]
fn the_second_overload_forwards_lparam() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let receiver_ptr = &mut receiver as *mut Radio;
    set_lparam(0x1234);
    assert_eq!(lparam(), 0x1234);

    assert_eq!(
        caller.transmit_message_with_lparam(4, receiver_ptr),
        RADIO_STATIC,
        "a carrier message to an object that does not handle it"
    );
    assert_eq!(lparam(), 0x1234, "the parameter is forwarded, not written");
    assert_eq!(receiver.old_message(0), 4);

    receiver.set_strength(1);
    assert_eq!(
        caller.transmit_message_with_lparam(RADIO_HELLO, receiver_ptr),
        RADIO_ROGER,
        "the default parameter does not change HELLO"
    );
    assert!(caller.in_radio_contact());
    assert_eq!(lparam(), 0x1234);
}

/// `Transmit_Message` with a null target uses the recorded contact, which is
/// the `Contact_With_Whom` cast through `TechnoClass` and back.
#[test]
fn a_null_target_means_the_recorded_contact() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let receiver_ptr = &mut receiver as *mut Radio;
    caller.set_radio(receiver_ptr);

    let mut param = 0i64;
    assert_eq!(
        caller.transmit_message(4, &mut param, std::ptr::null_mut()),
        RADIO_STATIC
    );
    assert_eq!(receiver.old_message(0), 4, "the contact received it");
}

/// `Radio_Off` drops the contact; `GameActive` reads back what was set.
#[test]
fn contact_and_global_helpers_round_trip() {
    let _guard = lock();
    reset_globals();

    let mut radio = Radio::new();
    let mut target = Radio::new();
    let target_ptr = &mut target as *mut Radio;
    radio.set_radio(target_ptr);
    assert!(radio.in_radio_contact());
    radio.radio_off();
    assert!(!radio.in_radio_contact());

    set_game_active(true);
    assert!(game_active());
    set_game_active(false);
    assert!(!game_active());
}

/// The answer to a dead receiver is `NEGATIVE`, not the base's `STATIC`: the
/// caller maps a non-`ROGER` answer to `NEGATIVE` in the `HELLO` branch.
#[test]
fn the_hello_refusal_is_negative() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let receiver_ptr = &mut receiver as *mut Radio;

    let mut param = 0i64;
    assert_eq!(
        caller.transmit_message(RADIO_HELLO, &mut param, receiver_ptr),
        RADIO_NEGATIVE
    );
}
