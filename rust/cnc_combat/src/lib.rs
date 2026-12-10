//! `Modify_Damage`, `Explosion_Damage`, `Combat_Anim` and `Wide_Area_Damage`
//! from `REDALERT/COMBAT.CPP` -- the Red Alert damage model.
//!
//! `COMBAT.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`: the
//! unit is **176 own live lines**, and the class set is
//! `['CellClass', 'ObjectClass', 'OverlayTypeClass', 'SmudgeClass',
//! 'TechnoClass', 'WarheadTypeClass']`. All six are flattened in
//! `cpp/extracted/combat/combatstub.h`; see that header and
//! `tools/prepare_combat.py` for the closure pins.
//!
//! The shipped arithmetic is pinned here:
//!
//! * `Modify_Damage` returns **0** for inert games, zero damage and
//!   `WARHEAD_NONE`. Negative damage is applied whole only when
//!   `distance < 8` and the mechanical/armor pairing matches; otherwise it
//!   returns 0, and `damage * whead->Modifier[armor]` is the fixed-point
//!   multiply (`FIXED.H`).
//! * The distance shift is `distance /= PIXEL_LEPTON_W/4` (`PIXEL_LEPTON_W` is
//!   256/24 = 10, so 2) when `SpreadFactor` is 0, else
//!   `distance /= SpreadFactor * (PIXEL_LEPTON_W/2)` = 5. Then
//!   `Bound(distance, 0, 16)` clamps (Red Alert's `Bound` does not swap
//!   reordered limits), `damage /= distance`, a distance below 4 lifts damage
//!   to `Rule.MinDamage`, and `Rule.MaxDamage` caps it.
//! * `Explosion_Damage` sweeps `FACING_NONE` through the seven facings, i.e.
//!   the centre cell and its eight neighbours. The list stops at 32 objects.
//! * A building is hit at distance 0 when it is the centre cell's occupier.
//!   Unlike the Tiberian Dawn copy, this one does **not** double high
//!   explosive against aircraft.
//! * `Reduce_Tiberium(strength / 10)` runs only when the overlay is tiberium
//!   and the warhead is a tiberium destroyer; the wall path checks
//!   `whead->IsWallDestroyer || (whead->IsWoodDestroyer && optr->IsWooden)`.
//! * `Combat_Anim` is the warhead's `ExplosionSet` switch; the fixed-point
//!   index is `(count-1) * fixed(min(damage, limit), limit)`.
//! * `Wide_Area_Damage` walks the square of cells within `radius`, skips cells
//!   outside `MAP_CELL_W`/`MAP_CELL_H` and outside radar, scales the raw damage
//!   by `Inverse(fixed(cell_radius, distance))`, and drops a scorch smudge
//!   when the damage is fire above 100.
//!
//! `Warheads` and `OverlayTypes` are rules input. The warhead heap starts in
//! the `WARHEAD.CPP` constructor state; the harness configures the rows it
//! exercises. `Rule` starts with `RULES.CPP:222-263`'s defaults.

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

/// `DEFINES.H:514-516`: 128 by 128 cells.
pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const MAP_CELL_TOTAL: i32 = MAP_CELL_W * MAP_CELL_H;

/// `DISPLAY.H:40-52`.
pub const ICON_LEPTON_W: i32 = 256;

/// The number of objects a single explosion can damage (`objects[32]`).
pub const EXPLOSION_OBJECT_LIMIT: usize = 32;

/// The number of warhead rows the rules loader can produce.
pub const WARHEAD_COUNT: usize = 9;

/// The overlay table size.
pub const OVERLAY_COUNT: usize = 25;

/// The size of the object pool this crate hands to the differential harness.
pub const OBJECT_POOL: usize = 64;

const ZERO_OBJECT: ObjectClass = unsafe { std::mem::zeroed() };

static mut OBJECTS: [ObjectClass; OBJECT_POOL] = [ZERO_OBJECT; OBJECT_POOL];
static mut OBJECT_COUNT: usize = 0;

/// One warhead row (a copy).
pub fn warhead(index: i32) -> WarheadTypeClass {
    unsafe { generated::combat_warheads()[index as usize] }
}

