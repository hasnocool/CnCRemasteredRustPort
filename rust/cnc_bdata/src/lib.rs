//! `BuildingTypeClass` from `REDALERT/BDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The building-type table: 84 live static records, the constructor, the
//! bounded heap `Init_Heap` copies them onto, `One_Time`, `From_Name`, the
//! object factories, `Init_Anim`, `Init`, `Dimensions`, `As_Reference`, the
//! occupy/overlap lists, `Width`, `Height`, `Bib_And_Offset`, `Max_Pips`,
//! `Raw_Cost`, `Cost_Of`, `Flush_For_Placement`, `Read_INI`, `Coord_Fixup`
//! and `Full_Name`. The closure is flattened in
//! `cpp/extracted/bdata/bdatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` / `TechnoTypeClass` bases, the enumerations, the
//! deterministic `CCINIClass`, the `BuildingClass` recorder, the placement
//! map, the two `Cost` values, and the name-token `MFCD::Retrieve`. See
//! `tools/prepare_bdata.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/bdata.raw.rs` is the raw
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

/// The number of `i64`s in [`snapshot`]: every scalar field of the flattened
/// `AbstractTypeClass` / `ObjectTypeClass` / `TechnoTypeClass` /
/// `BuildingTypeClass` prefix, the six `AnimControlType` triples, and the
/// four list/token pointers. `IniName` is read through [`name`]; the three
/// static lists are hashed.
pub const SNAPSHOT_LEN: usize = 96;

const REFRESH_EOL_VALUE: i32 = 32767;

unsafe fn list_hash(list: *const i16) -> i64 {
    if list.is_null() {
        return 0;
    }
    let mut hash: u32 = 2166136261;
    let mut pointer = list;
    let mut guard = 0;
    loop {
        let value = *pointer as i32;
        hash ^= (value as u32) & 0xFF;
        hash = hash.wrapping_mul(16777619);
        hash ^= ((value >> 8) as u32) & 0xFF;
        hash = hash.wrapping_mul(16777619);
        pointer = pointer.add(1);
        guard += 1;
        if value == REFRESH_EOL_VALUE || guard > 512 {
            break;
        }
    }
    hash as i64
}

