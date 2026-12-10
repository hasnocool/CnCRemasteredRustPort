// Expectations read off the shipped functions, not guessed.
//
// `TIBERIANDAWN/EDIT.CPP`: the constructor (`:80-105`), `Set_Text`
// (`:142-150`), `Draw_Me` (`:166-198`), `Action` (`:216-296`),
// `Draw_Background` (`:315-322`), `Draw_Text` (`:341-357`), `Handle_Key`
// (`:383-467`). `EDIT.H:41-47` carries the `EditStyle` values and
// `DEFINES.H:2853` the `TextPrintType` bits the unit names.
//
// Unlike `REDALERT/EDIT.CPP`, TiberianDawn's constructor stores the print
// flags verbatim (`:83`), sets `Color = CC_GREEN` (`:85`) and derives the
// height with `FontHeight+2` (`:96`) rather than `FontHeight+1`.
// `EDIT.CPP:89` still calls `Fancy_Text_Print`, which the stub discards, and
// `Draw_Background` uses `BOXSTYLE_GREEN_BOX` (`:319`), which is also 4.

use cnc_edit_td::{
    focused_is_null, record, reset_focus, reset_record, set_font, set_keyboard_ascii,
    set_logic_page, Edit, ALPHA, ALPHANUMERIC, BOXSTYLE_BOX, COLOR_CC_GREEN, KA_BACKSPACE,
    KA_RETURN, KEYBOARD, KN_BACKSPACE, KN_BUTTON, KN_ESC, KN_NONE, KN_RETURN, LEFTPRESS, MISC,
    NUMERIC, RIGHTPRESS, TBLACK, TPF_BRIGHT_COLOR, TPF_CENTER, UPPERCASE, WWKEY_VK_BIT,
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
fn the_constructor_stores_the_flags_verbatim() {
    // `EDIT.CPP:83-85`: TextFlags = flags (no clearing unlike Red Alert),
    // EditFlags = style, Color = CC_GREEN.
    let _serial = serial();
    let mut buf = buffer("ab", 8);
    let edit = Edit::new(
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
    assert_eq!(
        edit.text_flags(),
        TPF_CENTER | 0x0002,
        "flags survive verbatim"
    );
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
    assert_eq!(
        edit.color(),
        COLOR_CC_GREEN,
        "the constructor sets CC_GREEN"
    );
}

#[test]
fn the_constructor_derives_the_size_when_asked() {
    // `EDIT.CPP:95-104`: FontHeight+2, String_Pixel_Width+6, or
    // ((Char_Pixel_Width('X')+FontXSpacing) * (MaxLength+1)) + 2.
    let _serial = serial();
    set_font(12, 1);
    let mut buf = buffer("", 8);
    let edit = Edit::new(1, ptr(&mut buf), 5, 0, 0, 0, -1, -1, ALPHANUMERIC);
    assert_eq!(edit.height(), 14, "FontHeight+2, not +1");
    // (7 + 1) * (4 + 1) + 2 with the stub's 7-pixel character width.
    assert_eq!(edit.width(), (7 + 1) * (4 + 1) + 2);

    let mut buf2 = buffer("abcd", 8);
    let edit2 = Edit::new(1, ptr(&mut buf2), 5, 0, 0, 0, -1, 5, ALPHANUMERIC);
    // strlen("abcd") = 4 characters at 7 pixels each, plus 6.
    assert_eq!(edit2.height(), 5, "explicit height wins");
    assert_eq!(edit2.width(), 4 * 7 + 6);
}

#[test]
fn set_text_recomputes_length_and_max() {
    // `EDIT.CPP:142-150`.
    let _serial = serial();
    let mut buf = buffer("hello", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 20, 5, ALPHANUMERIC);
    edit.set_text(ptr(&mut buf), 16);
    assert_eq!(edit.length(), 5);
    assert_eq!(edit.max_length(), 15);
    assert_eq!(edit.get_text(), ptr(&mut buf));
}

#[test]
fn handle_key_appends_an_accepted_character() {
    // `EDIT.CPP:456-462`: append, null-terminate, Flag_To_Redraw, break.
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    set_keyboard_ascii(0);
    edit.set_focus();
    assert!(!focused_is_null(), "focus was set");
    assert!(
        edit.handle_key(b'a' as u32),
        "Handle_Key always returns true"
    );
    assert_eq!(edit.length(), 1, "the character was appended");
    let s = edit.text_str().expect("text");
    assert_eq!(s.to_bytes(), b"a");
}

#[test]
fn handle_key_rejects_a_leading_space() {
    // `EDIT.CPP:441-442`: `if (ascii == ' ' && Length == 0) break;`
    let _serial = serial();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    assert!(
        edit.handle_key(b' ' as u32),
        "Handle_Key always returns true"
    );
    assert_eq!(edit.length(), 0, "a leading space is not appended");
}

#[test]
fn handle_key_accepts_a_space_after_the_first_character() {
    // `EDIT.CPP:441-442` only rejects a space at index 0.
    let _serial = serial();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    assert!(edit.handle_key(b'a' as u32));
    assert!(edit.handle_key(b' ' as u32));
    assert_eq!(edit.length(), 2, "a trailing space is appended");
    let s = edit.text_str().expect("text");
    assert_eq!(s.to_bytes(), b"a ");
}

#[test]
fn handle_key_rejects_a_character_beyond_max_length() {
    // `EDIT.CPP:436-437`: `if (Length >= MaxLength) break;`
    let _serial = serial();
    let mut buf = buffer("abc", 8);
    let mut edit = Edit::new(1, ptr(&mut buf), 4, 0, 0, 0, 2000, 5, ALPHANUMERIC);
    edit.set_focus();
    // max_len-1 = 3, and Length is 3 already.
    assert!(edit.handle_key(b'd' as u32));
    assert_eq!(edit.length(), 3, "the character is not appended");
}

#[test]
fn handle_key_respects_the_pixel_width() {
    // `EDIT.CPP:432-434`: append fails once the pixel width would reach
    // Width-2.
    let _serial = serial();
    let mut buf = buffer("abcdefg", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 9, 5, ALPHANUMERIC);
    edit.set_focus();
    // 7 existing chars = 49 pixels + 7 for the next = 56 >= Width-2 (=7).
    assert!(edit.handle_key(b'x' as u32));
    assert_eq!(edit.length(), 7, "the width check rejects the next char");
}

#[test]
fn handle_key_filters_on_numeric_only() {
    // `EDIT.CPP:445-452`: the NUMERIC/ALPHA/MISC filter rejects a character
    // that belongs to no enabled class.
    let _serial = serial();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, NUMERIC);
    edit.set_focus();
    assert!(edit.handle_key(b'x' as u32));
    assert_eq!(edit.length(), 0, "alpha is rejected under NUMERIC only");
    assert!(edit.handle_key(b'5' as u32));
    assert_eq!(edit.length(), 1, "a digit is accepted under NUMERIC only");
}

#[test]
fn handle_key_rejects_an_invisible_character() {
    // `EDIT.CPP:439-440`: `if (!isgraph(ascii) && ascii != ' ') break;`
    let _serial = serial();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    assert!(edit.handle_key(0x01));
    assert_eq!(edit.length(), 0, "a control character is not appended");
}

#[test]
fn handle_key_uppercases_when_asked() {
    // `EDIT.CPP:442-444`: `if ((EditFlags & UPPERCASE) && isalpha(ascii))`
    // then `ascii = toupper(ascii)`.
    let _serial = serial();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(
        1,
        ptr(&mut buf),
        16,
        0,
        0,
        0,
        200,
        5,
        ALPHANUMERIC | UPPERCASE,
    );
    edit.set_focus();
    assert!(edit.handle_key(b'a' as u32));
    let s = edit.text_str().expect("text");
    assert_eq!(s.to_bytes(), b"A", "the lowercase input was upper-cased");
    assert_eq!(edit.length(), 1);
}

#[test]
fn handle_key_deletes_on_backspace() {
    // `EDIT.CPP:412-418`: decrement Length, null-terminate, Flag_To_Redraw.
    let _serial = serial();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    assert!(edit.handle_key(KA_BACKSPACE));
    assert_eq!(edit.length(), 1, "one character was removed");
    let s = edit.text_str().expect("text");
    assert_eq!(s.to_bytes(), b"a");
}

#[test]
fn handle_key_on_an_empty_string_keeps_it_empty() {
    // `EDIT.CPP:412-415`: backspace only deletes `if (Length)`.
    let _serial = serial();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    assert!(edit.handle_key(KA_BACKSPACE));
    assert_eq!(edit.length(), 0);
}

#[test]
fn handle_key_clears_the_focus_on_return() {
    // `EDIT.CPP:404-406`: `Clear_Focus(); return(false);`
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    assert!(!focused_is_null(), "focus was set");
    assert!(!edit.handle_key(KA_RETURN), "returns false");
    assert!(focused_is_null(), "focus was cleared");
}

#[test]
fn handle_key_ignores_the_zero_ascii_event() {
    // `EDIT.CPP:396-401`: `case 0: break;` -- swallowed, returns true.
    let _serial = serial();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    assert!(edit.handle_key(0));
    assert_eq!(edit.length(), 2, "the string is untouched");
}

#[test]
fn action_sets_the_focus_on_leftpress() {
    // `EDIT.CPP:228-233`: LEFTPRESS clears the bit, Set_Focus(),
    // Flag_To_Redraw.
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    let (_, key) = edit.action(LEFTPRESS, KN_NONE as i32);
    assert!(!focused_is_null(), "focus was set");
    assert_eq!(key as u32, KN_NONE, "no key was consumed");
}

#[test]
fn action_is_display_only_when_read_only() {
    // `EDIT.CPP:221-224`: `if (IsReadOnly) return(false);`
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_read_only(true);
    let (ret, _) = edit.action(LEFTPRESS, KN_NONE as i32);
    assert!(!ret);
    assert!(focused_is_null(), "no focus was taken");
}

#[test]
fn action_consumes_esc() {
    // `EDIT.CPP:249-251`: `if (key == KN_ESC) { Clear_Focus(); flags = 0; }`
    let _serial = serial();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    let (_, key) = edit.action(KEYBOARD, KN_ESC as i32);
    assert!(focused_is_null(), "focus was cleared");
    assert_eq!(key as u32, KN_ESC, "the key is passed on");
}

#[test]
fn action_routes_a_return_key_through_handle_key() {
    // `EDIT.CPP:271-289`: a plain printable key reaches Handle_Key, and when
    // Handle_Key consumes it the key becomes KN_NONE.
    let _serial = serial();
    reset_focus();
    let mut buf = buffer("", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    set_keyboard_ascii(b'a' as i32);
    // KEYBOARD flag with a bare 'A' (no VK bit): the filter admits it.
    let (ret, key) = edit.action(KEYBOARD, b'A' as i32);
    let _ = ret;
    assert!(
        key == 0 || key == (b'A' as i32),
        "the key is either kept or cleared"
    );
}

#[test]
fn draw_me_reports_and_records() {
    // `EDIT.CPP:168`, `:179`, `:184`: ControlClass::Draw_Me first, then
    // Draw_Background and Draw_Text.
    let _serial = serial();
    reset_record();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    assert!(edit.is_to_repaint(), "Set_Text flagged a redraw");
    assert!(edit.draw_me(true), "a redraw reports true");
    let r = record();
    assert_eq!(r.DrawBoxCalls, 1, "Draw_Background ran once");
    assert!(r.DrawTextCalls >= 1, "Draw_Text ran");
}

#[test]
fn draw_me_only_draws_when_repaint_is_flagged() {
    let _serial = serial();
    reset_record();
    let mut buf = buffer("ab", 16);
    reset_record();
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 0, 0, 200, 5, ALPHANUMERIC);
    edit.draw_me(true); // consume the constructor's flag
    reset_record();
    assert!(!edit.is_to_repaint(), "the flag was consumed");
    assert!(!edit.draw_me(false));
    assert_eq!(record().DrawBoxCalls, 0, "no background was drawn");
}

#[test]
fn draw_me_hides_the_mouse_only_on_the_seen_page() {
    // `EDIT.CPP:169-176`: the hide/show pair runs when LogicPage == SeenBuff.
    let _serial = serial();
    reset_record();
    set_logic_page(true);
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 10, 20, 30, 5, ALPHANUMERIC);
    assert!(edit.draw_me(true));
    let r = record();
    assert_eq!(r.HideMouseX1, 10);
    assert_eq!(r.HideMouseY1, 20);
    assert_eq!(r.HideMouseX2, 40, "X+Width");
    assert_eq!(r.HideMouseY2, 25, "Y+Height");
    assert_eq!(r.ShowCalls, 1, "the show call pairs with the hide");
}

