//! `VesselTypeClass` from `REDALERT/VDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The vessel-type table: five static records, the fourteen-argument
//! constructor, the fixed heap `Init_Heap` copies them onto, the heap
//! `operator new`/`delete`, `As_Reference`, the two creation routines,
//! `Dimensions`, `One_Time`, `Turret_Adjust`, `Overlap_List`, `From_Name` and
//! `Max_Pips`. The closure is flattened in `cpp/extracted/vdata/vdatastub.h` --
//! the `AbstractTypeClass` / `ObjectTypeClass` / `TechnoTypeClass` bases, the
//! `RTTIType` / `ArmorType` / `RemapType` / `MZoneType` / `SpeedType` /
//! `MissionType` / `DirType` / `AnimType` / `VesselType` / `HousesType`
//! enumerations, the bounded `TFixedIHeapClass<VesselTypeClass>`, the
//! name-token `MFCD::Retrieve`, the recorder `VesselClass`, the `HouseClass`
//! chain, `Cell_Coord`, `Random_Pick`, `Normal_Move_Point`, `_makepath`,
//! `sprintf` and `stricmp`. See `tools/prepare_vdata.py` for the pinned
//! values.
//!
//! The translation is `src/generated.rs`; `generated/vdata.raw.rs` is the raw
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

use std::ffi::{c_char, c_void};

/// The number of `i64`s in [`snapshot`]: the flattened
/// `AbstractTypeClass` / `ObjectTypeClass` / `TechnoTypeClass` prefix
/// (`TYPE.H:44-620`) and the derived fields (`TYPE.H:1024-1091`).
pub const SNAPSHOT_LEN: usize = 61;

/// Force the translated statics (the five records and `VesselTypes`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `VesselTypeClass::Init_Heap` (`VDATA.CPP:312-330`): copy the five shipped
/// records onto the fixed heap in enumerator order.
pub fn init_heap() {
    init();
    unsafe { generated::VesselTypeClass::Init_Heap() }
}

/// `VesselTypeClass::As_Reference` (`VDATA.CPP:349-352`).
///
/// # Safety
/// `type_` must be a valid `VesselType` index and `Init_Heap` must have run.
pub unsafe fn as_reference(type_: VesselType) -> *mut VesselTypeClass {
    generated::VesselTypeClass::As_Reference(type_)
}

/// `VesselTypeClass::From_Name` (`VDATA.CPP:678-692`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> VesselType {
    unsafe { generated::VesselTypeClass::From_Name(name) }
}

/// `VesselTypeClass::One_Time` (`VDATA.CPP:555-590`).
pub fn one_time() {
    init();
    unsafe { generated::VesselTypeClass::One_Time() }
}

/// `VesselTypeClass::Turret_Adjust` (`VDATA.CPP:606-638`).
///
/// # Safety
/// `vessel` must be live.
pub unsafe fn turret_adjust(
    vessel: *const VesselTypeClass,
    dir: DirType,
    x: &mut i32,
    y: &mut i32,
) {
    generated::VesselTypeClass::Turret_Adjust(vessel, dir, x, y)
}

/// `VesselTypeClass::Overlap_List` (`VDATA.CPP:648-666`).
///
/// # Safety
/// `vessel` must be live.
pub unsafe fn overlap_list(vessel: *const VesselTypeClass) -> *const i16 {
    generated::VesselTypeClass::Overlap_List(vessel)
}

/// `VesselTypeClass::Dimensions` (`VDATA.CPP:533-537`).
///
/// # Safety
/// `vessel` must be live.
pub unsafe fn dimensions(vessel: *const VesselTypeClass, width: &mut i32, height: &mut i32) {
    generated::VesselTypeClass::Dimensions(vessel, width, height)
}

/// `VesselTypeClass::Max_Pips` (`VDATA.CPP:706-709`).
///
/// # Safety
/// `vessel` must be live.
pub unsafe fn max_pips(vessel: *const VesselTypeClass) -> i32 {
    generated::VesselTypeClass::Max_Pips(vessel)
}

/// `VesselTypeClass::Create_One_Of` (`VDATA.CPP:482-485`).
///
/// # Safety
/// `vessel` must be live and `house` point at the shipped `HouseClass`.
pub unsafe fn create_one_of(
    vessel: *const VesselTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    generated::VesselTypeClass::Create_One_Of(vessel, house.cast())
}

