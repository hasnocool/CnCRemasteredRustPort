//! The shipped `ColorListClass` values, read off the shipped function, not
//! guessed.
//!
//! `REDALERT/COLRLIST.CPP` is the colour list box: the constructor chains
//! `ListClass(id, x, y, w, h, flags, up, down)` and sets `Style` to
//! `SELECT_HIGHLIGHT` and `SelectColor` to null; both `Add_Item` overloads
//! append the colour first and then forward to the base; `Remove_Item` matches
//! the text through `List.ID` and deletes the parallel colour; and
//! `Draw_Entry` picks the colour/style for the five `SelectStyleType` branches.
//! The pinned constants are `TPF_6PT_GRAD` = 0x0006, `TPF_BRIGHT_COLOR` =
//! 0x2000, `TBLACK` = 0 and the base's `LEFTPRESS|LEFTRELEASE|KEYBOARD` =
//! 0x0105 (`COLRLIST.CPP:63-69,75-80,103-128,147-155,176-180,211-275`;
//! `DEFINES.H:2860,2874`; `GADGET.H:99-108`).

use std::ffi::{CStr, CString};
use std::sync::{Mutex, MutexGuard};

use cnc_colrlist::*;

/// The crate's line height and draw record are process-wide (the differential
/// harness sets them once per case), so the tests take turns.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn color(value: u8) -> RemapControlType {
    let mut raw: RemapControlType = unsafe { std::mem::zeroed() };
    raw.Color = value;
    raw
}

fn entry(text: &str) -> CString {
    CString::new(text).unwrap()
}

#[test]
fn constructor_is_the_shipped_state() {
    let _serial = serial();
    set_line_height(12);
    let list = ColorList::new(7, 10, 20, 100, 60, 0x0022);

    assert_eq!(list.id(), 7);
    assert_eq!(list.x(), 10);
    assert_eq!(list.y(), 20);
    assert_eq!(list.width(), 100);
    assert_eq!(list.height(), 60);
    // `LIST.CPP:79-80`: LEFTPRESS|LEFTRELEASE|KEYBOARD, not the caller's flags.
    assert_eq!(list.flags(), 0x0001 | 0x0004 | 0x0100);
    assert!(list.text_flags() == 0x0022);
    assert!(!list.is_to_repaint());
    assert_eq!(list.line_height_field(), 12);
    // `(h-1) / LineHeight` = 59 / 12.
    assert_eq!(list.line_count(), 4);
    assert_eq!(list.selected_index(), 0);
    assert_eq!(list.current_top_index(), 0);
    // The module's own initialisers.
    assert_eq!(list.style(), SELECT_HIGHLIGHT);
    assert!(list.select_color().is_null());
    assert_eq!(list.count(), 0);
    assert_eq!(list.colors_count(), 0);
}

#[test]
fn add_item_appends_the_colour_before_the_text() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 100, 0);
    let red = color(4);
    let blue = color(11);
    let first = entry("alpha");
    let second = entry("beta");

    // The base returns `List.Count()-1`.
    assert_eq!(
        unsafe { list.add_item(first.as_ptr(), &red as *const _ as *mut _) },
        0
    );
    assert_eq!(
        unsafe { list.add_item(second.as_ptr(), &blue as *const _ as *mut _) },
        1
    );
    assert_eq!(list.count(), 2);
    assert_eq!(list.colors_count(), 2);
    assert!(list.is_to_repaint());
    // The parallel colour vectors line up with the text entries.
    assert_eq!(unsafe { (*list.color(0)).Color }, 4);
    assert_eq!(unsafe { (*list.color(1)).Color }, 11);
    assert_eq!(list.item(0), first.as_ptr());
    assert_eq!(list.item(1), second.as_ptr());
}

#[test]
fn add_item_int_forwards_through_text_string() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 100, 0);
    let red = color(3);

    assert_eq!(
        unsafe { list.add_item_int(42, &red as *const _ as *mut _) },
        0
    );
    assert_eq!(list.count(), 1);
    assert_eq!(list.colors_count(), 1);
    // `Text_String(42)` is "item42"; the shipped base returns Count()-1.
    let text = unsafe { CStr::from_ptr(list.item(0)) };
    assert_eq!(text.to_str().unwrap(), "item42");

    // `TXT_NONE` (0) adds nothing but still returns Count()-1.
    assert_eq!(list.count(), 1);
    assert_eq!(
        unsafe { list.add_item_int(0, &red as *const _ as *mut _) },
        0
    );
    assert_eq!(list.count(), 1);
    // The module appends the colour before the base rejects TXT_NONE, so the
    // colour vector grows while the text list does not (`COLRLIST.CPP:133-139`).
    assert_eq!(list.colors_count(), 2);
}

