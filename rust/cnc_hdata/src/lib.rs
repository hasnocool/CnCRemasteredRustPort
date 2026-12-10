//! `HouseTypeClass` from `REDALERT/HDATA.CPP` / `TYPE.H` -- the Red Alert
//! house-type table.
//!
//! `HDATA.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **271 own live lines**, its class set is
//! `['AbstractTypeClass', 'CCINIClass', 'HouseTypeClass']`, and its own bodies
//! are the twenty static house objects, the one constructor, `Init_Heap`,
//! `From_Name`, `One_Time`, `As_Reference`, `Remap_Table`, `Read_INI` and the
//! heap `operator new`/`delete`.
//!
//! `HouseTypeClass` derives from `AbstractTypeClass`, so the four base fields
//! are flattened into the translated struct (the shipped declaration order is
//! preserved) and the shipped base-constructor call is restored.
//!
//! **The shipped values are the whole risk.** Each static object pins its INI
//! name, text id, suffix, lemon, remap colour, voice prefix and seven 1.0
//! biases; `Init_Heap` copies them onto the fixed heap in house order;
//! `From_Name` is case-insensitive; `Read_INI` replaces all seven biases from
//! the database. A carried-over shape would still compile, so the differential
//! harness and the parity tests pin every one on both sides.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    AbstractTypeClass, CCINIClass, HouseTypeClass, HousesType, PlayerColorType, RTTIType,
    RemapControlType, TFixedIHeapClass,
};

use std::sync::Once;

/// `HOUSE_COUNT` (`DEFINES.H:680`).
pub const HOUSE_COUNT: usize = 20;
/// `PCOLOR_COUNT` (`DEFINES.H:1240`).
pub const PCOLOR_COUNT: usize = 11;
/// `RTTI_HOUSETYPE` (`DEFINES.H:420-445`).
pub const RTTI_HOUSETYPE: u8 = 12;

/// `_MAX_EXT` (`<stdlib.h>` on the shipped Win32 build).
pub const MAX_EXT: usize = 256;

static INIT: Once = Once::new();

/// The C++ statics are constructed before `main` and `INIT.CPP` calls
/// `HouseTypeClass::Init_Heap` during game initialisation. Rust has neither
/// ordering guarantee, so every entry point runs this once: the generated
/// statics' initialisers, then the shipped `Init_Heap`.
pub fn ensure_init() {
    INIT.call_once(|| unsafe {
        generated::__cpp2rust_init_globals();
        HouseTypeClass::Init_Heap();
    });
}

/// `HouseTypeClass::From_Name` (`HDATA.CPP:416-433`): the INI name to a house
/// number, case-insensitively; an unknown or null name is `HOUSE_NONE` (-1).
pub fn from_name(name: &std::ffi::CStr) -> i32 {
    ensure_init();
    unsafe { HouseTypeClass::From_Name(name.as_ptr()) as i32 }
}

/// `HouseTypeClass::As_Reference` (`HDATA.CPP:466-471`): the heap object for a
/// house number.
pub fn as_reference(house: i32) -> &'static HouseTypeClass {
    ensure_init();
    unsafe { &*HouseTypeClass::As_Reference(house as HousesType) }
}

/// `HouseTypeClass::Remap_Table` (`HDATA.CPP:489-492`).
pub fn remap_table(house: i32) -> &'static [u8; 256] {
    ensure_init();
    unsafe {
        let ptr = HouseTypeClass::Remap_Table(as_reference(house));
        &*(ptr as *const [u8; 256])
    }
}

/// `HouseTypeClass::One_Time` (`HDATA.CPP:450-452`): the shipped no-op.
pub fn one_time() {
    ensure_init();
    unsafe { HouseTypeClass::One_Time() }
}

