// read off the shipped function, not guessed
//
// `TIBERIANDAWN/SCROLL.CPP`'s constructor (`:60-66`), `AI` (`:88-216`, whose
// live body is the single `HelpClass::AI(input, x, y)` at `:215` because every
// branch above it is inside the shipped `#if 0`), `Set_Autoscroll`
// (`:238-252`), the inline `Init_IO` (`SCROLL.H:74`) and the
// `Code_Pointers`/`Decode_Pointers` overrides (`IOMAP.CPP:569-596`). The static
// delay is the shipped unconditional `SCROLL_DELAY` = 1 (`SCROLL.CPP:41`);
// `KN_NONE`/`KN_BUTTON` are `WIN32LIB/KEYBOARD.H:530,655`'s 0 and
// `WWKEY_BTN_BIT` = 0x8000.

use cnc_scroll_td::{
    base_record, counter, reset_base_record, Scroll, KN_BUTTON, KN_NONE, SCROLL_DELAY,
};

/// The base hook recorder and the static counter are process-global, so every
/// test that touches them holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_shipped_constants_are_pinned() {
    assert_eq!(SCROLL_DELAY, 1);
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
}

#[test]
fn the_constructor_arms_and_starts_the_counter() {
    let _serial = serial();
    let scroll = Scroll::new();
    assert!(scroll.is_auto_scroll(), "autoscroll starts on");
    assert_eq!(scroll.inertia(), 0);
    assert_eq!(scroll.counter(), SCROLL_DELAY);
    assert_eq!(counter(), 1);
}

#[test]
fn set_autoscroll_returns_the_old_flag_before_assigning() {
    let _serial = serial();
    let mut scroll = Scroll::new();

    assert!(scroll.set_autoscroll(0), "the old flag was on");
    assert!(!scroll.is_auto_scroll());

    assert!(!scroll.set_autoscroll(1), "the old flag was off");
    assert!(scroll.is_auto_scroll());

    assert!(scroll.set_autoscroll(0), "the old flag was on again");
    assert!(!scroll.is_auto_scroll());
}

#[test]
fn set_autoscroll_minus_one_toggles() {
    let _serial = serial();
    let mut scroll = Scroll::new();
    assert!(scroll.is_auto_scroll());

    assert!(
        scroll.set_autoscroll(-1),
        "returns the state before toggling"
    );
    assert!(!scroll.is_auto_scroll());

    assert!(
        !scroll.set_autoscroll(-1),
        "returns the state before toggling"
    );
    assert!(scroll.is_auto_scroll());
}

#[test]
fn ai_forwards_the_key_and_both_coordinates_to_the_base() {
    let _serial = serial();
    reset_base_record();
    let mut scroll = Scroll::new();

    assert_eq!(scroll.ai(KN_BUTTON, 11, 22), KN_BUTTON);

    let record = base_record();
    assert_eq!(record.AICalls, 1);
    assert_eq!(record.AIX[0], 11);
    assert_eq!(record.AIY[0], 22);
    assert_eq!(record.AIInput[0], KN_BUTTON);
    assert_eq!(record.InitIOCalls, 0);
}

#[test]
fn ai_passes_the_key_through_unchanged() {
    let _serial = serial();
    reset_base_record();
    let mut scroll = Scroll::new();

    assert_eq!(scroll.ai(0x1234, -5, 0), 0x1234);
    assert_eq!(scroll.ai(KN_NONE, 320, 200), KN_NONE);

    let record = base_record();
    assert_eq!(record.AICalls, 2);
    assert_eq!(record.AIInput[0], 0x1234);
    assert_eq!((record.AIX[0], record.AIY[0]), (-5, 0));
    assert_eq!(record.AIInput[1], KN_NONE);
    assert_eq!((record.AIX[1], record.AIY[1]), (320, 200));
}

#[test]
fn the_recorder_counts_past_its_four_argument_slots() {
    let _serial = serial();
    reset_base_record();
    let mut scroll = Scroll::new();

    for i in 0..6 {
        scroll.ai(KN_NONE, i, i * 2);
    }

    let record = base_record();
    assert_eq!(record.AICalls, 6);
    assert_eq!(record.AIX[3], 3);
    assert_eq!(record.AIY[3], 6);
}

#[test]
fn init_io_resets_the_counter_before_the_base_hook() {
    let _serial = serial();
    reset_base_record();
    let mut scroll = Scroll::new();
    assert_eq!(counter(), SCROLL_DELAY);
    assert_eq!(base_record().InitIOCalls, 0);

    scroll.init_io();
    assert_eq!(counter(), 0);
    assert_eq!(base_record().InitIOCalls, 1);
    assert_eq!(base_record().AICalls, 0);

    scroll.init_io();
    assert_eq!(base_record().InitIOCalls, 2);
}

#[test]
fn the_pointer_coding_overrides_chain_to_the_base() {
    let _serial = serial();
    reset_base_record();
    let mut scroll = Scroll::new();

    scroll.code_pointers();
    assert_eq!(base_record().CodeCalls, 1);
    assert_eq!(base_record().DecodeCalls, 0);

    scroll.decode_pointers();
    assert_eq!(base_record().CodeCalls, 1);
    assert_eq!(base_record().DecodeCalls, 1);
}

#[test]
fn every_construction_rearms_the_shared_counter() {
    let _serial = serial();
    let mut first = Scroll::new();
    first.init_io();
    assert_eq!(counter(), 0);

    let second = Scroll::new();
    assert_eq!(counter(), SCROLL_DELAY, "the static is process-wide");
    assert_eq!(second.counter(), 1);
}
