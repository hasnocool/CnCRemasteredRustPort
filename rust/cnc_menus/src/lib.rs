//! The Red Alert menu system -- `REDALERT/MENUS.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: the unit is 410
//! own live lines; its class set is `ControlClass`, `GadgetClass` and
//! `TextButtonClass` (the gadget hierarchy the menu builds and dispatches).
//! The unit's own definitions are `Select_To_Entry`, `Flash_Line`,
//! `Coordinates_In_Region`, `Setup_Menu`, `Check_Menu`, `Do_Menu` and
//! `Main_Menu`.
//!
//! `cpp/extracted/menus/menusstub.h` supplies the de-virtualised gadget
//! hierarchy with the shipped constructors, `Add_Tail`/`Draw_All`/`Draw_Me`
//! and the toggle state; `menusstub.cpp` defines the recorders (window layer,
//! text printers, menu tables, scripted keyboard and gadget input, the
//! option/theme/palette/random globals, the CD/expansion/DDE probes). Both TUs
//! are translated, so the Rust wrapper reads the same record the C++ half of
//! the differential harness reads.
//!
//! The translation follows the shipped `WIN32` defines, which is what makes
//! `Check_Menu`'s keyboard mask keep the `WWKEY_VK_BIT` (so `KN_UP` is
//! 0x1026, not 0x26) and `RESFACTOR` 2.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, CStr};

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// The recorder's current value.
pub fn record() -> CNC_Menus_Record {
    unsafe { std::ptr::read(generated::cnc_menus_impl_record()) }
}

/// Reset the recorder, the menu tables, the scripted inputs and the globals.
pub fn reset() {
    unsafe { generated::cnc_menus_impl_reset() }
}

/// Push one key into the scripted keyboard/gadget source.
pub fn push_input(key: i32) {
    unsafe { generated::cnc_menus_impl_push_input(key) }
}

/// The mouse position the hover path reads.
pub fn set_mouse(x: i32, y: i32) {
    unsafe { generated::cnc_menus_impl_set_mouse(x, y) }
}

/// `Expansion_CS_Present`'s scripted answer.
pub fn set_expansions(on: bool) {
    unsafe { generated::cnc_menus_impl_set_expansions(on as i32) }
}

/// `RunningAsDLL`'s scripted value.
pub fn set_running_as_dll(on: bool) {
    unsafe { generated::cnc_menus_impl_set_running_as_dll(on as i32) }
}

/// The `RequiredCD` global `Main_Menu` reads and writes.
pub fn set_required_cd(cd: i32) {
    unsafe { generated::cnc_menus_impl_set_required_cd(cd) }
}

/// `Options.ScoreVolume`'s starting value.
pub fn set_options_volume(volume: i32) {
    unsafe { generated::cnc_menus_impl_set_options_volume(volume) }
}

/// `TickCount`, the loop start value.
pub fn set_tick_count(value: u64) {
    unsafe { *generated::cnc_menus_tick_count_mut() = value as u32 }
}

/// The absolute origin the menu coordinates add.
pub fn set_origin(x: u32, y: u32) {
    unsafe {
        *generated::cnc_menus_win_x_mut() = x;
        *generated::cnc_menus_win_y_mut() = y;
    }
}

/// The fixed font metrics.
pub fn set_fonts(width: i32, height: i32, spacing: i32) {
    unsafe {
        *generated::cnc_menus_font_width_mut() = width;
        *generated::cnc_menus_font_height_mut() = height;
        *generated::cnc_menus_font_spacing_mut() = spacing;
    }
}

/// One cell of `MenuList`.
pub fn set_menu_entry(menu: i32, index: i32, value: i32) {
    unsafe { (*generated::cnc_menus_menu_list_mut())[menu as usize][index as usize] = value }
}

/// Read one cell of `MenuList`.
pub fn menu_entry(menu: i32, index: i32) -> i32 {
    unsafe { (*generated::cnc_menus_menu_list_mut())[menu as usize][index as usize] }
}

/// One cell of `WindowList`.
pub fn set_window_entry(window: i32, index: i32, value: i32) {
    unsafe { (*generated::cnc_menus_window_list_mut())[window as usize][index as usize] = value }
}

/// Read one cell of `WindowList`.
pub fn window_entry(window: i32, index: i32) -> i32 {
    unsafe { (*generated::cnc_menus_window_list_mut())[window as usize][index as usize] }
}

