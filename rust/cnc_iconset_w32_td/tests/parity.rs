use cnc_iconset_w32_td::*;
use std::ffi::{c_char, c_void, CString};
use std::path::PathBuf;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "cnc_iconset_w32_td_{}_{}",
        std::process::id(),
        name
    ))
}
fn cstr(p: &PathBuf) -> CString {
    CString::new(p.to_str().unwrap()).unwrap()
}
fn be32(v: u32) -> [u8; 4] {
    v.to_be_bytes()
}

// Host-width fixture: Load_Icon_Set reads the file type with
// Read_File(&id, sizeof(long)) -- 4 bytes on the shipped 32-bit target,
// 8 here -- so the type field is padded to 8 bytes, and a 4-byte pad
// chunk at offset 12 keeps the shipped first-iteration seek-to-12 chunk
// chain landing on SINF at offset 24. Layout:
// FORM | BE32 total-8 | "ICON\0\0\0\0" | BE32(4) | "SINF"(pad data) |
// "SINF" BE32(4) sinf | "SSET" BE32(96) pattern | "TRNS" BE32(4) trans |
// optional "MAP " BE32(5) map pad.
fn iconset_file(with_map: bool) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"FORM");
    b.extend_from_slice(&be32(0));
    b.extend_from_slice(b"ICON\0\0\0\0");
    b.extend_from_slice(&be32(4));
    b.extend_from_slice(b"SINF");
    b.extend_from_slice(b"SINF");
    b.extend_from_slice(&be32(4));
    b.extend_from_slice(&[2, 3, 0, 1]);
    b.extend_from_slice(b"SSET");
    b.extend_from_slice(&be32(96));
    b.extend((0..96).map(|i| (i % 251) as u8));
    b.extend_from_slice(b"TRNS");
    b.extend_from_slice(&be32(4));
    b.extend_from_slice(&[1, 0, 1, 0]);
    if with_map {
        b.extend_from_slice(b"MAP ");
        b.extend_from_slice(&be32(5));
        b.extend_from_slice(&[10, 20, 30, 40, 50]);
        b.push(0);
    }
    let total = b.len() as u32;
    b[4..8].copy_from_slice(&be32(total - 8));
    b
}
fn hdr() -> usize {
    std::mem::size_of::<IControl_Type>()
}

#[test]
fn load_alloc_with_map_populates_header_and_data() {
    let _g = lock();
    recorder_reset();
    let path = tmp("withmap.iff");
    std::fs::write(&path, iconset_file(true)).unwrap();
    let base = load_icon_set(cstr(&path).as_ptr(), std::ptr::null_mut(), 0);
    assert!(!base.is_null());
    let h = hdr();
    assert_eq!(misc(), (h + 96 + 4 + 5) as i32);
    assert_eq!(icon_set_width(base), 16);
    assert_eq!(icon_set_height(base), 24);
    assert_eq!(icon_set_size(base), (h + 96 + 4 + 5) as i64);
    // mapsize (5) overrides the SSET-derived count (96/48=2).
    assert_eq!(icon_set_count(base), 5);
    let bytes = unsafe { std::slice::from_raw_parts(base as *const u8, h + 96 + 5 + 4) };
    for i in 0..96 {
        assert_eq!(bytes[h + i], (i % 251) as u8, "icon byte {i}");
    }
    assert_eq!(&bytes[h + 96..h + 96 + 5], &[10, 20, 30, 40, 50]);
    assert_eq!(&bytes[h + 96 + 5..h + 96 + 5 + 4], &[1, 0, 1, 0]);
    // Trans getter is a plain offset add.
    assert_eq!(icon_set_trans(base) as usize - base as usize, h + 96 + 5);
    // Icondata/Map getters double-add the absolute base (shipped quirk):
    // Icons field stores (long)base + sizeof, getter adds base again.
    assert_eq!(
        icon_set_icondata(base) as usize - base as usize,
        base as usize + h
    );
    assert_eq!(
        icon_set_map(base) as usize - base as usize,
        base as usize + h + 96
    );
    free_icon_set(base);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn load_alloc_without_map_count_from_bytespericon() {
    let _g = lock();
    recorder_reset();
    let path = tmp("nomap.iff");
    std::fs::write(&path, iconset_file(false)).unwrap();
    let base = load_icon_set(cstr(&path).as_ptr(), std::ptr::null_mut(), 0);
    assert!(!base.is_null());
    let h = hdr();
    assert_eq!(icon_set_count(base), 2);
    assert_eq!(icon_set_size(base), (h + 96 + 4) as i64);
    assert_eq!(icon_set_trans(base) as usize - base as usize, h + 96);
    free_icon_set(base);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn load_into_user_buffer_marks_not_allocated() {
    let _g = lock();
    recorder_reset();
    let path = tmp("user.iff");
    std::fs::write(&path, iconset_file(true)).unwrap();
    let mut user = vec![0u8; 4096];
    let base = load_icon_set(cstr(&path).as_ptr(), user.as_mut_ptr() as *mut c_void, 4096);
    assert_eq!(base, user.as_mut_ptr() as *mut c_void);
    let h = hdr();
    let ctl = unsafe { &*(base as *const IControl_Type) };
    assert_eq!(ctl.Allocated, 0);
    assert_eq!(ctl.Width, 16);
    assert_eq!(ctl.Height, 24);
    assert_eq!(ctl.Count, 5);
    // Size field keeps the caller's buffsize; the later limit only
    // shrinks the local variable, not idata->Size (shipped quirk).
    assert_eq!(icon_set_size(base), 4096);
    // Free is a no-op for user buffers: contents survive.
    free_icon_set(base);
    assert_eq!(user[h], 0);
    assert_eq!(user[h + 1], 1);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn load_too_small_user_buffer_returns_null() {
    let _g = lock();
    recorder_reset();
    let path = tmp("small.iff");
    std::fs::write(&path, iconset_file(true)).unwrap();
    let mut user = vec![0u8; 100];
    assert!(load_icon_set(cstr(&path).as_ptr(), user.as_mut_ptr() as *mut c_void, 100).is_null());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn load_missing_and_wrong_type_return_null() {
    let _g = lock();
    recorder_reset();
    let missing = tmp("missing.iff");
    let _ = std::fs::remove_file(&missing);
    assert!(load_icon_set(cstr(&missing).as_ptr(), std::ptr::null_mut(), 0).is_null());

    let path = tmp("wrong.iff");
    let mut b = iconset_file(true);
    b[8] = b'X';
    std::fs::write(&path, &b).unwrap();
    assert!(load_icon_set(cstr(&path).as_ptr(), std::ptr::null_mut(), 0).is_null());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn getters_on_null() {
    let _g = lock();
    recorder_reset();
    assert_eq!(icon_set_size(std::ptr::null()), 0);
    assert_eq!(icon_set_width(std::ptr::null()), 0);
    assert_eq!(icon_set_height(std::ptr::null()), 0);
    assert!(icon_set_icondata(std::ptr::null()).is_null());
    assert!(icon_set_map(std::ptr::null()).is_null());
    assert!(icon_set_trans(std::ptr::null()).is_null());
    free_icon_set(std::ptr::null());
}
