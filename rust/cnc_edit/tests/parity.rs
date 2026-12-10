// read off the shipped functions, not guessed
//
// `REDALERT/EDIT.CPP`: the constructor (`:80-105`), `Set_Text` (`:144-150`),
// `Draw_Me` (`:168-198`), `Action` (`:218-300`), `Draw_Background`
// (`:319-322`), `Draw_Text` (`:341-357`), `Handle_Key` (`:377-462`) and
// `Set_Focus` (`:465-472`). `EDIT.H:41-47` carries the `EditStyle` values and
// `DEFINES.H:2871,2874` the two `TPF_*` bits the unit names.

use cnc_edit::{
    record, reset_focus, reset_record, set_font, set_keyboard_ascii, set_logic_page, Edit, ALPHA,
    ALPHANUMERIC, BOXSTYLE_BOX, KA_BACKSPACE, KA_RETURN, KEYBOARD, KN_BACKSPACE, KN_BUTTON, KN_ESC,
    KN_NONE, KN_RETURN, LEFTPRESS, MISC, NUMERIC, RIGHTPRESS, TBLACK, TPF_BRIGHT_COLOR, TPF_CENTER,
    UPPERCASE, WWKEY_VK_BIT,
};
use std::ffi::c_char;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn buffer(text: &str, cap: usize) -> Vec<u8> {
    let mut v = vec![0u8; cap];
    v[..text.len()].copy_from_slice(text.as_bytes());
    v
}

fn ptr(buf: &mut [u8]) -> *mut c_char {
    buf.as_mut_ptr() as *mut c_char
}

#[test]
fn the_shipped_constants_are_pinned() {
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(KN_ESC, 0x101B);
    assert_eq!(KN_RETURN, 0x100D);
    assert_eq!(KN_BACKSPACE, 0x1008);
    assert_eq!(WWKEY_VK_BIT, 0x1000);
    assert_eq!(KA_RETURN, 0x100D);
    assert_eq!(KA_BACKSPACE, 0x1008);
    assert_eq!(TPF_CENTER, 0x0100);
    assert_eq!(TPF_BRIGHT_COLOR, 0x2000);
    assert_eq!(BOXSTYLE_BOX, 4);
    assert_eq!(TBLACK, 0);
    assert_eq!((ALPHA, NUMERIC, MISC, UPPERCASE), (1, 2, 4, 8));
    assert_eq!(ALPHANUMERIC, 7);
    assert_eq!((LEFTPRESS, RIGHTPRESS, KEYBOARD), (1, 0x10, 0x100));
}

#[test]
fn the_constructor_clears_tpf_center_and_stores_the_style() {
    let _serial = serial();
    let mut buf = buffer("ab", 8);
    let mut edit = Edit::new(
        7,
        ptr(&mut buf),
        8,
        TPF_CENTER | 0x0002,
        10,
        20,
        30,
        40,
        ALPHANUMERIC,
    );
    assert_eq!(edit.text_flags() & TPF_CENTER, 0, "TPF_CENTER is cleared");
    assert_eq!(edit.text_flags(), 0x0002, "the other flags survive");
    assert_eq!(edit.edit_flags(), ALPHANUMERIC);
    assert_eq!(edit.max_length(), 7, "max_len-1");
    assert_eq!(edit.length(), 2);
    assert_eq!(edit.id(), 7);
    assert_eq!(
        (edit.x(), edit.y(), edit.width(), edit.height()),
        (10, 20, 30, 40)
    );
    assert!(!edit.is_read_only());
    assert_eq!(edit.get_text(), ptr(&mut buf));
}

