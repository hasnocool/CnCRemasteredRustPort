//! `TIBERIANDAWN/WIN32LIB/KEYBOARD.CPP` -- `WWKeyboardClass`, translated.
//! Measured: 242 own live lines (shipped defines). The Win32 keyboard/message
//! APIs are recorders in the stub TU (VkKeyScan identity, PeekMessage always
//! empty so Message_Loop is a no-op); CNC_KEYBOARD_W32_TD_* controls drive
//! both sides identically. The default constructor (dropped by the
//! normaliser) is restored by the patch: it sets _Kbd and builds the
//! VK/ASCII/Toggle remap tables. Message_Handler's shipped body is `return;`
//! with the real switch under #if(0).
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

pub fn new_keyboard() -> *mut WWKeyboardClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<WWKeyboardClass>() }));
    unsafe {
        WWKeyboardClass::construct(p);
    }
    p
}
pub fn kbd_check(this: *mut WWKeyboardClass) -> i32 {
    unsafe { WWKeyboardClass::Check(this) }
}
pub fn kbd_get(this: *mut WWKeyboardClass) -> i32 {
    unsafe { WWKeyboardClass::Get(this) }
}
pub fn kbd_put(this: *mut WWKeyboardClass, key: i32) -> i32 {
    unsafe { WWKeyboardClass::Put(this, key) }
}
pub fn kbd_put_key_message(this: *mut WWKeyboardClass, vk: u32, release: i32, dbl: i32) -> i32 {
    unsafe { WWKeyboardClass::Put_Key_Message(this, vk, release, dbl) }
}
pub fn kbd_clear(this: *mut WWKeyboardClass) {
    unsafe {
        WWKeyboardClass::Clear(this);
    }
}
pub fn kbd_to_ascii(this: *mut WWKeyboardClass, key: i32) -> i32 {
    unsafe { WWKeyboardClass::To_ASCII(this, key) }
}
pub fn kbd_down(this: *mut WWKeyboardClass, key: i32) -> i32 {
    unsafe { WWKeyboardClass::Down(this, key) }
}
pub fn kbd_split(
    this: *mut WWKeyboardClass,
    key: *mut i32,
    shift: *mut i32,
    ctrl: *mut i32,
    alt: *mut i32,
    rls: *mut i32,
    dbl: *mut i32,
) {
    unsafe {
        WWKeyboardClass::Split(this, key, shift, ctrl, alt, rls, dbl);
    }
}
pub fn kbd_is_mouse_key(this: *mut WWKeyboardClass, key: i32) -> i32 {
    unsafe { WWKeyboardClass::Is_Mouse_Key(this, key) }
}
pub fn kbd_message_handler(
    this: *mut WWKeyboardClass,
    hwnd: *mut c_void,
    message: u32,
    wparam: u32,
    lparam: i64,
) {
    unsafe {
        WWKeyboardClass::Message_Handler(this, hwnd, message, wparam, lparam);
    }
}
pub fn mouse_qx(this: *mut WWKeyboardClass) -> i32 {
    unsafe { (*this).MouseQX }
}
pub fn mouse_qy(this: *mut WWKeyboardClass) -> i32 {
    unsafe { (*this).MouseQY }
}
pub fn vk_remap(this: *mut WWKeyboardClass, index: usize) -> u8 {
    unsafe { (*this).VKRemap[index] }
}

pub fn message_loop() {
    unsafe {
        generated::Message_Loop();
    }
}
pub fn check_key() -> i32 {
    unsafe { generated::Check_Key() }
}
pub fn clear_key_buffer() {
    unsafe {
        generated::Clear_KeyBuffer();
    }
}
pub fn check_key_num() -> i32 {
    unsafe { generated::Check_Key_Num() }
}
pub fn get_key_num() -> i32 {
    unsafe { generated::Get_Key_Num() }
}
pub fn kn_to_ka(key: i32) -> i32 {
    unsafe { generated::KN_To_KA(key) }
}
pub fn kn_to_vk(key: i32) -> i32 {
    unsafe { generated::KN_To_VK(key) }
}
pub fn key_down(key: i32) -> i32 {
    unsafe { generated::Key_Down(key) }
}
pub fn get_key() -> i32 {
    unsafe { generated::Get_Key() }
}

