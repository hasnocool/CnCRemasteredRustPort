//! `WeaponTypeClass` from `REDALERT/WEAPON.CPP` / `WEAPON.H`, translated.
//!
//! A weapon type is the constant data behind every shot: its projectile and
//! warhead pointers, burst, damage, speed, rate of fire, range, report sound
//! and muzzle animation. The shipped unit is 109 own live lines, and
//! `REDALERT/WEAPON.H:47-120` is the shape they initialise.
//!
//! The closure is flattened in `cpp/extracted/weapon/weaponstub.h`:
//! `WeaponType`/`ArmorType`/`WarheadType`/`BulletType`/`MPHType`/`ThreatType`
//! /`VocType`/`AnimType`, the 32-bit `fixed` with its ASCII and integer
//! constructors, the bounded `WeaponHeap` (`TFixedIHeapClass<WeaponTypeClass>`
//! de-virtualised), the reached `WarheadTypeClass`/`BulletTypeClass` members
//! with their two static lookups, and the `CCINIClass` readers `Read_INI`
//! reaches. See `tools/prepare_weapon.py` for each pinned value.
//!
//! The translation is `src/generated.rs`; `generated/weapon.raw.rs` is the raw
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

/// The number of `i64`s in [`snapshot`].
pub const SNAPSHOT_LEN: usize = 14;

/// Force the translated globals (`Weapons`, `ArmorName`, `PRECISION`). The
/// foreign warhead and bullet tables live in function-local statics and are
/// initialised by their accessors on first use.
pub fn init() {
    unsafe { generated::__cpp2rust_init_globals() }
}

/// `new WeaponTypeClass(name)`: `operator new` off the weapon heap, then the
/// shipped constructor.
///
/// # Safety
/// `name` must be a valid C string that outlives the object.
pub unsafe fn new_weapon(name: *const c_char) -> *mut WeaponTypeClass {
    init();
    let pointer = generated::WeaponTypeClass::operator_new_4(std::mem::size_of::<WeaponTypeClass>())
        as *mut WeaponTypeClass;
    if !pointer.is_null() {
        generated::WeaponTypeClass::construct_1(pointer, name);
    }
    pointer
}

/// The shipped destructor body, without returning the slot.
///
/// # Safety
/// `pointer` must be a live weapon.
pub unsafe fn destruct_weapon(pointer: *mut WeaponTypeClass) {
    if !pointer.is_null() {
        generated::WeaponTypeClass::destructor(&mut *pointer);
    }
}

/// `delete weapon`: the shipped destructor, then `operator delete`.
///
/// # Safety
/// `pointer` must come from [`new_weapon`] and not be used afterwards.
pub unsafe fn delete_weapon(pointer: *mut WeaponTypeClass) {
    if !pointer.is_null() {
        destruct_weapon(pointer);
        generated::WeaponTypeClass::operator_delete(pointer.cast());
    }
}

/// `WeaponTypeClass::Name`.
///
/// # Safety
/// `weapon` must be live.
pub unsafe fn name(weapon: *const WeaponTypeClass) -> *const c_char {
    generated::WeaponTypeClass::Name(weapon)
}

/// `WeaponTypeClass::As_Pointer`.
///
/// # Safety
/// The translated heap must hold at least `weapon` entries, as the shipped
/// `Ptr` indexes without a bound check.
pub unsafe fn as_pointer(weapon: WeaponType) -> *mut WeaponTypeClass {
    init();
    generated::WeaponTypeClass::As_Pointer(weapon)
}

/// `WeaponTypeClass::Read_INI`.
///
/// # Safety
/// Both pointers must be live.
pub unsafe fn read_ini(weapon: *mut WeaponTypeClass, ini: *mut CCINIClass) -> bool {
    generated::WeaponTypeClass::Read_INI(weapon, ini)
}

/// `WeaponTypeClass::Allowed_Threats`.
///
/// # Safety
/// `weapon` must be live and its `Bullet` must be non-null, as the shipped
/// method dereferences it.
pub unsafe fn allowed_threats(weapon: *const WeaponTypeClass) -> ThreatType {
    generated::WeaponTypeClass::Allowed_Threats(weapon)
}

