//! `BulletTypeClass` from `REDALERT/BBDATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The bullet-type table: the constructor, the two heap operators,
//! `Init_Heap`, `One_Time`, `As_Reference` and `Read_INI`. The closure is
//! flattened in `cpp/extracted/bbdata/bbdatastub.h` -- the `ObjectTypeClass`
//! base, `RTTIType`/`BulletType`/`ArmorType`, the bounded
//! `TFixedIHeapClass<BulletTypeClass>`, the four `CCINIClass` readers
//! `Read_INI` reaches, and the name-token `MFCD::Retrieve`. See
//! `tools/prepare_bbdata.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/bbdata.raw.rs` is the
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

/// The number of `i64`s in [`snapshot`].
pub const SNAPSHOT_LEN: usize = 36;

/// Force the translated global (`BulletTypes`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `BulletTypeClass::Init_Heap`: construct the eighteen shipped types in
/// enumerator order, each off the special heap (`BBDATA.CPP:150-190`).
pub fn init_heap() {
    init();
    unsafe { generated::BulletTypeClass::Init_Heap() }
}

/// `new BulletTypeClass(name)`: `operator new` off the bullet heap, then the
/// shipped constructor (`BBDATA.CPP:60-200`).
///
/// # Safety
/// `name` must be a valid C string that outlives the object.
pub unsafe fn new_bullet(name: *const c_char) -> *mut BulletTypeClass {
    init();
    let pointer = generated::BulletTypeClass::operator_new_3(std::mem::size_of::<BulletTypeClass>())
        as *mut BulletTypeClass;
    if !pointer.is_null() {
        generated::BulletTypeClass::construct_2(pointer, name);
    }
    pointer
}

/// `delete bullet`.
///
/// # Safety
/// `pointer` must come from [`new_bullet`] and not be used afterwards.
pub unsafe fn delete_bullet(pointer: *mut BulletTypeClass) {
    if !pointer.is_null() {
        generated::BulletTypeClass::operator_delete(pointer.cast());
    }
}

/// `BulletTypeClass::As_Reference`.
///
/// # Safety
/// The translated heap must hold at least `bullet` entries, as the shipped
/// `Ptr` indexes without a bound check.
pub unsafe fn as_reference(bullet: BulletType) -> *mut BulletTypeClass {
    init();
    generated::BulletTypeClass::As_Reference(bullet)
}

/// `BulletTypeClass::One_Time`: load the shape data for every non-invisible
/// type (`BBDATA.CPP:200-240`).
pub fn one_time() {
    init();
    unsafe { generated::BulletTypeClass::One_Time() }
}

/// `BulletTypeClass::Read_INI`.
///
/// # Safety
/// Both pointers must be live.
pub unsafe fn read_ini(bullet: *mut BulletTypeClass, ini: *mut CCINIClass) -> bool {
    generated::BulletTypeClass::Read_INI(bullet, ini)
}

/// The bullet heap's active count.
pub fn heap_count() -> i32 {
    init();
    unsafe { generated::TFixedIHeapClass::Count(generated::BulletTypes_7_get()) }
}

/// The translated heap's capacity (`BULLET_HEAP_CAPACITY`).
pub fn heap_capacity() -> i32 {
    init();
    unsafe { generated::TFixedIHeapClass::Capacity(generated::BulletTypes_7_get()) }
}

/// `TFixedIHeapClass::Ptr`.
///
/// # Safety
/// `index` must be inside the active pointer list.
pub unsafe fn heap_ptr(index: i32) -> *mut BulletTypeClass {
    init();
    generated::TFixedIHeapClass::Ptr(generated::BulletTypes_7_get(), index)
}

/// `TFixedIHeapClass::ID`.
///
/// # Safety
/// `pointer` must be null or belong to the bullet heap.
pub unsafe fn heap_id(pointer: *const BulletTypeClass) -> i32 {
    init();
    generated::TFixedIHeapClass::ID(generated::BulletTypes_7_get(), pointer)
}

/// Free every object still on the heap, so a case starts from a clean table.
pub fn free_all() {
    init();
    while heap_count() > 0 {
        unsafe {
            let pointer = generated::TFixedIHeapClass::Ptr(generated::BulletTypes_7_get(), 0);
            generated::TFixedIHeapClass::Free(generated::BulletTypes_7_get_mut(), pointer);
        }
    }
}

/// A new, empty `CCINIClass` over the flattened table.
pub fn ini_new() -> *mut CCINIClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed::<CCINIClass>() }))
}

/// Drop an [`ini_new`] table.
///
/// # Safety
/// `ini` must come from [`ini_new`] and not be used afterwards.
pub unsafe fn ini_destroy(ini: *mut CCINIClass) {
    if !ini.is_null() {
        drop(Box::from_raw(ini));
    }
}

/// `CCINIClass::Put_String`: the harness's way to seed an entry.
///
/// # Safety
/// All three strings must outlive the table's use of them.
pub unsafe fn ini_put(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) -> bool {
    generated::CCINIClass::Put_String(ini, section, entry, value)
}

