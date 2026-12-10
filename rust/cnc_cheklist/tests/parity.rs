// read off the shipped function, not guessed
//
// `REDALERT/CHEKLIST.CPP:60-362` and `CHEKLIST.H:44-101`, with the base read
// off `LIST.CPP:79-968` (the members `chekliststub.h` flattens) and
// `CONTROL.CPP:71-141`/`GADGET.CPP:84,713-716`, the flags off
// `GADGET.H:100-110`, the keys off `WIN32LIB/KEYBOARD.H:156,158,528-643`
// (the Red Alert `KN_*` are the plain `VK_*` values), and the print bits off
// `DEFINES.H:2873-2875`. The display recorders stand in for the screen.

use std::ffi::{c_char, CStr, CString};

use cnc_cheklist::{
    bound, record, record_reset, set_line_height, set_mouse_y, set_scheme_shadow, CheckList,
    CHECK_CHAR, KEYBOARD, KN_BUTTON, KN_DOWN, KN_NONE, KN_UP, LEFTPRESS, LEFTRELEASE,
    TPF_BRIGHT_COLOR, TPF_MEDIUM_COLOR, TPF_USE_GRAD_PAL, UNCHECK_CHAR,
};

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn rust_str<'a>(ptr: *const c_char) -> &'a str {
    unsafe { CStr::from_ptr(ptr).to_str().unwrap() }
}

/// The recorders, the line height and the mouse are process-global, so every
/// test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh(h: i32) -> CheckList {
    set_line_height(10);
    let list = CheckList::new(
        7,
        10,
        20,
        100,
        h,
        (LEFTPRESS | LEFTRELEASE | KEYBOARD) as u16,
    );
    record_reset();
    list
}

#[test]
fn the_shipped_constructor_state() {
    let _serial = serial();
    set_line_height(10);
    let list = CheckList::new(
        7,
        10,
        20,
        100,
        61,
        (LEFTPRESS | LEFTRELEASE | KEYBOARD) as u16,
    );
    assert_eq!(list.selected_index(), 0, "LIST.CPP:121-122");
    assert_eq!(list.current_top_index(), 0, "LIST.CPP:122");
    assert_eq!(
        list.line_height_field(),
        10,
        "LIST.CPP:123-124 via the input"
    );
    assert_eq!(list.line_count(), 6, "LIST.CPP:124: (61-1)/10");
    assert_eq!(
        list.text_flags(),
        (LEFTPRESS | LEFTRELEASE | KEYBOARD) as u16,
        "LIST.CPP:119"
    );
    assert!(!list.is_to_repaint(), "the shipped ctor does not repaint");
}

#[test]
fn the_closure_values_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(CHECK_CHAR, 3, "CHEKLIST.H:69: '\\3'");
    assert_eq!(UNCHECK_CHAR, 32, "CHEKLIST.H:70: ' '");
    assert_eq!(LEFTPRESS, 0x0001, "GADGET.H:100");
    assert_eq!(LEFTRELEASE, 0x0004, "GADGET.H:102");
    assert_eq!(KEYBOARD, 0x0100, "GADGET.H:110");
    assert_eq!(KN_UP, 0x26, "KEYBOARD.H:630: KN_UP = VK_UP (Red Alert)");
    assert_eq!(KN_DOWN, 0x28, "KEYBOARD.H:551: KN_DOWN = VK_DOWN");
    assert_eq!(KN_BUTTON, 0x8000, "KEYBOARD.H:643");
    assert_eq!(TPF_MEDIUM_COLOR, 0x1000, "DEFINES.H:2873");
    assert_eq!(TPF_BRIGHT_COLOR, 0x2000, "DEFINES.H:2874");
    assert_eq!(TPF_USE_GRAD_PAL, 0x4000, "DEFINES.H:2875");
}

#[test]
fn the_shipped_bound_clamps_without_ordering() {
    let _serial = serial();
    assert_eq!(bound(0, 1, 143), 1, "JSHELL.H:173-178");
    assert_eq!(bound(10000, 1, 143), 143);
    assert_eq!(bound(77, 1, 143), 77);
}

#[test]
fn add_item_boxes_the_text_and_sets_the_index() {
    let _serial = serial();
    let mut list = fresh(61);
    let t1 = cstr("alpha");
    let index = unsafe { list.add_item(t1.as_ptr()) };
    assert_eq!(index, 0, "CHEKLIST.CPP:117-121 returns List.Count()-1");
    assert_eq!(list.count(), 1);
    assert!(list.is_to_repaint(), "the base Add_Item flags the redraw");
    let t2 = cstr("beta");
    assert_eq!(unsafe { list.add_item(t2.as_ptr()) }, 1);
    assert_eq!(rust_str(list.get_item(1)), "beta");
    assert_eq!(list.selected_index(), 0, "adding does not select");
}

