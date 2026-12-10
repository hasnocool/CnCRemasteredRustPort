//! `TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP` -- `WWMouseClass`, translated. The
//! heavy rendering paths are #if(0) in the shipped unit and stay excluded;
//! the live surface is the state machine (hide/show/conditional hide),
//! cursor position queries and the recorder stubs (cursor pos, critical
//! sections, mmsystem timers) in mousewwstub.cpp / generated stub TU.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
pub use cnc_support::postfix;
#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::c_void;

pub fn new_graphic_buffer() -> *mut GraphicBufferClass {
    Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicBufferClass>()
    }))
}
pub fn new_viewport(
    gbuf: *mut GraphicBufferClass,
    width: i32,
    height: i32,
) -> *mut GraphicViewPortClass {
    let p = Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicViewPortClass>()
    }));
    unsafe {
        GraphicViewPortClass::construct_1(p, gbuf, width, height);
    }
    p
}
pub fn new_mouse(scr: *mut GraphicViewPortClass, maxw: i32, maxh: i32) -> *mut WWMouseClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<WWMouseClass>() }));
    unsafe {
        WWMouseClass::construct(p, scr, maxw, maxh);
    }
    p
}
pub fn destroy_mouse(this: *mut WWMouseClass) {
    unsafe {
        WWMouseClass::destroy_mouse(this);
    }
}
pub fn mouse_ptr() -> *mut WWMouseClass {
    unsafe { *generated::_Mouse_29_get() }
}
pub fn hide_mouse() {
    unsafe {
        generated::Hide_Mouse();
    }
}
pub fn show_mouse() {
    unsafe {
        generated::Show_Mouse();
    }
}
pub fn conditional_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    unsafe {
        generated::Conditional_Hide_Mouse(x1, y1, x2, y2);
    }
}
pub fn conditional_show_mouse() {
    unsafe {
        generated::Conditional_Show_Mouse();
    }
}
pub fn get_mouse_state() -> i32 {
    unsafe { generated::Get_Mouse_State() }
}
pub fn set_mouse_cursor(hotx: i32, hoty: i32, cursor: *mut c_void) -> *mut c_void {
    unsafe { generated::Set_Mouse_Cursor(hotx, hoty, cursor) }
}
pub fn get_mouse_x() -> i32 {
    unsafe { generated::Get_Mouse_X() }
}
pub fn get_mouse_y() -> i32 {
    unsafe { generated::Get_Mouse_Y() }
}
pub fn process_mouse_callback(event_id: u32, res1: u32, user: u32, res2: u32, res3: u32) {
    unsafe {
        generated::Process_Mouse(event_id, res1, user, res2, res3);
    }
}
pub fn block_mouse(buffer: *mut GraphicBufferClass) {
    unsafe {
        generated::Block_Mouse(buffer);
    }
}
pub fn unblock_mouse(buffer: *mut GraphicBufferClass) {
    unsafe {
        generated::Unblock_Mouse(buffer);
    }
}
pub fn mouse_hide(this: *mut WWMouseClass) {
    unsafe {
        WWMouseClass::Hide_Mouse(this);
    }
}
pub fn mouse_show(this: *mut WWMouseClass) {
    unsafe {
        WWMouseClass::Show_Mouse(this);
    }
}
pub fn mouse_set_cursor(
    this: *mut WWMouseClass,
    hotx: i32,
    hoty: i32,
    cursor: *mut c_void,
) -> *mut c_void {
    unsafe { WWMouseClass::Set_Cursor(this, hotx, hoty, cursor) }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_MOUSEWW_W32_TD_Reset();
    }
}
pub fn recorder_set_cursor_pos(x: i32, y: i32) {
    unsafe {
        generated::CNC_MOUSEWW_W32_TD_SetCursorPos(x, y);
    }
}
pub fn recorder_cursor_pos_calls() -> i32 {
    unsafe { generated::CNC_MOUSEWW_W32_TD_CursorPosCalls() }
}
pub fn recorder_set_force_x(v: i32) {
    unsafe {
        generated::CNC_MOUSEWW_W32_TD_SetForceMouseX(v);
    }
}
pub fn recorder_set_force_y(v: i32) {
    unsafe {
        generated::CNC_MOUSEWW_W32_TD_SetForceMouseY(v);
    }
}
pub fn recorder_begin_calls() -> i32 {
    unsafe { generated::CNC_MOUSEWW_W32_TD_BeginCalls() }
}
pub fn recorder_end_calls() -> i32 {
    unsafe { generated::CNC_MOUSEWW_W32_TD_EndCalls() }
}
pub fn recorder_kill_calls() -> i32 {
    unsafe { generated::CNC_MOUSEWW_W32_TD_KillCalls() }
}

#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_new(
    scr: *mut GraphicViewPortClass,
    maxw: i32,
    maxh: i32,
) -> *mut WWMouseClass {
    if scr.is_null() {
        return std::ptr::null_mut();
    }
    new_mouse(scr, maxw, maxh)
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_destroy(this: *mut WWMouseClass) {
    if this.is_null() {
        return;
    }
    destroy_mouse(this);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_new_viewport(
    gbuf: *mut GraphicBufferClass,
    w: i32,
    h: i32,
) -> *mut GraphicViewPortClass {
    new_viewport(gbuf, w, h)
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_new_graphic_buffer() -> *mut GraphicBufferClass {
    new_graphic_buffer()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_mouse_ptr() -> *mut WWMouseClass {
    mouse_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_hide_mouse() {
    hide_mouse();
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_show_mouse() {
    show_mouse();
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_conditional_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    conditional_hide_mouse(x1, y1, x2, y2);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_conditional_show_mouse() {
    conditional_show_mouse();
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_get_mouse_state() -> i32 {
    get_mouse_state()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_set_mouse_cursor(
    hotx: i32,
    hoty: i32,
    cursor: *mut c_void,
) -> *mut c_void {
    set_mouse_cursor(hotx, hoty, cursor)
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_get_mouse_x() -> i32 {
    get_mouse_x()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_get_mouse_y() -> i32 {
    get_mouse_y()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_process_callback(
    event_id: u32,
    res1: u32,
    user: u32,
    res2: u32,
    res3: u32,
) {
    process_mouse_callback(event_id, res1, user, res2, res3);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_block_mouse(buffer: *mut GraphicBufferClass) {
    block_mouse(buffer);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_unblock_mouse(buffer: *mut GraphicBufferClass) {
    unblock_mouse(buffer);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_set_cursor_pos(x: i32, y: i32) {
    recorder_set_cursor_pos(x, y);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_cursor_pos_calls() -> i32 {
    recorder_cursor_pos_calls()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_set_force_x(v: i32) {
    recorder_set_force_x(v);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_set_force_y(v: i32) {
    recorder_set_force_y(v);
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_begin_calls() -> i32 {
    recorder_begin_calls()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_end_calls() -> i32 {
    recorder_end_calls()
}
#[no_mangle]
pub extern "C" fn cnc_mouseww_w32_td_kill_calls() -> i32 {
    recorder_kill_calls()
}
