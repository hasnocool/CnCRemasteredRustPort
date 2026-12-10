//! `SmudgeClass` from `TIBERIANDAWN/SMUDGE.CPP` (Tiberian Dawn).
//!
//! The unit is the transitory smudge object: it writes its artwork into the
//! map's cell data and deletes itself. The closure is flattened in
//! `cpp/extracted/smudge_td/smudgestub.h`; the translation is
//! `src/generated.rs`.
//!
//! Pinned values (`SDATA.CPP:49-197`, `DEFINES.H:193-220,2041-2050,
//! 1385-1403,655-670`): `RTTI_SMUDGE` 17, `MARK_UP`/`MARK_DOWN` 0/1,
//! `SMUDGE_NONE` -1, `SMUDGE_COUNT` 15, `HOUSE_NONE` -1, and the map is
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
pub const RTTI_SMUDGE: u8 = generated::RTTIType_RTTI_SMUDGE;
pub const MARK_UP: u8 = generated::MarkType_MARK_UP;
pub const MARK_DOWN: u8 = generated::MarkType_MARK_DOWN;
pub const SMUDGE_NONE: i8 = generated::SmudgeType_SMUDGE_NONE;
pub const SMUDGE_CRATER1: i8 = generated::SmudgeType_SMUDGE_CRATER1;
pub const SMUDGE_SCORCH1: i8 = generated::SmudgeType_SMUDGE_SCORCH1;
pub const SMUDGE_BIB1: i8 = generated::SmudgeType_SMUDGE_BIB1;
pub const SMUDGE_COUNT: i8 = generated::SmudgeType_SMUDGE_COUNT;
pub const HOUSE_NONE: i8 = generated::HousesType_HOUSE_NONE;
pub const OVERLAY_NONE: i8 = generated::OverlayType_OVERLAY_NONE;
pub const POOL_CAP: usize = 256;

/// The observable cell state the differential compares.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct CellSnapshot {
    pub TType: u8,
    pub TIcon: u8,
    pub Overlay: i8,
    pub OverlayData: u8,
    pub Smudge: i8,
    pub SmudgeData: u8,
    pub Owner: i8,
    pub Land: u8,
    pub RedrawCount: i32,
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

static mut POOL: *mut SmudgeClass = std::ptr::null_mut();
static mut POOL_LEN: usize = 0;

unsafe fn pool_mut() -> &'static mut SmudgeHeapClass {
    generated::smudge_pool_mut()
}

unsafe fn map_mut() -> &'static mut MapClass {
    generated::smudge_map_mut()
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
    for i in 0..MAP_CELL_TOTAL {
        let cell = &mut map.Array[i];
        cell.TType = 255;
        cell.TIcon = 0;
        cell.Overlay = OVERLAY_NONE;
        cell.OverlayData = 0;
        cell.Smudge = SMUDGE_NONE;
        cell.SmudgeData = 0;
        cell.Owner = HOUSE_NONE;
        cell.Land = 0;
        cell.CellIndex = i as i32;
        cell.RedrawCount = 0;
        map.Flagged[i] = false;
    }
}

