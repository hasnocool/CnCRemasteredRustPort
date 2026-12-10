// Parity tests for `MessageListClass`, read off `TIBERIANDAWN/MSGLIST.CPP`.
// Every expected number below is the shipped body's arithmetic, not a guess:
// the citations name the lines it came from.

use cnc_msglist_td::{
    record, reset_record, set_tick, MessageList, MsgRecord, COMPAT_MESSAGE_LENGTH, KN_BACKSPACE,
    KN_ESC, KN_RETURN, MAX_MESSAGE_LENGTH, MAX_MESSAGE_SEGMENTS, MAX_NUM_MESSAGES,
    MESSAGE_HEAD_MAGIC_NUMBER, TBLACK, TXT_NONE,
};
use std::ffi::CStr;

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh() -> MsgRecord {
    reset_record();
    set_tick(0);
    record()
}

fn printed(r: &MsgRecord) -> String {
    unsafe { CStr::from_ptr(r.PrintText.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

fn texts(list: &MessageList) -> Vec<String> {
    list.message_texts()
}

/// `DEFINES.H:2555-2568`: the shipped message limits, and the magic number the
/// segment merge keys on.
#[test]
fn shipped_limits_are_the_tiberian_dawn_values() {
    assert_eq!(COMPAT_MESSAGE_LENGTH, 28);
    assert_eq!(MAX_MESSAGE_SEGMENTS, 3);
    assert_eq!(MAX_MESSAGE_LENGTH, 84);
    assert_eq!(MAX_NUM_MESSAGES, 10);
    assert_eq!(MESSAGE_HEAD_MAGIC_NUMBER, 0xFACE);
    assert_eq!((TXT_NONE, TBLACK), (0, 0));
}

/// `MSGLIST.CPP:132-172` and `:196-380`: `Init` stores the origin, `Height`
/// spaces the labels, and the duplicate scan returns the existing label
/// without adding a second one.
#[test]
fn messages_stack_at_the_origin_and_duplicates_are_not_added() {
    let _guard = serial();
    assert_eq!(fresh().PrintCalls, 0);

    let mut list = MessageList::new();
    list.init(10, 20, 3, MAX_MESSAGE_LENGTH, 12);

    assert!(list.add_message("one", 3, 0, -1, 0, 0));
    reset_record();
    list.draw();
    let r = record();
    assert_eq!((r.PrintCalls, r.PrintX, r.PrintY), (1, 10, 20));
    assert_eq!(printed(&r), "one");

    assert!(list.add_message("two", 3, 0, -1, 0, 0));
    reset_record();
    list.draw();
    let r = record();
    assert_eq!((r.PrintCalls, r.PrintX, r.PrintY), (2, 10, 32));
    assert_eq!(printed(&r), "two");

    assert!(list.add_message("three", 3, 0, -1, 0, 0));
    reset_record();
    list.draw();
    let r = record();
    assert_eq!((r.PrintCalls, r.PrintX, r.PrintY), (3, 10, 44));
    assert_eq!(printed(&r), "three");
    assert_eq!((r.HideCalls, r.ShowCalls), (1, 1));
    assert_eq!(
        (r.PrintKind, r.PrintFore, r.PrintBack),
        (1, 3, TBLACK as u32)
    );
    assert_eq!(r.PrintWidth, 0);

    // Same text, colour and style: the duplicate scan returns the first label
    // (`MSGLIST.CPP:216-232`), so the list is unchanged.
    assert!(list.add_message("one", 3, 0, -1, 0, 0));
    assert_eq!(list.num_messages(), 3);
    assert_eq!(texts(&list), vec!["one", "two", "three"]);
    assert_eq!(list.get_edit_buf(), None);
}

/// `MSGLIST.CPP:312-367`: with `MaxMessages` 3, a fourth message removes the
/// top-most one and the list is re-spaced from `MessageY`.
#[test]
fn overflow_removes_the_top_message_and_respaces() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(10, 20, 3, MAX_MESSAGE_LENGTH, 12);
    assert!(list.add_message("one", 3, 0, -1, 0, 0));
    assert!(list.add_message("two", 3, 0, -1, 0, 0));
    assert!(list.add_message("three", 3, 0, -1, 0, 0));

    assert!(list.add_message("four", 3, 0, -1, 0, 0));
    assert_eq!(list.num_messages(), 3);
    assert_eq!(texts(&list), vec!["two", "three", "four"]);

    reset_record();
    list.draw();
    let r = record();
    assert_eq!((r.PrintCalls, r.PrintX, r.PrintY), (3, 10, 44));
    assert_eq!(printed(&r), "four");
}

/// `MSGLIST.CPP:374`: `UserData` is `TickCount.Time() + timeout`, and
/// `Manage` removes a label only when `Time() > UserData` (`:551`).
#[test]
fn timeouts_are_tick_plus_timeout_and_manage_is_strict() {
    let _guard = serial();
    let _r = fresh();

    set_tick(100);
    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
    assert!(list.add_message("timed", 3, 0, 5, 0, 0));
    assert_eq!(list.num_messages(), 1);

    // `Time() == UserData` is not expired.
    set_tick(105);
    assert_eq!(list.manage(), 0);
    assert_eq!(list.num_messages(), 1);

    // One tick past it is.
    set_tick(106);
    assert_eq!(list.manage(), 1);
    assert_eq!(list.num_messages(), 0);

    // A message added with -1 has no timeout (`MSGLIST.CPP:373`).
    set_tick(0);
    assert!(list.add_message("forever", 3, 0, -1, 0, 0));
    set_tick(100_000);
    assert_eq!(list.manage(), 0);
    assert_eq!(list.num_messages(), 1);
}

/// `MSGLIST.CPP:240-300`: a matching CRC, colour and style with a message-tail
/// magic number is merged into the existing label, not added. A different
/// prefix after the player name is not the same message.
#[test]
fn segment_tails_merge_into_the_existing_label() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);

    assert!(list.add_message("Player:hello", 3, 0, -1, MESSAGE_HEAD_MAGIC_NUMBER, 0x1234));
    assert_eq!(list.num_messages(), 1);

    // The first tail is merged; the label count does not grow.
    assert!(list.add_message(
        "Player:world",
        3,
        0,
        -1,
        MESSAGE_HEAD_MAGIC_NUMBER + 1,
        0x1234
    ));
    assert_eq!(list.num_messages(), 1);

    // A different player name fails the prefix comparison (`:262-268`) and is
    // a new message.
    assert!(list.add_message(
        "Other:world",
        3,
        0,
        -1,
        MESSAGE_HEAD_MAGIC_NUMBER + 1,
        0x1234
    ));
    assert_eq!(list.num_messages(), 2);
    // The new label lays out the segment at the 24-byte stride
    // (`MSGLIST.CPP:397-401`): "Other:" then 24 spaces then "world".
    let mut spaced = String::from("Other:");
    spaced.push_str(&" ".repeat((COMPAT_MESSAGE_LENGTH - 4) as usize));
    spaced.push_str("world");
    assert_eq!(
        texts(&list),
        vec!["Player:hello".to_string(), spaced.clone()]
    );

    reset_record();
    list.draw();
    assert_eq!(record().PrintCalls, 2);
    assert_eq!(printed(&record()), spaced);
}