/// Configure one warhead row.
pub fn set_warhead(
    index: i32,
    spread_factor: i32,
    is_wall_destroyer: bool,
    is_wood_destroyer: bool,
    is_tiberium_destroyer: bool,
    explosion_set: i32,
) {
    unsafe {
        let row = &mut generated::combat_warheads_mut()[index as usize];
        row.SpreadFactor = spread_factor;
        row.IsWallDestroyer = is_wall_destroyer;
        row.IsWoodDestroyer = is_wood_destroyer;
        row.IsTiberiumDestroyer = is_tiberium_destroyer;
        row.ExplosionSet = explosion_set;
    }
}

/// Set one `fixed` armor modifier by its stored word, so both halves can use
/// the exact `FIXED.H` value.
pub fn set_warhead_modifier(index: i32, armor: i32, raw: u32) {
    unsafe {
        generated::combat_warheads_mut()[index as usize].Modifier[armor as usize].Raw = raw;
    }
}

/// `Modify_Damage(damage, warhead, armor, distance)`.
pub fn modify_damage(damage: i32, warhead: WarheadType, armor: ArmorType, distance: i32) -> i32 {
    unsafe { generated::Modify_Damage_28(damage, warhead, armor, distance) }
}

/// `Explosion_Damage(coord, strength, source, warhead)`.
///
/// # Safety
/// `source` must be null or a live `TechnoClass`; every occupier the map hands
/// back must be live.
pub unsafe fn explosion_damage(
    coord: u32,
    strength: i32,
    source: *mut TechnoClass,
    warhead: WarheadType,
) {
    generated::Explosion_Damage_29(coord, strength, source, warhead);
}

/// `Combat_Anim(damage, warhead, land)`.
pub fn combat_anim(damage: i32, warhead: WarheadType, land: LandType) -> AnimType {
    unsafe { generated::Combat_Anim_30(damage, warhead, land) }
}

/// `Wide_Area_Damage(coord, radius, rawdamage, source, warhead)`.
///
/// # Safety
/// `source` must be null or a live `TechnoClass`; every cell occupier must be
/// live.
pub unsafe fn wide_area_damage(
    coord: u32,
    radius: u16,
    rawdamage: i32,
    source: *mut TechnoClass,
    warhead: WarheadType,
) {
    generated::Wide_Area_Damage_35(coord, radius, rawdamage, source, warhead);
}

