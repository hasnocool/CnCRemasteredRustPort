//! `TemplateTypeClass` from `REDALERT/CDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The template-type table: 402 static entries, the fixed-heap `Init_Heap`
//! and `_Watcom_Ugh_Hack` construction, the four-argument constructor,
//! `From_Name`, `Land_Type`, `Occupy_List`, `Init`, `Coord_Fixup`, the two
//! creation routines and the empty `One_Time`. The closure is flattened in
//! `cpp/extracted/cdata/cdatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` bases, the six enumerations, the theater suffix table,
//! the name-token `MixFileClass::Retrieve`/`MFCD::Retrieve`, the
//! deterministic icon set queries and the `TemplateClass` recorder. See
//! `tools/prepare_cdata.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/cdata.raw.rs` is the raw
//! cpp2rust output it was produced from.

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

use std::ffi::c_char;
use std::sync::Once;

/// The number of `i64`s in [`snapshot`]: the flattened
/// `AbstractTypeClass`/`ObjectTypeClass` prefix (`TYPE.H:50-317`), then the
/// derived fields (`TYPE.H:1607-1668`). `IniName`/`GraphicName` are exposed as
/// text, and the three pointers are carried as integer tokens.
pub const SNAPSHOT_LEN: usize = 20;

static INIT: Once = Once::new();

/// Force the translated statics and build the shipped fixed heap exactly once.
pub fn init() {
    INIT.call_once(|| unsafe {
        generated::__cpp2rust_init_globals();
        generated::TemplateTypeClass::Init_Heap();
    });
}

/// `TemplateTypeClass::As_Reference`: the heap entry for `type_`.
///
/// # Safety
/// `type_` must be a valid `TemplateType` index, as the shipped heap `Ptr`
/// indexes without a bound check.
pub unsafe fn as_reference(type_: TemplateType) -> *mut TemplateTypeClass {
    init();
    generated::TemplateTypeClass::As_Reference(type_)
}

/// `TemplateTypeClass::From_Name`: the shipped case-insensitive lookup.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> TemplateType {
    init();
    unsafe { generated::TemplateTypeClass::From_Name(name) }
}

/// `TemplateTypeClass::Init`: load the theater-specific iconset tokens.
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::TemplateTypeClass::Init(theater) }
}

/// `TemplateTypeClass::One_Time`: the shipped empty body.
pub fn one_time() {
    init();
    unsafe { generated::TemplateTypeClass::One_Time() }
}

/// `TemplateTypeClass::Land_Type`: the shipped control-map lookup.
///
/// # Safety
/// `type_` must be a valid `TemplateType` index.
pub unsafe fn land_type(type_: TemplateType, icon: i32) -> LandType {
    init();
    generated::TemplateTypeClass::Land_Type(as_reference(type_), icon)
}

/// `TemplateTypeClass::Occupy_List`: the shipped map walk.
///
/// # Safety
/// `type_` must be a valid `TemplateType` index.
pub unsafe fn occupy_list(type_: TemplateType) -> *const i16 {
    init();
    generated::TemplateTypeClass::Occupy_List(as_reference(type_), false)
}

/// `TemplateTypeClass::Coord_Fixup`: the shipped `Coord_Whole` reduction.
///
/// # Safety
/// `type_` must be a valid `TemplateType` index.
pub unsafe fn coord_fixup(type_: TemplateType, coord: u32) -> u32 {
    init();
    generated::TemplateTypeClass::Coord_Fixup(as_reference(type_), coord)
}

/// `TemplateTypeClass::Create_And_Place`: allocate the transitory map object.
///
/// # Safety
/// `type_` must be a valid `TemplateType` index.
pub unsafe fn create_and_place(type_: TemplateType, cell: i16, house: HousesType) -> bool {
    init();
    generated::TemplateTypeClass::Create_And_Place(as_reference(type_), cell, house)
}

/// `TemplateTypeClass::Create_One_Of`: allocate the transitory map object.
///
/// # Safety
/// `type_` must be a valid `TemplateType` index.
pub unsafe fn create_one_of(type_: TemplateType, house: *mut HouseClass) -> *mut ObjectClass {
    init();
    generated::TemplateTypeClass::Create_One_Of(as_reference(type_), house)
}

