//! `AircraftTypeClass` from `REDALERT/AADATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The aircraft-type table: 7 static records, the twenty-six-argument
//! constructor, the fixed heap `Init_Heap` copies them onto, the heap
//! `operator new`/`delete`, `One_Time`, `Init`, `As_Reference`. The closure is
//! flattened in `cpp/extracted/aadata/adatastub.h` -- the
//! `AbstractTypeClass` / `ObjectTypeClass` bases, the enumerations,
//! the bounded `TFixedIHeapClass<AircraftTypeClass>`, the name-token
//! `MFCD::Retrieve`, `_makepath`, `Theaters` and `fixed`. See
//! `tools/prepare_aadata.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/adata.raw.rs` is the raw
//! cpp2rust output it was produced from.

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

/// Force the translated statics (the 7 records and the heap).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `AircraftTypeClass::Init_Heap` (`ADATA.CPP`: rest): copy the 7 shipped
/// records onto the fixed heap in enumerator order.
pub fn init_heap() {
    init();
    unsafe { generated::AircraftTypeClass::Init_Heap() }
}

/// `AircraftTypeClass::As_Reference` (`ADATA.CPP`: rest).
///
/// # Safety
/// `type_` must be a valid `AircraftType` index and `Init_Heap` must have run.
pub unsafe fn as_reference(type_: AircraftType) -> *mut AircraftTypeClass {
    generated::AircraftTypeClass::As_Reference(type_)
}

/// `AircraftTypeClass::One_Time` (`ADATA.CPP`: rest).
pub fn one_time() {
    init();
    unsafe { generated::AircraftTypeClass::One_Time() }
}

/// `AircraftTypeClass::Init` (`ADATA.CPP`: rest).
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::AircraftTypeClass::Init(theater) }
}

/// `AircraftClass` constructor - records via `CNC_Record_Aircraft`.
///
/// # Safety
/// `house` must be a valid `HousesType`.
pub unsafe fn create_one_of(type_: AircraftType, house: HouseTypeClass) -> AircraftClass {
    let ht = HouseTypeClass { House: house.House };
    let hc = HouseClass { Class: &ht };
    generated::AircraftTypeClass::As_Reference(type_).Create_One_Of(&hc)
}