#[test]
fn check_item_and_is_checked_use_the_node_flag() {
    let _serial = serial();
    let mut list = fresh(61);
    let t = cstr("entry");
    unsafe { list.add_item(t.as_ptr()) };
    assert!(!list.is_checked(0), "new nodes start unchecked");
    list.check_item(0, true);
    assert!(list.is_checked(0), "CHEKLIST.CPP:236-245");
    assert!(list.is_to_repaint(), "Check_Item flags the redraw");
    // Setting the same state again does not flag another redraw.
    let was = list.is_to_repaint();
    list.check_item(0, true);
    assert_eq!(list.is_to_repaint(), was, "the `IsChecked != checked` gate");
    list.check_item(0, false);
    assert!(!list.is_checked(0));
}

#[test]
fn action_toggles_the_selected_entry_on_left_press() {
    let _serial = serial();
    let mut list = fresh(61);
    let t = cstr("entry");
    unsafe { list.add_item(t.as_ptr()) };
    // The press must come from inside the list; the shipped base selects by
    // `Get_Mouse_Y` (`LIST.CPP:329-333`).
    set_mouse_y(10 + 1);
    let mut key: u32 = KN_NONE;
    let rc = list.action(LEFTPRESS, &mut key);
    assert_eq!(rc, 1, "the base Action returns true for flags");
    assert!(list.is_checked(0), "CHEKLIST.CPP:295-301 toggles once");
    let mut key: u32 = KN_NONE;
    list.action(LEFTPRESS, &mut key);
    assert!(!list.is_checked(0), "the second press unticks");
}

#[test]
fn a_read_only_list_ignores_every_event() {
    let _serial = serial();
    let mut list = fresh(61);
    let t = cstr("entry");
    unsafe { list.add_item(t.as_ptr()) };
    list.set_read_only(true);
    let mut key: u32 = KN_NONE;
    let rc = list.action(LEFTPRESS, &mut key);
    assert_eq!(rc, 0, "CHEKLIST.CPP:286-289 returns false");
    assert!(!list.is_checked(0), "no toggle happened");
}

#[test]
fn the_base_action_selects_by_mouse_y_and_line_height() {
    let _serial = serial();
    let mut list = fresh(61);
    for name in ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"] {
        let t = cstr(name);
        unsafe { list.add_item(t.as_ptr()) };
    }
    set_mouse_y(20 + 1 + 3 * 10); // Y+1 + 3 lines down
    let mut key: u32 = KN_NONE;
    list.action(LEFTPRESS, &mut key);
    assert_eq!(list.selected_index(), 3, "LIST.CPP:329-333");
    assert!(list.is_checked(3), "the press toggled the selected line");
    assert!(!list.is_checked(0));
}

#[test]
fn the_keyboard_steps_the_selection() {
    let _serial = serial();
    let mut list = fresh(61);
    for name in ["alpha", "beta", "gamma"] {
        let t = cstr(name);
        unsafe { list.add_item(t.as_ptr()) };
    }
    let mut key: u32 = KN_UP;
    let rc = list.action(KEYBOARD, &mut key);
    assert_eq!(rc, 1);
    // `LIST.CPP:312-314` clears the key, then `CONTROL.CPP:127-131` rewrites
    // it to `ID | KN_BUTTON` because the gadget has an ID.
    assert_eq!(key, 7 | KN_BUTTON, "the base control returns its ID");
    // `LIST.CPP:907-922`: `Set_Selected_Index(-1)` passes the `index <
    // Count()` gate and stores the -1; the shipped code has no lower clamp.
    assert_eq!(list.selected_index(), -1, "Step(-1) stores the raw index");
    assert_eq!(list.current_top_index(), 0);

    let mut key: u32 = KN_DOWN;
    list.action(KEYBOARD, &mut key);
    let mut key: u32 = KN_DOWN;
    list.action(KEYBOARD, &mut key);
    // From the shipped -1 the two `KN_DOWN` presses land on 1.
    assert_eq!(list.selected_index(), 1, "KN_DOWN steps forward twice");
    assert_eq!(list.current_top_index(), 0, "LineCount 6 covers 3 entries");
}

