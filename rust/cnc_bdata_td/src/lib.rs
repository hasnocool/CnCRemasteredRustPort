//! `BuildingTypeClass` from `TIBERIANDAWN/BDATA.CPP` / `TYPE.H` (Tiberian
//! Dawn).
//!
//! The building-type table: 65 live static records, the 65-entry `Pointers`
//! array, the forty-eight-argument constructor, `One_Time`, `From_Name`,
//! `Create_And_Place`, `Create_One_Of`, `Legal_Placement`,
//! `Who_Can_Build_Me`, `Init`, `Dimensions`, `As_Reference`, `Occupy_List`,
//! `Overlap_List`, `Width`/`Height`, `Repair_Cost`/`Repair_Step`,
//! `Bib_And_Offset`, `Max_Pips`, `Full_Name`, `Raw_Cost` and `Cost_Of`.
//! The closure is flattened in `cpp/extracted/bdata_td/bdatastub.h` -- the
//! `AbstractTypeClass` / `ObjectTypeClass` / `TechnoTypeClass` bases, the
//! enumerations, the theater suffix table, the name-token
//! `MixFileClass::Retrieve`, the harvester/Orca costs, the bib smudge, the
//! `BuildingClass`/`HouseClass`/`Buildings` recorder, `Map`/`Special`,
//! `Scenario`/`Debug_Map`, `Cell_Coord`, `Bound`, `Fixed_To_Cardinal`,
//! `_makepath` and `stricmp`. See `tools/prepare_bdata_td.py` for the pinned
//! values.
//!
//! The translation is `src/generated.rs`; `generated/bdata_td.raw.rs` is the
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
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::c_char;

/// The number of `i64`s in [`snapshot`]: `Name`, the flattened
/// `ObjectTypeClass` / `TechnoTypeClass` fields, then the derived
/// `BuildingTypeClass` fields (`TYPE.H:587-856`), the six
/// `AnimControlType` triples, and the occupy/overlap list hashes plus the
/// buildup token. `IniName` is read through [`name`].
pub const SNAPSHOT_LEN: usize = 75;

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
    out[0] = b.Name as i64;
    out[1] = b.IsCrushable as i64;
    out[2] = b.IsStealthy as i64;
    out[3] = b.IsSelectable as i64;
    out[4] = b.IsLegalTarget as i64;
    out[5] = b.IsInsignificant as i64;
    out[6] = b.IsImmune as i64;
    out[7] = b.IsFlammable as i64;
    out[8] = b.IsSentient as i64;
    out[9] = b.Armor as i64;
    out[10] = b.MaxStrength as i64;
    out[11] = b.ImageData as usize as i64;
    out[12] = b.RadarIcon as usize as i64;
    out[13] = b.IsLeader as i64;
    out[14] = b.IsScanner as i64;
    out[15] = b.IsNominal as i64;
    out[16] = b.IsTheater as i64;
    out[17] = b.IsTurretEquipped as i64;
    out[18] = b.IsTwoShooter as i64;
    out[19] = b.IsRepairable as i64;
    out[20] = b.IsBuildable as i64;
    out[21] = b.IsCrew as i64;
    out[22] = b.IsTransporter as i64;
    out[23] = b.SightRange as i64;
    out[24] = b.Cost as i64;
    out[25] = b.Scenario as i64;
    out[26] = b.Level as i64;
    out[27] = b.Pre as i64;
    out[28] = b.Risk as i64;
    out[29] = b.Reward as i64;
    out[30] = b.MaxSpeed as i64;
    out[31] = b.MaxAmmo as i64;
    out[32] = b.Ownable as i64;
    out[33] = b.CameoData as usize as i64;
    out[34] = b.Primary as i64;
    out[35] = b.Secondary as i64;
    out[36] = b.IsBibbed as i64;
    out[37] = b.IsWall as i64;
    out[38] = b.IsFactory as i64;
    out[39] = b.IsSimpleDamage as i64;
    out[40] = b.IsSturdy as i64;
    out[41] = b.IsCaptureable as i64;
    out[42] = b.IsRegulated as i64;
    out[43] = b.IsUnsellable as i64;
    out[44] = b.ToBuild as i64;
    out[45] = b.ExitPoint as i64;
    out[46] = if b.ExitList.is_null() {
        0
    } else {
        *b.ExitList as i64
    };
    out[47] = b.Type as i64;
    out[48] = b.CanEnter as i64;
    out[49] = b.StartFace as i64;
    out[50] = b.Capacity as i64;
    out[51] = b.Power as i64;
    out[52] = b.Drain as i64;
    out[53] = b.Size as i64;
    for index in 0..6 {
        out[54 + index * 3] = b.Anims[index].Start as i64;
        out[55 + index * 3] = b.Anims[index].Count as i64;
        out[56 + index * 3] = b.Anims[index].Rate as i64;
    }
    out[72] = list_hash(BuildingTypeClass::Occupy_List(building, false));
    out[73] = list_hash(BuildingTypeClass::Overlap_List(building));
    out[74] = BuildingTypeClass::Get_Buildup_Data(building) as usize as i64;
    out
}

