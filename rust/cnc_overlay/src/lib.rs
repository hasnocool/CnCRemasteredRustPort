//! `OverlayClass` from `REDALERT/OVERLAY.CPP` / `OVERLAY.H`.
//!
//! An overlay is the carpet layer: `Init` empties the pool; the pool
//! `new`/`delete` allocate and free the first unused slot; the constructor
//! records the overlay type and, with a cell, marks itself down, which writes
//! the cell's `Overlay`/`OverlayData`, redraws it, recalculates it, and then
//! deletes the object; `Mark(MARK_DOWN)` is the same placement for an object
//! that is already constructed. `Read_INI`/`Write_INI` round-trip the per-cell
//! overlay bytes (`OverlayPack`) and the legacy per-cell entry list.
//!
//! The shipped unit includes `function.h`, the umbrella that pulls in the whole
//! object model; measured, its live lines reach only `Overlays`,
//! `OverlayTypes`, `OverlayTypeClass`, `ObjectClass`, `CellClass`, `Map`,
//! `Buildings`/`BuildingClass`, `Distance`, the INI class, the two straws, the
//! two pipes and the game globals. `cpp/extracted/overlay/overlaystub.h`
//! flattens exactly those, with the one concrete derived class driving the
//! base dispatch the translator cannot express.
//!
//! **The constants are the risk.** `RTTI_OVERLAY` is **15**
//! (`DEFINES.H:422-438`), the overlay numbering is the shipped signed-char
//! enum (`OVERLAY_NONE` -1, `OVERLAY_WOOD_CRATE` 21, `OVERLAY_STEEL_CRATE` 22,
//! `OVERLAY_WATER_CRATE` 24), `SPEED_TRACK` is 1 and `SPEED_FLOAT` 4
//! (`DEFINES.H:3137-3144`), `LAND_TIBERIUM` is 5 (`DEFINES.H:2926-2940`), and
//! the map is 128 by 128 (`DEFINES.H:514-516`).
//!
//! Three closure policies are declared, not hidden: the cell clearance
//! predicates reduce to the per-cell locomotion flags, `Tiberium_Adjust` keeps
//! only the reached data step, and the LCW straw/pipe are pass-through halves
//! so the INI round trip is the same bytes on both sides.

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

pub use generated::{
    BufferPipe, BufferStraw, BuildingClass, BuildingHeapClass, CCINIClass, CellClass, LCWPipe,
    LCWStraw, MapClass, NoInitClass, ObjectClass, ObjectTypeClass, OverlayClass, OverlayHeapClass,
    OverlayTypeClass, OverlayTypeHeapClass, SessionClass,
};

/// The shipped `DEFINES.H` values the unit's own bodies name.
pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const MAP_CELL_TOTAL: usize = (MAP_CELL_W * MAP_CELL_H) as usize;
pub const RTTI_OVERLAY: u8 = generated::RTTIType_RTTI_OVERLAY;
pub const RTTI_OVERLAYTYPE: u8 = generated::RTTIType_RTTI_OVERLAYTYPE;
pub const MARK_UP: u8 = generated::MarkType_MARK_UP;
pub const MARK_DOWN: u8 = generated::MarkType_MARK_DOWN;
pub const MARK_CHANGE: u8 = generated::MarkType_MARK_CHANGE;
pub const OVERLAY_NONE: i8 = generated::OverlayType_OVERLAY_NONE;
pub const OVERLAY_SANDBAG_WALL: i8 = generated::OverlayType_OVERLAY_SANDBAG_WALL;
pub const OVERLAY_WOOD_CRATE: i8 = generated::OverlayType_OVERLAY_WOOD_CRATE;
pub const OVERLAY_STEEL_CRATE: i8 = generated::OverlayType_OVERLAY_STEEL_CRATE;
pub const OVERLAY_WATER_CRATE: i8 = generated::OverlayType_OVERLAY_WATER_CRATE;
pub const SPEED_TRACK: i8 = generated::SpeedType_SPEED_TRACK;
pub const SPEED_FLOAT: i8 = generated::SpeedType_SPEED_FLOAT;
pub const LAND_CLEAR: i8 = generated::LandType_LAND_CLEAR;
pub const LAND_TIBERIUM: i8 = generated::LandType_LAND_TIBERIUM;
pub const HOUSE_NONE: i8 = generated::HousesType_HOUSE_NONE;
pub const MZONE_NORMAL: u8 = generated::MZoneType_MZONE_NORMAL;
pub const MZONE_CRUSHER: u8 = generated::MZoneType_MZONE_CRUSHER;
pub const GAME_NORMAL: i8 = generated::GameType_GAME_NORMAL;

