//! `UnitTypeClass` from `TIBERIANDAWN/UDATA.CPP` / `TYPE.H` (Tiberian Dawn).
//!
//! The unit-type table: twenty-two static records, the forty-eight-argument
//! constructor, the `Pointers` array, `Occupy_List`, `From_Name`, `One_Time`,
//! the theater `Init`, the two creation routines, `Who_Can_Build_Me`,
//! `As_Reference`, `Dimensions`, `Repair_Cost`, `Repair_Step` and `Max_Pips`.
//! The closure is flattened in `cpp/extracted/udata_td/udatastub.h` -- the
//! `AbstractTypeClass` / `ObjectTypeClass` / `TechnoTypeClass` bases, the
//! twelve enumerations, the shipped `Weapons` table, the name-token
//! `MixFileClass::Retrieve`, the theater table, the recorder `UnitClass`, the
//! `HouseClass` chain, the `Buildings` heap, `Cell_Coord`, `Random_Pick`,
//! `Fixed_To_Cardinal`, `_makepath`, `stricmp` and `MAX`. See
//! `tools/prepare_udata_td.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/udata_td.raw.rs` is the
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

use std::ffi::{c_char, c_void};

/// The number of `i64`s in [`snapshot`]: `Name`, the flattened
/// `ObjectTypeClass` fields (`TYPE.H:272-365`), `TechnoTypeClass`
/// (`:395-620`) and the derived fields (`:858-1070`). `IniName` is carried by
/// [`ini_name`] and the two pointers as their integer addresses.
pub const SNAPSHOT_LEN: usize = 55;

/// Force the translated statics (`Pointers`, the twenty-two records, the
/// `Weapons` table and the recorders).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `UnitTypeClass::As_Reference` (`UDATA.CPP:1870-1873`).
///
/// # Safety
/// `type_` must be a valid `UnitType` index.
pub unsafe fn as_reference(type_: UnitType) -> *const UnitTypeClass {
    generated::UnitTypeClass::As_Reference(type_)
}

/// `UnitTypeClass::From_Name` (`UDATA.CPP:1552-1562`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> UnitType {
    unsafe { generated::UnitTypeClass::From_Name(name) }
}

/// `UnitTypeClass::One_Time` (`UDATA.CPP:1640-1688`).
pub fn one_time() {
    init();
    unsafe { generated::UnitTypeClass::One_Time() }
}

/// `UnitTypeClass::Init` (`UDATA.CPP:1726-1755`).
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::UnitTypeClass::Init(theater) }
}

/// `UnitTypeClass::Occupy_List` (`UDATA.CPP:1523-1532`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn occupy_list(unit: *const UnitTypeClass) -> *const i16 {
    generated::UnitTypeClass::Occupy_List(unit, false)
}

/// `UnitTypeClass::Dimensions` (`UDATA.CPP:1894-1904`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn dimensions(unit: *const UnitTypeClass, width: &mut i32, height: &mut i32) {
    generated::UnitTypeClass::Dimensions(unit, width, height)
}

/// `UnitTypeClass::Repair_Cost` (`UDATA.CPP:1921-1924`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn repair_cost(unit: *const UnitTypeClass) -> i32 {
    generated::UnitTypeClass::Repair_Cost(unit)
}

/// `UnitTypeClass::Repair_Step` (`UDATA.CPP:1942-1945`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn repair_step(unit: *const UnitTypeClass) -> i32 {
    generated::UnitTypeClass::Repair_Step(unit)
}

/// `UnitTypeClass::Max_Pips` (`UDATA.CPP:1964-1973`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn max_pips(unit: *const UnitTypeClass) -> i32 {
    generated::UnitTypeClass::Max_Pips(unit)
}

/// `UnitTypeClass::Create_One_Of` (`UDATA.CPP:1801-1804`).
///
/// # Safety
/// `unit` must be live and `house` point at the shipped `HouseClass`.
pub unsafe fn create_one_of(unit: *const UnitTypeClass, house: *mut c_void) -> *mut ObjectClass {
    generated::UnitTypeClass::Create_One_Of(unit, house.cast())
}

/// `UnitTypeClass::Create_And_Place` (`UDATA.CPP:1774-1781`).
///
/// # Safety
/// `unit` must be live.
pub unsafe fn create_and_place(unit: *const UnitTypeClass, cell: i16, house: HousesType) -> bool {
    generated::UnitTypeClass::Create_And_Place(unit, cell, house)
}

