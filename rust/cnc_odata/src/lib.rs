//! `REDALERT/ODATA.CPP`, translated.
//!
//! The unit is the overlay-type table: twenty-five `OverlayTypeClass`
//! statics, the fixed-heap `Init_Heap`/`operator new`/`operator delete`, the
//! constructor, the two factory methods, `From_Name`, `Init`, `Occupy_List`,
//! `Radar_Icon`, `Draw_It`, `One_Time`, `As_Reference` and `Coord_Fixup`. Its
//! 571 own live lines reach:
//!
//! * `AbstractTypeClass`/`ObjectTypeClass` -- the shipped base constructors,
//!   flattened into the derived Rust structs;
//! * `TFixedIHeapClass<OverlayTypeClass>` -- the bounded heap `OverlayTypes`;
//! * `MFCD::Retrieve`, `Get_Radar_Icon`, `CC_Draw_Shape` -- recorders;
//! * `Theaters`, `Map`, `IsTheaterShape`, `Coord_Whole`, `_makepath`,
//!   `stricmp` -- the remaining reached collaborators;
//! * `OverlayClass` -- the concrete object the factory methods allocate; its
//!   shipped body is `OVERLAY.CPP`, not this unit, so the stub records the
//!   constructor arguments.
//!
//! The record struct is shared with the differential harness
//! (`cpp/harness/odata_diff.cpp`), which compiles the same stub.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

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

use std::sync::Once;

static INIT: Once = Once::new();

/// The generated statics, then the shipped `Init_Heap` that copies them into
/// the fixed heap. Every entry point runs this once.
pub fn ensure_init() {
    INIT.call_once(|| unsafe {
        __cpp2rust_init_globals();
        OverlayTypeClass::Init_Heap();
    });
}

/// `OverlayTypeClass::Init_Heap` (`ODATA.CPP:620-660`).
pub fn init_heap() {
    ensure_init();
}

/// `OverlayTypeClass::From_Name` (`ODATA.CPP:700-715`).
pub fn from_name(name: &std::ffi::CStr) -> i32 {
    ensure_init();
    unsafe { OverlayTypeClass::From_Name(name.as_ptr()) as i32 }
}

/// `OverlayTypeClass::As_Reference` (`ODATA.CPP:927-930`).
pub fn as_reference(type_: i32) -> &'static OverlayTypeClass {
    ensure_init();
    unsafe { &*OverlayTypeClass::As_Reference(type_ as OverlayType) }
}

/// `OverlayTypeClass::Init` (`ODATA.CPP:880-915`).
pub fn init(theater: i32) {
    ensure_init();
    unsafe { OverlayTypeClass::Init(theater as TheaterType) }
}

/// `OverlayTypeClass::One_Time` (`ODATA.CPP:663-665`).
pub fn one_time() {
    ensure_init();
    unsafe { OverlayTypeClass::One_Time() }
}

/// `OverlayTypeClass::Occupy_List` (`ODATA.CPP:718-723`).
pub fn occupy_list(type_: i32) -> *const i16 {
    ensure_init();
    unsafe { OverlayTypeClass::Occupy_List(as_reference(type_), false) }
}

/// `OverlayTypeClass::Radar_Icon` (`ODATA.CPP:740-748`).
pub fn radar_icon(type_: i32, data: i32) -> *mut u8 {
    ensure_init();
    unsafe { OverlayTypeClass::Radar_Icon(as_reference(type_), data) }
}

/// `OverlayTypeClass::Draw_It` (`ODATA.CPP:855-870`).
pub fn draw_it(type_: i32, x: i32, y: i32, data: i32) {
    ensure_init();
    unsafe { OverlayTypeClass::Draw_It(as_reference(type_), x, y, data) }
}

/// `OverlayTypeClass::Create_And_Place` (`ODATA.CPP:770-778`).
pub fn create_and_place(type_: i32, cell: i16) -> bool {
    ensure_init();
    unsafe { OverlayTypeClass::Create_And_Place(as_reference(type_), cell, HousesType_HOUSE_NONE) }
}

/// `OverlayTypeClass::Create_One_Of` (`ODATA.CPP:790-794`).
pub fn create_one_of(type_: i32) -> *mut ObjectClass {
    ensure_init();
    unsafe { OverlayTypeClass::Create_One_Of(as_reference(type_), std::ptr::null_mut()) }
}

/// `OverlayTypeClass::Coord_Fixup` (`ODATA.CPP:944-948`).
pub fn coord_fixup(type_: i32, coord: u32) -> u32 {
    ensure_init();
    unsafe { OverlayTypeClass::Coord_Fixup(as_reference(type_), coord) }
}

/// Set `LastTheater`, the gate `Init` reads.
pub fn set_last_theater(theater: i32) {
    ensure_init();
    unsafe { *LastTheater_7_get_mut() = theater as TheaterType }
}

/// Set the `Map` origin `Draw_It` reads.
pub fn set_map(tac_x: i32, tac_y: i32) {
    ensure_init();
    unsafe {
        let map = Map_9_get_mut();
        map.TacPixelX = tac_x;
        map.TacPixelY = tac_y;
    }
}

