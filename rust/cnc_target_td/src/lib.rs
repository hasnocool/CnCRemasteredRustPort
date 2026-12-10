//! `TARGET.CPP` -- `TIBERIANDAWN/TARGET.CPP`, translated.
//!
//! The target resolver: a target is the shipped two-byte word with a four-bit
//! kind in the top nibble and a twelve-bit value below it (`TARGET.H:48-58`).
//! The unit converts that word into the runtime object it names, or into a
//! cell/coordinate, through:
//!
//! * the twelve `As_*` conversions -- the kind test, the matching pool
//!   `Raw_Ptr` lookup and the `check_active` filter;
//! * `As_Object` -- the seven object-kind arms, then the `IsActive` filter;
//! * `As_Techno` -- `As_Object` plus the `Is_Techno` predicate;
//! * `Target_Legal` -- `TARGET_NONE` is illegal, an object answers its
//!   `IsActive`, anything else is legal;
//! * `As_Cell`/`As_Coord`/`As_Movement_Coord` -- the cell special case and the
//!   object's `Target_Coord`/`Docking_Coord`.
//!
//! `TARGET.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured, its live lines reach only the target encoding, the
//! ten object pools, the `IsActive` flag, the `Is_Techno` predicate, the two
//! virtual coordinate queries, `IsBadReadPtr`, `Coord_Cell` and `Cell_Coord`.
//! Those are de-virtualised in `cpp/extracted/target_td/targetstub.h`: the
//! runtime classes are recorders (the fixture value is the answer and the call
//! count makes the dispatch observable), and the pools are the shipped fixed
//! heap `Raw_Ptr` surface.
//!
//! The shipped values the parity test pins: `TARGET` two bytes,
//! `TARGET_MANTISSA` 12, `TARGET_NONE` 0, and `KindType` 0..12 in the shipped
//! order.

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

pub use generated::*;
pub use generated::{
    AircraftClass, AnimClass, BuildingClass, BulletClass, InfantryClass, KindType, ObjectClass,
    TeamClass, TeamTypeClass, TechnoClass, TerrainClass, TriggerClass, UnitClass,
};

/// The shipped `TARGET` word (`DEFINES.H:1651`).
pub type TARGET = u16;
/// The shipped `CELL` (`DEFINES.H:1649`).
pub type CELL = i16;
/// The shipped `COORDINATE` (`DEFINES.H:1648`).
pub type COORDINATE = u32;

pub const TARGET_NONE: TARGET = 0;

pub const KIND_NONE: KindType = generated::KindType_KIND_NONE;
pub const KIND_CELL: KindType = generated::KindType_KIND_CELL;
pub const KIND_UNIT: KindType = generated::KindType_KIND_UNIT;
pub const KIND_INFANTRY: KindType = generated::KindType_KIND_INFANTRY;
pub const KIND_BUILDING: KindType = generated::KindType_KIND_BUILDING;
pub const KIND_TERRAIN: KindType = generated::KindType_KIND_TERRAIN;
pub const KIND_AIRCRAFT: KindType = generated::KindType_KIND_AIRCRAFT;
pub const KIND_TEMPLATE: KindType = generated::KindType_KIND_TEMPLATE;
pub const KIND_BULLET: KindType = generated::KindType_KIND_BULLET;
pub const KIND_ANIMATION: KindType = generated::KindType_KIND_ANIMATION;
pub const KIND_TRIGGER: KindType = generated::KindType_KIND_TRIGGER;
pub const KIND_TEAM: KindType = generated::KindType_KIND_TEAM;
pub const KIND_TEAMTYPE: KindType = generated::KindType_KIND_TEAMTYPE;

pub const TARGET_MANTISSA: u32 = 12;

/// `TARGET.H:74`'s `Build_Target`.
pub fn build_target(kind: KindType, value: i32) -> TARGET {
    unsafe { generated::Build_Target_27(kind, value) }
}

