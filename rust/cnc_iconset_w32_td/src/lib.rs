//! `TIBERIANDAWN/WIN32LIB/ICONSET.CPP` -- icon set loader, translated.
//! Measured: 159 own live lines (shipped defines). The IFF chunk functions
//! mirror WIN32LIB/IFF.CPP over real stdio in the stub TU (identical
//! semantics in the generated stub TU); Alloc/Free wrap malloc/free.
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

pub fn load_icon_set(
    filename: *const c_char,
    iconsetptr: *mut c_void,
    buffsize: i64,
) -> *mut c_void {
    unsafe { generated::Load_Icon_Set(filename, iconsetptr, buffsize as i32) }
}
pub fn free_icon_set(iconset: *const c_void) {
    unsafe {
        generated::Free_Icon_Set(iconset);
    }
}
pub fn icon_set_size(iconset: *const c_void) -> i64 {
    unsafe { generated::Get_Icon_Set_Size(iconset) as i64 }
}
pub fn icon_set_width(iconset: *const c_void) -> i32 {
    unsafe { generated::Get_Icon_Set_Width(iconset) }
}
pub fn icon_set_height(iconset: *const c_void) -> i32 {
    unsafe { generated::Get_Icon_Set_Height(iconset) }
}
pub fn icon_set_icondata(iconset: *const c_void) -> *mut c_void {
    unsafe { generated::Get_Icon_Set_Icondata(iconset) }
}
pub fn icon_set_trans(iconset: *const c_void) -> *mut c_void {
    unsafe { generated::Get_Icon_Set_Trans(iconset) }
}
pub fn icon_set_count(iconset: *const c_void) -> i32 {
    unsafe { generated::Get_Icon_Set_Count(iconset) }
}
pub fn icon_set_map(iconset: *const c_void) -> *mut c_void {
    unsafe { generated::Get_Icon_Set_Map(iconset) }
}
pub fn misc() -> i32 {
    unsafe { *generated::Misc_18_get() }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_ICONSET_W32_TD_Reset();
    }
}
pub fn recorder_open_calls() -> i32 {
    unsafe { generated::CNC_ICONSET_W32_TD_OpenCalls() }
}

#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_load_icon_set(
    filename: *const c_char,
    iconsetptr: *mut c_void,
    buffsize: i64,
) -> *mut c_void {
    if filename.is_null() {
        return std::ptr::null_mut();
    }
    load_icon_set(filename, iconsetptr, buffsize)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_free_icon_set(iconset: *const c_void) {
    free_icon_set(iconset);
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_size(iconset: *const c_void) -> i64 {
    icon_set_size(iconset)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_width(iconset: *const c_void) -> i32 {
    icon_set_width(iconset)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_height(iconset: *const c_void) -> i32 {
    icon_set_height(iconset)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_icondata(iconset: *const c_void) -> *mut c_void {
    icon_set_icondata(iconset)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_trans(iconset: *const c_void) -> *mut c_void {
    icon_set_trans(iconset)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_count(iconset: *const c_void) -> i32 {
    icon_set_count(iconset)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_map(iconset: *const c_void) -> *mut c_void {
    icon_set_map(iconset)
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_misc() -> i32 {
    misc()
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_iconset_w32_td_open_calls() -> i32 {
    recorder_open_calls()
}
