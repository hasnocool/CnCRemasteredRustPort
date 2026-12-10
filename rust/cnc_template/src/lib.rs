//! `TemplateClass` from `REDALERT/TEMPLATE.CPP` / `TEMPLATE.H`.
//!
//! A template is the bottom terrain layer: the unit reads the template type's
//! icon set, walks its `Width` by `Height` icon grid, writes `TType`/`TIcon`
//! into each in-radar cell whose icon is real, clears any overlay/smudge there,
//! and then (for `MARK_DOWN`) deletes itself so the object does not linger over
//! cells that now carry the template.
//!
//! The shipped unit includes `function.h`, the umbrella that pulls in the whole
//! object model; measured, its live lines reach only `Templates`,
//! `TemplateTypes`, `TemplateTypeClass`, `ObjectClass`, `CellClass`, `Map`,
//! `Get_Icon_Set_Map`, the coordinate helpers and the two game globals.
//! `cpp/extracted/template/templatestub.h` flattens exactly those, with the one
//! concrete object (`TemplateClass`) driving the base dispatch the translator
//! cannot express.
//!
//! **The constants are the risk.** `RTTI_TEMPLATE` is **22**
//! (`DEFINES.H:444`), `TEMPLATE_CLEAR1` is **0** and `TEMPLATE_NONE` is
//! **65535** (`DEFINES.H:1741,2151`), `MARK_UP`/`MARK_DOWN` are **0/1**
//! (`DEFINES.H:3000-3007`), the map is **128 by 128** (`DEFINES.H:514-516`),
//! a cell is **256 leptons** wide (`DISPLAY.H:44-52`), and the pool's five
//! reached members are the shipped `FixedHeapClass` arithmetic.
//!
//! Two closure policies are declared, not hidden: the icon set's map offset is
//! the first dword of a flat header (the shipped `IControl_Type::Map`, same
//! value), and `CellClass::Recalc_Attributes` keeps the shipped ordering but
//! reduces the per-type land tables to a per-cell policy. Both sides of the
//! differential consume the same policy.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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

pub use generated::{
    CellClass, MapClass, NoInitClass, ObjectClass, ObjectTypeClass, TemplateClass,
    TemplateHeapClass, TemplateTypeClass, TemplateTypeHeapClass,
};

/// The shipped `DEFINES.H` values the unit's own bodies name.
pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const MAP_CELL_TOTAL: usize = (MAP_CELL_W * MAP_CELL_H) as usize;
pub const CELL_LEPTON_W: i32 = 256;
pub const RTTI_TEMPLATE: u8 = generated::RTTIType_RTTI_TEMPLATE;
pub const TEMPLATE_CLEAR1: u16 = generated::TemplateType_TEMPLATE_CLEAR1;
pub const TEMPLATE_NONE: u16 = generated::TemplateType_TEMPLATE_NONE;
pub const MARK_UP: u8 = generated::MarkType_MARK_UP;
pub const MARK_DOWN: u8 = generated::MarkType_MARK_DOWN;
pub const MARK_CHANGE: u8 = generated::MarkType_MARK_CHANGE;
pub const LAYER_GROUND: i8 = generated::LayerType_LAYER_GROUND;
pub const LAND_CLEAR: i8 = generated::LandType_LAND_CLEAR;
pub const LAND_ROCK: i8 = generated::LandType_LAND_ROCK;
pub const LAND_WALL: i8 = generated::LandType_LAND_WALL;
pub const LAND_ROUGH: i8 = generated::LandType_LAND_ROUGH;
pub const OVERLAY_NONE: i8 = generated::OverlayType_OVERLAY_NONE;
pub const SMUDGE_NONE: i8 = generated::SmudgeType_SMUDGE_NONE;

/// The single pool buffer, leaked once. The shipped pool is a static array and
/// is never freed; the same is true here.
static mut TEMPLATE_POOL: *mut TemplateClass = std::ptr::null_mut();
static mut TEMPLATE_POOL_LEN: usize = 0;

