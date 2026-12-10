use cnc_palette_w32_td::*;
use std::ffi::c_void;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
static mut CB_CALLS: i64 = 0;
unsafe fn count_cb() {
    unsafe {
        CB_CALLS += 1;
    }
}

#[test]
fn set_palette_copies_into_current_and_recorder() {
    let _g = lock();
    recorder_reset();
    let mut pal = vec![0u8; 768];
    for (i, v) in pal.iter_mut().enumerate() {
        *v = (i % 251) as u8;
    }
    set_palette(pal.as_mut_ptr() as *mut c_void);
    assert_eq!(recorder_rec_count(), 1);
    for i in (0..768).step_by(37) {
        assert_eq!(recorder_current_byte(i as i32), pal[i]);
        assert_eq!(recorder_rec_byte(i as i32), pal[i]);
    }
}

#[test]
fn set_palette_color_writes_rgb_at_color_times_three() {
    let _g = lock();
    recorder_reset();
    let mut pal = vec![9u8; 768];
    let rgb = [10u8, 20, 30];
    set_palette_color(
        pal.as_mut_ptr() as *mut c_void,
        5,
        rgb.as_ptr() as *mut c_void,
    );
    assert_eq!(&pal[15..18], &[10, 20, 30]);
    assert_eq!(recorder_current_byte(15), 10);
    assert_eq!(recorder_current_byte(17), 30);
    assert_eq!(recorder_rec_count(), 1);
    // NULL palette is a no-op.
    set_palette_color(std::ptr::null_mut(), 5, rgb.as_ptr() as *mut c_void);
    assert_eq!(recorder_rec_count(), 1);
}

#[test]
fn fade_to_null_sets_cb_ptr_and_returns() {
    let _g = lock();
    recorder_reset();
    unsafe {
        CB_CALLS = 0;
    }
    fade_palette_to(std::ptr::null_mut(), 60, Some(count_cb));
    assert_eq!(
        cb_ptr().map(|f| f as usize),
        Some(count_cb as unsafe fn() as usize)
    );
    assert_eq!(unsafe { CB_CALLS }, 0);
    assert_eq!(recorder_rec_count(), 0);
}

#[test]
fn fade_to_current_palette_is_one_noop_iteration() {
    let _g = lock();
    recorder_reset();
    let target = vec![7u8; 768];
    for i in 0..768 {
        recorder_set_current_byte(i, 7);
    }
    unsafe {
        CB_CALLS = 0;
    }
    fade_palette_to(target.as_ptr() as *mut c_void, 60, Some(count_cb));
    // Bump_Palette reports no change on the first step: no Set_Palette,
    // exactly one unconditional callback.
    assert_eq!(recorder_rec_count(), 0);
    assert_eq!(unsafe { CB_CALLS }, 1);
    for i in (0..768).step_by(37) {
        assert_eq!(recorder_current_byte(i), 7);
    }
}

#[test]
fn fade_reaches_target_in_shipped_steps() {
    let _g = lock();
    recorder_reset(); // current all zero
    let target = vec![63u8; 768];
    unsafe {
        CB_CALLS = 0;
    }
    fade_palette_to(target.as_ptr() as *mut c_void, 60, Some(count_cb));
    // Determine_Bump_Rate: diff=63, ticks=(60<<8)/63=243 -> jump=2.
    // 63/2 needs 32 changing steps (Set_Palette_Range calls).
    assert_eq!(recorder_rec_count(), 32);
    for i in (0..768).step_by(37) {
        assert_eq!(recorder_current_byte(i), 63);
        assert_eq!(recorder_rec_byte(i), 63);
    }
    assert!(unsafe { CB_CALLS } >= 33);
    assert!(recorder_time_calls() > 1);
}