/// Set an overlay's `RadarIcon`, for the `Radar_Icon` arithmetic.
pub fn set_radar_icon(type_: i32, ptr: *mut c_void) {
    ensure_init();
    unsafe {
        let overlay = OverlayTypeClass::As_Reference(type_ as OverlayType);
        (*overlay).RadarIcon = ptr as *const c_void;
    }
}

/// Set an overlay's `ImageData`, for the `Draw_It` argument.
pub fn set_image_data(type_: i32, ptr: *mut c_void) {
    ensure_init();
    unsafe {
        let overlay = OverlayTypeClass::As_Reference(type_ as OverlayType);
        (*overlay).ImageData = ptr as *const c_void;
    }
}

/// A flat, ABI-stable view of one heap row; the generated Rust struct stores
/// the C++ bitfields as `u32` words, so the harness must not read it with the
/// C++ layout.
#[repr(C)]
pub struct RowView {
    pub RTTI: i32,
    pub ID: i32,
    pub FullName: i32,
    pub GraphicName: *const c_char,
    pub IniName: *const c_char,
    pub IsCrushable: i32,
    pub IsStealthy: i32,
    pub IsSelectable: i32,
    pub IsLegalTarget: i32,
    pub IsInsignificant: i32,
    pub IsImmune: i32,
    pub IsSentient: i32,
    pub IsFootprint: i32,
    pub Armor: i32,
    pub MaxStrength: i32,
    pub Type: i32,
    pub Land: i32,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
    pub IsTheater: i32,
    pub IsWall: i32,
    pub IsHigh: i32,
    pub IsTiberium: i32,
    pub IsWooden: i32,
    pub IsCrate: i32,
    pub IsRadarVisible: i32,
}

/// The ABI-stable row view for the differential harness.
pub fn row_view(type_: i32) -> RowView {
    let row = as_reference(type_);
    RowView {
        RTTI: row.RTTI as i32,
        ID: row.ID,
        FullName: row.FullName,
        GraphicName: row.GraphicName.as_ptr(),
        IniName: row.IniName.as_ptr(),
        IsCrushable: row.IsCrushable as i32,
        IsStealthy: row.IsStealthy as i32,
        IsSelectable: row.IsSelectable as i32,
        IsLegalTarget: row.IsLegalTarget as i32,
        IsInsignificant: row.IsInsignificant as i32,
        IsImmune: row.IsImmune as i32,
        IsSentient: row.IsSentient as i32,
        IsFootprint: row.IsFootprint as i32,
        Armor: row.Armor as i32,
        MaxStrength: row.MaxStrength as i32,
        Type: row.Type as i32,
        Land: row.Land as i32,
        DamageLevels: row.DamageLevels,
        DamagePoints: row.DamagePoints,
        IsTheater: row.IsTheater as i32,
        IsWall: row.IsWall as i32,
        IsHigh: row.IsHigh as i32,
        IsTiberium: row.IsTiberium as i32,
        IsWooden: row.IsWooden as i32,
        IsCrate: row.IsCrate as i32,
        IsRadarVisible: row.IsRadarVisible as i32,
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_record_get() -> *const CNC_Overlay_Record {
    CNC_Overlay_Record_Get_43()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_record_reset() {
    CNC_Overlay_Record_Reset_44()
}

/// # Safety
/// `name` is a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_from_name(name: *const c_char) -> i32 {
    ensure_init();
    OverlayTypeClass::From_Name(name) as i32
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_as_reference(type_: i32) -> *mut OverlayTypeClass {
    ensure_init();
    OverlayTypeClass::As_Reference(type_ as OverlayType)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_init(theater: i32) {
    ensure_init();
    OverlayTypeClass::Init(theater as TheaterType)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_init_heap() {
    ensure_init();
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_one_time() {
    ensure_init();
    OverlayTypeClass::One_Time()
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_create_and_place(type_: i32, cell: i32) -> i32 {
    i32::from(create_and_place(type_, cell as i16))
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_create_one_of(type_: i32) -> *mut ObjectClass {
    create_one_of(type_)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_occupy_list(type_: i32) -> *const i16 {
    occupy_list(type_)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_radar_icon(type_: i32, data: i32) -> *mut u8 {
    radar_icon(type_, data)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_draw_it(type_: i32, x: i32, y: i32, data: i32) {
    draw_it(type_, x, y, data)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_coord_fixup(type_: i32, coord: u32) -> u32 {
    coord_fixup(type_, coord)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_set_last_theater(theater: i32) {
    set_last_theater(theater)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_set_map(tac_x: i32, tac_y: i32) {
    set_map(tac_x, tac_y)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_set_radar_icon(type_: i32, ptr: *mut c_void) {
    set_radar_icon(type_, ptr)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_set_image_data(type_: i32, ptr: *mut c_void) {
    set_image_data(type_, ptr)
}

/// # Safety
/// Nothing.
#[no_mangle]
pub unsafe extern "C" fn cnc_odata_row(type_: i32) -> RowView {
    row_view(type_)
}
