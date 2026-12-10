//! `TemplateClass` from `TIBERIANDAWN/TEMPLATE.CPP` (Tiberian Dawn).
//!
//! The unit is the map's template (terrain carpet) object: it writes its
//! icon numbers into the cell data, deletes itself when marked down, and
//! reads/writes the `[TEMPLATE]` INI section. The closure is flattened in
//! `cpp/extracted/template_td/templatestub.h`; the translation is
//! `src/generated.rs`.
//!
//! Pinned values (`DEFINES.H`, `TEMPLATE.CPP`): `RTTI_TEMPLATE` 20,
//! `MARK_UP`/`MARK_DOWN` 0/1, `TEMPLATE_CLEAR1` 0, `TEMPLATE_NONE` 255,
//! `KIND_TEMPLATE` 7, and the map is 128 by 128 cells.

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
pub const RTTI_TEMPLATE: u8 = generated::RTTIType_RTTI_TEMPLATE;
pub const MARK_UP: u8 = generated::MarkType_MARK_UP;
pub const MARK_DOWN: u8 = generated::MarkType_MARK_DOWN;
pub const TEMPLATE_CLEAR1: u8 = generated::TemplateType_TEMPLATE_CLEAR1;
pub const TEMPLATE_WATER: u8 = generated::TemplateType_TEMPLATE_WATER;
pub const TEMPLATE_NONE: u8 = generated::TemplateType_TEMPLATE_NONE;
pub const KIND_TEMPLATE: u8 = generated::KindType_KIND_TEMPLATE;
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
    pub Land: u8,
    pub RedrawCount: i32,
    pub RecalcCount: i32,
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

static mut POOL: *mut TemplateClass = std::ptr::null_mut();
static mut POOL_LEN: usize = 0;

unsafe fn map_mut() -> &'static mut MapClass {
    generated::template_map_mut()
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
        cell.TType = TEMPLATE_NONE;
        cell.TIcon = 0;
        cell.Overlay = OVERLAY_NONE;
        cell.OverlayData = 0;
        cell.Smudge = generated::SmudgeType_SMUDGE_NONE;
        cell.SmudgeData = 0;
        cell.Land = 0;
        cell.CellIndex = i as i32;
        cell.RedrawCount = 0;
        cell.RecalcCount = 0;
        map.Flagged[i] = false;
    }
}

