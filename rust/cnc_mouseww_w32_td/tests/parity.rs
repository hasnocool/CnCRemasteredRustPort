use cnc_mouseww_w32_td::*;
use std::ffi::c_void;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn setup(
    maxw: i32,
    maxh: i32,
) -> (
    *mut GraphicBufferClass,
    *mut GraphicViewPortClass,
    *mut WWMouseClass,
) {
    recorder_reset();
    let gb = new_graphic_buffer();
    let vp = new_viewport(gb, 200, 200);
    let m = new_mouse(vp, maxw, maxh);
    // Shipped ctor never initializes TimerHandle; pin it for the dtor test.
    unsafe {
        (*m).TimerHandle = 0;
    }
    (gb, vp, m)
}
fn field(m: *mut WWMouseClass) -> &'static mut WWMouseClass {
    unsafe { &mut *m }
}

#[test]
fn point_win32_size() {
    assert_eq!(std::mem::size_of::<tagPOINT>(), 8);
    assert_eq!(
        std::mem::size_of::<tagPOINT>(),
        std::mem::size_of::<(i32, i32)>()
    );
}

#[test]
fn ctor_fields_and_global_mouse() {
    let _g = lock();
    let (_gb, _vp, m) = setup(24, 24);
    assert_eq!(mouse_ptr(), m);
    assert_eq!(field(m).MaxWidth, 24);
    assert_eq!(field(m).MaxHeight, 24);
    assert_eq!(field(m).State, 1);
    assert_eq!(field(m).MouseBuffX, -1);
    assert_eq!(field(m).MouseBuffY, -1);
    assert_eq!(field(m).MouseUpdate, 0);
    assert!(!field(m).MouseCursor.is_null());
    assert!(!field(m).MouseBuffer.is_null());
    assert!(!field(m).EraseBuffer.is_null());
    assert_eq!(recorder_begin_calls(), 1);
    assert_eq!(field(m).MouseCriticalSection.InitCount, 1);
    assert_eq!(get_mouse_state(), 1);
}

#[test]
fn hide_show_state_machine() {
    let _g = lock();
    let (_gb, _vp, m) = setup(8, 8);
    recorder_set_cursor_pos(10, 20);
    hide_mouse();
    assert_eq!(field(m).State, 2);
    assert_eq!(field(m).MouseUpdate, 0);
    show_mouse();
    assert_eq!(field(m).State, 1);
    show_mouse();
    assert_eq!(field(m).State, 0);
    show_mouse();
    assert_eq!(field(m).State, 0);
    mouse_hide(m);
    assert_eq!(field(m).State, 1);
    assert_eq!(get_mouse_state(), 1);
}

#[test]
fn set_cursor_returns_arg_unchanged_live_stub() {
    let _g = lock();
    let (_gb, _vp, m) = setup(8, 8);
    let fake = 0x1234usize as *mut c_void;
    assert_eq!(mouse_set_cursor(m, 3, 4, fake), fake);
    assert_eq!(set_mouse_cursor(5, 6, fake), fake);
    // Hotspots are ignored by the live stub body.
    assert_eq!(field(m).MouseXHot, 0);
    assert_eq!(field(m).MouseYHot, 0);
}

#[test]
fn conditional_hide_show_with_hotspot_adjustment() {
    let _g = lock();
    let (_gb, _vp, m) = setup(32, 32);
    field(m).CursorWidth = 10;
    field(m).CursorHeight = 8;
    field(m).MouseXHot = 2;
    field(m).MouseYHot = 3;
    field(m).MouseBuffX = 50;
    field(m).MouseBuffY = 50;
    // x1=20-(10-2)=12, y1=20-(8-3)=15, x2=30+2=32, y2=30+3=33.
    // MouseBuff (50,50) is outside, so no hide yet.
    conditional_hide_mouse(20, 20, 30, 30);
    assert_eq!(field(m).MouseCXLeft, 12);
    assert_eq!(field(m).MouseCYUpper, 15);
    assert_eq!(field(m).MouseCXRight, 32);
    assert_eq!(field(m).MouseCYLower, 33);
    assert_eq!(field(m).MCCount, 1);
    assert_eq!(field(m).MCFlags, 1); // CONDHIDE only
    assert_eq!(field(m).State, 1);
    // Move the recorded buffer position inside and hide again (expands).
    field(m).MouseBuffX = 20;
    field(m).MouseBuffY = 20;
    conditional_hide_mouse(0, 0, 5, 5);
    // x1 = 0-(10-2) -> clamped 0 via MAX(0,-8); region expands to include.
    assert_eq!(field(m).MouseCXLeft, 0);
    assert_eq!(field(m).MCFlags, 3); // CONDHIDE|CONDHIDDEN
    assert_eq!(field(m).State, 2);
    assert_eq!(field(m).MCCount, 2);
    conditional_show_mouse();
    assert_eq!(field(m).MCCount, 1);
    assert_eq!(field(m).State, 2);
    conditional_show_mouse();
    assert_eq!(field(m).MCCount, 0);
    assert_eq!(field(m).MCFlags, 0);
    assert_eq!(field(m).State, 1); // Show_Mouse inside
}

#[test]
fn cursor_pos_and_force_mouse() {
    let _g = lock();
    let (_gb, _vp, m) = setup(8, 8);
    recorder_set_cursor_pos(33, 44);
    assert_eq!(get_mouse_x(), 33);
    assert_eq!(get_mouse_y(), 44);
    let (mut x, mut y) = (0i32, 0i32);
    unsafe {
        WWMouseClass::Get_Mouse_XY(m, &mut x, &mut y);
    }
    assert_eq!((x, y), (33, 44));
    recorder_set_force_x(77);
    assert_eq!(get_mouse_x(), 77);
    recorder_set_force_y(88);
    assert_eq!(get_mouse_y(), 88);
    recorder_set_force_x(-1);
    recorder_set_force_y(-1);
    assert_eq!(get_mouse_x(), 33);
}

#[test]
fn block_unblock_critical_section_counts() {
    let _g = lock();
    let (gb, _vp, m) = setup(8, 8);
    let other = new_graphic_buffer();
    block_mouse(gb);
    assert_eq!(field(m).MouseCriticalSection.EnterCount, 1);
    unblock_mouse(gb);
    assert_eq!(field(m).MouseCriticalSection.LeaveCount, 1);
    block_mouse(other);
    unblock_mouse(other);
    assert_eq!(field(m).MouseCriticalSection.EnterCount, 1);
    assert_eq!(field(m).MouseCriticalSection.LeaveCount, 1);
}

#[test]
fn process_callback_and_dtor() {
    let _g = lock();
    let (_gb, _vp, m) = setup(8, 8);
    process_mouse_callback(0, 0, 0, 0, 0);
    assert_eq!(in_timer_callback_value(m), 0);
    let before_update = field(m).MouseUpdate;
    destroy_mouse(m);
    assert_eq!(field(m).MouseUpdate, before_update + 1);
    assert_eq!(field(m).MouseCriticalSection.DeleteCount, 1);
    assert_eq!(recorder_end_calls(), 1);
    assert_eq!(recorder_kill_calls(), 0); // TimerHandle pinned 0 in setup
}
fn in_timer_callback_value(_m: *mut WWMouseClass) -> i32 {
    unsafe { *in_mouse_callback_33_get() }
}
