//! `TARGET.CPP` -- `REDALERT/TARGET.CPP`, translated.
//!
//! The target resolver: a target is the shipped four-byte word with the
//! RTTI kind in the top byte and a 24-bit value below it
//! (`DEFINES.H:587-602`, `TARGET.H:41-46`). The unit converts that word
//! into the runtime object it names, or into a cell/coordinate, through:
//!
//! * the four `TargetClass` constructors -- from a raw word, an
//!   `AbstractClass`, an `AbstractTypeClass` or a `CellClass`;
//! * the `xTargetClass` conversions -- `As_Abstract`, `As_TypeClass`,
//!   `As_Techno`, `As_Object` and `As_Cell`;
//! * the free `As_*` conversions -- the kind test, the matching pool
//!   `Raw_Ptr` lookup (or type-class `As_Reference`) and the
//!   `check_active` filter;
//! * `As_Object` -- the eight object-kind arms, then the `IsActive`
//!   filter; `As_Techno` adds the `Is_Techno` RTTI gate;
//! * `Target_Legal` -- `TARGET_NONE` is illegal, an object answers its
//!   `IsActive`, anything else is legal;
//! * `As_Cell`/`As_Coord`/`As_Movement_Coord` -- the cell special case and
//!   the object's `Target_Coord`/`Docking_Coord`;
//! * `As_Target(CELL)`/`As_Target(COORDINATE)` -- the cell packers.
//!
//! `TARGET.CPP` includes `function.h`, the umbrella that pulls in the
//! whole object model. Measured, its live lines reach only the target
//! encoding, the fourteen object pools, the nine type-class reference
//! tables, the cell map, the `IsActive` flag, the `Is_Techno` predicate,
//! the two coordinate queries and the coordinate helpers. Those are
//! de-virtualised in `cpp/extracted/target/targetstub.h`: the runtime
//! classes are recorders (the fixture value is the answer and the call
//! count makes the dispatch observable), and the pools are the shipped
//! fixed-heap `Raw_Ptr` surface.
//!
//! The shipped values the parity test pins: `TARGET` four bytes,
//! `TARGET_MANTISSA` 24, `TARGET_EXPONENT` 8, `TARGET_NONE` 0, and
//! `RTTIType` 0..32 in the shipped order.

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
    xTargetClass, AbstractClass, AbstractTypeClass, AircraftClass, AircraftTypeClass, AnimClass,
    AnimTypeClass, BuildingClass, BuildingTypeClass, BulletClass, BulletTypeClass, CellClass,
    InfantryClass, InfantryTypeClass, ObjectClass, OverlayClass, OverlayTypeClass, SmudgeClass,
    SmudgeTypeClass, TargetClass, TeamClass, TeamTypeClass, TechnoClass, TechnoTypeClass,
    TerrainClass, TerrainTypeClass, TriggerClass, TriggerTypeClass, UnitClass, UnitTypeClass,
    VesselClass, VesselTypeClass,
};

/// The shipped `TARGET` word (`DEFINES.H:587`).
pub type TARGET = i32;
/// The shipped `CELL` (`DEFINES.H:557`).
pub type CELL = i16;
/// The shipped `COORDINATE` (`DEFINES.H:543`).
pub type COORDINATE = u32;
/// The shipped `LEPTON` (`DEFINES.H:529`).
pub type LEPTON = u16;
/// The shipped `RTTIType` (`DEFINES.H:421`).
pub type RTTIType = generated::RTTIType;

pub const TARGET_NONE: TARGET = 0;
pub const TARGET_MANTISSA: u32 = 24;
pub const TARGET_EXPONENT: u32 = 8;

