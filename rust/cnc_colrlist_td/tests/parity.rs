// read off the shipped function, not guessed
//
// `TIBERIANDAWN/COLRLIST.CPP:58-63,75-79,103-128,147-155,176-180,224-278`,
// `COLRLIST.H:47-53,66-72`, with the base read off `LIST.CPP:79-112`,
// `LIST.CPP:139-239` and `GADGET.CPP:668-671`. The painted arguments are
// pinned to the shipped arithmetic; the display recorder stands in for the
// screen.

use std::ffi::{CStr, CString};

use cnc_colrlist_td::*;

fn entry(text: &str) -> CString {
    CString::new(text).unwrap()
}

/// The recorder and the line-height input are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_shipped_constructor_is_the_base_state_plus_highlight() {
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
    assert_eq!(list.text_flags(), 0x0022);
    assert!(!list.is_to_repaint());
    assert_eq!(list.line_height_field(), 12);
    // `(h-1) / LineHeight` = 59 / 12.
    assert_eq!(list.line_count(), 4);
    assert_eq!(list.selected_index(), 0);
    assert_eq!(list.current_top_index(), 0);
    // `COLRLIST.CPP:62-63`: the TD sentinel is -1, not a null pointer.
    assert_eq!(list.style(), SELECT_HIGHLIGHT);
    assert_eq!(list.select_color(), -1);
    assert_eq!(list.count(), 0);
    assert_eq!(list.colors_count(), 0);
}

#[test]
fn the_style_and_colour_constants_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(SELECT_NONE, 0);
    assert_eq!(SELECT_HIGHLIGHT, 1);
    assert_eq!(SELECT_BOX, 2);
    assert_eq!(SELECT_BAR, 3);
    assert_eq!(SELECT_INVERT, 4);
    assert_eq!(TPF_6PT_GRAD, 0x0006);
    assert_eq!(TPF_BRIGHT_COLOR, 0x2000);
    assert_eq!(TBLACK, 0);
    assert_eq!(BLACK, 12);
    assert_eq!(LTGREY, 14);
    assert_eq!(WHITE, 15);
}

#[test]
fn add_item_appends_the_colour_before_the_text() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 100, 0);
    let first = entry("alpha");
    let second = entry("beta");

    // The base returns `List.Count()-1`.
    assert_eq!(unsafe { list.add_item(first.as_ptr(), 4) }, 0);
    assert_eq!(unsafe { list.add_item(second.as_ptr(), 11) }, 1);
    assert_eq!(list.count(), 2);
    assert_eq!(list.colors_count(), 2);
    assert!(list.is_to_repaint());
    // The parallel colour vectors line up with the text entries.
    assert_eq!(list.color(0), 4);
    assert_eq!(list.color(1), 11);
    assert_eq!(list.item(0), first.as_ptr());
    assert_eq!(list.item(1), second.as_ptr());
}

#[test]
fn add_item_int_forwards_through_text_string() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 100, 0);

    assert_eq!(list.add_item_int(42, 3), 0);
    assert_eq!(list.count(), 1);
    assert_eq!(list.colors_count(), 1);
    // `Text_String(42)` is "item42"; the shipped base returns Count()-1.
    let text = unsafe { CStr::from_ptr(list.item(0)) };
    assert_eq!(text.to_str().unwrap(), "item42");

    // `TXT_NONE` (0) adds nothing but still returns Count()-1, and the module
    // appends the colour before the base rejects it (`COLRLIST.CPP:124-128`).
    assert_eq!(list.add_item_int(0, 3), 0);
    assert_eq!(list.count(), 1);
    assert_eq!(list.colors_count(), 2);
}

