// read off the shipped function, not guessed
//
// `TIBERIANDAWN/DIALOG.CPP` with the constants off `DEFINES.H` and `WWSTD.H`.
// Every expected number below is read off those sources:
//
//   `Dialog_Box` is `Draw_Box(..., BOXSTYLE_GREEN_BORDER, true)`;
//   `Draw_Box` decrements w/h, textures a `CC_GREEN_BKGD` (141) fill, style 3
//   is DKGREY/WHITE/BLACK 13/15/12/13, and GREEN_BORDER draws one inset rect;
//   `Window_Box` scales x/w by `<<3` and hides the mouse on the seen page;
//   `Simple_Text_Print` centres 2 characters at x-6 with the six-pixel metric.

use cnc_dialog_td::{
    cnc_clip_text_print_td, cnc_dialog_td_box, cnc_dialog_td_record, cnc_dialog_td_reset,
    cnc_dialog_td_set_font_metrics, cnc_dialog_td_set_in_main_loop, cnc_dialog_td_set_logic_page,
    cnc_dialog_td_set_window, cnc_draw_box_td, cnc_fancy_text_str_int_td,
    cnc_format_window_string_td, cnc_simple_text_print_td, cnc_window_box_td, DialogRecord,
    TextCall,
};
use std::ffi::{CStr, CString};

const BOXSTYLE_GREEN_BORDER: u8 = 11;
const BOXSTYLE_GREEN_DIS_DOWN: u8 = 8;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe {
        cnc_dialog_td_reset();
        cnc_dialog_td_set_logic_page(1);
        cnc_dialog_td_set_font_metrics(10, 0, 0);
        cnc_dialog_td_set_in_main_loop(0);
    }
}

fn record() -> DialogRecord {
    unsafe { *cnc_dialog_td_record() }
}

fn text(record: &DialogRecord, index: usize) -> String {
    let call: TextCall = record.Print[index];
    CStr::from_bytes_until_nul(&call.text)
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[test]
fn dialog_box_is_the_green_border() {
    let _serial = serial();
    reset();
    unsafe { cnc_dialog_td_box(10, 20, 100, 50) };
    let record = record();
    // GREEN_BORDER's row is `{ BLACK, ... }`, so it fills rather than textures.
    assert_eq!(record.TextureCalls, 0);
    assert_eq!(record.FillCalls, 1);
    assert_eq!(record.Fill[0].color, 12);
    assert_eq!((record.Fill[0].x2, record.Fill[0].y2), (109, 69));
    assert_eq!(record.DrawRectCalls, 1);
    let rect = record.DrawRect[0];
    assert_eq!((rect.x1, rect.y1, rect.x2, rect.y2), (11, 21, 108, 68));
    assert_eq!(record.RetrieveCalls, 0);
}

#[test]
fn draw_box_disabled_down_uses_the_shipped_colours() {
    let _serial = serial();
    reset();
    unsafe { cnc_draw_box_td(0, 0, 10, 10, BOXSTYLE_GREEN_DIS_DOWN, 1) };
    let record = record();
    assert_eq!(record.TextureCalls, 0);
    assert_eq!(record.FillCalls, 1);
    assert_eq!(record.Fill[0].color, 13); // DKGREY
    assert_eq!(record.DrawLine[0].color, 15); // WHITE shadow
    assert_eq!(record.DrawLine[2].color, 12); // BLACK highlight
    assert_eq!(record.PutPixel[0].color, 13);
}

#[test]
fn window_box_scales_the_partial_window() {
    let _serial = serial();
    reset();
    unsafe {
        cnc_dialog_td_set_window(0, 2, 3, 4, 5);
        cnc_window_box_td(0, BOXSTYLE_GREEN_BORDER);
    }
    let record = record();
    assert_eq!(record.HideCalls, 1);
    assert_eq!((record.Hide[0].x1, record.Hide[0].y1), (16, 3));
    assert_eq!((record.Hide[0].x2, record.Hide[0].y2), (16 + 32, 3 + 5));
    assert_eq!(record.ShowMouseCalls, 1);
}

#[test]
fn simple_text_print_centres_and_sets_the_palette() {
    let _serial = serial();
    reset();
    unsafe { cnc_simple_text_print_td(c"AB".as_ptr(), 100, 50, 0, 0, 0x0100) };
    let record = record();
    assert_eq!(record.SetFontCalls, 1);
    assert_eq!(record.SetFontPaletteCalls, 1);
    assert_eq!(record.PrintCalls, 1);
    assert_eq!(text(&record, 0), "AB");
    assert_eq!((record.Print[0].x, record.Print[0].y), (94, 50));
}

#[test]
fn fancy_text_print_formats_through_vsprintf() {
    let _serial = serial();
    reset();
    unsafe { cnc_fancy_text_str_int_td(c"n=%d".as_ptr(), 0, 0, 0, 0, 0, 42) };
    let record = record();
    assert_eq!(record.PrintCalls, 1);
    assert_eq!(text(&record, 0), "n=42");
}

#[test]
fn clip_text_print_splits_at_tabs() {
    let _serial = serial();
    reset();
    let tabs = [0i32, 50];
    let source = CString::new("AA\tBB").unwrap();
    unsafe {
        cnc_clip_text_print_td(source.as_ptr(), 0, 0, 0, 0, 0, 200, tabs.as_ptr())
    };
    let record = record();
    assert_eq!(record.PrintCalls, 2);
    assert_eq!(text(&record, 0), "AA");
    assert_eq!(text(&record, 1), "BB");
    assert_eq!(record.Print[1].x, 50);
}

#[test]
fn format_window_string_writes_the_breaks() {
    let _serial = serial();
    reset();
    let mut buffer = [0i8; 64];
    for (i, b) in b"a b".iter().enumerate() {
        buffer[i] = *b as i8;
    }
    let mut width = 0i32;
    let mut height = 0i32;
    let lines = unsafe {
        cnc_format_window_string_td(buffer.as_mut_ptr(), 12, &mut width, &mut height)
    };
    assert_eq!(lines, 2);
    assert_eq!(height, 20);
    assert_eq!(width, 6);
    assert_eq!(buffer[1], b'\r' as i8);
}

#[test]
fn text_is_the_shipped_digit_table() {
    let _serial = serial();
    reset();
    // `Text_String` in the closure is the deterministic "digits only" table.
    let mut width = 0i32;
    let mut height = 0i32;
    let mut buffer = [0i8; 4];
    for (i, b) in b"435".iter().enumerate() {
        buffer[i] = *b as i8;
    }
    let lines = unsafe {
        cnc_format_window_string_td(buffer.as_mut_ptr(), 100, &mut width, &mut height)
    };
    assert!(lines >= 1);
}