/// The single pool buffer, leaked once. The shipped pool is a static array and
/// is never freed; the same is true here.
static mut OVERLAY_POOL: *mut OverlayClass = std::ptr::null_mut();
static mut OVERLAY_POOL_LEN: usize = 0;

static mut OVERLAY_INI: std::cell::LazyCell<CCINIClass> =
    std::cell::LazyCell::new(|| CCINIClass::default());

/// One cell's observable state.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CellState {
    pub overlay: i8,
    pub overlay_data: u8,
    pub owner: i8,
    pub land: i8,
    pub clear_foot: bool,
    pub clear_float: bool,
    pub redraw_count: i32,
    pub recalc_count: i32,
    pub wall_update_count: i32,
    pub tiberium_adjust_count: i32,
}

/// The map's counters.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MapCounters {
    pub zone_reset: i32,
    pub zone_method: i32,
    pub overlap_up: i32,
    pub overlap_down: i32,
    pub remove: i32,
    pub submit: i32,
    pub flag_to_redraw: i32,
}

fn default_cell(index: i32) -> CellClass {
    CellClass {
        ID: index as i16,
        Overlay: OVERLAY_NONE,
        OverlayData: 0,
        Owner: HOUSE_NONE,
        Land: LAND_CLEAR,
        ClearFoot: 1,
        ClearFloat: 1,
        RedrawCount: 0,
        RecalcCount: 0,
        WallUpdateCount: 0,
        TiberiumAdjustCount: 0,
    }
}

/// Reset the map to the shipped defaults: 128 by 128, every cell
/// `OVERLAY_NONE`, clear for both locomotion kinds, no redraws requested.
pub unsafe fn map_reset() {
    let map = generated::map_mut();
    map.MapCellX = 0;
    map.MapCellY = 0;
    map.MapCellWidth = MAP_CELL_W;
    map.MapCellHeight = MAP_CELL_H;
    map.ZoneResetCount = 0;
    map.ZoneResetMethod = 0;
    map.OverlapUpCount = 0;
    map.OverlapDownCount = 0;
    map.RemoveCount = 0;
    map.SubmitCount = 0;
    map.FlagToRedraw = 0;
    for index in 0..MAP_CELL_TOTAL {
        map.Array[index] = default_cell(index as i32);
    }
}

unsafe fn types_reset() {
    let types = generated::overlay_types_mut();
    types.Active = 0;
    for index in 0..256 {
        let entry = &mut *OverlayTypeHeapClass::Ptr(types, index);
        entry.Type = OVERLAY_NONE;
        entry.Land = LAND_CLEAR;
        entry.IsWall = false;
        entry.IsCrate = false;
        entry.IsCrushable = false;
    }
}

unsafe fn buildings_reset() {
    let buildings = generated::buildings_mut();
    buildings.CountValue = 0;
    for index in 0..256 {
        let entry = &mut buildings.Cells[index];
        entry.Center = 0;
        entry.House = HOUSE_NONE;
    }
}

/// Allocate the pool buffer once and hand it to the shipped heap.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_pool_init(count: i32) {
    let mut len = if count <= 0 { 512usize } else { count as usize };
    if len > 512 {
        len = 512;
    }
    if OVERLAY_POOL.is_null() || OVERLAY_POOL_LEN < len {
        if !OVERLAY_POOL.is_null() {
            let old = std::ptr::slice_from_raw_parts_mut(OVERLAY_POOL, OVERLAY_POOL_LEN);
            drop(Box::from_raw(old));
        }
        let mut values: Vec<OverlayClass> = Vec::with_capacity(len);
        for _ in 0..len {
            values.push(std::mem::zeroed());
        }
        let mut boxed = values.into_boxed_slice();
        OVERLAY_POOL = boxed.as_mut_ptr();
        OVERLAY_POOL_LEN = len;
        std::mem::forget(boxed);
    }
    OverlayHeapClass::Set_Heap(
        generated::overlays_mut(),
        OVERLAY_POOL as *mut std::ffi::c_void,
        len as i32,
        std::mem::size_of::<OverlayClass>() as i32,
    );
    map_reset();
    types_reset();
    buildings_reset();
}

