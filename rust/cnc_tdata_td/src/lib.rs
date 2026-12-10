//! `TerrainTypeClass` from `TIBERIANDAWN/TDATA.CPP` / `TYPE.H` (Tiberian Dawn).
//!
//! The terrain-type table: thirty-two static entries, the `Pointers` array,
//! the eighteen-argument constructor, `Init`, `From_Name`, the two creation
//! routines, `Occupy_List`, `Overlap_List` and the empty `One_Time`. The
//! closure is flattened in `cpp/extracted/tdata_td/tdatastub.h` -- the
//! `AbstractTypeClass` / `ObjectTypeClass` bases, the `TerrainType` /
//! `ArmorType` / `HousesType` / `TheaterType` enumerations, the shipped
//! theater suffixes, the name-token `MixFileClass::Retrieve`, the
//! `Get_Radar_Icon` recorder, the recorder `TerrainClass`, `XYP_COORD`,
//! `_makepath` and `stricmp`. See `tools/prepare_tdata_td.py` for the pinned
//! values.
//!
//! The translation is `src/generated.rs`; `generated/tdata_td.raw.rs` is the
//! raw cpp2rust output it was produced from.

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

/// The number of `i64`s in [`snapshot`]: the text id, the eight
/// `ObjectTypeClass` flags, `Armor`, `MaxStrength`, the two imagery tokens,
/// then the six derived fields (`TYPE.H:232-365`, `:1360-1432`). The shipped
/// `short FullName` is not written by the constructor, so it is not
/// observable state and is left out.
pub const SNAPSHOT_LEN: usize = 19;

/// Force the translated statics (`Pointers` and the thirty-two entries).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `TerrainTypeClass::As_Reference`: the table entry for `type_`
/// (`TYPE.H:1409` is the shipped inline over `Pointers`).
///
/// # Safety
/// `type_` must be a valid `TerrainType` index, as the shipped `Pointers`
/// indexes without a bound check.
pub unsafe fn as_reference(type_: TerrainType) -> *const TerrainTypeClass {
    generated::TerrainTypeClass::As_Reference(type_)
}

/// `TerrainTypeClass::From_Name` (`TDATA.CPP:895-909`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> TerrainType {
    unsafe { generated::TerrainTypeClass::From_Name(name) }
}

/// `TerrainTypeClass::Init` (`TDATA.CPP:848-887`): load every theater-specific
/// image and store the mixfile token.
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::TerrainTypeClass::Init(theater) }
}

/// `TerrainTypeClass::One_Time` (`TYPE.H:1413`): the shipped empty inline.
pub fn one_time() {
    unsafe { generated::TerrainTypeClass::One_Time() }
}

/// `TerrainTypeClass::Create_And_Place` (`TDATA.CPP:975-981`).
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

/// `TerrainTypeClass::Create_One_Of` (`TDATA.CPP:1001-1004`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn create_one_of(
    terrain: *const TerrainTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    generated::TerrainTypeClass::Create_One_Of(terrain, house.cast())
}

/// `TerrainTypeClass::Occupy_List` (`TDATA.CPP:1007-1015`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn occupy_list(terrain: *const TerrainTypeClass) -> *const i16 {
    generated::TerrainTypeClass::Occupy_List(terrain, false)
}

/// `TerrainTypeClass::Overlap_List` (`TDATA.CPP:1018-1026`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn overlap_list(terrain: *const TerrainTypeClass) -> *const i16 {
    generated::TerrainTypeClass::Overlap_List(terrain)
}

