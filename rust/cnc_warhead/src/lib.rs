//! `WarheadTypeClass` from `REDALERT/WARHEAD.CPP` / `WARHEAD.H`.
//!
//! The warhead-type table: the default constructor, the two heap operators,
//! `As_Pointer` and `Read_INI`. The closure is flattened in
//! `cpp/extracted/warhead/warheadstub.h` -- `ArmorType`/`WarheadType`, the
//! 32-bit `fixed` with its ASCII constructor, the bounded
//! `TFixedIHeapClass<WarheadTypeClass>`, and the four `CCINIClass` readers
//! `Read_INI` reaches. See `tools/prepare_warhead.py` for the pinned values.
//!
//! The translation is `src/generated.rs`; `generated/warhead.raw.rs` is the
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
pub const SNAPSHOT_LEN: usize = 13;

/// Force the translated globals (`Warheads`, `PRECISION`).
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `new WarheadTypeClass(name)`: `operator new` off the warhead heap, then the
/// shipped constructor.
///
/// # Safety
/// `name` must be a valid C string that outlives the object.
pub unsafe fn new_warhead(name: *const c_char) -> *mut WarheadTypeClass {
    init();
    let pointer =
        generated::WarheadTypeClass::operator_new_3(std::mem::size_of::<WarheadTypeClass>())
            as *mut WarheadTypeClass;
    if !pointer.is_null() {
        generated::WarheadTypeClass::construct_1(pointer, name);
    }
    pointer
}

/// `delete warhead`.
///
/// # Safety
/// `pointer` must come from [`new_warhead`] and not be used afterwards.
pub unsafe fn delete_warhead(pointer: *mut WarheadTypeClass) {
    if !pointer.is_null() {
        generated::WarheadTypeClass::operator_delete(pointer.cast());
    }
}

/// `WarheadTypeClass::As_Pointer`.
///
/// # Safety
/// The translated heap must hold at least `warhead` entries, as the shipped
/// `Ptr` indexes without a bound check.
pub unsafe fn as_pointer(warhead: WarheadType) -> *mut WarheadTypeClass {
    init();
    generated::WarheadTypeClass::As_Pointer(warhead)
}

/// `WarheadTypeClass::Read_INI`.
///
/// # Safety
/// Both pointers must be live.
pub unsafe fn read_ini(warhead: *mut WarheadTypeClass, ini: *mut CCINIClass) -> bool {
    generated::WarheadTypeClass::Read_INI(warhead, ini)
}

/// The warhead heap's active count.
pub fn heap_count() -> i32 {
    init();
    unsafe { generated::TFixedIHeapClass::Count(generated::Warheads_9_get()) }
}

/// The translated heap's capacity (`WARHEAD_HEAP_CAPACITY`).
pub fn heap_capacity() -> i32 {
    init();
    unsafe { generated::TFixedIHeapClass::Capacity(generated::Warheads_9_get()) }
}

/// `TFixedIHeapClass::Ptr`.
///
/// # Safety
/// `index` must be inside the active pointer list.
pub unsafe fn heap_ptr(index: i32) -> *mut WarheadTypeClass {
    init();
    generated::TFixedIHeapClass::Ptr(generated::Warheads_9_get(), index)
}

/// `TFixedIHeapClass::ID`.
///
/// # Safety
/// `pointer` must be null or belong to the warhead heap.
pub unsafe fn heap_id(pointer: *const WarheadTypeClass) -> i32 {
    init();
    generated::TFixedIHeapClass::ID(generated::Warheads_9_get(), pointer)
}

/// Free every object still on the heap, so a case starts from a clean table.
pub fn free_all() {
    init();
    while heap_count() > 0 {
        unsafe {
            let pointer = generated::TFixedIHeapClass::Ptr(generated::Warheads_9_get(), 0);
            generated::TFixedIHeapClass::Free(generated::Warheads_9_get_mut(), pointer);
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

/// The object's observable state, in `WARHEAD.H:57-116` order: `ID`,
/// `SpreadFactor`, the four flags, every `Modifier`'s raw 32-bit word,
/// `ExplosionSet`, `InfantryDeath`.
///
/// # Safety
/// `warhead` must be a live object.
pub unsafe fn snapshot(warhead: *const WarheadTypeClass) -> [i64; SNAPSHOT_LEN] {
    let warhead = &*warhead;
    let mut out = [0i64; SNAPSHOT_LEN];
    out[0] = warhead.ID as i64;
    out[1] = warhead.SpreadFactor as i64;
    out[2] = warhead.IsWallDestroyer as i64;
    out[3] = warhead.IsWoodDestroyer as i64;
    out[4] = warhead.IsTiberiumDestroyer as i64;
    out[5] = warhead.IsOrganic as i64;
    for index in 0..5 {
        out[6 + index] = generated::fixed::Raw_Bits(&warhead.Modifier[index]) as i64;
    }
    out[11] = warhead.ExplosionSet as i64;
    out[12] = warhead.InfantryDeath as i64;
    out
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/warhead_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `name` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_create(name: *const c_char) -> *mut WarheadTypeClass {
    new_warhead(name)
}

/// # Safety
/// `warhead` must come from `cnc_warhead_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_destroy(warhead: *mut WarheadTypeClass) {
    delete_warhead(warhead);
}

/// # Safety
/// `warhead` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_name(warhead: *const WarheadTypeClass) -> *const c_char {
    generated::WarheadTypeClass::Name(warhead)
}

/// # Safety
/// `warhead` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_snapshot(
    warhead: *const WarheadTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if warhead.is_null() || out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(warhead);
    std::ptr::copy_nonoverlapping(values.as_ptr(), out, SNAPSHOT_LEN);
    SNAPSHOT_LEN
}

/// # Safety
/// Both pointers must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_read_ini(
    warhead: *mut WarheadTypeClass,
    ini: *mut CCINIClass,
) -> i32 {
    i32::from(read_ini(warhead, ini))
}

/// # Safety
/// The heap must hold at least `warhead` entries.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_as_pointer(warhead: WarheadType) -> *mut WarheadTypeClass {
    as_pointer(warhead)
}

#[no_mangle]
pub extern "C" fn cnc_warhead_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_warhead_heap_capacity() -> i32 {
    heap_capacity()
}

/// # Safety
/// `index` must be inside the active pointer list.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_heap_ptr(index: i32) -> *mut WarheadTypeClass {
    heap_ptr(index)
}

/// # Safety
/// `pointer` must be null or belong to the warhead heap.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_heap_id(pointer: *const WarheadTypeClass) -> i32 {
    heap_id(pointer)
}

#[no_mangle]
pub extern "C" fn cnc_warhead_free_all() {
    free_all()
}

#[no_mangle]
pub extern "C" fn cnc_warhead_size() -> usize {
    std::mem::size_of::<WarheadTypeClass>()
}

#[no_mangle]
pub extern "C" fn cnc_warhead_ini_create() -> *mut CCINIClass {
    ini_new()
}

/// # Safety
/// `ini` must come from `cnc_warhead_ini_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_ini_destroy(ini: *mut CCINIClass) {
    ini_destroy(ini)
}

/// # Safety
/// All strings must outlive the table's use of them.
#[no_mangle]
pub unsafe extern "C" fn cnc_warhead_ini_put(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) -> i32 {
    i32::from(ini_put(ini, section, entry, value))
}