/// Reset the two game flags, the INI format selector and the session type.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_world_reset(
    game_active: i32,
    scenario_init: i32,
    new_ini_format: i32,
    session_type: i32,
) {
    *generated::game_active_mut() = game_active != 0;
    *generated::scenario_init_mut() = scenario_init;
    *generated::new_ini_format_mut() = new_ini_format;
    generated::session_mut().Type = session_type as i8;
}

/// `OverlayClass::Init`: `Overlays.Free_All()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_init() {
    OverlayClass::Init();
}

/// `new OverlayClass(type, pos)`: the shipped pool operator new followed by
/// the constructor. With a real cell the constructor marks itself down and
/// deletes itself, exactly as the shipped code does; the returned pointer is
/// then only an observation of the allocation that was made.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_new(type_: i32, pos: i32, house: i32) -> *mut OverlayClass {
    let memory =
        OverlayClass::operator_new_1(std::mem::size_of::<OverlayClass>()) as *mut OverlayClass;
    if memory.is_null() {
        return std::ptr::null_mut();
    }
    OverlayClass::construct_2(memory, type_ as i8, pos as i16, house as i8);
    memory
}

/// The shipped `delete` of an overlay object: destructor, then pool delete.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_delete(object: *mut OverlayClass) {
    generated::CNC_Overlay_Delete_This_17(object);
}

/// `OverlayClass::Mark`.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_mark(object: *mut OverlayClass, mark: u8) -> i32 {
    if object.is_null() {
        return 0;
    }
    OverlayClass::Mark(&mut *object, mark) as i32
}

/// Put an allocated overlay in the state `Unlimbo` leaves a placed object in,
/// so `Mark(MARK_UP)`/`Mark(MARK_DOWN)` can be exercised without the
/// constructor's self-delete.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_prepare_placed(
    object: *mut OverlayClass,
    coord: u32,
    is_down: i32,
) {
    if object.is_null() {
        return;
    }
    (*object).Coord = coord;
    (*object).IsInLimbo = 0;
    (*object).IsDown = is_down as u32;
}

