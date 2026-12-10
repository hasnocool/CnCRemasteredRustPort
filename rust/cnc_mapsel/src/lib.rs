//! The map-selection screen -- `REDALERT/MAPSEL.CPP`, translated.
//!
//! Measured, the unit is **110 own live lines** and reaches exactly three
//! classes: `CDTimerClass`, `PaletteClass` and `SystemTimerClass`. What is
//! left of the screen after preprocessing is small and exact:
//!
//! * `Map_Selection` is `return NULL;` -- the whole selection UI is inside the
//!   shipped `#if (0)`. The translation keeps that live body and the dead block
//!   stays dead in `cpp/extracted/mapsel/mapsel.cpp`.
//! * `Mouse_Over_Spot` walks the shipped 2x14x3 point table and tests the
//!   cursor, divided by `RESFACTOR` = 2, against a 12x10 box per slot.
//! * `Cycle_Call_Back_Delay` pulses palette entry 254 between `0x20` and
//!   `150` in steps of 20, once per `TIMER_SECOND/6` ticks, by copying
//!   `GamePalette[WHITE]` and adjusting it toward `BlackColor`.
//! * `Set_Mouse` maps the cursor shape to the animation window: the normal
//!   cursor is `(0,1,0,0,0)`, everything else `(21,8,4,14,11)`.
//!
//! The closure is `mapselstub.h`: the two timer templates with the shipped
//! `FTIMER.H` bodies, `PaletteClass`/`RGBClass` with the shipped `Adjust`
//! body, `GamePalette`/`BlackColor`, and the cursor/delay reads. `Set` is a
//! recorder -- its shipped body fades and pushes through DirectDraw, which is
//! not this unit's arithmetic, so the push count and the palette contents are
//! what the differential harness compares.
//!
//! The environment the C++ side records in `mapselstub.cpp` is recorded here
//! too, so both sides can be driven through the same tick, cursor and delay
//! sequence.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    include!("generated.rs");
}

pub use generated::*;

/// `DEFINES.H:222`: the Win32 build's cursor multiplier.
pub const RESFACTOR: i32 = 2;

/// `DEFINES.H:3116`: the tick rate the pulse timer is divided from.
pub const TIMER_SECOND: i32 = 60;

// ---------------------------------------------------------------------------
// The recorded environment (`mapselstub.cpp`'s `CNC_Mapsel_Input`, per side).
// ---------------------------------------------------------------------------

static mut SYSTEM_TICK: i32 = 0;
static mut MOUSE_X: i32 = 0;
static mut MOUSE_Y: i32 = 0;
static mut DELAY_CALLS: i32 = 0;
static mut DELAY_TOTAL: i32 = 0;

/// The tick the countdown timer reads.
pub(crate) fn system_tick() -> i32 {
    unsafe { SYSTEM_TICK }
}

/// The cursor the hit test reads (`WIN32LIB/MOUSE.H:120-121`).
pub(crate) fn get_mouse_x() -> i32 {
    unsafe { MOUSE_X }
}

/// The cursor the hit test reads (`WIN32LIB/MOUSE.H:120-121`).
pub(crate) fn get_mouse_y() -> i32 {
    unsafe { MOUSE_Y }
}

/// `FUNCTION.H:928`'s frame pump, counted rather than slept.
pub(crate) fn call_back_delay(time: i32) {
    unsafe {
        DELAY_CALLS += 1;
        DELAY_TOTAL += time;
    }
}

/// Put the recorded cursor at `x, y`.
pub fn set_mouse_position(x: i32, y: i32) {
    unsafe {
        MOUSE_X = x;
        MOUSE_Y = y;
    }
}

/// The recorded cursor.
pub fn mouse_position() -> (i32, i32) {
    unsafe { (MOUSE_X, MOUSE_Y) }
}

/// Set the tick the countdown timer reads.
pub fn set_system_tick(tick: i32) {
    unsafe { SYSTEM_TICK = tick }
}

/// The tick the countdown timer reads.
pub fn system_tick_value() -> i32 {
    unsafe { SYSTEM_TICK }
}

/// Clear the recorded delay pump.
pub fn reset_delays() {
    unsafe {
        DELAY_CALLS = 0;
        DELAY_TOTAL = 0;
    }
}

/// How many times `Call_Back_Delay` was called.
pub fn delay_calls() -> i32 {
    unsafe { DELAY_CALLS }
}

/// The total the recorded delay calls were asked to wait.
pub fn delay_total() -> i32 {
    unsafe { DELAY_TOTAL }
}

// ---------------------------------------------------------------------------
// The translated unit.
// ---------------------------------------------------------------------------

/// `Map_Selection` -- `MAPSEL.CPP:96-101`: the whole selection UI is `#if (0)`,
/// so the live body returns `NULL`.
pub fn map_selection() -> *const std::ffi::c_char {
    unsafe { generated::Map_Selection_8() }
}

/// `Mouse_Over_Spot` -- `MAPSEL.CPP:315-334`.
pub fn mouse_over_spot(house: i32, scenario: i32) -> i32 {
    unsafe { generated::Mouse_Over_Spot_9(house, scenario) }
}

/// `Set_Mouse` -- `MAPSEL.CPP:373-401`. The cursor shape is a `MouseType`
/// (`DEFINES.H:2590`); only `MOUSE_NORMAL` is special-cased.
pub fn set_mouse(
    shape: u8,
    start: &mut i32,
    count: &mut i32,
    delay: &mut i32,
    xspot: &mut i32,
    yspot: &mut i32,
) {
    unsafe {
        generated::Set_Mouse_17(shape, start, count, delay, xspot, yspot);
    }
}

