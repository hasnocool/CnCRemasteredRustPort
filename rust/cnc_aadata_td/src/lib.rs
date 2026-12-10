//! `AircraftTypeClass` -- `TIBERIANDAWN/AADATA.CPP`, translated.
//!
//! The TD aircraft-type table: 5 static records, the 36-argument constructor
//! delegating to `TechnoTypeClass`, `From_Name`, `One_Time`, `Init`,
//! `Create_One_Of`, `Occupy_List`/`Overlap_List`, `Who_Can_Build_Me`,
//! `Repair_Cost`/`Repair_Step`, `Max_Pips`, `Create_And_Place`, `Dimensions`
//! and `What_Am_I`. Closure flattened in `cpp/extracted/aadata_td/`
//! (de-virtualised bases with shipped constructor bodies; base fields hoisted
//! and base-ctor assignments restored by `tools/patch_aadata_td_output.py`).
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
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
pub const SNAPSHOT_LEN: usize = 45;
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}
/// # Safety: `type_` valid index.
pub unsafe fn as_reference(type_: AircraftType) -> *const AircraftTypeClass {
    generated::AircraftTypeClass::As_Reference(type_)
}
pub fn from_name(name: *const c_char) -> AircraftType {
    unsafe { generated::AircraftTypeClass::From_Name(name) }
}
pub fn one_time() {
    init();
    unsafe { generated::AircraftTypeClass::One_Time() }
}
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::AircraftTypeClass::Init(theater) }
}
pub fn set_resolution_factor(v: i32) {
    unsafe {
        CNC_RES_FACTOR_TD = v;
    }
}
pub fn set_last_theater(v: TheaterType) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_8) = v;
    }
}
pub fn last_theater() -> TheaterType {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_8) }
}
pub fn set_can_build(v: bool) {
    unsafe {
        CNC_CAN_BUILD_TD = v as i32;
    }
}
pub fn rec_type() -> i32 {
    unsafe { CNC_REC_TYPE_TD }
}
pub fn rec_house() -> i32 {
    unsafe { CNC_REC_HOUSE_TD }
}
pub fn reset_recorder() {
    unsafe {
        CNC_REC_TYPE_TD = -1;
        CNC_REC_HOUSE_TD = -1;
    }
}
pub fn lrotor_data() -> usize {
    init();
    unsafe { *LRotorData_14_get() as usize }
}
pub fn rrotor_data() -> usize {
    init();
    unsafe { *RRotorData_15_get() as usize }
}
/// Observable state in shipped declaration order (Abstract, Object, Techno, Aircraft).
/// # Safety: `obj` live.
pub unsafe fn snapshot(obj: *const AircraftTypeClass) -> [i64; SNAPSHOT_LEN] {
    let a = &*obj;
    [
        a.Name as i64,
        a.IsCrushable as i64,
        a.IsStealthy as i64,
        a.IsSelectable as i64,
        a.IsLegalTarget as i64,
        a.IsInsignificant as i64,
        a.IsImmune as i64,
        a.IsFlammable as i64,
        a.IsSentient as i64,
        a.Armor as i64,
        a.MaxStrength as i64,
        (a.ImageData != std::ptr::null()) as i64,
        (a.RadarIcon != std::ptr::null()) as i64,
        a.IsLeader as i64,
        a.IsScanner as i64,
        a.IsNominal as i64,
        a.IsTheater as i64,
        a.IsTurretEquipped as i64,
        a.IsTwoShooter as i64,
        a.IsRepairable as i64,
        a.IsBuildable as i64,
        a.IsCrew as i64,
        a.IsTransporter as i64,
        a.SightRange as i64,
        a.Cost as i64,
        a.Scenario as i64,
        a.Level as i64,
        a.Pre as i64,
        a.Risk as i64,
        a.Reward as i64,
        a.MaxSpeed as i64,
        a.MaxAmmo as i64,
        a.Ownable as i64,
        (a.CameoData != std::ptr::null()) as i64,
        a.Primary as i64,
        a.Secondary as i64,
        a.IsFixedWing as i64,
        a.IsLandable as i64,
        a.IsRotorEquipped as i64,
        a.IsRotorCustom as i64,
        a.Type as i64,
        a.ROT as i64,
        a.Mission as i64,
        AircraftTypeClass::What_Am_I(obj) as i64,
        0,
    ]
}
/// # Safety: live ptrs.
pub unsafe fn repair_cost(obj: *const AircraftTypeClass) -> i32 {
    AircraftTypeClass::Repair_Cost(obj)
}
/// # Safety: live ptr.
pub unsafe fn repair_step(obj: *const AircraftTypeClass) -> i32 {
    AircraftTypeClass::Repair_Step(obj)
}
/// # Safety: live ptr.
pub unsafe fn max_pips(obj: *const AircraftTypeClass) -> i32 {
    AircraftTypeClass::Max_Pips(obj)
}
/// # Safety: live ptr, valid out ptrs.
pub unsafe fn dimensions(obj: *const AircraftTypeClass, w: *mut i32, h: *mut i32) {
    AircraftTypeClass::Dimensions(obj, w, h)
}
/// # Safety: live ptr.
pub unsafe fn occupy_list(obj: *const AircraftTypeClass) -> *const i16 {
    AircraftTypeClass::Occupy_List(obj, false)
}
/// # Safety: live ptr.
pub unsafe fn overlap_list(obj: *const AircraftTypeClass) -> *const i16 {
    AircraftTypeClass::Overlap_List(obj)
}
/// # Safety: live ptr.
pub unsafe fn who_can_build_me(
    obj: *const AircraftTypeClass,
    legal: bool,
    house: HousesType,
) -> *mut BuildingClass {
    AircraftTypeClass::Who_Can_Build_Me(obj, false, legal, house)
}
/// # Safety: `obj` live, `house` valid.
pub unsafe fn create_one_of(obj: *const AircraftTypeClass, house: HousesType) -> *mut ObjectClass {
    let ht = Box::new(HouseTypeClass { House: house });
    let hc = Box::new(HouseClass {
        Class: Box::leak(ht),
    });
    AircraftTypeClass::Create_One_Of(obj, Box::leak(hc))
}
pub fn building_new() -> *mut BuildingClass {
    Box::leak(Box::new(BuildingClass::default()))
}
pub fn building_register(index: usize, ptr: *mut BuildingClass) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_10)).ActivePointers[index] = ptr;
    }
}
pub fn buildings_count() -> i32 {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_10)).ActiveCount }
}
pub fn buildings_set_count(v: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_10)).ActiveCount = v;
    }
}
pub fn house_new(house: HousesType) -> *mut HouseClass {
    let ht = Box::new(HouseTypeClass { House: house });
    Box::leak(Box::new(HouseClass {
        Class: Box::leak(ht),
    }))
}
pub fn building_type_new(to_build: RTTIType) -> *mut BuildingTypeClass {
    Box::leak(Box::new(BuildingTypeClass { ToBuild: to_build }))
}
// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_aadata_td_init() {
    init()
}
/// # Safety: valid index.
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_as_reference(type_: i32) -> *const AircraftTypeClass {
    init();
    as_reference(type_ as AircraftType)
}
/// # Safety: live ptr, out holds SNAPSHOT_LEN.
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_snapshot(
    obj: *const AircraftTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let v = snapshot(obj);
    for (i, x) in v.iter().enumerate() {
        *out.add(i) = *x;
    }
    SNAPSHOT_LEN
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_ini_name(obj: *const AircraftTypeClass) -> *const c_char {
    (*obj).IniName.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_from_name(name: *const c_char) -> i32 {
    init();
    from_name(name) as i32
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_one_time() {
    one_time()
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_init_theater(theater: i32) {
    init_theater(theater as TheaterType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_repair_cost(obj: *const AircraftTypeClass) -> i32 {
    repair_cost(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_repair_step(obj: *const AircraftTypeClass) -> i32 {
    repair_step(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_max_pips(obj: *const AircraftTypeClass) -> i32 {
    max_pips(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_dimensions(
    obj: *const AircraftTypeClass,
    w: *mut i32,
    h: *mut i32,
) {
    dimensions(obj, w, h)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_occupy_list(obj: *const AircraftTypeClass) -> *const i16 {
    occupy_list(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_overlap_list(obj: *const AircraftTypeClass) -> *const i16 {
    overlap_list(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_who_can_build(
    obj: *const AircraftTypeClass,
    legal: i32,
    house: i32,
) -> *mut BuildingClass {
    who_can_build_me(obj, legal != 0, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_create_one_of(
    obj: *const AircraftTypeClass,
    house: i32,
) -> *mut ObjectClass {
    create_one_of(obj, house as HousesType)
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_res_set(v: i32) {
    set_resolution_factor(v)
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_last_theater_set(v: i32) {
    set_last_theater(v as TheaterType)
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_last_theater_get() -> i32 {
    last_theater() as i32
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_can_build_set(v: i32) {
    set_can_build(v != 0)
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_rec_type() -> i32 {
    rec_type()
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_rec_house() -> i32 {
    rec_house()
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_rec_reset() {
    reset_recorder()
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_lrotor() -> usize {
    lrotor_data()
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_rrotor() -> usize {
    rrotor_data()
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_building_new() -> *mut BuildingClass {
    building_new()
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_building_type_new(to_build: i32) -> *mut BuildingTypeClass {
    building_type_new(to_build as RTTIType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_building_set(
    ptr: *mut BuildingClass,
    field: i32,
    value: i64,
) {
    match field {
        0 => (*ptr).IsInLimbo = value != 0,
        1 => (*ptr).Mission = value as MissionType,
        2 => (*ptr).ActLike = value as HousesType,
        3 => (*ptr).IsLeader = value as u32,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_building_set_house(
    ptr: *mut BuildingClass,
    house: *mut HouseClass,
) {
    (*ptr).House = house;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_building_set_class(
    ptr: *mut BuildingClass,
    cls: *const BuildingTypeClass,
) {
    (*ptr).Class = cls;
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_house_new(house: i32) -> *mut HouseClass {
    house_new(house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_buildings_register(index: i32, ptr: *mut BuildingClass) {
    building_register(index as usize, ptr);
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_buildings_count_set(v: i32) {
    buildings_set_count(v);
}
#[no_mangle]
pub extern "C" fn cnc_aadata_td_buildings_count() -> i32 {
    buildings_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_image_data(obj: *const AircraftTypeClass) -> usize {
    (*obj).ImageData as usize
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aadata_td_cameo_data(obj: *const AircraftTypeClass) -> usize {
    (*obj).CameoData as usize
}