pub const RTTI_NONE: RTTIType = generated::RTTIType_RTTI_NONE;
pub const RTTI_AIRCRAFT: RTTIType = generated::RTTIType_RTTI_AIRCRAFT;
pub const RTTI_AIRCRAFTTYPE: RTTIType = generated::RTTIType_RTTI_AIRCRAFTTYPE;
pub const RTTI_ANIM: RTTIType = generated::RTTIType_RTTI_ANIM;
pub const RTTI_ANIMTYPE: RTTIType = generated::RTTIType_RTTI_ANIMTYPE;
pub const RTTI_BUILDING: RTTIType = generated::RTTIType_RTTI_BUILDING;
pub const RTTI_BUILDINGTYPE: RTTIType = generated::RTTIType_RTTI_BUILDINGTYPE;
pub const RTTI_BULLET: RTTIType = generated::RTTIType_RTTI_BULLET;
pub const RTTI_BULLETTYPE: RTTIType = generated::RTTIType_RTTI_BULLETTYPE;
pub const RTTI_CELL: RTTIType = generated::RTTIType_RTTI_CELL;
pub const RTTI_FACTORY: RTTIType = generated::RTTIType_RTTI_FACTORY;
pub const RTTI_HOUSE: RTTIType = generated::RTTIType_RTTI_HOUSE;
pub const RTTI_HOUSETYPE: RTTIType = generated::RTTIType_RTTI_HOUSETYPE;
pub const RTTI_INFANTRY: RTTIType = generated::RTTIType_RTTI_INFANTRY;
pub const RTTI_INFANTRYTYPE: RTTIType = generated::RTTIType_RTTI_INFANTRYTYPE;
pub const RTTI_OVERLAY: RTTIType = generated::RTTIType_RTTI_OVERLAY;
pub const RTTI_OVERLAYTYPE: RTTIType = generated::RTTIType_RTTI_OVERLAYTYPE;
pub const RTTI_SMUDGE: RTTIType = generated::RTTIType_RTTI_SMUDGE;
pub const RTTI_SMUDGETYPE: RTTIType = generated::RTTIType_RTTI_SMUDGETYPE;
pub const RTTI_SPECIAL: RTTIType = generated::RTTIType_RTTI_SPECIAL;
pub const RTTI_TEAM: RTTIType = generated::RTTIType_RTTI_TEAM;
pub const RTTI_TEAMTYPE: RTTIType = generated::RTTIType_RTTI_TEAMTYPE;
pub const RTTI_TEMPLATE: RTTIType = generated::RTTIType_RTTI_TEMPLATE;
pub const RTTI_TEMPLATETYPE: RTTIType = generated::RTTIType_RTTI_TEMPLATETYPE;
pub const RTTI_TERRAIN: RTTIType = generated::RTTIType_RTTI_TERRAIN;
pub const RTTI_TERRAINTYPE: RTTIType = generated::RTTIType_RTTI_TERRAINTYPE;
pub const RTTI_TRIGGER: RTTIType = generated::RTTIType_RTTI_TRIGGER;
pub const RTTI_TRIGGERTYPE: RTTIType = generated::RTTIType_RTTI_TRIGGERTYPE;
pub const RTTI_UNIT: RTTIType = generated::RTTIType_RTTI_UNIT;
pub const RTTI_UNITTYPE: RTTIType = generated::RTTIType_RTTI_UNITTYPE;
pub const RTTI_VESSEL: RTTIType = generated::RTTIType_RTTI_VESSEL;
pub const RTTI_VESSELTYPE: RTTIType = generated::RTTIType_RTTI_VESSELTYPE;
pub const RTTI_COUNT: RTTIType = generated::RTTIType_RTTI_COUNT;

/// `DEFINES.H:605`'s `Build_Target`.
pub fn build_target(kind: RTTIType, value: i32) -> TARGET {
    unsafe { generated::Build_Target_1(kind, value) }
}

/// `TARGET.H:41`'s `Target_Kind`.
pub fn target_kind(target: TARGET) -> RTTIType {
    unsafe { generated::Target_Kind_37(target) }
}

/// `TARGET.H:46`'s `Target_Value`.
pub fn target_value(target: TARGET) -> u32 {
    unsafe { generated::Target_Value_38(target) }
}

/// The `TARGET.H:48-72` predicates.
pub fn is_target_team(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Team_39(target) }
}
pub fn is_target_teamtype(target: TARGET) -> bool {
    unsafe { generated::Is_Target_TeamType_40(target) }
}
pub fn is_target_trigger(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Trigger_41(target) }
}
pub fn is_target_triggertype(target: TARGET) -> bool {
    unsafe { generated::Is_Target_TriggerType_42(target) }
}
pub fn is_target_infantry(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Infantry_43(target) }
}
pub fn is_target_bullet(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Bullet_44(target) }
}
pub fn is_target_terrain(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Terrain_45(target) }
}
pub fn is_target_cell(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Cell_46(target) }
}
pub fn is_target_unit(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Unit_47(target) }
}
pub fn is_target_vessel(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Vessel_48(target) }
}
pub fn is_target_building(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Building_49(target) }
}
pub fn is_target_template(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Template_50(target) }
}
pub fn is_target_aircraft(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Aircraft_51(target) }
}
pub fn is_target_animation(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Animation_52(target) }
}
pub fn is_target_object(target: TARGET) -> bool {
    unsafe { generated::Is_Target_Object_53(target) }
}

