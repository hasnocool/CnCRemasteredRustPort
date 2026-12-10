//! `TerrainTypeClass` from `REDALERT/TDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The terrain-type table: thirty-five static entries, the fixed heap
//! `Init_Heap` copy-constructs them onto, the heap `operator new`/`delete`,
//! `As_Reference`, `Init`, `From_Name`, the two creation routines,
//! `Occupy_List`, `Overlap_List`, `One_Time` and `Coord_Fixup`. The closure is
//! flattened in `cpp/extracted/tdata/tdatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` bases, the `RTTIType` / `ArmorType` / `TerrainType` /
//! `HousesType` / `TheaterType` enumerations, the shipped theater suffixes,
//! the name-token `MFCD::Retrieve`, the `Get_Radar_Icon` recorder, the bounded
//! `TFixedIHeapClass`, the recorder `TerrainClass`, `XYP_COORD` /
//! `Pixel_To_Lepton` / `XY_Coord` / `Coord_Whole`, `_makepath` and `stricmp`.
//! See `tools/prepare_tdata.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/tdata.raw.rs` is the raw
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
    use super::postfix::*;
    use cnc_support::libcshim::*;

    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{c_char, c_void};

/// The number of `i64`s in [`snapshot`]: `RTTI`, `ID`, `FullName`, the eight
/// `ObjectTypeClass` flags, `Armor`, `MaxStrength`, the two imagery tokens,
/// `DimensionData`, then the four derived fields (`TYPE.H:44-267`,
/// `:1534-1612`). `GraphicName` is not written by the constructor and is left
/// out.
pub const SNAPSHOT_LEN: usize = 20;

/// Force the translated statics (the thirty-five records and `TerrainTypes`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `TerrainTypeClass::Init_Heap` (`TDATA.CPP:590-640`): copy the thirty-five
/// shipped records onto the fixed heap in enumerator order.
pub fn init_heap() {
    init();
    unsafe { generated::TerrainTypeClass::Init_Heap() }
}

/// `TerrainTypeClass::As_Reference` (`TDATA.CPP:907-910`).
///
/// # Safety
/// `type_` must be a valid `TerrainType` index and `Init_Heap` must have run.
pub unsafe fn as_reference(type_: TerrainType) -> *mut TerrainTypeClass {
    generated::TerrainTypeClass::As_Reference(type_)
}

/// `TerrainTypeClass::From_Name` (`TDATA.CPP:719-732`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> TerrainType {
    unsafe { generated::TerrainTypeClass::From_Name(name) }
}

/// `TerrainTypeClass::Init` (`TDATA.CPP:670-704`): load every theater-specific
/// image and store the mixfile token.
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::TerrainTypeClass::Init(theater) }
}

/// `TerrainTypeClass::One_Time` (`TDATA.CPP:651-653`): the shipped empty body.
pub fn one_time() {
    unsafe { generated::TerrainTypeClass::One_Time() }
}

/// `TerrainTypeClass::Coord_Fixup` (`TDATA.CPP:913-916`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn coord_fixup(terrain: *const TerrainTypeClass, coord: u32) -> u32 {
    generated::TerrainTypeClass::Coord_Fixup(terrain, coord)
}

/// `TerrainTypeClass::Create_And_Place` (`TDATA.CPP:801-808`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn create_and_place(
    terrain: *const TerrainTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    generated::TerrainTypeClass::Create_And_Place(terrain, cell, house)
}

/// `TerrainTypeClass::Create_One_Of` (`TDATA.CPP:827-830`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn create_one_of(
    terrain: *const TerrainTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    generated::TerrainTypeClass::Create_One_Of(terrain, house.cast())
}

/// `TerrainTypeClass::Occupy_List` (`TDATA.CPP:850-858`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn occupy_list(terrain: *const TerrainTypeClass) -> *const i16 {
    generated::TerrainTypeClass::Occupy_List(terrain, false)
}

/// `TerrainTypeClass::Overlap_List` (`TDATA.CPP:879-887`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn overlap_list(terrain: *const TerrainTypeClass) -> *const i16 {
    generated::TerrainTypeClass::Overlap_List(terrain)
}