/// Put the map, both rules tables, `Rule`, `Special`, the call counters and
/// the object pool back into their constructor state.
pub fn reset_world() {
    unsafe {
        let map = generated::combat_map_mut();
        for slot in map.Cells.iter_mut() {
            *slot = CellClass::default();
        }
        map.MapCellX = 0;
        map.MapCellY = 0;
        map.MapCellWidth = MAP_CELL_W;
        map.MapCellHeight = MAP_CELL_H;

        *generated::combat_overlays_mut() = [OverlayTypeClass::default(); OVERLAY_COUNT];
        *generated::combat_rule_mut() = RuleClass {
            MinDamage: 1,
            MaxDamage: 1000,
            BridgeStrength: 1000,
        };
        generated::combat_special_mut().IsInert = 0;
        *generated::combat_counts_mut() = CombatCounters::default();

        let warheads = generated::combat_warheads_mut();
        for row in warheads.iter_mut() {
            *row = WarheadTypeClass {
                SpreadFactor: 1,
                IsWallDestroyer: false,
                IsWoodDestroyer: false,
                IsTiberiumDestroyer: false,
                Modifier: [fixed { Raw: 0x10000 }; 5],
                ExplosionSet: 0,
            };
        }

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

/// Set the four radar bounds `Map.In_Radar` reads.
pub fn set_map_bounds(x: i32, y: i32, width: i32, height: i32) {
    unsafe {
        let map = generated::combat_map_mut();
        map.MapCellX = x;
        map.MapCellY = y;
        map.MapCellWidth = width;
        map.MapCellHeight = height;
    }
}

/// Set the three `Rule` fields the unit reads.
pub fn set_rule(min_damage: i32, max_damage: i32, bridge_strength: i32) {
    unsafe {
        *generated::combat_rule_mut() = RuleClass {
            MinDamage: min_damage,
            MaxDamage: max_damage,
            BridgeStrength: bridge_strength,
        };
    }
}

/// Configure one rules-loaded overlay row.
pub fn set_overlay_type(
    overlay: i32,
    is_wall: bool,
    is_wooden: bool,
    is_tiberium: bool,
    is_crushable: bool,
    damage_points: i32,
    damage_levels: i32,
) {
    unsafe {
        let row = &mut generated::combat_overlays_mut()[overlay as usize];
        row.IsWall = is_wall as u32;
        row.IsWooden = is_wooden as u32;
        row.IsTiberium = is_tiberium as u32;
        row.IsCrushable = is_crushable as u32;
        row.DamagePoints = damage_points;
        row.DamageLevels = damage_levels;
    }
}

/// A raw pointer to one map cell.
///
/// # Safety
/// `cell` must be in `0..16384`.
pub unsafe fn cell(cell_index: i32) -> *mut CellClass {
    &raw mut generated::combat_map_mut().Cells[cell_index as usize]
}

/// Cell number of a coordinate, the shipped `Coord_Cell`.
pub fn coord_cell(coord: u32) -> i16 {
    unsafe { generated::Coord_Cell_9(coord) }
}

/// A coordinate from a cell, the shipped `Cell_Coord` (cell centre).
pub fn cell_coord(cell_index: i16) -> u32 {
    unsafe { generated::Cell_Coord_14(cell_index) }
}

/// A cell from a zero-lepton X/Y cell pair, the shipped `XY_Cell`.
pub fn xy_cell(x: i32, y: i32) -> i16 {
    unsafe { generated::XY_Cell_12(x, y) }
}

/// A zero-lepton coordinate from an X/Y cell pair, the layout `COMBAT.CPP`
/// consumes (`X.Cell` in bits 8..14, `Y.Cell` bits 24..30).
pub fn xy_coord(x: i32, y: i32) -> u32 {
    ((y as u32 & 0x7F) << 24) | ((x as u32 & 0x7F) << 8)
}

/// A coordinate from an X/Y lepton pair, the shipped `XY_Coord`.
pub fn xy_lepton_coord(x: u16, y: u16) -> u32 {
    unsafe { generated::XY_Coord_13(x, y) }
}

/// Add one object to a cell's occupier chain and return it.
///
/// # Safety
/// `cell_index` must be in `0..16384`.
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
pub unsafe extern "C" fn cnc_combat_explosion_damage(
    coord: u32,
    strength: i32,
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

/// # Safety
/// `source` must be null or a live object in this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_wide_area_damage(
    coord: u32,
    radius: i32,
    rawdamage: i32,
    source: *mut ObjectClass,
    warhead: i32,
) {
    wide_area_damage(
        coord,
        radius as u16,
        rawdamage,
        source as *mut TechnoClass,
        warhead as WarheadType,
    );
}

#[no_mangle]
pub extern "C" fn cnc_combat_modify_damage(
    damage: i32,
    warhead: i32,
    armor: i32,
    distance: i32,
) -> i32 {
    modify_damage(damage, warhead as WarheadType, armor as ArmorType, distance)
}

#[no_mangle]
pub extern "C" fn cnc_combat_combat_anim(damage: i32, warhead: i32, land: i32) -> i32 {
    combat_anim(damage, warhead as WarheadType, land as LandType) as i32
}

#[no_mangle]
pub extern "C" fn cnc_combat_reset() {
    reset_world();
}

#[no_mangle]
pub extern "C" fn cnc_combat_set_inert(inert: i32) {
    set_inert(inert != 0);
}

#[no_mangle]
pub extern "C" fn cnc_combat_set_rule(min_damage: i32, max_damage: i32, bridge_strength: i32) {
    set_rule(min_damage, max_damage, bridge_strength);
}

#[no_mangle]
pub extern "C" fn cnc_combat_set_map_bounds(x: i32, y: i32, width: i32, height: i32) {
    set_map_bounds(x, y, width, height);
}

#[no_mangle]
pub extern "C" fn cnc_combat_set_warhead(
    index: i32,
    spread_factor: i32,
    is_wall_destroyer: i32,
    is_wood_destroyer: i32,
    is_tiberium_destroyer: i32,
    explosion_set: i32,
) {
    set_warhead(
        index,
        spread_factor,
        is_wall_destroyer != 0,
        is_wood_destroyer != 0,
        is_tiberium_destroyer != 0,
        explosion_set,
    );
}

#[no_mangle]
pub extern "C" fn cnc_combat_set_warhead_modifier(index: i32, armor: i32, raw: u32) {
    set_warhead_modifier(index, armor, raw);
}

#[no_mangle]
pub extern "C" fn cnc_combat_set_overlay_type(
    overlay: i32,
    is_wall: i32,
    is_wooden: i32,
    is_tiberium: i32,
    is_crushable: i32,
    damage_points: i32,
    damage_levels: i32,
) {
    set_overlay_type(
        overlay,
        is_wall != 0,
        is_wooden != 0,
        is_tiberium != 0,
        is_crushable != 0,
        damage_points,
        damage_levels,
    );
}

/// # Safety
/// `cell_index` must be in `0..16384`.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_configure_cell(
    cell_index: i32,
    ttype: i32,
    overlay: i32,
    overlay_data: i32,
    land: i32,
    owner: i32,
) {
    let slot = &mut *cell(cell_index);
    slot.TType = ttype as TemplateType;
    slot.Overlay = overlay as OverlayType;
    slot.OverlayData = overlay_data as u8;
    slot.Land = land as LandType;
    slot.Owner = owner as HousesType;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_overlay(cell_index: i32) -> i32 {
    (*cell(cell_index)).Overlay as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_overlay_data(cell_index: i32) -> i32 {
    (*cell(cell_index)).OverlayData as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_ttype(cell_index: i32) -> i32 {
    (*cell(cell_index)).TType as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_owner(cell_index: i32) -> i32 {
    (*cell(cell_index)).Owner as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_recalc_calls(cell_index: i32) -> i32 {
    (*cell(cell_index)).RecalcCalls
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_redraw_calls(cell_index: i32) -> i32 {
    (*cell(cell_index)).RedrawCalls
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_wall_updates(cell_index: i32) -> i32 {
    (*cell(cell_index)).WallUpdates
}

/// # Safety
/// `cell_index` must be in `0..16384`.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_add_object(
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
pub unsafe extern "C" fn cnc_combat_object_set_next(
    object: *mut ObjectClass,
    next: *mut ObjectClass,
) {
    (*object).Next = next;
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_object_is_to_damage(object: *mut ObjectClass) -> i32 {
    (*object).IsToDamage as i32
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_object_damage_calls(object: *mut ObjectClass) -> i32 {
    (*object).DamageCalls
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_object_last_damage(object: *mut ObjectClass) -> i32 {
    (*object).LastDamage
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_object_last_distance(object: *mut ObjectClass) -> i32 {
    (*object).LastDistance
}

/// # Safety
/// `object` must come from this crate's pool.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_object_last_warhead(object: *mut ObjectClass) -> i32 {
    (*object).LastWarhead as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_coord_cell(coord: u32) -> i32 {
    coord_cell(coord) as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_cell_coord(cell_index: i32) -> u32 {
    cell_coord(cell_index as i16)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_detach_calls() -> i32 {
    generated::combat_counts().DetachCalls
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_zone_resets() -> i32 {
    generated::combat_counts().ZoneResets
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_bridge_destroys() -> i32 {
    generated::combat_counts().BridgeDestroys
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_last_bridge_cell() -> i32 {
    generated::combat_counts().LastBridgeCell
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_combat_smudge_count() -> i32 {
    generated::combat_counts().SmudgeCount
}

/// # Safety
/// `index` must be in `0..cnc_combat_smudge_count()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_smudge_type(index: i32) -> i32 {
    generated::combat_counts().SmudgeTypeLog[index as usize] as i32
}

/// # Safety
/// `index` must be in `0..cnc_combat_smudge_count()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_combat_smudge_coord(index: i32) -> u32 {
    generated::combat_counts().SmudgeCoordLog[index as usize]
}