/// `TARGET.H:75`'s `As_Target(CELL)`.
pub fn as_target(cell: CELL) -> TARGET {
    unsafe { generated::As_Target_28(cell) }
}

/// `TARGET.H:52`'s `Target_Kind`.
pub fn target_kind(target: TARGET) -> KindType {
    unsafe { generated::Target_Kind_13(target) }
}

/// `TARGET.H:53`'s `Target_Value`.
pub fn target_value(target: TARGET) -> u32 {
    unsafe { generated::Target_Value_14(target) }
}

/// The twelve `TARGET.H:55-66` predicates.
pub fn is_target_trigger(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Trigger_17(target) }
}
pub fn is_target_team(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Team_15(target) }
}
pub fn is_target_teamtype(target: TARGET) -> bool {
    unsafe { generated::Is_Target_TeamType_16(target) }
}
pub fn is_target_infantry(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Infantry_18(target) }
}
pub fn is_target_bullet(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Bullet_19(target) }
}
pub fn is_target_terrain(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Terrain_20(target) }
}
pub fn is_target_cell(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Cell_21(target) }
}
pub fn is_target_unit(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Unit_22(target) }
}
pub fn is_target_building(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Building_23(target) }
}
pub fn is_target_template(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Template_24(target) }
}
pub fn is_target_aircraft(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Aircraft_25(target) }
}
pub fn is_target_animation(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Animation_26(target) }
}

pub unsafe fn as_trigger(target: TARGET, check_active: bool) -> *mut TriggerClass {
    generated::As_Trigger_29(target, check_active)
}
pub unsafe fn as_team(target: TARGET, check_active: bool) -> *mut TeamClass {
    generated::As_Team_30(target, check_active)
}
pub unsafe fn as_teamtype(target: TARGET) -> *mut TeamTypeClass {
    generated::As_TeamType_31(target)
}
pub unsafe fn as_animation(target: TARGET, check_active: bool) -> *mut AnimClass {
    generated::As_Animation_32(target, check_active)
}
pub unsafe fn as_bullet(target: TARGET, check_active: bool) -> *mut BulletClass {
    generated::As_Bullet_33(target, check_active)
}
pub unsafe fn as_aircraft(target: TARGET, check_active: bool) -> *mut AircraftClass {
    generated::As_Aircraft_34(target, check_active)
}
pub unsafe fn as_techno(target: TARGET, check_active: bool) -> *mut TechnoClass {
    generated::As_Techno_35(target, check_active)
}
pub unsafe fn as_object(target: TARGET, check_active: bool) -> *mut ObjectClass {
    generated::As_Object_36(target, check_active)
}
pub unsafe fn as_unit(target: TARGET, check_active: bool) -> *mut UnitClass {
    generated::As_Unit_37(target, check_active)
}
pub unsafe fn as_infantry(target: TARGET, check_active: bool) -> *mut InfantryClass {
    generated::As_Infantry_38(target, check_active)
}
pub unsafe fn as_building(target: TARGET, check_active: bool) -> *mut BuildingClass {
    generated::As_Building_39(target, check_active)
}
pub fn target_legal(target: TARGET) -> bool {
    unsafe { generated::Target_Legal_40(target) }
}
pub fn as_cell(target: TARGET) -> CELL {
    unsafe { generated::As_Cell_41(target) }
}
pub fn as_coord(target: TARGET) -> COORDINATE {
    unsafe { generated::As_Coord_42(target) }
}
pub fn as_movement_coord(target: TARGET) -> COORDINATE {
    unsafe { generated::As_Movement_Coord_43(target) }
}

/// `MISCASM.CPP:875-887`'s `Coord_Cell`.
pub fn coord_cell(coord: COORDINATE) -> CELL {
    unsafe { generated::Coord_Cell_11(coord) }
}

/// `FUNCTION.H:757`'s `Cell_Coord`.
pub fn cell_coord(cell: CELL) -> COORDINATE {
    unsafe { generated::Cell_Coord_12(cell) }
}