unsafe fn snapshot_of(building: *const BuildingTypeClass) -> [i64; SNAPSHOT_LEN] {
    let b = &*building;
    let mut out = [0i64; SNAPSHOT_LEN];
    out[0] = b.RTTI as i64;
    out[1] = b.ID as i64;
    out[2] = b.FullName as i64;
    out[3] = b.IsCrushable as i64;
    out[4] = b.IsStealthy as i64;
    out[5] = b.IsSelectable as i64;
    out[6] = b.IsLegalTarget as i64;
    out[7] = b.IsInsignificant as i64;
    out[8] = b.IsImmune as i64;
    out[9] = b.IsSentient as i64;
    out[10] = b.IsFootprint as i64;
    out[11] = b.Armor as i64;
    out[12] = b.MaxStrength as i64;
    out[13] = b.ImageData as usize as i64;
    out[14] = b.DimensionData as usize as i64;
    out[15] = b.RadarIcon as usize as i64;
    out[16] = b.Remap as i64;
    out[17] = b.IsDoubleOwned as i64;
    out[18] = b.IsInvisible as i64;
    out[19] = b.IsLeader as i64;
    out[20] = b.IsScanner as i64;
    out[21] = b.IsNominal as i64;
    out[22] = b.IsTheater as i64;
    out[23] = b.IsTurretEquipped as i64;
    out[24] = b.IsRepairable as i64;
    out[25] = b.IsCrew as i64;
    out[26] = b.IsRemappable as i64;
    out[27] = b.IsCloakable as i64;
    out[28] = b.IsSelfHealing as i64;
    out[29] = b.IsExploding as i64;
    out[30] = b.MZone as i64;
    out[31] = b.ThreatRange as i64;
    out[32] = b.MaxPassengers as i64;
    out[33] = b.SightRange as i64;
    out[34] = b.Cost as i64;
    out[35] = b.Level as i64;
    out[36] = b.Prerequisite as i64;
    out[37] = b.Risk as i64;
    out[38] = b.Reward as i64;
    out[39] = b.MaxSpeed as i64;
    out[40] = b.Speed as i64;
    out[41] = b.MaxAmmo as i64;
    out[42] = b.Ownable as i64;
    out[43] = b.CameoData as usize as i64;
    out[44] = b.Rotation as i64;
    out[45] = b.ROT as i64;
    out[46] = b.PrimaryWeapon as usize as i64;
    out[47] = b.SecondaryWeapon as usize as i64;
    out[48] = b.HorizontalOffset as i64;
    out[49] = b.VerticalOffset as i64;
    out[50] = b.PrimaryOffset as i64;
    out[51] = b.PrimaryLateral as i64;
    out[52] = b.SecondaryOffset as i64;
    out[53] = b.SecondaryLateral as i64;
    out[54] = b.Points as i64;
    out[55] = b.IsBase as i64;
    out[56] = b.IsFake as i64;
    out[57] = b.IsBibbed as i64;
    out[58] = b.IsWall as i64;
    out[59] = b.IsSimpleDamage as i64;
    out[60] = b.IsCaptureable as i64;
    out[61] = b.IsRegulated as i64;
    out[62] = b.IsPowered as i64;
    out[63] = b.IsUnsellable as i64;
    out[64] = b.FoundationFace as i64;
    out[65] = b.Adjacent as i64;
    out[66] = b.ToBuild as i64;
    out[67] = b.ExitCoordinate as i64;
    out[68] = if b.ExitList.is_null() {
        0
    } else {
        *b.ExitList as i64
    };
    out[69] = b.Type as i64;
    out[70] = b.StartFace as i64;
    out[71] = b.Capacity as i64;
    out[72] = b.Power as i64;
    out[73] = b.Drain as i64;
    out[74] = b.Size as i64;
    for index in 0..6 {
        out[75 + index * 3] = b.Anims[index].Start as i64;
        out[76 + index * 3] = b.Anims[index].Count as i64;
        out[77 + index * 3] = b.Anims[index].Rate as i64;
    }
    out[93] = list_hash(b.OccupyList);
    out[94] = list_hash(b.OverlapList);
    out[95] = b.BuildupData as usize as i64;
    out
}

/// `BuildingTypeClass::As_Reference` (`BDATA.CPP:3422-3425`): the heap entry
/// for `type_`.
///
/// # Safety
/// `type_` must be a valid `StructType` index and [`init_heap`] must have run.
pub unsafe fn as_reference(type_: StructType) -> *mut BuildingTypeClass {
    BuildingTypeClass::As_Reference(type_)
}

/// `BuildingTypes.Set_Heap(STRUCT_COUNT)` + `BuildingTypeClass::Init_Heap`
/// (`INIT.CPP:252`, `BDATA.CPP:2931-3020`): copy the 84 live records onto the
/// bounded heap in enumerator order.
pub fn init_heap() {
    unsafe {
        TFixedIHeapClass::Set_Heap(BuildingTypes_32_get_mut(), StructType_STRUCT_COUNT as i32);
        BuildingTypeClass::Init_Heap();
    }
}