/// The fixed heap's active count.
pub fn heap_count() -> i32 {
    unsafe { generated::TFixedIHeapClass::Count(generated::AircraftTypes_7_get()) }
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `obj` must be a live object.
pub unsafe fn snapshot(obj: *const AircraftTypeClass) -> [i64; 71] {
    let a = &*obj;
    let (mut w, mut h) = (0i32, 0i32);
    AircraftTypeClass::Dimensions(obj, &mut w, &mut h);
    let occ = AircraftTypeClass::Occupy_List(obj, false);
    let ovl = AircraftTypeClass::Overlap_List(obj);
    [
        a.RTTI as i64,
        a.ID as i64,
        a.FullName as i64,
        a.IsCrushable as i64,
        a.IsStealthy as i64,
        a.IsSelectable as i64,
        a.IsLegalTarget as i64,
        a.IsInsignificant as i64,
        a.IsImmune as i64,
        a.IsSentient as i64,
        a.IsFootprint as i64,
        a.Armor as i64,
        a.MaxStrength as i64,
        (a.ImageData != 0) as i64,
        (a.DimensionData != 0) as i64,
        (a.RadarIcon != 0) as i64,
        a.Remap as i64,
        a.IsDoubleOwned as i64,
        a.IsInvisible as i64,
        a.IsLeader as i64,
        a.IsScanner as i64,
        a.IsNominal as i64,
        a.IsTheater as i64,
        a.IsTurretEquipped as i64,
        a.IsRepairable as i64,
        a.IsCrew as i64,
        a.IsRemappable as i64,
        a.IsCloakable as i64,
        a.IsSelfHealing as i64,
        a.IsExploding as i64,
        a.MZone as i64,
        a.ThreatRange as i64,
        a.MaxPassengers as i64,
        a.SightRange as i64,
        a.Cost as i64,
        a.Level as i64,
        a.Prerequisite,
        a.Risk as i64,
        a.Reward as i64,
        a.MaxSpeed as i64,
        a.Speed as i64,
        a.MaxAmmo as i64,
        a.Ownable,
        (a.CameoData != 0) as i64,
        a.Rotation as i64,
        a.ROT as i64,
        (a.PrimaryWeapon != 0) as i64,
        (a.SecondaryWeapon != 0) as i64,
        a.HorizontalOffset as i64,
        a.VerticalOffset as i64,
        a.PrimaryOffset as i64,
        a.PrimaryLateral as i64,
        a.SecondaryOffset as i64,
        a.SecondaryLateral as i64,
        a.Points as i64,
        a.IsFixedWing as i64,
        a.IsLandable as i64,
        a.IsRotorEquipped as i64,
        a.IsRotorCustom as i64,
        a.Type as i64,
        a.Mission as i64,
        a.Building as i64,
        a.LandingSpeed as i64,
        w as i64,
        h as i64,
        (*occ.add(0)) as i64,
        (*occ.add(1)) as i64,
        (*ovl.add(0)) as i64,
        (*ovl.add(8)) as i64,
        AircraftTypeClass::Max_Pips(obj) as i64,
        AircraftTypeClass::Create_And_Place(obj, 0, HousesType_HOUSE_NONE) as i64,
    ]
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `anim` must be live.
pub unsafe fn ini_name(obj: *const AircraftTypeClass) -> *const c_char {
    (*obj).IniName.as_ptr()
}

/// The shipped `ImageData` token of a table entry.
///
/// # Safety
/// `obj` must be live.
pub unsafe fn image_data(obj: *const AircraftTypeClass) -> usize {
    (*obj).ImageData
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/adata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `AircraftType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_as_reference(type_: AircraftType) -> *mut AircraftTypeClass {
    as_reference(type_)
}

/// # Safety
/// `anim` must be live and `out` hold 71 i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_snapshot(
    anim: *const AircraftTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < 71 {
        return 0;
    }
    let values = snapshot(anim);
    for (index, value) in values.iter().enumerate() {
        *out.add(index) = *value;
    }
    71
}

#[no_mangle]
pub extern "C" fn cnc_adata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_adata_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_adata_init_theater(theater: TheaterType) {
    init_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_adata_heap_count() -> i32 {
    heap_count()
}

/// # Safety
/// `anim` must be a valid `AircraftType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_anim_name(anim: AircraftType) -> *const c_char {
    ini_name(generated::AircraftTypeClass::As_Reference(anim))
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/aadata_diff.cpp` (Red Alert aircraft types).
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_aadata_init() {
    init()
}

/// # Safety
/// `obj` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_ini_name(obj: *const AircraftTypeClass) -> *const c_char {
    ini_name(obj)
}

/// # Safety
/// `obj` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_image_data(obj: *const AircraftTypeClass) -> usize {
    image_data(obj)
}

/// # Safety
/// `obj` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_cameo_data(obj: *const AircraftTypeClass) -> usize {
    (*obj).CameoData
}

/// # Safety
/// `name` must be null or a valid C string; `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_from_name(name: *const c_char) -> i32 {
    init();
    generated::AircraftTypeClass::From_Name(name) as i32
}

#[no_mangle]
pub extern "C" fn cnc_aadata_lrotor() -> usize {
    init();
    unsafe { *generated::LRotorData_8_get() as usize }
}

#[no_mangle]
pub extern "C" fn cnc_aadata_rrotor() -> usize {
    init();
    unsafe { *generated::RRotorData_9_get() as usize }
}

/// # Safety
/// `type_` must be a valid `AircraftType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_create_one_of(type_: i32, house: i32) {
    init();
    let _ = create_one_of(
        type_ as AircraftType,
        HouseTypeClass {
            House: house as HousesType,
        },
    );
}

#[no_mangle]
pub extern "C" fn cnc_aadata_rec_type() -> i32 {
    unsafe { generated::CNC_Aircraft_Type_Get_22() }
}

#[no_mangle]
pub extern "C" fn cnc_aadata_rec_house() -> i32 {
    unsafe { generated::CNC_Aircraft_House_Get_23() }
}

#[no_mangle]
pub extern "C" fn cnc_aadata_rec_reset() {
    unsafe {
        *generated::CNC_Aircraft_Type_20_get_mut() = 0;
        *generated::CNC_Aircraft_House_21_get_mut() = 0;
    }
}
