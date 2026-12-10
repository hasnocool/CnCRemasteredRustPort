//! `GScreenClass` -- `TIBERIANDAWN/GSCREEN.CPP`, translated.
//!
//! Measured: the unit is 105 own live lines and its four `*Class` names are
//! `GScreenClass` (the module), `GadgetClass` (the input list) and
//! `GraphicBufferClass`/`GraphicViewPortClass` (the display buffers).
//!
//! The body is the display base: the constructor (`:91-95`), `One_Time`
//! (`:108-123`: clears `Buttons` and allocates the 320x200 shadow page),
//! `Init`/`Init_Clear`/`Init_IO`/`Init_Theater` (`:140-204`),
//! `Flag_To_Redraw` (`:223-231`), `Input` (`:250-302`: keyboard check, the
//! scripted gadget dispatcher, page swap and `AI`), `Add_A_Button` /
//! `Remove_A_Button` (`:317-362`, `:377-382`), `Render` (`:404-444`) and
//! `Blit_Display` (`:496-521`).
//!
//! `cpp/extracted/gscreen_td/gscreenstub.h` supplies the de-virtualised
//! closure with the shipped `LINK.CPP`/`GADGET.CPP` bodies; the window layer,
//! the display pages, the map and the multiplayer message list are recorders
//! in `gscreenstub.cpp` (C++) and in the translated stub (Rust). The stub also
//! documents the closure adaptations: the pure mouse/save-load hooks are not
//! part of the live lines and are dropped from the extraction.
//!
//! The shipped constants are pinned from the Tiberian Dawn headers:
//! `THEATER_NONE` -1 (`DEFINES.H:305-333`), `KN_NONE` 0 and `KN_BUTTON`
//! 0x8000 (`WIN32LIB/KEYBOARD.H`), `LEFTPRESS` 1, `LEFTRELEASE` 4 and
//! `RIGHTPRESS` 0x10 (`GADGET.H:100,104`), `ICON_PIXEL_W` 24.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    CNC_GScreen_Record as Record, GScreenClass, GadgetClass, GraphicBufferClass,
    GraphicViewPortClass,
};

/// `DEFINES.H:305-333`.
pub const THEATER_NONE: i32 = -1;
/// `WIN32LIB/KEYBOARD.H`.
pub const KN_NONE: i32 = 0;
pub const KN_BUTTON: i32 = 0x8000;
/// `GADGET.H:100,104`.
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTRELEASE: u32 = 0x0004;
pub const RIGHTPRESS: u32 = 0x0010;
/// `DEFINES.H`: the tactical icon's pixel width.
pub const ICON_PIXEL_W: i32 = 24;
/// The three page labels the record uses.
pub const PAGE_SEEN: i32 = 0;
pub const PAGE_HID: i32 = 1;
pub const PAGE_HIDDEN: i32 = 2;
pub const PAGE_SHADOW: i32 = 3;

/// The recorder's current value.
pub fn record() -> Record {
    unsafe { std::ptr::read(generated::cnc_gscreen_record_ptr()) }
}

/// Clear the recorder and reinstall the page fixtures.
pub fn reset() {
    unsafe { generated::cnc_gscreen_record_reset() }
}

/// A fresh `GScreenClass` with the shipped constructor applied. The caller
/// owns the allocation and releases it with [`destroy`].
pub fn create() -> *mut GScreenClass {
    let page: *mut GScreenClass = Box::into_raw(Box::new(unsafe { std::mem::zeroed() }));
    unsafe {
        GScreenClass::construct(page);
    }
    page
}

/// Release a page returned by [`create`].
pub unsafe fn destroy(page: *mut GScreenClass) {
    if !page.is_null() {
        drop(Box::from_raw(page));
    }
}

/// A plain `GadgetClass` labelled for the record. The caller owns it and
/// releases it with [`destroy_gadget`].
pub fn make_gadget(id: u32, kind: u32, x: i32, y: i32, w: i32, h: i32) -> *mut GadgetClass {
    let gadget: *mut GadgetClass = Box::into_raw(Box::new(unsafe { std::mem::zeroed() }));
    unsafe {
        GadgetClass::construct_1(gadget, x, y, w, h, 0, 0);
        (*gadget).CNC_ID = id;
        (*gadget).CNC_Kind = kind;
    }
    gadget
}

/// Release a gadget returned by [`make_gadget`].
pub unsafe fn destroy_gadget(gadget: *mut GadgetClass) {
    if !gadget.is_null() {
        drop(Box::from_raw(gadget));
    }
}

/// The two private redraw flags, packed bit 0 = `IsToUpdate`, bit 1 =
/// `IsToRedraw`.
pub fn flags(page: *mut GScreenClass) -> i32 {
    unsafe { generated::cnc_gscreen_flags(page) }
}

/// The scripted key source.
pub fn push_key(key: i32) {
    unsafe { generated::cnc_gscreen_push_key(key) }
}

/// The scripted gadget input source.
pub fn push_input(key: i32) {
    unsafe { generated::cnc_gscreen_push_input(key) }
}

/// Point the seen buffer at a width (the blit path branches on `!= 320`).
pub fn set_seen_width(width: i32) {
    unsafe { generated::cnc_gscreen_set_seen_width(width) }
}

// ---------------------------------------------------------------------------
// C ABI: each shipped `GScreenClass` method, one entry point.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_create() -> *mut GScreenClass {
    create()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_destroy(page: *mut GScreenClass) {
    destroy(page);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_destroy_gadget(gadget: *mut GadgetClass) {
    destroy_gadget(gadget);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_one_time(page: *mut GScreenClass) {
    (*page).One_Time();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_init(page: *mut GScreenClass, theater: i32) {
    (*page).Init(theater);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_init_clear(page: *mut GScreenClass) {
    (*page).Init_Clear();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_init_io(page: *mut GScreenClass) {
    (*page).Init_IO();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_init_theater(page: *mut GScreenClass, theater: i32) {
    (*page).Init_Theater(theater);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_flag_to_redraw(page: *mut GScreenClass, complete: bool) {
    (*page).Flag_To_Redraw(complete);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_input(
    page: *mut GScreenClass,
    key: *mut i32,
    x: *mut i32,
    y: *mut i32,
) {
    (*page).Input(key, x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_add_button(
    page: *mut GScreenClass,
    gadget: *mut GadgetClass,
) {
    (*page).Add_A_Button(gadget);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_remove_button(
    page: *mut GScreenClass,
    gadget: *mut GadgetClass,
) {
    (*page).Remove_A_Button(gadget);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_render(page: *mut GScreenClass) {
    (*page).Render();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_blit_display() {
    GScreenClass::Blit_Display();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_flags(page: *const GScreenClass) -> i32 {
    generated::cnc_gscreen_flags(page)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_make_gadget(
    id: u32,
    kind: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> *mut GadgetClass {
    make_gadget(id, kind, x, y, w, h)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_record_reset() {
    generated::cnc_gscreen_record_reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_record() -> *const Record {
    generated::cnc_gscreen_record_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_push_key(key: i32) {
    generated::cnc_gscreen_push_key(key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_push_input(key: i32) {
    generated::cnc_gscreen_push_input(key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gscreen_td_set_seen_width(width: i32) {
    generated::cnc_gscreen_set_seen_width(width);
}

// ---------------------------------------------------------------------------
// Unit test: the crate is wired and the shipped constants are pinned.
// ---------------------------------------------------------------------------

#[test]
fn the_crate_is_wired() {
    let _ = GScreenClass::construct as *const () as usize;
    assert_eq!(ICON_PIXEL_W, 24);
}