/// The shipped `CellClass` defaults the pool and the map assume.
pub fn default_cell(index: i32) -> CellClass {
    CellClass {
        TType: TEMPLATE_NONE,
        TIcon: 0,
        Overlay: OVERLAY_NONE,
        OverlayData: 0,
        Smudge: SMUDGE_NONE,
        SmudgeData: 0,
        Land: LAND_CLEAR,
        CellIndex: index,
        RedrawCount: 0,
        RecalcCount: 0,
    }
}

unsafe fn reset_map() {
    let map = generated::map_mut();
    map.MapCellX = 0;
    map.MapCellY = 0;
    map.MapCellWidth = MAP_CELL_W;
    map.MapCellHeight = MAP_CELL_H;
    map.FlagToRedraw = 0;
    map.SubmitCount = 0;
    map.RemoveCount = 0;
    for index in 0..MAP_CELL_TOTAL {
        map.Array[index] = default_cell(index as i32);
        map.Flagged[index] = false;
    }
}

unsafe fn reset_types() {
    let types = generated::template_types_mut();
    types.Active = 0;
    for index in 0..256 {
        let type_ptr = TemplateTypeHeapClass::Ptr(types, index);
        let entry = &mut *type_ptr;
        entry.IsSentient = false;
        entry.IsFootprint = false;
        entry.ImageData = std::ptr::null();
        entry.Type = TEMPLATE_CLEAR1;
        entry.Theater = 0;
        entry.Width = 0;
        entry.Height = 0;
    }
}

/// Allocate the pool buffer once and hand it to the shipped heap, then reset
/// the world the same way the game's `Init_Heap`/scenario load does.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_pool_init(count: i32) {
    let mut len = if count <= 0 { 256usize } else { count as usize };
    if len > 256 {
        len = 256;
    }
    if TEMPLATE_POOL.is_null() || TEMPLATE_POOL_LEN < len {
        if !TEMPLATE_POOL.is_null() {
            let old = std::ptr::slice_from_raw_parts_mut(TEMPLATE_POOL, TEMPLATE_POOL_LEN);
            drop(Box::from_raw(old));
        }
        let mut values: Vec<TemplateClass> = Vec::with_capacity(len);
        for _ in 0..len {
            values.push(std::mem::zeroed());
        }
        let mut boxed = values.into_boxed_slice();
        TEMPLATE_POOL = boxed.as_mut_ptr();
        TEMPLATE_POOL_LEN = len;
        std::mem::forget(boxed);
    }
    TemplateHeapClass::Set_Heap(
        generated::templates_mut(),
        TEMPLATE_POOL as *mut std::ffi::c_void,
        len as i32,
        std::mem::size_of::<TemplateClass>() as i32,
    );
    reset_map();
    reset_types();
}

/// `TemplateClass::Init`: `Templates.Free_All()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_init() {
    TemplateClass::Init();
}

/// `new TemplateClass(type, pos)`: the shipped pool operator new followed by
/// the constructor. With a real cell the constructor marks itself down and
/// deletes itself, exactly as the shipped code does; the returned pointer is
/// then only an observation of the allocation that was made.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_new(template_type: u16, pos: i32) -> *mut TemplateClass {
    let size = std::mem::size_of::<TemplateClass>();
    let memory = TemplateClass::operator_new_1(size) as *mut TemplateClass;
    if memory.is_null() {
        return std::ptr::null_mut();
    }
    TemplateClass::construct_2(memory, template_type, pos as i16);
    memory
}

/// The shipped `delete` of a template object.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_delete(object: *mut TemplateClass) {
    generated::CNC_Template_Delete_This_14(object);
}

/// `TemplateClass::Mark`.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_mark(object: *mut TemplateClass, mark: u8) -> i32 {
    if object.is_null() {
        return 0;
    }
    TemplateClass::Mark(&mut *object, mark) as i32
}

/// Put an allocated template in the state `Unlimbo` leaves a placed object in,
/// so `Mark(MARK_UP)` can be exercised without the constructor's self-delete.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_prepare_placed(object: *mut TemplateClass, coord: u32) {
    if object.is_null() {
        return;
    }
    (*object).Coord = coord;
    (*object).IsInLimbo = 0;
    (*object).IsDown = 1;
}

/// Reset the two game flags and the theater the closure reads.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_world_reset(
    game_active: i32,
    scenario_init: i32,
    theater: i32,
) {
    *generated::game_active_mut() = game_active != 0;
    *generated::scenario_init_mut() = scenario_init;
    *generated::last_theater_mut() = theater as i8;
}