#[test]
fn the_constructor_derives_the_size_when_asked() {
    let _serial = serial();
    set_font(12, 1);
    let mut buf = buffer("", 8);
    let edit = Edit::new(1, ptr(&mut buf), 5, 0, 0, 0, -1, -1, ALPHANUMERIC);
    assert_eq!(edit.height(), 13, "FontHeight+1");
    // ((Char_Pixel_Width('X') + FontXSpacing) * (MaxLength+1)) + 2
    assert_eq!(edit.width(), (6 + 1) * (4 + 1) + 2);

    let mut buf2 = buffer("abcd", 8);
    let edit2 = Edit::new(1, ptr(&mut buf2), 5, 0, 0, 0, -1, 5, ALPHANUMERIC);
    assert_eq!(edit2.width(), 4 * 6 + 6, "String_Pixel_Width + 6");
    assert_eq!(edit2.height(), 5, "an explicit height is kept");
}

#[test]
fn set_text_recomputes_max_length_and_length() {
    let _serial = serial();
    let mut buf = buffer("ab", 8);
    let mut edit = Edit::new(1, ptr(&mut buf), 8, 0, 0, 0, 10, 10, ALPHANUMERIC);
    let mut other = buffer("hello", 8);
    edit.set_text(ptr(&mut other), 6);
    assert_eq!(edit.max_length(), 5);
    assert_eq!(edit.length(), 5);
    assert!(edit.is_to_repaint(), "Set_Text flags the redraw");
}

#[test]
fn handle_key_backspace_deletes_and_return_clears_focus() {
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("abc", 8);
    let mut edit = Edit::new(3, ptr(&mut buf), 8, 0, 0, 0, 40, 10, ALPHANUMERIC);
    edit.set_focus();
    assert!(!cnc_edit::focused_is_null());

    assert!(edit.handle_key(KA_BACKSPACE));
    assert_eq!(edit.length(), 2);
    assert_eq!(buf[2], 0);

    assert!(!edit.handle_key(KA_RETURN), "return reports focus loss");
    assert!(cnc_edit::focused_is_null(), "return clears the focus");
}

#[test]
fn handle_key_rejects_an_invisible_or_leading_space_character() {
    let _serial = serial();
    let mut buf = buffer("", 8);
    let mut edit = Edit::new(1, ptr(&mut buf), 8, 0, 0, 0, 60, 10, ALPHANUMERIC);

    // A control character is not graphic.
    assert!(edit.handle_key(0x01));
    assert_eq!(edit.length(), 0, "the invisible character was rejected");

    // A leading space is rejected.
    assert!(edit.handle_key(b' ' as u32));
    assert_eq!(edit.length(), 0);
}

#[test]
fn handle_key_admits_a_legal_character() {
    let _serial = serial();
    let mut buf = buffer("", 8);
    let mut edit = Edit::new(1, ptr(&mut buf), 8, 0, 0, 0, 60, 10, ALPHANUMERIC);
    assert!(edit.handle_key(b'a' as u32));
    assert_eq!(edit.length(), 1);
    assert_eq!(&buf[..2], b"a\0");
    assert!(edit.is_to_repaint());
}

#[test]
fn handle_key_uppercases_when_asked() {
    let _serial = serial();
    let mut buf = buffer("", 8);
    let mut edit = Edit::new(
        1,
        ptr(&mut buf),
        8,
        0,
        0,
        0,
        60,
        10,
        UPPERCASE | ALPHA | NUMERIC | MISC,
    );
    assert!(edit.handle_key(b'q' as u32));
    assert_eq!(&buf[..1], b"Q");
}

#[test]
fn handle_key_enforces_max_length() {
    let _serial = serial();
    let mut buf = buffer("ab", 8);
    let mut edit = Edit::new(1, ptr(&mut buf), 3, 0, 0, 0, 100, 10, ALPHANUMERIC);
    assert_eq!(edit.max_length(), 2);
    assert!(edit.handle_key(b'c' as u32));
    assert_eq!(edit.length(), 2, "the string is already at MaxLength");
}