// ---------------------------------------------------------------------------
// The pools and their fixture surface. The C++ side is
// `cpp/extracted/target_td/targetstub.cpp`.
// ---------------------------------------------------------------------------

const POOL_CAPACITY: i32 = 64;

unsafe fn units() -> *mut TFixedIHeapClass_UnitClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Units_0);
    &raw mut *value
}
unsafe fn terrains() -> *mut TFixedIHeapClass_TerrainClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Terrains_1);
    &raw mut *value
}
unsafe fn infantry() -> *mut TFixedIHeapClass_InfantryClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Infantry_2);
    &raw mut *value
}
unsafe fn bullets() -> *mut TFixedIHeapClass_BulletClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Bullets_3);
    &raw mut *value
}
unsafe fn buildings() -> *mut TFixedIHeapClass_BuildingClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Buildings_4);
    &raw mut *value
}
unsafe fn anims() -> *mut TFixedIHeapClass_AnimClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Anims_5);
    &raw mut *value
}
unsafe fn aircraft() -> *mut TFixedIHeapClass_AircraftClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Aircraft_6);
    &raw mut *value
}
unsafe fn triggers() -> *mut TFixedIHeapClass_TriggerClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Triggers_7);
    &raw mut *value
}
unsafe fn teamtypes() -> *mut TFixedIHeapClass_TeamTypeClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::TeamTypes_8);
    &raw mut *value
}
unsafe fn teams() -> *mut TFixedIHeapClass_TeamClass_ {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Teams_9);
    &raw mut *value
}

/// The slot pointer for a kind and index, or null outside the pool.
pub unsafe fn slot(kind: i32, index: i32) -> *mut ObjectClass {
    if index < 0 || index >= POOL_CAPACITY {
        return std::ptr::null_mut();
    }
    match kind {
        k if k == KIND_UNIT as i32 => {
            &mut (*units()).Slots[index as usize] as *mut UnitClass as *mut ObjectClass
        }
        k if k == KIND_INFANTRY as i32 => {
            &mut (*infantry()).Slots[index as usize] as *mut InfantryClass as *mut ObjectClass
        }
        k if k == KIND_BUILDING as i32 => {
            &mut (*buildings()).Slots[index as usize] as *mut BuildingClass as *mut ObjectClass
        }
        k if k == KIND_AIRCRAFT as i32 => {
            &mut (*aircraft()).Slots[index as usize] as *mut AircraftClass as *mut ObjectClass
        }
        k if k == KIND_TERRAIN as i32 => {
            &mut (*terrains()).Slots[index as usize] as *mut TerrainClass as *mut ObjectClass
        }
        k if k == KIND_BULLET as i32 => {
            &mut (*bullets()).Slots[index as usize] as *mut BulletClass as *mut ObjectClass
        }
        k if k == KIND_ANIMATION as i32 => {
            &mut (*anims()).Slots[index as usize] as *mut AnimClass as *mut ObjectClass
        }
        _ => std::ptr::null_mut(),
    }
}

/// Zero every pool and every recorder.
pub unsafe fn reset_pools() {
    *units() = Default::default();
    *terrains() = Default::default();
    *infantry() = Default::default();
    *bullets() = Default::default();
    *buildings() = Default::default();
    *anims() = Default::default();
    *aircraft() = Default::default();
    *triggers() = Default::default();
    *teamtypes() = Default::default();
    *teams() = Default::default();
}

/// Fill one fixture slot. Object kinds take the whole recorder surface;
/// `KIND_TRIGGER` and `KIND_TEAM` take only `IsActive`.
pub unsafe fn set_slot(
    kind: i32,
    index: i32,
    active: bool,
    techno: bool,
    target_coord: u32,
    docking_coord: u32,
) {
    if index < 0 || index >= POOL_CAPACITY {
        return;
    }
    let slot = slot(kind, index);
    if !slot.is_null() {
        (*slot).IsActive = active as u32;
        (*slot).IsTechno = techno as u32;
        (*slot).TargetCoord = target_coord;
        (*slot).DockingCoord = docking_coord;
        return;
    }
    if kind == KIND_TRIGGER as i32 {
        (*triggers()).Slots[index as usize].IsActive = active as u32;
    } else if kind == KIND_TEAM as i32 {
        (*teams()).Slots[index as usize].IsActive = active as u32;
    }
}