/// `UnitTypeClass::Who_Can_Build_Me` (`UDATA.CPP:1831-1853`).
///
/// # Safety
/// `unit` must be live and the `Buildings` heap populated.
pub unsafe fn who_can_build_me(
    unit: *const UnitTypeClass,
    intheory: bool,
    legal: bool,
    house: HousesType,
) -> *mut BuildingClass {
    generated::UnitTypeClass::Who_Can_Build_Me(unit, intheory, legal, house)
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    type_: UnitType,
    name: i32,
    ininame: *const c_char,
    exp: AnimType,
    level: u8,
    pre: i64,
    is_goodie: bool,
    is_leader: bool,
    is_eight: bool,
    is_nominal: bool,
    is_transporter: bool,
    is_crushable: bool,
    is_crusher: bool,
    is_harvest: bool,
    is_stealthy: bool,
    is_selectable: bool,
    is_legal_target: bool,
    is_insignificant: bool,
    is_immune: bool,
    is_turret_equipped: bool,
    is_twoshooter: bool,
    is_repairable: bool,
    is_buildable: bool,
    is_crew: bool,
    is_radar_equipped: bool,
    is_fire_anim: bool,
    is_lock_turret: bool,
    is_tracked: bool,
    is_gigundo: bool,
    is_chunky: bool,
    is_cloakable: bool,
    is_animating: bool,
    ammo: i32,
    strength: u16,
    sightrange: i32,
    cost: i32,
    scenario: i32,
    risk: i32,
    reward: i32,
    ownable: i32,
    primary: WeaponType,
    secondary: WeaponType,
    armor: ArmorType,
    speed: SpeedType,
    maxspeed: MPHType,
    rot: u32,
    toffset: i32,
    order: MissionType,
) -> *mut UnitTypeClass {
    let mut value: UnitTypeClass = std::mem::zeroed();
    generated::UnitTypeClass::construct(
        &raw mut value,
        type_,
        name,
        ininame,
        exp,
        level,
        pre,
        is_goodie,
        is_leader,
        is_eight,
        is_nominal,
        is_transporter,
        is_crushable,
        is_crusher,
        is_harvest,
        is_stealthy,
        is_selectable,
        is_legal_target,
        is_insignificant,
        is_immune,
        is_turret_equipped,
        is_twoshooter,
        is_repairable,
        is_buildable,
        is_crew,
        is_radar_equipped,
        is_fire_anim,
        is_lock_turret,
        is_tracked,
        is_gigundo,
        is_chunky,
        is_cloakable,
        is_animating,
        ammo,
        strength,
        sightrange,
        cost,
        scenario,
        risk,
        reward,
        ownable,
        primary,
        secondary,
        armor,
        speed,
        maxspeed,
        rot,
        toffset,
        order,
    );
    Box::into_raw(Box::new(value))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `unit` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(unit: *mut UnitTypeClass) {
    if !unit.is_null() {
        drop(Box::from_raw(unit));
    }
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `unit` must be a live object.
pub unsafe fn snapshot(unit: *const UnitTypeClass) -> [i64; SNAPSHOT_LEN] {
    let u = &*unit;
    [
        u.Name as i64,
        u.IsCrushable as i64,
        u.IsStealthy as i64,
        u.IsSelectable as i64,
        u.IsLegalTarget as i64,
        u.IsInsignificant as i64,
        u.IsImmune as i64,
        u.IsFlammable as i64,
        u.IsSentient as i64,
        u.Armor as i64,
        u.MaxStrength as i64,
        u.ImageData as usize as i64,
        u.RadarIcon as usize as i64,
        u.IsLeader as i64,
        u.IsScanner as i64,
        u.IsNominal as i64,
        u.IsTheater as i64,
        u.IsTurretEquipped as i64,
        u.IsTwoShooter as i64,
        u.IsRepairable as i64,
        u.IsBuildable as i64,
        u.IsCrew as i64,
        u.IsTransporter as i64,
        u.SightRange as i64,
        u.Cost as i64,
        u.Scenario as i64,
        u.Level as i64,
        u.Pre as i64,
        u.Risk as i64,
        u.Reward as i64,
        u.MaxSpeed as i64,
        u.MaxAmmo as i64,
        u.Ownable as i64,
        u.CameoData as usize as i64,
        u.Primary as i64,
        u.Secondary as i64,
        u.IsCrateGoodie as i64,
        u.IsPieceOfEight as i64,
        u.IsCrusher as i64,
        u.IsToHarvest as i64,
        u.IsChunkyShape as i64,
        u.IsRadarEquipped as i64,
        u.IsFireAnim as i64,
        u.IsLockTurret as i64,
        u.IsTracked as i64,
        u.IsGigundo as i64,
        u.IsCloakable as i64,
        u.IsAnimating as i64,
        u.Type as i64,
        u.Speed as i64,
        u.ROT as i64,
        u.TurretOffset as i64,
        u.Mission as i64,
        u.Explosion as i64,
        u.MaxSize as i64,
    ]
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `unit` must be live.
pub unsafe fn ini_name(unit: *const UnitTypeClass) -> *const c_char {
    (*unit).IniName.as_ptr()
}

/// `UnitTypeClass::WakeShapes` (`UDATA.CPP:49`, `:1680-1684`).
pub fn wake_shapes() -> *const c_void {
    init();
    unsafe { *generated::WakeShapes_25_get_mut() }
}

// ---------------------------------------------------------------------------
// The creation / limbo recorders (`udatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_create() {
    unsafe {
        *generated::UdataCreateCalls_14_get_mut() = 0;
        *generated::UdataUnlimboCalls_17_get_mut() = 0;
        for index in 0..32 {
            generated::UdataCreateType_15_get_mut()[index] = 0;
            generated::UdataCreateHouse_16_get_mut()[index] = 0;
            generated::UdataUnlimboType_18_get_mut()[index] = 0;
            generated::UdataUnlimboCoord_19_get_mut()[index] = 0;
            generated::UdataUnlimboDir_20_get_mut()[index] = 0;
        }
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::UdataCreateCalls_14_get_mut() }
}

pub fn create_record(index: usize) -> (i32, i32) {
    unsafe {
        (
            generated::UdataCreateType_15_get_mut()[index],
            generated::UdataCreateHouse_16_get_mut()[index],
        )
    }
}

pub fn unlimbo_calls() -> i32 {
    unsafe { *generated::UdataUnlimboCalls_17_get_mut() }
}

pub fn unlimbo_record(index: usize) -> (i32, u32, i32) {
    unsafe {
        (
            generated::UdataUnlimboType_18_get_mut()[index],
            generated::UdataUnlimboCoord_19_get_mut()[index],
            generated::UdataUnlimboDir_20_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// The `Buildings` heap the harness and parity tests populate.
// ---------------------------------------------------------------------------

static mut BUILDING_HOUSE_TYPE: HouseTypeClass = HouseTypeClass { House: 0 };
static mut BUILDING_HOUSE: HouseClass = HouseClass {
    Class: std::ptr::null_mut(),
};
static mut BUILDING_TYPE: BuildingTypeClass = BuildingTypeClass { ToBuild: 0 };

pub fn buildings_clear() {
    init();
    unsafe { generated::BuildingHeap::Clear(&raw mut (*generated::Buildings_13_get_mut())) }
}

pub fn buildings_count() -> i32 {
    unsafe { generated::BuildingHeap::Count(&raw const (*generated::Buildings_13_get_mut())) }
}

/// Add one factory record and return its index, or `-1` when the heap is full.
///
/// # Safety
/// The caller owns the shared `HouseClass`/`BuildingTypeClass` holders this
/// function fills; they stay valid for the process lifetime.
pub unsafe fn buildings_add(
    is_in_limbo: bool,
    is_leader: bool,
    radio: bool,
    act_like: HousesType,
    mission: MissionType,
    house_type: HousesType,
    to_build: RTTIType,
) -> i32 {
    init();
    let heap = &raw mut (*generated::Buildings_13_get_mut());
    let building = generated::BuildingHeap::Add(heap);
    if building.is_null() {
        return -1;
    }
    BUILDING_HOUSE_TYPE.House = house_type;
    BUILDING_HOUSE.Class = &raw mut BUILDING_HOUSE_TYPE;
    BUILDING_TYPE.ToBuild = to_build;
    (*building).IsInLimbo = is_in_limbo as u32;
    (*building).IsLeader = is_leader as u32;
    (*building).Radio = radio as u32;
    (*building).ActLike = act_like;
    (*building).Mission = mission;
    (*building).House = &raw mut BUILDING_HOUSE;
    (*building).Class = &raw const BUILDING_TYPE;
    buildings_count() - 1
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/udata_td_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `UnitType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_as_reference(type_: UnitType) -> *const UnitTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_from_name(name: *const c_char) -> UnitType {
    from_name(name)
}

/// # Safety
/// `unit` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_snapshot(
    unit: *const UnitTypeClass,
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
pub extern "C" fn cnc_udata_td_init() {
    init()
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_init_theater(theater: TheaterType) {
    init_theater(theater)
}

/// # Safety
/// `unit` must be live and `out` hold at least 8 i32s.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_occupy_list(
    unit: *const UnitTypeClass,
    out: *mut i32,
    length: usize,
) -> usize {
    let list = occupy_list(unit);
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
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_dimensions(
    unit: *const UnitTypeClass,
    width: *mut i32,
    height: *mut i32,
) {
    dimensions(unit, &mut *width, &mut *height)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_repair_cost(unit: *const UnitTypeClass) -> i32 {
    repair_cost(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_repair_step(unit: *const UnitTypeClass) -> i32 {
    repair_step(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_max_pips(unit: *const UnitTypeClass) -> i32 {
    max_pips(unit)
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_create_and_place(
    unit: *const UnitTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(unit, cell, house)
}

/// # Safety
/// `unit` must be live and `house` point at the shipped `HouseClass`.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_create_one_of(
    unit: *const UnitTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    create_one_of(unit, house)
}

/// # Safety
/// `unit` must be live and the `Buildings` heap populated.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_who_can_build_me(
    unit: *const UnitTypeClass,
    intheory: bool,
    legal: bool,
    house: HousesType,
) -> *mut BuildingClass {
    who_can_build_me(unit, intheory, legal, house)
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_create_field(index: i32, field: i32) -> i32 {
    let record = create_record(index as usize);
    match field {
        0 => record.0,
        _ => record.1,
    }
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_unlimbo_calls() -> i32 {
    unlimbo_calls()
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_unlimbo_field(index: i32, field: i32) -> i64 {
    let record = unlimbo_record(index as usize);
    match field {
        0 => record.0 as i64,
        1 => record.1 as i64,
        _ => record.2 as i64,
    }
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_buildings_clear() {
    buildings_clear()
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_buildings_count() -> i32 {
    buildings_count()
}

/// # Safety
/// `house`/`to_build` are scalar; the shared holders stay valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_buildings_add(
    is_in_limbo: bool,
    is_leader: bool,
    radio: bool,
    act_like: HousesType,
    mission: MissionType,
    house_type: HousesType,
    to_build: RTTIType,
) -> i32 {
    buildings_add(
        is_in_limbo,
        is_leader,
        radio,
        act_like,
        mission,
        house_type,
        to_build,
    )
}

/// # Safety
/// `unit` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_ini_name(unit: *const UnitTypeClass) -> *const c_char {
    ini_name(unit)
}

/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_construct(
    type_: UnitType,
    name: i32,
    ininame: *const c_char,
    exp: AnimType,
    level: u8,
    pre: i64,
    is_goodie: bool,
    is_leader: bool,
    is_eight: bool,
    is_nominal: bool,
    is_transporter: bool,
    is_crushable: bool,
    is_crusher: bool,
    is_harvest: bool,
    is_stealthy: bool,
    is_selectable: bool,
    is_legal_target: bool,
    is_insignificant: bool,
    is_immune: bool,
    is_turret_equipped: bool,
    is_twoshooter: bool,
    is_repairable: bool,
    is_buildable: bool,
    is_crew: bool,
    is_radar_equipped: bool,
    is_fire_anim: bool,
    is_lock_turret: bool,
    is_tracked: bool,
    is_gigundo: bool,
    is_chunky: bool,
    is_cloakable: bool,
    is_animating: bool,
    ammo: i32,
    strength: u16,
    sightrange: i32,
    cost: i32,
    scenario: i32,
    risk: i32,
    reward: i32,
    ownable: i32,
    primary: WeaponType,
    secondary: WeaponType,
    armor: ArmorType,
    speed: SpeedType,
    maxspeed: MPHType,
    rot: u32,
    toffset: i32,
    order: MissionType,
) -> *mut UnitTypeClass {
    construct_fresh(
        type_,
        name,
        ininame,
        exp,
        level,
        pre,
        is_goodie,
        is_leader,
        is_eight,
        is_nominal,
        is_transporter,
        is_crushable,
        is_crusher,
        is_harvest,
        is_stealthy,
        is_selectable,
        is_legal_target,
        is_insignificant,
        is_immune,
        is_turret_equipped,
        is_twoshooter,
        is_repairable,
        is_buildable,
        is_crew,
        is_radar_equipped,
        is_fire_anim,
        is_lock_turret,
        is_tracked,
        is_gigundo,
        is_chunky,
        is_cloakable,
        is_animating,
        ammo,
        strength,
        sightrange,
        cost,
        scenario,
        risk,
        reward,
        ownable,
        primary,
        secondary,
        armor,
        speed,
        maxspeed,
        rot,
        toffset,
        order,
    )
}

/// # Safety
/// `unit` must come from `cnc_udata_td_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_udata_td_destroy(unit: *mut UnitTypeClass) {
    destroy(unit)
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_size() -> usize {
    std::mem::size_of::<UnitTypeClass>()
}

#[no_mangle]
pub extern "C" fn cnc_udata_td_wake_shapes() -> *const c_void {
    wake_shapes()
}
