//! The map-selection screen -- `TIBERIANDAWN/MAPSEL.CPP`, translated.
//!
//! Measured under shipped defines: **785 own live lines**; the `*Class`
//! set reached is `CCFileClass`, `GraphicBufferClass`,
//! `GraphicViewPortClass`, `MixFileClass`, `MultiStagePrintClass` and
//! `ScorePrintClass`. The unit's five functions are all live:
//!
//! * `Map_Selection` runs the whole animated country-pick sequence: it
//!   early-returns for the terminal scenarios (GDI 15, Nod 13) and when
//!   `CountryArray[scenario].Choices[ScenDir]` is 0, queues
//!   `THEME_MAP1`, plays the grey-earth/globe/progress animations with
//!   the shipped sample cues at their shipped frames, prints the
//!   GDI/Nod headers, dissolves in the two territory advances, cycles
//!   the crosshairs, then waits for a `KN_LMOUSE` click whose
//!   `SysMemPage` pixel (mouse/2) matches a `CountryColor` (with the
//!   Egypt `0xA0` hack), sets `ScenVar`/`ScenDir` from the chosen
//!   column, highlights the country shape and calls
//!   `Print_Statistics`.
//! * `Print_Statistics` lays out the GDI or Nod country card (with the
//!   Egypt index hacks) and waits for a key press or `ControlQ`.
//! * `Cycle_Call_Back_Delay` rotates palette entries 249..254 every
//!   fourth tick and pushes the palette.
//! * `LowMedHiStr` thresholds at 30/70.
//! * `Bit_It_In_Scale` shuffles the x/y indexes with `IRandom` and
//!   copies the source block row by row (plus the optional dagger
//!   wedge); `Bit_It_In` forwards with no seen page.
//!
//! `cpp/extracted/mapsel_td/mapsel_tdstub.h` supplies the measured
//! closure: real pixel buffers (so the shuffle copy is the shipped
//! arithmetic), the animation/mix/sample/palette/font layer, the
//! keyboard/mouse/timer/RNG devices, and the player/scenario globals --
//! all as recorders in `mapsel_tdstub.cpp` (C++) and in the translated
//! stub. `Alloc_Object` registers score prints in `ScoreObjs`; each
//! `Call_Back_Delay` retires the oldest, the scripted lifetime both
//! sides share. The shipped constants are pinned from the TD headers
//! (`HOUSE_GOOD` 0, `SCEN_DIR_EAST` 0, `THEME_MAP1` 36, `TBLACK` 0,
//! `BLACK` 12, `KN_LMOUSE` 0x1001, `FADE_PALETTE_MEDIUM` 15,
//! `MAXSCOREOBJS` 8, and the `TXT_MAP_*` ids from `CONQUER.H`).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::c_void;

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
    CNC_MapselTD_Event, CNC_MapselTD_Record as Record, GraphicBufferClass, GraphicViewPortClass,
};

/// `WIN32LIB/WWSTD.H` colors.
pub const TBLACK: i32 = 0;
pub const BLACK: i32 = 12;
/// `DEFINES.H` houses and scenario enums.
pub const HOUSE_GOOD: i32 = 0;
pub const HOUSE_BAD: i32 = 1;
pub const SCEN_DIR_NONE: i32 = -1;
pub const SCEN_DIR_EAST: i32 = 0;
pub const SCEN_DIR_WEST: i32 = 1;
pub const SCEN_VAR_NONE: i32 = -1;
pub const SCEN_VAR_A: i32 = 0;
pub const SCEN_VAR_B: i32 = 1;
pub const SCEN_VAR_C: i32 = 2;
/// `DEFINES.H` themes.
pub const THEME_NONE: i32 = -1;
pub const THEME_MAP1: i32 = 36;
/// `DEFINES.H`: `TIMER_SECOND` 60, medium fade `TIMER_SECOND/4`.
pub const TIMER_SECOND: i32 = 60;
pub const FADE_PALETTE_MEDIUM: i32 = 15;
/// `SCORE.H`.
pub const MAXSCOREOBJS: i32 = 8;
/// `WIN32LIB/KEYBOARD.H`: `VK_LBUTTON` 1 | `WWKEY_VK_BIT` 0x1000.
pub const KN_LMOUSE: i32 = 0x1001;

// ---------------------------------------------------------------------------
// The recorder and the scripted environment (the translated stub).
// ---------------------------------------------------------------------------

/// The recorder's current value.
pub fn record() -> Record {
    unsafe { std::ptr::read(generated::cnc_mapsel_td_record_ptr()) }
}

