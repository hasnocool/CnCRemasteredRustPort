//! `StaticButtonClass` from `REDALERT/STATBTN.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! from the shipped constructors' initialiser lists and from the shipped
//! `Draw_Me`, `Set_Text`, `Draw_Background` and `Draw_Text` bodies — and every
//! one is also compared against the C++ extraction by
//! `cpp/harness/statbtn_diff.cpp`.
//!
//! The pinned trap: the parameterised constructor calls
//! `Set_Text(text, false)` (`STATBTN.CPP:72-81`), and `Set_Text`'s last live
//! statements are `Flag_To_Redraw()` (`:144-148`). A fresh button therefore
//! already has `IsToRepaint` set: an unforced `Draw_Me` draws it. A first
//! reading of the constructor misses the flag because it is set through the
//! callee.
//!
//! The other shipped distinctions worth pinning:
//!
//! * the constructor's `-1` fit uses `String_Pixel_Width(String)` for width and
//!   **`FontHeight` alone** for height (`:83-89`); `Set_Text(resize)` uses
//!   `FontHeight + FontYSpacing` (`:155-157`);
//! * `Draw_Background` allocates and captures `Width*Height` only when both are
//!   positive, captures once, and restores on every call, gated on
//!   `LogicPage->Lock()` (`:181-201`);
//! * `Set_Text(resize)` captures the old background, refits, and then resets
//!   `Background = Buffer()` (`:150-159`);
//! * `Draw_Text` gates on the stored `String`, not on its argument, and offsets
//!   by `Width/2` / `Width-1` for `TPF_CENTER` / `TPF_RIGHT` (`:216-229`).

use cnc_statbtn::*;
use std::ffi::{c_char, CString};

/// The recorder and the closure globals are process-wide, so the cases run one
/// at a time. Cargo runs test functions in parallel by default; without this
/// guard two cases would read each other's recorded calls.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn setup() {
    unsafe {
        cnc_statbtn_set_font(12, 3);
        cnc_statbtn_set_logic_page(1);
        cnc_statbtn_set_lock_result(1);
        reset_record();
    }
}

fn make(text: &CString, style: u16, x: i32, y: i32, w: i32, h: i32) -> StaticButton {
    StaticButton::new(0, text.as_ptr() as *const c_char, style, x, y, w, h)
}

fn rec() -> &'static StatbtnRecord {
    unsafe { &*cnc_statbtn_record() }
}

#[test]
fn the_constructor_fits_minus_one_and_flags_a_fresh_button_for_redraw() {
    let _serial = serial();
    setup();
    let text = CString::new("label").unwrap();
    let mut button = make(&text, 0x0102, 10, 20, -1, -1);

    // `GadgetClass(x, y, w, h, FlagEnum(0))` and the member assignments.
    assert_eq!(button.x(), 10);
    assert_eq!(button.y(), 20);
    assert_eq!(
        button.width(),
        30,
        "`label` is five bytes at six pixels each"
    );
    assert_eq!(button.height(), 12, "the constructor uses FontHeight alone");
    assert_eq!(button.flags(), 0, "FlagEnum(0)");
    assert_eq!(button.print_flags(), 0x0102);
    assert_eq!(button.string_bytes(), b"label");

    // The trap: `Set_Text(text, false)` called `Flag_To_Redraw`.
    assert!(
        button.is_to_repaint(),
        "Set_Text flags the gadget, so a fresh button is due"
    );
    assert_eq!(rec().pixel_calls, 1, "the -1 width measured the text");
    assert_eq!(rec().pixel_width, 30);

    // The unforced draw therefore happens, and clears the flag.
    assert!(button.draw_me(false));
    assert!(!button.is_to_repaint());
    assert_eq!(rec().hide_calls, 1, "the seen page hides the mouse");
    assert_eq!(rec().hide_x1, 10);
    assert_eq!(rec().hide_y1, 20);
    assert_eq!(rec().hide_x2, 39, "X + Width - 1");
    assert_eq!(rec().hide_y2, 31, "Y + Height - 1");
    assert_eq!(rec().show_calls, 1);
    assert_eq!(rec().fancy_calls, 1);
    assert_eq!(rec().fancy_x, 25, "TPF_CENTER: x + Width/2");
    assert_eq!(rec().fancy_y, 20);
    assert_eq!(rec().fancy_back, 0, "TBLACK");
    assert_eq!(rec().fancy_flag, 0x0102);
}

