//! `TIBERIANDAWN/WIN32LIB/LOAD.CPP` -- file load/write and data uncompress
//! dispatch, translated. Measured: 79 own live lines (shipped defines).
//! File IO is real stdio over an fd table in the stub TU (identical
//! semantics in the generated stub TU); LCW_Uncompress is a copying
//! recorder (real LCW decoding belongs to the lcw unit).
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

pub const MEM_NORMAL: u32 = 0;
pub const MEM_CLEAR: u32 = 2;

pub fn load_data(name: *const c_char, ptr: *mut c_void, size: u64) -> u64 {
    unsafe { generated::Load_Data(name, ptr, size) }
}
pub fn write_data(name: *const c_char, ptr: *mut c_void, size: u64) -> u64 {
    unsafe { generated::Write_Data(name, ptr, size) }
}
pub fn load_alloc_data(name: *const c_char, flags: u32) -> *mut c_void {
    unsafe { generated::Load_Alloc_Data(name, flags) }
}
pub fn load_uncompress(
    file: *const c_char,
    uncomp: *mut BufferClass,
    dest: *mut BufferClass,
    reserved: *mut c_void,
) -> u64 {
    unsafe { generated::Load_Uncompress(file, uncomp, dest, reserved) }
}
pub fn uncompress_data(src: *const c_void, dst: *mut c_void) -> u64 {
    unsafe { generated::Uncompress_Data(src, dst) }
}
pub fn free_block(p: *const c_void) {
    unsafe {
        generated::Free(p);
    }
}
pub fn new_buffer_user(ptr: *mut c_void, size: i64) -> *mut BufferClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<BufferClass>() }));
    unsafe {
        BufferClass::construct_2(p, ptr, size);
    }
    p
}
pub fn buffer_ptr(this: *mut BufferClass) -> *mut c_void {
    unsafe { BufferClass::Get_Buffer(this) }
}
pub fn buffer_size(this: *mut BufferClass) -> i64 {
    unsafe { BufferClass::Get_Size(this) }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_LOAD_W32_TD_Reset();
    }
}
pub fn recorder_lcw_calls() -> i32 {
    unsafe { generated::CNC_LOAD_W32_TD_LCWCalls() }
}
pub fn recorder_memcopy_calls() -> i32 {
    unsafe { generated::CNC_LOAD_W32_TD_MemCopyCalls() }
}
pub fn recorder_open_calls() -> i32 {
    unsafe { generated::CNC_LOAD_W32_TD_OpenCalls() }
}

#[no_mangle]
pub extern "C" fn cnc_load_w32_td_load_data(
    name: *const c_char,
    ptr: *mut c_void,
    size: u64,
) -> u64 {
    if name.is_null() {
        return 0;
    }
    if ptr.is_null() {
        return 0;
    }
    load_data(name, ptr, size)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_write_data(
    name: *const c_char,
    ptr: *mut c_void,
    size: u64,
) -> u64 {
    if name.is_null() {
        return 0;
    }
    if ptr.is_null() {
        return 0;
    }
    write_data(name, ptr, size)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_load_alloc_data(name: *const c_char, flags: u32) -> *mut c_void {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    load_alloc_data(name, flags)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_load_uncompress(
    file: *const c_char,
    uncomp: *mut BufferClass,
    dest: *mut BufferClass,
    reserved: *mut c_void,
) -> u64 {
    if file.is_null() {
        return 0;
    }
    if uncomp.is_null() {
        return 0;
    }
    if dest.is_null() {
        return 0;
    }
    load_uncompress(file, uncomp, dest, reserved)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_uncompress_data(src: *const c_void, dst: *mut c_void) -> u64 {
    uncompress_data(src, dst)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_free_block(p: *const c_void) {
    free_block(p);
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_new_buffer_user(ptr: *mut c_void, size: i64) -> *mut BufferClass {
    new_buffer_user(ptr, size)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_buffer_ptr(this: *mut BufferClass) -> *mut c_void {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    buffer_ptr(this)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_buffer_size(this: *mut BufferClass) -> i64 {
    if this.is_null() {
        return 0;
    }
    buffer_size(this)
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_lcw_calls() -> i32 {
    recorder_lcw_calls()
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_memcopy_calls() -> i32 {
    recorder_memcopy_calls()
}
#[no_mangle]
pub extern "C" fn cnc_load_w32_td_open_calls() -> i32 {
    recorder_open_calls()
}