/// Clear the recorder and reinstall the scripted devices.
pub fn reset() {
    unsafe {
        generated::cnc_mapsel_td_init_player();
        generated::cnc_mapsel_td_record_reset();
    }
}

/// Set the player house id (`HOUSE_GOOD` 0 / `HOUSE_BAD` 1).
pub fn set_house(house: i32) {
    unsafe {
        generated::cnc_mapsel_td_init_player();
        generated::cnc_mapsel_td_set_house(house);
    }
}

/// Set the scenario number the selection starts from.
pub fn set_scenario(scenario: i32) {
    unsafe { generated::cnc_mapsel_td_set_scenario(scenario) }
}

/// Set `ScenDir` (`SCEN_DIR_EAST` 0 / `SCEN_DIR_WEST` 1).
pub fn set_scen_dir(dir: i32) {
    unsafe { generated::cnc_mapsel_td_set_scen_dir(dir) }
}

/// Put the scripted mouse at `x, y`.
pub fn set_mouse(x: i32, y: i32) {
    unsafe { generated::cnc_mapsel_td_set_mouse(x, y) }
}

/// Set the scripted mouse-button state `Get_Mouse_State` reads.
pub fn set_mouse_state(state: i32) {
    unsafe { generated::cnc_mapsel_td_set_mouse_state(state) }
}

/// Arm a key press to become pending after `clears` `Keyboard::Clear`
/// calls (the selection click, which shipped clears would eat).
pub fn arm_click_after_clears(clears: i32, key: i32) {
    unsafe { generated::cnc_mapsel_td_arm_click_after_clears(clears, key) }
}

/// Set the `ControlQ` quit flag `Print_Statistics` waits on.
pub fn set_control_q(value: i32) {
    unsafe { generated::cnc_mapsel_td_set_control_q(value) }
}

/// Set the countdown the `CountDownTimer.Time()` wait reads.
pub fn set_countdown(value: i32) {
    unsafe { generated::cnc_mapsel_td_set_countdown(value) }
}

/// Reseed the stub `IRandom` LCG the shuffle reads.
pub fn reset_rng(seed: u32) {
    unsafe { generated::cnc_mapsel_td_reset_rng(seed) }
}

/// Set the pixel `Load_Uncompress` plants for the selection click.
pub fn set_click_pixel(x: i32, y: i32, color: i32) {
    unsafe { generated::cnc_mapsel_td_set_click_pixel(x, y, color) }
}

/// Queue a key press.
pub fn push_key(key: i32) {
    unsafe { generated::cnc_mapsel_td_push_key(key) }
}

/// The `ScenDir` the selection left behind.
pub fn scen_dir() -> i32 {
    unsafe { generated::cnc_mapsel_td_scen_dir() }
}

/// The `ScenVar` the selection left behind.
pub fn scen_var() -> i32 {
    unsafe { generated::cnc_mapsel_td_scen_var() }
}

// ---------------------------------------------------------------------------
// Buffers.
// ---------------------------------------------------------------------------

/// A fresh pixel buffer (`new GraphicBufferClass(w, h)`). Release with
/// [`free_buffer`].
pub fn new_buffer(w: i32, h: i32) -> *mut GraphicBufferClass {
    unsafe { generated::cnc_mapsel_td_new_buffer(w, h) }
}

/// Release a buffer from [`new_buffer`].
pub unsafe fn free_buffer(buffer: *mut GraphicBufferClass) {
    generated::cnc_mapsel_td_free_buffer(buffer);
}

/// Write one pixel.
pub fn buffer_set_pixel(buffer: *mut GraphicBufferClass, x: i32, y: i32, color: i32) {
    unsafe {
        generated::GraphicViewPortClass::Put_Pixel(
            buffer as *mut GraphicViewPortClass,
            x,
            y,
            color,
        );
    }
}

/// Read one pixel.
pub fn buffer_get_pixel(buffer: *mut GraphicBufferClass, x: i32, y: i32) -> i32 {
    unsafe { generated::GraphicViewPortClass::Get_Pixel(buffer as *mut GraphicViewPortClass, x, y) }
}

/// The buffer width.
pub fn buffer_width(buffer: *mut GraphicBufferClass) -> i32 {
    unsafe { (*buffer).Width }
}

/// The buffer height.
pub fn buffer_height(buffer: *mut GraphicBufferClass) -> i32 {
    unsafe { (*buffer).Height }
}

// ---------------------------------------------------------------------------
// The translated unit.
// ---------------------------------------------------------------------------

/// `Map_Selection` -- `MAPSEL.CPP:210`.
pub fn map_selection() {
    unsafe { generated::Map_Selection_27() }
}