/// Allocate the pool's backing store and reset the world to its shipped
/// defaults.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_pool_init(count: i32) {
    let mut len = if count <= 0 { POOL_CAP as i32 } else { count };
    if len > POOL_CAP as i32 {
        len = POOL_CAP as i32;
    }
    if POOL.is_null() || POOL_LEN < len as usize {
        let mut values: Vec<TemplateClass> = Vec::with_capacity(len as usize);
        for _ in 0..len {
            values.push(std::mem::zeroed());
        }
        let mut boxed = values.into_boxed_slice();
        POOL = boxed.as_mut_ptr();
        POOL_LEN = len as usize;
        std::mem::forget(boxed);
    }
    TemplateHeapClass::Set_Heap(
        generated::template_pool_mut(),
        POOL as *mut c_void,
        len,
        std::mem::size_of::<TemplateClass>() as i32,
    );
    reset_map();
    *generated::template_types_ready_mut() = false;
    *generated::template_types_mut() = [TemplateTypeClass::default(); 32];
    *generated::template_game_active_mut() = false;
    *generated::template_scenario_init_mut() = 0;
    *generated::template_shape_buffer_size_mut() = 65536;
    *generated::template_strtok_state_mut() = std::ptr::null_mut();
    // Force the shipped type records.
    let _ = TemplateTypeClass::As_Reference(0);
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_world_reset(game_active: i32, scenario_init: i32) {
    *generated::template_game_active_mut() = game_active != 0;
    *generated::template_scenario_init_mut() = scenario_init;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_map_reset() {
    reset_map();
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_map_dims(x: i32, y: i32, w: i32, h: i32) {
    let map = map_mut();
    map.MapCellX = x;
    map.MapCellY = y;
    map.MapCellWidth = w;
    map.MapCellHeight = h;
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_cell_set(
    index: i32,
    ttype: u8,
    ticon: u8,
    overlay: i8,
    overlay_data: u8,
    smudge: i8,
    smudge_data: u8,
    land: u8,
    redraw: i32,
    recalc: i32,
) {
    let cell = &mut map_mut().Array[index as usize];
    cell.TType = ttype;
    cell.TIcon = ticon;
    cell.Overlay = overlay;
    cell.OverlayData = overlay_data;
    cell.Smudge = smudge;
    cell.SmudgeData = smudge_data;
    cell.Land = land;
    cell.RedrawCount = redraw;
    cell.RecalcCount = recalc;
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_type_set(
    slot: i32,
    width: i32,
    height: i32,
    land: u8,
    name: *const c_char,
) {
    let entry = &mut generated::template_types_mut()[slot as usize];
    entry.Width = width as u8;
    entry.Height = height as u8;
    entry.Land = land;
    entry.ImageData =
        generated::TemplateIconSetData_14_get() as *const IconSetStub as *const c_void;
    ObjectTypeClass::Set_Name(
        entry as *mut TemplateTypeClass as *mut ObjectTypeClass,
        name,
    );
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_type_width(slot: i32) -> i32 {
    generated::template_types_mut()[slot as usize].Width as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_type_height(slot: i32) -> i32 {
    generated::template_types_mut()[slot as usize].Height as i32
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_type_land(slot: i32) -> i32 {
    generated::template_types_mut()[slot as usize].Land as i32
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_type_name(slot: i32) -> *const c_char {
    generated::template_types_mut()[slot as usize]
        .IniName
        .as_ptr()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_pool_alloc() -> *mut TemplateClass {
    TemplateClass::operator_new(std::mem::size_of::<TemplateClass>()) as *mut TemplateClass
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_pool_free(object: *mut TemplateClass) {
    TemplateClass::operator_delete(object as *mut c_void);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_pool_id(object: *const TemplateClass) -> i32 {
    TemplateHeapClass::ID(generated::template_pool_mut(), object as *const c_void)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_pool_active() -> i32 {
    generated::template_pool_mut().ActiveCount
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_make(type_: u8, pos: i16) -> *mut TemplateClass {
    let object = cnc_template_pool_alloc();
    if !object.is_null() {
        TemplateClass::construct_1(object, type_, pos);
    }
    object
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_init() {
    TemplateClass::Init();
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_mark(object: *mut TemplateClass, mark: u8) -> bool {
    TemplateClass::Mark(&mut *object, mark)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_force_down(object: *mut TemplateClass, coord: u32) {
    let object = &mut *object;
    object.Coord = coord;
    object.IsInLimbo = 0;
    object.IsDown = 1;
    object.IsActive = 1;
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_as_target(object: *const TemplateClass) -> u16 {
    TemplateClass::As_Target(&*object)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_read_ini(buffer: *mut c_char) {
    TemplateClass::Read_INI(buffer);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_write_ini(buffer: *mut c_char) {
    TemplateClass::Write_INI(buffer);
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_template_shape_buffer_size() -> i64 {
    *generated::template_shape_buffer_size_mut()
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_cell_snapshot(index: i32, out: *mut CellSnapshot) -> i32 {
    let cell = &map_mut().Array[index as usize];
    *out = CellSnapshot {
        TType: cell.TType,
        TIcon: cell.TIcon,
        Overlay: cell.Overlay,
        OverlayData: cell.OverlayData,
        Smudge: cell.Smudge,
        SmudgeData: cell.SmudgeData,
        Land: cell.Land,
        RedrawCount: cell.RedrawCount,
        RecalcCount: cell.RecalcCount,
    };
    0
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_template_object_snapshot(
    object: *const TemplateClass,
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
    unsafe { cnc_template_pool_init(count) }
}

pub fn world_reset(game_active: bool, scenario_init: i32) {
    unsafe { cnc_template_world_reset(game_active as i32, scenario_init) }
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
    land: u8,
    redraw: i32,
    recalc: i32,
) {
    unsafe {
        cnc_template_cell_set(
            index,
            ttype,
            ticon,
            overlay,
            overlay_data,
            smudge,
            smudge_data,
            land,
            redraw,
            recalc,
        )
    }
}

pub fn cell_snapshot(index: i32) -> CellSnapshot {
    let mut snapshot = CellSnapshot::default();
    unsafe { cnc_template_cell_snapshot(index, &mut snapshot) };
    snapshot
}

pub fn type_set(slot: i32, width: i32, height: i32, land: u8, name: &std::ffi::CStr) {
    unsafe { cnc_template_type_set(slot, width, height, land, name.as_ptr()) }
}

pub fn make(type_: u8, pos: i16) -> *mut TemplateClass {
    unsafe { cnc_template_make(type_, pos) }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn mark(object: *mut TemplateClass, mark: u8) -> bool {
    unsafe { cnc_template_mark(object, mark) }
}

pub fn init() {
    unsafe { cnc_template_init() }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn force_down(object: *mut TemplateClass, coord: u32) {
    unsafe { cnc_template_force_down(object, coord) }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn as_target(object: *const TemplateClass) -> u16 {
    unsafe { cnc_template_as_target(object) }
}

pub fn read_ini(buffer: &mut [u8]) {
    unsafe { cnc_template_read_ini(buffer.as_mut_ptr() as *mut c_char) }
}

pub fn write_ini(buffer: &mut [u8]) {
    unsafe { cnc_template_write_ini(buffer.as_mut_ptr() as *mut c_char) }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn object_snapshot(object: *const TemplateClass) -> ObjectSnapshot {
    let mut snapshot = ObjectSnapshot::default();
    unsafe { cnc_template_object_snapshot(object, &mut snapshot) };
    snapshot
}
