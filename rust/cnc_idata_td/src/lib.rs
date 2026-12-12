//! `InfantryTypeClass` from `TIBERIANDAWN/IDATA.CPP` / `TYPE.H` (Tiberian
//! Dawn).
//!
//! The infantry-type table: twenty static records and their DO-control
//! tables, the twenty-seven-argument constructor, `From_Name`, `One_Time`,
//! `Init`, the two creation routines, `Occupy_List`, `Who_Can_Build_Me` and
//! `Full_Name`. The closure is flattened in
//! `cpp/extracted/idata_td/idatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` / `TechnoTypeClass` bases, the `InfantryType` /
//! `WeaponType` / `MPHType` / `ArmorType` / `StructType` / `MissionType` /
//! `DirType` / `HousesType` / `TheaterType` / `DoType` enumerations, the
//! `Weapons` table, the recorder `InfantryClass` / `HouseClass` /
//! `BuildingClass`, `Map`, `MixFileClass::Retrieve`, `_makepath`, `stricmp`,
//! `Theaters` and `LastTheater`. See `tools/prepare_idata_td.py` for the
//! pinned values.
//!
//! The translation is `src/generated.rs`; `generated/idata_td.raw.rs` is the
//! raw cpp2rust output it was produced from.

#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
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

use std::ffi::c_char;

/// The number of `i64`s in [`snapshot`]: the flattened
/// `AbstractTypeClass` / `ObjectTypeClass` / `TechnoTypeClass` prefix
/// (`TYPE.H:232-620`), the derived fields (`TYPE.H:1074-1160`) and the 34
/// three-word `DoInfoStruct` entries, omitting the `IniName` array.
pub const SNAPSHOT_LEN: usize = 147;

/// Force the translated statics (the twenty records and `Pointers`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `InfantryTypeClass::As_Reference` (`TYPE.H:1139-1141`).
///
/// # Safety
/// `type_` must be a valid `InfantryType` index.
pub unsafe fn as_reference(type_: InfantryType) -> *const InfantryTypeClass {
    generated::InfantryTypeClass::As_Reference(type_)
}

/// `InfantryTypeClass::From_Name` (`IDATA.CPP:1966-1984`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> InfantryType {
    unsafe { generated::InfantryTypeClass::From_Name(name) }
}

/// `InfantryTypeClass::One_Time` (`IDATA.CPP:1994-2035`).
pub fn one_time() {
    init();
    unsafe { generated::InfantryTypeClass::One_Time() }
}

/// `InfantryTypeClass::Init` (`IDATA.CPP:2045-2075`).
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::InfantryTypeClass::Init(theater) }
}

/// `InfantryTypeClass::Create_One_Of` (`IDATA.CPP:1823-1826`).
///
/// # Safety
/// `unit` must be live and `house` point at the shipped `HouseClass`.
pub unsafe fn create_one_of(
    unit: *const InfantryTypeClass,
    house: *mut HouseClass,
) -> *mut ObjectClass {
    generated::InfantryTypeClass::Create_One_Of(unit, house)
}

/// `InfantryTypeClass::Create_And_Place` (`IDATA.CPP:1847-1860`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn create_and_place(
    unit: *const InfantryTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    generated::InfantryTypeClass::Create_And_Place(unit, cell, house)
}

/// `InfantryTypeClass::Occupy_List` (`IDATA.CPP:1880-1885`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn occupy_list(unit: *const InfantryTypeClass) -> *const i16 {
    generated::InfantryTypeClass::Occupy_List(unit, false)
}

/// `InfantryTypeClass::Who_Can_Build_Me` (`IDATA.CPP:2107-2126`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn who_can_build_me(
    unit: *const InfantryTypeClass,
    intheory: bool,
    legal: bool,
    house: HousesType,
) -> *mut BuildingClass {
    generated::InfantryTypeClass::Who_Can_Build_Me(unit, intheory, legal, house)
}