#[test]
fn remove_item_deletes_the_parallel_colour() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let alpha = entry("alpha");
    let beta = entry("beta");
    let gamma = entry("gamma");
    unsafe { list.add_item(alpha.as_ptr(), 4) };
    unsafe { list.add_item(beta.as_ptr(), 3) };
    unsafe { list.add_item(gamma.as_ptr(), 11) };

    unsafe { list.remove_item(beta.as_ptr()) };
    assert_eq!(list.count(), 2);
    assert_eq!(list.colors_count(), 2);
    assert_eq!(list.item(0), alpha.as_ptr());
    assert_eq!(list.item(1), gamma.as_ptr());
    assert_eq!(list.color(0), 4);
    assert_eq!(list.color(1), 11);
    assert_eq!(list.selected_index(), 0);
    assert_eq!(list.current_top_index(), 0);

    // A text not present is a no-op.
    let missing = entry("missing");
    unsafe { list.remove_item(missing.as_ptr()) };
    assert_eq!(list.count(), 2);
    assert_eq!(list.colors_count(), 2);
}

#[test]
fn set_selected_style_stores_both_fields() {
    let _serial = serial();
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    list.set_selected_style(SELECT_BAR, 99);
    assert_eq!(list.style(), SELECT_BAR);
    assert_eq!(list.select_color(), 99);
    list.set_selected_style(SELECT_BOX, -1);
    assert_eq!(list.select_color(), -1);
}

#[test]
fn destructor_clears_the_colours_only() {
    let _serial = serial();
    set_line_height(10);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let text = entry("alpha");
    unsafe { list.add_item(text.as_ptr(), 4) };
    list.set_selected_style(SELECT_BOX, 99);

    list.destroy();
    assert_eq!(list.colors_count(), 0);
    // TD's `~ColorListClass` only calls `Colors.Clear()` (`COLRLIST.CPP:75-79`).
    assert_eq!(list.select_color(), 99);
}

#[test]
fn draw_entry_unselected_uses_the_entry_colour() {
    let _serial = serial();
    set_line_height(11);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0x0022);
    let text = entry("zeta");
    unsafe { list.add_item(text.as_ptr(), 4) };

    record_reset();
    list.draw_entry(0, 30, 40, 70, false);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintCalls, 1);
    assert_eq!((r.PrintX[0], r.PrintY[0]), (30, 40));
    assert_eq!(r.PrintText[0], b'z' as i32);
    assert_eq!(r.PrintLength[0], 4);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintBack[0], TBLACK as i32);
    assert_eq!(r.PrintFlags[0], 0x0022);
    assert_eq!(r.PrintWidth[0], 70);
    assert_eq!(r.DrawRectCalls, 0);
    assert_eq!(r.FillRectCalls, 0);
}

#[test]
fn draw_entry_highlight_promotes_the_gradient_flag() {
    let _serial = serial();
    set_line_height(9);
    let text = entry("alpha");

    let mut list = ColorList::new(1, 0, 0, 100, 50, 0x0006);
    unsafe { list.add_item(text.as_ptr(), 4) };
    // The default TD sentinel selects the entry's own colour.
    assert_eq!(list.select_color(), -1);
    record_reset();
    list.draw_entry(0, 1, 2, 50, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintFlags[0], 0x0006 | 0x2000);
    assert_eq!(r.DrawRectCalls, 0);
    assert_eq!(r.FillRectCalls, 0);

    // With an explicit selection colour the branch prints in that colour.
    let mut select = ColorList::new(1, 0, 0, 100, 50, 0x0006);
    unsafe { select.add_item(text.as_ptr(), 4) };
    select.set_selected_style(SELECT_HIGHLIGHT, 99);
    record_reset();
    select.draw_entry(0, 1, 2, 50, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintFore[0], 99);
    assert_eq!(r.PrintFlags[0], 0x0006 | 0x2000);

    // Without the gradient bit the flag is stored unchanged.
    let mut plain = ColorList::new(1, 0, 0, 100, 50, 0x0010);
    unsafe { plain.add_item(text.as_ptr(), 4) };
    plain.set_selected_style(SELECT_HIGHLIGHT, 99);
    record_reset();
    plain.draw_entry(0, 1, 2, 50, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintFore[0], 99);
    assert_eq!(r.PrintFlags[0], 0x0010);
}

