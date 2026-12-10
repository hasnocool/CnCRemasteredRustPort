//! The game constant tables from `REDALERT/CONST.CPP`.
//!
//! The shipped unit is data only: 38 initialised globals, no functions and no
//! classes. Measured: 586 own live lines with an empty class set. The
//! translation keeps the shipped arrays as they are; this module is the safe
//! read surface plus the C ABI the differential harness and the hybrid build
//! use.
//!
//! The widths are the shipped MSVC ones, not the host's: `PlayCodes`,
//! `CheatCodes`, `EditorCodes`, `COORDINATE` and `CELL` are 32-, 32-, 32-,
//! 32- and 16-bit. `Keys` is the 73-byte public-key-only spelling because
//! `CHEAT_KEYS` is not defined in the shipped build.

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

/// The table ids [`cnc_const_table`] understands. They are the shipped
/// declaration order, so a caller and this crate agree without a second enum.
pub mod tables {
    pub const PLAY_CODES: u32 = 0;
    pub const CHEAT_CODES: u32 = 1;
    pub const EDITOR_CODES: u32 = 2;
    pub const MISSIONS: u32 = 3;
    pub const SPECIAL_WEAPON_HELP: u32 = 4;
    pub const SPECIAL_WEAPON_FILE: u32 = 5;
    pub const QUARRY_NAMES: u32 = 6;
    pub const FORMATION_NAMES: u32 = 7;
    pub const SOURCE_NAMES: u32 = 8;
    pub const ARMOR_NAMES: u32 = 9;
    pub const TEST_STRING: u32 = 10;
    pub const VQ_NAMES: u32 = 11;
    pub const STOPPING_COORD_ABS: u32 = 12;
    pub const PIXEL2LEPTON: u32 = 13;
    pub const ADJACENT_CELL: u32 = 14;
    pub const ADJACENT_COORD: u32 = 15;
    pub const CRATE_SHARES: u32 = 16;
    pub const CRATE_ANIMS: u32 = 17;
    pub const CRATE_DATA: u32 = 18;
    pub const CRATE_NAMES: u32 = 19;
    pub const FACING8: u32 = 20;
    pub const FACING16: u32 = 21;
    pub const ROTATION16: u32 = 22;
    pub const FACING32: u32 = 23;
    pub const GROUND_COLOR: u32 = 24;
    pub const SNOW_COLOR: u32 = 25;
    pub const GROUND: u32 = 26;
    pub const THEATERS: u32 = 27;
    pub const REMAP_CIV2: u32 = 28;
    pub const REMAP_CIV4: u32 = 29;
    pub const REMAP_CIV5: u32 = 30;
    pub const REMAP_CIV6: u32 = 31;
    pub const REMAP_CIV7: u32 = 32;
    pub const REMAP_CIV8: u32 = 33;
    pub const REMAP_CIV9: u32 = 34;
    pub const REMAP_CIV10: u32 = 35;
    pub const REMAP_EMBER: u32 = 36;
    pub const KEYS: u32 = 37;
}

pub use generated::{GroundType, TheaterDataType};

pub const MISSION_COUNT: usize = 23;
pub const SPC_COUNT: usize = 8;
pub const QUARRY_COUNT: usize = 12;
pub const FORMATION_COUNT: usize = 9;
pub const SOURCE_COUNT: usize = 5;
pub const ARMOR_COUNT: usize = 5;
pub const VQ_COUNT: usize = 124;
pub const FACING_COUNT: usize = 8;
pub const CRATE_COUNT: usize = 18;
pub const LAND_COUNT: usize = 9;
pub const THEATER_COUNT: usize = 3;

/// A table as the C ABI sees it: the first element, the element count and the
/// element width. The width is part of the answer because the tables hold
/// different types and the caller checks the layout rather than assuming it.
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

pub fn play_codes() -> &'static [u32; 5] {
    unsafe { generated::PlayCodes_0_get() }
}
pub fn cheat_codes() -> &'static [u32; 11] {
    unsafe { generated::CheatCodes_1_get() }
}
pub fn editor_codes() -> &'static [u32; 6] {
    unsafe { generated::EditorCodes_2_get() }
}

