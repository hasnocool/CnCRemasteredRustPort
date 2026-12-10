//! `TIBERIANDAWN/WIN32LIB/MORPHPAL.CPP` -- `Morph_Palette`, translated.
//! Measured: 51 own live lines (shipped defines). TimerClass/TickCount, the
//! cb_ptr callback slot and Set_Palette are recorders in the stub TU;
//! CNC_MORPHPAL_W32_TD_* controls drive both sides identically. The stub tick
//! advances by one per Time() call and TickCount starts at construction, so
//! the morph loop terminates deterministically (the shipped loop spins
//! forever on a NULL source/destination, preserved here).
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

pub fn morph_palette(
    src: *mut c_void,
    dst: *mut c_void,
    delay: u32,
    callback: Option<unsafe extern "C" fn()>,
) {
    // The generated Morph_Palette types the callback as a Rust-ABI
    // Option<unsafe fn()>; the shipped callback is a C function pointer.
    // Same size/representation, and ()-argument calls agree on SysV.
    unsafe {
        generated::Morph_Palette(
            src,
            dst,
            delay,
            std::mem::transmute::<Option<unsafe extern "C" fn()>, Option<unsafe fn()>>(callback),
        );
    }
}
pub fn reset() {
    unsafe {
        generated::CNC_MORPHPAL_W32_TD_Reset();
    }
}
pub fn set_palette_count() -> i32 {
    unsafe { generated::CNC_MORPHPAL_W32_TD_SetPaletteCount() }
}
pub fn last_palette_ptr() -> *mut c_void {
    unsafe { generated::CNC_MORPHPAL_W32_TD_LastPalettePtr() }
}
pub fn palette_byte(index: i32) -> u8 {
    unsafe { generated::CNC_MORPHPAL_W32_TD_PaletteByte(index) }
}
pub fn cb_ptr() -> *mut c_void {
    unsafe { generated::CNC_MORPHPAL_W32_TD_CbPtr() }
}

#[no_mangle]
pub extern "C" fn cnc_morphpal_w32_td_morph_palette(
    src: *mut c_void,
    dst: *mut c_void,
    delay: u32,
    callback: Option<unsafe extern "C" fn()>,
) {
    morph_palette(src, dst, delay, callback)
}
#[no_mangle]
pub extern "C" fn cnc_morphpal_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_morphpal_w32_td_set_palette_count() -> i32 {
    set_palette_count()
}
#[no_mangle]
pub extern "C" fn cnc_morphpal_w32_td_last_palette_ptr() -> *mut c_void {
    last_palette_ptr()
}
#[no_mangle]
pub extern "C" fn cnc_morphpal_w32_td_palette_byte(index: i32) -> u8 {
    palette_byte(index)
}
#[no_mangle]
pub extern "C" fn cnc_morphpal_w32_td_cb_ptr() -> *mut c_void {
    cb_ptr()
}
