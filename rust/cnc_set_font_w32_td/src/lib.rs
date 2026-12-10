//! `TIBERIANDAWN/WIN32LIB/SET_FONT.CPP` -- `Set_Font`, translated. Measured:
//! 14 own live lines (shipped defines). The four font globals live in the
//! stub TU (set_fontstub.cpp / generated stub TU) with LOADFONT.CPP
//! initializers; CNC_SETFONT_W32_TD_* controls drive both sides identically.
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
use std::ffi::{c_char, c_void};

pub fn set_font(fontptr: *const c_void) -> *mut c_void {
    unsafe { generated::Set_Font(fontptr) }
}
pub fn reset() {
    unsafe {
        generated::CNC_SETFONT_W32_TD_Reset();
    }
}
pub fn font_ptr() -> *mut c_void {
    unsafe { generated::CNC_SETFONT_W32_TD_GetFontPtr() }
}
pub fn set_font_ptr(ptr: *mut c_void) {
    unsafe {
        generated::CNC_SETFONT_W32_TD_SetFontPtr(ptr);
    }
}
pub fn width_block_ptr() -> *mut c_char {
    unsafe { generated::CNC_SETFONT_W32_TD_GetWidthBlockPtr() }
}
pub fn font_width() -> i32 {
    unsafe { generated::CNC_SETFONT_W32_TD_GetFontWidth() }
}
pub fn font_height() -> i32 {
    unsafe { generated::CNC_SETFONT_W32_TD_GetFontHeight() }
}

#[no_mangle]
pub extern "C" fn cnc_set_font_w32_td_set_font(fontptr: *const c_void) -> *mut c_void {
    set_font(fontptr)
}
#[no_mangle]
pub extern "C" fn cnc_set_font_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_set_font_w32_td_font_ptr() -> *mut c_void {
    font_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_set_font_w32_td_set_font_ptr(ptr: *mut c_void) {
    set_font_ptr(ptr);
}
#[no_mangle]
pub extern "C" fn cnc_set_font_w32_td_width_block_ptr() -> *mut c_char {
    width_block_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_set_font_w32_td_font_width() -> i32 {
    font_width()
}
#[no_mangle]
pub extern "C" fn cnc_set_font_w32_td_font_height() -> i32 {
    font_height()
}