#[test]
fn explicit_dimensions_skip_the_fit_and_the_default_constructor_is_zeroed() {
    let _serial = serial();
    setup();
    let text = CString::new("label").unwrap();
    let button = make(&text, 0, 1, 2, 40, 15);
    assert_eq!(button.width(), 40);
    assert_eq!(button.height(), 15);
    assert_eq!(rec().pixel_calls, 0, "no -1 dimension, no measurement");

    let button = StaticButton::default_button();
    assert_eq!(button.x(), 0);
    assert_eq!(button.y(), 0);
    assert_eq!(button.width(), 0);
    assert_eq!(button.height(), 0);
    assert_eq!(button.flags(), 0);
    assert!(
        !button.is_to_repaint(),
        "the default constructor never flags"
    );
    assert_eq!(button.print_flags(), 0x0002, "TPF_8POINT");
    assert!(button.string().is_null());
    assert!(button.background_is_null());
}

#[test]
fn the_background_is_captured_once_and_restored_on_every_draw() {
    let _serial = serial();
    setup();
    let text = CString::new("label").unwrap();
    let mut button = make(&text, 0, 10, 20, 30, 12);

    unsafe { reset_record() };
    assert!(button.draw_me(true));
    assert!(!button.background_is_null());
    assert_eq!(button.background_size(), 30 * 12);
    assert_eq!(rec().to_buffer_calls, 1, "the first draw captures");
    assert_eq!(rec().to_buffer_x, 10);
    assert_eq!(rec().to_buffer_y, 20);
    assert_eq!(rec().to_buffer_w, 30);
    assert_eq!(rec().to_buffer_h, 12);
    assert_eq!(rec().to_buffer_size, 30 * 12);
    assert_eq!(rec().to_buffer_null, 0, "the capture receives memory");
    assert_eq!(rec().buffer_to_page_calls, 1, "and restores once");
    assert_eq!(rec().lock_calls, 1);
    assert_eq!(rec().unlock_calls, 1);

    unsafe { reset_record() };
    assert!(button.draw_me(true));
    assert_eq!(
        rec().to_buffer_calls,
        0,
        "the second draw does not recapture"
    );
    assert_eq!(rec().buffer_to_page_calls, 1, "but restores again");
    assert_eq!(rec().to_buffer_size, -1);
}

#[test]
fn a_non_positive_size_never_allocates_a_background() {
    let _serial = serial();
    setup();
    let text = CString::new("zero").unwrap();
    let mut button = make(&text, 0, 1, 2, 0, 8);

    unsafe { reset_record() };
    button.draw_background();
    assert!(button.background_is_null());
    assert_eq!(rec().to_buffer_calls, 0);
    assert_eq!(rec().buffer_to_page_calls, 0);

    button.set_size(-3, 8);
    unsafe { reset_record() };
    button.draw_background();
    assert!(button.background_is_null());
    assert_eq!(rec().to_buffer_calls, 0);

    button.set_size(9, 4);
    unsafe { reset_record() };
    button.draw_background();
    assert!(!button.background_is_null());
    assert_eq!(button.background_size(), 36);
    assert_eq!(rec().to_buffer_calls, 1);
}

