//! `TIBERIANDAWN/WIN32LIB/DIPTHONG.CPP` -- digram text compression, translated.
//! Measured: 111 own live lines (shipped defines). Common/Dipthong tables
//! come from the stub TU with the _DIPTABL.CPP shipped values.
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

pub fn dip_text(source: *const c_char, dest: *mut c_char) -> i32 {
    unsafe { generated::Dip_Text(source, dest) }
}
pub fn undip_text(source: *const c_char, dest: *mut c_char) -> i32 {
    unsafe { generated::UnDip_Text(source, dest) }
}
pub fn fixup_text(source: *const c_char, dest: *mut c_char) {
    unsafe {
        generated::Fixup_Text(source, dest);
    }
}
pub fn extract_string(data: *const std::ffi::c_void, string: i32) -> *mut c_char {
    unsafe { generated::Extract_String(data, string) }
}

#[no_mangle]
pub extern "C" fn cnc_dipthong_w32_td_dip_text(source: *const c_char, dest: *mut c_char) -> i32 {
    if source.is_null() {
        return 0;
    }
    if dest.is_null() {
        return 0;
    }
    dip_text(source, dest)
}
#[no_mangle]
pub extern "C" fn cnc_dipthong_w32_td_undip_text(source: *const c_char, dest: *mut c_char) -> i32 {
    if source.is_null() {
        return 0;
    }
    if dest.is_null() {
        return 0;
    }
    undip_text(source, dest)
}
#[no_mangle]
pub extern "C" fn cnc_dipthong_w32_td_fixup_text(source: *const c_char, dest: *mut c_char) {
    fixup_text(source, dest);
}
#[no_mangle]
pub extern "C" fn cnc_dipthong_w32_td_extract_string(
    data: *const std::ffi::c_void,
    string: i32,
) -> *mut c_char {
    extract_string(data, string)
}