/// `Name()` (`TYPE.H:72`): the shipped `IniName`.
///
/// # Safety
/// `bullet` must be live.
pub unsafe fn name(bullet: *const BulletTypeClass) -> *const c_char {
    generated::ObjectTypeClass::Name(bullet.cast())
}

/// `GraphicName`, the shape stem `One_Time` builds `<stem>.SHP` from.
///
/// # Safety
/// `bullet` must be live.
pub unsafe fn graphic_name(bullet: *const BulletTypeClass) -> *const c_char {
    (*bullet).GraphicName.as_ptr()
}

/// The object's observable state, in shipped declaration order: the
/// `AbstractTypeClass`/`ObjectTypeClass` prefix (`TYPE.H:50-260`), then the
/// derived fields (`TYPE.H:1366-1528`). `ImageData` is carried as its integer
/// token, which is the flattened `MFCD::Retrieve` value.
///
/// # Safety
/// `bullet` must be a live object.
pub unsafe fn snapshot(bullet: *const BulletTypeClass) -> [i64; SNAPSHOT_LEN] {
    let bullet = &*bullet;
    let mut out = [0i64; SNAPSHOT_LEN];
    out[0] = bullet.RTTI as i64;
    out[1] = bullet.ID as i64;
    out[2] = bullet.FullName as i64;
    out[3] = bullet.IsCrushable as i64;
    out[4] = bullet.IsStealthy as i64;
    out[5] = bullet.IsSelectable as i64;
    out[6] = bullet.IsLegalTarget as i64;
    out[7] = bullet.IsInsignificant as i64;
    out[8] = bullet.IsImmune as i64;
    out[9] = bullet.IsSentient as i64;
    out[10] = bullet.IsFootprint as i64;
    out[11] = bullet.Armor as i64;
    out[12] = bullet.MaxStrength as i64;
    out[13] = bullet.ImageData as usize as i64;
    out[14] = bullet.IsHigh as i64;
    out[15] = bullet.IsShadow as i64;
    out[16] = bullet.IsArcing as i64;
    out[17] = bullet.IsDropping as i64;
    out[18] = bullet.IsInvisible as i64;
    out[19] = bullet.IsProximityArmed as i64;
    out[20] = bullet.IsFlameEquipped as i64;
    out[21] = bullet.IsFueled as i64;
    out[22] = bullet.IsFaceless as i64;
    out[23] = bullet.IsInaccurate as i64;
    out[24] = bullet.IsTranslucent as i64;
    out[25] = bullet.IsAntiAircraft as i64;
    out[26] = bullet.IsAntiGround as i64;
    out[27] = bullet.IsAntiSub as i64;
    out[28] = bullet.IsDegenerate as i64;
    out[29] = bullet.IsSubSurface as i64;
    out[30] = bullet.IsParachuted as i64;
    out[31] = bullet.IsGigundo as i64;
    out[32] = bullet.Type as i64;
    out[33] = bullet.ROT as i64;
    out[34] = bullet.Arming as i64;
    out[35] = bullet.Tumble as i64;
    out
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/bbdata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `name` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_create(name: *const c_char) -> *mut BulletTypeClass {
    new_bullet(name)
}

/// # Safety
/// `bullet` must come from `cnc_bbdata_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_destroy(bullet: *mut BulletTypeClass) {
    delete_bullet(bullet);
}

/// # Safety
/// `bullet` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_name(bullet: *const BulletTypeClass) -> *const c_char {
    name(bullet)
}

/// # Safety
/// `bullet` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_graphic_name(bullet: *const BulletTypeClass) -> *const c_char {
    graphic_name(bullet)
}

/// # Safety
/// `bullet` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_snapshot(
    bullet: *const BulletTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if bullet.is_null() || out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(bullet);
    std::ptr::copy_nonoverlapping(values.as_ptr(), out, SNAPSHOT_LEN);
    SNAPSHOT_LEN
}

/// # Safety
/// Both pointers must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_read_ini(
    bullet: *mut BulletTypeClass,
    ini: *mut CCINIClass,
) -> i32 {
    i32::from(read_ini(bullet, ini))
}

/// # Safety
/// The heap must hold at least `bullet` entries.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_as_reference(bullet: BulletType) -> *mut BulletTypeClass {
    as_reference(bullet)
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_heap_capacity() -> i32 {
    heap_capacity()
}

/// # Safety
/// `index` must be inside the active pointer list.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_heap_ptr(index: i32) -> *mut BulletTypeClass {
    heap_ptr(index)
}

/// # Safety
/// `pointer` must be null or belong to the bullet heap.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_heap_id(pointer: *const BulletTypeClass) -> i32 {
    heap_id(pointer)
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_free_all() {
    free_all()
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_size() -> usize {
    std::mem::size_of::<BulletTypeClass>()
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_ini_create() -> *mut CCINIClass {
    ini_new()
}

/// # Safety
/// `ini` must come from `cnc_bbdata_ini_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_ini_destroy(ini: *mut CCINIClass) {
    ini_destroy(ini)
}

/// # Safety
/// All strings must outlive the table's use of them.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_ini_put(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) -> i32 {
    i32::from(ini_put(ini, section, entry, value))
}
