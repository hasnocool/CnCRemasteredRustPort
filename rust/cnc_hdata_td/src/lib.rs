//! `HouseTypeClass` from `TIBERIANDAWN/HDATA.CPP` / `TYPE.H` -- the Tiberian
//! Dawn house-type table.
//!
//! `HDATA.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **188 own live lines**, its class set is
//! `['HouseTypeClass']`, and its own bodies are the ten static house objects,
//! the one constructor, `From_Name`, `One_Time` and `As_Reference`.
//! `HouseTypeClass` has no base class, so nothing is flattened: `hdata.h`
//! carries `TYPE.H:137-225` verbatim. What the unit reaches from the umbrella
//! is only `HousesType`, `PlayerColorType`, the four text ids its statics pass
//! and the seven remap tables they point at; all of those live in
//! `cpp/extracted/hdata_td/hdatastub.h` and its `.cpp`.
//!
//! **The shipped values are the whole risk.** Each static object pins its INI
//! name, text id, suffix, lemon, radar colours, remap colour and table, voice
//! prefix and seven 1.0 biases. `One_Time` then casts the special house's
//! colours to `COLOR_BAD` 123 / `COLOR_BRIGHT_BAD` 127. A carried-over shape
//! would still compile, so the differential harness and the parity tests pin
//! every one on both sides.
//!
//! `stricmp` in `From_Name` is the MSVC CRT case-insensitive `char` compare;
//! the translation routes it at `cnc_support::libcshim::cnc_strcasecmp`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]

pub use cnc_support::{libcshim, postfix};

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

use std::ffi::c_char;
use std::sync::Once;

pub use generated::{HouseTypeClass, HousesType, PlayerColorType};
pub use generated::{
    HousesType_HOUSE_BAD, HousesType_HOUSE_COUNT, HousesType_HOUSE_FIRST, HousesType_HOUSE_GOOD,
    HousesType_HOUSE_JP, HousesType_HOUSE_MULTI1, HousesType_HOUSE_MULTI2, HousesType_HOUSE_MULTI3,
    HousesType_HOUSE_MULTI4, HousesType_HOUSE_MULTI5, HousesType_HOUSE_MULTI6,
    HousesType_HOUSE_NEUTRAL, HousesType_HOUSE_NONE, PlayerColorType_REMAP_BLUE,
    PlayerColorType_REMAP_FIRST, PlayerColorType_REMAP_GOLD, PlayerColorType_REMAP_GREEN,
    PlayerColorType_REMAP_LAST, PlayerColorType_REMAP_LTBLUE, PlayerColorType_REMAP_NONE,
    PlayerColorType_REMAP_ORANGE, PlayerColorType_REMAP_RED,
};

/// `HOUSE_COUNT` (`DEFINES.H:668`).
pub const HOUSE_COUNT: i32 = 10;

/// `REMAP_GOLD` (`DEFINES.H:687`) -- the remap colour of `HouseGood`.
pub const REMAP_GOLD: i32 = 0;
/// `REMAP_LTBLUE` (`DEFINES.H:689`).
pub const REMAP_LTBLUE: i32 = 1;
/// `REMAP_RED` (`DEFINES.H:690`).
pub const REMAP_RED: i32 = 2;
/// `REMAP_GREEN` (`DEFINES.H:691`).
pub const REMAP_GREEN: i32 = 3;
/// `REMAP_ORANGE` (`DEFINES.H:692`).
pub const REMAP_ORANGE: i32 = 4;
/// `REMAP_BLUE` (`DEFINES.H:694`).
pub const REMAP_BLUE: i32 = 5;

static INIT: Once = Once::new();

/// The C++ statics are constructed before `main` and `INIT.CPP` calls
/// `HouseTypeClass::One_Time` during game initialisation. Rust has neither
/// ordering guarantee, so every entry point runs this once: the generated
/// globals' initialisers, then the shipped `One_Time`.
pub fn ensure_init() {
    INIT.call_once(|| unsafe {
        generated::__cpp2rust_init_globals();
        generated::HouseTypeClass::One_Time();
    });
}

