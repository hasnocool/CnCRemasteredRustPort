// read off the shipped function, not guessed
//
// `REDALERT/DIALOG.CPP` with the constants off `DEFINES.H`, `WWSTD.H` and
// `GADGET.CPP:83` (the grey scheme is `{15}`). Every expected number below is
// read off those sources:
//
//   `Draw_Box` decrements w/h then: filled -> one `Fill_Rect(x,y,x+w,y+h)`;
//   style 0 draws four lines and two corner pixels; style 2 (disabled down) is
//   DKGREY/WHITE/BLACK 13/15/12/13; style 4/5 (BOX/BORDER) draw one rect.
//   `Dialog_Box` sets `WindowList[WINDOW_PARTIAL]`, switches to `HidPage`,
//   retrieves the seven DD-* shapes and blits w by h back.
//   `Simple_Text_Print` with the six-pixel metric centres 2 characters at
//   x-6; the fixed font palette is set once.
//   `Fancy_Text_Print` formats through `vsprintf`.

use cnc_dialog::{
    cnc_clip_text_print, cnc_dialog_box, cnc_dialog_record, cnc_dialog_reset,
    cnc_dialog_set_font_metrics, cnc_dialog_set_logic_page, cnc_dialog_set_window, cnc_draw_box,
    cnc_draw_caption_int, cnc_fancy_text_str_int, cnc_font_palette, cnc_format_window_string,
    cnc_plain_text_int, cnc_simple_text_print, cnc_window_box, DialogRecord, TextCall,
};
use std::ffi::{c_char, CStr, CString};

const WINDOW_PARTIAL: i32 = 6;
const BOXSTYLE_DOWN: u8 = 0;
const BOXSTYLE_DIS_DOWN: u8 = 2;
const BOXSTYLE_BORDER: u8 = 5;
const TPF_6PT_GRAD: u16 = 0x0006;
const TPF_NOSHADOW: u16 = 0x0010;
const TPF_CENTER: u16 = 0x0100;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe {
        cnc_dialog_reset();
        cnc_dialog_set_logic_page(1);
        cnc_dialog_set_font_metrics(10, 0, 0);
    }
}

fn record() -> DialogRecord {
    unsafe { *cnc_dialog_record() }
}

