use cnc_windows_w32_td::*;
use std::ffi::{c_char, c_void};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn widths() -> &'static [u8; 256] {
    static W: std::sync::OnceLock<Box<[u8; 256]>> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        let mut a = Box::new([0u8; 256]);
        for i in 0..256 {
            a[i] = ((i % 13) + 1) as u8;
        }
        a
    })
}
fn setup() {
    recorder_reset();
    recorder_set_width_block(widths().as_ptr() as *mut c_void);
    let vp = new_viewport();
    recorder_set_logic_page(vp as *mut c_void);
    set_more_on();
    // WindowList[0] = X0 Y0 W40 H25 FCOL15 BCOL0 CURX0 CURY0
    for (i, v) in [0, 0, 40, 25, 15, 0, 0, 0, 0].iter().enumerate() {
        window_list_set(0, i, *v);
    }
    for (i, v) in [5, 10, 20, 16, 7, 3, 0, 0, 0].iter().enumerate() {
        window_list_set(1, i, *v);
    }
    change_window(0);
}

#[test]
fn change_window_globals_and_old() {
    let _g = lock();
    setup();
    assert_eq!(change_window(0), 0);
    assert_eq!(win_x(), 0);
    assert_eq!(win_y(), 0);
    assert_eq!(win_w(), 40);
    assert_eq!(win_h(), 25);
    assert_eq!(win_c(), 15);
    assert_eq!(win_b(), 0);
    assert_eq!(window_columns(), 40);
    assert_eq!(window_lines(), 3);
    assert_eq!(window_width(), 320);
    assert_eq!(change_window(1), 0);
    assert_eq!(win_x(), 5);
    assert_eq!(win_y(), 10);
    assert_eq!(win_w(), 20);
    assert_eq!(win_h(), 16);
    assert_eq!(win_c(), 7);
    assert_eq!(win_b(), 3);
    assert_eq!(window_columns(), 20);
    assert_eq!(window_lines(), 2);
    // Spacing participates in column math.
    recorder_set_spacing_x(2);
    change_window(0);
    assert_eq!(window_columns(), 32);
}

#[test]
fn new_window_fills_and_homes() {
    let _g = lock();
    setup();
    new_window();
    assert_eq!(recorder_fill_calls(), 1);
    assert_eq!(recorder_fill_last(), (0, 0, 319, 24, 0));
    assert_eq!(win_cx(), 0);
    assert_eq!(win_cy(), 0);
}

#[test]
fn print_plain_hi() {
    let _g = lock();
    setup();
    window_print_text(b"hi\0".as_ptr() as *const c_char);
    assert_eq!(recorder_print_calls(), 1);
    assert_eq!(recorder_print_last_text(), "hi");
    assert_eq!(recorder_print_last(), (0, 0, 15, 0));
    assert_eq!(win_cx(), 3);
    assert_eq!(window_list_get(0, 6), 3);
    assert_eq!(window_list_get(0, 7), 0);
    assert_eq!(win_c(), 15);
    assert_eq!(win_b(), 0);
}

#[test]
fn print_int_and_string_substitutions() {
    let _g = lock();
    setup();
    window_int_print(42);
    assert_eq!(recorder_print_last_text(), "42");
    window_print_int(-7);
    assert_eq!(recorder_print_last_text(), "-7");
    window_print_str(b"hello\0".as_ptr() as *const c_char);
    assert_eq!(recorder_print_last_text(), "hello");
}

#[test]
fn print_wrap_with_wide_spacing() {
    let _g = lock();
    setup();
    // Uniform width-1 block: char width = 1 + spacing(100) = 101 exactly.
    static ONES: [u8; 256] = [1u8; 256];
    recorder_set_width_block(ONES.as_ptr() as *mut c_void);
    recorder_set_spacing_x(100);
    change_window(0);
    window_print_text(b"aaaa\0".as_ptr() as *const c_char);
    // Char width 101: "aaa" fills 303px, fourth char wraps to next line.
    assert_eq!(recorder_print_calls(), 2);
    assert_eq!(recorder_print_last_text(), "a");
    assert_eq!(recorder_print_last(), (0, 8, 15, 0));
    assert_eq!(win_cx(), 101);
    assert_eq!(win_cy(), 1);
    assert_eq!(window_list_get(0, 6), 101);
    assert_eq!(window_list_get(0, 7), 1);
}

#[test]
fn ka_setx_and_dead_ka_return() {
    let _g = lock();
    setup();
    // "a" KA_SETX(25) 5 "b": flush "a", cursor to column 5 (x=40), print "b".
    let src = [b'a', 25u8, 5u8, b'b', 0];
    window_print_text(src.as_ptr() as *const c_char);
    assert_eq!(recorder_print_calls(), 2);
    assert_eq!(recorder_print_last_text(), "b");
    assert_eq!(recorder_print_last().0, 40);
    // KA_RETURN (0x100D) can never match a signed char: '\r' is ordinary.
    let src2 = [b'a', b'\r', b'b', 0];
    let before = recorder_print_calls();
    window_print_text(src2.as_ptr() as *const c_char);
    assert_eq!(recorder_print_calls(), before + 1);
    assert_eq!(recorder_print_last_text().as_bytes(), &[b'a', b'\r', b'b']);
}

#[test]
fn ka_formfeed_clears_but_line_survives() {
    let _g = lock();
    setup();
    let src = [b'a', 12u8, b'b', 0]; // KA_FORMFEED = 12
    window_print_text(src.as_ptr() as *const c_char);
    assert_eq!(recorder_fill_calls(), 1);
    assert_eq!(recorder_print_last_text(), "ab");
}

#[test]
fn standard_more_prompt_geometry_and_colors() {
    let _g = lock();
    setup();
    window_list_set(0, 7, 2);
    change_window(0);
    assert_eq!(win_cy(), 2);
    standard_more_prompt(b"--More--\0".as_ptr() as *const c_char, 7, 0, 0);
    assert_eq!(recorder_print_last_text(), "--More--");
    // x = 320 - (7-1)*8 = 272, y = (2-1)*8 = 8; fcolor defaults to BCOL(0),
    // bcolor defaults to FCOL(15) (shipped order).
    assert_eq!(recorder_print_last(), (272, 8, 0, 15));
    assert_eq!(recorder_fill_last(), (272, 8, 319, 15, 0));
}

#[test]
fn set_more_prompt_reset_and_custom() {
    let _g = lock();
    setup();
    set_more_prompt(b">>\0".as_ptr() as *const c_char, 3, 9, 8);
    assert_eq!(more_text(), ">>");
    assert_eq!(more_space(), 3);
    set_more_prompt(std::ptr::null(), 0, 0, 0);
    assert_eq!(more_text(), "<MORE>");
    assert_eq!(more_space(), 7);
}

#[test]
fn ka_more_invokes_prompt() {
    let _g = lock();
    setup();
    let src = [b'a', 1u8, b'b', 0]; // KA_MORE = 1
    window_print_text(src.as_ptr() as *const c_char);
    // "a" flush + prompt print + erase fill + "b" flush.
    assert_eq!(recorder_print_calls(), 3);
    assert_eq!(recorder_print_last_text(), "b");
    assert!(recorder_fill_calls() >= 1);
}