/// `INLINE.H`'s coordinate helpers.
pub fn xy_coord(x: LEPTON, y: LEPTON) -> COORDINATE {
    unsafe { generated::XY_Coord_30(x, y) }
}
pub fn coord_x(coord: COORDINATE) -> LEPTON {
    unsafe { generated::Coord_X_31(coord) }
}
pub fn coord_y(coord: COORDINATE) -> LEPTON {
    unsafe { generated::Coord_Y_32(coord) }
}
pub fn cell_x(cell: CELL) -> i32 {
    unsafe { generated::Cell_X_33(cell) }
}
pub fn cell_y(cell: CELL) -> i32 {
    unsafe { generated::Cell_Y_34(cell) }
}
pub fn cell_coord(cell: CELL) -> COORDINATE {
    unsafe { generated::Cell_Coord_35(cell) }
}
pub fn coord_cell(coord: COORDINATE) -> CELL {
    unsafe { generated::Coord_Cell_36(coord) }
}

pub unsafe fn as_trigger(target: TARGET, check_active: bool) -> *mut TriggerClass {
    generated::As_Trigger_54(target, check_active)
}
pub unsafe fn as_team(target: TARGET, check_active: bool) -> *mut TeamClass {
    generated::As_Team_55(target, check_active)
}
pub unsafe fn as_teamtype(target: TARGET) -> *mut TeamTypeClass {
    generated::As_TeamType_56(target)
}
pub unsafe fn as_animation(target: TARGET, check_active: bool) -> *mut AnimClass {
    generated::As_Animation_57(target, check_active)
}
pub unsafe fn as_bullet(target: TARGET, check_active: bool) -> *mut BulletClass {
    generated::As_Bullet_58(target, check_active)
}
pub unsafe fn as_aircraft(target: TARGET, check_active: bool) -> *mut AircraftClass {
    generated::As_Aircraft_59(target, check_active)
}
pub unsafe fn as_techno(target: TARGET, check_active: bool) -> *mut TechnoClass {
    generated::As_Techno_60(target, check_active)
}
pub unsafe fn as_object(target: TARGET, check_active: bool) -> *mut ObjectClass {
    generated::As_Object_61(target, check_active)
}
pub unsafe fn as_unit(target: TARGET, check_active: bool) -> *mut UnitClass {
    generated::As_Unit_62(target, check_active)
}
pub unsafe fn as_vessel(target: TARGET, check_active: bool) -> *mut VesselClass {
    generated::As_Vessel_63(target, check_active)
}
pub unsafe fn as_infantry(target: TARGET, check_active: bool) -> *mut InfantryClass {
    generated::As_Infantry_64(target, check_active)
}
pub unsafe fn as_building(target: TARGET, check_active: bool) -> *mut BuildingClass {
    generated::As_Building_65(target, check_active)
}
pub fn target_legal(target: TARGET) -> bool {
    unsafe { generated::Target_Legal_66(target) }
}
pub fn as_cell(target: TARGET) -> CELL {
    unsafe { generated::As_Cell_67(target) }
}
pub fn as_coord(target: TARGET) -> COORDINATE {
    unsafe { generated::As_Coord_68(target) }
}
pub fn as_movement_coord(target: TARGET) -> COORDINATE {
    unsafe { generated::As_Movement_Coord_69(target) }
}
pub fn as_target_cell(cell: CELL) -> TARGET {
    unsafe { generated::As_Target_70(cell) }
}
pub fn as_target_coord(coord: COORDINATE) -> TARGET {
    unsafe { generated::As_Target_71(coord) }
}
pub unsafe fn as_technotype(target: TARGET) -> *const TechnoTypeClass {
    generated::As_TechnoType_72(target)
}
pub unsafe fn as_triggertype(target: TARGET) -> *mut TriggerTypeClass {
    generated::As_TriggerType_73(target)
}

// ---------------------------------------------------------------------------
// The pools, the map, the reference tables and their fixture surface. The
// C++ side is `cpp/extracted/target/targetstub.cpp`.
// ---------------------------------------------------------------------------

const POOL_CAPACITY: i32 = 64;

macro_rules! pool_accessor {
    ($name:ident, $global:ident, $heap:ty) => {
        unsafe fn $name() -> *mut $heap {
            let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::$global);
            &raw mut *value
        }
    };
}

pool_accessor!(aircraft_pool, Aircraft_16, TFixedIHeapClass_AircraftClass_);
pool_accessor!(anims_pool, Anims_17, TFixedIHeapClass_AnimClass_);
pool_accessor!(
    buildings_pool,
    Buildings_18,
    TFixedIHeapClass_BuildingClass_
);
pool_accessor!(bullets_pool, Bullets_19, TFixedIHeapClass_BulletClass_);
pool_accessor!(infantry_pool, Infantry_20, TFixedIHeapClass_InfantryClass_);
pool_accessor!(overlays_pool, Overlays_21, TFixedIHeapClass_OverlayClass_);
pool_accessor!(smudges_pool, Smudges_22, TFixedIHeapClass_SmudgeClass_);
pool_accessor!(teams_pool, Teams_23, TFixedIHeapClass_TeamClass_);
pool_accessor!(
    teamtypes_pool,
    TeamTypes_24,
    TFixedIHeapClass_TeamTypeClass_
);
pool_accessor!(terrains_pool, Terrains_25, TFixedIHeapClass_TerrainClass_);
pool_accessor!(triggers_pool, Triggers_26, TFixedIHeapClass_TriggerClass_);
pool_accessor!(units_pool, Units_27, TFixedIHeapClass_UnitClass_);
pool_accessor!(vessels_pool, Vessels_28, TFixedIHeapClass_VesselClass_);
pool_accessor!(
    triggertypes_pool,
    TriggerTypes_29,
    TFixedIHeapClass_TriggerTypeClass_
);

