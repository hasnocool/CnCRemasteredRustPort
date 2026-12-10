// Parity tests for `MessageListClass`, read off `REDALERT/MSGLIST.CPP`.
// Every expected number below is the shipped body's arithmetic, not a guess:
// the citations name the lines it came from.

use cnc_msglist::{
    color_remap, record, reset_focus, reset_record, set_logic_page, set_tick, MessageList,
    MsgRecord, KN_BACKSPACE, KN_ESC, KN_LMOUSE, KN_NONE, KN_RETURN, MAX_MESSAGE_LENGTH,
    MAX_NUM_MESSAGES, PCOLOR_COUNT, PCOLOR_GREEN, PCOLOR_RED, TICKS_PER_MINUTE, WWKEY_VK_BIT,
};
use std::ffi::CStr;

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh() -> MsgRecord {
    reset_record();
    // Focus too: the generated frees clear focus on drop, and this also
    // clears any focus a previous test left set on a live label.
    reset_focus();
    set_tick(0);
    set_logic_page(true);
    record()
}

fn printed(r: &MsgRecord) -> String {
    unsafe { CStr::from_ptr(r.PrintText.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

fn on_message(r: &MsgRecord) -> String {
    unsafe { CStr::from_ptr(r.OnMessageText.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

fn edit_text(list: &MessageList) -> String {
    list.get_edit_buf()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn overflow_text(list: &MessageList) -> String {
    list.get_overflow_buf()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `MSGLIST.H:41,48` and `DEFINES.H:3123`: the shipped limits, the buffer
/// stride and the tick rate.
#[test]
fn shipped_limits_are_the_red_alert_values() {
    assert_eq!(MAX_MESSAGE_LENGTH, 120);
    assert_eq!(MAX_NUM_MESSAGES, 14);
    assert_eq!(TICKS_PER_MINUTE, 900);
    assert_eq!(PCOLOR_COUNT, 11);
}

/// `MSGLIST.CPP:429-445`: the live `Add_Message` formats `"Name:text"` and
/// forwards `timeout * 60 / TICKS_PER_MINUTE` and the id to `On_Message`.
/// The shipped body is `#if (0)` around the label creation, so it returns
/// null.
#[test]
fn add_message_forwards_to_on_message() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);

    reset_record();
    assert!(!list.add_message(Some("Player"), 7, "hello", PCOLOR_RED, 0, 15));
    let r = record();
    assert_eq!(r.OnMessageCalls, 1);
    assert_eq!(on_message(&r), "Player:hello");
    assert_eq!(r.OnMessageId, -1);
    assert!((r.OnMessageTimeout - 1.0).abs() < 1e-6);

    reset_record();
    assert!(!list.add_message(None, 9, "plain", PCOLOR_GREEN, 0, -1));
    let r = record();
    assert_eq!(on_message(&r), "plain");
    assert_eq!(r.OnMessageId, 9);
    assert!((r.OnMessageTimeout - (-1.0 / 15.0)).abs() < 1e-6);

    reset_record();
    list.add_message(Some("X"), 5, "y", PCOLOR_GREEN, 0, 0);
    let r = record();
    assert_eq!(on_message(&r), "X:y");
    assert_eq!(r.OnMessageId, -1);
    assert_eq!(r.OnMessageTimeout, 0.0);
}

/// `MSGLIST.CPP:132-250`: `Init` caps `MaxMessages` at 14 and `MaxChars` at
/// 120, and a `-1` edit coordinate puts the edit line at the list origin with
/// `AdjustEdit` set. An explicit edit coordinate keeps `AdjustEdit` clear.
#[test]
fn init_places_the_edit_line_and_counts_it_only_when_adjusting() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(10, 20, 99, 999, 12, -1, -1, 0, 0, 0, 640);
    let mut buffer = [0u8; 32];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));
    assert_eq!(list.num_messages(), 1);

    reset_record();
    list.draw();
    let r = record();
    assert_eq!((r.PrintX, r.PrintY), (10, 20));
    assert_eq!(r.PrintKind, 1);
    assert_eq!(r.PrintFore, PCOLOR_GREEN as u32);
    assert_eq!(r.PrintBack, 0);
    assert_eq!(r.PrintWidth, 0);
    assert_eq!(printed(&r), "AB");
    assert_eq!((r.HideCalls, r.ShowCalls), (1, 1));
    assert_eq!(list.message_texts(), Vec::<String>::new());

    let mut explicit = MessageList::new();
    explicit.init(10, 20, 99, 999, 12, 5, 6, 0, 0, 0, 640);
    let mut buffer = [0u8; 32];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(explicit.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));
    assert_eq!(explicit.num_messages(), 0);

    reset_record();
    explicit.draw();
    let r = record();
    assert_eq!((r.PrintX, r.PrintY), (5, 6));
}

/// `MSGLIST.CPP:252-297`: `Reset` clears the edit flag and the list, but the
/// edit buffer keeps its contents.
#[test]
fn reset_clears_the_edit_line() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
    let mut buffer = [0u8; 32];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));
    assert!(list.is_edit());

    list.reset();
    assert!(!list.is_edit());
    assert_eq!(list.num_messages(), 0);
    reset_record();
    list.draw();
    assert_eq!(record().PrintCalls, 0);
}