/// `MSGLIST.CPP:461-499,612-735`: the edit line starts at `strlen(to)`, accepts
/// a printable character, backspaces, and RETURN sets the label's timeout to 1
/// and returns 3.
#[test]
fn edit_line_types_backspaces_and_returns() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);

    let mut buffer = [0u8; 64];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(3, 0, &mut buffer, 100));
    // `Get_Edit_Buf` returns the buffer at the initial edit position
    // (`MSGLIST.CPP:504-511`), so only the typed part is visible.
    assert_eq!(list.get_edit_buf().unwrap().to_bytes(), b"");
    assert_eq!(texts(&list), vec!["AB"]);
    assert_eq!(list.num_messages(), 1);

    // A second edit line is refused while one is live (`MSGLIST.CPP:463-465`).
    let mut other = [0u8; 8];
    assert!(!list.add_edit(3, 0, &mut other, 100));

    let mut key = 'C' as i32;
    assert_eq!(list.input(&mut key), 1);
    assert_eq!(key, 0);
    assert_eq!(list.get_edit_buf().unwrap().to_bytes(), b"C");
    assert_eq!(texts(&list), vec!["ABC"]);

    // The redraw is the unclipped renderer with the label's colour and style
    // and no text argument (`MSGLIST.CPP:706`).
    let r = record();
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintKind, 1);
    assert_eq!((r.PrintX, r.PrintY), (0, 0));
    assert_eq!(r.StringWidthCalls, 1);
    assert_eq!(printed(&r), "");

    let mut key = KN_BACKSPACE;
    assert_eq!(list.input(&mut key), 2);
    assert_eq!(key, 0);
    assert_eq!(list.get_edit_buf().unwrap().to_bytes(), b"");
    assert_eq!(texts(&list), vec!["AB"]);

    let mut key = KN_RETURN;
    assert_eq!(list.input(&mut key), 3);
    assert_eq!(key, 0);
    assert_eq!(list.num_messages(), 1);

    // The RETURN marked the label with timeout 1, so the next tick expires it.
    set_tick(2);
    assert_eq!(list.manage(), 1);
    assert_eq!(list.num_messages(), 0);
    assert_eq!(list.get_edit_buf(), None);
}

