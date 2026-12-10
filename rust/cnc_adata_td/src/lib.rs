//! `AnimTypeClass` from `TIBERIANDAWN/ADATA.CPP` / `TYPE.H` (Tiberian Dawn).
//!
//! The animation-type table: 85 live static records (101 declarations, the 16
//! under `#ifdef NEVER` are not in the shipped build), the `Pointers` array,
//! the twenty-four-argument constructor and `One_Time`. The closure is
//! flattened in `cpp/extracted/adata_td/adatastub.h` -- the
//! `AbstractTypeClass` / `ObjectTypeClass` bases, the five enumerations,
//! `RawFileClass` / `FileClass`, the name-token `MixFileClass::Retrieve` and
//! the shipped `Load_Alloc_Data` body. See `tools/prepare_adata_td.py` for
//! the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/adata_td.raw.rs` is the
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
/// `AbstractTypeClass`/`ObjectTypeClass` prefix (`TYPE.H:232-387`), then the
/// derived fields (`TYPE.H:1528-1680`). `ImageData` and `RadarIcon` are
/// carried as their integer tokens.
pub const SNAPSHOT_LEN: usize = 36;

/// Force the translated statics (`Pointers` and the 85 table entries).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `AnimTypeClass::As_Reference` (`TYPE.H:1678`): the table entry for `anim`.
///
/// # Safety
/// `anim` must be a valid `AnimType` index, as the shipped `Pointers` indexes
/// without a bound check.
pub unsafe fn as_reference(anim: AnimType) -> *const AnimTypeClass {
    generated::AnimTypeClass::As_Reference(anim)
}

/// `AnimTypeClass::One_Time` (`ADATA.CPP:2610-2629`): build the shape name
/// for every type and store the mixfile token.
pub fn one_time() {
    init();
    unsafe { generated::AnimTypeClass::One_Time() }
}

/// The shipped constructor over a fresh object.
///
/// # Safety
/// `name` must be a valid C string that outlives the object.
#[allow(clippy::too_many_arguments)]
pub unsafe fn construct_fresh(
    anim: AnimType,
    name: *const c_char,
    size: i32,
    biggest: i32,
    isnormal: bool,
    iswhitetrans: bool,
    isscorcher: bool,
    iscrater: bool,
    issticky: bool,
    ground: bool,
    istrans: bool,
    isflame: bool,
    damage: u32,
    delaytime: i32,
    start: i32,
    loopstart: i32,
    loopend: i32,
    stages: i32,
    loops: i32,
    sound: VocType,
    chainto: AnimType,
    virtualstages: i32,
    virtualscale: i32,
    virtualanim: AnimType,
) -> *mut AnimTypeClass {
    let mut value: AnimTypeClass = std::mem::zeroed();
    generated::AnimTypeClass::construct(
        &raw mut value,
        anim,
        name,
        size,
        biggest,
        isnormal,
        iswhitetrans,
        isscorcher,
        iscrater,
        issticky,
        ground,
        istrans,
        isflame,
        damage,
        delaytime,
        start,
        loopstart,
        loopend,
        stages,
        loops,
        sound,
        chainto,
        virtualstages,
        virtualscale,
        virtualanim,
    );
    Box::into_raw(Box::new(value))
}

/// Drop a [`construct_fresh`] object.
///
/// # Safety
/// `anim` must come from [`construct_fresh`] and not be used afterwards.
pub unsafe fn destroy(anim: *mut AnimTypeClass) {
    if !anim.is_null() {
        drop(Box::from_raw(anim));
    }
}

