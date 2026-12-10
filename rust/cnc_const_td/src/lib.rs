//! The game constant tables from `TIBERIANDAWN/CONST.CPP`.
//!
//! The shipped unit is data only: 18 initialised globals and no functions.
//! Measured: 248 own live lines, class set `['WarheadTypeClass',
//! 'WeaponTypeClass']` -- both appear only as the element type of a constant
//! table. The translation keeps the shipped arrays as they are; this module is
//! the safe read surface plus the C ABI the differential harness uses.
//!
//! The widths are the shipped Win32 ones: `COORDINATE` and `CELL` are 32 and
//! 16 bits. `MAP_CELL_W` is **64** in Tiberian Dawn (`DEFINES.H:269`:
//! `MAP_CELL_MAX_X_BITS` is 6), which is why `AdjacentCell[0]` is -64 here and
//! -128 in the Red Alert twin.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_must_use)]
#![allow(private_interfaces)]
#![allow(unused_unsafe)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, CStr};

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
mod generated;

/// The table ids [`cnc_const_td_table`] understands: the shipped declaration
/// order.
pub mod tables {
    pub const SOURCE_NAMES: u32 = 0;
    pub const STOPPING_COORD_ABS: u32 = 1;
    pub const WEAPONS: u32 = 2;
    pub const WARHEADS: u32 = 3;
    pub const PIXEL2LEPTON: u32 = 4;
    pub const ADJACENT_CELL: u32 = 5;
    pub const ADJACENT_COORD: u32 = 6;
    pub const FACING8: u32 = 7;
    pub const FACING32: u32 = 8;
    pub const GROUND: u32 = 9;
    pub const THEATERS: u32 = 10;
    pub const REMAP_GOLD: u32 = 11;
    pub const REMAP_RED: u32 = 12;
    pub const REMAP_BLUE: u32 = 13;
    pub const REMAP_ORANGE: u32 = 14;
    pub const REMAP_GREEN: u32 = 15;
    pub const REMAP_LTBLUE: u32 = 16;
    pub const REMAP_NONE: u32 = 17;
}

pub use generated::{
    AnimType, ArmorType, BulletType, GroundType, TheaterDataType, VocType, WarheadType,
    WarheadTypeClass, WeaponTypeClass,
};

// The translated enumerators carry the enum name as a prefix; publish the
// shipped spellings the tables and callers use.
pub use generated::{
    AnimType_ANIM_CHEM_N as ANIM_CHEM_N, AnimType_ANIM_FLAME_N as ANIM_FLAME_N,
    AnimType_ANIM_GUN_N as ANIM_GUN_N, AnimType_ANIM_MUZZLE_FLASH as ANIM_MUZZLE_FLASH,
    AnimType_ANIM_NONE as ANIM_NONE, BulletType_BULLET_APDS as BULLET_APDS,
    BulletType_BULLET_BULLET as BULLET_BULLET, BulletType_BULLET_CHEMSPRAY as BULLET_CHEMSPRAY,
    BulletType_BULLET_COUNT as BULLET_COUNT, BulletType_BULLET_FLAME as BULLET_FLAME,
    BulletType_BULLET_GRENADE as BULLET_GRENADE, BulletType_BULLET_HE as BULLET_HE,
    BulletType_BULLET_HEADBUTT as BULLET_HEADBUTT,
    BulletType_BULLET_HONEST_JOHN as BULLET_HONEST_JOHN, BulletType_BULLET_LASER as BULLET_LASER,
    BulletType_BULLET_NAPALM as BULLET_NAPALM, BulletType_BULLET_NONE as BULLET_NONE,
    BulletType_BULLET_NUKE_DOWN as BULLET_NUKE_DOWN, BulletType_BULLET_NUKE_UP as BULLET_NUKE_UP,
    BulletType_BULLET_SAM as BULLET_SAM, BulletType_BULLET_SNIPER as BULLET_SNIPER,
    BulletType_BULLET_SPREADFIRE as BULLET_SPREADFIRE, BulletType_BULLET_SSM as BULLET_SSM,
    BulletType_BULLET_SSM2 as BULLET_SSM2, BulletType_BULLET_TOW as BULLET_TOW,
    BulletType_BULLET_TREXBITE as BULLET_TREXBITE, VocType_VOC_BAZOOKA as VOC_BAZOOKA,
    VocType_VOC_DINOATK1 as VOC_DINOATK1, VocType_VOC_FLAMER1 as VOC_FLAMER1,
    VocType_VOC_LASER as VOC_LASER, VocType_VOC_MGUN11 as VOC_MGUN11,
    VocType_VOC_MGUN2 as VOC_MGUN2, VocType_VOC_MINI as VOC_MINI, VocType_VOC_NONE as VOC_NONE,
    VocType_VOC_RIFLE as VOC_RIFLE, VocType_VOC_ROCKET1 as VOC_ROCKET1,
    VocType_VOC_ROCKET2 as VOC_ROCKET2, VocType_VOC_SNIPER as VOC_SNIPER,
    VocType_VOC_TANK1 as VOC_TANK1, VocType_VOC_TANK2 as VOC_TANK2, VocType_VOC_TANK3 as VOC_TANK3,
    VocType_VOC_TANK4 as VOC_TANK4, VocType_VOC_TOSS as VOC_TOSS,
    WarheadType_WARHEAD_AP as WARHEAD_AP, WarheadType_WARHEAD_COUNT as WARHEAD_TYPE_COUNT,
    WarheadType_WARHEAD_FEEDME as WARHEAD_FEEDME, WarheadType_WARHEAD_FIRE as WARHEAD_FIRE,
    WarheadType_WARHEAD_FIST as WARHEAD_FIST, WarheadType_WARHEAD_FOOT as WARHEAD_FOOT,
    WarheadType_WARHEAD_HE as WARHEAD_HE, WarheadType_WARHEAD_HEADBUTT as WARHEAD_HEADBUTT,
    WarheadType_WARHEAD_HOLLOW_POINT as WARHEAD_HOLLOW_POINT,
    WarheadType_WARHEAD_LASER as WARHEAD_LASER, WarheadType_WARHEAD_NONE as WARHEAD_NONE,
    WarheadType_WARHEAD_PB as WARHEAD_PB, WarheadType_WARHEAD_SA as WARHEAD_SA,
    WarheadType_WARHEAD_SPORE as WARHEAD_SPORE,
};

