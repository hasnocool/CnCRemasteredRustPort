//! `TIBERIANDAWN/WIN32LIB/NEWDEL.CPP` -- global operator new/delete,
//! translated. Measured: 16 own live lines (shipped defines). Both array
//! and scalar forms forward to Alloc(size, MEM_NEW) / Free(ptr); Alloc/Free
//! are recorders in the stub TU (malloc/free based).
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

pub fn op_new(size: usize) -> *mut c_void {
    unsafe { generated::operator_new(size) }
}
pub fn op_new_arr(size: usize) -> *mut c_void {
    unsafe { generated::operator_new_arr(size) }
}
pub fn op_delete(ptr: *mut c_void) {
    unsafe {
        generated::operator_delete(ptr);
    }
}
pub fn op_delete_arr(ptr: *mut c_void) {
    unsafe {
        generated::operator_delete_arr(ptr);
    }
}
pub fn reset() {
    unsafe {
        generated::CNC_NEWDEL_W32_TD_Reset();
    }
}
pub fn alloc_count() -> i32 {
    unsafe { generated::CNC_NEWDEL_W32_TD_AllocCount() }
}
pub fn free_count() -> i32 {
    unsafe { generated::CNC_NEWDEL_W32_TD_FreeCount() }
}
pub fn last_alloc_size() -> u64 {
    unsafe { generated::CNC_NEWDEL_W32_TD_LastAllocSize() as u64 }
}
pub fn last_alloc_flags() -> i32 {
    unsafe { generated::CNC_NEWDEL_W32_TD_LastAllocFlags() }
}
pub fn last_alloc_ptr() -> *mut c_void {
    unsafe { generated::CNC_NEWDEL_W32_TD_LastAllocPtr() }
}
pub fn last_free_ptr() -> *mut c_void {
    unsafe { generated::CNC_NEWDEL_W32_TD_LastFreePtr() }
}

#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_new(size: usize) -> *mut c_void {
    op_new(size)
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_new_arr(size: usize) -> *mut c_void {
    op_new_arr(size)
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_delete(ptr: *mut c_void) {
    op_delete(ptr);
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_delete_arr(ptr: *mut c_void) {
    op_delete_arr(ptr);
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_alloc_count() -> i32 {
    alloc_count()
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_free_count() -> i32 {
    free_count()
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_last_alloc_size() -> u64 {
    last_alloc_size()
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_last_alloc_flags() -> i32 {
    last_alloc_flags()
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_last_alloc_ptr() -> *mut c_void {
    last_alloc_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_newdel_w32_td_last_free_ptr() -> *mut c_void {
    last_free_ptr()
}
