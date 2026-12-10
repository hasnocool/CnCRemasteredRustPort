use cnc_drawrect_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[test]
fn draw_rect_emits_four_edges_between_lock_unlock() {
    let _g = lock();
    recorder_reset();
    let vp = new_viewport();
    draw_rect(vp, 1, 2, 5, 9, 7);
    assert_eq!(recorder_lock_count(), 1);
    assert_eq!(recorder_unlock_count(), 1);
    assert_eq!(recorder_line_count(), 4);
    assert_eq!(recorder_line_get(0), (1, 2, 5, 2, 7));
    assert_eq!(recorder_line_get(1), (1, 9, 5, 9, 7));
    assert_eq!(recorder_line_get(2), (1, 2, 1, 9, 7));
    assert_eq!(recorder_line_get(3), (5, 2, 5, 9, 7));
}

#[test]
fn draw_rect_accumulates_until_reset() {
    let _g = lock();
    recorder_reset();
    let vp = new_viewport();
    draw_rect(vp, 0, 0, 3, 3, 1);
    draw_rect(vp, 10, 20, 30, 40, 2);
    assert_eq!(recorder_line_count(), 8);
    assert_eq!(recorder_line_get(4), (10, 20, 30, 20, 2));
    recorder_reset();
    assert_eq!(recorder_line_count(), 0);
    assert_eq!(recorder_lock_count(), 0);
}
