//! `OverlayClass` from `TIBERIANDAWN/OVERLAY.CPP` (Tiberian Dawn).
//!
//! The unit is the transitory overlay object: it writes its type into the
//! map's cell data, deletes itself when marked down, and reads/writes the
//! `[OVERLAY]` INI section. The closure is flattened in
//! `cpp/extracted/overlay_td/overlaystub.h`; the translation is
//! `src/generated.rs`.
//!
//! Pinned values (`DEFINES.H`, `OVERLAY.CPP`): `RTTI_OVERLAY` 15,
//! `MARK_UP`/`MARK_DOWN` 0/1, `OVERLAY_NONE` -1, `OVERLAY_CONCRETE` 0,
//! `OVERLAY_ROAD` 18, `OVERLAY_SQUISH` 19, `OVERLAY_FLAG_SPOT` 27,
//! `OVERLAY_COUNT` 30, `GAME_NORMAL` 0, `OVERLAY_MAX` 1, and the map is
//! 128 by 128 cells.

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

pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const MAP_CELL_TOTAL: usize = 16384;
pub const RTTI_OVERLAY: u8 = generated::RTTIType_RTTI_OVERLAY;
pub const MARK_UP: u8 = generated::MarkType_MARK_UP;
pub const MARK_DOWN: u8 = generated::MarkType_MARK_DOWN;
pub const OVERLAY_NONE: i8 = generated::OverlayType_OVERLAY_NONE;
pub const OVERLAY_CONCRETE: i8 = generated::OverlayType_OVERLAY_CONCRETE;
pub const OVERLAY_SANDBAG_WALL: i8 = generated::OverlayType_OVERLAY_SANDBAG_WALL;
pub const OVERLAY_ROAD: i8 = generated::OverlayType_OVERLAY_ROAD;
pub const OVERLAY_SQUISH: i8 = generated::OverlayType_OVERLAY_SQUISH;
pub const OVERLAY_FLAG_SPOT: i8 = generated::OverlayType_OVERLAY_FLAG_SPOT;
pub const OVERLAY_WOOD_CRATE: i8 = generated::OverlayType_OVERLAY_WOOD_CRATE;
pub const OVERLAY_STEEL_CRATE: i8 = generated::OverlayType_OVERLAY_STEEL_CRATE;
pub const OVERLAY_COUNT: i8 = generated::OverlayType_OVERLAY_COUNT;
pub const HOUSE_NONE: i8 = generated::HousesType_HOUSE_NONE;
pub const GAME_NORMAL: i8 = generated::GameType_GAME_NORMAL;
pub const OVERLAY_MAX: i32 = 1;

/// The observable cell state the differential compares.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct CellSnapshot {
    pub Overlay: i8,
    pub OverlayData: u8,
    pub Owner: i8,
    pub Land: i8,
    pub RedrawCount: i32,
    pub RecalcCount: i32,
    pub WallUpdateCount: i32,
    pub TiberiumAdjustCount: i32,
    pub ConcreteCalcCount: i32,
}

/// The observable object state the differential compares.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ObjectSnapshot {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub IsDown: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub Strength: i16,
    pub ClassType: i32,
}

static mut POOL: *mut OverlayClass = std::ptr::null_mut();
static mut POOL_LEN: usize = 0;

unsafe fn map_mut() -> &'static mut MapClass {
    generated::overlay_map_mut()
}

unsafe fn reset_map() {
    let map = map_mut();
    map.MapCellX = 0;
    map.MapCellY = 0;
    map.MapCellWidth = MAP_CELL_W;
    map.MapCellHeight = MAP_CELL_H;
    map.FlagToRedraw = 0;
    map.SubmitCount = 0;
    map.RemoveCount = 0;
    map.OverlapUpCount = 0;
    map.OverlapDownCount = 0;
    for (i, cell) in map.Array.iter_mut().enumerate() {
        cell.Overlay = OVERLAY_NONE;
        cell.OverlayData = 0;
        cell.Owner = HOUSE_NONE;
        cell.Smudge = generated::SmudgeType_SMUDGE_NONE;
        cell.SmudgeData = 0;
        cell.Land = 0;
        cell.CellIndex = i as i32;
        cell.RedrawCount = 0;
        cell.RecalcCount = 0;
        cell.WallUpdateCount = 0;
        cell.TiberiumAdjustCount = 0;
        cell.ConcreteCalcCount = 0;
    }
}

