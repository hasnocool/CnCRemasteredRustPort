use cnc_set_font_w32_td::*;
use std::ffi::c_void;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn make_font(widthblock_off: u16, infoblock_off: u16, height: u8, width: u8) -> Vec<u8> {
    let mut buf = vec![0u8; 64];
    buf[8..10].copy_from_slice(&widthblock_off.to_le_bytes());
    buf[4..6].copy_from_slice(&infoblock_off.to_le_bytes());
    let info = infoblock_off as usize;
    buf[info + 4] = height;
    buf[info + 5] = width;
    buf
}

#[test]
fn shipped_defaults_and_null_noop() {
    let _g = lock();
    reset();
    assert!(font_ptr().is_null());
    assert!(width_block_ptr().is_null());
    assert_eq!(font_width(), 8);
    assert_eq!(font_height(), 8);
    let old = set_font(std::ptr::null());
    assert!(old.is_null());
    assert!(font_ptr().is_null());
    assert_eq!(font_width(), 8);
    assert_eq!(font_height(), 8);
}

#[test]
fn set_font_reads_offsets_and_returns_previous() {
    let _g = lock();
    reset();
    let mut font1 = make_font(16, 20, 12, 9);
    let p1 = font1.as_mut_ptr() as *mut c_void;
    let old = set_font(p1);
    assert!(old.is_null());
    assert_eq!(font_ptr(), p1);
    assert_eq!(width_block_ptr() as usize, p1 as usize + 16);
    assert_eq!(font_height(), 12);
    assert_eq!(font_width(), 9);

    // NULL leaves everything untouched and returns the current font.
    let old2 = set_font(std::ptr::null());
    assert_eq!(old2, p1);
    assert_eq!(font_ptr(), p1);
    assert_eq!(font_height(), 12);

    let mut font2 = make_font(8, 32, 20, 5);
    let p2 = font2.as_mut_ptr() as *mut c_void;
    let old3 = set_font(p2);
    assert_eq!(old3, p1);
    assert_eq!(font_ptr(), p2);
    assert_eq!(width_block_ptr() as usize, p2 as usize + 8);
    assert_eq!(font_height(), 20);
    assert_eq!(font_width(), 5);
}