pub fn missions_raw() -> &'static [*const c_char; MISSION_COUNT] {
    unsafe { generated::Missions_3_get() }
}
pub fn special_weapon_help() -> &'static [i32; SPC_COUNT] {
    unsafe { generated::SpecialWeaponHelp_4_get() }
}
pub fn special_weapon_file_raw() -> &'static [*const c_char; SPC_COUNT] {
    unsafe { generated::SpecialWeaponFile_5_get() }
}
pub fn quarry_names_raw() -> &'static [*const c_char; QUARRY_COUNT] {
    unsafe { generated::QuarryName_6_get() }
}
pub fn formation_names_raw() -> &'static [*const c_char; FORMATION_COUNT] {
    unsafe { generated::FormationName_7_get() }
}
pub fn source_names_raw() -> &'static [*const c_char; SOURCE_COUNT] {
    unsafe { generated::SourceName_8_get() }
}
pub fn armor_names_raw() -> &'static [*const c_char; ARMOR_COUNT] {
    unsafe { generated::ArmorName_9_get() }
}
pub fn test_string() -> &'static [c_char; 78] {
    // The shipped `char * __test__` points at a 78-byte literal (77 + NUL).
    unsafe {
        let ptr = *generated::__test___10_get();
        &*(ptr as *const [c_char; 78])
    }
}
pub fn vq_names_raw() -> &'static [*const c_char; VQ_COUNT] {
    unsafe { generated::VQName_11_get() }
}

pub fn stopping_coord_abs() -> &'static [u32; 5] {
    unsafe { generated::StoppingCoordAbs_12_get() }
}
pub fn pixel2lepton() -> &'static [u8; 24] {
    unsafe { generated::Pixel2Lepton_13_get() }
}
pub fn adjacent_cell() -> &'static [i16; FACING_COUNT] {
    unsafe { generated::AdjacentCell_14_get() }
}
pub fn adjacent_coord() -> &'static [u32; FACING_COUNT] {
    unsafe { generated::AdjacentCoord_15_get() }
}

pub fn crate_shares() -> &'static [i32; CRATE_COUNT] {
    unsafe { generated::CrateShares_16_get() }
}
pub fn crate_anims() -> &'static [i8; CRATE_COUNT] {
    unsafe { generated::CrateAnims_17_get() }
}
pub fn crate_data() -> &'static [i32; CRATE_COUNT] {
    unsafe { generated::CrateData_18_get() }
}
pub fn crate_names_raw() -> &'static [*const c_char; CRATE_COUNT] {
    unsafe { generated::CrateNames_19_get() }
}

pub fn facing8() -> &'static [u8; 256] {
    unsafe { generated::Facing8_20_get() }
}
pub fn facing16() -> &'static [u8; 256] {
    unsafe { generated::Facing16_21_get() }
}
pub fn rotation16() -> &'static [i8; 256] {
    unsafe { generated::Rotation16_22_get() }
}
pub fn facing32() -> &'static [u8; 256] {
    unsafe { generated::Facing32_23_get() }
}

pub fn ground_color() -> &'static [i32; LAND_COUNT] {
    unsafe { generated::GroundColor_24_get() }
}
pub fn snow_color() -> &'static [i32; LAND_COUNT] {
    unsafe { generated::SnowColor_25_get() }
}
pub fn ground() -> &'static [GroundType; LAND_COUNT] {
    unsafe { generated::Ground_26_get() }
}
pub fn theaters() -> &'static [TheaterDataType; THEATER_COUNT] {
    unsafe { generated::Theaters_27_get() }
}

pub fn remap_civ2() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv2_28_get() }
}
pub fn remap_civ4() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv4_29_get() }
}
pub fn remap_civ5() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv5_30_get() }
}
pub fn remap_civ6() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv6_31_get() }
}
pub fn remap_civ7() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv7_32_get() }
}
pub fn remap_civ8() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv8_33_get() }
}
pub fn remap_civ9() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv9_34_get() }
}
pub fn remap_civ10() -> &'static [u8; 256] {
    unsafe { generated::RemapCiv10_35_get() }
}
pub fn remap_ember() -> &'static [u8; 256] {
    unsafe { generated::RemapEmber_36_get() }
}

pub fn keys() -> &'static [c_char; 73] {
    unsafe { generated::Keys_37_get() }
}

