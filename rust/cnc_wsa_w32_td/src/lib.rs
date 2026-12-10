//! `TIBERIANDAWN/WIN32LIB/WSA.CPP` -- WSA animation open/animate,
//! translated. Measured: 399 own live lines (shipped defines).
//! The file functions run over a virtual file table in the stub TU;
//! Alloc/Free wrap malloc/free, Ram_Free is a control value, Mem_Copy
//! wraps memmove, LCW_Uncompress copies, and the Apply_XOR_Delta /
//! Buffer_To_Page asm routines are recorders over the control-set frame
//! pixel count. CNC_WSA_W32_TD_* controls drive both sides identically.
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

pub fn open_animation(
    name: *const c_char,
    user_buffer: *mut c_char,
    user_buffer_size: i64,
    user_flags: WSAOpenType,
    palette: *mut u8,
) -> *mut c_void {
    unsafe { generated::Open_Animation(name, user_buffer, user_buffer_size, user_flags, palette) }
}
pub fn close_animation(handle: *mut c_void) {
    unsafe {
        generated::Close_Animation(handle);
    }
}
pub fn animate_frame(
    handle: *mut c_void,
    view: *mut GraphicViewPortClass,
    frame_number: i32,
    x_pixel: i32,
    y_pixel: i32,
    flags_and_prio: WSAType,
    magic_cols: *mut c_void,
    magic: *mut c_void,
) -> i32 {
    unsafe {
        generated::Animate_Frame(
            handle,
            view,
            frame_number,
            x_pixel,
            y_pixel,
            flags_and_prio,
            magic_cols,
            magic,
        )
    }
}
pub fn frame_count(handle: *mut c_void) -> i32 {
    unsafe { generated::Get_Animation_Frame_Count(handle) }
}
pub fn anim_x(handle: *const c_void) -> i32 {
    unsafe { generated::Get_Animation_X(handle) }
}
pub fn anim_y(handle: *const c_void) -> i32 {
    unsafe { generated::Get_Animation_Y(handle) }
}
pub fn anim_width(handle: *const c_void) -> i32 {
    unsafe { generated::Get_Animation_Width(handle) }
}
pub fn anim_height(handle: *const c_void) -> i32 {
    unsafe { generated::Get_Animation_Height(handle) }
}
pub fn anim_palette(handle: *const c_void) -> i32 {
    unsafe { generated::Get_Animation_Palette(handle) }
}
pub fn anim_size(handle: *const c_void) -> u64 {
    unsafe { generated::Get_Animation_Size(handle) }
}

pub fn reset() {
    unsafe {
        generated::CNC_WSA_W32_TD_Reset();
    }
}
pub fn set_file(name: *const c_char, data: *const c_void, length: i64) {
    unsafe {
        generated::CNC_WSA_W32_TD_SetFile(name, data, length);
    }
}
pub fn set_ram_free(value: i64) {
    unsafe {
        generated::CNC_WSA_W32_TD_SetRamFree(value);
    }
}
pub fn set_frame_pixels(value: i64) {
    unsafe {
        generated::CNC_WSA_W32_TD_SetFramePixels(value);
    }
}
pub fn alloc_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_AllocCount() }
}
pub fn free_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_FreeCount() }
}
pub fn last_alloc_size() -> u64 {
    unsafe { generated::CNC_WSA_W32_TD_LastAllocSize() }
}
pub fn open_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_OpenCount() }
}
pub fn close_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_CloseCount() }
}
pub fn lcw_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_LCWCount() }
}
pub fn xor_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_XorCount() }
}
pub fn xor_page_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_XorPageCount() }
}
pub fn last_xor_copy() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_LastXorCopy() }
}
pub fn buffer_to_page_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_BufferToPageCount() }
}
pub fn lock_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_LockCount() }
}
pub fn unlock_count() -> i32 {
    unsafe { generated::CNC_WSA_W32_TD_UnlockCount() }
}

#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_open_animation(
    name: *const c_char,
    user_buffer: *mut c_char,
    user_buffer_size: i64,
    user_flags: WSAOpenType,
    palette: *mut u8,
) -> *mut c_void {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    if palette.is_null() {
        return std::ptr::null_mut();
    }
    open_animation(name, user_buffer, user_buffer_size, user_flags, palette)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_close_animation(handle: *mut c_void) {
    if handle.is_null() {
        return;
    }
    close_animation(handle);
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_animate_frame(
    handle: *mut c_void,
    view: *mut GraphicViewPortClass,
    frame_number: i32,
    x_pixel: i32,
    y_pixel: i32,
    flags_and_prio: WSAType,
    magic_cols: *mut c_void,
    magic: *mut c_void,
) -> i32 {
    if handle.is_null() {
        return 0;
    }
    if view.is_null() {
        return 0;
    }
    animate_frame(
        handle,
        view,
        frame_number,
        x_pixel,
        y_pixel,
        flags_and_prio,
        magic_cols,
        magic,
    )
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_frame_count(handle: *mut c_void) -> i32 {
    frame_count(handle)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_anim_x(handle: *const c_void) -> i32 {
    anim_x(handle)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_anim_y(handle: *const c_void) -> i32 {
    anim_y(handle)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_anim_width(handle: *const c_void) -> i32 {
    anim_width(handle)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_anim_height(handle: *const c_void) -> i32 {
    anim_height(handle)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_anim_palette(handle: *const c_void) -> i32 {
    anim_palette(handle)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_anim_size(handle: *const c_void) -> u64 {
    anim_size(handle)
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_reset() {
    reset();
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_set_file(name: *const c_char, data: *const c_void, length: i64) {
    set_file(name, data, length);
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_set_ram_free(value: i64) {
    set_ram_free(value);
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_set_frame_pixels(value: i64) {
    set_frame_pixels(value);
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_alloc_count() -> i32 {
    alloc_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_free_count() -> i32 {
    free_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_last_alloc_size() -> u64 {
    last_alloc_size()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_open_count() -> i32 {
    open_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_close_count() -> i32 {
    close_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_lcw_count() -> i32 {
    lcw_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_xor_count() -> i32 {
    xor_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_xor_page_count() -> i32 {
    xor_page_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_last_xor_copy() -> i32 {
    last_xor_copy()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_buffer_to_page_count() -> i32 {
    buffer_to_page_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_lock_count() -> i32 {
    lock_count()
}
#[no_mangle]
pub extern "C" fn cnc_wsa_w32_td_unlock_count() -> i32 {
    unlock_count()
}
