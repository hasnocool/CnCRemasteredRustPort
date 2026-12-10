use cnc_delay_w32::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[test]
fn delay_zero_constructs_timer_and_never_polls() {
    let _g = lock();
    recorder_reset();
    delay(0);
    assert_eq!(recorder_ctor_count(), 1);
    // Start() inside the ctor polls Time() exactly once.
    assert_eq!(recorder_time_calls(), 1);
}

#[test]
fn delay_polls_time_until_tick_passes_count() {
    let _g = lock();
    recorder_reset();
    delay(3);
    assert_eq!(recorder_ctor_count(), 1);
    assert!(recorder_time_calls() > 1);
    assert!(recorder_tick() > 1000);
}

#[test]
fn delay_from_custom_tick_base_matches() {
    let _g = lock();
    recorder_reset();
    recorder_set_tick(5000);
    assert_eq!(recorder_tick(), 5000);
    delay(2);
    assert_eq!(recorder_ctor_count(), 1);
    assert!(recorder_tick() > 5000);
}