/// `WeaponTypeClass::Is_Wall_Destroyer`.
///
/// # Safety
/// `weapon` must be live.
pub unsafe fn is_wall_destroyer(weapon: *const WeaponTypeClass) -> bool {
    generated::WeaponTypeClass::Is_Wall_Destroyer(weapon)
}

/// `Weapon_From_Name`.
///
/// # Safety
/// `name` must be a valid C string or null.
pub unsafe fn weapon_from_name(name: *const c_char) -> WeaponType {
    init();
    generated::Weapon_From_Name_19(name)
}

/// `Armor_From_Name`.
///
/// # Safety
/// `name` must be a valid C string or null.
pub unsafe fn armor_from_name(name: *const c_char) -> ArmorType {
    init();
    generated::Armor_From_Name_20(name)
}

/// The weapon heap's active count.
pub fn heap_count() -> i32 {
    init();
    unsafe { generated::WeaponHeap::Count(generated::Weapons_18_get()) }
}

/// The translated heap's capacity (`WEAPON_HEAP_CAPACITY`).
pub fn heap_capacity() -> i32 {
    init();
    unsafe { generated::WeaponHeap::Capacity(generated::Weapons_18_get()) }
}

/// `WeaponHeap::Ptr`.
///
/// # Safety
/// `index` must be inside the active pointer list.
pub unsafe fn heap_ptr(index: i32) -> *mut WeaponTypeClass {
    init();
    generated::WeaponHeap::Ptr(generated::Weapons_18_get(), index)
}

/// `WeaponHeap::ID`.
///
/// # Safety
/// `pointer` must be null or belong to the weapon heap.
pub unsafe fn heap_id(pointer: *const WeaponTypeClass) -> i32 {
    init();
    generated::WeaponHeap::ID(generated::Weapons_18_get(), pointer)
}

/// Replace the weapon heap with a fresh one, so a case starts from a clean
/// table.
pub fn free_all() {
    init();
    unsafe {
        *generated::Weapons_18_get_mut() = <generated::WeaponHeap as Default>::default();
    }
}