/// Set one template type's reached fields.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_type_set(
    slot: i32,
    template_type: u16,
    width: i32,
    height: i32,
    image_data: *const std::ffi::c_void,
) {
    let types = generated::template_types_mut();
    let entry = &mut *TemplateTypeHeapClass::Ptr(types, slot);
    entry.IsSentient = false;
    entry.IsFootprint = false;
    entry.ImageData = image_data;
    entry.Type = template_type;
    entry.Theater = 0;
    entry.Width = width as u8;
    entry.Height = height as u8;
}

/// The map window's origin and extent.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_map_set_dims(x: i32, y: i32, w: i32, h: i32) {
    let map = generated::map_mut();
    map.MapCellX = x;
    map.MapCellY = y;
    map.MapCellWidth = w;
    map.MapCellHeight = h;
}

/// Set one cell's shipped fields.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_map_cell_set(
    cell: i32,
    ttype: u16,
    ticon: i32,
    overlay: i32,
    overlay_data: i32,
    smudge: i32,
    smudge_data: i32,
) {
    if cell < 0 || cell as usize >= MAP_CELL_TOTAL {
        return;
    }
    let map = generated::map_mut();
    let entry = &mut map.Array[cell as usize];
    entry.TType = ttype;
    entry.TIcon = ticon as u8;
    entry.Overlay = overlay as i8;
    entry.OverlayData = overlay_data as u8;
    entry.Smudge = smudge as i8;
    entry.SmudgeData = smudge_data as u8;
}

/// The reached cell fields the harness compares.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_map_width() -> i32 {
    generated::map_mut().MapCellWidth
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_map_height() -> i32 {
    generated::map_mut().MapCellHeight
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_ttype(cell: i32) -> u16 {
    generated::map_mut().Array[cell as usize].TType
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_ticon(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].TIcon as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_overlay(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Overlay as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_overlay_data(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].OverlayData as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_smudge(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Smudge as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_smudge_data(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].SmudgeData as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_land(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Land as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_redraw_count(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].RedrawCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_recalc_count(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].RecalcCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_cell_flagged(cell: i32) -> i32 {
    generated::map_mut().Flagged[cell as usize] as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_map_flag_to_redraw() -> i32 {
    generated::map_mut().FlagToRedraw
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_map_submit_count() -> i32 {
    generated::map_mut().SubmitCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_map_remove_count() -> i32 {
    generated::map_mut().RemoveCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_pool_active() -> i32 {
    TemplateHeapClass::Active_Count(generated::templates_mut())
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_pool_id(object: *const TemplateClass) -> i32 {
    TemplateHeapClass::ID(
        generated::templates_mut(),
        object as *const std::ffi::c_void,
    )
}

/// The reached template object fields.
#[no_mangle]
pub unsafe extern "C" fn cnc_template_rtti(object: *const TemplateClass) -> i32 {
    (*object).RTTI as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_id(object: *const TemplateClass) -> i32 {
    (*object).ID
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_coord(object: *const TemplateClass) -> u32 {
    (*object).Coord
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_height(object: *const TemplateClass) -> i32 {
    (*object).Height
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_is_active(object: *const TemplateClass) -> i32 {
    (*object).IsActive as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_is_down(object: *const TemplateClass) -> i32 {
    (*object).IsDown as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_is_in_limbo(object: *const TemplateClass) -> i32 {
    (*object).IsInLimbo as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_is_to_display(object: *const TemplateClass) -> i32 {
    (*object).IsToDisplay as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_is_selected(object: *const TemplateClass) -> i32 {
    (*object).IsSelected as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_selected_mask(object: *const TemplateClass) -> i32 {
    (*object).IsSelectedMask as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_class_type(object: *const TemplateClass) -> i32 {
    (*(*object).Class).Type as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_class_width(object: *const TemplateClass) -> i32 {
    (*(*object).Class).Width as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_class_height(object: *const TemplateClass) -> i32 {
    (*(*object).Class).Height as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_template_class_image(
    object: *const TemplateClass,
) -> *const std::ffi::c_void {
    (*(*object).Class).ImageData
}
