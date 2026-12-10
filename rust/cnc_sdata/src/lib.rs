//! `SmudgeTypeClass` from `REDALERT/SDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The smudge-type table: fifteen static records, the seven-argument
//! constructor, the fixed heap `Init_Heap` copies them onto, the heap
//! `operator new`/`delete`, `From_Name`, `Occupy_List`, the theater `Init`,
//! the two creation routines, `Draw_It` and the empty `One_Time`. The closure
//! is flattened in `cpp/extracted/sdata/sdatastub.h` -- the
//! `AbstractTypeClass` / `ObjectTypeClass` bases, the `RTTIType` /
//! `SmudgeType` / `ArmorType` / `HousesType` / `TheaterType` enumerations, the
//! bounded `TFixedIHeapClass<SmudgeTypeClass>`, the shipped theater suffixes,
//! the name-token `MFCD::Retrieve`, the recorder `SmudgeClass` /
//! `CC_Draw_Shape`, `Cell_Coord`, `_makepath` and `stricmp`. See
//! `tools/prepare_sdata.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/sdata.raw.rs` is the raw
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

use std::ffi::{c_char, c_void};

/// The number of `i64`s in [`snapshot`]: `RTTI`, `ID`, `FullName`, the eight
/// `ObjectTypeClass` flags, `Armor`, `MaxStrength`, the three imagery
/// pointers, then the five derived fields (`TYPE.H:44-267`, `:1995-2049`).
pub const SNAPSHOT_LEN: usize = 21;

/// Force the translated statics (the fifteen table records and `SmudgeTypes`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `SmudgeTypeClass::Init_Heap` (`SDATA.CPP:278-300`): copy the fifteen
/// shipped records onto the fixed heap in enumerator order.
pub fn init_heap() {
    init();
    unsafe { generated::SmudgeTypeClass::Init_Heap() }
}

/// `SmudgeTypeClass::As_Reference` (`SDATA.CPP:565-568`): the heap entry for
/// `smudge`.
///
/// # Safety
/// `smudge` must be a valid `SmudgeType` index and `Init_Heap` must have run,
/// as the shipped `Ptr` indexes without a bound check.
pub unsafe fn as_reference(smudge: SmudgeType) -> *mut SmudgeTypeClass {
    generated::SmudgeTypeClass::As_Reference(smudge)
}

/// `SmudgeTypeClass::From_Name` (`SDATA.CPP:319-337`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> SmudgeType {
    unsafe { generated::SmudgeTypeClass::From_Name(name) }
}

/// `SmudgeTypeClass::Occupy_List` (`SDATA.CPP:349-363`).
///
/// # Safety
/// `smudge` must be live.
pub unsafe fn occupy_list(smudge: *const SmudgeTypeClass) -> *const i16 {
    generated::SmudgeTypeClass::Occupy_List(smudge, false)
}

/// `SmudgeTypeClass::Init` (`SDATA.CPP:379-390`).
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::SmudgeTypeClass::Init(theater) }
}

/// `SmudgeTypeClass::One_Time` (`SDATA.CPP:544-546`).
pub fn one_time() {
    unsafe { generated::SmudgeTypeClass::One_Time() }
}

/// `SmudgeTypeClass::Draw_It` (`SDATA.CPP:521-532`).
///
/// # Safety
/// `smudge` must be live.
pub unsafe fn draw_it(smudge: *const SmudgeTypeClass, x: i32, y: i32, data: i32) {
    generated::SmudgeTypeClass::Draw_It(smudge, x, y, data)
}

/// `SmudgeTypeClass::Create_And_Place` (`SDATA.CPP:473-486`).
///
/// # Safety
/// `smudge` must be live.
pub unsafe fn create_and_place(
    smudge: *const SmudgeTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    generated::SmudgeTypeClass::Create_And_Place(smudge, cell, house)
}

