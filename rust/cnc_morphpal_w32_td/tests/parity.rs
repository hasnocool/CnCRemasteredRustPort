use cnc_morphpal_w32_td::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

static CB_COUNT: AtomicUsize = AtomicUsize::new(0);
unsafe extern "C" fn bump() {
    CB_COUNT.fetch_add(1, Ordering::SeqCst);
}

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::LazyLock<std::sync::Mutex<()>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn make_src() -> Vec<u8> {
    (0..768).map(|i| ((i * 7 + 100) % 256) as u8).collect()
}
fn make_dst() -> Vec<u8> {
    (0..768).map(|i| ((i * 13 + 200) % 256) as u8).collect()
}

#[test]
fn morph_ends_on_destination_low6_and_callbacks_each_step_but_last() {
    let _g = lock();
    reset();
    CB_COUNT.store(0, Ordering::SeqCst);
    let src = make_src();
    let dst = make_dst();
    let src_before = src.clone();
    morph_palette(
        src.as_ptr() as *mut c_void,
        dst.as_ptr() as *mut c_void,
        10,
        Some(bump),
    );
    let calls = set_palette_count();
    assert!(calls >= 2, "expected several morph steps, got {calls}");
    // Callback fires after every non-final step; the final step breaks first.
    assert_eq!(CB_COUNT.load(Ordering::SeqCst) as i32, calls - 1);
    assert!(!cb_ptr().is_null());
    for (i, &byte) in dst.iter().enumerate() {
        assert_eq!(palette_byte(i as i32), byte & 63, "byte {i}");
    }
    assert_eq!(src, src_before);
}

#[test]
fn zero_delay_sets_destination_once_without_callback() {
    let _g = lock();
    reset();
    CB_COUNT.store(0, Ordering::SeqCst);
    let src = make_src();
    let dst = make_dst();
    morph_palette(
        src.as_ptr() as *mut c_void,
        dst.as_ptr() as *mut c_void,
        0,
        Some(bump),
    );
    assert_eq!(set_palette_count(), 1);
    assert_eq!(CB_COUNT.load(Ordering::SeqCst), 0);
    for (i, &byte) in dst.iter().enumerate() {
        assert_eq!(palette_byte(i as i32), byte & 63, "byte {i}");
    }
}

#[test]
fn null_callback_still_morphs() {
    let _g = lock();
    reset();
    let src = make_src();
    let dst = make_dst();
    morph_palette(
        src.as_ptr() as *mut c_void,
        dst.as_ptr() as *mut c_void,
        3,
        None,
    );
    assert!(set_palette_count() >= 1);
    assert!(cb_ptr().is_null());
    for (i, &byte) in dst.iter().enumerate() {
        assert_eq!(palette_byte(i as i32), byte & 63, "byte {i}");
    }
}
