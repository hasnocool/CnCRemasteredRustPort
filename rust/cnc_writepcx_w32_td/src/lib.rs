//! `TIBERIANDAWN/WIN32LIB/WRITEPCX.CPP` -- PCX file writer, translated.
//! Measured: 81 own live lines (shipped defines). File IO is real stdio
//! over an fd table in the stub TU (identical semantics in the generated
//! stub TU); Mem_Copy is a recorder wrapping memcpy.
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
use std::ffi::c_char;
use std::ffi::c_void;

pub fn write_pcx_file(name: *mut c_char, pic: *mut GraphicViewPortClass, palette: *mut u8) -> i32 {
    unsafe { generated::Write_PCX_File(name, pic, palette) }
}
pub fn new_viewport(
    buffer: *mut c_void,
    size: i64,
    width: i32,
    height: i32,
    xpos: i32,
    ypos: i32,
    xadd: i32,
) -> *mut GraphicViewPortClass {
    let p = Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicViewPortClass>()
    }));
    unsafe {
        GraphicViewPortClass::construct(p, buffer, size, width, height, xpos, ypos, xadd);
    }
    p
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_WRITEPCX_W32_TD_Reset();
    }
}
pub fn recorder_memcopy_calls() -> i32 {
    unsafe { generated::CNC_WRITEPCX_W32_TD_MemCopyCalls() }
}
pub fn recorder_open_calls() -> i32 {
    unsafe { generated::CNC_WRITEPCX_W32_TD_OpenCalls() }
}

#[no_mangle]
pub extern "C" fn cnc_writepcx_w32_td_write_pcx_file(
    name: *mut c_char,
    pic: *mut GraphicViewPortClass,
    palette: *mut u8,
) -> i32 {
    if name.is_null() {
        return 0;
    }
    if pic.is_null() {
        return 0;
    }
    if palette.is_null() {
        return 0;
    }
    write_pcx_file(name, pic, palette)
}
#[no_mangle]
pub extern "C" fn cnc_writepcx_w32_td_new_viewport(
    buffer: *mut c_void,
    size: i64,
    width: i32,
    height: i32,
    xpos: i32,
    ypos: i32,
    xadd: i32,
) -> *mut GraphicViewPortClass {
    new_viewport(buffer, size, width, height, xpos, ypos, xadd)
}
#[no_mangle]
pub extern "C" fn cnc_writepcx_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_writepcx_w32_td_memcopy_calls() -> i32 {
    recorder_memcopy_calls()
}
#[no_mangle]
pub extern "C" fn cnc_writepcx_w32_td_open_calls() -> i32 {
    recorder_open_calls()
}