unsafe fn map_ptr() -> *mut MapEditClass {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_15);
    &raw mut *value
}

macro_rules! table_accessor {
    ($name:ident, $global:ident, $class:ty) => {
        unsafe fn $name() -> *mut [$class; 64] {
            let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::$global);
            &raw mut *value
        }
    };
}

table_accessor!(infantry_types, Slots_5, InfantryTypeClass);
table_accessor!(unit_types, Slots_6, UnitTypeClass);
table_accessor!(vessel_types, Slots_7, VesselTypeClass);
table_accessor!(aircraft_types, Slots_8, AircraftTypeClass);
table_accessor!(building_types, Slots_9, BuildingTypeClass);
table_accessor!(bullet_types, Slots_10, BulletTypeClass);
table_accessor!(overlay_types, Slots_11, OverlayTypeClass);
table_accessor!(smudge_types, Slots_12, SmudgeTypeClass);
table_accessor!(terrain_types, Slots_13, TerrainTypeClass);
table_accessor!(anim_types, Slots_14, AnimTypeClass);

/// The slot pointer for an object RTTI kind and index, or null outside the
/// pools. `RTTI_TEAM`/`RTTI_TRIGGER` slots answer their abstract prefix.
pub unsafe fn slot(kind: i32, index: i32) -> *mut AbstractClass {
    if index < 0 || index >= POOL_CAPACITY {
        return std::ptr::null_mut();
    }
    let i = index as usize;
    if kind == RTTI_AIRCRAFT as i32 {
        &mut (*aircraft_pool()).Slots[i] as *mut AircraftClass as *mut AbstractClass
    } else if kind == RTTI_ANIM as i32 {
        &mut (*anims_pool()).Slots[i] as *mut AnimClass as *mut AbstractClass
    } else if kind == RTTI_BUILDING as i32 {
        &mut (*buildings_pool()).Slots[i] as *mut BuildingClass as *mut AbstractClass
    } else if kind == RTTI_BULLET as i32 {
        &mut (*bullets_pool()).Slots[i] as *mut BulletClass as *mut AbstractClass
    } else if kind == RTTI_INFANTRY as i32 {
        &mut (*infantry_pool()).Slots[i] as *mut InfantryClass as *mut AbstractClass
    } else if kind == RTTI_OVERLAY as i32 {
        &mut (*overlays_pool()).Slots[i] as *mut OverlayClass as *mut AbstractClass
    } else if kind == RTTI_SMUDGE as i32 {
        &mut (*smudges_pool()).Slots[i] as *mut SmudgeClass as *mut AbstractClass
    } else if kind == RTTI_TEAM as i32 {
        &mut (*teams_pool()).Slots[i] as *mut TeamClass as *mut AbstractClass
    } else if kind == RTTI_TERRAIN as i32 {
        &mut (*terrains_pool()).Slots[i] as *mut TerrainClass as *mut AbstractClass
    } else if kind == RTTI_TRIGGER as i32 {
        &mut (*triggers_pool()).Slots[i] as *mut TriggerClass as *mut AbstractClass
    } else if kind == RTTI_UNIT as i32 {
        &mut (*units_pool()).Slots[i] as *mut UnitClass as *mut AbstractClass
    } else if kind == RTTI_VESSEL as i32 {
        &mut (*vessels_pool()).Slots[i] as *mut VesselClass as *mut AbstractClass
    } else {
        std::ptr::null_mut()
    }
}

/// Zero every pool, the map and every reference table.
pub unsafe fn reset_pools() {
    *aircraft_pool() = Default::default();
    *anims_pool() = Default::default();
    *buildings_pool() = Default::default();
    *bullets_pool() = Default::default();
    *infantry_pool() = Default::default();
    *overlays_pool() = Default::default();
    *smudges_pool() = Default::default();
    *teams_pool() = Default::default();
    *teamtypes_pool() = Default::default();
    *terrains_pool() = Default::default();
    *triggers_pool() = Default::default();
    *units_pool() = Default::default();
    *vessels_pool() = Default::default();
    *triggertypes_pool() = Default::default();
    *map_ptr() = Default::default();
    *infantry_types() = [Default::default(); 64];
    *unit_types() = [Default::default(); 64];
    *vessel_types() = [Default::default(); 64];
    *aircraft_types() = [Default::default(); 64];
    *building_types() = [Default::default(); 64];
    *bullet_types() = [Default::default(); 64];
    *overlay_types() = [Default::default(); 64];
    *smudge_types() = [Default::default(); 64];
    *terrain_types() = [Default::default(); 64];
    *anim_types() = [Default::default(); 64];
}

