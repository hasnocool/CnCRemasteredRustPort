//! `UnitTypeClass` from `REDALERT/UDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The unit-type table: fourteen static entries, the fixed heap `Init_Heap`
//! copy-constructs them onto, the heap `operator new`/`delete`,
//! `As_Reference`, `From_Name`, `One_Time`, the two creation routines,
//! `Dimensions`, `Max_Pips`, `Turret_Adjust` and `Read_INI`. The closure is
//! flattened in `cpp/extracted/udata/udatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` / `TechnoTypeClass` bases, the enumerations, the bounded
//! `TFixedIHeapClass`, the flat `CCINIClass`, the `TechnoTypeClass::Read_INI`
//! recorder, the recorder `UnitClass`, the `HouseClass` chain, the name-token
//! `MFCD::Retrieve`, `Get_Build_Frame_Width`/`Height`, `Cell_Coord`,
//! `Random_Pick`, `Dir_To_32`/`Facing32`, `_makepath`, `sprintf`, `stricmp`
//! and `max`/`min`. See `tools/prepare_udata.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/udata.raw.rs` is the raw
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
    use super::postfix::*;
    use cnc_support::libcshim::*;

    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{c_char, c_void};

/// The number of `i64`s in [`snapshot`]: `RTTI`, `ID`, `FullName`, the eight
/// `ObjectTypeClass` flags, `Armor`, `MaxStrength`, the three imagery tokens,
/// the thirty-nine `TechnoTypeClass` fields and the sixteen derived fields
/// (`TYPE.H:44-267`, `:318-620`, `:846-1010`). The two name arrays are not
/// written by the constructor and are left out.
pub const SNAPSHOT_LEN: usize = 71;

/// Force the translated statics (the fourteen records and `UnitTypes`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `UnitTypeClass::Init_Heap` (`UDATA.CPP:923-947`): copy the fourteen shipped
/// records onto the fixed heap in enumerator order.
pub fn init_heap() {
    init();
    unsafe { generated::UnitTypeClass::Init_Heap() }
}

/// `UnitTypeClass::As_Reference` (`UDATA.CPP:1207-1210`).
///
/// # Safety
/// `type_` must be a valid `UnitType` index and `Init_Heap` must have run.
pub unsafe fn as_reference(type_: UnitType) -> *mut UnitTypeClass {
    generated::UnitTypeClass::As_Reference(type_)
}

/// `UnitTypeClass::From_Name` (`UDATA.CPP:980-990`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> UnitType {
    unsafe { generated::UnitTypeClass::From_Name(name) }
}

/// `UnitTypeClass::One_Time` (`UDATA.CPP:1068-1141`): load the cameo and shape
/// tokens and set every `MaxSize`.
pub fn one_time() {
    init();
    unsafe { generated::UnitTypeClass::One_Time() }
}

/// `UnitTypeClass::Dimensions` (`UDATA.CPP:1231-1239`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn dimensions(unit: *const UnitTypeClass, width: &mut i32, height: &mut i32) {
    generated::UnitTypeClass::Dimensions(unit, width, height)
}

/// `UnitTypeClass::Max_Pips` (`UDATA.CPP:1256-1268`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn max_pips(unit: *const UnitTypeClass) -> i32 {
    generated::UnitTypeClass::Max_Pips(unit)
}

/// `UnitTypeClass::Turret_Adjust` (`UDATA.CPP:1287-1345`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn turret_adjust(unit: *const UnitTypeClass, dir: DirType, x: &mut i32, y: &mut i32) {
    generated::UnitTypeClass::Turret_Adjust(unit, dir, x, y)
}

/// `UnitTypeClass::Read_INI` (`UDATA.CPP:1359-1378`).
///
/// # Safety
/// `unit` must be live and `ini` must come from [`ini_new`].
pub unsafe fn read_ini(unit: *mut UnitTypeClass, ini: *mut CCINIClass) -> bool {
    generated::UnitTypeClass::Read_INI(unit, ini)
}

/// The scripted answer of the `TechnoTypeClass::Read_INI` recorder.
pub fn set_techno_read_ini(answer: bool) {
    unsafe { *generated::TechnoReadIniAnswer_15_get_mut() = answer }
}

pub fn techno_read_ini_calls() -> i32 {
    unsafe { *generated::TechnoReadIniCalls_14_get_mut() }
}

/// `UnitTypeClass::Create_And_Place` (`UDATA.CPP:1159-1176`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn create_and_place(unit: *const UnitTypeClass, cell: i16, house: HousesType) -> bool {
    generated::UnitTypeClass::Create_And_Place(unit, cell, house)
}

