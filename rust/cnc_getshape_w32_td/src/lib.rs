//! `TIBERIANDAWN/WIN32LIB/GETSHAPE.CPP` -- shape header accessors, translated.
//! Measured: 65 own live lines (shipped defines). Pure reads/writes of the
//! shipped `Shape_Type`/`ShapeBlock_Type` layouts; no external calls.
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

pub fn get_shape_size(shape: *const c_void) -> i32 {
    unsafe { generated::Get_Shape_Size(shape) }
}
pub fn get_shape_uncomp_size(shape: *const c_void) -> i32 {
    unsafe { generated::Get_Shape_Uncomp_Size(shape) }
}
pub fn get_shape_data(shape: *const c_void, data: u16) -> u16 {
    unsafe { generated::Get_Shape_Data(shape, data) }
}
pub fn extract_shape_count(buffer: *const c_void) -> i32 {
    unsafe { generated::Extract_Shape_Count(buffer) }
}
pub fn extract_shape(buffer: *const c_void, shape: i32) -> *mut c_void {
    unsafe { generated::Extract_Shape(buffer, shape) }
}
pub fn get_shape_width(shape: *const c_void) -> i32 {
    unsafe { generated::Get_Shape_Width(shape) }
}
pub fn get_shape_height(shape: *const c_void) -> i32 {
    unsafe { generated::Get_Shape_Height(shape) }
}
pub fn set_shape_height(shape: *const c_void, newheight: u16) -> i32 {
    unsafe { generated::Set_Shape_Height(shape, newheight) }
}
pub fn restore_shape_height(shape: *mut c_void) -> i32 {
    unsafe { generated::Restore_Shape_Height(shape) }
}
pub fn get_shape_original_height(shape: *const c_void) -> i32 {
    unsafe { generated::Get_Shape_Original_Height(shape) }
}

#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_get_shape_size(shape: *const c_void) -> i32 {
    get_shape_size(shape)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_get_shape_uncomp_size(shape: *const c_void) -> i32 {
    if shape.is_null() {
        return 0;
    }
    get_shape_uncomp_size(shape)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_get_shape_data(shape: *const c_void, data: u16) -> u16 {
    if shape.is_null() {
        return 0;
    }
    get_shape_data(shape, data)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_extract_shape_count(buffer: *const c_void) -> i32 {
    if buffer.is_null() {
        return 0;
    }
    extract_shape_count(buffer)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_extract_shape(
    buffer: *const c_void,
    shape: i32,
) -> *mut c_void {
    extract_shape(buffer, shape)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_get_shape_width(shape: *const c_void) -> i32 {
    if shape.is_null() {
        return 0;
    }
    get_shape_width(shape)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_get_shape_height(shape: *const c_void) -> i32 {
    if shape.is_null() {
        return 0;
    }
    get_shape_height(shape)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_set_shape_height(
    shape: *const c_void,
    newheight: u16,
) -> i32 {
    if shape.is_null() {
        return 0;
    }
    set_shape_height(shape, newheight)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_restore_shape_height(shape: *mut c_void) -> i32 {
    if shape.is_null() {
        return 0;
    }
    restore_shape_height(shape)
}
#[no_mangle]
pub extern "C" fn cnc_getshape_w32_td_get_shape_original_height(shape: *const c_void) -> i32 {
    if shape.is_null() {
        return 0;
    }
    get_shape_original_height(shape)
}