#[test]
fn remove_item_deletes_the_parallel_colour() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let red = color(4);
    let green = color(3);
    let blue = color(11);
    let alpha = entry("alpha");
    let beta = entry("beta");
    let gamma = entry("gamma");
    unsafe { list.add_item(alpha.as_ptr(), &red as *const _ as *mut _) };
    unsafe { list.add_item(beta.as_ptr(), &green as *const _ as *mut _) };
    unsafe { list.add_item(gamma.as_ptr(), &blue as *const _ as *mut _) };

    unsafe { list.remove_item(beta.as_ptr()) };
    assert_eq!(list.count(), 2);
    assert_eq!(list.colors_count(), 2);
    assert_eq!(list.item(0), alpha.as_ptr());
    assert_eq!(list.item(1), gamma.as_ptr());
    assert_eq!(unsafe { (*list.color(0)).Color }, 4);
    assert_eq!(unsafe { (*list.color(1)).Color }, 11);

    // A text not present is a no-op.
    let missing = entry("missing");
    unsafe { list.remove_item(missing.as_ptr()) };
    assert_eq!(list.count(), 2);
    assert_eq!(list.colors_count(), 2);
}

#[test]
fn remove_item_clamps_selected_and_top_indices() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let red = color(1);
    let a = entry("a");
    let b = entry("b");
    unsafe { list.add_item(a.as_ptr(), &red as *const _ as *mut _) };
    unsafe { list.add_item(b.as_ptr(), &red as *const _ as *mut _) };
    // The base `Remove_Item(int)` clamps both indices after the delete; the
    // harness's accessors have no setters, so drive the shipped clamp through
    // the list's own two-entry state.
    unsafe { list.remove_item(b.as_ptr()) };
    assert_eq!(list.selected_index(), 0);
    assert_eq!(list.current_top_index(), 0);
}

#[test]
fn set_selected_style_stores_both_fields() {
    let _serial = serial();
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let select = color(99);
    unsafe { list.set_selected_style(SELECT_BAR, &select as *const _ as *mut _) };
    assert_eq!(list.style(), SELECT_BAR);
    assert_eq!(list.select_color(), &select as *const _ as *mut _);
}

#[test]
fn destructor_clears_colours_and_the_selected_colour() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let red = color(4);
    let select = color(99);
    let text = entry("alpha");
    unsafe { list.add_item(text.as_ptr(), &red as *const _ as *mut _) };
    unsafe { list.set_selected_style(SELECT_BOX, &select as *const _ as *mut _) };

    list.destroy();
    assert_eq!(list.colors_count(), 0);
    assert!(list.select_color().is_null());
}

#[test]
fn draw_entry_unselected_uses_the_entry_colour() {
    let _serial = serial();
    set_line_height(11);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0x0022);
    let red = color(4);
    let text = entry("zeta");
    unsafe { list.add_item(text.as_ptr(), &red as *const _ as *mut _) };

    record_reset();
    list.draw_entry(0, 30, 40, 70, false);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintX[0], 30);
    assert_eq!(r.PrintY[0], 40);
    assert_eq!(r.PrintText[0], b'z' as i32);
    assert_eq!(r.PrintLength[0], 4);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintBack[0], 0);
    assert_eq!(r.PrintFlags[0], 0x0022);
    assert_eq!(r.PrintWidth[0], 70);
    assert_eq!(r.DrawRectCalls, 0);
    assert_eq!(r.FillRectCalls, 0);
}

