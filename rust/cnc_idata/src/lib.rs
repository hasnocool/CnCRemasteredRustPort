//! `InfantryTypeClass` from `REDALERT/IDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The infantry-type table: twenty-four static records, the eighteen-argument
//! constructor, the fixed heap `Init_Heap` copies them onto, the heap
//! `operator new`/`delete`, `Create_One_Of`, `Create_And_Place`,
//! `Occupy_List`, `From_Name`, `One_Time`, `Full_Name`, `As_Reference`,
//! `Read_INI` and `Dimensions`. The closure is flattened in
//! `cpp/extracted/idata/idatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` / `TechnoTypeClass` bases, the enumerations, the bounded
//! `TFixedIHeapClass<InfantryTypeClass>`, the name-token `MFCD::Retrieve`, the
//! recorder `InfantryClass`, the `HouseClass` chain, `CCINIClass`, `Map`,
//! `Cell_Coord`, `_makepath` and `stricmp`. See `tools/prepare_idata.py` for
//! the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/idata.raw.rs` is the raw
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

/// The number of `i64`s in [`snapshot`]: the flattened
/// `AbstractTypeClass` / `ObjectTypeClass` / `TechnoTypeClass` prefix
/// (`TYPE.H:44-620`), the derived fields (`TYPE.H:1113-1255`), the two
/// `DoInfoStruct` checksums and the override-remap table id. `IniName` and
/// `GraphicName` are carried by [`ini_name`] / [`graphic_name`].
pub const SNAPSHOT_LEN: usize = 70;

/// `DO_COUNT` (`DEFINES.H:2350-2380`).
pub const DO_COUNT: usize = 21;

/// Force the translated statics (`InfantryTypes` and the recorders).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `InfantryTypeClass::Init_Heap` (`IDATA.CPP:1173-1210`): copy the
/// twenty-four shipped records onto the fixed heap in enumerator order.
pub fn init_heap() {
    init();
    unsafe { generated::InfantryTypeClass::Init_Heap() }
}

/// `InfantryTypeClass::As_Reference` (`IDATA.CPP:1485-1488`).
///
/// # Safety
/// `type_` must be a valid `InfantryType` index and `Init_Heap` must have run.
pub unsafe fn as_reference(type_: InfantryType) -> *mut InfantryTypeClass {
    generated::InfantryTypeClass::As_Reference(type_)
}

/// `InfantryTypeClass::From_Name` (`IDATA.CPP:1371-1381`).
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn from_name(name: *const c_char) -> InfantryType {
    unsafe { generated::InfantryTypeClass::From_Name(name) }
}

/// `InfantryTypeClass::One_Time` (`IDATA.CPP:1399-1437`).
pub fn one_time() {
    init();
    unsafe { generated::InfantryTypeClass::One_Time() }
}

/// `InfantryTypeClass::Full_Name` (`IDATA.CPP:1461-1470`).
///
/// # Safety
/// `infantry` must be live.
pub unsafe fn full_name(infantry: *const InfantryTypeClass) -> i32 {
    generated::InfantryTypeClass::Full_Name(infantry)
}

/// `InfantryTypeClass::Read_INI` (`IDATA.CPP:1506-1518`).
///
/// # Safety
/// `infantry` must be live and `ini` point at a live `CCINIClass`.
pub unsafe fn read_ini(infantry: *mut InfantryTypeClass, ini: *mut CCINIClass) -> bool {
    generated::InfantryTypeClass::Read_INI(infantry, ini)
}

/// `InfantryTypeClass::Dimensions` (`IDATA.CPP:1521-1529`).
///
/// # Safety
/// `infantry` must be live.
pub unsafe fn dimensions(infantry: *const InfantryTypeClass, width: &mut i32, height: &mut i32) {
    generated::InfantryTypeClass::Dimensions(infantry, width, height)
}

/// `InfantryTypeClass::Occupy_List` (`IDATA.CPP:1285-1290`).
///
/// # Safety
/// `infantry` must be live.
pub unsafe fn occupy_list(infantry: *const InfantryTypeClass) -> *const i16 {
    generated::InfantryTypeClass::Occupy_List(infantry, false)
}

/// `InfantryTypeClass::Create_One_Of` (`IDATA.CPP:1228-1231`).
///
/// # Safety
/// `infantry` must be live and `house` point at the shipped `HouseClass`.
pub unsafe fn create_one_of(
    infantry: *const InfantryTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    generated::InfantryTypeClass::Create_One_Of(infantry, house.cast())
}