/// `TerrainTypeClass::Coord_Fixup` (`TYPE.H:1427`).
///
/// # Safety
/// `terrain` must be live.
pub unsafe fn coord_fixup(terrain: *const TerrainTypeClass, coord: u32) -> u32 {
    generated::TerrainTypeClass::Coord_Fixup(terrain, coord)
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `terrain` must be a live object.
pub unsafe fn snapshot(terrain: *const TerrainTypeClass) -> [i64; SNAPSHOT_LEN] {
    let terrain = &*terrain;
    [
        terrain.Name as i64,
        terrain.IsCrushable as i64,
        terrain.IsStealthy as i64,
        terrain.IsSelectable as i64,
        terrain.IsLegalTarget as i64,
        terrain.IsInsignificant as i64,
        terrain.IsImmune as i64,
        terrain.IsFlammable as i64,
        terrain.IsSentient as i64,
        terrain.Armor as i64,
        terrain.MaxStrength as i64,
        terrain.ImageData as usize as i64,
        terrain.RadarIcon as usize as i64,
        terrain.Type as i64,
        terrain.IsDestroyable as i64,
        terrain.IsTransformable as i64,
        terrain.IsTiberiumSpawn as i64,
        terrain.CenterBase as i64,
        terrain.Theater as i64,
    ]
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    terrain: TerrainType,
    theater: i32,
    centerbase: u32,
    is_spawn: bool,
    is_destroyable: bool,
    is_transformable: bool,
    is_flammable: bool,
    is_crushable: bool,
    is_selectable: bool,
    is_legal_target: bool,
    is_insignificant: bool,
    is_immune: bool,
    ininame: *const c_char,
    fullname: i32,
    strength: u16,
    armor: ArmorType,
    occupy: *const i16,
    overlap: *const i16,
) -> *mut TerrainTypeClass {
    let mut object: TerrainTypeClass = std::mem::zeroed();
    generated::TerrainTypeClass::construct(
        &mut object,
        terrain,
        theater,
        centerbase,
        is_spawn,
        is_destroyable,
        is_transformable,
        is_flammable,
        is_crushable,
        is_selectable,
        is_legal_target,
        is_insignificant,
        is_immune,
        ininame,
        fullname,
        strength,
        armor,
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
        *generated::TdataRadarCalls_7_get_mut() = 0;
    }
}

pub fn radar_calls() -> i32 {
    unsafe { *generated::TdataRadarCalls_7_get_mut() }
}

/// `(shape token, shape number, frames, zoom)` of one recorded request.
pub fn radar_record(index: usize) -> (i32, i32, i32, i32) {
    unsafe {
        (
            generated::TdataRadarShape_8_get_mut()[index],
            generated::TdataRadarNum_9_get_mut()[index],
            generated::TdataRadarFrames_10_get_mut()[index],
            generated::TdataRadarZoom_11_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// The creation recorder (`tdatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_create() {
    unsafe {
        *generated::TdataCreateCalls_12_get_mut() = 0;
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::TdataCreateCalls_12_get_mut() }
}

/// `(type, cell)` of one recorded construction.
pub fn create_record(index: usize) -> (i32, i32) {
    unsafe {
        (
            generated::TdataCreateType_13_get_mut()[index],
            generated::TdataCreateCell_14_get_mut()[index],
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/tdata_td_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `TerrainType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_as_reference(type_: TerrainType) -> *const TerrainTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_from_name(name: *const c_char) -> TerrainType {
    from_name(name)
}

/// # Safety
/// `terrain` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_snapshot(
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
pub unsafe extern "C" fn cnc_tdata_td_occupy_list(
    terrain: *const TerrainTypeClass,
    out: *mut i32,
    length: usize,
) -> usize {
    copy_list(occupy_list(terrain), out, length)
}

/// # Safety
/// `terrain` must be live and `out` hold at least `length` i32s.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_overlap_list(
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
pub extern "C" fn cnc_tdata_td_init(theater: TheaterType) {
    init_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_set_last_theater(theater: TheaterType) {
    set_last_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_last_theater() -> TheaterType {
    last_theater()
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_create_and_place(
    terrain: *const TerrainTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(terrain, cell, house)
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_create_one_of(
    terrain: *const TerrainTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    create_one_of(terrain, house)
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_coord_fixup(
    terrain: *const TerrainTypeClass,
    coord: u32,
) -> u32 {
    coord_fixup(terrain, coord)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_reset_radar() {
    reset_radar()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_radar_calls() -> i32 {
    radar_calls()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_radar_field(index: i32, field: i32) -> i32 {
    let index = index as usize;
    match field {
        0 => unsafe { generated::TdataRadarShape_8_get_mut()[index] },
        1 => unsafe { generated::TdataRadarNum_9_get_mut()[index] },
        2 => unsafe { generated::TdataRadarFrames_10_get_mut()[index] },
        3 => unsafe { generated::TdataRadarZoom_11_get_mut()[index] },
        _ => -1,
    }
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_create_field(index: i32, field: i32) -> i64 {
    let index = index as usize;
    match field {
        0 => unsafe { generated::TdataCreateType_13_get_mut()[index] as i64 },
        1 => unsafe { generated::TdataCreateCell_14_get_mut()[index] as i64 },
        _ => -1,
    }
}

/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_construct(
    terrain: TerrainType,
    theater: i32,
    centerbase: u32,
    is_spawn: bool,
    is_destroyable: bool,
    is_transformable: bool,
    is_flammable: bool,
    is_crushable: bool,
    is_selectable: bool,
    is_legal_target: bool,
    is_insignificant: bool,
    is_immune: bool,
    ininame: *const c_char,
    fullname: i32,
    strength: u16,
    armor: ArmorType,
    occupy: *const i16,
    overlap: *const i16,
) -> *mut TerrainTypeClass {
    construct_fresh(
        terrain,
        theater,
        centerbase,
        is_spawn,
        is_destroyable,
        is_transformable,
        is_flammable,
        is_crushable,
        is_selectable,
        is_legal_target,
        is_insignificant,
        is_immune,
        ininame,
        fullname,
        strength,
        armor,
        occupy,
        overlap,
    )
}

/// # Safety
/// `terrain` must come from `cnc_tdata_td_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_destroy(terrain: *mut TerrainTypeClass) {
    destroy(terrain)
}

/// # Safety
/// `terrain` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_tdata_td_ini_name(terrain: *const TerrainTypeClass) -> *const c_char {
    ini_name(terrain)
}

#[no_mangle]
pub extern "C" fn cnc_tdata_td_size() -> usize {
    std::mem::size_of::<TerrainTypeClass>()
}
