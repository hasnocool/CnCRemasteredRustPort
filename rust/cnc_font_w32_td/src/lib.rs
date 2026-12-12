//! `TIBERIANDAWN/WIN32LIB/FONT.CPP` -- font pixel-width queries, translated.
//! Measured: 36 own live lines (shipped defines, with the literal-backslash
//! sys\stat.h stub on the include path; the stock measure protocol fails
//! preprocessing this unit on that include).
//! FontWidthBlockPtr/FontXSpacing live in the stub TU with LOADFONT.CPP
//! initializers; the shipped `<sys\stat.h>` include resolves via the
//! literal-backslash shim header in the extraction dir.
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

pub fn char_pixel_width(chr: c_char) -> i32 {
    unsafe { generated::Char_Pixel_Width(chr) }
}
pub fn string_pixel_width(string: *const c_char) -> u32 {
    unsafe { generated::String_Pixel_Width(string) }
}
pub fn get_next_text_print_xy(
    gp: *mut GraphicViewPortClass,
    offset: u64,
    x: *mut i32,
    y: *mut i32,
) {
    unsafe {
        generated::Get_Next_Text_Print_XY(gp, offset as u32, x, y);
    }
}
pub fn new_viewport() -> *mut GraphicViewPortClass {
    let p = Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicViewPortClass>()
    }));
    p
}
pub fn viewport_set_width(vp: *mut GraphicViewPortClass, v: i32) {
    unsafe {
        (*vp).Width = v;
    }
}
pub fn viewport_set_xadd(vp: *mut GraphicViewPortClass, v: i32) {
    unsafe {
        (*vp).XAdd = v;
    }
}
pub fn viewport_set_offset(vp: *mut GraphicViewPortClass, v: i64) {
    unsafe {
        (*vp).Offset = v as i32;
    }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_FONT_W32_TD_Reset();
    }
}
pub fn recorder_set_spacing(v: i32) {
    unsafe {
        generated::CNC_FONT_W32_TD_SetFontXSpacing(v);
    }
}
pub fn recorder_spacing() -> i32 {
    unsafe { generated::CNC_FONT_W32_TD_GetFontXSpacing() }
}
pub fn recorder_set_width_block(ptr: *mut c_void) {
    unsafe {
        generated::CNC_FONT_W32_TD_SetWidthBlockPtr(ptr);
    }
}
pub fn recorder_width_block() -> *mut c_void {
    unsafe { generated::CNC_FONT_W32_TD_GetWidthBlockPtr() }
}

#[no_mangle]
pub extern "C" fn cnc_font_w32_td_char_pixel_width(chr: c_char) -> i32 {
    char_pixel_width(chr)
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_string_pixel_width(string: *const c_char) -> u32 {
    string_pixel_width(string)
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_get_next_text_print_xy(
    gp: *mut GraphicViewPortClass,
    offset: u64,
    x: *mut i32,
    y: *mut i32,
) {
    if gp.is_null() && offset != 0 {
        return;
    }
    if x.is_null() {
        return;
    }
    if y.is_null() {
        return;
    }
    get_next_text_print_xy(gp, offset, x, y);
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_new_viewport() -> *mut GraphicViewPortClass {
    new_viewport()
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_viewport_set_width(vp: *mut GraphicViewPortClass, v: i32) {
    if vp.is_null() {
        return;
    }
    viewport_set_width(vp, v);
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_viewport_set_xadd(vp: *mut GraphicViewPortClass, v: i32) {
    if vp.is_null() {
        return;
    }
    viewport_set_xadd(vp, v);
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_viewport_set_offset(vp: *mut GraphicViewPortClass, v: i64) {
    if vp.is_null() {
        return;
    }
    viewport_set_offset(vp, v);
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_set_spacing(v: i32) {
    recorder_set_spacing(v);
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_spacing() -> i32 {
    recorder_spacing()
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_set_width_block(ptr: *mut c_void) {
    recorder_set_width_block(ptr);
}
#[no_mangle]
pub extern "C" fn cnc_font_w32_td_width_block() -> *mut c_void {
    recorder_width_block()
}