#[test]
fn remove_item_frees_the_matching_entry() {
    let _serial = serial();
    let mut list = fresh(61);
    let a = cstr("alpha");
    let b = cstr("Beta");
    let c = cstr("gamma");
    unsafe { list.add_item(a.as_ptr()) };
    unsafe { list.add_item(b.as_ptr()) };
    unsafe { list.add_item(c.as_ptr()) };
    // `stricmp` semantics: case-insensitive match (`CHEKLIST.CPP:178`).
    unsafe { list.remove_item(cstr("BETA").as_ptr()) };
    assert_eq!(list.count(), 2);
    assert_eq!(rust_str(list.get_item(0)), "alpha");
    assert_eq!(rust_str(list.get_item(1)), "gamma");
}

#[test]
fn the_destructor_deletes_every_entry() {
    let _serial = serial();
    let mut list = fresh(61);
    for name in ["alpha", "beta", "gamma"] {
        let t = cstr(name);
        unsafe { list.add_item(t.as_ptr()) };
    }
    assert_eq!(list.count(), 3);
    list.destroy();
    assert_eq!(list.count(), 0, "CHEKLIST.CPP:93-100 empties the list");
}

#[test]
fn set_selected_index_by_text_is_case_insensitive() {
    let _serial = serial();
    let mut list = fresh(61);
    let a = cstr("alpha");
    let b = cstr("Beta");
    let c = cstr("gamma");
    unsafe { list.add_item(a.as_ptr()) };
    unsafe { list.add_item(b.as_ptr()) };
    unsafe { list.add_item(c.as_ptr()) };
    unsafe { list.set_selected_index_text(cstr("GAMMA").as_ptr()) };
    assert_eq!(list.selected_index(), 2, "CHEKLIST.CPP:204-216");
    assert!(list.is_to_repaint());
}

#[test]
fn draw_entry_prints_the_prefix_and_fills_the_selection() {
    let _serial = serial();
    set_scheme_shadow(0x2A);
    let mut list = fresh(61);
    let t = cstr("entry");
    unsafe { list.add_item(t.as_ptr()) };
    list.check_item(0, true);
    assert!(list.is_checked(0), "probe");
    record_reset();

    list.draw_entry(0, 10, 20, 100, false);
    let rec = record();
    unsafe {
        assert_eq!((*rec).PrintCalls, 1, "CHEKLIST.CPP:358-359");
        assert_eq!((*rec).PrintX[0], 10);
        assert_eq!((*rec).PrintY[0], 20);
        assert_eq!((*rec).PrintText[0], CHECK_CHAR as i32, "the tick prefix");
        assert_eq!((*rec).PrintLength[0], 7, "'\\3' + ' ' + 'entry'");
        assert_eq!((*rec).PrintBack[0], 0, "TBLACK");
        assert_eq!(
            (*rec).PrintFlags[0] as u32,
            (LEFTPRESS | LEFTRELEASE | KEYBOARD) | TPF_MEDIUM_COLOR,
            "CHEKLIST.CPP:352-354 sets MEDIUM on the stored TextFlags"
        );
        assert_eq!((*rec).FillRectCalls, 0, "unselected draws no fill");
    }

    record_reset();
    list.draw_entry(0, 10, 20, 100, true);
    let rec = record();
    unsafe {
        assert_eq!(
            (*rec).PrintFlags[0] as u32,
            (LEFTPRESS | LEFTRELEASE | KEYBOARD) | TPF_BRIGHT_COLOR,
            "CHEKLIST.CPP:349"
        );
        assert_eq!((*rec).FillRectCalls, 1, "CHEKLIST.CPP:350");
        assert_eq!((*rec).FillRectX1[0], 10);
        assert_eq!((*rec).FillRectY1[0], 20);
        assert_eq!((*rec).FillRectX2[0], 10 + 100 - 1, "x + width - 1");
        assert_eq!((*rec).FillRectY2[0], 20 + 10 - 1, "y + LineHeight - 1");
        assert_eq!((*rec).FillRectColor[0], 0x2A, "scheme->Shadow");
    }
}

#[test]
fn the_integer_add_item_forwards_through_text_string() {
    let _serial = serial();
    let mut list = fresh(61);
    let index = list.add_item_int(42);
    assert_eq!(index, 0);
    assert_eq!(list.count(), 1);
    assert!(
        rust_str(list.get_item(0)).starts_with("item"),
        "the stub lookup"
    );
    let rec = record();
    unsafe {
        assert_eq!((*rec).TextStringCalls, 1);
        assert_eq!((*rec).TextStringArg[0], 42);
    }
}

#[test]
fn add_item_int_skips_txt_none() {
    let _serial = serial();
    let mut list = fresh(61);
    list.add_item_int(0); // TXT_NONE
    assert_eq!(list.count(), 0, "LIST.CPP:211-217: TXT_NONE adds nothing");
}