pub fn reset_key_state() {
    unsafe {
        generated::CNC_KEYBOARD_W32_TD_Reset();
    }
}
pub fn set_key_state(vk: i32, value: i16) {
    unsafe {
        generated::CNC_KEYBOARD_W32_TD_SetKeyState(vk, value);
    }
}
pub fn get_key_state(vk: i32) -> i16 {
    unsafe { generated::CNC_KEYBOARD_W32_TD_GetKeyState(vk) }
}
pub fn set_async_key_state(vk: i32, value: i16) {
    unsafe {
        generated::CNC_KEYBOARD_W32_TD_SetAsyncKeyState(vk, value);
    }
}
pub fn peek_count() -> i32 {
    unsafe { generated::CNC_KEYBOARD_W32_TD_PeekCount() }
}

#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_new() -> *mut WWKeyboardClass {
    new_keyboard()
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_check(this: *mut WWKeyboardClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    kbd_check(this)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_get(this: *mut WWKeyboardClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    kbd_get(this)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_put(this: *mut WWKeyboardClass, key: i32) -> i32 {
    if this.is_null() {
        return 0;
    }
    kbd_put(this, key)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_put_key_message(
    this: *mut WWKeyboardClass,
    vk: u32,
    release: i32,
    dbl: i32,
) -> i32 {
    if this.is_null() {
        return 0;
    }
    kbd_put_key_message(this, vk, release, dbl)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_clear(this: *mut WWKeyboardClass) {
    if this.is_null() {
        return;
    }
    kbd_clear(this);
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_to_ascii(this: *mut WWKeyboardClass, key: i32) -> i32 {
    kbd_to_ascii(this, key)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_down(this: *mut WWKeyboardClass, key: i32) -> i32 {
    kbd_down(this, key)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_split(
    this: *mut WWKeyboardClass,
    key: *mut i32,
    shift: *mut i32,
    ctrl: *mut i32,
    alt: *mut i32,
    rls: *mut i32,
    dbl: *mut i32,
) {
    if key.is_null() {
        return;
    }
    if shift.is_null() {
        return;
    }
    if ctrl.is_null() {
        return;
    }
    if alt.is_null() {
        return;
    }
    if rls.is_null() {
        return;
    }
    if dbl.is_null() {
        return;
    }
    kbd_split(this, key, shift, ctrl, alt, rls, dbl);
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_is_mouse_key(this: *mut WWKeyboardClass, key: i32) -> i32 {
    kbd_is_mouse_key(this, key)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_message_handler(
    this: *mut WWKeyboardClass,
    hwnd: *mut c_void,
    message: u32,
    wparam: u32,
    lparam: i64,
) {
    kbd_message_handler(this, hwnd, message, wparam, lparam);
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_mouse_qx(this: *mut WWKeyboardClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    mouse_qx(this)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_mouse_qy(this: *mut WWKeyboardClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    mouse_qy(this)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_vk_remap(this: *mut WWKeyboardClass, index: usize) -> u8 {
    if this.is_null() {
        return 0;
    }
    vk_remap(this, index)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_message_loop() {
    message_loop();
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_check_key() -> i32 {
    check_key()
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_clear_key_buffer() {
    clear_key_buffer();
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_check_key_num() -> i32 {
    check_key_num()
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_get_key_num() -> i32 {
    get_key_num()
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_kn_to_ka(key: i32) -> i32 {
    kn_to_ka(key)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_kn_to_vk(key: i32) -> i32 {
    kn_to_vk(key)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_key_down(key: i32) -> i32 {
    key_down(key)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_get_key() -> i32 {
    get_key()
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_reset() {
    reset_key_state();
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_set_key_state(vk: i32, value: i16) {
    set_key_state(vk, value);
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_get_key_state(vk: i32) -> i16 {
    get_key_state(vk)
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_set_async_key_state(vk: i32, value: i16) {
    set_async_key_state(vk, value);
}
#[no_mangle]
pub extern "C" fn cnc_keyboard_w32_td_peek_count() -> i32 {
    peek_count()
}