/// `VesselTypeClass::Create_And_Place` (`VDATA.CPP:505-516`).
///
/// # Safety
/// `vessel` must be live.
pub unsafe fn create_and_place(
    vessel: *const VesselTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    generated::VesselTypeClass::Create_And_Place(vessel, cell, house)
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    type_: VesselType,
    name: i32,
    ininame: *const c_char,
    exp: AnimType,
    verticaloffset: i32,
    primaryoffset: i32,
    primarylateral: i32,
    secondaryoffset: i32,
    secondarylateral: i32,
    is_eight: bool,
    is_nominal: bool,
    is_turret_equipped: bool,
    rotation: i32,
    toffset: i32,
) -> *mut VesselTypeClass {
    let mut value: VesselTypeClass = std::mem::zeroed();
    generated::VesselTypeClass::construct(
        &raw mut value,
        type_,
        name,
        ininame,
        exp,
        verticaloffset,
        primaryoffset,
        primarylateral,
        secondaryoffset,
        secondarylateral,
        is_eight,
        is_nominal,
        is_turret_equipped,
        rotation,
        toffset,
    );
    Box::into_raw(Box::new(value))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `vessel` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(vessel: *mut VesselTypeClass) {
    if !vessel.is_null() {
        drop(Box::from_raw(vessel));
    }
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `vessel` must be a live object.
pub unsafe fn snapshot(vessel: *const VesselTypeClass) -> [i64; SNAPSHOT_LEN] {
    let v = &*vessel;
    [
        v.RTTI as i64,
        v.ID as i64,
        v.FullName as i64,
        v.IsCrushable as i64,
        v.IsStealthy as i64,
        v.IsSelectable as i64,
        v.IsLegalTarget as i64,
        v.IsInsignificant as i64,
        v.IsImmune as i64,
        v.IsSentient as i64,
        v.IsFootprint as i64,
        v.Armor as i64,
        v.MaxStrength as i64,
        v.ImageData as usize as i64,
        v.DimensionData as usize as i64,
        v.RadarIcon as usize as i64,
        v.Remap as i64,
        v.IsDoubleOwned as i64,
        v.IsInvisible as i64,
        v.IsLeader as i64,
        v.IsScanner as i64,
        v.IsNominal as i64,
        v.IsTheater as i64,
        v.IsTurretEquipped as i64,
        v.IsRepairable as i64,
        v.IsCrew as i64,
        v.IsRemappable as i64,
        v.IsCloakable as i64,
        v.IsSelfHealing as i64,
        v.IsExploding as i64,
        v.MZone as i64,
        v.ThreatRange as i64,
        v.MaxPassengers as i64,
        v.SightRange as i64,
        v.Cost as i64,
        v.Level as i64,
        v.Prerequisite as i64,
        v.Risk as i64,
        v.Reward as i64,
        v.MaxSpeed as i64,
        v.Speed as i64,
        v.MaxAmmo as i64,
        v.Ownable as i64,
        v.CameoData as usize as i64,
        v.Rotation as i64,
        v.ROT as i64,
        v.PrimaryWeapon as usize as i64,
        v.SecondaryWeapon as usize as i64,
        v.HorizontalOffset as i64,
        v.VerticalOffset as i64,
        v.PrimaryOffset as i64,
        v.PrimaryLateral as i64,
        v.SecondaryOffset as i64,
        v.SecondaryLateral as i64,
        v.Points as i64,
        v.IsPieceOfEight as i64,
        v.Type as i64,
        v.TurretOffset as i64,
        v.Mission as i64,
        v.Explosion as i64,
        v.MaxSize as i64,
    ]
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `vessel` must be live.
pub unsafe fn ini_name(vessel: *const VesselTypeClass) -> *const c_char {
    (*vessel).IniName.as_ptr()
}

/// The fixed heap's active count.
pub fn heap_count() -> i32 {
    unsafe { generated::TFixedIHeapClass::Count(generated::VesselTypes_14_get()) }
}

// ---------------------------------------------------------------------------
// The creation / limbo recorders (`vdatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_create() {
    unsafe {
        *generated::VdataCreateCalls_15_get_mut() = 0;
        *generated::VdataUnlimboCalls_18_get_mut() = 0;
        for index in 0..32 {
            generated::VdataCreateType_16_get_mut()[index] = 0;
            generated::VdataCreateHouse_17_get_mut()[index] = 0;
            generated::VdataUnlimboType_19_get_mut()[index] = 0;
            generated::VdataUnlimboCoord_20_get_mut()[index] = 0;
            generated::VdataUnlimboDir_21_get_mut()[index] = 0;
        }
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::VdataCreateCalls_15_get_mut() }
}

pub fn create_record(index: usize) -> (i32, i32) {
    unsafe {
        (
            generated::VdataCreateType_16_get_mut()[index],
            generated::VdataCreateHouse_17_get_mut()[index],
        )
    }
}

pub fn unlimbo_calls() -> i32 {
    unsafe { *generated::VdataUnlimboCalls_18_get_mut() }
}

pub fn unlimbo_record(index: usize) -> (i32, u32, i32) {
    unsafe {
        (
            generated::VdataUnlimboType_19_get_mut()[index],
            generated::VdataUnlimboCoord_20_get_mut()[index],
            generated::VdataUnlimboDir_21_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/vdata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `VesselType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_as_reference(type_: VesselType) -> *mut VesselTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_from_name(name: *const c_char) -> VesselType {
    from_name(name)
}

/// # Safety
/// `vessel` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_snapshot(
    vessel: *const VesselTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(vessel);
    for (index, value) in values.iter().enumerate() {
        *out.add(index) = *value;
    }
    SNAPSHOT_LEN
}

#[no_mangle]
pub extern "C" fn cnc_vdata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_vdata_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_vdata_one_time() {
    one_time()
}

/// # Safety
/// `vessel` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_turret_adjust(
    vessel: *const VesselTypeClass,
    dir: DirType,
    x: *mut i32,
    y: *mut i32,
) {
    turret_adjust(vessel, dir, &mut *x, &mut *y)
}

/// # Safety
/// `vessel` must be live and `out` hold at least 17 i16s.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_overlap_list(
    vessel: *const VesselTypeClass,
    out: *mut i32,
    length: usize,
) -> usize {
    let list = overlap_list(vessel);
    let mut count = 0usize;
    while *list.add(count) != 32767 {
        if count < length {
            *out.add(count) = *list.add(count) as i32;
        }
        count += 1;
    }
    if count < length {
        *out.add(count) = 32767;
    }
    count + 1
}

/// # Safety
/// `vessel` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_dimensions(
    vessel: *const VesselTypeClass,
    width: *mut i32,
    height: *mut i32,
) {
    dimensions(vessel, &mut *width, &mut *height)
}

/// # Safety
/// `vessel` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_max_pips(vessel: *const VesselTypeClass) -> i32 {
    max_pips(vessel)
}

/// # Safety
/// `vessel` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_create_and_place(
    vessel: *const VesselTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(vessel, cell, house)
}

/// # Safety
/// `vessel` must be live and `house` point at the shipped `HouseClass`.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_create_one_of(
    vessel: *const VesselTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    create_one_of(vessel, house)
}

#[no_mangle]
pub extern "C" fn cnc_vdata_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_vdata_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_vdata_create_field(index: i32, field: i32) -> i32 {
    let record = create_record(index as usize);
    match field {
        0 => record.0,
        _ => record.1,
    }
}

#[no_mangle]
pub extern "C" fn cnc_vdata_unlimbo_calls() -> i32 {
    unlimbo_calls()
}

#[no_mangle]
pub extern "C" fn cnc_vdata_unlimbo_field(index: i32, field: i32) -> i64 {
    let record = unlimbo_record(index as usize);
    match field {
        0 => record.0 as i64,
        1 => record.1 as i64,
        _ => record.2 as i64,
    }
}

/// # Safety
/// `vessel` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_ini_name(vessel: *const VesselTypeClass) -> *const c_char {
    ini_name(vessel)
}

/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_construct(
    type_: VesselType,
    name: i32,
    ininame: *const c_char,
    exp: AnimType,
    verticaloffset: i32,
    primaryoffset: i32,
    primarylateral: i32,
    secondaryoffset: i32,
    secondarylateral: i32,
    is_eight: bool,
    is_nominal: bool,
    is_turret_equipped: bool,
    rotation: i32,
    toffset: i32,
) -> *mut VesselTypeClass {
    construct_fresh(
        type_,
        name,
        ininame,
        exp,
        verticaloffset,
        primaryoffset,
        primarylateral,
        secondaryoffset,
        secondarylateral,
        is_eight,
        is_nominal,
        is_turret_equipped,
        rotation,
        toffset,
    )
}

/// # Safety
/// `vessel` must come from `cnc_vdata_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_vdata_destroy(vessel: *mut VesselTypeClass) {
    destroy(vessel)
}

#[no_mangle]
pub extern "C" fn cnc_vdata_size() -> usize {
    std::mem::size_of::<VesselTypeClass>()
}
