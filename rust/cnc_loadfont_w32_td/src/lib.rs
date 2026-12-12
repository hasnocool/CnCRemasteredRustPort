//! `TIBERIANDAWN/WIN32LIB/LOADFONT.CPP` -- `Load_Font`, translated. Measured:
//! 30 own live lines (shipped defines, IBM=TRUE; the `#ifdef cuts` block is
//! dead in the original and kept verbatim in the extraction). The six font
//! globals carry LOADFONT.CPP initializers. File IO is real stdio over an
//! fd table and Alloc is C malloc in the stub TU (identical semantics in
//! the generated stub TU, cnc_iff_w32 precedent), so returned font blocks
//! are free()-able on both sides. Original quirks kept verbatim: short
//! first read returns NULL without closing the handle; invalid font
//! returns NULL without freeing; open failure returns `(void*)errno`.
//! Null `name` is UB in the original and in Rust; failed Alloc is UB in
//! the original, and the Rust guard returns NULL only for that case.
//!
//! `generated.rs` is cpp2rust output via tools/regen_loadfont_w32_td.sh
//! (patch maps libc/errno/malloc onto the cnc_support libcshim).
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

pub fn load_font(name: *const c_char) -> *mut c_void {
    unsafe { generated::Load_Font(name) }
}
pub fn reset() {
    unsafe { generated::CNC_LOADFONT_W32_TD_Reset() }
}
pub fn font_x_spacing() -> i32 {
    unsafe { generated::CNC_LOADFONT_W32_TD_GetFontXSpacing() }
}
pub fn set_font_x_spacing(v: i32) {
    unsafe { generated::CNC_LOADFONT_W32_TD_SetFontXSpacing(v) }
}
pub fn font_y_spacing() -> i32 {
    unsafe { generated::CNC_LOADFONT_W32_TD_GetFontYSpacing() }
}
pub fn set_font_y_spacing(v: i32) {
    unsafe { generated::CNC_LOADFONT_W32_TD_SetFontYSpacing(v) }
}
pub fn font_ptr() -> *mut c_void {
    unsafe { generated::CNC_LOADFONT_W32_TD_GetFontPtr() }
}
pub fn set_font_ptr(p: *mut c_void) {
    unsafe { generated::CNC_LOADFONT_W32_TD_SetFontPtr(p) }
}
pub fn font_width() -> i32 {
    unsafe { generated::CNC_LOADFONT_W32_TD_GetFontWidth() }
}
pub fn set_font_width(v: i32) {
    unsafe { generated::CNC_LOADFONT_W32_TD_SetFontWidth(v) }
}
pub fn font_height() -> i32 {
    unsafe { generated::CNC_LOADFONT_W32_TD_GetFontHeight() }
}
pub fn set_font_height(v: i32) {
    unsafe { generated::CNC_LOADFONT_W32_TD_SetFontHeight(v) }
}
pub fn width_block_ptr() -> *mut c_char {
    unsafe { generated::CNC_LOADFONT_W32_TD_GetWidthBlockPtr() }
}
pub fn set_width_block_ptr(p: *mut c_void) {
    unsafe { generated::CNC_LOADFONT_W32_TD_SetWidthBlockPtr(p) }
}
pub fn open_calls() -> i32 {
    unsafe { generated::CNC_LOADFONT_W32_TD_OpenCalls() }
}
pub fn close_calls() -> i32 {
    unsafe { generated::CNC_LOADFONT_W32_TD_CloseCalls() }
}
pub fn alloc_calls() -> i32 {
    unsafe { generated::CNC_LOADFONT_W32_TD_AllocCalls() }
}
pub fn last_alloc_size() -> u64 {
    unsafe { generated::CNC_LOADFONT_W32_TD_LastAllocSize() as u64 }
}

#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_load_font(name: *const c_char) -> *mut c_void {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    load_font(name)
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_font_x_spacing() -> i32 {
    font_x_spacing()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_set_font_x_spacing(v: i32) {
    set_font_x_spacing(v);
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_font_y_spacing() -> i32 {
    font_y_spacing()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_set_font_y_spacing(v: i32) {
    set_font_y_spacing(v);
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_font_ptr() -> *mut c_void {
    font_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_set_font_ptr(p: *mut c_void) {
    set_font_ptr(p);
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_font_width() -> i32 {
    font_width()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_set_font_width(v: i32) {
    set_font_width(v);
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_font_height() -> i32 {
    font_height()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_set_font_height(v: i32) {
    set_font_height(v);
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_width_block_ptr() -> *mut c_char {
    width_block_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_set_width_block_ptr(p: *mut c_void) {
    set_width_block_ptr(p);
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_open_calls() -> i32 {
    open_calls()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_close_calls() -> i32 {
    close_calls()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_alloc_calls() -> i32 {
    alloc_calls()
}
#[no_mangle]
pub extern "C" fn cnc_loadfont_w32_td_last_alloc_size() -> u64 {
    last_alloc_size()
}