/// The shipped C string at `index`, or `None` when the pointer is null.
pub fn string_at(table: &[*const c_char], index: usize) -> Option<&'static str> {
    let ptr = *table.get(index)?;
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or(""))
}

pub fn mission(index: usize) -> Option<&'static str> {
    string_at(missions_raw(), index)
}
pub fn special_weapon_file(index: usize) -> Option<&'static str> {
    string_at(special_weapon_file_raw(), index)
}
pub fn quarry_name(index: usize) -> Option<&'static str> {
    string_at(quarry_names_raw(), index)
}
pub fn formation_name(index: usize) -> Option<&'static str> {
    string_at(formation_names_raw(), index)
}
pub fn source_name(index: usize) -> Option<&'static str> {
    string_at(source_names_raw(), index)
}
pub fn armor_name(index: usize) -> Option<&'static str> {
    string_at(armor_names_raw(), index)
}
pub fn vq_name(index: usize) -> Option<&'static str> {
    string_at(vq_names_raw(), index)
}
pub fn crate_name(index: usize) -> Option<&'static str> {
    string_at(crate_names_raw(), index)
}

/// The `Keys` bytes as a byte slice, without assuming the C `char` sign.
pub fn keys_bytes() -> &'static [u8] {
    unsafe { std::slice::from_raw_parts(keys().as_ptr() as *const u8, keys().len()) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// The table `id` names, or a zero-length view for an unknown id.
#[no_mangle]
pub unsafe extern "C" fn cnc_const_table(id: u32) -> TableView {
    match id {
        tables::PLAY_CODES => view(play_codes()),
        tables::CHEAT_CODES => view(cheat_codes()),
        tables::EDITOR_CODES => view(editor_codes()),
        tables::MISSIONS => view(missions_raw()),
        tables::SPECIAL_WEAPON_HELP => view(special_weapon_help()),
        tables::SPECIAL_WEAPON_FILE => view(special_weapon_file_raw()),
        tables::QUARRY_NAMES => view(quarry_names_raw()),
        tables::FORMATION_NAMES => view(formation_names_raw()),
        tables::SOURCE_NAMES => view(source_names_raw()),
        tables::ARMOR_NAMES => view(armor_names_raw()),
        tables::TEST_STRING => TableView {
            ptr: *generated::__test___10_get() as *const u8,
            len: 78,
            elem: 1,
        },
        tables::VQ_NAMES => view(vq_names_raw()),
        tables::STOPPING_COORD_ABS => view(stopping_coord_abs()),
        tables::PIXEL2LEPTON => view(pixel2lepton()),
        tables::ADJACENT_CELL => view(adjacent_cell()),
        tables::ADJACENT_COORD => view(adjacent_coord()),
        tables::CRATE_SHARES => view(crate_shares()),
        tables::CRATE_ANIMS => view(crate_anims()),
        tables::CRATE_DATA => view(crate_data()),
        tables::CRATE_NAMES => view(crate_names_raw()),
        tables::FACING8 => view(facing8()),
        tables::FACING16 => view(facing16()),
        tables::ROTATION16 => view(rotation16()),
        tables::FACING32 => view(facing32()),
        tables::GROUND_COLOR => view(ground_color()),
        tables::SNOW_COLOR => view(snow_color()),
        tables::GROUND => view(ground()),
        tables::THEATERS => view(theaters()),
        tables::REMAP_CIV2 => view(remap_civ2()),
        tables::REMAP_CIV4 => view(remap_civ4()),
        tables::REMAP_CIV5 => view(remap_civ5()),
        tables::REMAP_CIV6 => view(remap_civ6()),
        tables::REMAP_CIV7 => view(remap_civ7()),
        tables::REMAP_CIV8 => view(remap_civ8()),
        tables::REMAP_CIV9 => view(remap_civ9()),
        tables::REMAP_CIV10 => view(remap_civ10()),
        tables::REMAP_EMBER => view(remap_ember()),
        tables::KEYS => view(keys()),
        _ => TableView {
            ptr: std::ptr::null(),
            len: 0,
            elem: 0,
        },
    }
}

/// The shipped VQ count, which is the one count a first reading guessed low.
#[no_mangle]
pub extern "C" fn cnc_const_vq_count() -> usize {
    VQ_COUNT
}