/// `HouseTypeClass::From_Name` (`HDATA.CPP:257-273`): the INI name to a house
/// number, case-insensitively; an unknown or null name is `HOUSE_NONE` (-1).
///
/// # Safety
/// `name` must be NUL-terminated when non-null.
pub unsafe fn from_name(name: *const c_char) -> i32 {
    ensure_init();
    unsafe { generated::HouseTypeClass::From_Name(name) as i32 }
}

/// `HouseTypeClass::As_Reference` (`HDATA.CPP:312-315`): the static object for
/// a house number.
///
/// # Safety
/// `house` must be in `HOUSE_GOOD`..`HOUSE_COUNT`.
pub unsafe fn as_reference(house: i32) -> *const HouseTypeClass {
    ensure_init();
    unsafe { generated::HouseTypeClass::As_Reference(house as c_char) }
}

/// `HouseTypeClass::One_Time` (`HDATA.CPP:284-292`): the special house takes
/// `COLOR_BAD` / `COLOR_BRIGHT_BAD`. Idempotent, and already part of
/// [`ensure_init`]; exposed because the shipped build calls it explicitly.
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn one_time() {
    ensure_init();
    unsafe { generated::HouseTypeClass::One_Time() }
}

/// The identity of each shipped remap table, in the order the harness names:
/// 0 Gold, 1 Red, 2 Blue, 3 Orange, 4 Green, 5 LtBlue, 6 None.
pub fn remap_data(id: i32) -> Option<&'static [u8; 256]> {
    Some(match id {
        0 => &generated::REMAP_GOLD,
        1 => &generated::REMAP_RED,
        2 => &generated::REMAP_BLUE,
        3 => &generated::REMAP_ORANGE,
        4 => &generated::REMAP_GREEN,
        5 => &generated::REMAP_LTBLUE,
        6 => &generated::REMAP_NONE,
        _ => return None,
    })
}

/// The address of a shipped remap table, for the C ABI's identity check.
pub fn remap_table(id: i32) -> *const u8 {
    match remap_data(id) {
        Some(table) => table.as_ptr(),
        None => std::ptr::null(),
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness links against.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_hdata_td_count() -> i32 {
    HOUSE_COUNT
}

#[no_mangle]
pub extern "C" fn cnc_hdata_td_sizeof_house() -> usize {
    std::mem::size_of::<HouseTypeClass>()
}

/// The static object for one house number; `null` outside the shipped range.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_hdata_td_house(index: i32) -> *const HouseTypeClass {
    if !(0..HOUSE_COUNT).contains(&index) {
        return std::ptr::null();
    }
    unsafe { as_reference(index) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_hdata_td_from_name(name: *const c_char) -> i32 {
    unsafe { from_name(name) }
}

#[no_mangle]
pub extern "C" fn cnc_hdata_td_one_time() {
    unsafe { one_time() }
}

#[no_mangle]
pub extern "C" fn cnc_hdata_td_remap_table(id: i32) -> *const u8 {
    remap_table(id)
}

/// The shipped constructor, writing into caller storage so the differential
/// can build the same object on both sides.
///
/// # Safety
/// `out` must be valid for a `HouseTypeClass` write; `ini`/`ext` must be
/// NUL-terminated (or null, as the shipped `strncpy` tolerates).
#[no_mangle]
pub unsafe extern "C" fn cnc_hdata_td_construct(
    out: *mut HouseTypeClass,
    house: i32,
    ini: *const c_char,
    fullname: i32,
    ext: *const c_char,
    lemon: i32,
    color: i32,
    bright_color: i32,
    remapcolor: i32,
    remap: *const u8,
    prefix: i8,
) {
    if out.is_null() {
        return;
    }
    unsafe {
        generated::HouseTypeClass::construct(
            out,
            house as c_char,
            ini,
            fullname,
            ext,
            lemon,
            color,
            bright_color,
            remapcolor as c_char,
            remap,
            prefix as c_char,
        );
    }
}
