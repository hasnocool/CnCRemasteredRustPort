//! `BulletTypeClass` from `TIBERIANDAWN/BBDATA.CPP` / `TYPE.H` (Tiberian Dawn).
//!
//! The bullet-type table: nineteen static entries, the `Pointers` array, the
//! twenty-argument constructor and `One_Time`. The closure is flattened in
//! `cpp/extracted/bbdata_td/bbdatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` bases, the five enumerations, `RawFileClass` /
//! `FileClass`, the name-token `MixFileClass::Retrieve` and the shipped
//! `Load_Alloc_Data` body. See `tools/prepare_bbdata_td.py` for the pinned
//! values.
//!
//! The translation is `src/generated.rs`; `generated/bbdata_td.raw.rs` is the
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

/// The number of `i64`s in [`snapshot`]: the flattened
/// `AbstractTypeClass`/`ObjectTypeClass` prefix (`TYPE.H:232-365`), then the
/// derived fields (`TYPE.H:1195-1310`). `ImageData` and `RadarIcon` are
/// carried as their integer tokens.
pub const SNAPSHOT_LEN: usize = 32;

/// Force the translated statics (`Pointers` and the nineteen table entries).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `BulletTypeClass::As_Reference`: the table entry for `bullet`
/// (`BBDATA.CPP:480-500`).
///
/// # Safety
/// `bullet` must be a valid `BulletType` index, as the shipped `Pointers`
/// indexes without a bound check.
pub unsafe fn as_reference(bullet: BulletType) -> *const BulletTypeClass {
    init();
    generated::BulletTypeClass::As_Reference(bullet)
}

/// `BulletTypeClass::One_Time`: build the shape name for every visible type
/// and store the mixfile token (`BBDATA.CPP:600-640`).
pub fn one_time() {
    init();
    unsafe { generated::BulletTypeClass::One_Time() }
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `name` must be a valid C string that outlives the object.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    type_: BulletType,
    name: *const c_char,
    is_high: bool,
    is_homing: bool,
    is_arcing: bool,
    is_dropping: bool,
    is_invisible: bool,
    is_proximity_armed: bool,
    is_flame_equipped: bool,
    is_fueled: bool,
    is_faceless: bool,
    is_inaccurate: bool,
    is_translucent: bool,
    is_antiaircraft: bool,
    arming: i32,
    range: i32,
    maxspeed: MPHType,
    rot: u32,
    warhead: WarheadType,
    explosion: AnimType,
) -> *mut BulletTypeClass {
    let mut value: BulletTypeClass = std::mem::zeroed();
    generated::BulletTypeClass::construct(
        &mut value,
        type_,
        name,
        is_high,
        is_homing,
        is_arcing,
        is_dropping,
        is_invisible,
        is_proximity_armed,
        is_flame_equipped,
        is_fueled,
        is_faceless,
        is_inaccurate,
        is_translucent,
        is_antiaircraft,
        arming,
        range,
        maxspeed,
        rot,
        warhead,
        explosion,
    );
    Box::into_raw(Box::new(value))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `bullet` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(bullet: *mut BulletTypeClass) {
    if !bullet.is_null() {
        drop(Box::from_raw(bullet));
    }
}

/// `IniName`: the shipped text name (`TYPE.H:232-270`).
///
/// # Safety
/// `bullet` must be live.
pub unsafe fn name(bullet: *const BulletTypeClass) -> *const c_char {
    (*bullet).IniName.as_ptr()
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `bullet` must be a live object.
pub unsafe fn snapshot(bullet: *const BulletTypeClass) -> [i64; SNAPSHOT_LEN] {
    let bullet = &*bullet;
    let mut out = [0i64; SNAPSHOT_LEN];
    out[0] = bullet.Name as i64;
    out[1] = bullet.IsCrushable as i64;
    out[2] = bullet.IsStealthy as i64;
    out[3] = bullet.IsSelectable as i64;
    out[4] = bullet.IsLegalTarget as i64;
    out[5] = bullet.IsInsignificant as i64;
    out[6] = bullet.IsImmune as i64;
    out[7] = bullet.IsFlammable as i64;
    out[8] = bullet.IsSentient as i64;
    out[9] = bullet.Armor as i64;
    out[10] = bullet.MaxStrength as i64;
    out[11] = bullet.ImageData as usize as i64;
    out[12] = bullet.RadarIcon as usize as i64;
    out[13] = bullet.IsHigh as i64;
    out[14] = bullet.IsArcing as i64;
    out[15] = bullet.IsHoming as i64;
    out[16] = bullet.IsDropping as i64;
    out[17] = bullet.IsInvisible as i64;
    out[18] = bullet.IsProximityArmed as i64;
    out[19] = bullet.IsFlameEquipped as i64;
    out[20] = bullet.IsFueled as i64;
    out[21] = bullet.IsFaceless as i64;
    out[22] = bullet.IsInaccurate as i64;
    out[23] = bullet.IsTranslucent as i64;
    out[24] = bullet.IsAntiAircraft as i64;
    out[25] = bullet.Type as i64;
    out[26] = bullet.MaxSpeed as i64;
    out[27] = bullet.Warhead as i64;
    out[28] = bullet.Explosion as i64;
    out[29] = bullet.ROT as i64;
    out[30] = bullet.Arming as i64;
    out[31] = bullet.Range as i64;
    out
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/bbdata_td_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `name` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_td_construct(
    type_: BulletType,
    name: *const c_char,
    is_high: bool,
    is_homing: bool,
    is_arcing: bool,
    is_dropping: bool,
    is_invisible: bool,
    is_proximity_armed: bool,
    is_flame_equipped: bool,
    is_fueled: bool,
    is_faceless: bool,
    is_inaccurate: bool,
    is_translucent: bool,
    is_antiaircraft: bool,
    arming: i32,
    range: i32,
    maxspeed: MPHType,
    rot: u32,
    warhead: WarheadType,
    explosion: AnimType,
) -> *mut BulletTypeClass {
    construct_fresh(
        type_,
        name,
        is_high,
        is_homing,
        is_arcing,
        is_dropping,
        is_invisible,
        is_proximity_armed,
        is_flame_equipped,
        is_fueled,
        is_faceless,
        is_inaccurate,
        is_translucent,
        is_antiaircraft,
        arming,
        range,
        maxspeed,
        rot,
        warhead,
        explosion,
    )
}

/// # Safety
/// `bullet` must come from `cnc_bbdata_td_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_td_destroy(bullet: *mut BulletTypeClass) {
    destroy(bullet)
}

/// # Safety
/// `bullet` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_td_name(bullet: *const BulletTypeClass) -> *const c_char {
    name(bullet)
}

/// # Safety
/// `bullet` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_td_snapshot(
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
/// `bullet` must be a valid `BulletType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_bbdata_td_as_reference(bullet: BulletType) -> *const BulletTypeClass {
    as_reference(bullet)
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_td_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_bbdata_td_size() -> usize {
    std::mem::size_of::<BulletTypeClass>()
}