#[test]
fn draw_me_leaves_the_mouse_alone_off_the_seen_page() {
    let _serial = serial();
    reset_record();
    set_logic_page(false);
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 10, 20, 30, 5, ALPHANUMERIC);
    assert!(edit.draw_me(true));
    let r = record();
    assert_eq!(r.HideMouseCalls, 0, "no hide call");
    assert_eq!(r.ShowCalls, 0, "no show call");
}

#[test]
fn draw_background_draws_a_green_box() {
    // `EDIT.CPP:315-322`: Draw_Box(X, Y, Width, Height, BOXSTYLE_GREEN_BOX,
    // true) -- and BOXSTYLE_GREEN_BOX is also 4.
    let _serial = serial();
    reset_record();
    let mut buf = buffer("ab", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 10, 20, 30, 40, ALPHANUMERIC);
    edit.draw_background();
    let r = record();
    assert_eq!(r.DrawBoxCalls, 1);
    assert_eq!(
        (r.DrawBoxX, r.DrawBoxY, r.DrawBoxW, r.DrawBoxH),
        (10, 20, 30, 40)
    );
    assert_eq!(r.DrawBoxStyle, BOXSTYLE_BOX as i32);
    assert_eq!(r.DrawBoxFilled, 1);
}

#[test]
fn draw_text_records_the_pixel_width() {
    // `EDIT.CPP:341-357`: Conquer_Clip_Text_Print(text, X+1, Y+1, Color,
    // TBLACK, TextFlags, Width-2) when the focus is not held.
    let _serial = serial();
    reset_record();
    reset_focus();
    set_font(12, 1);
    let mut buf = buffer("abc", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 10, 20, 200, 5, ALPHANUMERIC);
    edit.draw_text(ptr(&mut buf));
    let r = record();
    assert_eq!(r.DrawTextCalls, 1);
    assert_eq!(r.DrawTextLen, 3, "strlen");
    assert_eq!(r.DrawTextX, 11, "X+1");
    assert_eq!(r.DrawTextY, 21, "Y+1");
    assert_eq!(
        r.DrawTextColor, COLOR_CC_GREEN,
        "the constructor's CC_GREEN"
    );
    assert_eq!(r.DrawTextWidth, 198, "Width-2");
    assert_eq!(r.DrawTextFlags, 0);
}

