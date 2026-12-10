// read off the shipped function, not guessed
//
// `TIBERIANDAWN/CHEKLIST.CPP:64-165` and `CHEKLIST.H:45-77`, with the base
// bodies read off `TIBERIANDAWN/LIST.CPP` (`79-112`, `253-306`, `517-534`,
// `858-871`, `888-894`) and `CONTROL.CPP`/`GADGET.CPP`. Every expectation is
// read off those bodies and is also compared against the C++ extraction by
// `cpp/harness/cheklist_td_diff.cpp` (`395 checks, 0 failures`).
//
// The values worth pinning are the ones a carried-over Red Alert value would
// silently change: the check and space bytes, the read-only gate, the
// selected-entry toggle, the `ListClass` selection arithmetic and the returned
// `ID | KN_BUTTON` pseudo-key.

use cnc_cheklist_td::{
    set_line_height, set_mouse_y, CheckList, BASE_FLAGS, CHECK_CHAR, KEYBOARD, KN_BUTTON, KN_DOWN,
    KN_NONE, KN_UP, LEFTPRESS, LEFTRELEASE, UNCHECK_CHAR,
};
use std::os::raw::c_char;

/// The closure inputs and the static sticky pointer are process-wide, so the
/// cases run one at a time. Cargo runs test functions in parallel by default;
/// without this guard two cases would share the line height and the mouse row.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn text<const N: usize>(bytes: &mut [u8; N]) -> *const c_char {
    bytes.as_mut_ptr() as *const c_char
}

#[test]
fn the_constructor_carries_the_shipped_base_state() {
    let _serial = serial();
    set_line_height(10);
    let list = CheckList::new(7, 30, 40, 300, 100, 0x0022);

    assert_eq!(list.x(), 30, "X is the argument");
    assert_eq!(list.y(), 40, "Y is the argument");
    assert_eq!(list.width(), 300, "Width is the argument");
    assert_eq!(list.height(), 100, "Height is the argument");
    assert_eq!(list.id(), 7, "ID is the ControlClass argument");
    assert_eq!(
        list.flags(),
        BASE_FLAGS,
        "LIST.CPP:80 passes LEFTPRESS|LEFTRELEASE|KEYBOARD"
    );
    assert_eq!(list.flags(), 0x105, "the three flag values are shipped");
    assert_eq!(list.text_flags(), 0x0022, "TextFlags is the flags argument");
    assert_eq!(list.selected_index(), 0, "SelectedIndex starts at 0");
    assert_eq!(list.current_top_index(), 0, "CurrentTopIndex starts at 0");
    assert_eq!(
        list.line_height_field(),
        10,
        "LineHeight is the closure input"
    );
    assert_eq!(list.line_count(), 9, "(100-1)/10 is 9");
    assert!(!list.is_read_only(), "the constructor clears IsReadOnly");
    assert!(!list.is_to_repaint(), "the base starts unrepainted");
}

#[test]
fn the_check_and_space_bytes_are_the_shipped_ones() {
    let _serial = serial();
    assert_eq!(CHECK_CHAR, 3, "CHECK_CHAR is '\\3'");
    assert_eq!(UNCHECK_CHAR, b' ', "UNCHECK_CHAR is ' '");
}

#[test]
fn check_item_writes_the_shipped_bytes_and_ignores_null_entries() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(1, 0, 0, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };
    unsafe { list.add_item(std::ptr::null()) };

    assert_eq!(list.count(), 3, "three entries were added");
    assert!(!list.is_checked(0), "a fresh entry is not checked");

    list.check_item(1, true);
    assert_eq!(two[0], CHECK_CHAR, "checked entries hold '\\3'");
    assert!(list.is_checked(1), "entry 1 is checked");
    assert!(!list.is_checked(0), "entry 0 is still unchecked");

    list.check_item(0, false);
    assert_eq!(one[0], UNCHECK_CHAR, "unchecked entries hold ' '");
    assert!(!list.is_checked(0), "entry 0 is unchecked");

    list.check_item(2, true);
    assert!(!list.is_checked(2), "a null entry is never checked");

    list.check_item(1, true);
    assert_eq!(two[0], CHECK_CHAR, "re-checking keeps the same byte");
}

#[test]
fn a_read_only_list_does_not_action() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(1, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };
    list.set_read_only(true);

    set_mouse_y(21);
    let (rc, key) = list.action(LEFTPRESS, 0x1234);
    assert_eq!(rc, 0, "read-only Action returns false");
    assert_eq!(key, 0x1234, "read-only Action leaves the key alone");
    assert!(!list.is_to_repaint(), "no redraw is flagged");
    assert_eq!(list.selected_index(), 0, "no selection happens");
    assert_eq!(one[0], b'o', "no entry is toggled");

    list.set_read_only(false);
    assert!(!list.is_read_only(), "Set_Read_Only clears the gate");
}

