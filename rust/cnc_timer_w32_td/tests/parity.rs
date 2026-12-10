use cnc_timer_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[test]
fn system_timer_accumulates_between_tick_settings() {
    let _g = lock();
    recorder_reset(); // sys tick 1000, system on
    let t = new_timer(0, 1); // BT_SYSTEM, on: Started = 1000+1, Time() = 0
    assert_eq!(timer_time(t), 0);
    recorder_set_sys_tick(1010);
    assert_eq!(timer_time(t), 10);
    recorder_set_sys_tick(1025);
    assert_eq!(timer_stop(t), 25);
    // Stopped: Time() frozen.
    recorder_set_sys_tick(2000);
    assert_eq!(timer_time(t), 25);
    // Start resumes from accumulated.
    assert_eq!(timer_start(t), 25);
    recorder_set_sys_tick(2005);
    assert_eq!(timer_time(t), 30);
}

#[test]
fn user_timer_uses_user_tick() {
    let _g = lock();
    recorder_reset();
    let t = new_timer(1, 1); // BT_USER, on at user tick 500
    assert_eq!(timer_time(t), 0);
    recorder_set_user_tick(560);
    assert_eq!(timer_time(t), 60);
    // System tick movement does not affect a user timer.
    recorder_set_sys_tick(9999);
    assert_eq!(timer_time(t), 60);
}

#[test]
fn set_and_reset_semantics() {
    let _g = lock();
    recorder_reset();
    let t = new_timer(0, 0);
    assert_eq!(timer_set(t, 42, 0), 42);
    assert_eq!(timer_time(t), 42);
    assert_eq!(timer_reset(t, 0), 0);
    assert_eq!(timer_time(t), 0);
}

#[test]
fn system_off_and_no_windows_timer_freeze_time() {
    let _g = lock();
    recorder_reset();
    recorder_set_system_on(0);
    let t = new_timer(0, 1); // on ignored: TimerSystemOn is off
    recorder_set_sys_tick(5000);
    assert_eq!(timer_time(t), 0);

    recorder_reset();
    recorder_set_windows_timer_null(1);
    let u = new_timer(0, 1); // Start: Get_Ticks() = 0 (no WindowsTimer)
    recorder_set_sys_tick(5000);
    // Started = 0+1, then Time(): ticks=0, Accumulated += 0-(1-1) = 0.
    assert_eq!(timer_time(u), 0);
    recorder_set_windows_timer_null(0);
}