/// `InfantryTypeClass::Create_And_Place` (`IDATA.CPP:1252-1266`).
///
/// # Safety
/// `infantry` must be live.
pub unsafe fn create_and_place(
    infantry: *const InfantryTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    generated::InfantryTypeClass::Create_And_Place(infantry, cell, house)
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    type_: InfantryType,
    name: i32,
    ininame: *const c_char,
    verticaloffset: i32,
    primaryoffset: i32,
    is_female: bool,
    is_crawling: bool,
    is_civilian: bool,
    is_remap_override: bool,
    is_nominal: bool,
    is_theater: bool,
    pip: PipEnum,
    control: *const DoInfoStruct,
    virtual_control: *const DoInfoStruct,
    firelaunch: i32,
    pronelaunch: i32,
    override_remap: *const u8,
    horizontaloffset: i32,
) -> *mut InfantryTypeClass {
    let mut value: InfantryTypeClass = std::mem::zeroed();
    generated::InfantryTypeClass::construct(
        &raw mut value,
        type_,
        name,
        ininame,
        verticaloffset,
        primaryoffset,
        is_female,
        is_crawling,
        is_civilian,
        is_remap_override,
        is_nominal,
        is_theater,
        pip,
        control,
        virtual_control,
        firelaunch,
        pronelaunch,
        override_remap,
        horizontaloffset,
    );
    Box::into_raw(Box::new(value))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `infantry` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(infantry: *mut InfantryTypeClass) {
    if !infantry.is_null() {
        drop(Box::from_raw(infantry));
    }
}

/// A content checksum of a `DoInfoStruct` array, stable across the two
/// implementations because the pointers themselves are not comparable.
///
/// # Safety
/// `controls` must point at `DO_COUNT` entries.
pub unsafe fn controls_checksum(controls: *const DoInfoStruct) -> i64 {
    if controls.is_null() {
        return 0;
    }
    let mut sum: i64 = 0;
    for index in 0..DO_COUNT {
        let entry = &*controls.add(index);
        sum = sum
            .wrapping_mul(31)
            .wrapping_add(entry.Frame as i64)
            .wrapping_add((entry.Count as i64) * 1000)
            .wrapping_add((entry.Jump as i64) * 1000000);
    }
    sum
}

/// The override-remap table identity: 0 for null, 1..8 for `RemapCiv2`..`10`.
///
/// # Safety
/// `infantry` must be live.
pub unsafe fn override_remap_id(infantry: *const InfantryTypeClass) -> i32 {
    let pointer = (*infantry).OverrideRemap;
    if pointer.is_null() {
        return 0;
    }
    let tables: [&'static [u8; 256]; 8] = [
        generated::RemapCiv2_7_get(),
        generated::RemapCiv4_8_get(),
        generated::RemapCiv5_9_get(),
        generated::RemapCiv6_10_get(),
        generated::RemapCiv7_11_get(),
        generated::RemapCiv8_12_get(),
        generated::RemapCiv9_13_get(),
        generated::RemapCiv10_14_get(),
    ];
    for (index, table) in tables.iter().enumerate() {
        if pointer == table.as_ptr() {
            return index as i32 + 1;
        }
    }
    -1
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `infantry` must be a live object.
pub unsafe fn snapshot(infantry: *const InfantryTypeClass) -> [i64; SNAPSHOT_LEN] {
    let u = &*infantry;
    [
        u.RTTI as i64,
        u.ID as i64,
        u.FullName as i64,
        u.IsCrushable as i64,
        u.IsStealthy as i64,
        u.IsSelectable as i64,
        u.IsLegalTarget as i64,
        u.IsInsignificant as i64,
        u.IsImmune as i64,
        u.IsSentient as i64,
        u.IsFootprint as i64,
        u.Armor as i64,
        u.MaxStrength as i64,
        u.ImageData as usize as i64,
        u.DimensionData as usize as i64,
        u.RadarIcon as usize as i64,
        u.Remap as i64,
        u.IsDoubleOwned as i64,
        u.IsInvisible as i64,
        u.IsLeader as i64,
        u.IsScanner as i64,
        u.IsNominal as i64,
        u.IsTheater as i64,
        u.IsTurretEquipped as i64,
        u.IsRepairable as i64,
        u.IsCrew as i64,
        u.IsRemappable as i64,
        u.IsCloakable as i64,
        u.IsSelfHealing as i64,
        u.IsExploding as i64,
        u.MZone as i64,
        u.ThreatRange as i64,
        u.MaxPassengers as i64,
        u.SightRange as i64,
        u.Cost as i64,
        u.Level as i32 as i64,
        u.Prerequisite as i64,
        u.Risk as i64,
        u.Reward as i64,
        u.MaxSpeed as i64,
        u.Speed as i64,
        u.MaxAmmo as i64,
        u.Ownable as i64,
        u.CameoData as usize as i64,
        u.Rotation as i64,
        u.ROT as i64,
        u.PrimaryWeapon as usize as i64,
        u.SecondaryWeapon as usize as i64,
        u.HorizontalOffset as i64,
        u.VerticalOffset as i64,
        u.PrimaryOffset as i64,
        u.PrimaryLateral as i64,
        u.SecondaryOffset as i64,
        u.SecondaryLateral as i64,
        u.Points as i64,
        u.IsFemale as i64,
        u.IsCrawling as i64,
        u.IsCapture as i64,
        u.IsFraidyCat as i64,
        u.IsCivilian as i64,
        u.IsBomber as i64,
        u.IsDog as i64,
        u.IsRemapOverride as i64,
        u.Type as i64,
        u.Pip as i64,
        u.FireLaunch as i64,
        u.ProneLaunch as i64,
        controls_checksum(u.DoControls),
        controls_checksum(u.DoControlsVirtual),
        override_remap_id(infantry) as i64,
    ]
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `infantry` must be live.
pub unsafe fn ini_name(infantry: *const InfantryTypeClass) -> *const c_char {
    (*infantry).IniName.as_ptr()
}

/// The shipped `GraphicName` of a table entry.
///
/// # Safety
/// `infantry` must be live.
pub unsafe fn graphic_name(infantry: *const InfantryTypeClass) -> *const c_char {
    (*infantry).GraphicName.as_ptr()
}

/// The fixed heap's active count.
pub fn heap_count() -> i32 {
    unsafe { generated::TFixedIHeapClass::Count(generated::InfantryTypes_19_get()) }
}

// ---------------------------------------------------------------------------
// The creation / limbo / INI recorders (`idatastub.cpp` on the C++ side).
// ---------------------------------------------------------------------------

pub fn reset_create() {
    unsafe {
        *generated::IdataCreateCalls_20_get_mut() = 0;
        *generated::IdataUnlimboCalls_23_get_mut() = 0;
        for index in 0..32 {
            generated::IdataCreateType_21_get_mut()[index] = 0;
            generated::IdataCreateHouse_22_get_mut()[index] = 0;
            generated::IdataUnlimboType_24_get_mut()[index] = 0;
            generated::IdataUnlimboCoord_25_get_mut()[index] = 0;
            generated::IdataUnlimboDir_26_get_mut()[index] = 0;
        }
    }
}

pub fn create_calls() -> i32 {
    unsafe { *generated::IdataCreateCalls_20_get_mut() }
}

pub fn create_record(index: usize) -> (i32, i32) {
    unsafe {
        (
            generated::IdataCreateType_21_get_mut()[index],
            generated::IdataCreateHouse_22_get_mut()[index],
        )
    }
}

pub fn unlimbo_calls() -> i32 {
    unsafe { *generated::IdataUnlimboCalls_23_get_mut() }
}

pub fn unlimbo_record(index: usize) -> (i32, u32, i32) {
    unsafe {
        (
            generated::IdataUnlimboType_24_get_mut()[index],
            generated::IdataUnlimboCoord_25_get_mut()[index],
            generated::IdataUnlimboDir_26_get_mut()[index],
        )
    }
}

pub fn reset_ini() {
    unsafe { *generated::IdataIniCalls_28_get_mut() = 0 }
}

pub fn ini_calls() -> i32 {
    unsafe { *generated::IdataIniCalls_28_get_mut() }
}

pub fn ini_section(index: usize) -> String {
    unsafe {
        let bytes = &generated::IdataIniSection_29_get_mut()[index];
        let length = bytes.iter().position(|&c| c == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(
            &bytes[..length]
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>(),
        )
        .into_owned()
    }
}

pub fn ini_entry(index: usize) -> String {
    unsafe {
        let bytes = &generated::IdataIniEntry_30_get_mut()[index];
        let length = bytes.iter().position(|&c| c == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(
            &bytes[..length]
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>(),
        )
        .into_owned()
    }
}

pub fn ini_default(index: usize) -> i32 {
    unsafe { generated::IdataIniDefault_31_get_mut()[index] }
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/idata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `InfantryType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_as_reference(type_: InfantryType) -> *mut InfantryTypeClass {
    as_reference(type_)
}

/// # Safety
/// `name` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_from_name(name: *const c_char) -> InfantryType {
    from_name(name)
}

/// # Safety
/// `infantry` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_snapshot(
    infantry: *const InfantryTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(infantry);
    for (index, value) in values.iter().enumerate() {
        *out.add(index) = *value;
    }
    SNAPSHOT_LEN
}

#[no_mangle]
pub extern "C" fn cnc_idata_init() {
    init()
}

#[no_mangle]
pub extern "C" fn cnc_idata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_idata_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_idata_one_time() {
    one_time()
}

/// # Safety
/// `infantry` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_full_name(infantry: *const InfantryTypeClass) -> i32 {
    full_name(infantry)
}

/// # Safety
/// `infantry` must be live and `ini` point at a live `CCINIClass`.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_read_ini(
    infantry: *mut InfantryTypeClass,
    ini: *mut CCINIClass,
) -> bool {
    read_ini(infantry, ini)
}

/// # Safety
/// `infantry` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_dimensions(
    infantry: *const InfantryTypeClass,
    width: *mut i32,
    height: *mut i32,
) {
    dimensions(infantry, &mut *width, &mut *height)
}

/// # Safety
/// `infantry` must be live and `out` hold at least 4 i32s.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_occupy_list(
    infantry: *const InfantryTypeClass,
    out: *mut i32,
    length: usize,
) -> usize {
    let list = occupy_list(infantry);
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

/// # Safety
/// `infantry` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_create_and_place(
    infantry: *const InfantryTypeClass,
    cell: i16,
    house: HousesType,
) -> bool {
    create_and_place(infantry, cell, house)
}

/// # Safety
/// `infantry` must be live and `house` point at the shipped `HouseClass`.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_create_one_of(
    infantry: *const InfantryTypeClass,
    house: *mut c_void,
) -> *mut ObjectClass {
    create_one_of(infantry, house)
}

#[no_mangle]
pub extern "C" fn cnc_idata_reset_create() {
    reset_create()
}

#[no_mangle]
pub extern "C" fn cnc_idata_create_calls() -> i32 {
    create_calls()
}

#[no_mangle]
pub extern "C" fn cnc_idata_create_field(index: i32, field: i32) -> i32 {
    let record = create_record(index as usize);
    match field {
        0 => record.0,
        _ => record.1,
    }
}

#[no_mangle]
pub extern "C" fn cnc_idata_unlimbo_calls() -> i32 {
    unlimbo_calls()
}

#[no_mangle]
pub extern "C" fn cnc_idata_unlimbo_field(index: i32, field: i32) -> i64 {
    let record = unlimbo_record(index as usize);
    match field {
        0 => record.0 as i64,
        1 => record.1 as i64,
        _ => record.2 as i64,
    }
}

#[no_mangle]
pub extern "C" fn cnc_idata_reset_ini() {
    reset_ini()
}

#[no_mangle]
pub extern "C" fn cnc_idata_ini_calls() -> i32 {
    ini_calls()
}

#[no_mangle]
pub extern "C" fn cnc_idata_ini_section(index: i32) -> *const c_char {
    unsafe { generated::IdataIniSection_29_get_mut()[index as usize].as_ptr() }
}

#[no_mangle]
pub extern "C" fn cnc_idata_ini_entry(index: i32) -> *const c_char {
    unsafe { generated::IdataIniEntry_30_get_mut()[index as usize].as_ptr() }
}

#[no_mangle]
pub extern "C" fn cnc_idata_ini_default(index: i32) -> i32 {
    ini_default(index as usize)
}

/// # Safety
/// `infantry` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_ini_name(infantry: *const InfantryTypeClass) -> *const c_char {
    ini_name(infantry)
}

/// # Safety
/// `infantry` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_graphic_name(
    infantry: *const InfantryTypeClass,
) -> *const c_char {
    graphic_name(infantry)
}

/// # Safety
/// `ininame` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_construct(
    type_: InfantryType,
    name: i32,
    ininame: *const c_char,
    verticaloffset: i32,
    primaryoffset: i32,
    is_female: bool,
    is_crawling: bool,
    is_civilian: bool,
    is_remap_override: bool,
    is_nominal: bool,
    is_theater: bool,
    pip: PipEnum,
    control: *const DoInfoStruct,
    virtual_control: *const DoInfoStruct,
    firelaunch: i32,
    pronelaunch: i32,
    override_remap: *const u8,
    horizontaloffset: i32,
) -> *mut InfantryTypeClass {
    construct_fresh(
        type_,
        name,
        ininame,
        verticaloffset,
        primaryoffset,
        is_female,
        is_crawling,
        is_civilian,
        is_remap_override,
        is_nominal,
        is_theater,
        pip,
        control,
        virtual_control,
        firelaunch,
        pronelaunch,
        override_remap,
        horizontaloffset,
    )
}

/// # Safety
/// `infantry` must come from `cnc_idata_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_idata_destroy(infantry: *mut InfantryTypeClass) {
    destroy(infantry)
}

#[no_mangle]
pub extern "C" fn cnc_idata_size() -> usize {
    std::mem::size_of::<InfantryTypeClass>()
}