/// Set one overlay type's reached fields.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_type_set(
    slot: i32,
    type_: i32,
    land: i32,
    is_wall: i32,
    is_crate: i32,
    is_crushable: i32,
) {
    let entry = &mut *OverlayTypeHeapClass::Ptr(generated::overlay_types_mut(), slot);
    entry.Type = type_ as i8;
    entry.Land = land as i8;
    entry.IsWall = is_wall != 0;
    entry.IsCrate = is_crate != 0;
    entry.IsCrushable = is_crushable != 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_set_dims(x: i32, y: i32, w: i32, h: i32) {
    let map = generated::map_mut();
    map.MapCellX = x;
    map.MapCellY = y;
    map.MapCellWidth = w;
    map.MapCellHeight = h;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_cell_set(
    cell: i32,
    overlay: i32,
    overlay_data: i32,
    owner: i32,
    land: i32,
    clear_foot: i32,
    clear_float: i32,
) {
    if cell < 0 || cell as usize >= MAP_CELL_TOTAL {
        return;
    }
    let map = generated::map_mut();
    let entry = &mut map.Array[cell as usize];
    entry.Overlay = overlay as i8;
    entry.OverlayData = overlay_data as u8;
    entry.Owner = owner as i8;
    entry.Land = land as i8;
    entry.ClearFoot = (clear_foot != 0) as u8;
    entry.ClearFloat = (clear_float != 0) as u8;
}

pub unsafe fn cell_state(cell: i32) -> CellState {
    let entry = &generated::map_mut().Array[cell as usize];
    CellState {
        overlay: entry.Overlay,
        overlay_data: entry.OverlayData,
        owner: entry.Owner,
        land: entry.Land,
        clear_foot: entry.ClearFoot != 0,
        clear_float: entry.ClearFloat != 0,
        redraw_count: entry.RedrawCount,
        recalc_count: entry.RecalcCount,
        wall_update_count: entry.WallUpdateCount,
        tiberium_adjust_count: entry.TiberiumAdjustCount,
    }
}

pub unsafe fn map_counters() -> MapCounters {
    let map = generated::map_mut();
    MapCounters {
        zone_reset: map.ZoneResetCount,
        zone_method: map.ZoneResetMethod,
        overlap_up: map.OverlapUpCount,
        overlap_down: map.OverlapDownCount,
        remove: map.RemoveCount,
        submit: map.SubmitCount,
        flag_to_redraw: map.FlagToRedraw,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_overlay(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Overlay as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_overlay_data(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].OverlayData as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_owner(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Owner as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_land(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Land as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_redraw(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].RedrawCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_recalc(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].RecalcCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_wall_updates(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].WallUpdateCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_cell_tiberium_adjusts(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].TiberiumAdjustCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_zone_resets() -> i32 {
    generated::map_mut().ZoneResetCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_zone_method() -> i32 {
    generated::map_mut().ZoneResetMethod
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_overlap_up() -> i32 {
    generated::map_mut().OverlapUpCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_flag_to_redraw() -> i32 {
    generated::map_mut().FlagToRedraw
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_remove_count() -> i32 {
    generated::map_mut().RemoveCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_map_submit_count() -> i32 {
    generated::map_mut().SubmitCount
}

/// The reached overlay object fields.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_rtti(object: *const OverlayClass) -> i32 {
    (*object).RTTI as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_id(object: *const OverlayClass) -> i32 {
    (*object).ID
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_coord(object: *const OverlayClass) -> u32 {
    (*object).Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_is_active(object: *const OverlayClass) -> i32 {
    (*object).IsActive as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_is_down(object: *const OverlayClass) -> i32 {
    (*object).IsDown as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_is_in_limbo(object: *const OverlayClass) -> i32 {
    (*object).IsInLimbo as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_is_to_display(object: *const OverlayClass) -> i32 {
    (*object).IsToDisplay as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_class_type(object: *const OverlayClass) -> i32 {
    (*(*object).Class).Type as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_class_is_wall(object: *const OverlayClass) -> i32 {
    (*(*object).Class).IsWall as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_class_is_crate(object: *const OverlayClass) -> i32 {
    (*(*object).Class).IsCrate as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_pool_active() -> i32 {
    OverlayHeapClass::Active_Count(generated::overlays_mut())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_pool_id(object: *const OverlayClass) -> i32 {
    OverlayHeapClass::ID(generated::overlays_mut(), object as *const std::ffi::c_void)
}

/// The building pool the wall-ownership scan walks.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_buildings_reset() {
    let buildings = generated::buildings_mut();
    buildings.CountValue = 0;
    for index in 0..256 {
        let entry = &mut buildings.Cells[index];
        entry.Center = 0;
        entry.House = HOUSE_NONE;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_building_set(index: i32, center: u32, house: i32) {
    if index < 0 || index >= 256 {
        return;
    }
    let buildings = generated::buildings_mut();
    let entry = &mut buildings.Cells[index as usize];
    entry.Center = center;
    entry.House = house as i8;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_buildings_count_set(count: i32) {
    generated::buildings_mut().CountValue = count;
}

// ---------------------------------------------------------------------------
// The INI surface: the harness drives the same configuration into both sides.
// ---------------------------------------------------------------------------

unsafe fn ini_mut() -> &'static mut CCINIClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut OVERLAY_INI)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_ini_reset() {
    *ini_mut() = CCINIClass::default();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_ini_add_entry(name: *const std::ffi::c_char, type_: i32) {
    CCINIClass::Add_Entry(ini_mut(), name, type_ as i8);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_ini_set_pack(block: *const std::ffi::c_void, len: i32) {
    CCINIClass::Put_UUBlock(
        ini_mut(),
        b"OverlayPack".as_ptr() as *const std::ffi::c_char,
        block,
        len,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_ini_pack(buffer: *mut std::ffi::c_void, len: i32) -> i32 {
    CCINIClass::Get_UUBlock(
        ini_mut(),
        b"OverlayPack".as_ptr() as *const std::ffi::c_char,
        buffer,
        len,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_read_ini() {
    OverlayClass::Read_INI(ini_mut());
}

#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_write_ini() {
    OverlayClass::Write_INI(ini_mut());
}

/// A cell index from a 7-bit pair, the way the map packs one.
#[no_mangle]
pub unsafe extern "C" fn cnc_overlay_xy_cell(x: i32, y: i32) -> i32 {
    generated::XY_Cell_3(x, y) as i32
}
