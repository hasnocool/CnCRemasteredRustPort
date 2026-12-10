use cnc_ddraw_w32_td::*;
use std::ffi::{c_char, CStr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::MutexGuard;

fn lock() -> MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn setup() {
    reset_state();
}
fn mb_text() -> String {
    let mut buf = [0 as c_char; 512];
    recorder_message_box_text(buf.as_mut_ptr(), 512);
    unsafe { CStr::from_ptr(buf.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}
fn mb_caption() -> String {
    let mut buf = [0 as c_char; 128];
    recorder_message_box_caption(buf.as_mut_ptr(), 128);
    unsafe { CStr::from_ptr(buf.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}
static LOSS_CALLS: AtomicUsize = AtomicUsize::new(0);
static RESTORE_CALLS: AtomicUsize = AtomicUsize::new(0);
unsafe fn on_loss() {
    LOSS_CALLS.fetch_add(1, Ordering::SeqCst);
}
unsafe fn on_restore() {
    RESTORE_CALLS.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn process_ok_silent_and_shown() {
    let _g = lock();
    setup();
    process_dd_result(DD_OK, 0);
    assert_eq!(recorder_message_box_calls(), 0);
    process_dd_result(DD_OK, 1);
    assert_eq!(recorder_message_box_calls(), 1);
    assert_eq!(mb_text(), "Direct Draw request went ok.");
    assert_eq!(mb_caption(), "Note");
    assert_eq!(recorder_message_box_type(), 48);
}

#[test]
fn process_named_codes() {
    let _g = lock();
    setup();
    process_dd_result(DDERR_GENERIC, 0);
    assert_eq!(mb_text(), "Generic failure.");
    process_dd_result(make_ddhr(5), 0);
    assert_eq!(mb_text(), "This object is already initialized ");
    process_dd_result(make_ddhr(100), 0);
    assert_eq!(
        mb_text(),
        "One or more of the caps bits passed to the callback are incorrect."
    );
    assert_eq!(recorder_message_box_calls(), 3);
}

#[test]
fn process_unknown_code() {
    let _g = lock();
    setup();
    process_dd_result(0x1234, 0);
    assert_eq!(mb_text(), "Unrecognised Direct Draw result code: 4660");
    process_dd_result(0x1_0000, 0);
    assert_eq!(mb_text(), "Unrecognised Direct Draw result code: 0");
}

#[test]
fn set_video_mode_always_true() {
    let _g = lock();
    setup();
    assert_eq!(set_video_mode(std::ptr::null_mut(), 320, 200, 8), 1);
    assert_eq!(set_video_mode(std::ptr::null_mut(), 800, 600, 16), 1);
    assert_eq!(recorder_message_box_calls(), 0);
    assert!(direct_draw_object().is_null());
}

#[test]
fn caps_and_free_memory() {
    let _g = lock();
    setup();
    assert_eq!(get_video_hardware_capabilities(), 0);
    assert_eq!(get_free_video_memory(), 0);
    assert_eq!(recorder_get_caps_calls(), 0);
    set_direct_draw_object(recorder_dd());
    recorder_set_caps(
        0x40 | 0x80 | 0x10000 | 0x0800_0000 | 0x0400_0000 | 0x0200_0000,
        777,
    );
    assert_eq!(get_video_hardware_capabilities(), 63);
    assert_eq!(get_free_video_memory(), 777);
    assert_eq!(recorder_get_caps_calls(), 2);
    recorder_set_get_caps_result(E_FAIL);
    assert_eq!(get_video_hardware_capabilities(), 0);
    assert_eq!(get_free_video_memory(), 0);
}

#[test]
fn reset_video_mode_paths() {
    let _g = lock();
    setup();
    reset_video_mode();
    assert_eq!(recorder_restore_display_mode_calls(), 0);
    set_direct_draw_object(recorder_dd());
    reset_video_mode();
    assert_eq!(recorder_restore_display_mode_calls(), 1);
    assert_eq!(recorder_release_calls(), 1);
    assert!(direct_draw_object().is_null());
}

#[test]
fn wait_vert_blank_paths() {
    let _g = lock();
    setup();
    wait_vert_blank();
    assert_eq!(recorder_wait_calls(), 0);
    set_direct_draw_object(recorder_dd());
    recorder_set_screen_width(320);
    wait_vert_blank();
    assert_eq!(recorder_wait_calls(), 0);
    recorder_set_screen_width(640);
    recorder_set_wait_result(E_NOTIMPL);
    wait_vert_blank();
    assert_eq!(recorder_wait_calls(), 1);
    assert_eq!(recorder_wait_flags(), 1);
    assert_eq!(can_vblank_sync(), 0);
    // Second call: sync now off, no further wait.
    wait_vert_blank();
    assert_eq!(recorder_wait_calls(), 1);
    setup();
    set_direct_draw_object(recorder_dd());
    recorder_set_wait_result(DD_OK);
    wait_vert_blank();
    assert_eq!(recorder_wait_calls(), 1);
    assert_eq!(can_vblank_sync(), 1);
}

#[test]
fn set_dd_palette_paths() {
    let _g = lock();
    setup();
    let mut pal = [0u8; 768];
    pal[0] = 10;
    pal[1] = 20;
    pal[2] = 30;
    pal[765] = 63;
    pal[766] = 64;
    pal[767] = 255;
    set_dd_palette(std::ptr::null_mut());
    set_dd_palette(pal.as_mut_ptr() as *mut std::ffi::c_void);
    assert_eq!(recorder_set_entries_calls(), 0);
    set_direct_draw_object(recorder_dd());
    set_dd_palette(pal.as_mut_ptr() as *mut std::ffi::c_void);
    assert_eq!(recorder_set_entries_calls(), 0);
    let surf = recorder_new_surface();
    let pptr = recorder_new_palette();
    set_palette_surface(surf);
    set_palette_ptr(pptr);
    set_dd_palette(pal.as_mut_ptr() as *mut std::ffi::c_void);
    assert_eq!(recorder_set_palette_calls(), 1);
    assert_eq!(recorder_set_entries_calls(), 1);
    assert_eq!(first_palette_set(), 1);
    let e = palette_entries();
    assert_eq!((e[0].peRed, e[0].peGreen, e[0].peBlue), (40, 80, 120));
    assert_eq!((e[255].peRed, e[255].peGreen, e[255].peBlue), (252, 0, 252));
    let mut last = [PALETTEENTRY::default(); 256];
    recorder_set_entries_last(last.as_mut_ptr());
    assert_eq!(
        (last[0].peRed, last[0].peGreen, last[0].peBlue),
        (40, 80, 120)
    );
    set_dd_palette(pal.as_mut_ptr() as *mut std::ffi::c_void);
    assert_eq!(recorder_set_palette_calls(), 1);
    assert_eq!(recorder_set_entries_calls(), 2);
}

#[test]
fn wait_blit_paths() {
    let _g = lock();
    setup();
    let surf = recorder_new_surface();
    set_palette_surface(surf);
    recorder_set_blt_busy(2);
    wait_blit();
    assert_eq!(recorder_blt_status_calls(), 3);
    setup();
    set_palette_surface(surf);
    recorder_set_blt_busy(1);
    recorder_set_blt_lost(1);
    wait_blit();
    assert_eq!(recorder_blt_status_calls(), 2);
}

#[test]
fn overlapped_paths() {
    let _g = lock();
    setup();
    recorder_set_blit_smear(0);
    check_overlapped_blit_capability();
    assert_eq!(overlapped_video_blits(), 1);
    recorder_set_blit_smear(1);
    check_overlapped_blit_capability();
    assert_eq!(overlapped_video_blits(), 0);
}

#[test]
fn monitor_list_paths() {
    let _g = lock();
    setup();
    let a = recorder_new_surface();
    let b = recorder_new_surface();
    // Shipped quirk: NULL matches any empty slot.
    assert_eq!(monitor_got(std::ptr::null_mut()), 1);
    monitor_add(std::ptr::null_mut());
    assert_eq!(monitor_count(), 0);
    monitor_add(a);
    monitor_add(a);
    monitor_add(b);
    assert_eq!(monitor_count(), 2);
    assert_eq!(monitor_slot(0), a);
    assert_eq!(monitor_slot(1), b);
    assert_eq!(monitor_got(a), 1);
    monitor_remove(a);
    assert_eq!(monitor_count(), 1);
    assert!(monitor_slot(0).is_null());
    assert_eq!(monitor_slot(1), b);
    monitor_release();
    assert_eq!(monitor_count(), 0);
    assert_eq!(recorder_release_calls(), 1);
}

#[test]
fn monitor_restore_paths() {
    let _g = lock();
    setup();
    LOSS_CALLS.store(0, Ordering::SeqCst);
    RESTORE_CALLS.store(0, Ordering::SeqCst);
    set_focus_loss_fn(Some(on_loss));
    set_focus_restore_fn(Some(on_restore));
    let a = recorder_new_surface();
    monitor_add(a);
    monitor_restore();
    assert_eq!(monitor_restored(), 0);
    assert_eq!(RESTORE_CALLS.load(Ordering::SeqCst), 0);
    monitor_set_focus(1);
    assert_eq!(monitor_in_focus(), 1);
    recorder_set_restore_result(DDERR_GENERIC);
    monitor_restore();
    assert_eq!(LOSS_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(monitor_restored(), 0);
    recorder_set_restore_result(DD_OK);
    monitor_restore();
    assert_eq!(RESTORE_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(monitor_restored(), 1);
}