/// Fill one object fixture slot. The slot's `RTTI` is the kind, so the
/// shipped `Is_Techno` RTTI test answers from the fixture alone.
pub unsafe fn set_slot(kind: i32, index: i32, active: bool, target_coord: u32, docking_coord: u32) {
    let slot = slot(kind, index);
    if slot.is_null() {
        return;
    }
    (*slot).RTTI = kind as RTTIType;
    (*slot).ID = index;
    (*slot).IsActive = active as u32;
    (*slot).TargetCoord = target_coord;
    (*slot).DockingCoord = docking_coord;
}

/// Fill one type fixture slot: a `TeamTypes`/`TriggerTypes` pool slot or a
/// reference-table slot, marked with `marker` in its `ID`.
pub unsafe fn set_type(kind: i32, index: i32, marker: i32) {
    if index < 0 || index >= POOL_CAPACITY {
        return;
    }
    let i = index as usize;
    if kind == RTTI_TEAMTYPE as i32 {
        (*teamtypes_pool()).Slots[i].RTTI = kind as RTTIType;
        (*teamtypes_pool()).Slots[i].ID = marker;
    } else if kind == RTTI_TRIGGERTYPE as i32 {
        (*triggertypes_pool()).Slots[i].RTTI = kind as RTTIType;
        (*triggertypes_pool()).Slots[i].ID = marker;
    } else if kind == RTTI_INFANTRYTYPE as i32 {
        (*infantry_types())[i].RTTI = kind as RTTIType;
        (*infantry_types())[i].ID = marker;
    } else if kind == RTTI_UNITTYPE as i32 {
        (*unit_types())[i].RTTI = kind as RTTIType;
        (*unit_types())[i].ID = marker;
    } else if kind == RTTI_VESSELTYPE as i32 {
        (*vessel_types())[i].RTTI = kind as RTTIType;
        (*vessel_types())[i].ID = marker;
    } else if kind == RTTI_AIRCRAFTTYPE as i32 {
        (*aircraft_types())[i].RTTI = kind as RTTIType;
        (*aircraft_types())[i].ID = marker;
    } else if kind == RTTI_BUILDINGTYPE as i32 {
        (*building_types())[i].RTTI = kind as RTTIType;
        (*building_types())[i].ID = marker;
    } else if kind == RTTI_BULLETTYPE as i32 {
        (*bullet_types())[i].RTTI = kind as RTTIType;
        (*bullet_types())[i].ID = marker;
    } else if kind == RTTI_OVERLAYTYPE as i32 {
        (*overlay_types())[i].RTTI = kind as RTTIType;
        (*overlay_types())[i].ID = marker;
    } else if kind == RTTI_SMUDGETYPE as i32 {
        (*smudge_types())[i].RTTI = kind as RTTIType;
        (*smudge_types())[i].ID = marker;
    } else if kind == RTTI_TERRAINTYPE as i32 {
        (*terrain_types())[i].RTTI = kind as RTTIType;
        (*terrain_types())[i].ID = marker;
    } else if kind == RTTI_ANIMTYPE as i32 {
        (*anim_types())[i].RTTI = kind as RTTIType;
        (*anim_types())[i].ID = marker;
    }
}

/// The two recorder counters for an object slot, or `None`.
pub unsafe fn slot_counts(kind: i32, index: i32) -> Option<(i32, i32)> {
    let slot = slot(kind, index);
    if slot.is_null() {
        return None;
    }
    Some(((*slot).TargetCoordCalls, (*slot).DockingCoordCalls))
}

/// `kind * 1000 + index` for the object a pointer names, -1 for null and
/// -2 for a pointer outside the object pools.
unsafe fn object_code(pointer: *mut AbstractClass) -> i32 {
    if pointer.is_null() {
        return -1;
    }
    const KINDS: [i32; 12] = [
        RTTI_AIRCRAFT as i32,
        RTTI_ANIM as i32,
        RTTI_BUILDING as i32,
        RTTI_BULLET as i32,
        RTTI_INFANTRY as i32,
        RTTI_OVERLAY as i32,
        RTTI_SMUDGE as i32,
        RTTI_TEAM as i32,
        RTTI_TERRAIN as i32,
        RTTI_TRIGGER as i32,
        RTTI_UNIT as i32,
        RTTI_VESSEL as i32,
    ];
    for kind in KINDS {
        let mut index = 0;
        while index < POOL_CAPACITY {
            if slot(kind, index) == pointer {
                return kind * 1000 + index;
            }
            index += 1;
        }
    }
    -2
}

