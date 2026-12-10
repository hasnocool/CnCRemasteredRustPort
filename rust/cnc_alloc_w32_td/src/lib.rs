//! `TIBERIANDAWN/WIN32LIB/ALLOC.CPP` -- `Alloc`/`Free`/`Resize_Alloc` and the
//! RAM size queries, translated. Measured: 60 own live lines (shipped
//! defines, WIN32 branch). malloc/free/realloc go through the cnc_support
//! libcshim wrappers added by the patch; Memory_Error is invoked on
//! allocation failure exactly as shipped.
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
pub const MEM_NEW: u32 = 1;
pub const MEM_CLEAR: u32 = 2;
pub const MEM_REAL: u32 = 4;
pub const MEM_TEMP: u32 = 8;
pub const MEM_LOCK: u32 = 16;

pub fn alloc(bytes: u64, flags: u32) -> *mut c_void {
    unsafe { generated::Alloc(bytes, flags) }
}
pub fn free(pointer: *const c_void) {
    unsafe {
        generated::Free(pointer);
    }
}
pub fn resize_alloc(original: *mut c_void, new_size: u64) -> *mut c_void {
    unsafe { generated::Resize_Alloc(original, new_size) }
}
pub fn ram_free(flags: u32) -> i64 {
    unsafe { generated::Ram_Free(flags) }
}
pub fn heap_size(flags: u32) -> i64 {
    unsafe { generated::Heap_Size(flags) }
}
pub fn total_ram_free(flags: u32) -> i64 {
    unsafe { generated::Total_Ram_Free(flags) }
}
pub fn min_ram() -> u64 {
    unsafe { *generated::MinRam_2_get() }
}
pub fn set_min_ram(v: u64) {
    unsafe {
        *generated::MinRam_2_get_mut() = v;
    }
}
pub fn max_ram() -> u64 {
    unsafe { *generated::MaxRam_3_get() }
}
pub fn set_max_ram(v: u64) {
    unsafe {
        *generated::MaxRam_3_get_mut() = v;
    }
}
pub fn total_ram() -> u64 {
    unsafe { *generated::TotalRam_4_get() }
}
pub fn memory_calls() -> u64 {
    unsafe { *generated::Memory_Calls_5_get() }
}
pub fn memory_error() -> Option<unsafe fn()> {
    unsafe { *generated::Memory_Error_0_get() }
}
pub fn set_memory_error(f: Option<unsafe fn()>) {
    unsafe {
        *generated::Memory_Error_0_get_mut() = f;
    }
}
pub fn memory_error_exit() -> Option<unsafe fn(*mut c_char)> {
    unsafe { *generated::Memory_Error_Exit_1_get() }
}
pub fn set_memory_error_exit(f: Option<unsafe fn(*mut c_char)>) {
    unsafe {
        *generated::Memory_Error_Exit_1_get_mut() = f;
    }
}
pub fn reset_globals() {
    set_min_ram(0);
    set_max_ram(0);
    set_memory_error(None);
    set_memory_error_exit(None);
    unsafe {
        *generated::TotalRam_4_get_mut() = 0;
        *generated::Memory_Calls_5_get_mut() = 0;
    }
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
pub extern "C" fn cnc_alloc_w32_td_alloc(bytes: u64, flags: u32) -> *mut c_void {
    alloc(bytes, flags)
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_free(pointer: *const c_void) {
    free(pointer);
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_resize_alloc(
    original: *mut c_void,
    new_size: u64,
) -> *mut c_void {
    resize_alloc(original, new_size)
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_ram_free(flags: u32) -> i64 {
    ram_free(flags)
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_heap_size(flags: u32) -> i64 {
    heap_size(flags)
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_total_ram_free(flags: u32) -> i64 {
    total_ram_free(flags)
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_min_ram() -> u64 {
    min_ram()
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_set_min_ram(v: u64) {
    set_min_ram(v);
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_max_ram() -> u64 {
    max_ram()
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_set_max_ram(v: u64) {
    set_max_ram(v);
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_memory_error() -> *mut c_void {
    fn_to_void(memory_error())
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_set_memory_error(p: *mut c_void) {
    set_memory_error(void_to_fn(p));
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_memory_error_exit() -> *mut c_void {
    fn_to_void(memory_error_exit())
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_set_memory_error_exit(p: *mut c_void) {
    set_memory_error_exit(void_to_fn(p));
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_memory_calls() -> u64 {
    memory_calls()
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_total_ram() -> u64 {
    total_ram()
}
#[no_mangle]
pub extern "C" fn cnc_alloc_w32_td_reset_globals() {
    reset_globals();
}