/// Force the translated statics (the 65 table entries and `Pointers`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `BuildingTypeClass::As_Reference`: the table entry for `type_`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn as_reference(type_: StructType) -> *const BuildingTypeClass {
    BuildingTypeClass::As_Reference(type_)
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn snapshot(type_: StructType) -> [i64; SNAPSHOT_LEN] {
    snapshot_of(as_reference(type_))
}

/// `IniName`: the shipped text name.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn name(type_: StructType) -> *const c_char {
    (*as_reference(type_)).IniName.as_ptr()
}

/// `BuildingTypeClass::One_Time`.
pub fn one_time() {
    unsafe { BuildingTypeClass::One_Time() }
}

/// `BuildingTypeClass::Init`.
pub fn init_theater(theater: TheaterType) {
    unsafe { BuildingTypeClass::Init(theater) }
}

/// `BuildingTypeClass::From_Name`.
///
/// # Safety
/// `name` must be a valid C string.
pub unsafe fn from_name(name: *const c_char) -> StructType {
    BuildingTypeClass::From_Name(name)
}

/// `BuildingTypeClass::Width`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn width(type_: StructType) -> i32 {
    BuildingTypeClass::Width(as_reference(type_))
}

/// `BuildingTypeClass::Height`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn height(type_: StructType) -> i32 {
    BuildingTypeClass::Height(as_reference(type_))
}

/// `BuildingTypeClass::Dimensions`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn dimensions(type_: StructType) -> (i32, i32) {
    let mut width = 0i32;
    let mut height = 0i32;
    BuildingTypeClass::Dimensions(as_reference(type_), &raw mut width, &raw mut height);
    (width, height)
}

/// `BuildingTypeClass::Repair_Cost`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn repair_cost(type_: StructType) -> i32 {
    BuildingTypeClass::Repair_Cost(as_reference(type_))
}

/// `BuildingTypeClass::Repair_Step`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn repair_step(type_: StructType) -> i32 {
    BuildingTypeClass::Repair_Step(as_reference(type_))
}

/// The hash of `Occupy_List`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn occupy_hash(type_: StructType, placement: bool) -> u32 {
    list_hash(BuildingTypeClass::Occupy_List(
        as_reference(type_),
        placement,
    )) as u32
}

/// The hash of `Overlap_List`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn overlap_hash(type_: StructType) -> u32 {
    list_hash(BuildingTypeClass::Overlap_List(as_reference(type_))) as u32
}

/// `BuildingTypeClass::Bib_And_Offset`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn bib_and_offset(type_: StructType) -> (bool, SmudgeType, i16) {
    let mut bib: SmudgeType = SmudgeType_SMUDGE_NONE;
    let mut cell: i16 = 0;
    let ok = BuildingTypeClass::Bib_And_Offset(as_reference(type_), &raw mut bib, &raw mut cell);
    (ok, bib, cell)
}

/// `BuildingTypeClass::Max_Pips`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn max_pips(type_: StructType) -> i32 {
    BuildingTypeClass::Max_Pips(as_reference(type_))
}

/// `BuildingTypeClass::Raw_Cost`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn raw_cost(type_: StructType) -> i32 {
    BuildingTypeClass::Raw_Cost(as_reference(type_))
}

/// `BuildingTypeClass::Cost_Of`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn cost_of(type_: StructType) -> i32 {
    BuildingTypeClass::Cost_Of(as_reference(type_))
}

/// `BuildingTypeClass::Full_Name`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn full_name(type_: StructType) -> i32 {
    BuildingTypeClass::Full_Name(as_reference(type_))
}

/// `BuildingTypeClass::Coord_Fixup`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn coord_fixup(type_: StructType, coord: u32) -> u32 {
    BuildingTypeClass::Coord_Fixup(as_reference(type_), coord)
}

/// `BuildingTypeClass::Legal_Placement`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn legal_placement(type_: StructType, pos: i16) -> i32 {
    BuildingTypeClass::Legal_Placement(as_reference(type_), pos)
}

/// Clear the `Buildings` heap and add one Const building, as the shipped
/// `Who_Can_Build_Me` scan expects.
pub fn setup_who_can_build() {
    unsafe {
        BuildingHeap::Clear(Buildings_12_get_mut());
        BuildingHeap::Add(Buildings_12_get_mut());
    }
}

/// `BuildingTypeClass::Who_Can_Build_Me`: whether a live building qualifies.
///
/// # Safety
/// `type_` must be a valid `StructType` index and [`setup_who_can_build`]
/// must have run.
pub unsafe fn who_can_build_me(
    type_: StructType,
    intheory: bool,
    legal: bool,
    house: HousesType,
) -> bool {
    !BuildingTypeClass::Who_Can_Build_Me(as_reference(type_), intheory, legal, house).is_null()
}

/// `BuildingTypeClass::Create_And_Place`.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn create_and_place(type_: StructType, cell: i16, house: HousesType) -> bool {
    BuildingTypeClass::Create_And_Place(as_reference(type_), cell, house)
}