/// `MSGLIST.CPP:665-672`: ESC ends the edit without a return code and marks
/// the label for removal the same way.
#[test]
fn edit_escape_marks_the_label_without_a_return_code() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
    let mut buffer = [0u8; 8];
    assert!(list.add_edit(3, 0, &mut buffer, 100));

    let mut key = KN_ESC;
    assert_eq!(list.input(&mut key), 0);
    assert_eq!(key, 0);

    set_tick(2);
    assert_eq!(list.manage(), 1);
    assert_eq!(list.num_messages(), 0);
}

/// `MSGLIST.CPP:701-711`: the width check counts eight pixels per character
/// and rejects the character when the new width reaches the edit box width.
#[test]
fn edit_width_rejects_the_character_that_overruns() {
    let _guard = serial();
    let _r = fresh();

    let mut list = MessageList::new();
    list.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
    let mut buffer = [0u8; 8];
    buffer[..3].copy_from_slice(b"AB\0");
    assert!(list.add_edit(3, 0, &mut buffer, 24));

    let mut key = 'C' as i32;
    assert_eq!(list.input(&mut key), 0);
    assert_eq!(key, 0);
    // `EditBuf[EditCurPos--] = 0` clears the slot past the inserted character
    // (`MSGLIST.CPP:709`), so the rejected character stays until overwritten.
    assert_eq!(list.get_edit_buf().unwrap().to_bytes(), b"C");
    assert_eq!(texts(&list), vec!["ABC"]);
    assert_eq!(record().StringWidthCalls, 1);
}

/// `MSGLIST.CPP:739-753,798-810`: `Set_Width` switches the labels to the
/// clipped renderer at the given width; an empty list draws nothing and never
/// touches the mouse.
#[test]
fn set_width_clips_and_an_empty_list_draws_nothing() {
    let _guard = serial();
    let _r = fresh();

    let mut empty = MessageList::new();
    empty.init(0, 0, 10, MAX_MESSAGE_LENGTH, 12);
    empty.draw();
    let r = record();
    assert_eq!((r.PrintCalls, r.HideCalls, r.ShowCalls), (0, 0, 0));
    assert_eq!(empty.num_messages(), 0);

    let mut list = MessageList::new();
    list.init(10, 20, 10, MAX_MESSAGE_LENGTH, 12);
    assert!(list.add_message("one", 3, 0, -1, 0, 0));
    assert!(list.add_message("two", 3, 0, -1, 0, 0));
    list.set_width(40);

    reset_record();
    list.draw();
    let r = record();
    assert_eq!((r.HideCalls, r.ShowCalls), (1, 1));
    assert_eq!(r.PrintCalls, 2);
    assert_eq!(
        r.PrintKind, 2,
        "Conquer_Clip_Text_Print is the clipped path"
    );
    assert_eq!(r.PrintWidth, 40);
    assert_eq!((r.PrintX, r.PrintY), (10, 32));
    assert_eq!(printed(&r), "two");
}