/// The `WeaponTypeClass`/`WarheadTypeClass` member widths, in bytes.
pub const COORDINATE_BYTES: usize = 4;
pub const CELL_BYTES: usize = 2;

/// `SOURCE_COUNT` (`DEFINES.H:2452`).
pub const SOURCE_COUNT: usize = 11;
/// `WEAPON_COUNT` (`DEFINES.H:1839`), with the example-mod row compiled out.
pub const WEAPON_COUNT: usize = 25;
/// `WARHEAD_COUNT` (`DEFINES.H:1797`).
pub const WARHEAD_COUNT: usize = 12;
/// `ARMOR_COUNT` (`DEFINES.H:1856`).
pub const ARMOR_COUNT: usize = 5;
/// `FACING_COUNT` (`DEFINES.H:2083`).
pub const FACING_COUNT: usize = 8;
/// `LAND_COUNT` (`DEFINES.H:1980`).
pub const LAND_COUNT: usize = 7;
/// `THEATER_COUNT` (`DEFINES.H:1994`).
pub const THEATER_COUNT: usize = 4;
/// `SPEED_COUNT` (`DEFINES.H:2173`).
pub const SPEED_COUNT: usize = 7;
/// `MAP_CELL_W` (`DEFINES.H:275`, `1 << MAP_CELL_MAX_X_BITS`).
pub const MAP_CELL_W: u32 = 64;

/// A table as the C ABI sees it: first element, element count, element width.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TableView {
    pub ptr: *const u8,
    pub len: usize,
    pub elem: usize,
}

fn view<T>(slice: &[T]) -> TableView {
    TableView {
        ptr: slice.as_ptr() as *const u8,
        len: slice.len(),
        elem: std::mem::size_of::<T>(),
    }
}