/// The heap's live entry count.
pub fn heap_count() -> i32 {
    unsafe { TFixedIHeapClass::Count(BuildingTypes_32_get()) }
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `type_` must be a valid `StructType` index and [`init_heap`] must have run.
pub unsafe fn snapshot(type_: StructType) -> [i64; SNAPSHOT_LEN] {
    snapshot_of(as_reference(type_))
}

/// `IniName`: the shipped text name (`TYPE.H:50-110`).
///
/// # Safety
/// `type_` must be a valid `StructType` index and [`init_heap`] must have run.
pub unsafe fn name(type_: StructType) -> *const c_char {
    (*as_reference(type_)).IniName.as_ptr()
}

/// `BuildingTypeClass::One_Time` (`BDATA.CPP:3049-3170`).
pub fn one_time() {
    unsafe { BuildingTypeClass::One_Time() }
}

/// `BuildingTypeClass::Init` (`BDATA.CPP:3348-3395`).
pub fn init_theater(theater: TheaterType) {
    unsafe { BuildingTypeClass::Init(theater) }
}

/// `BuildingTypeClass::From_Name` (`BDATA.CPP:3173-3185`).
///
/// # Safety
/// `name` must be a valid C string.
pub unsafe fn from_name(name: *const c_char) -> StructType {
    BuildingTypeClass::From_Name(name)
}

/// `BuildingTypeClass::Width` (`BDATA.CPP:3528-3557`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn width(type_: StructType) -> i32 {
    BuildingTypeClass::Width(as_reference(type_))
}

/// `BuildingTypeClass::Height` (`BDATA.CPP:3559-3593`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn height(type_: StructType, bib: bool) -> i32 {
    BuildingTypeClass::Height(as_reference(type_), bib)
}

/// `BuildingTypeClass::Dimensions` (`BDATA.CPP:3397-3420`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn dimensions(type_: StructType) -> (i32, i32) {
    let mut width: i32 = 0;
    let mut height: i32 = 0;
    BuildingTypeClass::Dimensions(as_reference(type_), &raw mut width, &raw mut height);
    (width, height)
}

/// The hash of `Occupy_List` (`BDATA.CPP:3446-3501`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn occupy_hash(type_: StructType, placement: bool) -> u32 {
    list_hash(BuildingTypeClass::Occupy_List(
        as_reference(type_),
        placement,
    )) as u32
}

/// The hash of `Overlap_List` (`BDATA.CPP:3503-3526`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn overlap_hash(type_: StructType) -> u32 {
    list_hash(BuildingTypeClass::Overlap_List(as_reference(type_))) as u32
}

/// `BuildingTypeClass::Bib_And_Offset` (`BDATA.CPP:3595-3643`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn bib_and_offset(type_: StructType, cell: i16) -> (bool, SmudgeType, i16) {
    let mut bib: SmudgeType = SmudgeType_SMUDGE_NONE;
    let mut out_cell: i16 = cell;
    let ok =
        BuildingTypeClass::Bib_And_Offset(as_reference(type_), &raw mut bib, &raw mut out_cell);
    (ok, bib, out_cell)
}

/// `BuildingTypeClass::Max_Pips` (`BDATA.CPP:3645-3668`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn max_pips(type_: StructType) -> i32 {
    BuildingTypeClass::Max_Pips(as_reference(type_))
}

/// `BuildingTypeClass::Raw_Cost` (`BDATA.CPP:3670-3696`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn raw_cost(type_: StructType) -> i32 {
    BuildingTypeClass::Raw_Cost(as_reference(type_))
}

/// `BuildingTypeClass::Cost_Of` (`BDATA.CPP:3698-3723`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn cost_of(type_: StructType) -> i32 {
    BuildingTypeClass::Cost_Of(as_reference(type_))
}

/// `BuildingTypeClass::Flush_For_Placement` (`BDATA.CPP:3725-3763`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn flush_for_placement(type_: StructType, cell: i16) -> bool {
    BuildingTypeClass::Flush_For_Placement(as_reference(type_), cell, CNC_DefaultHouse_26_get_mut())
}

/// `BuildingTypeClass::Read_INI` over a copy of the heap entry
/// (`BDATA.CPP:3765-3802`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn read_ini_snapshot(type_: StructType) -> [i64; SNAPSHOT_LEN] {
    let mut copy = *as_reference(type_);
    let mut ini: CCINIClass = std::mem::zeroed();
    BuildingTypeClass::Read_INI(&raw mut copy, &raw mut ini);
    snapshot_of(&raw const copy)
}