/// `sizeof(WeaponTypeClass)`.
pub fn size() -> usize {
    std::mem::size_of::<WeaponTypeClass>()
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

/// `WarheadHeap::Ptr`.
///
/// # Safety
/// `index` must be inside the active warhead table.
pub unsafe fn warhead_ptr(index: i32) -> *mut WarheadTypeClass {
    init();
    generated::WarheadHeap::Ptr(generated::table_9_get(), index)
}

/// `BulletHeap::Ptr`.
///
/// # Safety
/// `index` must be inside the active bullet table.
pub unsafe fn bullet_ptr(index: i32) -> *mut BulletTypeClass {
    init();
    generated::BulletHeap::Ptr(generated::table_11_get(), index)
}

/// Set the weapon's speed field, for the typed-default differential.
///
/// # Safety
/// `weapon` must be live.
pub unsafe fn set_max_speed(weapon: *mut WeaponTypeClass, speed: MPHType) {
    (*weapon).MaxSpeed = speed;
}

/// Attach the warhead table entry `warhead` to `weapon`.
///
/// # Safety
/// `weapon` must be live and the warhead table must hold `warhead`.
pub unsafe fn set_warhead(weapon: *mut WeaponTypeClass, warhead: WarheadType) {
    init();
    (*weapon).WarheadPtr = if warhead == WarheadType_WARHEAD_NONE {
        std::ptr::null()
    } else {
        generated::WarheadHeap::Ptr(generated::table_9_get(), warhead as i32) as *const _
    };
}

/// Attach the bullet table entry `bullet` to `weapon`.
///
/// # Safety
/// `weapon` must be live and the bullet table must hold `bullet`.
pub unsafe fn set_bullet(weapon: *mut WeaponTypeClass, bullet: BulletType) {
    init();
    (*weapon).Bullet = if bullet == BulletType_BULLET_NONE {
        std::ptr::null()
    } else {
        generated::BulletHeap::Ptr(generated::table_11_get(), bullet as i32) as *const _
    };
}

/// Reset the foreign warhead table to empty.
pub fn warheads_reset() {
    init();
    unsafe {
        *generated::table_9_get_mut() = <generated::WarheadHeap as Default>::default();
    }
}

/// Seed one warhead table entry. The shipped heap is indexed by type, so this
/// appends in `WarheadType` order.
///
/// # Safety
/// `name` must outlive the table's use of it.
pub unsafe fn warhead_add(warhead: WarheadType, name: *const c_char, wall: bool) {
    init();
    let heap = generated::table_9_get_mut();
    let pointer = generated::WarheadHeap::Alloc(heap);
    (*pointer).ID = warhead as i32;
    (*pointer).IniName = name;
    (*pointer).IsWallDestroyer = wall;
}

/// Reset the foreign bullet table to empty.
pub fn bullets_reset() {
    init();
    unsafe {
        *generated::table_11_get_mut() = <generated::BulletHeap as Default>::default();
    }
}

/// Seed one bullet table entry.
///
/// # Safety
/// `name` must outlive the table's use of it.
pub unsafe fn bullet_add(
    bullet: BulletType,
    name: *const c_char,
    anti_air: bool,
    anti_ground: bool,
) {
    init();
    let heap = generated::table_11_get_mut();
    let pointer = generated::BulletHeap::Alloc(heap);
    (*pointer).ID = bullet as i32;
    (*pointer).IniName = name;
    (*pointer).IsAntiAircraft = anti_air as u32;
    (*pointer).IsAntiGround = anti_ground as u32;
}

/// The object's observable state, in `WEAPON.H:56-120` order: `ID`, the four
/// flags, `Burst`, the bullet's ID (or -1), `Attack`, `MaxSpeed`, the
/// warhead's ID (or -1), `ROF`, `Range`, `Sound`, `Anim`.
///
/// # Safety
/// `weapon` must be a live object.
pub unsafe fn snapshot(weapon: *const WeaponTypeClass) -> [i64; SNAPSHOT_LEN] {
    let weapon = &*weapon;
    let mut out = [0i64; SNAPSHOT_LEN];
    out[0] = weapon.ID as i64;
    out[1] = weapon.IsTurboBoosted as i64;
    out[2] = weapon.IsSupressed as i64;
    out[3] = weapon.IsCamera as i64;
    out[4] = weapon.IsElectric as i64;
    out[5] = weapon.Burst as i64;
    out[6] = if weapon.Bullet.is_null() {
        -1
    } else {
        (*weapon.Bullet).ID as i64
    };
    out[7] = weapon.Attack as i64;
    out[8] = weapon.MaxSpeed as i64;
    out[9] = if weapon.WarheadPtr.is_null() {
        -1
    } else {
        (*weapon.WarheadPtr).ID as i64
    };
    out[10] = weapon.ROF as i64;
    out[11] = weapon.Range as i64;
    out[12] = weapon.Sound as i64;
    out[13] = weapon.Anim as i64;
    out
}

// ---------------------------------------------------------------------------
// C ABI for `cpp/harness/weapon_diff.cpp`.
// ---------------------------------------------------------------------------

/// # Safety
/// `name` must be a valid C string that outlives the object.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_create(name: *const c_char) -> *mut WeaponTypeClass {
    new_weapon(name)
}

/// # Safety
/// `weapon` must come from `cnc_weapon_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_destroy(weapon: *mut WeaponTypeClass) {
    delete_weapon(weapon);
}

/// # Safety
/// `weapon` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_destruct(weapon: *mut WeaponTypeClass) {
    destruct_weapon(weapon);
}

/// # Safety
/// `weapon` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_name(weapon: *const WeaponTypeClass) -> *const c_char {
    name(weapon)
}

/// # Safety
/// `weapon` must be live and `out` hold `SNAPSHOT_LEN` i64s.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_snapshot(
    weapon: *const WeaponTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if weapon.is_null() || out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let values = snapshot(weapon);
    std::ptr::copy_nonoverlapping(values.as_ptr(), out, SNAPSHOT_LEN);
    SNAPSHOT_LEN
}