#[test]
fn a_left_press_selects_and_toggles_the_entry_under_the_mouse() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(1, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    let mut three = *b"three\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };
    unsafe { list.add_item(text(&mut three)) };

    set_mouse_y(21);
    let (rc, _key) = list.action(LEFTPRESS, 0);
    assert_eq!(rc, 1, "the left press is processed");
    assert_eq!(list.selected_index(), 0, "(21-21)/10 selects index 0");
    assert_eq!(one[0], CHECK_CHAR, "the selected entry is checked");
    assert_eq!(two[0], b't', "the other entries are untouched");
    assert!(list.is_to_repaint(), "the base flags a redraw");

    let (rc, _key) = list.action(LEFTPRESS, 0);
    assert_eq!(rc, 1, "the second left press is processed");
    assert_eq!(one[0], UNCHECK_CHAR, "a second press unchecks the entry");
}

#[test]
fn the_mouse_row_follows_line_height_and_the_gadget_origin() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(1, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    let mut three = *b"three\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };
    unsafe { list.add_item(text(&mut three)) };

    set_mouse_y(41);
    let (_rc, _key) = list.action(LEFTPRESS, 0);
    assert_eq!(list.selected_index(), 2, "(41-21)/10 is row 2");
    assert_eq!(three[0], CHECK_CHAR, "the third entry is checked");
    assert_eq!(one[0], b'o', "the first entry is untouched");

    set_mouse_y(200);
    let (_rc, _key) = list.action(LEFTPRESS, 0);
    assert_eq!(
        list.selected_index(),
        2,
        "MIN(index, List.Count()-1) clamps below the list"
    );
}

#[test]
fn keyboard_steps_do_not_toggle_and_return_id_or_button() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(3, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    let mut three = *b"three\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };
    unsafe { list.add_item(text(&mut three)) };

    let (rc, key) = list.action(KEYBOARD, KN_DOWN);
    assert_eq!(rc, 1, "the keyboard event is processed");
    assert_eq!(list.selected_index(), 1, "KN_DOWN steps to index 1");
    assert_eq!(key, 0x8003, "the key becomes ID | KN_BUTTON");
    assert_eq!(KN_BUTTON, 0x8000, "WWKEY_BTN_BIT is 0x8000");
    assert_eq!(two[0], b't', "a keyboard step does not toggle");
    assert!(list.is_to_repaint(), "the base flags a redraw");

    let (rc, key) = list.action(KEYBOARD, KN_UP);
    assert_eq!(rc, 1, "the up key is processed");
    assert_eq!(list.selected_index(), 0, "KN_UP steps back to index 0");
    assert_eq!(key, 0x8003, "the key is still ID | KN_BUTTON");
    assert_eq!(KN_UP, 0x1026, "KA_UP is VK_UP | WWKEY_VK_BIT");
    assert_eq!(KN_DOWN, 0x1028, "KA_DOWN is VK_DOWN | WWKEY_VK_BIT");
}

#[test]
fn an_unrelated_keyboard_key_is_not_consumed() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(1, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };

    let (rc, key) = list.action(KEYBOARD, KN_NONE);
    assert_eq!(rc, 0, "the KEYBOARD flag is cleared and no action runs");
    assert_eq!(key, KN_NONE, "the key stays KN_NONE");
    assert!(!list.is_to_repaint(), "no redraw is flagged");
}

#[test]
fn a_left_release_is_consumed_without_a_toggle() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(1, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };

    set_mouse_y(21);
    let (rc, key) = list.action(LEFTRELEASE, KN_UP);
    assert_eq!(rc, 1, "LEFTRELEASE returns true");
    assert_eq!(key, KN_NONE, "LEFTRELEASE clears the key");
    assert_eq!(list.selected_index(), 0, "LEFTRELEASE does not reselect");
    assert_eq!(one[0], b'o', "LEFTRELEASE does not toggle");
    assert!(
        !list.is_to_repaint(),
        "the cleared flags do not flag a redraw"
    );
}

#[test]
fn a_zero_id_returns_kn_none_but_still_toggles() {
    let _serial = serial();
    set_line_height(10);
    let mut list = CheckList::new(0, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };

    set_mouse_y(21);
    let (rc, key) = list.action(LEFTPRESS, 0x7777);
    assert_eq!(rc, 1, "the left press is processed");
    assert_eq!(key, KN_NONE, "ID 0 produces KN_NONE");
    assert_eq!(one[0], CHECK_CHAR, "the entry is still toggled");
}

#[test]
fn a_non_standard_line_height_changes_the_row_count() {
    let _serial = serial();
    set_line_height(7);
    let mut list = CheckList::new(1, 10, 20, 100, 50, 0);
    let mut one = *b"one\0";
    let mut two = *b"two\0";
    let mut three = *b"three\0";
    unsafe { list.add_item(text(&mut one)) };
    unsafe { list.add_item(text(&mut two)) };
    unsafe { list.add_item(text(&mut three)) };

    assert_eq!(list.line_height_field(), 7, "the closure input is carried");
    assert_eq!(list.line_count(), 7, "(50-1)/7 is 7");

    set_mouse_y(35);
    let (_rc, _key) = list.action(LEFTPRESS, 0);
    assert_eq!(list.selected_index(), 2, "(35-21)/7 is row 2");
    assert_eq!(three[0], CHECK_CHAR, "the third entry is checked");
    set_line_height(10);
}