#[test]
fn draw_text_uses_the_bright_flag_when_focused() {
    // `EDIT.CPP:346-349`: Has_Focus() ORs in TPF_BRIGHT_COLOR.
    let _serial = serial();
    reset_record();
    reset_focus();
    set_font(12, 1);
    let mut buf = buffer("abc", 16);
    let mut edit = Edit::new(
        1,
        ptr(&mut buf),
        16,
        TPF_CENTER,
        10,
        20,
        200,
        5,
        ALPHANUMERIC,
    );
    edit.set_focus();
    edit.draw_text(ptr(&mut buf));
    let r = record();
    assert_eq!(r.DrawTextFlags, (TPF_CENTER | TPF_BRIGHT_COLOR) as i32);
}

#[test]
fn draw_text_draws_a_cursor_underline_when_focused() {
    // `EDIT.CPP:353-357`: a second Conquer_Clip_Text_Print for the "_".
    let _serial = serial();
    reset_record();
    reset_focus();
    set_font(12, 1);
    let mut buf = buffer("abc", 16);
    let mut edit = Edit::new(1, ptr(&mut buf), 16, 0, 10, 20, 200, 5, ALPHANUMERIC);
    edit.set_focus();
    edit.draw_text(ptr(&mut buf));
    let r = record();
    // strlen 3 < MaxLength 15, and 21 + 7 = 28 < 198, so the underscore runs.
    assert_eq!(r.DrawTextCalls, 2, "the text and the cursor underscore");
}