/// `SmudgeTypeClass::Create_One_Of` (`SDATA.CPP:500-503`).
///
/// # Safety
/// `smudge` must be live.
pub unsafe fn create_one_of(
    smudge: *const SmudgeTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    generated::SmudgeTypeClass::Create_One_Of(smudge, house.cast())
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `smudge` must be a live object.
pub unsafe fn snapshot(smudge: *const SmudgeTypeClass) -> [i64; SNAPSHOT_LEN] {
    let s = &*smudge;
    [
        s.RTTI as i64,
        s.ID as i64,
        s.FullName as i64,
        s.IsCrushable as i64,
        s.IsStealthy as i64,
        s.IsSelectable as i64,
        s.IsLegalTarget as i64,
        s.IsInsignificant as i64,
        s.IsImmune as i64,
        s.IsSentient as i64,
        s.IsFootprint as i64,
        s.Armor as i64,
        s.MaxStrength as i64,
        s.ImageData as usize as i64,
        s.DimensionData as usize as i64,
        s.RadarIcon as usize as i64,
        s.Type as i64,
        s.Width as i64,
        s.Height as i64,
        s.IsCrater as i64,
        s.IsBib as i64,
    ]
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `name` must be a valid C string that outlives the object.
pub unsafe fn construct_fresh(
    smudge: SmudgeType,
    name: *const c_char,
    fullname: i32,
    width: i32,
    height: i32,
    isbib: bool,
    iscrater: bool,
) -> *mut SmudgeTypeClass {
    let mut value: SmudgeTypeClass = std::mem::zeroed();
    generated::SmudgeTypeClass::construct(
        &raw mut value,
        smudge,
        name,
        fullname,
        width,
        height,
        isbib,
        iscrater,
    );
    Box::into_raw(Box::new(value))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `smudge` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(smudge: *mut SmudgeTypeClass) {
    if !smudge.is_null() {
        drop(Box::from_raw(smudge));
    }
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `smudge` must be live.
pub unsafe fn ini_name(smudge: *const SmudgeTypeClass) -> *const c_char {
    (*smudge).IniName.as_ptr()
}

/// The first byte of the shipped `GraphicName` (never written by the
/// constructor).
///
/// # Safety
/// `smudge` must be live.
pub unsafe fn graphic_name_first(smudge: *const SmudgeTypeClass) -> i32 {
    (*smudge).GraphicName[0] as i32
}

/// The fixed heap's active count (`TFixedIHeapClass::Count`).
pub fn heap_count() -> i32 {
    unsafe { generated::TFixedIHeapClass::Count(generated::SmudgeTypes_10_get()) }
}

/// `LastTheater` (`EXTERNS.H:438`).
pub fn set_last_theater(theater: TheaterType) {
    unsafe {
        *generated::LastTheater_3_get_mut() = theater;
    }
}

pub fn last_theater() -> TheaterType {
    unsafe { *generated::LastTheater_3_get_mut() }
}

// ---------------------------------------------------------------------------
// The draw and creation recorders (`sdatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_draw() {
    unsafe {
        *generated::SdataDrawCalls_11_get_mut() = 0;
        for index in 0..32 {
            generated::SdataDrawShape_12_get_mut()[index] = 0;
            generated::SdataDrawNum_13_get_mut()[index] = 0;
            generated::SdataDrawX_14_get_mut()[index] = 0;
            generated::SdataDrawY_15_get_mut()[index] = 0;
            generated::SdataDrawWindow_16_get_mut()[index] = 0;
            generated::SdataDrawFlags_17_get_mut()[index] = 0;
            generated::SdataDrawTheater_18_get_mut()[index] = 0;
        }
    }
}

pub fn draw_calls() -> i32 {
    unsafe { *generated::SdataDrawCalls_11_get_mut() }
}

/// `(shape token, shape number, x, y, window, flags, theater flag)`.
pub fn draw_record(index: usize) -> (i32, i32, i32, i32, i32, i32, i32) {
    unsafe {
        (
            generated::SdataDrawShape_12_get_mut()[index],
            generated::SdataDrawNum_13_get_mut()[index],
            generated::SdataDrawX_14_get_mut()[index],
            generated::SdataDrawY_15_get_mut()[index],
            generated::SdataDrawWindow_16_get_mut()[index],
            generated::SdataDrawFlags_17_get_mut()[index],
            generated::SdataDrawTheater_18_get_mut()[index],
        )
    }
}

pub fn reset_create() {
    unsafe {
        *generated::SdataCreateCalls_19_get_mut() = 0;
        for index in 0..32 {
            generated::SdataCreateType_20_get_mut()[index] = 0;
            generated::SdataCreateCoord_21_get_mut()[index] = 0;
        }
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::SdataCreateCalls_19_get_mut() }
}

/// `(type, coordinate)` of one recorded construction.
pub fn create_record(index: usize) -> (i32, u32) {
    unsafe {
        (
            generated::SdataCreateType_20_get_mut()[index],
            generated::SdataCreateCoord_21_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/sdata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `smudge` must be a valid `SmudgeType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_as_reference(smudge: SmudgeType) -> *mut SmudgeTypeClass {
    as_reference(smudge)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_from_name(name: *const c_char) -> SmudgeType {
    from_name(name)
}

/// # Safety
/// `smudge` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_snapshot(
    smudge: *const SmudgeTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(smudge);
    for (index, value) in values.iter().enumerate() {
        *out.add(index) = *value;
    }
    SNAPSHOT_LEN
}

/// # Safety
/// `smudge` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_occupy_list(
    smudge: *const SmudgeTypeClass,
    out: *mut i32,
    length: usize,
) -> usize {
    let list = occupy_list(smudge);
    let mut count = 0usize;
    while *list.add(count) != 32767 {
        if count < length {
            *out.add(count) = *list.add(count) as i32;
        }
        count += 1;
    }
    if count < length {
        *out.add(count) = 32767;
    }
    count + 1
}

#[no_mangle]
pub extern "C" fn cnc_sdata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_sdata_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_sdata_init(theater: TheaterType) {
    init_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_sdata_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_sdata_set_last_theater(theater: TheaterType) {
    set_last_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_sdata_last_theater() -> TheaterType {
    last_theater()
}

/// # Safety
/// `smudge` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_draw_it(
    smudge: *const SmudgeTypeClass,
    x: i32,
    y: i32,
    data: i32,
) {
    draw_it(smudge, x, y, data)
}

/// # Safety
/// `smudge` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_create_and_place(
    smudge: *const SmudgeTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(smudge, cell, house)
}

/// # Safety
/// `smudge` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_create_one_of(
    smudge: *const SmudgeTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    create_one_of(smudge, house)
}

#[no_mangle]
pub extern "C" fn cnc_sdata_reset_draw() {
    reset_draw()
}

#[no_mangle]
pub extern "C" fn cnc_sdata_draw_calls() -> i32 {
    draw_calls()
}

#[no_mangle]
pub extern "C" fn cnc_sdata_draw_field(index: i32, field: i32) -> i32 {
    let record = draw_record(index as usize);
    match field {
        0 => record.0,
        1 => record.1,
        2 => record.2,
        3 => record.3,
        4 => record.4,
        5 => record.5,
        _ => record.6,
    }
}

#[no_mangle]
pub extern "C" fn cnc_sdata_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_sdata_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_sdata_create_field(index: i32, field: i32) -> i64 {
    let record = create_record(index as usize);
    match field {
        0 => record.0 as i64,
        _ => record.1 as i64,
    }
}

/// # Safety
/// `name` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_construct(
    smudge: SmudgeType,
    name: *const c_char,
    fullname: i32,
    width: i32,
    height: i32,
    isbib: bool,
    iscrater: bool,
) -> *mut SmudgeTypeClass {
    construct_fresh(smudge, name, fullname, width, height, isbib, iscrater)
}

/// # Safety
/// `smudge` must come from `cnc_sdata_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_destroy(smudge: *mut SmudgeTypeClass) {
    destroy(smudge);
}

/// # Safety
/// `smudge` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_ini_name(smudge: *const SmudgeTypeClass) -> *const c_char {
    ini_name(smudge)
}

/// # Safety
/// `smudge` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_sdata_graphic_name_first(smudge: *const SmudgeTypeClass) -> i32 {
    graphic_name_first(smudge)
}

#[no_mangle]
pub extern "C" fn cnc_sdata_size() -> usize {
    std::mem::size_of::<SmudgeTypeClass>()
}