/// A `PaletteClass` object (`PALETTEC.H:45-77`), the object
/// `Cycle_Call_Back_Delay` mutates.
#[derive(Clone)]
pub struct MapPalette {
    raw: generated::PaletteClass,
}

impl Default for MapPalette {
    fn default() -> Self {
        Self::new()
    }
}

impl MapPalette {
    /// A zeroed palette. The shipped default constructor leaves the array
    /// uninitialised; the stub zeroes it so both sides start equal.
    pub fn new() -> Self {
        Self {
            raw: <generated::PaletteClass as Default>::default(),
        }
    }

    /// How many times the unit pushed the palette (`Set`).
    pub fn set_calls(&self) -> i32 {
        self.raw.SetCalls
    }

    /// The three guns of one colour index.
    pub fn color(&self, index: usize) -> (u8, u8, u8) {
        unsafe {
            let rgb =
                &*generated::PaletteClass::operator_index_3(&raw const self.raw, index as u32);
            (rgb.Red, rgb.Green, rgb.Blue)
        }
    }
}

/// `Cycle_Call_Back_Delay` -- `MAPSEL.CPP:336-371`.
pub fn cycle_call_back_delay(time: i32, pal: &mut MapPalette) {
    unsafe { generated::Cycle_Call_Back_Delay_12(time, &mut pal.raw) }
}

/// A point from the shipped `MapCoords` table, if the slot is a real one.
pub fn map_point(house: usize, scenario: usize, selection: usize) -> Option<(i32, i32)> {
    unsafe {
        let table = generated::MapCoords_6_get();
        let point = &table[house][scenario][selection];
        if point.x == -1 {
            None
        } else {
            Some((point.x, point.y))
        }
    }
}

/// Set `GamePalette[index]` from the 8-bit guns, through the shipped
/// `RGBClass` constructor (which scales them to the 0..63 gun range).
pub fn set_game_palette_entry(index: u32, red: u8, green: u8, blue: u8) {
    unsafe {
        let slot =
            generated::PaletteClass::operator_index_2(&raw mut generated::GamePalette_1, index);
        generated::RGBClass::construct_1(slot, red, green, blue);
    }
}

/// Zero the game palette.
pub fn reset_game_palette() {
    unsafe {
        for index in 0..256u32 {
            let slot =
                generated::PaletteClass::operator_index_2(&raw mut generated::GamePalette_1, index);
            (*slot).Red = 0;
            (*slot).Green = 0;
            (*slot).Blue = 0;
        }
    }
}

/// Reset the unit's three function statics -- the pulse timer, the up flag and
/// the pulse value -- to their shipped initial state. The recorded cursor,
/// tick and delay counters are separate and stay put.
pub fn reset_state() {
    unsafe {
        generated::CDTimerClass_SystemTimerClass_::construct_1(generated::_ftimer_13_get_mut(), 0);
        *generated::_up_14_get_mut() = false;
        *generated::val_15_get_mut() = 255;
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness calls.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_map_selection() -> *const std::ffi::c_char {
    generated::Map_Selection_8()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_mouse_over_spot(house: i32, scenario: i32) -> i32 {
    generated::Mouse_Over_Spot_9(house, scenario)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_new_palette() -> *mut std::ffi::c_void {
    Box::into_raw(Box::new(MapPalette::new())) as *mut std::ffi::c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_free_palette(palette: *mut std::ffi::c_void) {
    if !palette.is_null() {
        drop(Box::from_raw(palette as *mut MapPalette));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_cycle(time: i32, palette: *mut std::ffi::c_void) {
    if palette.is_null() {
        return;
    }
    generated::Cycle_Call_Back_Delay_12(time, &mut (*(palette as *mut MapPalette)).raw);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_palette_set_calls(palette: *const std::ffi::c_void) -> i32 {
    if palette.is_null() {
        return 0;
    }
    (*(palette as *const MapPalette)).raw.SetCalls
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_palette_color(
    palette: *const std::ffi::c_void,
    index: u32,
    out: *mut u8,
) {
    if palette.is_null() || out.is_null() {
        return;
    }
    let rgb = &*generated::PaletteClass::operator_index_3(
        &raw const (*(palette as *const MapPalette)).raw,
        index,
    );
    *out.add(0) = rgb.Red;
    *out.add(1) = rgb.Green;
    *out.add(2) = rgb.Blue;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_set_mouse(
    shape: u32,
    start: *mut i32,
    count: *mut i32,
    delay: *mut i32,
    xspot: *mut i32,
    yspot: *mut i32,
) {
    generated::Set_Mouse_17(shape as u8, start, count, delay, xspot, yspot);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_set_mouse_position(x: i32, y: i32) {
    MOUSE_X = x;
    MOUSE_Y = y;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_set_tick(tick: i32) {
    SYSTEM_TICK = tick;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_reset_delays() {
    DELAY_CALLS = 0;
    DELAY_TOTAL = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_delay_calls() -> i32 {
    DELAY_CALLS
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_delay_total() -> i32 {
    DELAY_TOTAL
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_set_game_color(index: u32, red: u8, green: u8, blue: u8) {
    let slot = generated::PaletteClass::operator_index_2(&raw mut generated::GamePalette_1, index);
    generated::RGBClass::construct_1(slot, red, green, blue);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_reset_state() {
    reset_state();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapsel_reset_game_palette() {
    reset_game_palette();
}