/// Allocate the transitory pool's backing store and reset the world to its
/// shipped defaults.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_pool_init(count: i32) {
    let mut len = if count <= 0 { OVERLAY_MAX } else { count };
    if len > 512 {
        len = 512;
    }
    if POOL.is_null() || POOL_LEN < len as usize {
        let mut values: Vec<OverlayClass> = Vec::with_capacity(len as usize);
        for _ in 0..len {
            values.push(std::mem::zeroed());
        }
        let mut boxed = values.into_boxed_slice();
        POOL = boxed.as_mut_ptr();
        POOL_LEN = len as usize;
        std::mem::forget(boxed);
    }
    OverlayHeapClass::Set_Heap(
        generated::overlay_pool_mut(),
        POOL as *mut c_void,
        len,
        std::mem::size_of::<OverlayClass>() as i32,
    );
    reset_map();
    *generated::overlay_types_ready_mut() = false;
    *generated::overlay_types_mut() = [OverlayTypeClass::default(); 30];
    *generated::overlay_game_active_mut() = false;
    *generated::overlay_scenario_init_mut() = 0;
    *generated::overlay_shape_buffer_size_mut() = 65536;
    *generated::overlay_game_to_play_mut() = GAME_NORMAL;
    *generated::overlay_crate_count_mut() = 0;
    generated::overlay_special_mut().IsGross = 0;
    *generated::overlay_strtok_state_mut() = std::ptr::null_mut();
    // Force the shipped type records.
    let _ = OverlayTypeClass::As_Reference(0);
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_world_reset(game_active: i32, scenario_init: i32) {
    *generated::overlay_game_active_mut() = game_active != 0;
    *generated::overlay_scenario_init_mut() = scenario_init;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_game_type(game_to_play: i8) {
    *generated::overlay_game_to_play_mut() = game_to_play;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_special_gross(gross: i32) {
    generated::overlay_special_mut().IsGross = gross as u32;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_crate_count() -> i32 {
    *generated::overlay_crate_count_mut()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_map_reset() {
    reset_map();
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_map_dims(x: i32, y: i32, w: i32, h: i32) {
    let map = map_mut();
    map.MapCellX = x;
    map.MapCellY = y;
    map.MapCellWidth = w;
    map.MapCellHeight = h;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_cell_set(
    index: i32,
    overlay: i8,
    overlay_data: u8,
    owner: i8,
    smudge: i8,
    smudge_data: u8,
    land: i8,
    redraw: i32,
    recalc: i32,
    wall: i32,
    tiberium: i32,
    concrete: i32,
) {
    let cell = &mut map_mut().Array[index as usize];
    cell.Overlay = overlay;
    cell.OverlayData = overlay_data;
    cell.Owner = owner;
    cell.Smudge = smudge;
    cell.SmudgeData = smudge_data;
    cell.Land = land;
    cell.RedrawCount = redraw;
    cell.RecalcCount = recalc;
    cell.WallUpdateCount = wall;
    cell.TiberiumAdjustCount = tiberium;
    cell.ConcreteCalcCount = concrete;
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_type_name(slot: i32) -> *const c_char {
    generated::overlay_types_mut()[slot as usize]
        .IniName
        .as_ptr()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_type_land(slot: i32) -> i32 {
    generated::overlay_types_mut()[slot as usize].Land as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_type_is_wall(slot: i32) -> i32 {
    generated::overlay_types_mut()[slot as usize].IsWall as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_type_is_crate(slot: i32) -> i32 {
    generated::overlay_types_mut()[slot as usize].IsCrate as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_type_is_crushable(slot: i32) -> i32 {
    generated::overlay_types_mut()[slot as usize].IsCrushable as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_pool_alloc() -> *mut OverlayClass {
    OverlayClass::operator_new(std::mem::size_of::<OverlayClass>()) as *mut OverlayClass
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_pool_free(object: *mut OverlayClass) {
    OverlayClass::operator_delete(object as *mut c_void);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_pool_id(object: *const OverlayClass) -> i32 {
    OverlayHeapClass::ID(generated::overlay_pool_mut(), object as *const c_void)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_pool_active() -> i32 {
    generated::overlay_pool_mut().ActiveCount
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_make(type_: i8, pos: i16, house: i8) -> *mut OverlayClass {
    let object = cnc_overlay_pool_alloc();
    if !object.is_null() {
        OverlayClass::construct_1(object, type_, pos, house);
    }
    object
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_init() {
    OverlayClass::Init();
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_mark(object: *mut OverlayClass, mark: u8) -> bool {
    OverlayClass::Mark(&mut *object, mark)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_read_ini(buffer: *mut c_char) {
    OverlayClass::Read_INI(buffer);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_write_ini(buffer: *mut c_char) {
    OverlayClass::Write_INI(buffer);
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_overlay_shape_buffer_size() -> i64 {
    *generated::overlay_shape_buffer_size_mut() as i64
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_cell_snapshot(index: i32, out: *mut CellSnapshot) -> i32 {
    let cell = &map_mut().Array[index as usize];
    *out = CellSnapshot {
        Overlay: cell.Overlay,
        OverlayData: cell.OverlayData,
        Owner: cell.Owner,
        Land: cell.Land,
        RedrawCount: cell.RedrawCount,
        RecalcCount: cell.RecalcCount,
        WallUpdateCount: cell.WallUpdateCount,
        TiberiumAdjustCount: cell.TiberiumAdjustCount,
        ConcreteCalcCount: cell.ConcreteCalcCount,
    };
    0
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_overlay_object_snapshot(
    object: *const OverlayClass,
    out: *mut ObjectSnapshot,
) -> i32 {
    if object.is_null() {
        return -1;
    }
    let object = &*object;
    *out = ObjectSnapshot {
        Coord: object.Coord,
        IsActive: object.IsActive,
        IsRecentlyCreated: object.IsRecentlyCreated,
        IsDown: object.IsDown,
        IsToDisplay: object.IsToDisplay,
        IsInLimbo: object.IsInLimbo,
        IsSelected: object.IsSelected,
        Strength: object.Strength,
        ClassType: OverlayClass::to_OverlayType(object) as i32,
    };
    0
}

/// Safe wrappers for the parity tests.
pub fn pool_init(count: i32) {
    unsafe { cnc_overlay_pool_init(count) }
}

pub fn world_reset(game_active: bool, scenario_init: i32) {
    unsafe { cnc_overlay_world_reset(game_active as i32, scenario_init) }
}

pub fn game_type(game_to_play: i8) {
    unsafe { cnc_overlay_game_type(game_to_play) }
}

pub fn special_gross(gross: bool) {
    unsafe { cnc_overlay_special_gross(gross as i32) }
}

pub fn crate_count() -> i32 {
    unsafe { cnc_overlay_crate_count() }
}

pub fn cell_set(
    index: i32,
    overlay: i8,
    overlay_data: u8,
    owner: i8,
    smudge: i8,
    smudge_data: u8,
    land: i8,
) {
    unsafe {
        cnc_overlay_cell_set(
            index,
            overlay,
            overlay_data,
            owner,
            smudge,
            smudge_data,
            land,
            0,
            0,
            0,
            0,
            0,
        )
    }
}

pub fn cell_snapshot(index: i32) -> CellSnapshot {
    let mut snapshot = CellSnapshot::default();
    unsafe { cnc_overlay_cell_snapshot(index, &mut snapshot) };
    snapshot
}

pub fn make(type_: i8, pos: i16, house: i8) -> *mut OverlayClass {
    unsafe { cnc_overlay_make(type_, pos, house) }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn mark(object: *mut OverlayClass, mark: u8) -> bool {
    unsafe { cnc_overlay_mark(object, mark) }
}

pub fn init() {
    unsafe { cnc_overlay_init() }
}

pub fn read_ini(buffer: &mut [u8]) {
    unsafe { cnc_overlay_read_ini(buffer.as_mut_ptr() as *mut c_char) }
}

pub fn write_ini(buffer: &mut [u8]) {
    unsafe { cnc_overlay_write_ini(buffer.as_mut_ptr() as *mut c_char) }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn object_snapshot(object: *const OverlayClass) -> ObjectSnapshot {
    let mut snapshot = ObjectSnapshot::default();
    unsafe { cnc_overlay_object_snapshot(object, &mut snapshot) };
    snapshot
}
