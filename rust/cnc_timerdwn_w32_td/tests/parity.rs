use cnc_timerdwn_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[test]
fn countdown_not_started_returns_delay_time() {
    let _g = lock();
    recorder_reset();
    // Set(100, FALSE): DelayTime=100, base Accumulated=0, no tick consumed.
    let c = new_countdown_set(0, 100, 0);
    assert_eq!(countdown_time(c), 100);
    // Default ctor (on=FALSE): DelayTime=0.
    let d = new_countdown(0, 0);
    assert_eq!(countdown_time(d), 0);
    // Set with start=FALSE returns the full delay.
    assert_eq!(countdown_set(c, 50, 0), 50);
    assert_eq!(countdown_time(c), 50);
}

#[test]
fn countdown_started_counts_down_clamped_at_zero() {
    let _g = lock();
    recorder_reset();
    // Stub tick advances by one per Get_Ticks call (see timerdwnstub.cpp):
    // Set(10, TRUE) consumes ticks 1000..1002 in Reset+Time, returns 10-2.
    let c = new_countdown_set(0, 10, 1);
    assert_eq!(countdown_time(c), 7);
    // Default ctor with on=TRUE starts with DelayTime=0, clamped at 0.
    let d = new_countdown(0, 1);
    assert_eq!(countdown_time(d), 0);
}
