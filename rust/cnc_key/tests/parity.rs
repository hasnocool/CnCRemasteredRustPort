//! `WWKeyboardClass` from `REDALERT/KEY.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! from the shipped arithmetic, or from the differential harness
//! (`cpp/harness/key_diff.cpp`), which runs the real class and this
//! translation against one scripted keyboard and one scripted message queue.
//! Where my own first reading disagreed, the measured answer is what is
//! pinned, and the comment says which reading was wrong:
//!
//! * the **empty ring's room** is 256, not 0: `Available_Buffer_Room`'s first
//!   branch is `Head == Tail`, which is "the whole buffer is free", and the
//!   ring's kept-free slot shows up only as "255 accepted codes, 255 room";
//! * `To_ASCII` writes **characters**, not bytes — the shipped call casts
//!   `char buffer[10]` to `(LPWORD)` — so `0x00E9` comes back as `0xE9`, not
//!   as a byte-truncated `0xE9` from a different buffer width;
//! * `KEY.CPP`'s `Message_Handler` is `#if (0)`: every message answers
//!   `false` and queues nothing (`KEYBOARD.CPP`'s copy is the live one).
//!
//! The crate's Win32 surface is scripted through `cnc_script_*`, which is the
//! same bridge the harness uses, so these tests read the shipped answers.

use cnc_key::*;
use std::sync::Mutex;

/// The crate's Win32 surface is process-global (the differential needs that),
/// so every test that scripts it holds this for its whole body.
static SCRIPT: Mutex<()> = Mutex::new(());

/// Total the script. The caller already holds `SCRIPT`.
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

fn ascii(result: i32, chars: u32) {
    unsafe {
        cnc_script_set_ascii(result, chars);
    }
}

// ---------------------------------------------------------------------------
// The ring.
// ---------------------------------------------------------------------------

/// A fresh class is empty, and its room reads the **whole** buffer.
///
/// The first reading of `Available_Buffer_Room` is that an empty ring has no
/// room — `Tail - Head == 0`. The shipped function's first branch is
/// `Head == Tail`, so it answers `ARRAY_SIZE(Buffer)`, which is 256.
#[test]
fn a_fresh_ring_is_empty_and_reports_the_whole_buffer_free() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    assert!(k.is_buffer_empty());
    assert!(!k.is_buffer_full());
    assert_eq!(
        k.room(),
        256,
        "not 0: Head == Tail is the whole-buffer case"
    );
    assert_eq!(k.peek(), 0, "an empty peek is 0");
    assert_eq!(k.fetch(), 0, "an empty fetch is 0");
    assert_eq!(k.room(), 256, "and an empty fetch does not move an index");
}

/// 255 codes fit; the 256th is refused, because one slot separates the
/// indices.
#[test]
fn the_ring_holds_255_codes() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    for code in 0..255u16 {
        assert!(k.put(code), "code {} fits", code);
    }
    assert!(k.is_buffer_full());
    assert!(!k.put(0xFFFF), "the 256th is refused");
    assert_eq!(k.room(), 255, "the accepted count, not 256");
    assert_eq!(k.peek(), 0, "and the first code is still there");
}

/// The room is the accepted count while the ring has anything in it.
#[test]
fn the_room_tracks_the_accepted_count() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    for accepted in 1..255u16 {
        assert!(k.put(accepted));
        assert_eq!(k.room(), accepted as i32, "after {} codes", accepted);
    }
}

/// FIFO, and the wrap: 300 puts queue 255, and reads come back in order.
#[test]
fn the_ring_is_fifo_and_wraps() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    for code in 0..300u16 {
        let expected = code < 255;
        assert_eq!(k.put(code), expected, "put {}", code);
    }
    for code in 0..255u16 {
        assert_eq!(k.fetch(), code, "fetch {} is FIFO", code);
    }
    assert!(k.is_buffer_empty());
    assert_eq!(
        k.room(),
        256,
        "the emptied ring reads the whole buffer again"
    );
}

/// `Clear` empties the ring: the indices meet and nothing is left.
#[test]
fn clear_empties_the_ring() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    for code in 0..40u16 {
        k.put(code);
    }
    unsafe {
        cnc_script_set_queue(0);
    }
    k.clear();
    assert!(k.is_buffer_empty());
    assert_eq!(k.peek(), 0);
    assert_eq!(k.fetch(), 0);
    assert_eq!(k.room(), 256);
}

