//! `WWKeyboardClass` from `REDALERT/KEYBOARD.CPP`, checked against the shipped
//! twin.
//!
//! `KEYBOARD.CPP` and `KEY.CPP` share every ring body; this crate re-exports
//! `cnc_key`'s class and supplies the three places the files differ. The
//! expectations below are read off `KEYBOARD.CPP`, not guessed:
//!
//! * `Clear` (`:375-378`) is `Head = Tail` alone — no message pump;
//! * `Message_Handler` (`:381-466`) is live and returns `void`: `WM_*KEY*` goes
//!   through `Put_Key_Message`, the mouse buttons queue the button code and then
//!   `LOWORD(lParam)`/`HIWORD(lParam)`, and a double click queues the pair
//!   twice;
//! * `KEY.CPP`'s copy of `Message_Handler` is `#if (0)` and returns `false`,
//!   which is what `cnc_key` carries — so a test that used that method instead
//!   of `keyboard_message_handler` would see nothing queued.

use cnc_keyboard::*;
use std::sync::Mutex;

/// The Win32 surface is process-global; every test that scripts it holds this.
static SCRIPT: Mutex<()> = Mutex::new(());

fn fresh() {
    unsafe {
        cnc_script_reset();
    }
}

fn key_state(vk: i32, value: i32) {
    unsafe {
        cnc_script_set_key(vk, value);
    }
}

fn queued() {
    unsafe {
        cnc_script_set_queue(1);
    }
}

fn pump_count() -> u32 {
    unsafe { cnc_script_pump() }
}

fn drain(keyboard: &mut WWKeyboardClass) -> Vec<u16> {
    let mut out = Vec::new();
    while !keyboard.is_buffer_empty() {
        out.push(keyboard.fetch());
    }
    out
}

/// The class really is `cnc_key`'s: one Rust type, not a second copy.
#[test]
fn the_class_is_the_key_crate_s() {
    fn takes_key_class(_: &mut cnc_key::WWKeyboardClass) {}
    let mut k = WWKeyboardClass::default();
    takes_key_class(&mut k);
}

/// `KEYBOARD.CPP:375-378`: `Clear` empties the ring and does **not** pump the
/// message queue. `KEY.CPP`'s copy pumps twice; the scripted queue makes the
/// difference observable.
#[test]
fn clear_empties_the_ring_without_pumping() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    k.put(0x41);
    k.put(0x42);
    k.put(0x43);
    assert_eq!(drain(&mut k), vec![0x41, 0x42, 0x43]);

    k.put(0x44);
    k.put(0x45);
    queued();
    let before = pump_count();
    keyboard_clear(&mut k);
    assert!(k.is_buffer_empty());
    assert_eq!(pump_count(), before, "KEYBOARD.CPP's Clear must not pump");
}

/// `KEYBOARD.CPP:384-393`: a key-down message queues `wParam` through
/// `Put_Key_Message`, so the modifier bits are added.
#[test]
fn message_handler_queues_a_key_down() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    keyboard_message_handler(&mut k, 0x0100, 0x41, 0);
    assert_eq!(drain(&mut k), vec![0x41]);
}

/// The same message with shift held adds `WWKEY_SHIFT_BIT`.
#[test]
fn message_handler_adds_the_modifier_bits() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    key_state(0x10, 0x8000);
    let mut k = WWKeyboardClass::default();
    keyboard_message_handler(&mut k, 0x0104, 0x41, 0);
    assert_eq!(drain(&mut k), vec![0x0141]);
}

/// `KEYBOARD.CPP:395-397`: a key-up message sets `WWKEY_RLS_BIT`.
#[test]
fn message_handler_queues_a_key_up_as_released() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    keyboard_message_handler(&mut k, 0x0101, 0x41, 0);
    assert_eq!(drain(&mut k), vec![0x0841]);
}

/// `KEYBOARD.CPP:399-421`: a left-button down queues the button, then the low
/// and high words of `lParam`; the release and double-click cases are the same
/// with the release bit and (for a double click) the pair twice.
#[test]
fn message_handler_queues_the_mouse_buttons_and_coordinates() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    let l_param = ((0x0012_i64) << 16) | 0x0034;

    keyboard_message_handler(&mut k, 0x0201, 0, l_param);
    assert_eq!(drain(&mut k), vec![0x01, 0x34, 0x12]);

    keyboard_message_handler(&mut k, 0x0202, 0, l_param);
    assert_eq!(drain(&mut k), vec![0x0801, 0x34, 0x12]);

    keyboard_message_handler(&mut k, 0x0203, 0, l_param);
    assert_eq!(
        drain(&mut k),
        vec![0x0801, 0x34, 0x12, 0x0801, 0x34, 0x12]
    );

    keyboard_message_handler(&mut k, 0x0204, 0, l_param);
    assert_eq!(drain(&mut k), vec![0x02, 0x34, 0x12]);
    keyboard_message_handler(&mut k, 0x0206, 0, l_param);
    assert_eq!(
        drain(&mut k),
        vec![0x0802, 0x34, 0x12, 0x0802, 0x34, 0x12]
    );

    keyboard_message_handler(&mut k, 0x0207, 0, l_param);
    assert_eq!(drain(&mut k), vec![0x04, 0x34, 0x12]);
    keyboard_message_handler(&mut k, 0x0209, 0, l_param);
    assert_eq!(
        drain(&mut k),
        vec![0x0804, 0x34, 0x12, 0x0804, 0x34, 0x12]
    );
}

/// `KEYBOARD.CPP:466`: an unrecognised message falls through the switch and
/// queues nothing.
#[test]
fn an_unknown_message_queues_nothing() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    keyboard_message_handler(&mut k, 0xFFFF, 0x41, 0x1234);
    assert!(k.is_buffer_empty());
}

/// The twin's `Message_Handler` is the `#if (0)` body: nothing is queued and
/// the answer is `false`. This is what makes `keyboard_message_handler` the
/// `KEYBOARD.CPP` translation rather than a second spelling of the same call.
#[test]
fn the_dead_twin_handler_is_not_the_one_translated() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    let processed = k.message_handler(std::ptr::null_mut(), 0x0100, 0x41, 0);
    assert!(!processed);
    assert!(k.is_buffer_empty());
}