/// # Safety
/// Both pointers must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_read_ini(
    weapon: *mut WeaponTypeClass,
    ini: *mut CCINIClass,
) -> i32 {
    i32::from(read_ini(weapon, ini))
}

/// # Safety
/// The heap must hold at least `weapon` entries.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_as_pointer(weapon: WeaponType) -> *mut WeaponTypeClass {
    as_pointer(weapon)
}

/// # Safety
/// `weapon` must be live with a non-null `Bullet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_allowed_threats(weapon: *const WeaponTypeClass) -> i32 {
    allowed_threats(weapon) as i32
}

/// # Safety
/// `weapon` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_is_wall_destroyer(weapon: *const WeaponTypeClass) -> i32 {
    i32::from(is_wall_destroyer(weapon))
}

/// # Safety
/// `name` must be a valid C string or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_from_name(name: *const c_char) -> WeaponType {
    weapon_from_name(name)
}

/// # Safety
/// `name` must be a valid C string or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_armor_from_name(name: *const c_char) -> ArmorType {
    armor_from_name(name)
}

#[no_mangle]
pub extern "C" fn cnc_weapon_heap_count() -> i32 {
    heap_count()
}

#[no_mangle]
pub extern "C" fn cnc_weapon_heap_capacity() -> i32 {
    heap_capacity()
}

/// # Safety
/// `index` must be inside the active pointer list.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_heap_ptr(index: i32) -> *mut WeaponTypeClass {
    heap_ptr(index)
}

/// # Safety
/// `pointer` must be null or belong to the weapon heap.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_heap_id(pointer: *const WeaponTypeClass) -> i32 {
    heap_id(pointer)
}

#[no_mangle]
pub extern "C" fn cnc_weapon_free_all() {
    free_all()
}

#[no_mangle]
pub extern "C" fn cnc_weapon_size() -> usize {
    size()
}

/// # Safety
/// `weapon` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_set_speed(weapon: *mut WeaponTypeClass, speed: MPHType) {
    set_max_speed(weapon, speed)
}

/// # Safety
/// `weapon` must be live and the warhead table must hold `warhead`.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_set_warhead(
    weapon: *mut WeaponTypeClass,
    warhead: WarheadType,
) {
    set_warhead(weapon, warhead)
}

/// # Safety
/// `weapon` must be live and the bullet table must hold `bullet`.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_set_bullet(weapon: *mut WeaponTypeClass, bullet: BulletType) {
    set_bullet(weapon, bullet)
}

/// # Safety
/// `index` must be inside the active warhead table.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_warhead_ptr(index: i32) -> *mut WarheadTypeClass {
    warhead_ptr(index)
}

/// # Safety
/// `index` must be inside the active bullet table.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_bullet_ptr(index: i32) -> *mut BulletTypeClass {
    bullet_ptr(index)
}

/// # Safety
/// `name` must outlive the table's use of it.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_warheads_reset() {
    warheads_reset()
}

/// # Safety
/// `name` must outlive the table's use of it.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_warhead_add(
    warhead: WarheadType,
    name: *const c_char,
    wall: i32,
) {
    warhead_add(warhead, name, wall != 0)
}

/// # Safety
/// `name` must outlive the table's use of it.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_bullets_reset() {
    bullets_reset()
}

/// # Safety
/// `name` must outlive the table's use of it.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_bullet_add(
    bullet: BulletType,
    name: *const c_char,
    anti_air: i32,
    anti_ground: i32,
) {
    bullet_add(bullet, name, anti_air != 0, anti_ground != 0)
}

#[no_mangle]
pub extern "C" fn cnc_weapon_ini_create() -> *mut CCINIClass {
    ini_new()
}

/// # Safety
/// `ini` must come from `cnc_weapon_ini_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_ini_destroy(ini: *mut CCINIClass) {
    ini_destroy(ini)
}

/// # Safety
/// All strings must outlive the table's use of them.
#[no_mangle]
pub unsafe extern "C" fn cnc_weapon_ini_put(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) -> i32 {
    i32::from(ini_put(ini, section, entry, value))
}
