use cnc_winhide_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[test]
fn shipped_defaults_zeroed() {
    let _g = lock();
    reset();
    for w in [0, 3, 15] {
        for i in 0..9 {
            assert_eq!(get_cell(w, i), 0);
        }
    }
    assert_eq!(get_cell(16, 0), 0);
    assert_eq!(get_cell(-1, 0), 0);
    assert_eq!(get_cell(0, 9), 0);
}

#[test]
fn hide_and_show_leave_windowlist_unchanged() {
    let _g = lock();
    reset();
    set_cell(3, WINDOWX, 2);
    set_cell(3, WINDOWY, 5);
    set_cell(3, WINDOWWIDTH, 10);
    set_cell(3, WINDOWHEIGHT, 7);
    set_cell(3, WINDOWFCOL, 9);
    window_hide_mouse(3);
    window_show_mouse();
    assert_eq!(get_cell(3, WINDOWX), 2);
    assert_eq!(get_cell(3, WINDOWY), 5);
    assert_eq!(get_cell(3, WINDOWWIDTH), 10);
    assert_eq!(get_cell(3, WINDOWHEIGHT), 7);
    assert_eq!(get_cell(3, WINDOWFCOL), 9);
    // Out-of-range windows: UB in the original, guarded no-op here.
    window_hide_mouse(16);
    window_hide_mouse(-1);
    window_hide_mouse(0);
    assert_eq!(get_cell(3, WINDOWX), 2);
    reset();
    assert_eq!(get_cell(3, WINDOWX), 0);
    assert_eq!(get_cell(3, WINDOWHEIGHT), 0);
}

#[test]
fn window_index_constants_match_ww_win_h() {
    let _g = lock();
    assert_eq!(WINDOWX, 0);
    assert_eq!(WINDOWY, 1);
    assert_eq!(WINDOWWIDTH, 2);
    assert_eq!(WINDOWHEIGHT, 3);
    assert_eq!(WINDOWFCOL, 4);
    assert_eq!(WINDOWBCOL, 5);
    assert_eq!(WINDOWCURSORX, 6);
    assert_eq!(WINDOWCURSORY, 7);
    assert_eq!(WINDOWPADDING, 0x1000);
}
