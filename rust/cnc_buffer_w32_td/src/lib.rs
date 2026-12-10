//! `TIBERIANDAWN/WIN32LIB/BUFFER.CPP` -- `BufferClass`, translated. Measured:
//! 29 own live lines (shipped defines). The default constructor and
//! destructor are restored by the patch (the normaliser drops their trait
//! impls); `new BYTE[Size]` lowers to a Vec allocation freed by
//! `destroy_buffer` only when Allocated.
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

fn alloc() -> *mut BufferClass {
    Box::leak(Box::new(unsafe { std::mem::zeroed::<BufferClass>() }))
}
pub fn new_buffer_user(ptr: *mut c_void, size: i64) -> *mut BufferClass {
    let p = alloc();
    unsafe {
        BufferClass::construct_2(p, ptr, size);
    }
    p
}
pub fn new_buffer_size(size: i64) -> *mut BufferClass {
    let p = alloc();
    unsafe {
        BufferClass::construct_1(p, size);
    }
    p
}
pub fn new_buffer_default() -> *mut BufferClass {
    let p = alloc();
    unsafe {
        BufferClass::construct_0(p);
    }
    p
}
pub fn buffer_destroy(this: *mut BufferClass) {
    unsafe {
        BufferClass::destroy_buffer(this);
    }
}
pub fn buffer_ptr(this: *mut BufferClass) -> *mut c_void {
    unsafe { BufferClass::Get_Buffer(this) }
}
pub fn buffer_size(this: *mut BufferClass) -> i64 {
    unsafe { BufferClass::Get_Size(this) }
}
pub fn buffer_allocated(this: *mut BufferClass) -> i32 {
    unsafe { (*this).Allocated }
}

#[no_mangle]
pub extern "C" fn cnc_buffer_w32_td_new_user(ptr: *mut c_void, size: i64) -> *mut BufferClass {
    new_buffer_user(ptr, size)
}
#[no_mangle]
pub extern "C" fn cnc_buffer_w32_td_new_size(size: i64) -> *mut BufferClass {
    new_buffer_size(size)
}
#[no_mangle]
pub extern "C" fn cnc_buffer_w32_td_new_default() -> *mut BufferClass {
    new_buffer_default()
}
#[no_mangle]
pub extern "C" fn cnc_buffer_w32_td_destroy(this: *mut BufferClass) {
    if this.is_null() {
        return;
    }
    buffer_destroy(this);
}
#[no_mangle]
pub extern "C" fn cnc_buffer_w32_td_ptr(this: *mut BufferClass) -> *mut c_void {
    if this.is_null() {
        return std::ptr::null_mut();
    }
    buffer_ptr(this)
}
#[no_mangle]
pub extern "C" fn cnc_buffer_w32_td_size(this: *mut BufferClass) -> i64 {
    if this.is_null() {
        return 0;
    }
    buffer_size(this)
}
#[no_mangle]
pub extern "C" fn cnc_buffer_w32_td_allocated(this: *mut BufferClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    buffer_allocated(this)
}
