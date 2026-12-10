//! `TIBERIANDAWN/WIN32LIB/LOADPAL.CPP` -- `Load_Palette`, translated. Measured:
//! 4 own live lines (shipped defines). IBM is TRUE in shipped WWSTD.H, so the
//! call is `Load_Data(name, ptr, 768)`; the BIT_PLANES branch is dead.
//! `Load_Data` is a recorder in the stub TU; CNC_LOADPAL_W32_TD_* controls
//! drive both sides identically.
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

pub fn load_palette(name: *mut c_char, ptr: *mut c_void) {
    unsafe {
        generated::Load_Palette(name, ptr);
    }
}
pub fn reset() {
    unsafe {
        generated::CNC_LOADPAL_W32_TD_Reset();
    }
}
pub fn call_count() -> i32 {
    unsafe { generated::CNC_LOADPAL_W32_TD_CallCount() }
}
pub fn last_size() -> u64 {
    unsafe { generated::CNC_LOADPAL_W32_TD_LastSize() }
}
pub fn last_ptr() -> *mut c_void {
    unsafe { generated::CNC_LOADPAL_W32_TD_LastPtr() }
}
pub fn last_name() -> *const c_char {
    unsafe { generated::CNC_LOADPAL_W32_TD_LastName() }
}

#[no_mangle]
pub extern "C" fn cnc_loadpal_w32_td_load_palette(name: *mut c_char, ptr: *mut c_void) {
    if name.is_null() {
        return;
    }
    load_palette(name, ptr)
}
#[no_mangle]
pub extern "C" fn cnc_loadpal_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_loadpal_w32_td_call_count() -> i32 {
    call_count()
}
#[no_mangle]
pub extern "C" fn cnc_loadpal_w32_td_last_size() -> u64 {
    last_size()
}
#[no_mangle]
pub extern "C" fn cnc_loadpal_w32_td_last_ptr() -> *mut c_void {
    last_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_loadpal_w32_td_last_name() -> *const c_char {
    last_name()
}