/// `BuildingTypeClass::Coord_Fixup` (`BDATA.CPP:3804-3824`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn coord_fixup(type_: StructType, coord: u32) -> u32 {
    BuildingTypeClass::Coord_Fixup(as_reference(type_), coord)
}

/// `BuildingTypeClass::Full_Name` (`BDATA.CPP:3826-3848`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn full_name(type_: StructType) -> i32 {
    BuildingTypeClass::Full_Name(as_reference(type_))
}

/// `BuildingTypeClass::Create_And_Place` (`BDATA.CPP:3262-3290`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn create_and_place(type_: StructType, cell: i16, house: HousesType) -> bool {
    BuildingTypeClass::Create_And_Place(as_reference(type_), cell, house)
}

/// `BuildingTypeClass::Create_One_Of` (`BDATA.CPP:3292-3322`).
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn create_one_of(type_: StructType) -> usize {
    BuildingTypeClass::Create_One_Of(as_reference(type_), CNC_DefaultHouse_26_get_mut()) as usize
}

/// The stub's construction/placement record.
pub fn record() -> *const CNC_BDataRecord {
    unsafe { CNC_BData_Record_27_get() }
}

/// Clear the stub's construction/placement record.
pub fn reset_record() {
    unsafe {
        let record = CNC_BData_Record_27_get_mut();
        *record = std::mem::zeroed();
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/bdata_diff.cpp`.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_bdata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_bdata_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_bdata_size() -> usize {
    std::mem::size_of::<BuildingTypeClass>()
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_name(type_: StructType) -> *const c_char {
    name(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_snapshot(
    type_: StructType,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(type_);
    std::ptr::copy_nonoverlapping(values.as_ptr(), out, SNAPSHOT_LEN);
    SNAPSHOT_LEN
}

#[no_mangle]
pub extern "C" fn cnc_bdata_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_bdata_init_theater(theater: TheaterType) {
    init_theater(theater)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_from_name(name: *const c_char) -> StructType {
    from_name(name)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_width(type_: StructType) -> i32 {
    width(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_height(type_: StructType, bib: bool) -> i32 {
    height(type_, bib)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_dimensions(
    type_: StructType,
    out_width: *mut i32,
    out_height: *mut i32,
) {
    let (width, height) = dimensions(type_);
    *out_width = width;
    *out_height = height;
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_occupy_hash(type_: StructType, placement: bool) -> u32 {
    occupy_hash(type_, placement)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_overlap_hash(type_: StructType) -> u32 {
    overlap_hash(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_bib(
    type_: StructType,
    cell: i16,
    out_bib: *mut SmudgeType,
    out_cell: *mut i16,
) -> bool {
    let (ok, bib, out) = bib_and_offset(type_, cell);
    *out_bib = bib;
    *out_cell = out;
    ok
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_max_pips(type_: StructType) -> i32 {
    max_pips(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_raw_cost(type_: StructType) -> i32 {
    raw_cost(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_cost_of(type_: StructType) -> i32 {
    cost_of(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_flush(type_: StructType, cell: i16) -> bool {
    flush_for_placement(type_, cell)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_read_ini_snapshot(
    type_: StructType,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = read_ini_snapshot(type_);
    std::ptr::copy_nonoverlapping(values.as_ptr(), out, SNAPSHOT_LEN);
    SNAPSHOT_LEN
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_coord_fixup(type_: StructType, coord: u32) -> u32 {
    coord_fixup(type_, coord)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_full_name(type_: StructType) -> i32 {
    full_name(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_create_and_place(
    type_: StructType,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(type_, cell, house)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_create_one_of(type_: StructType) -> usize {
    create_one_of(type_)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_record() -> *const CNC_BDataRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_bdata_reset_record() {
    reset_record()
}