/// `MSGLIST.CPP:969-1112`: the edit line starts at `strlen(to)`, accepts a
/// printable character, probes the width, backspaces, and RETURN returns 3
/// and removes the edit line.
#[test]
fn edit_line_types_backspaces_and_returns() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
    let mut buffer = [0u8; 32];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));
    assert_eq!(edit_text(&list), "");
    assert_eq!(list.message_texts(), Vec::<String>::new());

    reset_record();
    let mut key = 'C' as i32;
    assert_eq!(list.input(&mut key), 1);
    assert_eq!(key, 0);
    assert_eq!(edit_text(&list), "C");
    let r = record();
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintKind, 1);
    assert_eq!(r.PrintWidth, 0);
    assert_eq!(printed(&r), "");
    assert_eq!(r.StringWidthCalls, 1);

    reset_record();
    list.draw();
    assert_eq!(printed(&record()), "ABC");

    let mut key = KN_BACKSPACE;
    assert_eq!(list.input(&mut key), 2);
    assert_eq!(key, 0);
    assert_eq!(edit_text(&list), "");
    reset_record();
    list.draw();
    assert_eq!(printed(&record()), "AB");

    // RETURN with no new text does nothing (`:1005-1010`).
    let mut key = KN_RETURN;
    assert_eq!(list.input(&mut key), 0);
    assert!(list.is_edit());

    let mut key = 'D' as i32;
    assert_eq!(list.input(&mut key), 1);
    let mut key = KN_RETURN;
    assert_eq!(list.input(&mut key), 3);
    assert_eq!(key, 0);
    assert!(!list.is_edit());
    assert_eq!(list.manage(), 0);
}

/// `MSGLIST.CPP:995-1001`: ESC removes the edit line and returns 2.
#[test]
fn escape_removes_the_edit_line() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
    let mut buffer = [0u8; 8];
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));

    let mut key = KN_ESC;
    assert_eq!(list.input(&mut key), 2);
    assert_eq!(key, 0);
    assert!(!list.is_edit());
}

/// `MSGLIST.CPP:1050-1110`: the width check probes `String_Pixel_Width`; the
/// rejected character takes the overflow path, trims nothing when
/// `OverflowStart` is negative, and re-inserts the character, returning 4.
#[test]
fn width_rejection_reinserts_through_the_overflow_path() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 24);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 24));

    reset_record();
    let mut key = 'C' as i32;
    assert_eq!(list.input(&mut key), 4);
    assert_eq!(key, 0);
    assert_eq!(edit_text(&list), "C");
    assert_eq!(record().StringWidthCalls, 1);
}

/// `MSGLIST.CPP:1064-1108`: with a six-character limit and the shipped
/// overflow indices, the sixth character trims one character from the left,
/// puts it in the overflow buffer, and returns 4.
#[test]
fn overflow_trims_from_the_left() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, 6, 12, 0, 0, 1, 1, 4, 640);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 640));

    for c in ['A', 'B', 'C', 'D', 'E'] {
        let mut key = c as i32;
        assert_eq!(list.input(&mut key), 1);
        assert_eq!(key, 0);
    }
    reset_record();
    let mut key = 'F' as i32;
    assert_eq!(list.input(&mut key), 4);
    assert_eq!(key, 0);
    assert_eq!(edit_text(&list), "BCDEF");
    assert_eq!(overflow_text(&list), "A");
    assert_eq!(record().PrintCalls, 0);
}

