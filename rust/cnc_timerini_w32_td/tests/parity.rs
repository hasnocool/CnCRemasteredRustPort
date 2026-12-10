use cnc_timerini_w32_td::*;
use std::ffi::{c_char, CStr};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn debug_string() -> String {
    let mut buf = vec![0u8; 256];
    recorder_debug_string(buf.as_mut_ptr() as *mut c_char, 256);
    unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char) }
        .to_str()
        .unwrap()
        .to_owned()
}

#[test]
fn ctor_success_full_path_and_dtor() {
    let _g = lock();
    recorder_reset();
    let w = new_wintimer(60, 0);
    assert_eq!(recorder_begin_calls(), 1);
    assert_eq!(recorder_begin_period(), 16); // 1000/60
    assert_eq!(recorder_set_calls(), 1);
    assert_eq!(recorder_set_delay(), 16);
    assert_eq!(recorder_set_resolution(), 1);
    assert_eq!(recorder_set_event(), 0x101); // TIME_PERIODIC | TIME_KILL_SYNCHRONOUS
    assert_eq!(timer_system_on(), 1);
    assert_eq!(windows_timer(), w);
    assert_eq!(recorder_start_calls(), 1);
    // TD ctor leaves SysTicks/UserTicks untouched; new_wintimer zero-allocates.
    assert_eq!(wintimer_sys_ticks(w), 0);
    assert_eq!(wintimer_user_ticks(w), 0);
    wintimer_update(w);
    wintimer_update(w);
    wintimer_update(w);
    assert_eq!(wintimer_sys_ticks(w), 3);
    assert_eq!(wintimer_user_ticks(w), 3);
    timer_callback(0, 0, 0, 0, 0);
    assert_eq!(wintimer_sys_ticks(w), 4);
    assert_eq!(in_timer_callback(), 0);
    destroy_wintimer(w);
    assert_eq!(recorder_kill_calls(), 1);
    assert_eq!(recorder_kill_id(), 42);
    assert_eq!(timer_system_on(), 0);
    assert_eq!(recorder_end_calls(), 1);
    assert_eq!(recorder_end_period(), 16);
}

#[test]
fn ctor_partial_skips_windows_timer_and_start() {
    let _g = lock();
    recorder_reset();
    let w = new_wintimer(100, 1);
    assert_eq!(recorder_begin_period(), 10);
    assert_eq!(recorder_set_delay(), 10);
    assert_eq!(timer_system_on(), 1);
    assert!(windows_timer().is_null());
    assert_eq!(recorder_start_calls(), 0);
    destroy_wintimer(w);
    assert_eq!(recorder_end_period(), 10);
}

#[test]
fn ctor_failure_reports_via_debug_string() {
    let _g = lock();
    recorder_reset();
    recorder_set_next_timer_id(0);
    recorder_set_last_error(123);
    let w = new_wintimer(60, 0);
    assert_eq!(timer_system_on(), 0);
    assert!(windows_timer().is_null());
    assert_eq!(recorder_start_calls(), 0);
    assert_eq!(
        debug_string(),
        "Error - timer system failed to start. Error code 123\n"
    );
    // TimerHandle is 0: destroy skips timeKillEvent but still ends period.
    destroy_wintimer(w);
    assert_eq!(recorder_kill_calls(), 0);
    assert_eq!(recorder_end_calls(), 1);
}