#[test]
fn action_on_a_read_only_box_changes_nothing() {
    let _serial = serial();
    let mut buf = buffer("ab", 8);
    let mut edit = Edit::new(7, ptr(&mut buf), 8, 0, 0, 0, 40, 10, ALPHANUMERIC);
    edit.set_read_only(true);
    let (ret, key) = edit.action(LEFTPRESS, 1234);
    assert!(!ret);
    assert_eq!(key, 1234, "the key is untouched");
}

#[test]
fn action_left_press_takes_the_focus_and_reports_the_id() {
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("ab", 8);
    let mut edit = Edit::new(7, ptr(&mut buf), 8, 0, 0, 0, 40, 10, ALPHANUMERIC);
    let (ret, key) = edit.action(LEFTPRESS, 0);
    assert!(
        !ret,
        "LEFTPRESS is consumed, so the base action reports false"
    );
    assert_eq!(
        key, 0,
        "LEFTPRESS is consumed, so no pseudo-key is returned"
    );
    assert!(!cnc_edit::focused_is_null(), "the gadget took the focus");
    assert!(edit.is_to_repaint(), "the focus change flags the redraw");
    reset_focus();
}

#[test]
fn action_esc_clears_the_focus_without_a_pseudo_key() {
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("ab", 8);
    let mut edit = Edit::new(7, ptr(&mut buf), 8, 0, 0, 0, 40, 10, ALPHANUMERIC);
    edit.set_focus();
    let (ret, key) = edit.action(KEYBOARD, KN_ESC as i32);
    assert!(!ret);
    assert_eq!(key, KN_ESC as i32, "the key is left alone");
    assert!(cnc_edit::focused_is_null(), "Esc clears the focus");
}

#[test]
fn action_routes_the_translated_ascii_through_handle_key() {
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("", 8);
    let mut edit = Edit::new(7, ptr(&mut buf), 8, 0, 0, 0, 60, 10, ALPHANUMERIC);
    edit.set_focus();
    set_keyboard_ascii(b'z' as i32);

    let (ret, key) = edit.action(KEYBOARD, b'z' as i32);
    assert!(!ret, "the event is consumed, so the list is not aborted");
    assert_eq!(key, KN_NONE as i32, "the consumed key is KN_NONE");
    assert_eq!(edit.length(), 1);
    assert_eq!(&buf[..1], b"z");
    reset_focus();
}

#[test]
fn draw_me_records_the_shipped_paint_sequence() {
    let _serial = serial();
    reset_record();
    reset_focus();
    set_logic_page(true);
    let mut buf = buffer("hi", 8);
    let mut edit = Edit::new(1, ptr(&mut buf), 8, 0, 5, 6, 50, 20, ALPHANUMERIC);

    assert!(
        edit.is_to_repaint(),
        "the constructor's Set_Text flagged it"
    );
    assert!(edit.draw_me(false), "the flagged draw renders");
    assert!(!edit.is_to_repaint(), "the draw consumed the flag");
    reset_record();
    assert!(!edit.draw_me(false), "nothing is flagged now");
    assert_eq!(record().HideCalls, 0);

    assert!(edit.draw_me(true), "a forced draw renders");
    let r = record();
    assert_eq!(r.HideCalls, 1);
    assert_eq!((r.HideX1, r.HideY1, r.HideX2, r.HideY2), (5, 6, 55, 26));
    assert_eq!(r.ShowCalls, 1);
    assert_eq!(r.BoxCalls, 1);
    assert_eq!((r.BoxX, r.BoxY, r.BoxW, r.BoxH), (5, 6, 50, 20));
    assert_eq!(r.BoxStyle, BOXSTYLE_BOX as i32);
    assert_eq!(r.BoxFilled, 1);
    assert_eq!(r.PrintCalls, 1);
    assert_eq!((r.PrintX, r.PrintY), (6, 7));
    assert_eq!(r.PrintBack, TBLACK);
    assert_eq!(r.PrintWidth, 48, "Width-2");
    assert!(!edit.is_to_repaint(), "the draw consumed the flag");
}