/// `MSGLIST.CPP:1017-1046`: KN_NONE and the mouse buttons are ignored, a
/// filtered special key clears the key, and the numeric keypad maps a digit.
#[test]
fn key_filter_and_numeric_keypad() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));

    let mut key = KN_NONE;
    assert_eq!(list.input(&mut key), 0);
    let mut key = KN_LMOUSE;
    assert_eq!(list.input(&mut key), 0);
    let mut key = 0x1010;
    assert_eq!(list.input(&mut key), 0);
    assert_eq!(key, 0);

    let mut key = WWKEY_VK_BIT | ('5' as i32);
    assert_eq!(list.input(&mut key), 1);
    assert_eq!(key, 0);
    assert_eq!(edit_text(&list), "5");
}

/// `MSGLIST.CPP:1194-1223`: `Set_Width` switches the edit line to the clipped
/// renderer at the given width.
#[test]
fn set_width_clips_the_edit_line() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(10, 20, 10, MAX_MESSAGE_LENGTH, 12, -1, -1, 0, 0, 0, 640);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));
    list.set_width(40);

    reset_record();
    list.draw();
    let r = record();
    assert_eq!(r.PrintKind, 2);
    assert_eq!(r.PrintWidth, 40);
    assert_eq!((r.PrintX, r.PrintY), (10, 20));
    assert_eq!(printed(&r), "AB");
}

/// `MSGLIST.CPP:1128-1148`: the cursor prints at
/// `X + String_Pixel_Width(Text)` when the edit line has focus.
#[test]
fn cursor_follows_the_text_width() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, b'_', 100));

    reset_record();
    list.draw();
    let r = record();
    assert_eq!(r.PrintCalls, 2);
    assert_eq!(r.PrintKind, 1);
    assert_eq!((r.PrintX, r.PrintY), (16, 0));
    assert_eq!(printed(&r), "_");
    assert_eq!(r.StringWidthCalls, 1);
}

/// `MSGLIST.CPP:1118-1158`: the mouse pair only runs when the logic page is
/// the seen buffer.
#[test]
fn logic_page_gates_the_mouse_pair() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));

    set_logic_page(false);
    reset_record();
    set_logic_page(false);
    list.draw();
    let r = record();
    assert_eq!((r.HideCalls, r.ShowCalls), (0, 0));

    set_logic_page(true);
    reset_record();
    set_logic_page(true);
    list.draw();
    let r = record();
    assert_eq!((r.HideCalls, r.ShowCalls), (1, 1));
}

/// `MSGLIST.CPP:600-625,676-738,794-801`: focus follows the edit line, a
/// second edit line is refused, `Set_Edit_Color` changes the printed remap
/// index, and `Concat_Message`/`Manage` find no label.
#[test]
fn focus_second_edit_color_and_empty_list_operations() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12, 0, 0, 0, 0, 0, 640);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(PCOLOR_GREEN, 0, &mut buffer, 0, 100));
    assert!(list.has_edit_focus());
    assert_eq!(color_remap(PCOLOR_GREEN), PCOLOR_GREEN as u32);

    let mut other = [0u8; 8];
    assert!(!list.add_edit(PCOLOR_RED, 0, &mut other, 0, 100));
    list.set_edit_focus();
    assert!(list.has_edit_focus());

    list.set_edit_color(PCOLOR_RED);
    reset_record();
    list.draw();
    assert_eq!(record().PrintFore, PCOLOR_RED as u32);

    list.remove_edit();
    // remove_edit freed the focused label; clear the dangling focus
    // global before the operations below.
    reset_focus();
    assert!(!list.has_edit_focus());
    assert!(!list.concat_message(Some("Player"), 1, "tail", 10));
    assert_eq!(list.manage(), 0);
    assert!(list.get_message(1).is_none());
    assert_eq!(list.get_overflow_buf().unwrap().to_bytes(), b"");
}
