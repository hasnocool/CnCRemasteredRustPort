use cnc_loadpal_w32_td::*;
use std::ffi::{c_char, CString};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::LazyLock<std::sync::Mutex<()>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn name_str(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { std::ffi::CStr::from_ptr(p) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn load_palette_calls_load_data_with_768() {
    let _g = lock();
    reset();
    assert_eq!(call_count(), 0);
    let mut dest = vec![0u8; 768];
    let ptr = dest.as_mut_ptr() as *mut std::ffi::c_void;
    let name = CString::new("test.pal").unwrap();
    load_palette(name.as_ptr() as *mut c_char, ptr);
    assert_eq!(call_count(), 1);
    assert_eq!(last_size(), 768);
    assert_eq!(last_ptr(), ptr);
    assert_eq!(name_str(last_name()), "test.pal");
}

#[test]
fn second_call_overwrites_recorder() {
    let _g = lock();
    reset();
    let mut a = vec![0u8; 16];
    let mut b = vec![0u8; 16];
    let pa = a.as_mut_ptr() as *mut std::ffi::c_void;
    let pb = b.as_mut_ptr() as *mut std::ffi::c_void;
    let n1 = CString::new("one.pal").unwrap();
    let n2 = CString::new("two.pal").unwrap();
    load_palette(n1.as_ptr() as *mut c_char, pa);
    load_palette(n2.as_ptr() as *mut c_char, pb);
    assert_eq!(call_count(), 2);
    assert_eq!(last_size(), 768);
    assert_eq!(last_ptr(), pb);
    assert_eq!(name_str(last_name()), "two.pal");
}