/// The three recorder counters for an object slot, or `None`.
pub unsafe fn slot_counts(kind: i32, index: i32) -> Option<(i32, i32, i32)> {
    if index < 0 || index >= POOL_CAPACITY {
        return None;
    }
    let slot = slot(kind, index);
    if slot.is_null() {
        return None;
    }
    Some((
        (*slot).IsTechnoCalls,
        (*slot).TargetCoordCalls,
        (*slot).DockingCoordCalls,
    ))
}

/// `kind * 1000 + index` for the object a pointer names, -1 for null and -2
/// for a pointer outside the ten pools.
unsafe fn object_code(pointer: *mut ObjectClass) -> i32 {
    if pointer.is_null() {
        return -1;
    }
    let mut index = 0;
    while index < POOL_CAPACITY {
        let unit = &mut (*units()).Slots[index as usize] as *mut UnitClass as *mut ObjectClass;
        if unit == pointer {
            return KIND_UNIT as i32 * 1000 + index;
        }
        let infantry_slot =
            &mut (*infantry()).Slots[index as usize] as *mut InfantryClass as *mut ObjectClass;
        if infantry_slot == pointer {
            return KIND_INFANTRY as i32 * 1000 + index;
        }
        let building =
            &mut (*buildings()).Slots[index as usize] as *mut BuildingClass as *mut ObjectClass;
        if building == pointer {
            return KIND_BUILDING as i32 * 1000 + index;
        }
        let aircraft_slot =
            &mut (*aircraft()).Slots[index as usize] as *mut AircraftClass as *mut ObjectClass;
        if aircraft_slot == pointer {
            return KIND_AIRCRAFT as i32 * 1000 + index;
        }
        let terrain =
            &mut (*terrains()).Slots[index as usize] as *mut TerrainClass as *mut ObjectClass;
        if terrain == pointer {
            return KIND_TERRAIN as i32 * 1000 + index;
        }
        let bullet =
            &mut (*bullets()).Slots[index as usize] as *mut BulletClass as *mut ObjectClass;
        if bullet == pointer {
            return KIND_BULLET as i32 * 1000 + index;
        }
        let anim = &mut (*anims()).Slots[index as usize] as *mut AnimClass as *mut ObjectClass;
        if anim == pointer {
            return KIND_ANIMATION as i32 * 1000 + index;
        }
        index += 1;
    }
    -2
}

unsafe fn trigger_code(pointer: *mut TriggerClass) -> i32 {
    if pointer.is_null() {
        return -1;
    }
    let mut index = 0;
    while index < POOL_CAPACITY {
        if &mut (*triggers()).Slots[index as usize] as *mut TriggerClass == pointer {
            return index;
        }
        index += 1;
    }
    -2
}

unsafe fn team_code(pointer: *mut TeamClass) -> i32 {
    if pointer.is_null() {
        return -1;
    }
    let mut index = 0;
    while index < POOL_CAPACITY {
        if &mut (*teams()).Slots[index as usize] as *mut TeamClass == pointer {
            return index;
        }
        index += 1;
    }
    -2
}

