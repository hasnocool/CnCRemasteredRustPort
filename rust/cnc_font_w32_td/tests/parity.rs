use cnc_font_w32_td::*;
use std::ffi::{c_char, c_void};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn widths() -> Vec<u8> {
    (0..256).map(|i| ((i % 13) + 1) as u8).collect()
}

#[test]
fn char_pixel_width_reads_block_plus_spacing() {
    let _g = lock();
    recorder_reset();
    let w = widths();
    recorder_set_width_block(w.as_ptr() as *mut c_void);
    assert_eq!(recorder_spacing(), 0);
    assert_eq!(char_pixel_width(b'A' as c_char), 1);
    assert_eq!(char_pixel_width(0), 1);
    assert_eq!(char_pixel_width(-1), 9); // (unsigned char)-1 = 255 -> 255%13+1
    recorder_set_spacing(3);
    assert_eq!(char_pixel_width(b'A' as c_char), 4);
    recorder_set_spacing(-5);
    assert_eq!(char_pixel_width(b'A' as c_char), -4);
}

#[test]
fn string_pixel_width_lines_and_largest() {
    let _g = lock();
    recorder_reset();
    let w = widths();
    recorder_set_width_block(w.as_ptr() as *mut c_void);
    assert_eq!(string_pixel_width(c"AB".as_ptr()), 3);
    assert_eq!(string_pixel_width(c"AB\rCDEF".as_ptr()), 18);
    assert_eq!(string_pixel_width(c"".as_ptr()), 0);
    assert_eq!(string_pixel_width(c"\r".as_ptr()), 0);
    assert_eq!(string_pixel_width(std::ptr::null()), 0);
}

#[test]
fn string_pixel_width_word_wraps() {
    let _g = lock();
    recorder_reset();
    let w = widths();
    recorder_set_width_block(w.as_ptr() as *mut c_void);
    recorder_set_spacing(200);
    let s = vec![b'A'; 400];
    let mut s = s;
    s.push(0);
    // Per char: 1 + 200 = 201; 400 * 201 = 80400 mod 65536 = 14864.
    assert_eq!(string_pixel_width(s.as_ptr() as *const c_char), 14864);
    // Negative spacing wraps through WORD.
    recorder_set_spacing(-5);
    assert_eq!(string_pixel_width(c"A".as_ptr()), 65532);
}

#[test]
fn get_next_text_print_xy_cases() {
    let _g = lock();
    let vp = new_viewport();
    viewport_set_width(vp, 320);
    viewport_set_xadd(vp, 16);
    viewport_set_offset(vp, 1000);
    let (mut x, mut y) = (-7i32, -7i32);
    get_next_text_print_xy(vp, 0, &mut x, &mut y);
    assert_eq!((x, y), (0, 0));
    get_next_text_print_xy(vp, 1000, &mut x, &mut y);
    assert_eq!((x, y), (0, 0));
    get_next_text_print_xy(vp, 1341, &mut x, &mut y);
    assert_eq!((x, y), (5, 1));
    get_next_text_print_xy(vp, 1000 + 336 * 2, &mut x, &mut y);
    assert_eq!((x, y), (0, 2));
}

#[test]
fn get_next_text_print_xy_null_gp() {
    let _g = lock();
    let (mut x, mut y) = (-7i32, -7i32);
    cnc_font_w32_td_get_next_text_print_xy(std::ptr::null_mut(), 0, &mut x, &mut y);
    assert_eq!((x, y), (0, 0));
    let (mut x, mut y) = (-7i32, -7i32);
    cnc_font_w32_td_get_next_text_print_xy(std::ptr::null_mut(), 1000, &mut x, &mut y);
    assert_eq!((x, y), (-7, -7));
}
