//! `TIBERIANDAWN/WIN32LIB/PALETTE.CPP` -- palette set/fade, translated.
//! Measured: 78 own live lines (shipped defines). CurrentPalette,
//! Set_Palette_Range and TickCount are recorder stubs (palettestub.cpp /
//! generated stub TU); CNC_PALETTE_W32_TD_* controls drive both sides
//! identically.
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

pub fn set_palette(palette: *mut c_void) {
    unsafe {
        generated::Set_Palette(palette);
    }
}
pub fn set_palette_color(palette: *mut c_void, color: i32, data: *mut c_void) {
    unsafe {
        generated::Set_Palette_Color(palette, color, data);
    }
}
pub fn fade_palette_to(palette1: *mut c_void, delay: u32, callback: Option<unsafe fn()>) {
    unsafe {
        generated::Fade_Palette_To(palette1, delay, callback);
    }
}
pub fn cb_ptr() -> Option<unsafe fn()> {
    unsafe { *generated::cb_ptr_2_get() }
}
pub fn set_cb_ptr(f: Option<unsafe fn()>) {
    unsafe {
        *generated::cb_ptr_2_get_mut() = f;
    }
}
pub fn current_palette_ptr() -> *mut u8 {
    unsafe { generated::CurrentPalette_0_get_mut().as_mut_ptr() }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_PALETTE_W32_TD_Reset();
    }
}
pub fn recorder_current_byte(i: i32) -> u8 {
    unsafe { generated::CNC_PALETTE_W32_TD_CurrentByte(i) }
}
pub fn recorder_set_current_byte(i: i32, v: u8) {
    unsafe {
        generated::CNC_PALETTE_W32_TD_SetCurrentByte(i, v);
    }
}
pub fn recorder_rec_byte(i: i32) -> u8 {
    unsafe { generated::CNC_PALETTE_W32_TD_RecByte(i) }
}
pub fn recorder_rec_count() -> i32 {
    unsafe { generated::CNC_PALETTE_W32_TD_RecCount() }
}
pub fn recorder_set_tick(v: i64) {
    unsafe {
        generated::CNC_PALETTE_W32_TD_SetTick(v as i32);
    }
}
pub fn recorder_tick() -> i64 {
    unsafe { generated::CNC_PALETTE_W32_TD_Tick() as i64 }
}
pub fn recorder_time_calls() -> i64 {
    unsafe { generated::CNC_PALETTE_W32_TD_TimeCalls() as i64 }
}

fn fn_to_void<T>(f: Option<T>) -> *mut c_void {
    match f {
        Some(v) => unsafe { std::mem::transmute_copy(&v) },
        None => std::ptr::null_mut(),
    }
}
fn void_to_fn<T>(p: *mut c_void) -> Option<T> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&p) })
    }
}

#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_set_palette(palette: *mut c_void) {
    if palette.is_null() {
        return;
    }
    set_palette(palette);
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_set_palette_color(
    palette: *mut c_void,
    color: i32,
    data: *mut c_void,
) {
    if data.is_null() {
        return;
    }
    set_palette_color(palette, color, data);
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_fade_palette_to(
    palette1: *mut c_void,
    delay: u32,
    callback: *mut c_void,
) {
    fade_palette_to(palette1, delay, void_to_fn(callback));
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_cb_ptr() -> *mut c_void {
    fn_to_void(cb_ptr())
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_current_ptr() -> *mut u8 {
    current_palette_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_current_byte(i: i32) -> u8 {
    recorder_current_byte(i)
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_set_current_byte(i: i32, v: u8) {
    recorder_set_current_byte(i, v);
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_rec_byte(i: i32) -> u8 {
    recorder_rec_byte(i)
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_rec_count() -> i32 {
    recorder_rec_count()
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_set_tick(v: i64) {
    recorder_set_tick(v);
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_tick() -> i64 {
    recorder_tick()
}
#[no_mangle]
pub extern "C" fn cnc_palette_w32_td_time_calls() -> i64 {
    recorder_time_calls()
}