#[test]
fn draw_entry_box_is_width_minus_two_and_line_height_minus_two() {
    let _serial = serial();
    set_line_height(11);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let text = entry("alpha");
    unsafe { list.add_item(text.as_ptr(), 4) };
    list.set_selected_style(SELECT_BOX, 99);

    record_reset();
    list.draw_entry(0, 3, 4, 40, true);
    let r = unsafe { &*record() };
    assert_eq!(r.DrawRectCalls, 1);
    assert_eq!((r.DrawRectX1[0], r.DrawRectY1[0]), (3, 4));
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
    let text = entry("alpha");

    // SELECT_BAR with the gradient font: width-1/LineHeight-1, bright flag.
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0x0006);
    unsafe { list.add_item(text.as_ptr(), 4) };
    list.set_selected_style(SELECT_BAR, 99);
    record_reset();
    list.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.FillRectCalls, 1);
    assert_eq!((r.FillRectX1[0], r.FillRectY1[0]), (5, 6));
    assert_eq!(r.FillRectX2[0], 5 + 30 - 1);
    assert_eq!(r.FillRectY2[0], 6 + 11 - 1);
    assert_eq!(r.FillRectColor[0], 99);
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintFlags[0], 0x0006 | 0x2000);

    // SELECT_BAR without the gradient bit: width-2/LineHeight-2, plain flags.
    let mut plain = ColorList::new(1, 0, 0, 100, 50, 0);
    unsafe { plain.add_item(text.as_ptr(), 4) };
    plain.set_selected_style(SELECT_BAR, 99);
    record_reset();
    plain.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.FillRectCalls, 1);
    assert_eq!(r.FillRectX2[0], 5 + 30 - 2);
    assert_eq!(r.FillRectY2[0], 6 + 11 - 2);
    assert_eq!(r.FillRectColor[0], 99);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.PrintFlags[0], 0);

    // SELECT_INVERT gradient fills with the entry colour and prints BLACK.
    let mut invert = ColorList::new(1, 0, 0, 100, 50, 0x0006);
    unsafe { invert.add_item(text.as_ptr(), 4) };
    invert.set_selected_style(SELECT_INVERT, 99);
    record_reset();
    invert.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.FillRectCalls, 1);
    assert_eq!(r.FillRectX2[0], 5 + 30 - 1);
    assert_eq!(r.FillRectY2[0], 6 + 11 - 1);
    assert_eq!(r.FillRectColor[0], 4);
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], BLACK as i32);
    assert_eq!(r.PrintFlags[0], 0x0006);

    // The non-gradient invert fills the entry colour and prints LTGREY.
    let mut plain_invert = ColorList::new(1, 0, 0, 100, 50, 0);
    unsafe { plain_invert.add_item(text.as_ptr(), 4) };
    plain_invert.set_selected_style(SELECT_INVERT, 99);
    record_reset();
    plain_invert.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.FillRectX2[0], 5 + 30 - 2);
    assert_eq!(r.FillRectY2[0], 6 + 11 - 2);
    assert_eq!(r.FillRectColor[0], 4);
    assert_eq!(r.PrintFore[0], LTGREY as i32);
    assert_eq!(r.PrintFlags[0], 0);
}

#[test]
fn draw_entry_none_prints_the_entry_colour_even_when_selected() {
    let _serial = serial();
    set_line_height(9);
    let mut list = ColorList::new(1, 0, 0, 100, 50, 0);
    let text = entry("alpha");
    unsafe { list.add_item(text.as_ptr(), 4) };
    list.set_selected_style(SELECT_NONE, 99);

    record_reset();
    list.draw_entry(0, 5, 6, 30, true);
    let r = unsafe { &*record() };
    assert_eq!(r.PrintCalls, 1);
    assert_eq!(r.PrintFore[0], 4);
    assert_eq!(r.DrawRectCalls, 0);
    assert_eq!(r.FillRectCalls, 0);
}