pub fn source_names_raw() -> &'static [*const c_char; SOURCE_COUNT] {
    unsafe { generated::SourceName_0_get() }
}
pub fn stopping_coord_abs() -> &'static [u32; 5] {
    unsafe { generated::StoppingCoordAbs_1_get() }
}
pub fn weapons() -> &'static [WeaponTypeClass; WEAPON_COUNT] {
    unsafe { generated::Weapons_2_get() }
}
pub fn warheads() -> &'static [WarheadTypeClass; WARHEAD_COUNT] {
    unsafe { generated::Warheads_3_get() }
}
pub fn pixel2lepton() -> &'static [u8; 24] {
    unsafe { generated::Pixel2Lepton_4_get() }
}
pub fn adjacent_cell() -> &'static [i16; FACING_COUNT] {
    unsafe { generated::AdjacentCell_5_get() }
}
pub fn adjacent_coord() -> &'static [u32; FACING_COUNT] {
    unsafe { generated::AdjacentCoord_6_get() }
}
pub fn facing8() -> &'static [u8; 256] {
    unsafe { generated::Facing8_7_get() }
}
pub fn facing32() -> &'static [u8; 256] {
    unsafe { generated::Facing32_8_get() }
}
pub fn ground() -> &'static [GroundType; LAND_COUNT] {
    unsafe { generated::Ground_9_get() }
}
pub fn theaters() -> &'static [TheaterDataType; THEATER_COUNT] {
    unsafe { generated::Theaters_10_get() }
}

pub fn remap_gold() -> &'static [u8; 256] {
    unsafe { generated::RemapGold_11_get() }
}
pub fn remap_red() -> &'static [u8; 256] {
    unsafe { generated::RemapRed_12_get() }
}
pub fn remap_blue() -> &'static [u8; 256] {
    unsafe { generated::RemapBlue_13_get() }
}
pub fn remap_orange() -> &'static [u8; 256] {
    unsafe { generated::RemapOrange_14_get() }
}
pub fn remap_green() -> &'static [u8; 256] {
    unsafe { generated::RemapGreen_15_get() }
}
pub fn remap_ltblue() -> &'static [u8; 256] {
    unsafe { generated::RemapLtBlue_16_get() }
}
pub fn remap_none() -> &'static [u8; 256] {
    unsafe { generated::RemapNone_17_get() }
}

/// The shipped C string at `index`, or `None` when the pointer is null.
pub fn string_at(table: &[*const c_char], index: usize) -> Option<&'static str> {
    let ptr = *table.get(index)?;
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or(""))
}

pub fn source_name(index: usize) -> Option<&'static str> {
    string_at(source_names_raw(), index)
}

/// The fixed char array as a byte slice, with the NUL padding kept.
fn fixed_bytes<const N: usize>(arr: &[c_char; N]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(arr.as_ptr() as *const u8, N) }
}

pub fn theater_name(index: usize) -> Option<&'static [u8]> {
    theaters().get(index).map(|t| fixed_bytes(&t.Name))
}
pub fn theater_root(index: usize) -> Option<&'static [u8]> {
    theaters().get(index).map(|t| fixed_bytes(&t.Root))
}
pub fn theater_suffix(index: usize) -> Option<&'static [u8]> {
    theaters().get(index).map(|t| fixed_bytes(&t.Suffix))
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// The table `id` names, or a zero-length view for an unknown id.
#[no_mangle]
pub unsafe extern "C" fn cnc_const_td_table(id: u32) -> TableView {
    match id {
        tables::SOURCE_NAMES => view(source_names_raw()),
        tables::STOPPING_COORD_ABS => view(stopping_coord_abs()),
        tables::WEAPONS => view(weapons()),
        tables::WARHEADS => view(warheads()),
        tables::PIXEL2LEPTON => view(pixel2lepton()),
        tables::ADJACENT_CELL => view(adjacent_cell()),
        tables::ADJACENT_COORD => view(adjacent_coord()),
        tables::FACING8 => view(facing8()),
        tables::FACING32 => view(facing32()),
        tables::GROUND => view(ground()),
        tables::THEATERS => view(theaters()),
        tables::REMAP_GOLD => view(remap_gold()),
        tables::REMAP_RED => view(remap_red()),
        tables::REMAP_BLUE => view(remap_blue()),
        tables::REMAP_ORANGE => view(remap_orange()),
        tables::REMAP_GREEN => view(remap_green()),
        tables::REMAP_LTBLUE => view(remap_ltblue()),
        tables::REMAP_NONE => view(remap_none()),
        _ => TableView {
            ptr: std::ptr::null(),
            len: 0,
            elem: 0,
        },
    }
}

/// The shipped land count (the Red Alert twin has 9).
#[no_mangle]
pub extern "C" fn cnc_const_td_land_count() -> usize {
    LAND_COUNT
}

/// The shipped theater count (the Red Alert twin has 3).
#[no_mangle]
pub extern "C" fn cnc_const_td_theater_count() -> usize {
    THEATER_COUNT
}
