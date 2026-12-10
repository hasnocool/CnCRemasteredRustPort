//! `AnimTypeClass` from `REDALERT/ADATA.CPP` / `TYPE.H` (Red Alert).
//!
//! The animation-type table: 86 static records, the twenty-six-argument
//! constructor, the fixed heap `Init_Heap` copies them onto, the heap
//! `operator new`/`delete`, `One_Time`, `Init`, `Anim_Name` and
//! `As_Reference`. The closure is flattened in
//! `cpp/extracted/adata/adatastub.h` -- the `AbstractTypeClass` /
//! `ObjectTypeClass` bases, the `AnimType` / `VocType` / `ArmorType` /
//! `RTTIType` / `TheaterType` enumerations, the bounded
//! `TFixedIHeapClass<AnimTypeClass>`, the name-token `MFCD::Retrieve`,
//! `_makepath`, `Theaters` and `LastTheater`. See `tools/prepare_adata.py`
//! for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/adata.raw.rs` is the raw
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

/// The number of `i64`s in [`snapshot`]: the flattened
/// `AbstractTypeClass` / `ObjectTypeClass` prefix (`TYPE.H:50-267`) and the
/// derived fields (`TYPE.H:1662-1900`), omitting the two character arrays.
pub const SNAPSHOT_LEN: usize = 41;

/// Force the translated statics (the 86 records and the heap).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `AnimTypeClass::Init_Heap` (`ADATA.CPP:2420-2530`): copy the 86 shipped
/// records onto the fixed heap in enumerator order.
pub fn init_heap() {
    init();
    unsafe { generated::AnimTypeClass::Init_Heap() }
}

/// `AnimTypeClass::As_Reference` (`ADATA.CPP:2634-2637`).
///
/// # Safety
/// `type_` must be a valid `AnimType` index and `Init_Heap` must have run.
pub unsafe fn as_reference(type_: AnimType) -> *mut AnimTypeClass {
    generated::AnimTypeClass::As_Reference(type_)
}

/// `AnimTypeClass::One_Time` (`ADATA.CPP:2535-2570`).
pub fn one_time() {
    init();
    unsafe { generated::AnimTypeClass::One_Time() }
}

/// `AnimTypeClass::Init` (`ADATA.CPP:2576-2604`).
pub fn init_theater(theater: TheaterType) {
    init();
    unsafe { generated::AnimTypeClass::Init(theater) }
}

/// `Anim_Name` (`ADATA.CPP:2610-2616`).
pub fn anim_name(anim: AnimType) -> *const c_char {
    unsafe { generated::Anim_Name_94(anim) }
}

/// Clear every `ImageData` token (test support; the shipped `Init` only
/// overwrites the entries it loads).
///
/// # Safety
/// `Init_Heap` must have run.
pub unsafe fn clear_image_data() {
    init();
    let mut index: i32 = 0;
    while index < generated::AnimType_ANIM_COUNT as i32 {
        let anim = generated::AnimTypeClass::As_Reference(index as AnimType);
        (*anim).ImageData = std::ptr::null();
        index += 1;
    }
}

/// The fixed heap's active count.
pub fn heap_count() -> i32 {
    unsafe { generated::TFixedIHeapClass::Count(generated::AnimTypes_6_get()) }
}

/// The object's observable state, in shipped declaration order.
///
/// # Safety
/// `anim` must be a live object.
pub unsafe fn snapshot(anim: *const AnimTypeClass) -> [i64; SNAPSHOT_LEN] {
    let a = &*anim;
    [
        a.RTTI as i64,
        a.ID as i64,
        a.FullName as i64,
        a.IsCrushable as i64,
        a.IsStealthy as i64,
        a.IsSelectable as i64,
        a.IsLegalTarget as i64,
        a.IsInsignificant as i64,
        a.IsImmune as i64,
        a.IsSentient as i64,
        a.IsFootprint as i64,
        a.Armor as i64,
        a.MaxStrength as i64,
        a.ImageData as usize as i64,
        a.DimensionData as usize as i64,
        a.RadarIcon as usize as i64,
        a.IsNormalized as i64,
        a.IsGroundLayer as i64,
        a.IsTranslucent as i64,
        a.IsWhiteTrans as i64,
        a.IsFlameThrower as i64,
        a.IsScorcher as i64,
        a.IsCraterForming as i64,
        a.IsSticky as i64,
        a.IsTheater as i64,
        a.Type as i64,
        a.Size as i64,
        a.Biggest as i64,
        a.Damage.Raw as i64,
        a.Delay as i64,
        a.Start as i64,
        a.LoopStart as i64,
        a.LoopEnd as i64,
        a.Stages as i64,
        a.Loops as i64,
        a.Sound as i64,
        a.ChainTo as i64,
        a.VirtualStages as i64,
        a.VirtualScale as i64,
        (a.VirtualName as usize != 0) as i64,
        a.VirtualAnim as i64,
    ]
}

/// The shipped `IniName` of a table entry.
///
/// # Safety
/// `anim` must be live.
pub unsafe fn ini_name(anim: *const AnimTypeClass) -> *const c_char {
    (*anim).IniName.as_ptr()
}

/// The shipped `ImageData` token of a table entry.
///
/// # Safety
/// `anim` must be live.
pub unsafe fn image_data(anim: *const AnimTypeClass) -> usize {
    (*anim).ImageData as usize
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/adata_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `type_` must be a valid `AnimType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_as_reference(type_: AnimType) -> *mut AnimTypeClass {
    as_reference(type_)
}

/// # Safety
/// `anim` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_snapshot(
    anim: *const AnimTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(anim);
    for (index, value) in values.iter().enumerate() {
        *out.add(index) = *value;
    }
    SNAPSHOT_LEN
}

#[no_mangle]
pub extern "C" fn cnc_adata_init_heap() {
    init_heap()
}

#[no_mangle]
pub extern "C" fn cnc_adata_one_time() {
    one_time()
}

#[no_mangle]
pub extern "C" fn cnc_adata_init_theater(theater: TheaterType) {
    init_theater(theater)
}

#[no_mangle]
pub extern "C" fn cnc_adata_heap_count() -> i32 {
    heap_count()
}

/// # Safety
/// `anim` must be a valid `AnimType` index and `Init_Heap` must have run.
#[no_mangle]
pub unsafe extern "C" fn cnc_adata_anim_name(anim: AnimType) -> *const c_char {
    anim_name(anim)
}