fn text(record: &DialogRecord, index: usize) -> String {
    let call: TextCall = record.Print[index];
    CStr::from_bytes_until_nul(&call.text)
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[test]
fn draw_box_down_is_the_shipped_background_lines_and_corners() {
    let _serial = serial();
    reset();
    unsafe { cnc_draw_box(10, 20, 100, 50, BOXSTYLE_DOWN, 1) };
    let record = record();

    assert_eq!(record.FillCalls, 1);
    let fill = record.Fill[0];
    assert_eq!((fill.x1, fill.y1, fill.x2, fill.y2), (10, 20, 109, 69));

    assert_eq!(record.DrawLineCalls, 4);
    let bottom = record.DrawLine[0];
    assert_eq!(
        (bottom.x1, bottom.y1, bottom.x2, bottom.y2),
        (10, 69, 109, 69)
    );
    let right = record.DrawLine[1];
    assert_eq!((right.x1, right.y1, right.x2, right.y2), (109, 20, 109, 69));
    let top = record.DrawLine[2];
    assert_eq!((top.x1, top.y1, top.x2, top.y2), (10, 20, 109, 20));
    let left = record.DrawLine[3];
    assert_eq!((left.x1, left.y1, left.x2, left.y2), (10, 20, 10, 69));

    assert_eq!(record.PutPixelCalls, 2);
    assert_eq!((record.PutPixel[0].x1, record.PutPixel[0].y1), (10, 69));
    assert_eq!((record.PutPixel[1].x1, record.PutPixel[1].y1), (109, 20));
}

#[test]
fn draw_box_disabled_down_uses_the_shipped_colours() {
    let _serial = serial();
    reset();
    unsafe { cnc_draw_box(0, 0, 10, 10, BOXSTYLE_DIS_DOWN, 1) };
    let record = record();
    assert_eq!(record.Fill[0].color, 13); // DKGREY
    assert_eq!(record.DrawLine[0].color, 15); // WHITE shadow
    assert_eq!(record.DrawLine[2].color, 12); // BLACK highlight
    assert_eq!(record.PutPixel[0].color, 13); // DKGREY corner
}

#[test]
fn draw_box_variants_use_one_rect_for_box_and_border() {
    let _serial = serial();
    reset();
    unsafe { cnc_draw_box(0, 0, 10, 10, BOXSTYLE_BORDER, 0) };
    let record = record();
    assert_eq!(record.DrawRectCalls, 1);
    assert_eq!(record.DrawLineCalls, 0);
    let rect = record.DrawRect[0];
    assert_eq!((rect.x1, rect.y1, rect.x2, rect.y2), (1, 1, 8, 8));
}

#[test]
fn dialog_box_sets_the_partial_window_and_draws_the_seven_shapes() {
    let _serial = serial();
    reset();
    unsafe { cnc_dialog_box(0, 0, 200, 100) };
    let record = record();
    assert_eq!(record.LogicPageCalls, 2);
    assert_eq!(record.RetrieveCalls, 7);
    assert_eq!(
        CStr::from_bytes_until_nul(&record.RetrieveName)
            .unwrap()
            .to_bytes(),
        b"DD-CRNR.SHP"
    );
    assert_eq!(record.ShapeCalls, 4 + 2 * 17 + 2 + 2 + 2 + 2 + 4);
    assert_eq!(record.BlitCalls, 1);
    assert_eq!((record.Blit[0].w, record.Blit[0].h), (200, 100));
    assert_eq!(record.DrawMouseCalls, 1);
    assert_eq!(record.EraseMouseCalls, 1);
}

#[test]
fn simple_text_print_centres_and_sets_the_palette() {
    let _serial = serial();
    reset();
    unsafe {
        cnc_simple_text_print(
            c"AB".as_ptr(),
            100,
            50,
            std::ptr::null_mut(),
            0,
            TPF_6PT_GRAD | TPF_CENTER | TPF_NOSHADOW,
        )
    };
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
    let value = 42i64;
    unsafe { cnc_fancy_text_str_int(c"n=%d".as_ptr(), 0, 0, std::ptr::null_mut(), 0, 0, value) };
    let record = record();
    assert_eq!(record.PrintCalls, 1);
    assert_eq!(text(&record, 0), "n=42");
}

#[test]
fn plain_text_int_prints_the_shipped_text_table_entry() {
    let _serial = serial();
    reset();
    unsafe { cnc_plain_text_int(435, 0, 0, 0, 0, 0, 0) };
    let record = record();
    assert_eq!(record.PrintCalls, 1);
    assert_eq!(text(&record, 0), "435");
}

#[test]
fn clip_text_print_splits_at_tabs() {
    let _serial = serial();
    reset();
    let tabs = [0i32, 50];
    let source = CString::new("AA\tBB").unwrap();
    unsafe {
        cnc_clip_text_print(
            source.as_ptr(),
            0,
            0,
            std::ptr::null_mut(),
            0,
            0,
            200,
            tabs.as_ptr(),
        )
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
    let lines =
        unsafe { cnc_format_window_string(buffer.as_mut_ptr(), 12, &mut width, &mut height) };
    assert_eq!(lines, 2);
    assert_eq!(height, 20); // 2 * (FontHeight 10 + FontYSpacing 0)
    assert_eq!(width, 6);
    assert_eq!(buffer[1], b'\r' as i8);

    let mut empty = [0i8; 1];
    let mut width = 0i32;
    let mut height = 0i32;
    let lines =
        unsafe { cnc_format_window_string(empty.as_mut_ptr(), 20, &mut width, &mut height) };
    assert_eq!((lines, width, height), (0, 0, 0));
}

#[test]
fn window_box_scales_the_partial_window_and_hides_the_mouse() {
    let _serial = serial();
    reset();
    unsafe {
        cnc_dialog_set_window(WINDOW_PARTIAL, 2, 3, 4, 5);
        cnc_window_box(WINDOW_PARTIAL as u8, BOXSTYLE_BORDER);
    }
    let record = record();
    assert_eq!(record.HideCalls, 1);
    assert_eq!((record.Hide[0].x1, record.Hide[0].y1), (2, 3));
    assert_eq!((record.Hide[0].x2, record.Hide[0].y2), (2 + 4, 3 + 5));
    assert_eq!(record.ShowMouseCalls, 1);
}

#[test]
fn font_palette_fills_the_five_tail_entries() {
    let _serial = serial();
    let palette = unsafe { cnc_font_palette(7) };
    let bytes = unsafe { std::slice::from_raw_parts(palette, 16) };
    assert_eq!(&bytes[..11], &[0u8; 11]);
    assert_eq!(&bytes[11..], &[7u8; 5]);
}

#[test]
fn draw_caption_prints_the_captioned_text() {
    let _serial = serial();
    reset();
    unsafe {
        cnc_dialog_set_window(2, 0, 0, 100, 20);
        cnc_draw_caption_int(435, 0, 0, 100);
    }
    let record = record();
    assert_eq!(record.PrintCalls, 1);
    assert_eq!(text(&record, 0), "435");
    assert_eq!(record.Print[0].x, 41); // 100/2 + 0, centred over 18 px
    assert_eq!(record.Print[0].y, 16); // 8*RESFACTOR
}