unsafe fn pool_index(pointer: *const AbstractTypeClass, kind: i32) -> i32 {
    if pointer.is_null() {
        return -1;
    }
    let mut index = 0;
    while index < POOL_CAPACITY {
        let i = index as usize;
        let candidate: *const AbstractTypeClass = if kind == RTTI_TEAMTYPE as i32 {
            &(*teamtypes_pool()).Slots[i] as *const TeamTypeClass as *const AbstractTypeClass
        } else {
            &(*triggertypes_pool()).Slots[i] as *const TriggerTypeClass as *const AbstractTypeClass
        };
        if candidate == pointer {
            return index;
        }
        index += 1;
    }
    -2
}

unsafe fn teamtype_code(pointer: *mut TeamTypeClass) -> i32 {
    pool_index(pointer as *const AbstractTypeClass, RTTI_TEAMTYPE as i32)
}

unsafe fn triggertype_code(pointer: *mut TriggerTypeClass) -> i32 {
    pool_index(pointer as *const AbstractTypeClass, RTTI_TRIGGERTYPE as i32)
}

/// The fixture `ID` marker of the type a pointer names, -1 for null and
/// -2 for a pointer outside the type pools and tables.
unsafe fn type_code(pointer: *const AbstractTypeClass) -> i32 {
    if pointer.is_null() {
        return -1;
    }
    let mut index = 0;
    while index < POOL_CAPACITY {
        let i = index as usize;
        macro_rules! scan {
            ($table:ident, $class:ty) => {
                if &(*$table())[i] as *const $class as *const AbstractTypeClass == pointer {
                    return (*$table())[i].ID;
                }
            };
        }
        scan!(infantry_types, InfantryTypeClass);
        scan!(unit_types, UnitTypeClass);
        scan!(vessel_types, VesselTypeClass);
        scan!(aircraft_types, AircraftTypeClass);
        scan!(building_types, BuildingTypeClass);
        scan!(bullet_types, BulletTypeClass);
        scan!(overlay_types, OverlayTypeClass);
        scan!(smudge_types, SmudgeTypeClass);
        scan!(terrain_types, TerrainTypeClass);
        scan!(anim_types, AnimTypeClass);
        if &(*teamtypes_pool()).Slots[i] as *const TeamTypeClass as *const AbstractTypeClass
            == pointer
        {
            return (*teamtypes_pool()).Slots[i].ID;
        }
        if &(*triggertypes_pool()).Slots[i] as *const TriggerTypeClass as *const AbstractTypeClass
            == pointer
        {
            return (*triggertypes_pool()).Slots[i].ID;
        }
        index += 1;
    }
    -2
}