#[test]
fn set_text_resize_captures_refits_and_resets_the_background() {
    let _serial = serial();
    setup();
    let text = CString::new("label").unwrap();
    let next = CString::new("replacement").unwrap();
    let mut button = make(&text, 0, 3, 4, 40, 15);

    unsafe { reset_record() };
    button.set_text(next.as_ptr() as *const c_char, true);

    // The old 40x15 background was captured before the reset.
    assert_eq!(rec().to_buffer_calls, 1);
    assert_eq!(rec().to_buffer_size, 40 * 15);
    assert_eq!(rec().buffer_to_page_calls, 1);
    assert_eq!(rec().pixel_calls, 1);
    assert_eq!(rec().pixel_width, 11 * 6);

    // `Background = Buffer()`: empty again, with the refitted size.
    assert!(button.background_is_null());
    assert_eq!(button.background_size(), 0);
    assert_eq!(button.width(), 66, "eleven bytes at six pixels each");
    assert_eq!(button.height(), 15, "FontHeight 12 + FontYSpacing 3");
    assert_eq!(button.string_bytes(), b"replacement");
    assert!(button.is_to_repaint(), "Set_Text flags the gadget");
}

#[test]
fn set_text_duplicates_the_string_instead_of_repointing() {
    let _serial = serial();
    setup();
    let text = CString::new("first").unwrap();
    let mut button = make(&text, 0, 0, 0, 30, 12);

    let mut owned = b"second\0".to_vec();
    button.set_text(owned.as_ptr() as *const c_char, false);
    owned[0] = b'X';
    assert_eq!(
        button.string_bytes(),
        b"second",
        "the button holds a copy, not the caller's buffer"
    );
}

#[test]
fn draw_text_offsets_by_the_shipped_bits_and_gates_on_the_stored_string() {
    let _serial = serial();
    setup();
    let text = CString::new("stored").unwrap();
    let arg = CString::new("argument").unwrap();

    // No offset.
    let mut button = make(&text, 0x0000, 10, 20, 40, 12);
    unsafe { reset_record() };
    button.draw_text(arg.as_ptr() as *const c_char);
    assert_eq!(rec().fancy_calls, 1);
    assert_eq!(rec().fancy_x, 10);
    assert_eq!(
        rec().fancy_text,
        arg.as_ptr() as *const c_char,
        "the argument is printed, not the stored String"
    );

    // Center and right stack; `Width/2` truncates.
    let mut button = make(&text, 0x0300, 10, 20, 41, 12);
    unsafe { reset_record() };
    button.draw_text(arg.as_ptr() as *const c_char);
    assert_eq!(rec().fancy_x, 10 + 41 / 2 + (41 - 1));

    // A null stored String suppresses the print, but the background still
    // draws.
    unsafe { reset_record() };
    button.set_text(std::ptr::null(), false);
    unsafe { reset_record() };
    assert!(button.draw_me(true));
    assert_eq!(rec().fancy_calls, 0, "the stored String gates the print");
    assert_eq!(rec().buffer_to_page_calls, 1);
    assert!(button.is_to_repaint() == false);
}

#[test]
fn another_page_skips_the_mouse_bracket_and_a_failed_lock_skips_the_restore() {
    let _serial = serial();
    setup();
    let text = CString::new("label").unwrap();
    let mut button = make(&text, 0, 10, 20, 30, 12);

    unsafe { cnc_statbtn_set_logic_page(0) };
    unsafe { reset_record() };
    assert!(button.draw_me(true));
    assert_eq!(rec().hide_calls, 0, "another page does not hide the mouse");
    assert_eq!(rec().show_calls, 0);
    assert_eq!(rec().to_buffer_calls, 1, "the capture still happens");
    assert_eq!(
        rec().buffer_to_page_calls,
        1,
        "and the restore still happens"
    );

    let mut fresh = make(&text, 0, 10, 20, 40, 15);
    unsafe { reset_record() };
    unsafe { cnc_statbtn_set_lock_result(0) };
    fresh.draw_background();
    assert_eq!(rec().to_buffer_calls, 1, "the first call captures");
    assert_eq!(rec().lock_calls, 1);
    assert_eq!(
        rec().buffer_to_page_calls,
        0,
        "a failed lock skips the restore"
    );
    assert_eq!(rec().unlock_calls, 0);
}