/// `TerrainTypeClass::operator new` (`TDATA.CPP:548-551`): allocate from the
/// fixed heap.
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn new_terrain() -> *mut TerrainTypeClass {
    generated::TerrainTypeClass::operator_new(std::mem::size_of::<TerrainTypeClass>()).cast()
}

/// `TerrainTypeClass::operator delete` (`TDATA.CPP:569-572`): return to the
/// fixed heap.
///
/// # Safety
/// `terrain` must come from [`new_terrain`] and not be used afterwards.
pub unsafe fn delete_terrain(terrain: *mut TerrainTypeClass) {
    generated::TerrainTypeClass::operator_delete(terrain.cast())
}

/// The fixed heap's active count.
pub fn heap_count() -> i32 {
    unsafe { generated::TFixedIHeapClass::Count(generated::TerrainTypes_12_get_mut()) }
}

/// The fixed heap's slot pointer (`HEAP.H:188`).
///
/// # Safety
/// `index` must be an active slot.
pub unsafe fn heap_ptr(index: i32) -> *mut TerrainTypeClass {
    generated::TFixedIHeapClass::Ptr(generated::TerrainTypes_12_get_mut(), index)
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `terrain` must be a live object.
pub unsafe fn snapshot(terrain: *const TerrainTypeClass) -> [i64; SNAPSHOT_LEN] {
    let terrain = &*terrain;
    [
        terrain.RTTI as i64,
        terrain.ID as i64,
        terrain.FullName as i64,
        terrain.IsCrushable as i64,
        terrain.IsStealthy as i64,
        terrain.IsSelectable as i64,
        terrain.IsLegalTarget as i64,
        terrain.IsInsignificant as i64,
        terrain.IsImmune as i64,
        terrain.IsSentient as i64,
        terrain.IsFootprint as i64,
        terrain.Armor as i64,
        terrain.MaxStrength as i64,
        terrain.ImageData as usize as i64,
        terrain.DimensionData as usize as i64,
        terrain.RadarIcon as usize as i64,
        terrain.Type as i64,
        terrain.CenterBase as i64,
        terrain.Theater as i64,
        terrain.IsWaterBased as i64,
    ]
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    terrain: TerrainType,
    theater: i32,
    centerbase: u32,
    is_immune: bool,
    is_water: bool,
    ininame: *const c_char,
    fullname: i32,
    occupy: *const i16,
    overlap: *const i16,
) -> *mut TerrainTypeClass {
    let mut object: TerrainTypeClass = std::mem::zeroed();
    generated::TerrainTypeClass::construct(
        &mut object,
        terrain,
        theater,
        centerbase,
        is_immune,
        is_water,
        ininame,
        fullname,
        occupy,
        overlap,
    );
    Box::into_raw(Box::new(object))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `terrain` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(terrain: *mut TerrainTypeClass) {
    drop(Box::from_raw(terrain));
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn ini_name(terrain: *const TerrainTypeClass) -> *const c_char {
    (*terrain).IniName.as_ptr()
}

/// `LastTheater` (`EXTERNS.H:403`): the current-theater global `Init` tests.
pub fn set_last_theater(theater: TheaterType) {
    unsafe { *generated::LastTheater_3_get_mut() = theater }
}

pub fn last_theater() -> TheaterType {
    unsafe { *generated::LastTheater_3_get_mut() }
}

// ---------------------------------------------------------------------------
// The radar-icon recorder (`tdatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_radar() {
    unsafe {
        *generated::TdataRadarCalls_13_get_mut() = 0;
    }
}

pub fn radar_calls() -> i32 {
    unsafe { *generated::TdataRadarCalls_13_get_mut() }
}

/// `(shape token, shape number, frames, zoom)` of one recorded request.
pub fn radar_record(index: usize) -> (i32, i32, i32, i32) {
    unsafe {
        (
            generated::TdataRadarShape_14_get_mut()[index],
            generated::TdataRadarNum_15_get_mut()[index],
            generated::TdataRadarFrames_16_get_mut()[index],
            generated::TdataRadarZoom_17_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// The creation recorder (`tdatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_create() {
    unsafe {
        *generated::TdataCreateCalls_18_get_mut() = 0;
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::TdataCreateCalls_18_get_mut() }
}

/// `(type, cell)` of one recorded construction.
pub fn create_record(index: usize) -> (i32, i32) {
    unsafe {
        (
            generated::TdataCreateType_19_get_mut()[index],
            generated::TdataCreateCell_20_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/tdata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `TerrainType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_as_reference(type_: TerrainType) -> *mut TerrainTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_from_name(name: *const c_char) -> TerrainType {
    from_name(name)
}

/// # Safety
/// `terrain` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_snapshot(
    terrain: *const TerrainTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    let values = snapshot(terrain);
    let count = values.len().min(length);
    for (index, &value) in values.iter().take(count).enumerate() {
        *out.add(index) = value;
    }
    count
}

/// # Safety
/// `terrain` must be live and `out` hold at least `length` i32s.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_occupy_list(
    terrain: *const TerrainTypeClass,
    out: *mut i32,
    length: usize,
) -> usize {
    copy_list(occupy_list(terrain), out, length)
}

/// # Safety
/// `terrain` must be live and `out` hold at least `length` i32s.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_overlap_list(
    terrain: *const TerrainTypeClass,
    out: *mut i32,
    length: usize,
) -> usize {
    copy_list(overlap_list(terrain), out, length)
}

/// Copy a `REFRESH_EOL`-terminated offset list.
///
/// # Safety
/// `list` must be null or terminated, and `out` hold `length` i32s.
unsafe fn copy_list(list: *const i16, out: *mut i32, length: usize) -> usize {
    let mut count = 0;
    if list.is_null() {
        return 0;
    }
    while count < length && *list.add(count) != 32767 {
        *out.add(count) = *list.add(count) as i32;
        count += 1;
    }
    count
}

#[no_mangle]
pub extern "C" fn cnc_tdata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_init(theater: TheaterType) {
    init_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_set_last_theater(theater: TheaterType) {
    set_last_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_last_theater() -> TheaterType {
    last_theater()
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_create_and_place(
    terrain: *const TerrainTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(terrain, cell, house)
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_create_one_of(
    terrain: *const TerrainTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    create_one_of(terrain, house)
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_coord_fixup(
    terrain: *const TerrainTypeClass,
    coord: u32,
) -> u32 {
    coord_fixup(terrain, coord)
}

/// # Safety
/// The heap must have been initialised.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_heap_ptr(index: i32) -> *mut TerrainTypeClass {
    heap_ptr(index)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_reset_radar() {
    reset_radar()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_radar_calls() -> i32 {
    radar_calls()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_radar_field(index: i32, field: i32) -> i32 {
    let index = index as usize;
    match field {
        0 => unsafe { generated::TdataRadarShape_14_get_mut()[index] },
        1 => unsafe { generated::TdataRadarNum_15_get_mut()[index] },
        2 => unsafe { generated::TdataRadarFrames_16_get_mut()[index] },
        3 => unsafe { generated::TdataRadarZoom_17_get_mut()[index] },
        _ => -1,
    }
}

#[no_mangle]
pub extern "C" fn cnc_tdata_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_create_field(index: i32, field: i32) -> i64 {
    let index = index as usize;
    match field {
        0 => unsafe { generated::TdataCreateType_19_get_mut()[index] as i64 },
        1 => unsafe { generated::TdataCreateCell_20_get_mut()[index] as i64 },
        _ => -1,
    }
}

/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_construct(
    terrain: TerrainType,
    theater: i32,
    centerbase: u32,
    is_immune: bool,
    is_water: bool,
    ininame: *const c_char,
    fullname: i32,
    occupy: *const i16,
    overlap: *const i16,
) -> *mut TerrainTypeClass {
    construct_fresh(
        terrain, theater, centerbase, is_immune, is_water, ininame, fullname, occupy, overlap,
    )
}

/// # Safety
/// `terrain` must come from `cnc_tdata_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_destroy(terrain: *mut TerrainTypeClass) {
    destroy(terrain)
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_ini_name(terrain: *const TerrainTypeClass) -> *const c_char {
    ini_name(terrain)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_size() -> usize {
    std::mem::size_of::<TerrainTypeClass>()
}
