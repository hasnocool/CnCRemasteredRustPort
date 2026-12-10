//! `RadioClass` reference tests -- Tiberian Dawn twin.
//!
//! Every value here is **read off the shipped function, not guessed** -- the
//! pinned values come from the extraction and from the differential harness:
//! `cpp/extracted/radio_td/` is the shipped `RADIO.CPP`/`RADIO.H` with the
//! umbrella routed at the measured closure, and the differential harness
//! (`cpp/harness/radio_td_diff.cpp`) drives the same sequences through the C++
//! and this translation to prove they answer alike.
//!
//! **Two constant sweeps.** `DEFINES.H:1599-1640` fixes the message values, and
//! `RADIO_COUNT` is the count of that enum -- **35** -- while the shipped
//! initialiser spells **33** strings. The last two slots are null. A first
//! reading that assumes "33 messages, 33 slots" or pads the table is wrong, so
//! both halves are asserted directly.
//!
//! The global `LParam` and `GameActive` are process-wide, so the tests that
//! drive the radio take a serialising lock: the shipped semantics are
//! single-instance and the assertions are about ordering, not parallelism.

use std::ffi::CStr;
use std::sync::{Mutex, MutexGuard};

use cnc_radio_td::{
    game_active, lparam, message, message_count, set_game_active, set_lparam, Radio, RADIO_COUNT,
    RADIO_HELLO, RADIO_NEGATIVE, RADIO_OVER_OUT, RADIO_REDRAW, RADIO_ROGER, RADIO_STATIC,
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

/// The enumerators are `DEFINES.H:1599-1640`'s values, read off the shipped
/// enum. `RADIO_COUNT` is the count of the enumerators, not the count of the
/// strings below it.
#[test]
fn the_message_values_are_the_shipped_enumerators() {
    let _guard = lock();

    assert_eq!(RADIO_STATIC, 0);
    assert_eq!(RADIO_ROGER, 1);
    assert_eq!(RADIO_HELLO, 2);
    assert_eq!(RADIO_OVER_OUT, 3);
    assert_eq!(RADIO_NEGATIVE, 10);
    assert_eq!(RADIO_REDRAW, 13);
    assert_eq!(RADIO_COUNT, 35, "RADIO_COUNT is the enum's count, 35");
    assert_eq!(message_count(), 35);
}

/// The table is bound at 35 but the shipped initialiser spells 33 strings: the
/// two slots after `RADIO_PREPARE_TO_BOX` (`RADIO_NEED_REPAIR` and
/// `RADIO_ON_DEPOT`) are null. The first and last strings are pinned too.
#[test]
fn the_table_has_thirty_five_slots_but_only_thirty_three_strings() {
    let _guard = lock();

    assert_eq!(
        text(message(RADIO_STATIC as usize)),
        "hisssss",
        "slot 0 is the non-message"
    );
    assert_eq!(text(message(1)), "Roger.");
    assert_eq!(text(message(2)), "Come in.");
    assert_eq!(text(message(3)), "Over and out.");
    assert_eq!(text(message(10)), "Am unable to comply.");
    assert_eq!(text(message(13)), "We bumped, redraw yourself please.");

    let mut strings = 0;
    for index in 0..RADIO_COUNT {
        if !message(index).is_null() {
            strings += 1;
        }
    }
    assert_eq!(strings, 33, "the shipped initialiser spells 33 strings");
    assert!(message(33).is_null(), "RADIO_NEED_REPAIR is left null");
    assert!(message(34).is_null(), "RADIO_ON_DEPOT is left null");
    assert_eq!(text(message(32)), "Fancy a little fisticuffs, eh?");
    assert!(message(RADIO_COUNT).is_null(), "past the bound is null");
}

/// `RadioClass(void)`: no contact, `LastMessage` at `RADIO_STATIC`, no strength,
/// neither flag, no recorded `Mark`.
#[test]
fn a_fresh_radio_is_quiet() {
    let _guard = lock();
    reset_globals();

    let radio = Radio::new();
    assert!(!radio.in_radio_contact());
    assert_eq!(radio.radio_target(), std::ptr::null_mut());
    assert_eq!(radio.last_message(), RADIO_STATIC);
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
    assert_eq!(radio.last_message(), RADIO_STATIC);
    assert!(!radio.in_radio_contact());
}

/// `RADIO_HELLO` to a live receiver establishes both ends, and the receiver
/// records the message it heard.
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
    assert_eq!(receiver.last_message(), RADIO_HELLO);
    assert_eq!(
        caller.last_message(),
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
    assert_eq!(receiver.last_message(), RADIO_HELLO);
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
/// then re-establishes it: the shipped `Transmit_Message` sends `OVER_OUT`
/// before asking, and only a `ROGER` answer re-tunes.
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
    assert_eq!(receiver.last_message(), RADIO_HELLO);
}

/// `RADIO_OVER_OUT` from the object the radio is tuned to answers `ROGER` and
/// drops the contact, whichever side sends it.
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
    assert_eq!(receiver.last_message(), RADIO_OVER_OUT);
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
    assert_eq!(receiver.last_message(), RADIO_OVER_OUT);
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
    assert_eq!(receiver.last_message(), RADIO_REDRAW);
    assert_eq!(receiver.mark_calls(), 1, "one MARK_CHANGE");
    assert!(!receiver.in_radio_contact());
}

/// Every other message is carried to the base, which answers `RADIO_STATIC`
/// unless it is `RADIO_REDRAW` -- the whole carrier contract.
#[test]
fn other_messages_are_static() {
    let _guard = lock();
    reset_globals();

    let mut caller = Radio::new();
    let mut receiver = Radio::new();
    let caller_ptr = &mut caller as *mut Radio;

    let mut param = 0i64;
    for wire in 4..33u8 {
        if wire == RADIO_HELLO || wire == RADIO_OVER_OUT || wire == RADIO_REDRAW {
            continue;
        }
        assert_eq!(
            receiver.receive_message(caller_ptr, wire, &mut param),
            RADIO_STATIC,
            "message {wire} is not handled"
        );
        assert_eq!(receiver.last_message(), wire);
        assert_eq!(receiver.mark_calls(), 0);
    }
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
    assert_eq!(partner.last_message(), RADIO_OVER_OUT);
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
    assert_eq!(partner.last_message(), RADIO_OVER_OUT);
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
    assert_eq!(object.last_message(), RADIO_STATIC);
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
    assert_eq!(receiver.last_message(), 4);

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
    assert_eq!(receiver.last_message(), 4, "the contact received it");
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