#[test]
fn draw_entry_highlight_promotes_the_gradient_flag() {
    let _serial = serial();
    set_line_height(9);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0x0006);
    let red = color(4);
    let select = color(99);
    let text = entry("alpha");
    unsafe { list.add_item(text.as_ptr(), &red as *const _ as *mut _) };

    // SELECT_HIGHLIGHT (default) with a 6pt gradient font, entry colour used.
    unsafe { list.set_selected_style(SELECT_HIGHLIGHT, std::ptr::null_mut()) };
    record_reset();
    list.draw_entry(0, 1, 2, 50, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintFlags[0], 0x0006 | 0x2000);
    assert_eq!(r.FillRectCalls, 0);
    assert_eq!(r.DrawRectCalls, 0);

    // With a selection colour the same branch prints in that colour.
    unsafe { list.set_selected_style(SELECT_HIGHLIGHT, &select as *const _ as *mut _) };
    record_reset();
    list.draw_entry(0, 1, 2, 50, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintFore[0], 99);
    assert_eq!(r.PrintFlags[0], 0x0006 | 0x2000);

    // Without the gradient bit the flag is stored unchanged.
    let mut plain = ColorList::new(1, 0, 0, 100, 50, 0x0010);
    unsafe { plain.add_item(text.as_ptr(), &red as *const _ as *mut _) };
    unsafe { plain.set_selected_style(SELECT_HIGHLIGHT, &select as *const _ as *mut _) };
    record_reset();
    plain.draw_entry(0, 1, 2, 50, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintFore[0], 99);
    assert_eq!(r.PrintFlags[0], 0x0010);
}

#[test]
fn draw_entry_box_draws_width_minus_two_and_line_height_minus_two() {
    let _serial = serial();
    set_line_height(11);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let red = color(4);
    let select = color(99);
    let text = entry("alpha");
    unsafe { list.add_item(text.as_ptr(), &red as *const _ as *mut _) };
    unsafe { list.set_selected_style(SELECT_BOX, &select as *const _ as *mut _) };

    record_reset();
    list.draw_entry(0, 3, 4, 40, true);
    let r = unsafe { &*record() };
    assert_eq!(r.DrawRectCalls, 1);
    assert_eq!(r.DrawRectX1[0], 3);
    assert_eq!(r.DrawRectY1[0], 4);
    assert_eq!(r.DrawRectX2[0], 3 + 40 - 2);
    assert_eq!(r.DrawRectY2[0], 4 + 11 - 2);
    assert_eq!(r.DrawRectColor[0], 99);
    // The text still prints in the entry's own colour.
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintFlags[0], 0);
}

#[test]
fn draw_entry_bar_and_invert_use_the_shipped_extents() {
    let _serial = serial();
    set_line_height(11);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0x0006);
    let red = color(4);
    let select = color(99);
    let text = entry("alpha");
    unsafe { list.add_item(text.as_ptr(), &red as *const _ as *mut _) };

    // SELECT_BAR with the gradient font: width-1/LineHeight-1, bright flag.
    unsafe { list.set_selected_style(SELECT_BAR, &select as *const _ as *mut _) };
    record_reset();
    list.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.FillRectCalls, 1);
    assert_eq!(r.FillRectX1[0], 5);
    assert_eq!(r.FillRectY1[0], 6);
    assert_eq!(r.FillRectX2[0], 5 + 30 - 1);
    assert_eq!(r.FillRectY2[0], 6 + 11 - 1);
    assert_eq!(r.FillRectColor[0], 99);
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintFlags[0], 0x0006 | 0x2000);

    // SELECT_INVERT fills with the entry's own colour, width-1/LineHeight-1,
    // and prints nothing.
    unsafe { list.set_selected_style(SELECT_INVERT, &select as *const _ as *mut _) };
    record_reset();
    list.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.FillRectCalls, 1);
    assert_eq!(r.FillRectX2[0], 5 + 30 - 1);
    assert_eq!(r.FillRectY2[0], 6 + 11 - 1);
    assert_eq!(r.FillRectColor[0], 4);
    assert_eq!(r.PrintCalls, 0);

    // SELECT_NORMAL prints in the entry colour even when selected, and does not
    // touch the selection colour.
    unsafe { list.set_selected_style(SELECT_NORMAL, &select as *const _ as *mut _) };
    record_reset();
    list.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.FillRectCalls, 0);
    assert_eq!(r.DrawRectCalls, 0);
}

#[test]
fn shipped_constant_values() {
    let _serial = serial();
    assert_eq!(SELECT_NORMAL, 0);
    assert_eq!(SELECT_HIGHLIGHT, 1);
    assert_eq!(SELECT_BOX, 2);
    assert_eq!(SELECT_BAR, 3);
    assert_eq!(SELECT_INVERT, 4);
    assert_eq!(TPF_6PT_GRAD, 0x0006);
    assert_eq!(TPF_BRIGHT_COLOR, 0x2000);
}