// ---------------------------------------------------------------------------
// `Put_Key_Message`: the modifier bits.
// ---------------------------------------------------------------------------

/// Shift, ctrl, alt and the two locks each add their bit; the mouse buttons
/// add none, even with every modifier held.
#[test]
fn put_key_message_adds_the_modifier_bits() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    key_state(0x10, 0x8000); // shift held
    k.put_key_message(0x41, false);
    assert_eq!(k.fetch(), 0x0141, "shift adds 0x100");

    fresh();
    let mut k = WWKeyboardClass::default();
    key_state(0x11, 0x8000); // control held
    k.put_key_message(0x41, false);
    assert_eq!(k.fetch(), 0x0241, "control adds 0x200");

    fresh();
    let mut k = WWKeyboardClass::default();
    key_state(0x12, 0x8000); // alt held
    k.put_key_message(0x41, false);
    assert_eq!(k.fetch(), 0x0441, "alt adds 0x400");

    fresh();
    let mut k = WWKeyboardClass::default();
    key_state(0x14, 0x0008); // caps lock on
    k.put_key_message(0x41, false);
    assert_eq!(k.fetch(), 0x0141, "caps lock shares the shift bit");

    // Num lock is `VK_NUMLOCK`, 0x90 — the shipped test reads that key.
    fresh();
    let mut k = WWKeyboardClass::default();
    key_state(0x90, 0x0008); // num lock on
    k.put_key_message(0x41, false);
    assert_eq!(k.fetch(), 0x0141, "num lock shares the shift bit too");

    // Everything at once, released.
    fresh();
    let mut k = WWKeyboardClass::default();
    key_state(0x10, 0x8000);
    key_state(0x11, 0x8000);
    key_state(0x12, 0x8000);
    key_state(0x14, 0x0008);
    key_state(0x90, 0x0008);
    k.put_key_message(0x41, true);
    // Measured: 0x0F41 (3905) — the first reading said 0x0841 and was wrong:
    // the three modifier tests and the two locks all run before the single
    // release bit, so the high nibble is 0x100 | 0x200 | 0x400 | 0x800.
    assert_eq!(k.fetch(), 0x0F41, "shift, control, alt, release");

    // A mouse button: no modifier bits, whatever is held. (The code the
    // shipped function keys on is `key & 0xFF`, 1/2/4, and the mouse buttons
    // carry no other bit — so the button codes are the only ones that can
    // queue a modifier-free code while every modifier is held.)
    fresh();
    let mut k = WWKeyboardClass::default();
    key_state(0x10, 0x8000);
    key_state(0x11, 0x8000);
    key_state(0x12, 0x8000);
    k.put_key_message(0x01, false);
    assert_eq!(k.fetch(), 0x0001, "VK_LBUTTON, bare");
}

/// A mouse event queues three codes or none — never one or two.
#[test]
fn put_mouse_message_is_all_or_nothing() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    // Three free cells: 252 accepted, and the event (button, x, y) fits.
    fresh();
    let mut k = WWKeyboardClass::default();
    for _ in 0..252 {
        k.put(0x41);
    }
    assert_eq!(k.room(), 252);
    assert!(k.put_mouse_message(0x01, 100, 200, false), "three free");
    for _ in 0..252 {
        assert_eq!(k.fetch(), 0x41);
    }
    assert_eq!(k.fetch(), 0x0001);
    assert_eq!(k.fetch(), 100);
    assert_eq!(k.fetch(), 200);
    assert!(k.is_buffer_empty());

    // Put until the ring refuses: 255 accepted, `Head == Tail` is *not* the
    // read (the indices differ by 255), so the room is 1... which is still
    // below 3, and the event is refused and queues nothing at all.
    let mut accepted = 0;
    while k.put(0x41) {
        accepted += 1;
    }
    assert_eq!(accepted, 255);
    // A full ring's distance is 255 (the probe pins the same reading).
    assert_eq!(k.room(), 255);
    // A full ring answers 255 room (>= 3), so the event is *attempted* and
    // every one of its three `Put`s is refused. That is the shipped
    // behaviour: `Available_Buffer_Room` cannot see the kept-free slot, so
    // `Put_Mouse_Message`'s "three free" test passes when none are.
    assert!(
        k.put_mouse_message(0x01, 100, 200, false),
        "the shipped attempt"
    );
    // `Put_Key_Message` fails too (the ring is full), so nothing is queued.
    assert_eq!(k.room(), 255, "nothing was queued");
    for _ in 0..255 {
        assert_eq!(k.fetch(), 0x41, "the filler, untouched");
    }
    assert!(k.is_buffer_empty());
    assert!(k.is_buffer_empty());

    // The event's three codes leave the ring at 3 accepted, and it is empty
    // again once they are read.
    assert!(k.put_mouse_message(0x01, 7, 9, false), "empty room");
    assert_eq!(k.fetch(), 0x0001);
    assert_eq!(k.fetch(), 7);
    assert_eq!(k.fetch(), 9);
    assert!(k.is_buffer_empty());
}

