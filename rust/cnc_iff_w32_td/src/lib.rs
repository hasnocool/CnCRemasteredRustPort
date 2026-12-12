//! `TIBERIANDAWN/WIN32LIB/IFF.CPP` -- IFF FORM/chunk reader and writer,
//! translated. Measured: 104 own live lines (shipped defines). File IO is
//! real stdio over an fd table in the stub TU (identical semantics in the
//! generated stub TU); Reverse_Long is the shipped byte swap.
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

pub const READ: i32 = 1;
pub const WRITE: i32 = 2;
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;

/// Shipped MAKE_ID(a,b,c,d): d in the high byte.
pub fn make_id(a: u8, b: u8, c: u8, d: u8) -> i64 {
    ((d as i64) << 24) | ((c as i64) << 16) | ((b as i64) << 8) | (a as i64)
}

pub fn open_iff_file(filename: *const c_char) -> i32 {
    unsafe { generated::Open_Iff_File(filename) }
}
pub fn close_iff_file(fh: i32) {
    unsafe {
        generated::Close_Iff_File(fh);
    }
}
pub fn get_iff_chunk_size(fh: i32, id: i64) -> u64 {
    unsafe { generated::Get_Iff_Chunk_Size(fh, id as i32) as u64 }
}
pub fn read_iff_chunk(fh: i32, id: i64, buffer: *mut c_void, maxsize: u64) -> u64 {
    unsafe { generated::Read_Iff_Chunk(fh, id as i32, buffer, maxsize as u32) as u64 }
}
pub fn write_iff_chunk(file: i32, id: i64, buffer: *mut c_void, length: i64) {
    unsafe {
        generated::Write_Iff_Chunk(file, id as i32, buffer, length as i32);
    }
}
pub fn open_file(name: *const c_char, mode: i32) -> i32 {
    unsafe { generated::Open_File(name, mode) }
}
pub fn close_file(handle: i32) {
    unsafe {
        generated::Close_File(handle);
    }
}
pub fn seek_file(handle: i32, offset: i64, starting: i32) -> u64 {
    unsafe { generated::Seek_File(handle, offset as i32, starting) as u64 }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_IFF_W32_TD_Reset();
    }
}
pub fn recorder_open_calls() -> i32 {
    unsafe { generated::CNC_IFF_W32_TD_OpenCalls() }
}

#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_open_iff_file(filename: *const c_char) -> i32 {
    if filename.is_null() {
        return 0;
    }
    open_iff_file(filename)
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_close_iff_file(fh: i32) {
    close_iff_file(fh);
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_get_iff_chunk_size(fh: i32, id: i64) -> u64 {
    get_iff_chunk_size(fh, id)
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_read_iff_chunk(
    fh: i32,
    id: i64,
    buffer: *mut c_void,
    maxsize: u64,
) -> u64 {
    if buffer.is_null() {
        return 0;
    }
    read_iff_chunk(fh, id, buffer, maxsize)
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_write_iff_chunk(
    file: i32,
    id: i64,
    buffer: *mut c_void,
    length: i64,
) {
    write_iff_chunk(file, id, buffer, length);
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_open_file(name: *const c_char, mode: i32) -> i32 {
    if name.is_null() {
        return 0;
    }
    open_file(name, mode)
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_close_file(handle: i32) {
    close_file(handle);
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_seek_file(handle: i32, offset: i64, starting: i32) -> u64 {
    seek_file(handle, offset, starting)
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_iff_w32_td_open_calls() -> i32 {
    recorder_open_calls()
}
