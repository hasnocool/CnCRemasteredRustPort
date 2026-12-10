//! `TIBERIANDAWN/WIN32LIB/MEM.CPP` -- the paragraph pool allocator,
//! translated. Measured: 356 own live lines (shipped defines).
//! TimerClass/TickCount and Mem_Copy are in the stub TU; the stub tick
//! advances by 16 per Get_Ticks call so the >>4 time stamps tick once
//! per Time() call. CNC_MEM_W32_TD_* controls drive both sides identically.
//! Win32 width pin: shipped `long`/`unsigned long` are 32-bit; the prepare
//! pre-pass pins them to `int32_t`/`uint32_t` (sentinel -1 reads 0xFFFFFFFF).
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

pub fn mem_init(buffer: *mut c_void, size: i32) -> i32 {
    unsafe { generated::Mem_Init(buffer, size) }
}
pub fn mem_alloc(poolptr: *mut c_void, lsize: i32, id: u32) -> *mut c_void {
    unsafe { generated::Mem_Alloc(poolptr, lsize, id) }
}
pub fn mem_free(poolptr: *mut c_void, buffer: *mut c_void) -> i32 {
    unsafe { generated::Mem_Free(poolptr, buffer) }
}
pub fn mem_reference(node: *mut c_void) {
    unsafe {
        generated::Mem_Reference(node);
    }
}
pub fn mem_lock_block(node: *mut c_void) {
    unsafe {
        generated::Mem_Lock_Block(node);
    }
}
pub fn mem_in_use(node: *mut c_void) {
    unsafe {
        generated::Mem_In_Use(node);
    }
}
pub fn mem_find(poolptr: *mut c_void, id: u32) -> *mut c_void {
    unsafe { generated::Mem_Find(poolptr, id) }
}
pub fn mem_get_id(node: *mut c_void) -> u32 {
    unsafe { generated::Mem_Get_ID(node) }
}
pub fn mem_find_oldest(poolptr: *mut c_void) -> *mut c_void {
    unsafe { generated::Mem_Find_Oldest(poolptr) }
}
pub fn mem_free_oldest(poolptr: *mut c_void) -> *mut c_void {
    unsafe { generated::Mem_Free_Oldest(poolptr) }
}
pub fn mem_pool_size(poolptr: *mut c_void) -> i32 {
    unsafe { generated::Mem_Pool_Size(poolptr) }
}
pub fn mem_avail(poolptr: *mut c_void) -> i32 {
    unsafe { generated::Mem_Avail(poolptr) }
}
pub fn mem_largest_avail(poolptr: *mut c_void) -> i32 {
    unsafe { generated::Mem_Largest_Avail(poolptr) }
}
pub fn mem_cleanup(poolptr: *mut c_void) {
    unsafe {
        generated::Mem_Cleanup(poolptr);
    }
}
pub fn reset() {
    unsafe {
        generated::CNC_MEM_W32_TD_Reset();
    }
}
pub fn set_tick(value: i32) {
    unsafe {
        generated::CNC_MEM_W32_TD_SetTick(value);
    }
}
pub fn tick() -> i32 {
    unsafe { generated::CNC_MEM_W32_TD_Tick() }
}

#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_init(buffer: *mut c_void, size: i32) -> i32 {
    mem_init(buffer, size)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_alloc(poolptr: *mut c_void, lsize: i32, id: u32) -> *mut c_void {
    mem_alloc(poolptr, lsize, id)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_free(poolptr: *mut c_void, buffer: *mut c_void) -> i32 {
    mem_free(poolptr, buffer)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_reference(node: *mut c_void) {
    mem_reference(node);
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_lock_block(node: *mut c_void) {
    mem_lock_block(node);
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_in_use(node: *mut c_void) {
    mem_in_use(node);
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_find(poolptr: *mut c_void, id: u32) -> *mut c_void {
    mem_find(poolptr, id)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_get_id(node: *mut c_void) -> u32 {
    mem_get_id(node)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_find_oldest(poolptr: *mut c_void) -> *mut c_void {
    mem_find_oldest(poolptr)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_free_oldest(poolptr: *mut c_void) -> *mut c_void {
    mem_free_oldest(poolptr)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_pool_size(poolptr: *mut c_void) -> i32 {
    mem_pool_size(poolptr)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_avail(poolptr: *mut c_void) -> i32 {
    mem_avail(poolptr)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_largest_avail(poolptr: *mut c_void) -> i32 {
    mem_largest_avail(poolptr)
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_cleanup(poolptr: *mut c_void) {
    mem_cleanup(poolptr);
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_set_tick(value: i32) {
    set_tick(value);
}
#[no_mangle]
pub extern "C" fn cnc_mem_w32_td_tick() -> i32 {
    tick()
}