/// `UnitTypeClass::Create_One_Of` (`UDATA.CPP:1186-1190`).
///
/// # Safety
/// `unit` must be live and `house` point at a live `HouseClass`.
pub unsafe fn create_one_of(
    unit: *const UnitTypeClass,
    house: *mut HouseClass,
) -> *mut ObjectClass {
    generated::UnitTypeClass::Create_One_Of(unit, house)
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `unit` must be a live object.
pub unsafe fn snapshot(unit: *const UnitTypeClass) -> [i64; SNAPSHOT_LEN] {
    let unit = &*unit;
    [
        unit.RTTI as i64,
        unit.ID as i64,
        unit.FullName as i64,
        unit.IsCrushable as i64,
        unit.IsStealthy as i64,
        unit.IsSelectable as i64,
        unit.IsLegalTarget as i64,
        unit.IsInsignificant as i64,
        unit.IsImmune as i64,
        unit.IsSentient as i64,
        unit.IsFootprint as i64,
        unit.Armor as i64,
        unit.MaxStrength as i64,
        unit.ImageData as usize as i64,
        unit.DimensionData as usize as i64,
        unit.RadarIcon as usize as i64,
        unit.Remap as i64,
        unit.IsDoubleOwned as i64,
        unit.IsInvisible as i64,
        unit.IsLeader as i64,
        unit.IsScanner as i64,
        unit.IsNominal as i64,
        unit.IsTheater as i64,
        unit.IsTurretEquipped as i64,
        unit.IsRepairable as i64,
        unit.IsCrew as i64,
        unit.IsRemappable as i64,
        unit.IsCloakable as i64,
        unit.IsSelfHealing as i64,
        unit.IsExploding as i64,
        unit.MZone as i64,
        unit.ThreatRange as i64,
        unit.MaxPassengers as i64,
        unit.SightRange as i64,
        unit.Cost as i64,
        unit.Level as i64,
        unit.Prerequisite as i64,
        unit.Risk as i64,
        unit.Reward as i64,
        unit.MaxSpeed as i64,
        unit.Speed as i64,
        unit.MaxAmmo as i64,
        unit.Ownable as i64,
        unit.CameoData as usize as i64,
        unit.Rotation as i64,
        unit.ROT as i64,
        unit.PrimaryWeapon as usize as i64,
        unit.SecondaryWeapon as usize as i64,
        unit.HorizontalOffset as i64,
        unit.VerticalOffset as i64,
        unit.PrimaryOffset as i64,
        unit.PrimaryLateral as i64,
        unit.SecondaryOffset as i64,
        unit.SecondaryLateral as i64,
        unit.Points as i64,
        unit.IsCrateGoodie as i64,
        unit.IsCrusher as i64,
        unit.IsToHarvest as i64,
        unit.IsRadarEquipped as i64,
        unit.IsFireAnim as i64,
        unit.IsLockTurret as i64,
        unit.IsGigundo as i64,
        unit.IsAnimating as i64,
        unit.IsJammer as i64,
        unit.IsGapper as i64,
        unit.IsNoFireWhileMoving as i64,
        unit.Type as i64,
        unit.TurretOffset as i64,
        unit.Mission as i64,
        unit.Explosion as i64,
        unit.MaxSize as i64,
    ]
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    type_: UnitType,
    name: i32,
    ininame: *const c_char,
    exp: AnimType,
    remap: RemapType,
    verticaloffset: i32,
    primaryoffset: i32,
    primarylateral: i32,
    secondaryoffset: i32,
    secondarylateral: i32,
    is_goodie: bool,
    is_nominal: bool,
    is_crusher: bool,
    is_harvest: bool,
    is_stealthy: bool,
    is_insignificant: bool,
    is_turret_equipped: bool,
    is_radar_equipped: bool,
    is_fire_anim: bool,
    is_lock_turret: bool,
    is_gigundo: bool,
    is_animating: bool,
    is_jammer: bool,
    is_gapper: bool,
    rotation: i32,
    toffset: i32,
    order: MissionType,
) -> *mut UnitTypeClass {
    let mut object: UnitTypeClass = std::mem::zeroed();
    generated::UnitTypeClass::construct(
        &mut object,
        type_,
        name,
        ininame,
        exp,
        remap,
        verticaloffset,
        primaryoffset,
        primarylateral,
        secondaryoffset,
        secondarylateral,
        is_goodie,
        is_nominal,
        is_crusher,
        is_harvest,
        is_stealthy,
        is_insignificant,
        is_turret_equipped,
        is_radar_equipped,
        is_fire_anim,
        is_lock_turret,
        is_gigundo,
        is_animating,
        is_jammer,
        is_gapper,
        rotation,
        toffset,
        order,
    );
    Box::into_raw(Box::new(object))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `unit` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(unit: *mut UnitTypeClass) {
    drop(Box::from_raw(unit));
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `unit` must be live.
pub unsafe fn ini_name(unit: *const UnitTypeClass) -> *const c_char {
    (*unit).IniName.as_ptr()
}

/// The fixed heap's active count.
pub fn heap_count() -> i32 {
    unsafe { generated::TFixedIHeapClass::Count(generated::UnitTypes_13_get_mut()) }
}

/// The fixed heap's slot pointer (`HEAP.H:188`).
///
/// # Safety
/// `index` must be an active slot.
pub unsafe fn heap_ptr(index: i32) -> *mut UnitTypeClass {
    generated::TFixedIHeapClass::Ptr(generated::UnitTypes_13_get_mut(), index)
}

// ---------------------------------------------------------------------------
// The INI table (`udatastub.h` on the C++ side).
// ---------------------------------------------------------------------------

pub fn ini_new() -> *mut CCINIClass {
    unsafe { Box::into_raw(Box::new(std::mem::zeroed())) }
}

/// # Safety
/// `ini` must come from [`ini_new`] and not be used afterwards.
pub unsafe fn ini_destroy(ini: *mut CCINIClass) {
    if !ini.is_null() {
        drop(Box::from_raw(ini));
    }
}

/// # Safety
/// `ini` must be live and the three strings must outlive the table.
pub unsafe fn ini_put(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) -> bool {
    generated::CCINIClass::Put_String(ini, section, entry, value)
}

// ---------------------------------------------------------------------------
// The house fixture `Create_One_Of` reads.
// ---------------------------------------------------------------------------

/// A `HouseClass` whose `Class->House` is set. `house` is first so the
/// fixture's address is the `HouseClass` pointer `Create_One_Of` takes.
#[repr(C)]
pub struct HouseFixture {
    pub house: HouseClass,
    pub class: HouseTypeClass,
}

pub fn house_new(house_type: HousesType) -> *mut HouseFixture {
    let mut fixture: Box<HouseFixture> = unsafe { Box::new(std::mem::zeroed()) };
    fixture.class.House = house_type;
    fixture.house.Class = &mut fixture.class;
    Box::into_raw(fixture)
}

/// # Safety
/// `house` must come from [`house_new`] and not be used afterwards.
pub unsafe fn house_destroy(house: *mut HouseFixture) {
    drop(Box::from_raw(house));
}

// ---------------------------------------------------------------------------
// The creation / limbo recorders (`udatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_create() {
    unsafe {
        *generated::UdataCreateCalls_16_get_mut() = 0;
        *generated::UdataUnlimboCalls_19_get_mut() = 0;
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::UdataCreateCalls_16_get_mut() }
}

/// `(type, house)` of one recorded construction.
pub fn create_record(index: usize) -> (i32, i32) {
    unsafe {
        (
            generated::UdataCreateType_17_get_mut()[index],
            generated::UdataCreateHouse_18_get_mut()[index],
        )
    }
}

pub fn unlimbo_calls() -> i32 {
    unsafe { *generated::UdataUnlimboCalls_19_get_mut() }
}

/// `(type, coordinate, direction)` of one recorded limbo placement.
pub fn unlimbo_record(index: usize) -> (i32, u32, i32) {
    unsafe {
        (
            generated::UdataUnlimboType_20_get_mut()[index],
            generated::UdataUnlimboCoord_21_get_mut()[index],
            generated::UdataUnlimboDir_22_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/udata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `UnitType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_as_reference(type_: UnitType) -> *mut UnitTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_from_name(name: *const c_char) -> UnitType {
    from_name(name)
}

/// # Safety
/// `unit` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_snapshot(
    unit: *const UnitTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    let values = snapshot(unit);
    let count = values.len().min(length);
    for (index, &value) in values.iter().take(count).enumerate() {
        *out.add(index) = value;
    }
    count
}

#[no_mangle]
pub extern "C" fn cnc_udata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_udata_heap_count() -> i32 {
    heap_count()
}

/// # Safety
/// The heap must have been initialised.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_heap_ptr(index: i32) -> *mut UnitTypeClass {
    heap_ptr(index)
}

#[no_mangle]
pub extern "C" fn cnc_udata_one_time() {
    one_time()
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_dimensions(
    unit: *const UnitTypeClass,
    width: *mut i32,
    height: *mut i32,
) {
    dimensions(unit, &mut *width, &mut *height)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_max_pips(unit: *const UnitTypeClass) -> i32 {
    max_pips(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_turret_adjust(
    unit: *const UnitTypeClass,
    dir: DirType,
    x: *mut i32,
    y: *mut i32,
) {
    turret_adjust(unit, dir, &mut *x, &mut *y)
}

/// # Safety
/// `unit` must be live and `ini` come from `cnc_udata_ini_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_read_ini(
    unit: *mut UnitTypeClass,
    ini: *mut CCINIClass,
) -> bool {
    read_ini(unit, ini)
}

#[no_mangle]
pub extern "C" fn cnc_udata_set_techno_read_ini(answer: bool) {
    set_techno_read_ini(answer)
}

#[no_mangle]
pub extern "C" fn cnc_udata_techno_read_ini_calls() -> i32 {
    techno_read_ini_calls()
}

#[no_mangle]
pub extern "C" fn cnc_udata_ini_new() -> *mut CCINIClass {
    ini_new()
}

/// # Safety
/// `ini` must come from `cnc_udata_ini_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_ini_destroy(ini: *mut CCINIClass) {
    ini_destroy(ini)
}

/// # Safety
/// `ini` must be live and the strings outlive the table.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_ini_put(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) -> bool {
    ini_put(ini, section, entry, value)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_create_and_place(
    unit: *const UnitTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(unit, cell, house)
}

/// # Safety
/// `unit` must be live and `house` point at a `HouseClass`.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_create_one_of(
    unit: *const UnitTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    create_one_of(unit, house.cast())
}

#[no_mangle]
pub extern "C" fn cnc_udata_house_new(house_type: HousesType) -> *mut HouseFixture {
    house_new(house_type)
}

/// # Safety
/// `house` must come from `cnc_udata_house_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_house_destroy(house: *mut HouseFixture) {
    house_destroy(house)
}

#[no_mangle]
pub extern "C" fn cnc_udata_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_udata_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_udata_create_field(index: i32, field: i32) -> i64 {
    let index = index as usize;
    match field {
        0 => unsafe { generated::UdataCreateType_17_get_mut()[index] as i64 },
        1 => unsafe { generated::UdataCreateHouse_18_get_mut()[index] as i64 },
        _ => -1,
    }
}

#[no_mangle]
pub extern "C" fn cnc_udata_unlimbo_calls() -> i32 {
    unlimbo_calls()
}

#[no_mangle]
pub extern "C" fn cnc_udata_unlimbo_field(index: i32, field: i32) -> i64 {
    let index = index as usize;
    match field {
        0 => unsafe { generated::UdataUnlimboType_20_get_mut()[index] as i64 },
        1 => unsafe { generated::UdataUnlimboCoord_21_get_mut()[index] as i64 },
        2 => unsafe { generated::UdataUnlimboDir_22_get_mut()[index] as i64 },
        _ => -1,
    }
}

/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_construct(
    type_: UnitType,
    name: i32,
    ininame: *const c_char,
    exp: AnimType,
    remap: RemapType,
    verticaloffset: i32,
    primaryoffset: i32,
    primarylateral: i32,
    secondaryoffset: i32,
    secondarylateral: i32,
    is_goodie: bool,
    is_nominal: bool,
    is_crusher: bool,
    is_harvest: bool,
    is_stealthy: bool,
    is_insignificant: bool,
    is_turret_equipped: bool,
    is_radar_equipped: bool,
    is_fire_anim: bool,
    is_lock_turret: bool,
    is_gigundo: bool,
    is_animating: bool,
    is_jammer: bool,
    is_gapper: bool,
    rotation: i32,
    toffset: i32,
    order: MissionType,
) -> *mut UnitTypeClass {
    construct_fresh(
        type_,
        name,
        ininame,
        exp,
        remap,
        verticaloffset,
        primaryoffset,
        primarylateral,
        secondaryoffset,
        secondarylateral,
        is_goodie,
        is_nominal,
        is_crusher,
        is_harvest,
        is_stealthy,
        is_insignificant,
        is_turret_equipped,
        is_radar_equipped,
        is_fire_anim,
        is_lock_turret,
        is_gigundo,
        is_animating,
        is_jammer,
        is_gapper,
        rotation,
        toffset,
        order,
    )
}

/// # Safety
/// `unit` must come from `cnc_udata_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_destroy(unit: *mut UnitTypeClass) {
    destroy(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_ini_name(unit: *const UnitTypeClass) -> *const c_char {
    ini_name(unit)
}

#[no_mangle]
pub extern "C" fn cnc_udata_size() -> usize {
    std::mem::size_of::<UnitTypeClass>()
}