/// `Print_Statistics` -- `MAPSEL.CPP:817`.
pub fn print_statistics(country: i32, xpos: i32, ypos: i32) {
    unsafe { generated::Print_Statistics_65(country, xpos, ypos) }
}

/// `Cycle_Call_Back_Delay` -- `MAPSEL.CPP:1137`. `pal` is a 768-byte
/// palette; entries 249..254 rotate every fourth tick.
pub fn cycle_call_back_delay(time: i32, pal: *mut u8) {
    unsafe { generated::Cycle_Call_Back_Delay_57(time, pal) }
}

/// `LowMedHiStr` -- `MAPSEL.CPP:1166`: `<30`, `<70`, else.
pub fn low_med_hi_str(percentage: i32) -> i32 {
    unsafe { generated::LowMedHiStr_76(percentage) }
}

/// `Bit_It_In_Scale` -- `MAPSEL.CPP:1205`.
pub fn bit_it_in_scale(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    src: *mut GraphicBufferClass,
    dest: *mut GraphicBufferClass,
    delay: i32,
    dagger: i32,
) {
    unsafe {
        generated::Bit_It_In_Scale_40(x, y, w, h, src, dest, std::ptr::null_mut(), delay, dagger)
    }
}

/// `Bit_It_In` -- `MAPSEL.CPP:1270`.
pub fn bit_it_in(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    src: *mut GraphicBufferClass,
    dest: *mut GraphicBufferClass,
    delay: i32,
    dagger: i32,
) {
    unsafe { generated::Bit_It_In_80(x, y, w, h, src, dest, delay, dagger) }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness calls.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_map_selection() {
    map_selection();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_print_statistics(country: i32, xpos: i32, ypos: i32) {
    print_statistics(country, xpos, ypos);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_cycle(time: i32, pal: *mut u8) {
    if !pal.is_null() {
        cycle_call_back_delay(time, pal);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_low_med_hi(percentage: i32) -> i32 {
    low_med_hi_str(percentage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_bit_it_in_scale(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    src: *mut c_void,
    dest: *mut c_void,
    delay: i32,
    dagger: i32,
) {
    if src.is_null() || dest.is_null() {
        return;
    }
    bit_it_in_scale(
        x,
        y,
        w,
        h,
        src as *mut GraphicBufferClass,
        dest as *mut GraphicBufferClass,
        delay,
        dagger,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_bit_it_in(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    src: *mut c_void,
    dest: *mut c_void,
    delay: i32,
    dagger: i32,
) {
    if src.is_null() || dest.is_null() {
        return;
    }
    bit_it_in(
        x,
        y,
        w,
        h,
        src as *mut GraphicBufferClass,
        dest as *mut GraphicBufferClass,
        delay,
        dagger,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_new_buffer(w: i32, h: i32) -> *mut c_void {
    new_buffer(w, h) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_free_buffer(buffer: *mut c_void) {
    if !buffer.is_null() {
        free_buffer(buffer as *mut GraphicBufferClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_buffer_set_pixel(
    buffer: *mut c_void,
    x: i32,
    y: i32,
    color: i32,
) {
    if !buffer.is_null() {
        buffer_set_pixel(buffer as *mut GraphicBufferClass, x, y, color);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_buffer_get_pixel(
    buffer: *mut c_void,
    x: i32,
    y: i32,
) -> i32 {
    if buffer.is_null() {
        return 0;
    }
    buffer_get_pixel(buffer as *mut GraphicBufferClass, x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_buffer_width(buffer: *mut c_void) -> i32 {
    if buffer.is_null() {
        return 0;
    }
    buffer_width(buffer as *mut GraphicBufferClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_buffer_height(buffer: *mut c_void) -> i32 {
    if buffer.is_null() {
        return 0;
    }
    buffer_height(buffer as *mut GraphicBufferClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_record() -> *const Record {
    generated::cnc_mapsel_td_record_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_record_reset() {
    reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_house(house: i32) {
    set_house(house);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_scenario(scenario: i32) {
    set_scenario(scenario);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_scen_dir(dir: i32) {
    set_scen_dir(dir);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_mouse_state(state: i32) {
    set_mouse_state(state);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_arm_click_after_clears(clears: i32, key: i32) {
    arm_click_after_clears(clears, key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_control_q(value: i32) {
    set_control_q(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_countdown(value: i32) {
    set_countdown(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_reset_rng(seed: u32) {
    reset_rng(seed);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_set_click_pixel(x: i32, y: i32, color: i32) {
    set_click_pixel(x, y, color);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_push_key(key: i32) {
    push_key(key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_scen_dir() -> i32 {
    scen_dir()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_td_scen_var() -> i32 {
    scen_var()
}