/// `BuildingTypeClass::Create_One_Of` over a null house.
///
/// # Safety
/// `type_` must be a valid `StructType` index.
pub unsafe fn create_one_of(type_: StructType) -> usize {
    BuildingTypeClass::Create_One_Of(as_reference(type_), std::ptr::null_mut()) as usize
}

/// The stub recorder: number of constructions.
pub fn create_calls() -> i32 {
    unsafe { *BdataCreateCalls_17_get() }
}

/// Recorded construction `index` type, or 0.
pub fn create_type(index: usize) -> i32 {
    unsafe { BdataCreateType_18_get()[index] }
}

/// Recorded construction `index` house, or 0.
pub fn create_house(index: usize) -> i32 {
    unsafe { BdataCreateHouse_19_get()[index] }
}

/// The stub recorder: number of unlimbo calls.
pub fn unlimbo_calls() -> i32 {
    unsafe { *BdataUnlimboCalls_20_get() }
}

/// Recorded unlimbo `index` type, or 0.
pub fn unlimbo_type(index: usize) -> i32 {
    unsafe { BdataUnlimboType_21_get()[index] }
}

/// Recorded unlimbo `index` coordinate, or 0.
pub fn unlimbo_coord(index: usize) -> u32 {
    unsafe { BdataUnlimboCoord_22_get()[index] }
}

/// Recorded unlimbo `index` direction, or 0.
pub fn unlimbo_dir(index: usize) -> i32 {
    unsafe { BdataUnlimboDir_23_get()[index] }
}

/// Clear the stub recorder.
pub fn reset_record() {
    unsafe {
        *BdataCreateCalls_17_get_mut() = 0;
        *BdataCreateType_18_get_mut() = [0; 32];
        *BdataCreateHouse_19_get_mut() = [0; 32];
        *BdataUnlimboCalls_20_get_mut() = 0;
        *BdataUnlimboType_21_get_mut() = [0; 32];
        *BdataUnlimboCoord_22_get_mut() = [0; 32];
        *BdataUnlimboDir_23_get_mut() = [0; 32];
    }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/bdata_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_bdata_td_size() -> usize {
    std::mem::size_of::<BuildingTypeClass>()
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_name(type_: StructType) -> *const c_char {
    name(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index and `out` hold
/// `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_snapshot(
    type_: StructType,
    out: *mut i64,
    length: usize,
) -> usize {
    if length < SNAPSHOT_LEN {
        return 0;
    }
    let snap = snapshot(type_);
    for (index, value) in snap.iter().enumerate() {
        *out.add(index) = *value;
    }
    SNAPSHOT_LEN
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_init_theater(theater: TheaterType) {
    init_theater(theater)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_from_name(name: *const c_char) -> StructType {
    from_name(name)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_width(type_: StructType) -> i32 {
    width(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_height(type_: StructType) -> i32 {
    height(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_dimensions(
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
pub unsafe extern "C" fn cnc_bdata_td_repair_cost(type_: StructType) -> i32 {
    repair_cost(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_repair_step(type_: StructType) -> i32 {
    repair_step(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_occupy_hash(type_: StructType, placement: bool) -> u32 {
    occupy_hash(type_, placement)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_overlap_hash(type_: StructType) -> u32 {
    overlap_hash(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_bib(
    type_: StructType,
    out_bib: *mut SmudgeType,
    out_cell: *mut i16,
) -> bool {
    let (ok, bib, cell) = bib_and_offset(type_);
    *out_bib = bib;
    *out_cell = cell;
    ok
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_max_pips(type_: StructType) -> i32 {
    max_pips(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_raw_cost(type_: StructType) -> i32 {
    raw_cost(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_cost_of(type_: StructType) -> i32 {
    cost_of(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_full_name(type_: StructType) -> i32 {
    full_name(type_)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_coord_fixup(type_: StructType, coord: u32) -> u32 {
    coord_fixup(type_, coord)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_legal_placement(type_: StructType, pos: i16) -> i32 {
    legal_placement(type_, pos)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_setup_who() {
    setup_who_can_build()
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_who_can_build(
    type_: StructType,
    intheory: bool,
    legal: bool,
    house: HousesType,
) -> bool {
    who_can_build_me(type_, intheory, legal, house)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_create_and_place(
    type_: StructType,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(type_, cell, house)
}

/// # Safety
/// `type_` must be a valid `StructType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bdata_td_create_one_of(type_: StructType) -> usize {
    create_one_of(type_)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_create_type(index: usize) -> i32 {
    create_type(index)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_create_house(index: usize) -> i32 {
    create_house(index)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_unlimbo_calls() -> i32 {
    unlimbo_calls()
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_unlimbo_type(index: usize) -> i32 {
    unlimbo_type(index)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_unlimbo_coord(index: usize) -> u32 {
    unlimbo_coord(index)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_unlimbo_dir(index: usize) -> i32 {
    unlimbo_dir(index)
}

#[no_mangle]
pub extern "C" fn cnc_bdata_td_reset_record() {
    reset_record()
}
