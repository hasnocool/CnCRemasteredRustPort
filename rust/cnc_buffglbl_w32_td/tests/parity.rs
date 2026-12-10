use cnc_buffglbl_w32_td::*;
use std::ffi::c_void;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
static mut FOCUS_CALLS: i32 = 0;
unsafe fn count_focus() {
    unsafe {
        FOCUS_CALLS += 1;
    }
}

#[test]
fn shipped_defaults() {
    let _g = lock();
    reset_all();
    assert_eq!(icon_cache_allowed(), 1);
    assert!(logic_page().is_null());
    assert!(focus_loss_function().is_none());
    assert!(blit_to_vvpc().is_none());
    assert!(scale_to_vvpc().is_none());
}

#[test]
fn setters_roundtrip_and_focus_calls() {
    let _g = lock();
    reset_all();
    unsafe {
        FOCUS_CALLS = 0;
    }
    set_icon_cache_allowed(0);
    assert_eq!(icon_cache_allowed(), 0);
    let dummy = 0x1234usize as *mut c_void;
    set_logic_page(dummy as *mut GraphicViewPortClass);
    assert_eq!(logic_page() as *mut c_void, dummy);
    set_focus_loss_function(Some(count_focus));
    unsafe {
        focus_loss_function().unwrap()();
    }
    assert_eq!(unsafe { FOCUS_CALLS }, 1);
    reset_all();
    assert_eq!(icon_cache_allowed(), 1);
    assert!(logic_page().is_null());
    assert!(focus_loss_function().is_none());
}