/// A stack `TargetClass` holding `bits`, for the `xTargetClass` queries.
unsafe fn xtarget(bits: TARGET) -> TargetClass {
    let mut value: TargetClass = std::mem::zeroed();
    TargetClass::construct_3(&mut value, bits);
    value
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_target_reset() {
    reset_pools();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_set_slot(
    kind: i32,
    index: i32,
    active: i32,
    target_coord: u32,
    docking_coord: u32,
) {
    set_slot(kind, index, active != 0, target_coord, docking_coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_set_type(kind: i32, index: i32, marker: i32) {
    set_type(kind, index, marker);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_set_cell(index: i32, id: i32) {
    (*map_ptr()).Cells[(index & 0x3FFF) as usize].ID = id as i16;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_counts(kind: i32, index: i32, out: *mut i32) {
    if out.is_null() {
        return;
    }
    match slot_counts(kind, index) {
        Some((target, docking)) => {
            *out = target;
            *out.add(1) = docking;
        }
        None => {
            *out = -1;
            *out.add(1) = -1;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_trigger(target: i32, check_active: i32) -> i32 {
    object_code(as_trigger(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_team(target: i32, check_active: i32) -> i32 {
    object_code(as_team(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_teamtype(target: i32) -> i32 {
    teamtype_code(as_teamtype(target))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_animation(target: i32, check_active: i32) -> i32 {
    object_code(as_animation(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_bullet(target: i32, check_active: i32) -> i32 {
    object_code(as_bullet(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_aircraft(target: i32, check_active: i32) -> i32 {
    object_code(as_aircraft(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_techno(target: i32, check_active: i32) -> i32 {
    object_code(as_techno(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_object(target: i32, check_active: i32) -> i32 {
    object_code(as_object(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_unit(target: i32, check_active: i32) -> i32 {
    object_code(as_unit(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_vessel(target: i32, check_active: i32) -> i32 {
    object_code(as_vessel(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_infantry(target: i32, check_active: i32) -> i32 {
    object_code(as_infantry(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_building(target: i32, check_active: i32) -> i32 {
    object_code(as_building(target, check_active != 0) as *mut AbstractClass)
}

#[no_mangle]
pub extern "C" fn cnc_target_target_legal(target: i32) -> i32 {
    target_legal(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_as_cell(target: i32) -> i32 {
    as_cell(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_as_coord(target: i32) -> u32 {
    as_coord(target)
}

#[no_mangle]
pub extern "C" fn cnc_target_as_movement_coord(target: i32) -> u32 {
    as_movement_coord(target)
}

#[no_mangle]
pub extern "C" fn cnc_target_coord_cell(coord: u32) -> i32 {
    coord_cell(coord) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_cell_coord(cell: i32) -> u32 {
    cell_coord(cell as i16)
}

#[no_mangle]
pub extern "C" fn cnc_target_xy_coord(x: i32, y: i32) -> u32 {
    xy_coord(x as u16, y as u16)
}

#[no_mangle]
pub extern "C" fn cnc_target_coord_x(coord: u32) -> i32 {
    coord_x(coord) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_coord_y(coord: u32) -> i32 {
    coord_y(coord) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_cell_x(cell: i32) -> i32 {
    cell_x(cell as i16)
}

#[no_mangle]
pub extern "C" fn cnc_target_cell_y(cell: i32) -> i32 {
    cell_y(cell as i16)
}

#[no_mangle]
pub extern "C" fn cnc_target_build_target(kind: i32, value: i32) -> i32 {
    build_target(kind as RTTIType, value)
}

#[no_mangle]
pub extern "C" fn cnc_target_as_target_cell(cell: i32) -> i32 {
    as_target_cell(cell as i16)
}

#[no_mangle]
pub extern "C" fn cnc_target_as_target_coord(coord: u32) -> i32 {
    as_target_coord(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_technotype(target: i32) -> i32 {
    type_code(as_technotype(target) as *const AbstractTypeClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_as_triggertype(target: i32) -> i32 {
    triggertype_code(as_triggertype(target))
}

#[no_mangle]
pub extern "C" fn cnc_target_target_kind(target: i32) -> i32 {
    target_kind(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_target_value(target: i32) -> i32 {
    target_value(target) as i32
}

#[no_mangle]
pub extern "C" fn cnc_target_is_target(target: i32, kind: i32) -> i32 {
    let answer = match kind {
        k if k == RTTI_TEAM as i32 => is_target_team(target),
        k if k == RTTI_TEAMTYPE as i32 => is_target_teamtype(target),
        k if k == RTTI_TRIGGER as i32 => is_target_trigger(target),
        k if k == RTTI_TRIGGERTYPE as i32 => is_target_triggertype(target),
        k if k == RTTI_INFANTRY as i32 => is_target_infantry(target),
        k if k == RTTI_BULLET as i32 => is_target_bullet(target),
        k if k == RTTI_TERRAIN as i32 => is_target_terrain(target),
        k if k == RTTI_CELL as i32 => is_target_cell(target),
        k if k == RTTI_UNIT as i32 => is_target_unit(target),
        k if k == RTTI_VESSEL as i32 => is_target_vessel(target),
        k if k == RTTI_BUILDING as i32 => is_target_building(target),
        k if k == RTTI_TEMPLATE as i32 => is_target_template(target),
        k if k == RTTI_AIRCRAFT as i32 => is_target_aircraft(target),
        k if k == RTTI_ANIM as i32 => is_target_animation(target),
        k if k == RTTI_NONE as i32 => target_kind(target) == RTTI_NONE,
        _ => false,
    };
    answer as i32
}

/// `TargetClass(TARGET)` round-trips through `As_TARGET`.
#[no_mangle]
pub unsafe extern "C" fn cnc_target_ctor_bits(bits: i32) -> i32 {
    let value = xtarget(bits);
    let ptr = &value as *const TargetClass as *const xTargetClass;
    xTargetClass::As_TARGET(ptr)
}

/// `TargetClass(RTTIType, int)` (`TARGET.H` inline) packs kind and value.
#[no_mangle]
pub unsafe extern "C" fn cnc_target_ctor_rtti(kind: i32, id: i32) -> i32 {
    let mut value: TargetClass = std::mem::zeroed();
    TargetClass::construct_7(&mut value, kind as RTTIType, id);
    xTargetClass::As_TARGET(&value as *const TargetClass as *const xTargetClass)
}

/// `TargetClass(CELL)` (`TARGET.H` inline) packs a cell target.
#[no_mangle]
pub unsafe extern "C" fn cnc_target_ctor_cell(cell: i32) -> i32 {
    let mut value: TargetClass = std::mem::zeroed();
    TargetClass::construct_2(&mut value, cell as i16);
    xTargetClass::As_TARGET(&value as *const TargetClass as *const xTargetClass)
}

/// `TargetClass(AbstractClass const *)`: packs the pointer's RTTI/ID, or
/// `RTTI_NONE` for null (`present` 0). The null mantissa is the shipped
/// uninitialised value; the harness compares only the kind there.
#[no_mangle]
pub unsafe extern "C" fn cnc_target_ctor_abstract(rtti: i32, id: i32, present: i32) -> i32 {
    let mut value: TargetClass = std::mem::zeroed();
    if present != 0 {
        let ptr = AbstractClass {
            RTTI: rtti as RTTIType,
            ID: id,
            ..Default::default()
        };
        TargetClass::construct_4(&mut value, &ptr as *const AbstractClass);
    } else {
        TargetClass::construct_4(&mut value, std::ptr::null());
    }
    xTargetClass::As_TARGET(&value as *const TargetClass as *const xTargetClass)
}

/// `TargetClass(AbstractTypeClass const *)`: as `ctor_abstract`.
#[no_mangle]
pub unsafe extern "C" fn cnc_target_ctor_type(rtti: i32, id: i32, present: i32) -> i32 {
    let mut value: TargetClass = std::mem::zeroed();
    if present != 0 {
        let ptr = AbstractTypeClass {
            RTTI: rtti as RTTIType,
            ID: id,
        };
        TargetClass::construct_5(&mut value, &ptr as *const AbstractTypeClass);
    } else {
        TargetClass::construct_5(&mut value, std::ptr::null());
    }
    xTargetClass::As_TARGET(&value as *const TargetClass as *const xTargetClass)
}

/// `TargetClass(CellClass const *)`: packs `RTTI_CELL` and the cell ID.
#[no_mangle]
pub unsafe extern "C" fn cnc_target_ctor_cellptr(id: i32, present: i32) -> i32 {
    let mut value: TargetClass = std::mem::zeroed();
    if present != 0 {
        let ptr = CellClass { ID: id as i16 };
        TargetClass::construct_6(&mut value, &ptr as *const CellClass);
    } else {
        TargetClass::construct_6(&mut value, std::ptr::null());
    }
    xTargetClass::As_TARGET(&value as *const TargetClass as *const xTargetClass)
}

/// The default `TargetClass` invalidates itself (`TARGET.H` inline).
#[no_mangle]
pub unsafe extern "C" fn cnc_target_ctor_default() -> i32 {
    let mut value: TargetClass = std::mem::zeroed();
    xTargetClass::Invalidate(&mut value as *mut TargetClass as *mut xTargetClass);
    xTargetClass::As_TARGET(&value as *const TargetClass as *const xTargetClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_kind(bits: i32) -> i32 {
    let value = xtarget(bits);
    xTargetClass::to_RTTIType(&value as *const TargetClass as *const xTargetClass) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_value(bits: i32) -> i32 {
    let value = xtarget(bits);
    xTargetClass::Value(&value as *const TargetClass as *const xTargetClass) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_valid(bits: i32) -> i32 {
    let value = xtarget(bits);
    xTargetClass::Is_Valid(&value as *const TargetClass as *const xTargetClass) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_as_abstract(bits: i32, check_active: i32) -> i32 {
    let value = xtarget(bits);
    object_code(xTargetClass::As_Abstract(
        &value as *const TargetClass as *const xTargetClass,
        check_active != 0,
    ) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_as_object(bits: i32, check_active: i32) -> i32 {
    let value = xtarget(bits);
    object_code(xTargetClass::As_Object(
        &value as *const TargetClass as *const xTargetClass,
        check_active != 0,
    ) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_as_techno(bits: i32, check_active: i32) -> i32 {
    let value = xtarget(bits);
    object_code(xTargetClass::As_Techno(
        &value as *const TargetClass as *const xTargetClass,
        check_active != 0,
    ) as *mut AbstractClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_as_typeclass(bits: i32) -> i32 {
    let value = xtarget(bits);
    type_code(xTargetClass::As_TypeClass(
        &value as *const TargetClass as *const xTargetClass,
    ))
}

/// The `ID` of the map cell an `RTTI_CELL` target names, -1 for null.
#[no_mangle]
pub unsafe extern "C" fn cnc_target_xt_as_cell(bits: i32) -> i32 {
    let value = xtarget(bits);
    let ptr = xTargetClass::As_Cell(&value as *const TargetClass as *const xTargetClass);
    if ptr.is_null() {
        -1
    } else {
        (*ptr).ID as i32
    }
}