unsafe fn teamtype_code(pointer: *mut TeamTypeClass) -> i32 {
    if pointer.is_null() {
        return -1;
    }
    let mut index = 0;
    while index < POOL_CAPACITY {
        if &mut (*teamtypes()).Slots[index as usize] as *mut TeamTypeClass == pointer {
            return index;
        }
        index += 1;
    }
    -2
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_reset() {
    reset_pools();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_set_slot(
    kind: i32,
    index: i32,
    active: i32,
    techno: i32,
    target_coord: u32,
    docking_coord: u32,
) {
    set_slot(
        kind,
        index,
        active != 0,
        techno != 0,
        target_coord,
        docking_coord,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_counts(kind: i32, index: i32, out: *mut i32) {
    if out.is_null() {
        return;
    }
    match slot_counts(kind, index) {
        Some((techno, target, docking)) => {
            *out = techno;
            *out.add(1) = target;
            *out.add(2) = docking;
        }
        None => {
            *out = -1;
            *out.add(1) = -1;
            *out.add(2) = -1;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_trigger(target: u16, check_active: i32) -> i32 {
    trigger_code(as_trigger(target, check_active != 0))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_team(target: u16, check_active: i32) -> i32 {
    team_code(as_team(target, check_active != 0))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_teamtype(target: u16) -> i32 {
    teamtype_code(as_teamtype(target))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_animation(target: u16, check_active: i32) -> i32 {
    object_code(as_animation(target, check_active != 0) as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_bullet(target: u16, check_active: i32) -> i32 {
    object_code(as_bullet(target, check_active != 0) as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_aircraft(target: u16, check_active: i32) -> i32 {
    object_code(as_aircraft(target, check_active != 0) as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_techno(target: u16, check_active: i32) -> i32 {
    object_code(as_techno(target, check_active != 0) as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_object(target: u16, check_active: i32) -> i32 {
    object_code(as_object(target, check_active != 0))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_unit(target: u16, check_active: i32) -> i32 {
    object_code(as_unit(target, check_active != 0) as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_infantry(target: u16, check_active: i32) -> i32 {
    object_code(as_infantry(target, check_active != 0) as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_td_as_building(target: u16, check_active: i32) -> i32 {
    object_code(as_building(target, check_active != 0) as *mut ObjectClass)
}

#[no_mangle]
pub extern "C" fn cnc_target_td_target_legal(target: u16) -> i32 {
    target_legal(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_td_as_cell(target: u16) -> i32 {
    as_cell(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_td_as_coord(target: u16) -> u32 {
    as_coord(target)
}

#[no_mangle]
pub extern "C" fn cnc_target_td_as_movement_coord(target: u16) -> u32 {
    as_movement_coord(target)
}

#[no_mangle]
pub extern "C" fn cnc_target_td_coord_cell(coord: u32) -> i32 {
    coord_cell(coord) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_td_cell_coord(cell: i32) -> u32 {
    cell_coord(cell as i16)
}

#[no_mangle]
pub extern "C" fn cnc_target_td_build_target(kind: i32, value: i32) -> u16 {
    build_target(kind as KindType, value)
}

#[no_mangle]
pub extern "C" fn cnc_target_td_as_target(cell: i32) -> u16 {
    as_target(cell as i16)
}

#[no_mangle]
pub extern "C" fn cnc_target_td_target_kind(target: u16) -> i32 {
    target_kind(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_td_target_value(target: u16) -> i32 {
    target_value(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_td_is_target(target: u16, kind: i32) -> i32 {
    let answer = match kind {
        k if k == KIND_TEAM as i32 => is_target_team(target),
        k if k == KIND_TEAMTYPE as i32 => is_target_teamtype(target),
        k if k == KIND_TRIGGER as i32 => is_target_trigger(target),
        k if k == KIND_INFANTRY as i32 => is_target_infantry(target),
        k if k == KIND_BULLET as i32 => is_target_bullet(target),
        k if k == KIND_TERRAIN as i32 => is_target_terrain(target),
        k if k == KIND_CELL as i32 => is_target_cell(target),
        k if k == KIND_UNIT as i32 => is_target_unit(target),
        k if k == KIND_BUILDING as i32 => is_target_building(target),
        k if k == KIND_TEMPLATE as i32 => is_target_template(target),
        k if k == KIND_AIRCRAFT as i32 => is_target_aircraft(target),
        k if k == KIND_ANIMATION as i32 => is_target_animation(target),
        _ => false,
    };
    answer as i32
}
