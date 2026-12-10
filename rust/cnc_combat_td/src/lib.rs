//! `Modify_Damage` and `Explosion_Damage` from
//! `TIBERIANDAWN/COMBAT.CPP` -- the Tiberian Dawn damage model.
//!
//! `COMBAT.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`: the
//! unit is **76 own live lines**, and the class set is
//! `['CellClass', 'ObjectClass', 'OverlayTypeClass', 'TechnoClass',
//! 'WarheadTypeClass']`. All five are flattened in
//! `cpp/extracted/combat_td/combatstub.h`; see that header and
//! `tools/prepare_combat_td.py` for the closure pins.
//!
//! The shipped arithmetic is pinned here:
//!
//! * `Modify_Damage` returns **0** for inert games, zero damage and
//!   `WARHEAD_NONE`. Otherwise the warhead's armor modifier goes through
//!   `Fixed_To_Cardinal` -- a 32-bit multiply, `+ 0x80`, `0xFFFF` when the high
//!   byte is set, else `>> 8` (`COORDA.ASM:111`).
//! * The distance shift is `distance >>= whead->SpreadFactor`, then
//!   `Bound(distance, 0, 16)` (the shipped asm swaps out-of-order limits), then
//!   `damage >>= distance`. The shipped comment about a minimum of one damage
//!   point describes no code: the body has no `max(1, ...)`, so damage can
//!   reach zero.
//! * `Explosion_Damage` sweeps `FACING_NONE` through the seven facings, i.e.
//!   the centre cell and its eight neighbours (the `FACING_NONE` pass uses the
//!   centre cell and `FACING_COUNT` is 8). The list stops at 32 objects.
//! * A building is hit at distance 0 when it is the centre cell's occupier.
//!   High explosive doubles damage against `RTTI_AIRCRAFT` only.
//! * `Reduce_Tiberium(strength / 10)` is unconditional, then the wall path
//!   checks `whead->IsWallDestroyer || (whead->IsWoodDestroyer &&
//!   optr->IsWooden)`.
//!
//! `Warheads` is the shipped `CONST.CPP:111` table; the overlay table is
//! rules input and starts with no wall configured.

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
    include!("generated.rs");
}

pub use generated::*;

/// `DISPLAY.H:44`'s `ICON_LEPTON_W`; the explosion radius is
/// `ICON_LEPTON_W + ICON_LEPTON_W / 2`.
pub const ICON_LEPTON_W: i32 = 256;

/// `DEFINES.H:277`'s `MAP_CELL_TOTAL`, 64 by 64.
pub const MAP_CELL_TOTAL: i32 = 4096;

/// The number of objects a single explosion can damage (`objects[32]`).
pub const EXPLOSION_OBJECT_LIMIT: usize = 32;

/// The size of the object pool this crate hands to the differential harness.
pub const OBJECT_POOL: usize = 64;

const ZERO_OBJECT: ObjectClass = unsafe { std::mem::zeroed() };

static mut OBJECTS: [ObjectClass; OBJECT_POOL] = [ZERO_OBJECT; OBJECT_POOL];
static mut OBJECT_COUNT: usize = 0;

/// One warhead row of the shipped table (a copy).
pub fn warhead(index: i32) -> WarheadTypeClass {
    unsafe { generated::combat_warheads()[index as usize] }
}

/// `Modify_Damage(damage, warhead, armor, distance)`.
pub fn modify_damage(damage: i32, warhead: WarheadType, armor: ArmorType, distance: i32) -> i32 {
    unsafe { generated::Modify_Damage_14(damage, warhead, armor, distance) }
}

/// `Explosion_Damage(coord, strength, source, warhead)`.
///
/// # Safety
/// `source` must be null or a live `TechnoClass`; every occupier the map hands
/// back must be live.
pub unsafe fn explosion_damage(
    coord: u32,
    strength: u32,
    source: *mut TechnoClass,
    warhead: WarheadType,
) {
    generated::Explosion_Damage_15(coord, strength, source, warhead);
}

/// Put the map, the overlay table, `Special` and the object pool back into
/// their constructor state.
pub fn reset_world() {
    unsafe {
        let map = generated::combat_map_mut();
        for cell in map.Cells.iter_mut() {
            *cell = CellClass::default();
        }
        *generated::combat_overlays_mut() = [OverlayTypeClass::default(); 30];
        generated::combat_special_mut().IsInert = 0;
        OBJECTS = [ZERO_OBJECT; OBJECT_POOL];
        OBJECT_COUNT = 0;
    }
}

/// Set `Special.IsInert`.
pub fn set_inert(inert: bool) {
    unsafe {
        generated::combat_special_mut().IsInert = inert as u32;
    }
}

/// Configure one rules-loaded overlay row.
pub fn set_overlay_type(
    overlay: i32,
    is_wall: bool,
    is_wooden: bool,
    damage_points: i32,
    damage_levels: i32,
) {
    unsafe {
        let row = &mut generated::combat_overlays_mut()[overlay as usize];
        row.IsWall = is_wall as u32;
        row.IsWooden = is_wooden as u32;
        row.DamagePoints = damage_points;
        row.DamageLevels = damage_levels;
    }
}

/// A raw pointer to one map cell.
///
/// # Safety
/// `cell` must be in `0..4096`.
pub unsafe fn cell(cell: i32) -> *mut CellClass {
    &raw mut generated::combat_map_mut().Cells[cell as usize]
}