/// `UnknownKey`, the unprocessed-key slot `Check_Menu` writes.
pub fn unknown_key() -> i32 {
    unsafe { *generated::cnc_menus_unknown_key_mut() }
}

/// The text ids `TextButtonClass`'s constructors look up, in order.
pub fn text_id(index: usize) -> i32 {
    let r = record();
    r.TextID[index]
}

/// Call `Setup_Menu`. `text` is a C array of NUL pointers, as shipped.
pub unsafe fn setup_menu(menu: i32, text: *mut *const c_char, field: u64, index: i32, skip: i32) {
    generated::cnc_menus_impl_setup_menu(menu, text, field as u32, index, skip)
}

/// Call `Check_Menu`; `selection` is unused by the shipped body.
pub unsafe fn check_menu(
    menu: i32,
    text: *mut *const c_char,
    selection: *mut c_char,
    field: i64,
    index: i32,
) -> i32 {
    generated::cnc_menus_impl_check_menu(menu, text, selection, field as i32, index)
}

/// Call `Do_Menu`.
pub unsafe fn do_menu(text: *mut *const c_char) -> i32 {
    generated::cnc_menus_impl_do_menu(text)
}

/// Call `Main_Menu`.
pub unsafe fn main_menu(timeout: u64) -> i32 {
    generated::cnc_menus_impl_main_menu(timeout as u32)
}

/// `Select_To_Entry`, exposed for the direct tests.
pub unsafe fn select_to_entry(select: i32, bitfield: u64, index: i32) -> i32 {
    generated::cnc_menus_impl_select(select, bitfield as u32, index)
}

/// `Coordinates_In_Region`, exposed for the direct tests.
pub unsafe fn coordinates_in_region(
    x: i32,
    y: i32,
    inx1: i32,
    iny1: i32,
    inx2: i32,
    iny2: i32,
) -> bool {
    generated::cnc_menus_impl_coords(x, y, inx1, iny1, inx2, iny2) != 0
}

/// `Flash_Line`, exposed for the direct tests.
pub unsafe fn flash_line(text: *const c_char, x: i32, y: i32, nfgc: u32, hfgc: u32, bgc: u32) {
    generated::cnc_menus_impl_flash(text, x, y, nfgc, hfgc, bgc)
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_menus_reset() {
    reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_record(out: *mut CNC_Menus_Record) {
    if !out.is_null() {
        std::ptr::write(out, record());
    }
}

#[no_mangle]
pub extern "C" fn cnc_menus_push_input(key: i32) {
    push_input(key);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_expansions(on: i32) {
    set_expansions(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_running_as_dll(on: i32) {
    set_running_as_dll(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_required_cd(cd: i32) {
    set_required_cd(cd);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_options_volume(volume: i32) {
    set_options_volume(volume);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_tick_count(value: u64) {
    set_tick_count(value);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_origin(x: u32, y: u32) {
    set_origin(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_fonts(width: i32, height: i32, spacing: i32) {
    set_fonts(width, height, spacing);
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_menu_entry(menu: i32, index: i32, value: i32) {
    set_menu_entry(menu, index, value);
}

#[no_mangle]
pub extern "C" fn cnc_menus_menu_entry(menu: i32, index: i32) -> i32 {
    menu_entry(menu, index)
}

#[no_mangle]
pub extern "C" fn cnc_menus_set_window_entry(window: i32, index: i32, value: i32) {
    set_window_entry(window, index, value);
}

#[no_mangle]
pub extern "C" fn cnc_menus_window_entry(window: i32, index: i32) -> i32 {
    window_entry(window, index)
}

#[no_mangle]
pub extern "C" fn cnc_menus_unknown_key() -> i32 {
    unknown_key()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_setup_menu(
    menu: i32,
    text: *mut *const c_char,
    field: u64,
    index: i32,
    skip: i32,
) {
    setup_menu(menu, text, field, index, skip);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_check_menu(
    menu: i32,
    text: *mut *const c_char,
    selection: *mut c_char,
    field: i64,
    index: i32,
) -> i32 {
    check_menu(menu, text, selection, field, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_do_menu(text: *mut *const c_char) -> i32 {
    do_menu(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_main_menu(timeout: u64) -> i32 {
    main_menu(timeout)
}

/// A NUL-terminated string from a C pointer, for the harness's text arrays.
pub unsafe fn cstr(ptr: *const c_char) -> String {
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}
