//! `TIBERIANDAWN/WIN32LIB/DRAWRECT.CPP` -- `GraphicViewPortClass::Draw_Rect`,
//! translated. Measured: 9 own live lines (shipped defines). Lock/Unlock/
//! Draw_Line are recorders (drawrectstub.cpp / generated stub TU);
//! CNC_DRAWRECT_W32_TD_* controls drive both sides identically.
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

pub fn new_viewport() -> *mut GraphicViewPortClass {
    Box::leak(Box::new(GraphicViewPortClass::default()))
}
pub fn draw_rect(this: *mut GraphicViewPortClass, x1: i32, y1: i32, x2: i32, y2: i32, color: u8) {
    unsafe {
        GraphicViewPortClass::Draw_Rect(this, x1, y1, x2, y2, color);
    }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_DRAWRECT_W32_TD_Reset();
    }
}
pub fn recorder_lock_count() -> i32 {
    unsafe { generated::CNC_DRAWRECT_W32_TD_LockCount() }
}
pub fn recorder_unlock_count() -> i32 {
    unsafe { generated::CNC_DRAWRECT_W32_TD_UnlockCount() }
}
pub fn recorder_line_count() -> i32 {
    unsafe { generated::CNC_DRAWRECT_W32_TD_LineCount() }
}
pub fn recorder_line_get(index: i32) -> (i32, i32, i32, i32, i32) {
    let (mut sx, mut sy, mut dx, mut dy, mut color) = (0, 0, 0, 0, 0);
    unsafe {
        generated::CNC_DRAWRECT_W32_TD_LineGet(
            index, &mut sx, &mut sy, &mut dx, &mut dy, &mut color,
        );
    }
    (sx, sy, dx, dy, color)
}

#[no_mangle]
pub extern "C" fn cnc_drawrect_w32_td_new() -> *mut GraphicViewPortClass {
    new_viewport()
}
#[no_mangle]
pub extern "C" fn cnc_drawrect_w32_td_draw_rect(
    this: *mut GraphicViewPortClass,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    color: u8,
) {
    draw_rect(this, x1, y1, x2, y2, color);
}
#[no_mangle]
pub extern "C" fn cnc_drawrect_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_drawrect_w32_td_lock_count() -> i32 {
    recorder_lock_count()
}
#[no_mangle]
pub extern "C" fn cnc_drawrect_w32_td_unlock_count() -> i32 {
    recorder_unlock_count()
}
#[no_mangle]
pub extern "C" fn cnc_drawrect_w32_td_line_count() -> i32 {
    recorder_line_count()
}
#[no_mangle]
pub extern "C" fn cnc_drawrect_w32_td_line_get(
    index: i32,
    sx: *mut i32,
    sy: *mut i32,
    dx: *mut i32,
    dy: *mut i32,
    color: *mut i32,
) {
    if sx.is_null() {
        return;
    }
    if sy.is_null() {
        return;
    }
    if dx.is_null() {
        return;
    }
    if dy.is_null() {
        return;
    }
    if color.is_null() {
        return;
    }
    unsafe {
        generated::CNC_DRAWRECT_W32_TD_LineGet(index, sx, sy, dx, dy, color);
    }
}