/// `HouseTypeClass::Read_INI` (`HDATA.CPP:510-522`) on a copy of the heap
/// object, answering the seven biases and whether the section was present.
pub fn read_ini(house: i32, ini: &mut CCINIClass) -> (bool, [i32; 7]) {
    let mut copy = *as_reference(house);
    let present = unsafe { HouseTypeClass::Read_INI(&mut copy, ini) };
    (
        present,
        [
            copy.FirepowerBias,
            copy.GroundspeedBias,
            copy.AirspeedBias,
            copy.ArmorBias,
            copy.ROFBias,
            copy.CostBias,
            copy.BuildSpeedBias,
        ],
    )
}

/// The fixed-point raw values `Read_INI` stores, in shipped field order.
pub fn biases(house: i32) -> [i32; 7] {
    let h = as_reference(house);
    [
        h.FirepowerBias,
        h.GroundspeedBias,
        h.AirspeedBias,
        h.ArmorBias,
        h.ROFBias,
        h.CostBias,
        h.BuildSpeedBias,
    ]
}

/// The suffix bytes without the NUL padding.
pub fn suffix(house: i32) -> &'static [u8] {
    let h = as_reference(house);
    let bytes =
        unsafe { std::slice::from_raw_parts(h.Suffix.as_ptr() as *const u8, h.Suffix.len()) };
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

/// The INI name as a byte slice.
pub fn ini_name(house: i32) -> &'static [u8] {
    let h = as_reference(house);
    let bytes =
        unsafe { std::slice::from_raw_parts(h.IniName.as_ptr() as *const u8, h.IniName.len()) };
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

/// An empty `CCINIClass`, the state `CCINIClass(void)` leaves (`Count` 0).
pub fn new_ini() -> CCINIClass {
    unsafe { std::mem::zeroed() }
}

/// `CCINIClass::Put_Fixed`, the harness's database writer.
pub fn ini_put(ini: &mut CCINIClass, section: &std::ffi::CStr, entry: &std::ffi::CStr, value: i32) {
    unsafe {
        generated::CCINIClass::Put_Fixed(ini, section.as_ptr(), entry.as_ptr(), value);
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness links against.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_hdata_count() -> i32 {
    HOUSE_COUNT as i32
}

#[no_mangle]
pub extern "C" fn cnc_hdata_init_heap() {
    ensure_init();
}

#[no_mangle]
pub extern "C" fn cnc_hdata_house(index: i32) -> *const HouseTypeClass {
    ensure_init();
    as_reference(index) as *const HouseTypeClass
}

#[no_mangle]
pub unsafe extern "C" fn cnc_hdata_from_name(name: *const std::ffi::c_char) -> i32 {
    ensure_init();
    HouseTypeClass::From_Name(name) as i32
}

#[no_mangle]
pub extern "C" fn cnc_hdata_remap_table(index: i32) -> *const u8 {
    remap_table(index).as_ptr()
}

#[no_mangle]
pub extern "C" fn cnc_hdata_sizeof_house() -> usize {
    std::mem::size_of::<HouseTypeClass>()
}

#[no_mangle]
pub extern "C" fn cnc_hdata_sizeof_base() -> usize {
    std::mem::size_of::<AbstractTypeClass>()
}

#[no_mangle]
pub extern "C" fn cnc_hdata_house_count_field() -> i32 {
    (*as_reference(0)).House as i32
}

/// Run `Read_INI` on a copy; `out` receives the seven raw biases.
#[no_mangle]
pub unsafe extern "C" fn cnc_hdata_read_ini(
    index: i32,
    ini: *mut CCINIClass,
    out: *mut i32,
) -> i32 {
    let (present, values) = read_ini(index, &mut *ini);
    if !out.is_null() {
        for (i, value) in values.iter().enumerate() {
            *out.add(i) = *value;
        }
    }
    present as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_hdata_ini_zero(ini: *mut CCINIClass) {
    std::ptr::write_bytes(ini as *mut u8, 0, std::mem::size_of::<CCINIClass>());
}

#[no_mangle]
pub unsafe extern "C" fn cnc_hdata_ini_put_fixed(
    ini: *mut CCINIClass,
    section: *const std::ffi::c_char,
    entry: *const std::ffi::c_char,
    value: i32,
) {
    generated::CCINIClass::Put_Fixed(ini, section, entry, value);
}