/// Allocate the pool's backing store and reset the world to its shipped
/// defaults.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_pool_init(count: i32) {
    let mut len = if count <= 0 { POOL_CAP } else { count as usize };
    if len > POOL_CAP {
        len = POOL_CAP;
    }
    if POOL.is_null() || POOL_LEN < len {
        let mut values: Vec<SmudgeClass> = Vec::with_capacity(len);
        for _ in 0..len {
            values.push(std::mem::zeroed());
        }
        let mut boxed = values.into_boxed_slice();
        POOL = boxed.as_mut_ptr();
        POOL_LEN = len;
        std::mem::forget(boxed);
    }
    SmudgeHeapClass::Set_Heap(
        pool_mut(),
        POOL as *mut c_void,
        len as i32,
        std::mem::size_of::<SmudgeClass>() as i32,
    );
    reset_map();
    *generated::smudge_types_ready_mut() = false;
    *generated::smudge_types_mut() = [SmudgeTypeClass::default(); 16];
    *generated::overlay_types_mut() = [OverlayTypeClass::default(); 32];
    *generated::smudge_game_active_mut() = false;
    *generated::smudge_scenario_init_mut() = 0;
    *generated::smudge_shape_buffer_size_mut() = 65536;
    *generated::smudge_strtok_state_mut() = std::ptr::null_mut();
    // Force the shipped type records.
    let _ = SmudgeTypeClass::As_Reference(0);
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_world_reset(game_active: i32, scenario_init: i32) {
    *generated::smudge_game_active_mut() = game_active != 0;
    *generated::smudge_scenario_init_mut() = scenario_init;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_map_reset() {
    reset_map();
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_map_dims(x: i32, y: i32, w: i32, h: i32) {
    let map = map_mut();
    map.MapCellX = x;
    map.MapCellY = y;
    map.MapCellWidth = w;
    map.MapCellHeight = h;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_cell_set(
    index: i32,
    ttype: u8,
    ticon: u8,
    overlay: i8,
    overlay_data: u8,
    smudge: i8,
    smudge_data: u8,
    owner: i8,
    land: u8,
) {
    let cell = &mut map_mut().Array[index as usize];
    cell.TType = ttype;
    cell.TIcon = ticon;
    cell.Overlay = overlay;
    cell.OverlayData = overlay_data;
    cell.Smudge = smudge;
    cell.SmudgeData = smudge_data;
    cell.Owner = owner;
    cell.Land = land;
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_type_set(
    slot: i32,
    width: i32,
    height: i32,
    is_bib: i32,
    is_crater: i32,
    name: *const c_char,
) {
    let entry = &mut generated::smudge_types_mut()[slot as usize];
    entry.Width = width;
    entry.Height = height;
    entry.IsBib = is_bib as u32;
    entry.IsCrater = is_crater as u32;
    ObjectTypeClass::Set_Name(entry as *mut SmudgeTypeClass as *mut ObjectTypeClass, name);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_overlay_type_set(slot: i32, is_wall: i32, name: *const c_char) {
    let entry = &mut generated::overlay_types_mut()[slot as usize];
    entry.IsWall = is_wall as u32;
    ObjectTypeClass::Set_Name(entry as *mut OverlayTypeClass as *mut ObjectTypeClass, name);
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_type_width(slot: i32) -> i32 {
    generated::smudge_types_mut()[slot as usize].Width
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_pool_alloc() -> *mut SmudgeClass {
    SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_pool_free(object: *mut SmudgeClass) {
    SmudgeClass::operator_delete(object as *mut c_void);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_pool_id(object: *const SmudgeClass) -> i32 {
    SmudgeHeapClass::ID(pool_mut(), object as *const c_void)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_pool_active() -> i32 {
    pool_mut().ActiveCount
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_make(type_: i8, pos: u32, house: i8) -> *mut SmudgeClass {
    let object = cnc_smudge_pool_alloc();
    if !object.is_null() {
        SmudgeClass::construct_1(object, type_, pos, house);
    }
    object
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_init() {
    SmudgeClass::Init();
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_mark(object: *mut SmudgeClass, mark: u8) -> bool {
    SmudgeClass::Mark(&mut *object, mark)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_disown(object: *mut SmudgeClass, cell: i16) {
    SmudgeClass::Disown(object, cell);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_read_ini(buffer: *mut c_char) {
    SmudgeClass::Read_INI(buffer);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_write_ini(buffer: *mut c_char) {
    SmudgeClass::Write_INI(buffer);
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_smudge_shape_buffer_size() -> i64 {
    *generated::smudge_shape_buffer_size_mut()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_cell_snapshot(index: i32, out: *mut CellSnapshot) -> i32 {
    let cell = &map_mut().Array[index as usize];
    *out = CellSnapshot {
        TType: cell.TType,
        TIcon: cell.TIcon,
        Overlay: cell.Overlay,
        OverlayData: cell.OverlayData,
        Smudge: cell.Smudge,
        SmudgeData: cell.SmudgeData,
        Owner: cell.Owner,
        Land: cell.Land,
        RedrawCount: cell.RedrawCount,
    };
    0
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_smudge_object_snapshot(
    object: *const SmudgeClass,
    out: *mut ObjectSnapshot,
) -> i32 {
    if object.is_null() {
        return -1;
    }
    let object = &*object;
    let class_type = if object.Class.is_null() {
        -1
    } else {
        (*object.Class).Type as i32
    };
    *out = ObjectSnapshot {
        Coord: object.Coord,
        IsActive: object.IsActive,
        IsRecentlyCreated: object.IsRecentlyCreated,
        IsDown: object.IsDown,
        IsToDisplay: object.IsToDisplay,
        IsInLimbo: object.IsInLimbo,
        IsSelected: object.IsSelected,
        Strength: object.Strength,
        ClassType: class_type,
    };
    0
}

/// Safe wrappers for the parity tests.
pub fn pool_init(count: i32) {
    unsafe { cnc_smudge_pool_init(count) }
}

pub fn world_reset(game_active: bool, scenario_init: i32) {
    unsafe { cnc_smudge_world_reset(game_active as i32, scenario_init) }
}

#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub fn cell_set(
    index: i32,
    ttype: u8,
    ticon: u8,
    overlay: i8,
    overlay_data: u8,
    smudge: i8,
    smudge_data: u8,
    owner: i8,
    land: u8,
) {
    unsafe {
        cnc_smudge_cell_set(
            index,
            ttype,
            ticon,
            overlay,
            overlay_data,
            smudge,
            smudge_data,
            owner,
            land,
        )
    }
}

pub fn cell_snapshot(index: i32) -> CellSnapshot {
    let mut snapshot = CellSnapshot::default();
    unsafe { cnc_smudge_cell_snapshot(index, &mut snapshot) };
    snapshot
}

pub fn type_set(
    slot: i32,
    width: i32,
    height: i32,
    is_bib: bool,
    is_crater: bool,
    name: &std::ffi::CStr,
) {
    unsafe {
        cnc_smudge_type_set(
            slot,
            width,
            height,
            is_bib as i32,
            is_crater as i32,
            name.as_ptr(),
        )
    }
}

pub fn overlay_type_set(slot: i32, is_wall: bool, name: &std::ffi::CStr) {
    unsafe { cnc_smudge_overlay_type_set(slot, is_wall as i32, name.as_ptr()) }
}

pub fn make(type_: i8, pos: u32, house: i8) -> *mut SmudgeClass {
    unsafe { cnc_smudge_make(type_, pos, house) }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn mark(object: *mut SmudgeClass, mark: u8) -> bool {
    unsafe { cnc_smudge_mark(object, mark) }
}

pub fn init() {
    unsafe { cnc_smudge_init() }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn object_snapshot(object: *const SmudgeClass) -> ObjectSnapshot {
    let mut snapshot = ObjectSnapshot::default();
    unsafe { cnc_smudge_object_snapshot(object, &mut snapshot) };
    snapshot
}