/// The shipped four-argument constructor over a fresh object.
///
/// # Safety
/// `ininame` must be a valid C string that outlives the object.
pub unsafe fn construct_fresh(
    type_: TemplateType,
    theater: i32,
    ininame: *const c_char,
    fullname: i32,
) -> *mut TemplateTypeClass {
    let mut value: TemplateTypeClass = std::mem::zeroed();
    generated::TemplateTypeClass::construct(&mut value, type_, theater, ininame, fullname);
    Box::into_raw(Box::new(value))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `type_` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(type_: *mut TemplateTypeClass) {
    if !type_.is_null() {
        drop(Box::from_raw(type_));
    }
}

/// `IniName`: the shipped text name.
///
/// # Safety
/// `type_` must be live.
pub unsafe fn name(type_: *const TemplateTypeClass) -> *const c_char {
    (*type_).IniName.as_ptr()
}

/// The number of shipped heap entries (`TemplateTypes.Count()`).
pub fn heap_count() -> i32 {
    init();
    unsafe { generated::TemplateHeap::Count(generated::TemplateTypes_11_get()) }
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `type_` must be a live object.
pub unsafe fn snapshot(type_: *const TemplateTypeClass) -> [i64; SNAPSHOT_LEN] {
    let type_ = &*type_;
    let mut out = [0i64; SNAPSHOT_LEN];
    out[0] = type_.RTTI as i64;
    out[1] = type_.ID as i64;
    out[2] = type_.FullName as i64;
    out[3] = type_.IsCrushable as i64;
    out[4] = type_.IsStealthy as i64;
    out[5] = type_.IsSelectable as i64;
    out[6] = type_.IsLegalTarget as i64;
    out[7] = type_.IsInsignificant as i64;
    out[8] = type_.IsImmune as i64;
    out[9] = type_.IsSentient as i64;
    out[10] = type_.IsFootprint as i64;
    out[11] = type_.Armor as i64;
    out[12] = type_.MaxStrength as i64;
    out[13] = type_.ImageData as usize as i64;
    out[14] = type_.DimensionData as usize as i64;
    out[15] = type_.RadarIcon as usize as i64;
    out[16] = type_.Type as i64;
    out[17] = type_.Theater as i64;
    out[18] = type_.Width as i64;
    out[19] = type_.Height as i64;
    out
}

/// The `TemplateClass` recorder: the number of transitory objects the two
/// creation routines allocated.
pub fn create_calls() -> i32 {
    init();
    unsafe { *generated::CdataCreateCalls_7_get() }
}

/// The recorded `TemplateType` of allocation `index`, or -1.
pub fn create_type(index: usize) -> i32 {
    init();
    unsafe {
        let values = generated::CdataCreateType_8_get();
        if index < values.len() {
            values[index]
        } else {
            -1
        }
    }
}

/// The recorded cell of allocation `index`, or 0.
pub fn create_cell(index: usize) -> i32 {
    init();
    unsafe {
        let values = generated::CdataCreateCell_9_get();
        if index < values.len() {
            values[index]
        } else {
            0
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/cdata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_construct(
    type_: TemplateType,
    theater: i32,
    ininame: *const c_char,
    fullname: i32,
) -> *mut TemplateTypeClass {
    construct_fresh(type_, theater, ininame, fullname)
}

/// # Safety
/// `type_` must come from `cnc_cdata_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_destroy(type_: *mut TemplateTypeClass) {
    destroy(type_)
}

/// # Safety
/// `type_` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_name(type_: *const TemplateTypeClass) -> *const c_char {
    name(type_)
}

/// # Safety
/// `type_` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_snapshot(
    type_: *const TemplateTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if type_.is_null() || out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(type_);
    std::ptr::copy_nonoverlapping(values.as_ptr(), out, SNAPSHOT_LEN);
    SNAPSHOT_LEN
}

/// # Safety
/// `type_` must be a valid `TemplateType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_as_reference(type_: TemplateType) -> *mut TemplateTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_from_name(name: *const c_char) -> i32 {
    from_name(name) as i32
}

/// # Safety
/// `type_` must be a valid `TemplateType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_land_type(type_: TemplateType, icon: i32) -> i32 {
    land_type(type_, icon) as i32
}

/// # Safety
/// `type_` must be a valid `TemplateType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_occupy_list(type_: TemplateType) -> *const i16 {
    occupy_list(type_)
}

/// # Safety
/// `type_` must be a valid `TemplateType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_coord_fixup(type_: TemplateType, coord: u32) -> u32 {
    coord_fixup(type_, coord)
}

#[no_mangle]
pub extern "C" fn cnc_cdata_init(theater: TheaterType) {
    init_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_cdata_one_time() {
    one_time()
}

/// # Safety
/// `type_` must be a valid `TemplateType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_create_and_place(
    type_: TemplateType,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(type_, cell, house)
}

/// # Safety
/// `type_` must be a valid `TemplateType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_cdata_create_one_of(
    type_: TemplateType,
    house: *mut HouseClass,
) -> *mut ObjectClass {
    create_one_of(type_, house)
}

#[no_mangle]
pub extern "C" fn cnc_cdata_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_cdata_create_type(index: usize) -> i32 {
    create_type(index)
}

#[no_mangle]
pub extern "C" fn cnc_cdata_create_cell(index: usize) -> i32 {
    create_cell(index)
}

#[no_mangle]
pub extern "C" fn cnc_cdata_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_cdata_size() -> usize {
    std::mem::size_of::<TemplateTypeClass>()
}
