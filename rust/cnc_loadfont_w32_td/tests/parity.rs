use cnc_loadfont_w32_td::*;
use std::ffi::{c_void, CString};
use std::path::{Path, PathBuf};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "cnc_loadfont_w32_td_{}{}",
        std::process::id(),
        name
    ))
}
fn cstr(p: &Path) -> CString {
    CString::new(p.to_str().unwrap()).unwrap()
}
fn font_file(size: u16, byte2: u8, byte3: u8, total: usize) -> Vec<u8> {
    let mut v = vec![0xABu8; total];
    v[0..2].copy_from_slice(&size.to_le_bytes());
    if total > 2 {
        v[2] = byte2;
    }
    if total > 3 {
        v[3] = byte3;
    }
    v
}
extern "C" {
    fn free(p: *mut c_void);
}

#[test]
fn shipped_defaults_and_reset() {
    let _g = lock();
    reset();
    assert_eq!(font_x_spacing(), 0);
    assert_eq!(font_y_spacing(), 0);
    assert!(font_ptr().is_null());
    assert_eq!(font_width(), 8);
    assert_eq!(font_height(), 8);
    assert!(width_block_ptr().is_null());
    set_font_x_spacing(3);
    set_font_y_spacing(4);
    set_font_width(12);
    set_font_height(9);
    reset();
    assert_eq!(font_x_spacing(), 0);
    assert_eq!(font_y_spacing(), 0);
    assert_eq!(font_width(), 8);
    assert_eq!(font_height(), 8);
}

#[test]
fn valid_font_loads_verbatim() {
    let _g = lock();
    reset();
    let path = tmp("valid.font");
    let data = font_file(16, 0, 5, 16);
    std::fs::write(&path, &data).unwrap();
    let p = load_font(cstr(&path).as_ptr());
    assert!(!p.is_null());
    let bytes = unsafe { std::slice::from_raw_parts(p as *const u8, 16) };
    assert_eq!(bytes, data.as_slice());
    assert_eq!(open_calls(), 1);
    assert_eq!(close_calls(), 1);
    assert_eq!(alloc_calls(), 1);
    assert_eq!(last_alloc_size(), 16);
    unsafe { free(p) };
    let _ = std::fs::remove_file(&path);
}

#[test]
fn invalid_font_returns_null_after_close() {
    let _g = lock();
    reset();
    let path = tmp("invalid.font");
    std::fs::write(&path, font_file(16, 0, 4, 16)).unwrap();
    let p = load_font(cstr(&path).as_ptr());
    assert!(p.is_null());
    assert_eq!(open_calls(), 1);
    assert_eq!(close_calls(), 1);
    assert_eq!(alloc_calls(), 1);
    let _ = std::fs::remove_file(&path);
    // Compressed marker (byte2 != 0) is also invalid.
    reset();
    let path2 = tmp("compressed.font");
    std::fs::write(&path2, font_file(16, 1, 5, 16)).unwrap();
    assert!(load_font(cstr(&path2).as_ptr()).is_null());
    assert_eq!(close_calls(), 1);
    let _ = std::fs::remove_file(&path2);
}

#[test]
fn short_file_returns_null_without_close() {
    let _g = lock();
    reset();
    let path = tmp("short.font");
    std::fs::write(&path, [7u8]).unwrap();
    assert!(load_font(cstr(&path).as_ptr()).is_null());
    assert_eq!(open_calls(), 1);
    assert_eq!(close_calls(), 0);
    assert_eq!(alloc_calls(), 0);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn missing_file_returns_errno_as_pointer() {
    let _g = lock();
    reset();
    let path = tmp("missing.font");
    let _ = std::fs::remove_file(&path);
    let p = load_font(cstr(&path).as_ptr());
    assert!(!p.is_null());
    assert_eq!(p as usize, 2);
    assert_eq!(open_calls(), 1);
    assert_eq!(close_calls(), 0);
    assert_eq!(alloc_calls(), 0);
}