/// `IniName`: the shipped text name (`TYPE.H:232-264`).
///
/// # Safety
/// `anim` must be live.
pub unsafe fn name(anim: *const AnimTypeClass) -> *const c_char {
    (*anim).IniName.as_ptr()
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `anim` must be a live object.
pub unsafe fn snapshot(anim: *const AnimTypeClass) -> [i64; SNAPSHOT_LEN] {
    let anim = &*anim;
    let mut out = [0i64; SNAPSHOT_LEN];
    out[0] = anim.Name as i64;
    out[1] = anim.IsCrushable as i64;
    out[2] = anim.IsStealthy as i64;
    out[3] = anim.IsSelectable as i64;
    out[4] = anim.IsLegalTarget as i64;
    out[5] = anim.IsInsignificant as i64;
    out[6] = anim.IsImmune as i64;
    out[7] = anim.IsFlammable as i64;
    out[8] = anim.IsSentient as i64;
    out[9] = anim.Armor as i64;
    out[10] = anim.MaxStrength as i64;
    out[11] = anim.ImageData as usize as i64;
    out[12] = anim.RadarIcon as usize as i64;
    out[13] = anim.IsNormalized as i64;
    out[14] = anim.IsGroundLayer as i64;
    out[15] = anim.IsTranslucent as i64;
    out[16] = anim.IsWhiteTrans as i64;
    out[17] = anim.IsFlameThrower as i64;
    out[18] = anim.IsScorcher as i64;
    out[19] = anim.IsCraterForming as i64;
    out[20] = anim.IsSticky as i64;
    out[21] = anim.Type as i64;
    out[22] = anim.Size as i64;
    out[23] = anim.Biggest as i64;
    out[24] = anim.Damage as i64;
    out[25] = anim.Delay as i64;
    out[26] = anim.Start as i64;
    out[27] = anim.LoopStart as i64;
    out[28] = anim.LoopEnd as i64;
    out[29] = anim.Stages as i64;
    out[30] = anim.Loops as i64;
    out[31] = anim.Sound as i64;
    out[32] = anim.ChainTo as i64;
    out[33] = anim.VirtualStages as i64;
    out[34] = anim.VirtualScale as i64;
    out[35] = anim.VirtualAnim as i64;
    out
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/adata_td_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `name` must be a valid C string that outlives the object.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cnc_adata_td_construct(
    anim: AnimType,
    name: *const c_char,
    size: i32,
    biggest: i32,
    isnormal: bool,
    iswhitetrans: bool,
    isscorcher: bool,
    iscrater: bool,
    issticky: bool,
    ground: bool,
    istrans: bool,
    isflame: bool,
    damage: u32,
    delaytime: i32,
    start: i32,
    loopstart: i32,
    loopend: i32,
    stages: i32,
    loops: i32,
    sound: VocType,
    chainto: AnimType,
    virtualstages: i32,
    virtualscale: i32,
    virtualanim: AnimType,
) -> *mut AnimTypeClass {
    construct_fresh(
        anim,
        name,
        size,
        biggest,
        isnormal,
        iswhitetrans,
        isscorcher,
        iscrater,
        issticky,
        ground,
        istrans,
        isflame,
        damage,
        delaytime,
        start,
        loopstart,
        loopend,
        stages,
        loops,
        sound,
        chainto,
        virtualstages,
        virtualscale,
        virtualanim,
    )
}

/// # Safety
/// `anim` must come from `cnc_adata_td_construct`.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_td_destroy(anim: *mut AnimTypeClass) {
    destroy(anim)
}

/// # Safety
/// `anim` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_td_name(anim: *const AnimTypeClass) -> *const c_char {
    name(anim)
}

/// # Safety
/// `anim` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_td_snapshot(
    anim: *const AnimTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if anim.is_null() || out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(anim);
    std::ptr::copy_nonoverlapping(values.as_ptr(), out, SNAPSHOT_LEN);
    SNAPSHOT_LEN
}

/// # Safety
/// `anim` must be a valid `AnimType` index.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_td_as_reference(anim: AnimType) -> *const AnimTypeClass {
    as_reference(anim)
}

#[no_mangle]
pub extern "C" fn cnc_adata_td_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_adata_td_size() -> usize {
    std::mem::size_of::<AnimTypeClass>()
}