/// Cell number of a coordinate, the shipped `Coord_Cell`.
pub fn coord_cell(coord: u32) -> i16 {
    unsafe { generated::Coord_Cell_3(coord) }
}

/// A cell coordinate from a zero-lepton X/Y cell pair, the layout `COMBAT.CPP`
/// consumes.
pub fn xy_coord(x: i32, y: i32) -> u32 {
    ((y as u32) << 24) | ((x as u32 & 0xFF) << 8)
}

/// Add one object to a cell's occupier chain and return it.
///
/// # Safety
/// `cell` must be in `0..4096`.
pub unsafe fn add_object(
    cell_index: i32,
    rtti: RTTIType,
    center: u32,
    is_down: bool,
    is_in_limbo: bool,
    is_active: bool,
) -> *mut ObjectClass {
    let index = OBJECT_COUNT;
    if index >= OBJECT_POOL {
        return std::ptr::null_mut();
    }
    OBJECT_COUNT = index + 1;
    let object = &raw mut OBJECTS[index];
    (*object).RTTI = rtti;
    (*object).Center = center;
    (*object).IsDown = is_down as u32;
    (*object).IsInLimbo = is_in_limbo as u32;
    (*object).IsActive = is_active as u32;
    (*object).IsToDamage = 0;
    (*object).Next = std::ptr::null_mut();
    (*object).DamageCalls = 0;
    (*object).LastDamage = 0;
    (*object).LastDistance = 0;
    (*object).LastWarhead = WarheadType_WARHEAD_NONE;
    (*object).LastSource = std::ptr::null_mut();

    let slot = &raw mut generated::combat_map_mut().Cells[cell_index as usize];
    let mut link = &raw mut (*slot).OccupierPtr;
    while !(*link).is_null() {
        link = &raw mut (**link).Next;
    }
    *link = object;
    object
}

/// `TechnoClass` view of an object in the pool, for `source`.
///
/// # Safety
/// `object` must come from [`add_object`].
pub unsafe fn as_techno(object: *mut ObjectClass) -> *mut TechnoClass {
    object as *mut TechnoClass
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// `source` must be null or a live object in this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_explosion_damage(
    coord: u32,
    strength: u32,
    source: *mut ObjectClass,
    warhead: i32,
) {
    explosion_damage(
        coord,
        strength,
        source as *mut TechnoClass,
        warhead as WarheadType,
    );
}

#[no_mangle]
pub extern "C" fn cnc_combat_td_modify_damage(
    damage: i32,
    warhead: i32,
    armor: i32,
    distance: i32,
) -> i32 {
    modify_damage(damage, warhead as WarheadType, armor as ArmorType, distance)
}

#[no_mangle]
pub extern "C" fn cnc_combat_td_reset() {
    reset_world();
}

#[no_mangle]
pub extern "C" fn cnc_combat_td_set_inert(inert: i32) {
    set_inert(inert != 0);
}

#[no_mangle]
pub extern "C" fn cnc_combat_td_set_overlay_type(
    overlay: i32,
    is_wall: i32,
    is_wooden: i32,
    damage_points: i32,
    damage_levels: i32,
) {
    set_overlay_type(
        overlay,
        is_wall != 0,
        is_wooden != 0,
        damage_points,
        damage_levels,
    );
}

/// # Safety
/// `cell` must be in `0..4096`.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_configure_cell(
    cell_index: i32,
    overlay: i32,
    overlay_data: i32,
    land: i32,
    owner: i32,
) {
    let slot = &mut *cell(cell_index);
    slot.Overlay = overlay as OverlayType;
    slot.OverlayData = overlay_data as u8;
    slot.Land = land as LandType;
    slot.Owner = owner as HousesType;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_td_cell_overlay(cell_index: i32) -> i32 {
    (*cell(cell_index)).Overlay as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_td_cell_overlay_data(cell_index: i32) -> i32 {
    (*cell(cell_index)).OverlayData as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_td_cell_recalc_calls(cell_index: i32) -> i32 {
    (*cell(cell_index)).RecalcCalls
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_td_cell_redraw_calls(cell_index: i32) -> i32 {
    (*cell(cell_index)).RedrawCalls
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_td_cell_wall_updates(cell_index: i32) -> i32 {
    (*cell(cell_index)).WallUpdates
}

/// # Safety
/// `cell` must be in `0..4096`.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_add_object(
    cell_index: i32,
    rtti: i32,
    center: u32,
    is_down: i32,
    is_in_limbo: i32,
    is_active: i32,
) -> *mut ObjectClass {
    add_object(
        cell_index,
        rtti as RTTIType,
        center,
        is_down != 0,
        is_in_limbo != 0,
        is_active != 0,
    )
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_object_set_next(
    object: *mut ObjectClass,
    next: *mut ObjectClass,
) {
    (*object).Next = next;
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_object_is_to_damage(object: *mut ObjectClass) -> i32 {
    (*object).IsToDamage as i32
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_object_damage_calls(object: *mut ObjectClass) -> i32 {
    (*object).DamageCalls
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_object_last_damage(object: *mut ObjectClass) -> i32 {
    (*object).LastDamage
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_object_last_distance(object: *mut ObjectClass) -> i32 {
    (*object).LastDistance
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_td_object_last_warhead(object: *mut ObjectClass) -> i32 {
    (*object).LastWarhead as i32
}