/// `InfantryTypeClass::Full_Name` (`IDATA.CPP:2147-2154`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn full_name(unit: *const InfantryTypeClass) -> i32 {
    generated::InfantryTypeClass::Full_Name(unit)
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `unit` must be live.
pub unsafe fn ini_name(unit: *const InfantryTypeClass) -> *const c_char {
    (*unit).IniName.as_ptr()
}

/// The shipped `ImageData` token of a table entry.
///
/// # Safety
/// `unit` must be live.
pub unsafe fn image_data(unit: *const InfantryTypeClass) -> usize {
    (*unit).ImageData as usize
}

/// The shipped `CameoData` token of a table entry.
///
/// # Safety
/// `unit` must be live.
pub unsafe fn cameo_data(unit: *const InfantryTypeClass) -> usize {
    (*unit).CameoData as usize
}

/// Clear every `ImageData` / `CameoData` token (test support; the shipped
/// `One_Time` overwrites them).
///
/// # Safety
/// The table must be live.
pub unsafe fn clear_image_data() {
    init();
    let mut index: i32 = 0;
    while index < generated::InfantryType_INFANTRY_COUNT as i32 {
        let unit = generated::InfantryTypeClass::As_Reference(index as InfantryType);
        let unit = unit.cast_mut();
        (*unit).ImageData = std::ptr::null();
        (*unit).CameoData = std::ptr::null();
        index += 1;
    }
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `unit` must be a live object.
pub unsafe fn snapshot(unit: *const InfantryTypeClass) -> [i64; SNAPSHOT_LEN] {
    let u = &*unit;
    let mut out = [0i64; SNAPSHOT_LEN];
    let mut at = 0usize;
    out[at] = u.Name as i64;
    at += 1;
    for value in [
        u.IsCrushable,
        u.IsStealthy,
        u.IsSelectable,
        u.IsLegalTarget,
        u.IsInsignificant,
        u.IsImmune,
        u.IsFlammable,
        u.IsSentient,
    ] {
        out[at] = value as i64;
        at += 1;
    }
    out[at] = u.Armor as i64;
    at += 1;
    out[at] = u.MaxStrength as i64;
    at += 1;
    out[at] = (u.ImageData as usize != 0) as i64;
    at += 1;
    out[at] = (u.RadarIcon as usize != 0) as i64;
    at += 1;
    for value in [
        u.IsLeader,
        u.IsScanner,
        u.IsNominal,
        u.IsTheater,
        u.IsTurretEquipped,
        u.IsTwoShooter,
        u.IsRepairable,
        u.IsBuildable,
        u.IsCrew,
        u.IsTransporter,
    ] {
        out[at] = value as i64;
        at += 1;
    }
    out[at] = u.SightRange as i64;
    at += 1;
    out[at] = u.Cost as i64;
    at += 1;
    out[at] = u.Scenario as i64;
    at += 1;
    out[at] = u.Level as i64;
    at += 1;
    out[at] = u.Pre as i64;
    at += 1;
    out[at] = u.Risk as i64;
    at += 1;
    out[at] = u.Reward as i64;
    at += 1;
    out[at] = u.MaxSpeed as i64;
    at += 1;
    out[at] = u.MaxAmmo as i64;
    at += 1;
    out[at] = u.Ownable as i64;
    at += 1;
    out[at] = (u.CameoData as usize != 0) as i64;
    at += 1;
    out[at] = u.Primary as i64;
    at += 1;
    out[at] = u.Secondary as i64;
    at += 1;
    for value in [
        u.IsFemale,
        u.IsCrawling,
        u.IsCapture,
        u.IsFraidyCat,
        u.IsCivilian,
        u.IsAvoidingTiberium,
    ] {
        out[at] = value as i64;
        at += 1;
    }
    out[at] = u.Type as i64;
    at += 1;
    out[at] = u.FireLaunch as i64;
    at += 1;
    out[at] = u.ProneLaunch as i64;
    at += 1;
    for control in &u.DoControls {
        out[at] = control.Frame as i64;
        at += 1;
        out[at] = control.Count as i64;
        at += 1;
        out[at] = control.Jump as i64;
        at += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// The creation / limbo recorders (`idatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_create() {
    unsafe {
        *generated::IdataCreateCalls_13_get_mut() = 0;
        *generated::IdataUnlimboCalls_16_get_mut() = 0;
        for index in 0..32 {
            generated::IdataCreateType_14_get_mut()[index] = 0;
            generated::IdataCreateHouse_15_get_mut()[index] = 0;
            generated::IdataUnlimboType_17_get_mut()[index] = 0;
            generated::IdataUnlimboCoord_18_get_mut()[index] = 0;
            generated::IdataUnlimboDir_19_get_mut()[index] = 0;
        }
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::IdataCreateCalls_13_get_mut() }
}

pub fn create_record(index: usize) -> (i32, i32) {
    unsafe {
        (
            generated::IdataCreateType_14_get_mut()[index],
            generated::IdataCreateHouse_15_get_mut()[index],
        )
    }
}

pub fn unlimbo_calls() -> i32 {
    unsafe { *generated::IdataUnlimboCalls_16_get_mut() }
}

pub fn unlimbo_record(index: usize) -> (i32, u32, i32) {
    unsafe {
        (
            generated::IdataUnlimboType_17_get_mut()[index],
            generated::IdataUnlimboCoord_18_get_mut()[index],
            generated::IdataUnlimboDir_19_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/idata_td_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `InfantryType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_as_reference(
    type_: InfantryType,
) -> *const InfantryTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_from_name(name: *const c_char) -> InfantryType {
    from_name(name)
}

/// # Safety
/// `unit` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_snapshot(
    unit: *const InfantryTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(unit);
    for (index, value) in values.iter().enumerate() {
        *out.add(index) = *value;
    }
    SNAPSHOT_LEN
}

#[no_mangle]
pub extern "C" fn cnc_idata_td_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_idata_td_init_theater(theater: TheaterType) {
    init_theater(theater)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_idata_td_occupy_list(unit: *const InfantryTypeClass) -> *const i16 {
    unsafe { occupy_list(unit) }
}

/// # Safety
/// `unit` must be live and `house` point at a `HouseClass`.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_create_one_of(
    unit: *const InfantryTypeClass,
    house: *mut HouseClass,
) -> *mut ObjectClass {
    create_one_of(unit, house)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_create_and_place(
    unit: *const InfantryTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(unit, cell, house)
}

#[no_mangle]
pub extern "C" fn cnc_idata_td_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_idata_td_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_idata_td_create_field(index: i32, field: i32) -> i32 {
    let (type_, house) = create_record(index as usize);
    if field == 0 {
        type_
    } else {
        house
    }
}

#[no_mangle]
pub extern "C" fn cnc_idata_td_unlimbo_calls() -> i32 {
    unlimbo_calls()
}

#[no_mangle]
pub extern "C" fn cnc_idata_td_unlimbo_field(index: i32, field: i32) -> i64 {
    let (type_, coord, dir) = unlimbo_record(index as usize);
    match field {
        0 => type_ as i64,
        1 => coord as i64,
        _ => dir as i64,
    }
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_full_name(unit: *const InfantryTypeClass) -> i32 {
    full_name(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_who_can_build_me(
    unit: *const InfantryTypeClass,
    intheory: bool,
    legal: bool,
    house: HousesType,
) -> *mut BuildingClass {
    who_can_build_me(unit, intheory, legal, house)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_ini_name(unit: *const InfantryTypeClass) -> *const c_char {
    ini_name(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_image_data(unit: *const InfantryTypeClass) -> usize {
    image_data(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_td_cameo_data(unit: *const InfantryTypeClass) -> usize {
    cameo_data(unit)
}