/// A non-mouse key is refused however much room there is.
#[test]
fn put_mouse_message_refuses_a_plain_key() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    assert!(!k.put_mouse_message(0x41, 1, 2, false));
    assert!(k.is_buffer_empty());
}

// ---------------------------------------------------------------------------
// `To_ASCII`.
// ---------------------------------------------------------------------------

/// A released key never translates.
#[test]
fn to_ascii_refuses_a_released_key() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    ascii(1, 'a' as u32);
    assert_eq!(k.to_ascii(0x800 | 0x41), 0);
}

/// The translated character comes back, including one whose low byte is all a
/// `char` can carry — the shipped `char buffer[10]` is handed to `ToAscii` as
/// `(LPWORD)`, so the buffer is characters, not bytes.
#[test]
fn to_ascii_returns_the_low_byte_of_the_character() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    ascii(1, 'a' as u32);
    assert_eq!(k.to_ascii(0x41), b'a' as i8);

    ascii(1, 0x00E9);
    assert_eq!(
        k.to_ascii(0x45) as u8,
        0xE9,
        "not 0xE9 truncated by a byte buffer"
    );
}

/// The modifier bits are filled into `KeyState` for the duration of the call
/// and cleared after it — 0x80 in the slot, 0 afterwards.
#[test]
fn to_ascii_fills_and_restores_the_modifier_slots() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    ascii(1, 'a' as u32);
    k.to_ascii(0x41 | 0x100 | 0x200 | 0x400);
    unsafe {
        assert_eq!(cnc_script_last(0), 0x80, "shift was set while ToAscii ran");
        assert_eq!(cnc_script_last(1), 0x80, "control was set");
        assert_eq!(cnc_script_last(2), 0x80, "alt was set");
    }
    // The restore is what makes a second call without the bits clean.
    ascii(1, 'b' as u32);
    assert_eq!(k.to_ascii(0x42) as u8, b'b');
    unsafe {
        assert_eq!(cnc_script_last(0), 0, "and the slots were cleared");
    }
}

/// A key Windows could not translate is `\0`.
#[test]
fn to_ascii_refuses_an_untranslatable_key() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    ascii(0, 0);
    assert_eq!(k.to_ascii(0x70), 0);
}

// ---------------------------------------------------------------------------
// `Down`, the message handler, and the pump.
// ---------------------------------------------------------------------------

/// `Down` reads `GetAsyncKeyState` (scripted) and masks the code to 8 bits.
#[test]
fn down_reads_the_async_state() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    unsafe {
        cnc_script_set_async(0x20, -1);
    }
    assert!(k.down(0x20));
    assert!(k.down(0x120), "0x120 is the same low byte");
    assert!(!k.down(0x21));
}

/// `Message_Handler` is the shipped `#if (0)` body: nothing is queued and the
/// answer is false for every message.
#[test]
fn message_handler_is_the_shipped_dead_body() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    assert!(!k.message_handler(std::ptr::null_mut(), 0x100, 0x41, 0));
    assert!(!k.message_handler(std::ptr::null_mut(), 0x101, 0x41, 0));
    assert!(!k.message_handler(std::ptr::null_mut(), 0x999, 0, 0));
    assert!(k.is_buffer_empty(), "nothing was queued");
}

/// `Check` pumps the message queue, and with nothing queued it answers 0 —
/// which is what makes `Get` wait.
#[test]
fn check_pumps_and_answers_the_next_code() {
    let _serial = SCRIPT.lock().unwrap_or_else(|e| e.into_inner());
    fresh();
    let mut k = WWKeyboardClass::default();
    unsafe {
        cnc_script_set_queue(0);
    }
    assert_eq!(k.check(), 0, "nothing queued");

    k.put(0x0141);
    assert_eq!(k.check(), 0x0141, "a queued code, still queued");
    assert_eq!(k.check(), 0x0141, "Check does not consume it");
    assert_eq!(k.fetch(), 0x0141);
}
