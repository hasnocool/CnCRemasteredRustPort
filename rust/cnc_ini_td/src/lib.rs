//! TD scenario loader/saver -- `TIBERIANDAWN/INI.CPP`, translated.
//!
//! The unit is `Set_Scenario_Name`, `Read_Scenario_Ini`,
//! `Read_Scenario_Ini_File`, `Read_Movies_From_Scenario_Ini`,
//! `Write_Scenario_Ini`, `Scan_Place_Object` and the file-static
//! multiplayer helpers (`Assign_Houses`, `Remove_AI_Players`,
//! `Reserve_Infantry`/`Reserve_Unit`, `Create_Units`, `Sort_Cells`,
//! `Furthest_Cell`, `Clip_Scatter`, `Clip_Move`). Measured with
//! `tools/measure_units.py --defines shipped TIBERIANDAWN/INI.CPP`:
//! **1060 own live lines**, class set `['AircraftClass', 'BuildingClass',
//! 'CCFileClass', 'HouseClass', 'HouseTypeClass', 'InfantryClass',
//! 'ObjectClass', 'OverlayClass', 'SmudgeClass', 'TeamTypeClass',
//! 'TechnoClass', 'TemplateClass', 'TerrainClass', 'TriggerClass',
//! 'UnitClass']`.
//!
//! The shipped build pins `USE_RA_AI`, `NEWMENU` and `CHEAT_KEYS`
//! (`TIBERIANDAWN/DEFINES.H:58,73,88`); the stub pins the same set, so the
//! `#ifndef USE_RA_AI` halves (human MCV creation, blitz randomisation)
//! and the `#ifdef OBSOLETE` player block stay compiled out exactly as
//! shipped, and `Write_Scenario_Ini`'s cheat-key body is live.
//!
//! Layout/seam notes (mirroring `cpp/extracted/ini_td/inistub.h`):
//!
//! * TD widths pinned: `CELL` signed short over the 64x64 map
//!   (`Cell_X` masks 6 bits, `Cell_Y` does not, as shipped),
//!   `COORDINATE` the 32-bit Win32 `unsigned long`, the char enums at
//!   shipped values. `ScenarioCRC`/`_ShapeBufferSize` are the host
//!   `unsigned long` (`u64`) on both sides, as in `cnc_event_td`.
//! * The Object/Techno/Unit/Infantry/Building hierarchy is
//!   de-virtualised: base fields are flattened into the derived structs
//!   by `tools/patch_ini_td_output.py` in base-first order, and the
//!   implicit derived-to-base conversions become explicit casts there.
//!   Deletes through `TechnoClass*` free without a derived destructor
//!   (the translator drops them; the stub dtors are empty).
//! * The object heaps are harness-filled recorder arrays; created
//!   objects are logged in the `CNC_Ini_Created*` registries instead of
//!   registering with the heaps. `CCFileClass` reads/writes the harness
//!   file registry. The WWGet/WWWrite profile functions are real
//!   parsers over the caller's buffer, translated from the stub header.
//! * `IRandom` is a seeded LCG recorder (shipped `Random_Pick` forwards
//!   to `IRandom`, whose stream is game state); seed it with
//!   `set_random_state` for deterministic runs.
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::goto;
pub use cnc_support::goto_block;
pub use cnc_support::libcshim;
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Stub-state accessors. The C++ side is `cpp/extracted/ini_td/inistub.cpp`;
// these drive the identical recorder state in `generated`.
// ---------------------------------------------------------------------------

// Only the macro below calls this, always with `addr_of_mut!` of a static
// cell, so the raw pointer is valid for the returned reference's lifetime.
fn force_cell<T>(cell: *mut std::cell::LazyCell<T>) -> &'static mut T {
    unsafe { std::cell::LazyCell::force_mut(&mut *cell) }
}

macro_rules! cell_mut {
    ($name:ident) => {
        force_cell(std::ptr::addr_of_mut!($name))
    };
}

fn copy_str(dst: &mut [std::ffi::c_char], src: &str) {
    let b = src.as_bytes();
    let n = b.len().min(dst.len() - 1);
    for i in 0..n {
        dst[i] = b[i] as std::ffi::c_char;
    }
    dst[n] = 0;
}

fn read_str(src: &[std::ffi::c_char]) -> String {
    let mut s = String::new();
    for &c in src.iter() {
        if c == 0 {
            break;
        }
        s.push(c as u8 as char);
    }
    s
}

/// Reset every recorder and game global to the `inistub.cpp` defaults and
/// restore the static-initializer state (house types, map dimensions).
pub fn reset_world() {
    *cell_mut!(CNC_Ini_RandomState_19) = 1;
    *cell_mut!(CNC_Ini_RandomCalls_20) = 0;
    *cell_mut!(CNC_Ini_UnlimboResult_24) = true;
    *cell_mut!(CNC_Ini_ForceCDResult_25) = true;
    *cell_mut!(CNC_Ini_MapReadBinaryResult_26) = true;
    *cell_mut!(CNC_Ini_MapReadBinaryFileResult_27) = true;
    *cell_mut!(CNC_Ini_InRadarResult_28) = true;
    *cell_mut!(CNC_Ini_ThemeFromName_29) = -1;
    *cell_mut!(CNC_Ini_HouseFromNameResult_30) = 0;
    *cell_mut!(CNC_Ini_ClearScenarioCalls_31) = 0;
    *cell_mut!(CNC_Ini_FixupScenarioCalls_32) = 0;
    *cell_mut!(CNC_Ini_ForceCDCalls_33) = 0;
    *cell_mut!(CNC_Ini_ForceCDLastArg_34) = 0;
    *cell_mut!(CNC_Ini_ProgEndCalls_35) = 0;
    cell_mut!(CNC_Ini_ProgEndLast_36)
        .iter_mut()
        .for_each(|v| *v = 0);
    *cell_mut!(CNC_Ini_DebugPrintCalls_37) = 0;
    cell_mut!(CNC_Ini_DebugPrintLast_38)
        .iter_mut()
        .for_each(|v| *v = 0);
    *cell_mut!(CNC_Ini_GlyphXAssignCalls_39) = 0;
    *cell_mut!(CNC_Ini_CallBackCalls_40) = 0;
    *cell_mut!(CNC_Ini_ThemeFromNameCalls_41) = 0;
    cell_mut!(CNC_Ini_ThemeFromNameLast_42)
        .iter_mut()
        .for_each(|v| *v = 0);
    cell_mut!(CNC_Ini_ThemeBaseName_43)
        .iter_mut()
        .for_each(|v| *v = 0);
    *cell_mut!(CNC_Ini_HouseFromNameCalls_44) = 0;
    cell_mut!(CNC_Ini_HouseFromNameLast_45)
        .iter_mut()
        .for_each(|v| *v = 0);
    *cell_mut!(CNC_Ini_ReadINIMask_46) = 0;
    *cell_mut!(CNC_Ini_ReadINITotal_47) = 0;
    *cell_mut!(CNC_Ini_WriteINIMask_48) = 0;
    *cell_mut!(CNC_Ini_WriteINITotal_49) = 0;
    *cell_mut!(CNC_Ini_MapReadBinaryCalls_50) = 0;
    *cell_mut!(CNC_Ini_MapReadBinaryFileCalls_51) = 0;
    *cell_mut!(CNC_Ini_MapWriteBinaryCalls_52) = 0;
    *cell_mut!(CNC_Ini_MapOverpassCalls_53) = 0;
    *cell_mut!(CNC_Ini_MapPlaceCrateCalls_54) = 0;
    *cell_mut!(CNC_Ini_ObjectsCreated_55) = 0;
    *cell_mut!(CNC_Ini_Files_75) = unsafe { std::mem::zeroed() };
    *cell_mut!(CNC_Ini_FilesCount_76) = 0;
    cell_mut!(CNC_Ini_CreatedUnitTypes_78)
        .iter_mut()
        .for_each(|v| *v = 0);
    cell_mut!(CNC_Ini_CreatedUnitHouses_79)
        .iter_mut()
        .for_each(|v| *v = 0);
    *cell_mut!(CNC_Ini_CreatedUnitCount_80) = 0;
    cell_mut!(CNC_Ini_CreatedInfantryTypes_81)
        .iter_mut()
        .for_each(|v| *v = 0);
    cell_mut!(CNC_Ini_CreatedInfantryHouses_82)
        .iter_mut()
        .for_each(|v| *v = 0);
    *cell_mut!(CNC_Ini_CreatedInfantryCount_83) = 0;
    *cell_mut!(CNC_Ini_Triggers_86) = unsafe { std::mem::zeroed() };
    *cell_mut!(CNC_Ini_TriggersCount_87) = 0;
    unsafe {
        (*std::ptr::addr_of_mut!(CNC_Ini_ShapeStorage))
            .iter_mut()
            .for_each(|v| *v = 0);
    }
    *cell_mut!(_ShapeBuffer_88) =
        unsafe { (*std::ptr::addr_of_mut!(CNC_Ini_ShapeStorage)).as_mut_ptr() };
    *cell_mut!(_ShapeBufferSize_89) = 16384;
    *cell_mut!(ScenarioInit_90) = 0;
    *cell_mut!(Scenario_91) = 0;
    *cell_mut!(ScenarioCRC_92) = 0;
    *cell_mut!(RequiredCD_93) = 0;
    *cell_mut!(GameToPlay_94) = 0;
    *cell_mut!(ScenPlayer_95) = -1;
    *cell_mut!(BuildLevel_96) = 0;
    cell_mut!(ScenarioName_97).iter_mut().for_each(|v| *v = 0);
    cell_mut!(BriefingText_98).iter_mut().for_each(|v| *v = 0);
    cell_mut!(IntroMovie_99).iter_mut().for_each(|v| *v = 0);
    cell_mut!(BriefMovie_100).iter_mut().for_each(|v| *v = 0);
    cell_mut!(WinMovie_101).iter_mut().for_each(|v| *v = 0);
    cell_mut!(WinMovie2_102).iter_mut().for_each(|v| *v = 0);
    cell_mut!(WinMovie3_103).iter_mut().for_each(|v| *v = 0);
    cell_mut!(WinMovie4_104).iter_mut().for_each(|v| *v = 0);
    cell_mut!(LoseMovie_105).iter_mut().for_each(|v| *v = 0);
    cell_mut!(ActionMovie_106).iter_mut().for_each(|v| *v = 0);
    cell_mut!(MovieThemeName_107)
        .iter_mut()
        .for_each(|v| *v = 0);
    *cell_mut!(PlayerPtr_108) = std::ptr::null_mut();
    *cell_mut!(Whom_109) = -1;
    *cell_mut!(CarryOverMoney_110) = 0;
    *cell_mut!(CarryOverCap_111) = 0;
    *cell_mut!(CarryOverPercent_112) = 0;
    *cell_mut!(TransitTheme_113) = -1;
    *cell_mut!(AreThingiesEnabled_114) = false;
    *cell_mut!(RunningAsDLL_115) = false;
    *cell_mut!(Debug_Map_116) = false;
    *cell_mut!(MPlayerCount_117) = 0;
    *cell_mut!(MPlayerMax_118) = 0;
    *cell_mut!(MPlayerLocalID_119) = 0;
    *cell_mut!(MPlayerBases_120) = 0;
    *cell_mut!(MPlayerCredits_121) = 0;
    *cell_mut!(MPlayerGoodies_122) = 0;
    *cell_mut!(MPlayerGhosts_123) = 0;
    *cell_mut!(MPlayerUnitCount_124) = 0;
    cell_mut!(MPlayerID_125).iter_mut().for_each(|v| *v = 0);
    cell_mut!(MPlayerHouses_126).iter_mut().for_each(|v| *v = 0);
    cell_mut!(MPlayerNames_127)
        .iter_mut()
        .for_each(|r| r.iter_mut().for_each(|v| *v = 0));
    *cell_mut!(MPlayerBlitz_128) = 0;
    cell_mut!(Waypoint_129).iter_mut().for_each(|v| *v = -1);
    cell_mut!(CellTriggers_130)
        .iter_mut()
        .for_each(|v| *v = std::ptr::null_mut());
    *cell_mut!(Map_131) = unsafe { std::mem::zeroed() };
    *cell_mut!(Base_132) = unsafe { std::mem::zeroed() };
    *cell_mut!(Theme_133) = unsafe { std::mem::zeroed() };
    *cell_mut!(Special_134) = unsafe { std::mem::zeroed() };
    *cell_mut!(Buildings_135) = unsafe { std::mem::zeroed() };
    *cell_mut!(Units_136) = unsafe { std::mem::zeroed() };
    *cell_mut!(Infantry_137) = unsafe { std::mem::zeroed() };
    *cell_mut!(CNC_Ini_Houses_138) = unsafe { std::mem::zeroed() };
    *cell_mut!(CNC_Ini_HouseTypes_139) = unsafe { std::mem::zeroed() };
    unsafe {
        CNC_Ini_InitStatics();
    }
}

pub fn set_random_state(value: u32) {
    *cell_mut!(CNC_Ini_RandomState_19) = value;
}
pub fn random_state() -> u32 {
    *cell_mut!(CNC_Ini_RandomState_19)
}
pub fn random_calls() -> i32 {
    *cell_mut!(CNC_Ini_RandomCalls_20)
}
pub fn set_unlimbo_result(value: bool) {
    *cell_mut!(CNC_Ini_UnlimboResult_24) = value;
}
pub fn set_force_cd_result(value: bool) {
    *cell_mut!(CNC_Ini_ForceCDResult_25) = value;
}
pub fn set_map_read_binary_result(value: bool) {
    *cell_mut!(CNC_Ini_MapReadBinaryResult_26) = value;
}
pub fn set_map_read_binary_file_result(value: bool) {
    *cell_mut!(CNC_Ini_MapReadBinaryFileResult_27) = value;
}
pub fn set_in_radar_result(value: bool) {
    *cell_mut!(CNC_Ini_InRadarResult_28) = value;
}
pub fn set_theme_from_name(value: i8) {
    *cell_mut!(CNC_Ini_ThemeFromName_29) = value;
}
pub fn set_house_from_name_result(value: i8) {
    *cell_mut!(CNC_Ini_HouseFromNameResult_30) = value;
}
pub fn set_theme_base_name(value: &str) {
    copy_str(cell_mut!(CNC_Ini_ThemeBaseName_43), value);
}
pub fn clear_scenario_calls() -> i32 {
    *cell_mut!(CNC_Ini_ClearScenarioCalls_31)
}
pub fn fixup_scenario_calls() -> i32 {
    *cell_mut!(CNC_Ini_FixupScenarioCalls_32)
}
pub fn force_cd_calls() -> i32 {
    *cell_mut!(CNC_Ini_ForceCDCalls_33)
}
pub fn force_cd_last_arg() -> i32 {
    *cell_mut!(CNC_Ini_ForceCDLastArg_34)
}
pub fn prog_end_calls() -> i32 {
    *cell_mut!(CNC_Ini_ProgEndCalls_35)
}
pub fn prog_end_last() -> String {
    read_str(cell_mut!(CNC_Ini_ProgEndLast_36))
}
pub fn debug_print_calls() -> i32 {
    *cell_mut!(CNC_Ini_DebugPrintCalls_37)
}
pub fn debug_print_last() -> String {
    read_str(cell_mut!(CNC_Ini_DebugPrintLast_38))
}
pub fn glyphx_assign_calls() -> i32 {
    *cell_mut!(CNC_Ini_GlyphXAssignCalls_39)
}
pub fn call_back_calls() -> i32 {
    *cell_mut!(CNC_Ini_CallBackCalls_40)
}
pub fn theme_from_name_calls() -> i32 {
    *cell_mut!(CNC_Ini_ThemeFromNameCalls_41)
}
pub fn theme_from_name_last() -> String {
    read_str(cell_mut!(CNC_Ini_ThemeFromNameLast_42))
}
pub fn house_from_name_calls() -> i32 {
    *cell_mut!(CNC_Ini_HouseFromNameCalls_44)
}
pub fn house_from_name_last() -> String {
    read_str(cell_mut!(CNC_Ini_HouseFromNameLast_45))
}
pub fn read_ini_mask() -> u32 {
    *cell_mut!(CNC_Ini_ReadINIMask_46)
}
pub fn read_ini_total() -> i32 {
    *cell_mut!(CNC_Ini_ReadINITotal_47)
}
pub fn write_ini_mask() -> u32 {
    *cell_mut!(CNC_Ini_WriteINIMask_48)
}
pub fn write_ini_total() -> i32 {
    *cell_mut!(CNC_Ini_WriteINITotal_49)
}
pub fn map_read_binary_calls() -> i32 {
    *cell_mut!(CNC_Ini_MapReadBinaryCalls_50)
}
pub fn map_read_binary_file_calls() -> i32 {
    *cell_mut!(CNC_Ini_MapReadBinaryFileCalls_51)
}
pub fn map_write_binary_calls() -> i32 {
    *cell_mut!(CNC_Ini_MapWriteBinaryCalls_52)
}
pub fn map_overpass_calls() -> i32 {
    *cell_mut!(CNC_Ini_MapOverpassCalls_53)
}
pub fn map_place_crate_calls() -> i32 {
    *cell_mut!(CNC_Ini_MapPlaceCrateCalls_54)
}
pub fn objects_created() -> i32 {
    *cell_mut!(CNC_Ini_ObjectsCreated_55)
}
pub fn created_unit_count() -> i32 {
    *cell_mut!(CNC_Ini_CreatedUnitCount_80)
}
pub fn created_unit_type(i: usize) -> i32 {
    cell_mut!(CNC_Ini_CreatedUnitTypes_78)[i]
}
pub fn created_unit_house(i: usize) -> i32 {
    cell_mut!(CNC_Ini_CreatedUnitHouses_79)[i]
}
pub fn created_infantry_count() -> i32 {
    *cell_mut!(CNC_Ini_CreatedInfantryCount_83)
}
pub fn created_infantry_type(i: usize) -> i32 {
    cell_mut!(CNC_Ini_CreatedInfantryTypes_81)[i]
}
pub fn created_infantry_house(i: usize) -> i32 {
    cell_mut!(CNC_Ini_CreatedInfantryHouses_82)[i]
}

pub fn scenario_init() -> i32 {
    *cell_mut!(ScenarioInit_90)
}
pub fn set_scenario_init(v: i32) {
    *cell_mut!(ScenarioInit_90) = v;
}
pub fn scenario() -> u32 {
    *cell_mut!(Scenario_91)
}
pub fn set_scenario(v: u32) {
    *cell_mut!(Scenario_91) = v;
}
pub fn scenario_crc() -> u64 {
    *cell_mut!(ScenarioCRC_92) as u64
}
pub fn set_scenario_crc(v: u64) {
    *cell_mut!(ScenarioCRC_92) = v as u32;
}
pub fn required_cd() -> i32 {
    *cell_mut!(RequiredCD_93)
}
pub fn set_required_cd(v: i32) {
    *cell_mut!(RequiredCD_93) = v;
}
pub fn game_to_play() -> u32 {
    *cell_mut!(GameToPlay_94) as u32
}
pub fn set_game_to_play(v: u32) {
    *cell_mut!(GameToPlay_94) = v as u8;
}
pub fn scen_player() -> i8 {
    *cell_mut!(ScenPlayer_95)
}
pub fn set_scen_player(v: i8) {
    *cell_mut!(ScenPlayer_95) = v;
}
pub fn build_level() -> u32 {
    *cell_mut!(BuildLevel_96)
}
pub fn set_build_level(v: u32) {
    *cell_mut!(BuildLevel_96) = v;
}
pub fn scenario_name() -> String {
    read_str(cell_mut!(ScenarioName_97))
}
pub fn set_scenario_name(v: &str) {
    copy_str(cell_mut!(ScenarioName_97), v);
}
pub fn briefing_text() -> String {
    read_str(cell_mut!(BriefingText_98))
}
pub fn set_briefing_text(v: &str) {
    copy_str(cell_mut!(BriefingText_98), v);
}
pub fn movie_text(which: usize) -> String {
    match which {
        0 => read_str(cell_mut!(IntroMovie_99)),
        1 => read_str(cell_mut!(BriefMovie_100)),
        2 => read_str(cell_mut!(WinMovie_101)),
        3 => read_str(cell_mut!(WinMovie2_102)),
        4 => read_str(cell_mut!(WinMovie3_103)),
        5 => read_str(cell_mut!(WinMovie4_104)),
        6 => read_str(cell_mut!(LoseMovie_105)),
        7 => read_str(cell_mut!(ActionMovie_106)),
        _ => read_str(cell_mut!(MovieThemeName_107)),
    }
}
pub fn set_movie(which: usize, v: &str) {
    match which {
        0 => copy_str(cell_mut!(IntroMovie_99), v),
        1 => copy_str(cell_mut!(BriefMovie_100), v),
        2 => copy_str(cell_mut!(WinMovie_101), v),
        3 => copy_str(cell_mut!(WinMovie2_102), v),
        4 => copy_str(cell_mut!(WinMovie3_103), v),
        5 => copy_str(cell_mut!(WinMovie4_104), v),
        6 => copy_str(cell_mut!(LoseMovie_105), v),
        7 => copy_str(cell_mut!(ActionMovie_106), v),
        _ => copy_str(cell_mut!(MovieThemeName_107), v),
    }
}
pub fn whom() -> i8 {
    *cell_mut!(Whom_109)
}
pub fn set_whom(v: i8) {
    *cell_mut!(Whom_109) = v;
}
pub fn carry_over_money() -> i32 {
    *cell_mut!(CarryOverMoney_110)
}
pub fn set_carry_over_money(v: i32) {
    *cell_mut!(CarryOverMoney_110) = v;
}
pub fn carry_over_cap() -> i32 {
    *cell_mut!(CarryOverCap_111)
}
pub fn set_carry_over_cap(v: i32) {
    *cell_mut!(CarryOverCap_111) = v;
}
pub fn carry_over_percent() -> i32 {
    *cell_mut!(CarryOverPercent_112)
}
pub fn set_carry_over_percent(v: i32) {
    *cell_mut!(CarryOverPercent_112) = v;
}
pub fn transit_theme() -> i8 {
    *cell_mut!(TransitTheme_113)
}
pub fn set_transit_theme(v: i8) {
    *cell_mut!(TransitTheme_113) = v;
}
pub fn are_thingies_enabled() -> bool {
    *cell_mut!(AreThingiesEnabled_114)
}
pub fn set_are_thingies_enabled(v: bool) {
    *cell_mut!(AreThingiesEnabled_114) = v;
}
pub fn set_running_as_dll(v: bool) {
    *cell_mut!(RunningAsDLL_115) = v;
}
pub fn debug_map() -> bool {
    *cell_mut!(Debug_Map_116)
}
pub fn set_debug_map(v: bool) {
    *cell_mut!(Debug_Map_116) = v;
}
pub fn mplayer_count() -> i32 {
    *cell_mut!(MPlayerCount_117)
}
pub fn set_mplayer_count(v: i32) {
    *cell_mut!(MPlayerCount_117) = v;
}
pub fn mplayer_max() -> i32 {
    *cell_mut!(MPlayerMax_118)
}
pub fn set_mplayer_max(v: i32) {
    *cell_mut!(MPlayerMax_118) = v;
}
pub fn mplayer_local_id() -> u8 {
    *cell_mut!(MPlayerLocalID_119)
}
pub fn set_mplayer_local_id(v: u8) {
    *cell_mut!(MPlayerLocalID_119) = v;
}
pub fn mplayer_bases() -> i32 {
    *cell_mut!(MPlayerBases_120)
}
pub fn set_mplayer_bases(v: i32) {
    *cell_mut!(MPlayerBases_120) = v;
}
pub fn mplayer_credits() -> i32 {
    *cell_mut!(MPlayerCredits_121)
}
pub fn set_mplayer_credits(v: i32) {
    *cell_mut!(MPlayerCredits_121) = v;
}
pub fn mplayer_goodies() -> i32 {
    *cell_mut!(MPlayerGoodies_122)
}
pub fn set_mplayer_goodies(v: i32) {
    *cell_mut!(MPlayerGoodies_122) = v;
}
pub fn mplayer_ghosts() -> i32 {
    *cell_mut!(MPlayerGhosts_123)
}
pub fn set_mplayer_ghosts(v: i32) {
    *cell_mut!(MPlayerGhosts_123) = v;
}
pub fn mplayer_unit_count() -> i32 {
    *cell_mut!(MPlayerUnitCount_124)
}
pub fn set_mplayer_unit_count(v: i32) {
    *cell_mut!(MPlayerUnitCount_124) = v;
}
pub fn mplayer_blitz() -> i32 {
    *cell_mut!(MPlayerBlitz_128)
}
pub fn set_mplayer_id(i: usize, v: u8) {
    cell_mut!(MPlayerID_125)[i] = v;
}
pub fn mplayer_id(i: usize) -> u8 {
    cell_mut!(MPlayerID_125)[i]
}
pub fn set_mplayer_house(i: usize, v: i8) {
    cell_mut!(MPlayerHouses_126)[i] = v;
}
pub fn mplayer_house(i: usize) -> i8 {
    cell_mut!(MPlayerHouses_126)[i]
}
pub fn set_mplayer_name(i: usize, v: &str) {
    copy_str(&mut cell_mut!(MPlayerNames_127)[i], v);
}
pub fn mplayer_name(i: usize) -> String {
    read_str(&cell_mut!(MPlayerNames_127)[i])
}
pub fn set_special(mask: u32) {
    let s = cell_mut!(Special_134);
    s.IsJurassic = mask & 1 != 0;
    s.IsEasy = mask & 2 != 0;
    s.IsDifficult = mask & 4 != 0;
    s.IsCaptureTheFlag = mask & 8 != 0;
}
pub fn special_mask() -> u32 {
    let s = cell_mut!(Special_134);
    (s.IsJurassic as u32)
        | ((s.IsEasy as u32) << 1)
        | ((s.IsDifficult as u32) << 2)
        | ((s.IsCaptureTheFlag as u32) << 3)
}
pub fn set_waypoint(i: usize, v: i16) {
    cell_mut!(Waypoint_129)[i] = v;
}
pub fn waypoint(i: usize) -> i16 {
    cell_mut!(Waypoint_129)[i]
}

// Houses and house types (static arrays, index = HousesType).
pub fn house_ptr(index: i32) -> *mut HouseClass {
    if index < 0 || index >= 10 {
        return std::ptr::null_mut();
    }
    unsafe {
        cell_mut!(CNC_Ini_Houses_138)
            .as_mut_ptr()
            .add(index as usize)
    }
}
pub fn player_house_index() -> i32 {
    let p = *cell_mut!(PlayerPtr_108);
    if p.is_null() {
        return -1;
    }
    let base = cell_mut!(CNC_Ini_Houses_138).as_mut_ptr();
    ((p as usize - base as usize) / std::mem::size_of::<HouseClass>()) as i32
}
pub fn set_player_house(index: i32) {
    *cell_mut!(PlayerPtr_108) = house_ptr(index);
}
pub fn house_set_name(index: usize, v: &str) {
    copy_str(&mut cell_mut!(CNC_Ini_Houses_138)[index].Name, v);
}
pub fn house_name(index: usize) -> String {
    read_str(&cell_mut!(CNC_Ini_Houses_138)[index].Name)
}
pub fn house_set_class(index: usize, type_index: usize) {
    let ptr = unsafe {
        cell_mut!(CNC_Ini_HouseTypes_139)
            .as_mut_ptr()
            .add(type_index)
    };
    cell_mut!(CNC_Ini_Houses_138)[index].Class = ptr;
}
pub fn house_type_prefix(index: usize) -> i8 {
    cell_mut!(CNC_Ini_HouseTypes_139)[index].Prefix
}
pub fn set_house_type_prefix(index: usize, v: i8) {
    cell_mut!(CNC_Ini_HouseTypes_139)[index].Prefix = v;
}
pub fn house_type_ini_name(index: usize) -> String {
    read_str(&cell_mut!(CNC_Ini_HouseTypes_139)[index].IniName)
}
pub fn set_house_type_ini_name(index: usize, v: &str) {
    copy_str(&mut cell_mut!(CNC_Ini_HouseTypes_139)[index].IniName, v);
}

// Map cells and dimensions.
pub fn set_map_dims(x: i32, y: i32, w: i32, h: i32) {
    let m = cell_mut!(Map_131);
    m.MapCellX = x;
    m.MapCellY = y;
    m.MapCellWidth = w;
    m.MapCellHeight = h;
}
pub fn set_map_cell_techno(cell: usize, ptr: *mut TechnoClass) {
    cell_mut!(Map_131).Array[cell & 4095].CNC_Techno = ptr;
}
pub fn map_cell_land_override(cell: usize) -> i32 {
    cell_mut!(Map_131).Array[cell & 4095].CNC_LandOverride
}
pub fn map_cell_override_calls(cell: usize) -> i32 {
    cell_mut!(Map_131).Array[cell & 4095].CNC_OverrideCalls
}
pub fn set_cell_trigger(index: usize, ptr: *mut TriggerClass) {
    cell_mut!(CellTriggers_130)[index] = ptr;
}
pub fn cell_trigger(index: usize) -> *mut TriggerClass {
    cell_mut!(CellTriggers_130)[index]
}

// Recorder heaps (0=Buildings, 1=Units, 2=Infantry).
pub fn set_heap_count(which: i32, v: i32) {
    match which {
        0 => cell_mut!(Buildings_135).CNC_Count = v,
        1 => cell_mut!(Units_136).CNC_Count = v,
        _ => cell_mut!(Infantry_137).CNC_Count = v,
    }
}
pub fn set_heap_length(which: i32, v: i32) {
    match which {
        0 => cell_mut!(Buildings_135).CNC_Length = v,
        1 => cell_mut!(Units_136).CNC_Length = v,
        _ => cell_mut!(Infantry_137).CNC_Length = v,
    }
}
pub fn heap_count(which: i32) -> i32 {
    match which {
        0 => cell_mut!(Buildings_135).CNC_Count,
        1 => cell_mut!(Units_136).CNC_Count,
        _ => cell_mut!(Infantry_137).CNC_Count,
    }
}
pub fn heap_length(which: i32) -> i32 {
    match which {
        0 => cell_mut!(Buildings_135).CNC_Length,
        1 => cell_mut!(Units_136).CNC_Length,
        _ => cell_mut!(Infantry_137).CNC_Length,
    }
}
pub fn set_heap_ptr(which: i32, index: usize, ptr: *mut std::ffi::c_void) {
    match which {
        0 => cell_mut!(Buildings_135).Array[index] = ptr as *mut BuildingClass,
        1 => cell_mut!(Units_136).Array[index] = ptr as *mut UnitClass,
        _ => cell_mut!(Infantry_137).Array[index] = ptr as *mut InfantryClass,
    }
}
pub fn heap_ptr(which: i32, index: usize) -> *mut std::ffi::c_void {
    match which {
        0 => cell_mut!(Buildings_135).Array[index] as *mut std::ffi::c_void,
        1 => cell_mut!(Units_136).Array[index] as *mut std::ffi::c_void,
        _ => cell_mut!(Infantry_137).Array[index] as *mut std::ffi::c_void,
    }
}

// File registry.
pub fn clear_files() {
    *cell_mut!(CNC_Ini_Files_75) = unsafe { std::mem::zeroed() };
    *cell_mut!(CNC_Ini_FilesCount_76) = 0;
}
pub fn add_file(name: &str, content: &str) {
    let count = *cell_mut!(CNC_Ini_FilesCount_76);
    if count >= 16 {
        return;
    }
    let e = &mut cell_mut!(CNC_Ini_Files_75)[count as usize];
    copy_str(&mut e.Name, name);
    let b = content.as_bytes();
    let n = b.len().min(16383);
    for i in 0..n {
        e.Content[i] = b[i] as std::ffi::c_char;
    }
    e.Content[n] = 0;
    e.Length = n as i32;
    e.Available = true;
    *cell_mut!(CNC_Ini_FilesCount_76) = count + 1;
}
pub fn file_content(name: &str) -> Option<String> {
    let files = cell_mut!(CNC_Ini_Files_75);
    let count = *cell_mut!(CNC_Ini_FilesCount_76);
    for i in 0..count as usize {
        if read_str(&files[i].Name) == name && files[i].Available {
            let len = files[i].Length.max(0) as usize;
            let mut s = String::new();
            for j in 0..len {
                s.push(files[i].Content[j] as u8 as char);
            }
            return Some(s);
        }
    }
    None
}
pub fn register_trigger(name: &str, ptr: *mut TriggerClass) {
    let count = *cell_mut!(CNC_Ini_TriggersCount_87);
    if count >= 16 {
        return;
    }
    let e = &mut cell_mut!(CNC_Ini_Triggers_86)[count as usize];
    copy_str(&mut e.Name, name);
    e.Ptr = ptr;
    *cell_mut!(CNC_Ini_TriggersCount_87) = count + 1;
}

// Object makers for the harness.
pub fn new_object(whatami: i32) -> *mut ObjectClass {
    let p = Box::leak(Box::new(ObjectClass {
        CNC_WhatAmI: whatami as u32,
        CNC_UnlimboCalls: 0,
        CNC_LastUnlimboCoord: 0,
        CNC_LastUnlimboDir: 0,
    }));
    p as *mut ObjectClass
}
pub fn new_techno(whatami: i32) -> *mut TechnoClass {
    let p = Box::leak(Box::new(TechnoClass {
        CNC_WhatAmI: whatami as u32,
        CNC_UnlimboCalls: 0,
        CNC_LastUnlimboCoord: 0,
        CNC_LastUnlimboDir: 0,
        CNC_Mission: -1,
        CNC_SetMissionCalls: 0,
    }));
    p as *mut TechnoClass
}
pub fn new_unit() -> *mut UnitClass {
    Box::leak(Box::new(unsafe { std::mem::zeroed() }))
}
pub fn new_infantry() -> *mut InfantryClass {
    Box::leak(Box::new(unsafe { std::mem::zeroed() }))
}
pub fn new_building(owner: i8, struct_type: i8) -> *mut BuildingClass {
    let p: *mut BuildingClass = Box::leak(Box::new(unsafe { std::mem::zeroed() }));
    unsafe {
        (*p).CNC_Owner = owner;
        (*p).CNC_Type = struct_type;
    }
    p
}
pub fn new_trigger() -> *mut TriggerClass {
    Box::leak(Box::new(unsafe { std::mem::zeroed() }))
}
pub fn destroy_object(ptr: *mut ObjectClass) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}
pub fn destroy_techno(ptr: *mut TechnoClass) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}
pub fn destroy_unit(ptr: *mut UnitClass) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}
pub fn destroy_infantry(ptr: *mut InfantryClass) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}
pub fn destroy_building(ptr: *mut BuildingClass) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}
pub fn destroy_trigger(ptr: *mut TriggerClass) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}
pub fn trigger_set_attach(ptr: *mut TriggerClass, v: i32) {
    if !ptr.is_null() {
        unsafe {
            (*ptr).AttachCount = v;
        }
    }
}
pub fn trigger_attach(ptr: *const TriggerClass) -> i32 {
    if ptr.is_null() {
        0
    } else {
        unsafe { (*ptr).AttachCount }
    }
}
pub fn trigger_name(ptr: *const TriggerClass) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        read_str(unsafe { &(*ptr).Name })
    }
}
pub fn trigger_event(ptr: *const TriggerClass) -> i32 {
    if ptr.is_null() {
        -1
    } else {
        unsafe { (*ptr).Event as i32 }
    }
}
pub fn trigger_action(ptr: *const TriggerClass) -> i32 {
    if ptr.is_null() {
        0
    } else {
        unsafe { (*ptr).Action }
    }
}
pub fn trigger_house(ptr: *const TriggerClass) -> i32 {
    if ptr.is_null() {
        -1
    } else {
        unsafe { (*ptr).House as i32 }
    }
}
pub fn trigger_persistant(ptr: *const TriggerClass) -> i32 {
    if ptr.is_null() {
        0
    } else {
        unsafe { (*ptr).IsPersistant }
    }
}
pub fn trigger_set_fields(
    ptr: *mut TriggerClass,
    event: i32,
    action: i32,
    house: i32,
    persistant: i32,
    attach: i32,
) {
    if !ptr.is_null() {
        unsafe {
            (*ptr).Event = event as EventType;
            (*ptr).Action = action;
            (*ptr).House = house as HousesType;
            (*ptr).IsPersistant = persistant;
            (*ptr).AttachCount = attach;
        }
    }
}
pub fn building_set_trigger(ptr: *mut BuildingClass, trigger: *mut TriggerClass) {
    if !ptr.is_null() {
        unsafe {
            (*ptr).Trigger = trigger;
        }
    }
}
pub fn building_trigger(ptr: *const BuildingClass) -> *mut TriggerClass {
    if ptr.is_null() {
        std::ptr::null_mut()
    } else {
        unsafe { (*ptr).Trigger }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

fn write_out(s: &str, buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    if buf.is_null() || cap <= 0 {
        return 0;
    }
    let b = s.as_bytes();
    let n = (b.len().min(cap as usize - 1)) as i32;
    for i in 0..n {
        unsafe {
            *buf.offset(i as isize) = b[i as usize] as std::ffi::c_char;
        }
    }
    unsafe {
        *buf.offset(n as isize) = 0;
    }
    n
}

fn cstr_to_string(p: *const std::ffi::c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut s = String::new();
    let mut i = 0isize;
    loop {
        let c = unsafe { *p.offset(i) };
        if c == 0 {
            break;
        }
        s.push(c as u8 as char);
        i += 1;
    }
    s
}

pub fn house_get(index: usize, field: i32) -> i64 {
    let h = &cell_mut!(CNC_Ini_Houses_138)[index];
    match field {
        0 => h.IsHuman as i64,
        1 => h.Credits as i64,
        2 => h.InitialCredits as i64,
        3 => h.ActLike as i64,
        4 => h.BlitzTime as i64,
        5 => h.FlagHome as i64,
        6 => h.FlagLocation as i64,
        7 => h.StartLocationOverride as i64,
        8 => h.MaxUnit as i64,
        9 => h.CNC_InitCalls as i64,
        10 => h.CNC_InitColor as i64,
        11 => h.CNC_InitPref as i64,
        12 => h.CNC_InitCredits as i64,
        13 => h.CNC_HandicapCalls as i64,
        14 => h.CNC_LastHandicap as i64,
        15 => h.CNC_ClobberCalls as i64,
        16 => h.CNC_AllyMask as i64,
        17 => h.CNC_FlagAttachCalls as i64,
        18 => h.CNC_FlagAttachFlag as i64,
        _ => 0,
    }
}
pub fn house_set(index: usize, field: i32, value: i64) {
    let h = &mut cell_mut!(CNC_Ini_Houses_138)[index];
    match field {
        0 => h.IsHuman = value != 0,
        1 => h.Credits = value as i32,
        2 => h.InitialCredits = value as i32,
        3 => h.ActLike = value as i8,
        4 => h.BlitzTime = value as i32,
        5 => h.FlagHome = value as i32,
        6 => h.FlagLocation = value as i32,
        7 => h.StartLocationOverride = value as i32,
        8 => h.MaxUnit = value as i32,
        _ => {}
    }
}
pub fn obj_get(ptr: *const ObjectClass, field: i32) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    match field {
        0 => unsafe { (*ptr).CNC_WhatAmI as i64 },
        1 => unsafe { (*ptr).CNC_UnlimboCalls as i64 },
        2 => unsafe { (*ptr).CNC_LastUnlimboCoord as i64 },
        3 => unsafe { (*ptr).CNC_LastUnlimboDir as i64 },
        4 => unsafe { (*(ptr as *const TechnoClass)).CNC_Mission as i64 },
        5 => unsafe { (*(ptr as *const TechnoClass)).CNC_SetMissionCalls as i64 },
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_reset_world() {
    reset_world();
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_random_state(v: u32) {
    set_random_state(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_random_state() -> u32 {
    random_state()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_random_calls() -> i32 {
    random_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_unlimbo_result(v: i32) {
    set_unlimbo_result(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_force_cd_result(v: i32) {
    set_force_cd_result(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_map_read_binary_result(v: i32) {
    set_map_read_binary_result(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_map_read_binary_file_result(v: i32) {
    set_map_read_binary_file_result(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_in_radar_result(v: i32) {
    set_in_radar_result(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_theme_from_name(v: i32) {
    set_theme_from_name(v as i8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_house_from_name_result(v: i32) {
    set_house_from_name_result(v as i8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_theme_base_name(v: *const std::ffi::c_char) {
    let s = cstr_to_string(v);
    set_theme_base_name(&s);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_clear_scenario_calls() -> i32 {
    clear_scenario_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_fixup_scenario_calls() -> i32 {
    fixup_scenario_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_force_cd_calls() -> i32 {
    force_cd_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_force_cd_last_arg() -> i32 {
    force_cd_last_arg()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_prog_end_calls() -> i32 {
    prog_end_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_prog_end_last(buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&prog_end_last(), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_debug_print_calls() -> i32 {
    debug_print_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_debug_print_last(buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&debug_print_last(), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_glyphx_assign_calls() -> i32 {
    glyphx_assign_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_call_back_calls() -> i32 {
    call_back_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_theme_from_name_calls() -> i32 {
    theme_from_name_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_theme_from_name_last(buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&theme_from_name_last(), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_house_from_name_calls() -> i32 {
    house_from_name_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_house_from_name_last(buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&house_from_name_last(), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_read_ini_mask() -> u32 {
    read_ini_mask()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_read_ini_total() -> i32 {
    read_ini_total()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_write_ini_mask() -> u32 {
    write_ini_mask()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_write_ini_total() -> i32 {
    write_ini_total()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_map_read_binary_calls() -> i32 {
    map_read_binary_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_map_read_binary_file_calls() -> i32 {
    map_read_binary_file_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_map_write_binary_calls() -> i32 {
    map_write_binary_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_map_overpass_calls() -> i32 {
    map_overpass_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_map_place_crate_calls() -> i32 {
    map_place_crate_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_objects_created() -> i32 {
    objects_created()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_created_unit_count() -> i32 {
    created_unit_count()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_created_unit_type(i: i32) -> i32 {
    created_unit_type(i as usize)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_created_unit_house(i: i32) -> i32 {
    created_unit_house(i as usize)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_created_infantry_count() -> i32 {
    created_infantry_count()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_created_infantry_type(i: i32) -> i32 {
    created_infantry_type(i as usize)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_created_infantry_house(i: i32) -> i32 {
    created_infantry_house(i as usize)
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_scenario_init() -> i32 {
    scenario_init()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_scenario_init(v: i32) {
    set_scenario_init(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_scenario() -> u32 {
    scenario()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_scenario(v: u32) {
    set_scenario(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_scenario_crc() -> u64 {
    scenario_crc()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_scenario_crc(v: u64) {
    set_scenario_crc(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_required_cd() -> i32 {
    required_cd()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_required_cd(v: i32) {
    set_required_cd(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_game_to_play() -> i32 {
    game_to_play() as i32
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_game_to_play(v: i32) {
    set_game_to_play(v as u32);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_scen_player() -> i32 {
    scen_player() as i32
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_scen_player(v: i32) {
    set_scen_player(v as i8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_build_level() -> u32 {
    build_level()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_build_level(v: u32) {
    set_build_level(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_get_scenario_name(buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&scenario_name(), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_scenario_name_global(v: *const std::ffi::c_char) {
    let s = cstr_to_string(v);
    set_scenario_name(&s);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_get_briefing_text(buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&briefing_text(), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_get_movie(which: i32, buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&movie_text(which as usize), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_movie(which: i32, v: *const std::ffi::c_char) {
    let s = cstr_to_string(v);
    set_movie(which as usize, &s);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_whom() -> i32 {
    whom() as i32
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_whom(v: i32) {
    set_whom(v as i8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_carry_over_money() -> i32 {
    carry_over_money()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_carry_over_money(v: i32) {
    set_carry_over_money(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_carry_over_cap() -> i32 {
    carry_over_cap()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_carry_over_cap(v: i32) {
    set_carry_over_cap(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_carry_over_percent() -> i32 {
    carry_over_percent()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_carry_over_percent(v: i32) {
    set_carry_over_percent(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_transit_theme() -> i32 {
    transit_theme() as i32
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_transit_theme(v: i32) {
    set_transit_theme(v as i8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_are_thingies_enabled(v: i32) {
    set_are_thingies_enabled(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_running_as_dll(v: i32) {
    set_running_as_dll(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_debug_map(v: i32) {
    set_debug_map(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_mplayer_count() -> i32 {
    mplayer_count()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_count(v: i32) {
    set_mplayer_count(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_mplayer_max() -> i32 {
    mplayer_max()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_max(v: i32) {
    set_mplayer_max(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_local_id(v: i32) {
    set_mplayer_local_id(v as u8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_bases(v: i32) {
    set_mplayer_bases(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_credits(v: i32) {
    set_mplayer_credits(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_goodies(v: i32) {
    set_mplayer_goodies(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_ghosts(v: i32) {
    set_mplayer_ghosts(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_unit_count(v: i32) {
    set_mplayer_unit_count(v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_mplayer_blitz() -> i32 {
    mplayer_blitz()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_id(i: i32, v: i32) {
    set_mplayer_id(i as usize, v as u8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_house(i: i32, v: i32) {
    set_mplayer_house(i as usize, v as i8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_mplayer_house(i: i32) -> i32 {
    mplayer_house(i as usize) as i32
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_mplayer_name(i: i32, v: *const std::ffi::c_char) {
    let s = cstr_to_string(v);
    set_mplayer_name(i as usize, &s);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_get_mplayer_name(i: i32, buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&mplayer_name(i as usize), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_special(mask: u32) {
    set_special(mask);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_special_mask() -> u32 {
    special_mask()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_waypoint(i: i32, v: i32) {
    set_waypoint(i as usize, v as i16);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_waypoint(i: i32) -> i32 {
    waypoint(i as usize) as i32
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_house_get(index: i32, field: i32) -> i64 {
    house_get(index as usize, field)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_house_set(index: i32, field: i32, value: i64) {
    house_set(index as usize, field, value);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_house_set_name(index: i32, v: *const std::ffi::c_char) {
    let s = cstr_to_string(v);
    house_set_name(index as usize, &s);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_house_name(index: i32, buf: *mut std::ffi::c_char, cap: i32) -> i32 {
    write_out(&house_name(index as usize), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_player_house(index: i32) {
    set_player_house(index);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_player_house_index() -> i32 {
    player_house_index()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_house_type_prefix(index: i32) -> i32 {
    house_type_prefix(index as usize) as i32
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_house_type_prefix(index: i32, v: i32) {
    set_house_type_prefix(index as usize, v as i8);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_house_type_ini_name(
    index: i32,
    buf: *mut std::ffi::c_char,
    cap: i32,
) -> i32 {
    write_out(&house_type_ini_name(index as usize), buf, cap)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_house_type_ini_name(index: i32, v: *const std::ffi::c_char) {
    let s = cstr_to_string(v);
    set_house_type_ini_name(index as usize, &s);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_house_class(index: i32, type_index: i32) {
    house_set_class(index as usize, type_index as usize);
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_set_map_dims(x: i32, y: i32, w: i32, h: i32) {
    set_map_dims(x, y, w, h);
}
/// # Safety
/// `ptr` is null or a TechnoClass from `cnc_ini_td_new_techno` (or a Unit/Infantry allocation, flattened layout shared).
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_set_map_cell_techno(cell: i32, ptr: *mut TechnoClass) {
    set_map_cell_techno(cell as usize, ptr);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_map_cell_land_override(cell: i32) -> i32 {
    map_cell_land_override(cell as usize)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_map_cell_override_calls(cell: i32) -> i32 {
    map_cell_override_calls(cell as usize)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_cell_trigger(index: i32, ptr: *mut TriggerClass) {
    set_cell_trigger(index as usize, ptr);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_cell_trigger(index: i32) -> *mut TriggerClass {
    cell_trigger(index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_set_heap_count(which: i32, v: i32) {
    set_heap_count(which, v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_heap_length(which: i32, v: i32) {
    set_heap_length(which, v);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_heap_count(which: i32) -> i32 {
    heap_count(which)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_heap_length(which: i32) -> i32 {
    heap_length(which)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_set_heap_ptr(which: i32, index: i32, ptr: *mut std::ffi::c_void) {
    set_heap_ptr(which, index as usize, ptr);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_heap_ptr(which: i32, index: i32) -> *mut std::ffi::c_void {
    heap_ptr(which, index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_clear_files() {
    clear_files();
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_add_file(
    name: *const std::ffi::c_char,
    content: *const std::ffi::c_char,
) {
    add_file(&cstr_to_string(name), &cstr_to_string(content));
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_file_content(
    name: *const std::ffi::c_char,
    buf: *mut std::ffi::c_char,
    cap: i32,
) -> i32 {
    match file_content(&cstr_to_string(name)) {
        Some(s) => write_out(&s, buf, cap),
        None => -1,
    }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_register_trigger(
    name: *const std::ffi::c_char,
    ptr: *mut TriggerClass,
) {
    register_trigger(&cstr_to_string(name), ptr);
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_new_object(whatami: i32) -> *mut ObjectClass {
    new_object(whatami)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_new_techno(whatami: i32) -> *mut TechnoClass {
    new_techno(whatami)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_new_unit() -> *mut UnitClass {
    new_unit()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_new_infantry() -> *mut InfantryClass {
    new_infantry()
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_new_building(owner: i32, struct_type: i32) -> *mut BuildingClass {
    new_building(owner as i8, struct_type as i8)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_new_trigger() -> *mut TriggerClass {
    new_trigger()
}
/// # Safety
/// `ptr` is null or from the matching `cnc_ini_td_new_*`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_destroy_object(ptr: *mut ObjectClass) {
    destroy_object(ptr);
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_techno`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_destroy_techno(ptr: *mut TechnoClass) {
    destroy_techno(ptr);
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_unit`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_destroy_unit(ptr: *mut UnitClass) {
    destroy_unit(ptr);
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_infantry`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_destroy_infantry(ptr: *mut InfantryClass) {
    destroy_infantry(ptr);
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_building`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_destroy_building(ptr: *mut BuildingClass) {
    destroy_building(ptr);
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_trigger`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_destroy_trigger(ptr: *mut TriggerClass) {
    destroy_trigger(ptr);
}
/// # Safety
/// `ptr` is null or a valid flattened object allocation.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_obj_get(ptr: *const ObjectClass, field: i32) -> i64 {
    obj_get(ptr, field)
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_trigger`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_set_attach(ptr: *mut TriggerClass, v: i32) {
    trigger_set_attach(ptr, v);
}
/// # Safety
/// `ptr` is null or a valid TriggerClass.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_attach(ptr: *const TriggerClass) -> i32 {
    trigger_attach(ptr)
}
/// # Safety
/// `ptr` is null or a valid TriggerClass.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_name(
    ptr: *const TriggerClass,
    buf: *mut std::ffi::c_char,
    cap: i32,
) -> i32 {
    write_out(&trigger_name(ptr), buf, cap)
}
/// # Safety
/// `ptr` is null or a valid TriggerClass.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_event(ptr: *const TriggerClass) -> i32 {
    trigger_event(ptr)
}
/// # Safety
/// `ptr` is null or a valid TriggerClass.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_action(ptr: *const TriggerClass) -> i32 {
    trigger_action(ptr)
}
/// # Safety
/// `ptr` is null or a valid TriggerClass.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_house(ptr: *const TriggerClass) -> i32 {
    trigger_house(ptr)
}
/// # Safety
/// `ptr` is null or a valid TriggerClass.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_persistant(ptr: *const TriggerClass) -> i32 {
    trigger_persistant(ptr)
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_trigger`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_trigger_set_fields(
    ptr: *mut TriggerClass,
    event: i32,
    action: i32,
    house: i32,
    persistant: i32,
    attach: i32,
) {
    trigger_set_fields(ptr, event, action, house, persistant, attach);
}
/// # Safety
/// `ptr` is null or from `cnc_ini_td_new_building`; `trigger` likewise valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_building_set_trigger(
    ptr: *mut BuildingClass,
    trigger: *mut TriggerClass,
) {
    building_set_trigger(ptr, trigger);
}
/// # Safety
/// `ptr` is null or a valid BuildingClass.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_building_trigger(
    ptr: *const BuildingClass,
) -> *mut TriggerClass {
    building_trigger(ptr)
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_shape_buffer() -> *mut std::ffi::c_char {
    *cell_mut!(_ShapeBuffer_88)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_shape_buffer_size() -> u64 {
    *cell_mut!(_ShapeBufferSize_89) as u64
}

#[no_mangle]
pub extern "C" fn cnc_ini_td_cell_x(cell: i32) -> i32 {
    unsafe { Cell_X_7(cell as i16) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_cell_y(cell: i32) -> i32 {
    unsafe { Cell_Y_8(cell as i16) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_xy_cell(x: i32, y: i32) -> i32 {
    unsafe { XY_Cell_6(x, y) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_cell_coord(cell: i32) -> u32 {
    unsafe { Cell_Coord_9(cell as i16) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_coord_cell(coord: u32) -> i32 {
    unsafe { Coord_Cell_10(coord) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_distance_cell(a: i32, b: i32) -> i32 {
    unsafe { Distance_11(a as i16, b as i16) }
}
/// # Safety
/// `ptr` is a valid `unsigned long` (ScenarioCRC storage) or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_crc_add(ptr: *mut u64, val: u64) {
    if !ptr.is_null() {
        Add_CRC_12(ptr as *mut u32, val as u32);
    }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_cardinal_to_fixed(base: u32, cardinal: u32) -> u32 {
    unsafe { Cardinal_To_Fixed_13(base, cardinal) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    unsafe { Fixed_To_Cardinal_14(base, fixed) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_irandom(low: i32, high: i32) -> i32 {
    unsafe { IRandom_21(low, high) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_ww_get_string(
    section: *const std::ffi::c_char,
    key: *const std::ffi::c_char,
    def: *const std::ffi::c_char,
    out: *mut std::ffi::c_char,
    cap: u32,
    buffer: *const std::ffi::c_char,
) -> u32 {
    if section.is_null() || key.is_null() || out.is_null() {
        return 0;
    }
    unsafe { WWGetPrivateProfileString_68(section, key, def, out, cap, buffer) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_ww_get_int(
    section: *const std::ffi::c_char,
    key: *const std::ffi::c_char,
    def: i32,
    buffer: *const std::ffi::c_char,
) -> i32 {
    if section.is_null() || key.is_null() {
        return 0;
    }
    unsafe { WWGetPrivateProfileInt_69(section, key, def, buffer) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_ww_write_string(
    section: *const std::ffi::c_char,
    key: *const std::ffi::c_char,
    value: *const std::ffi::c_char,
    buffer: *mut std::ffi::c_char,
) -> i32 {
    if section.is_null() || key.is_null() || value.is_null() || buffer.is_null() {
        return 0;
    }
    unsafe { WWWritePrivateProfileString_71(section, key, value, buffer) }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_ww_write_int(
    section: *const std::ffi::c_char,
    key: *const std::ffi::c_char,
    value: i32,
    buffer: *mut std::ffi::c_char,
) -> i32 {
    if section.is_null() || key.is_null() || buffer.is_null() {
        return 0;
    }
    unsafe { WWWritePrivateProfileInt_74(section, key, value, buffer) }
}

/// # Safety
/// `buf` is a writable buffer of at least 18 chars (shipped fname size).
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_set_scenario_name(
    buf: *mut std::ffi::c_char,
    scenario: i32,
    player: i32,
    dir: i32,
    var: i32,
) {
    Set_Scenario_Name_140(
        buf,
        scenario,
        player as ScenarioPlayerType,
        dir as ScenarioDirType,
        var as ScenarioVarType,
    );
}
/// # Safety
/// `root` is a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_read_scenario_ini(
    root: *mut std::ffi::c_char,
    fresh: i32,
) -> i32 {
    Read_Scenario_Ini_141(root, fresh != 0) as i32
}
/// # Safety
/// All three strings are valid C strings.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_read_scenario_ini_file(
    scenario_file: *mut std::ffi::c_char,
    bin_file: *mut std::ffi::c_char,
    root: *const std::ffi::c_char,
    fresh: i32,
) -> i32 {
    Read_Scenario_Ini_File_144(scenario_file, bin_file, root, fresh != 0) as i32
}
/// # Safety
/// `root` is a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_read_movies(root: *mut std::ffi::c_char, fresh: i32) -> i32 {
    Read_Movies_From_Scenario_Ini_145(root, fresh != 0) as i32
}
/// # Safety
/// `root` is a valid C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_write_scenario_ini(root: *mut std::ffi::c_char) {
    Write_Scenario_Ini_146(root);
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_assign_houses() {
    unsafe {
        Assign_Houses_147();
    }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_remove_ai_players() {
    unsafe {
        Remove_AI_Players_148();
    }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_create_units() {
    unsafe {
        Create_Units_143();
    }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_reserve_infantry() {
    unsafe {
        Reserve_Infantry_150();
    }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_reserve_unit() {
    unsafe {
        Reserve_Unit_152();
    }
}
/// # Safety
/// `obj` is null or a valid flattened object allocation.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_scan_place_object(obj: *mut ObjectClass, cell: i32) -> i32 {
    Scan_Place_Object_160(obj, cell as i16)
}
/// # Safety
/// Both arrays hold at least `numcells` cells (outcells may alias cells only as shipped allows).
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_sort_cells(cells: *mut i16, numcells: i32, outcells: *mut i16) {
    Sort_Cells_163(cells, numcells, outcells);
}
/// # Safety
/// Both arrays hold at least the given counts.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_td_furthest_cell(
    cells: *const i16,
    numcells: i32,
    tcells: *const i16,
    numtcells: i32,
) -> i32 {
    Furthest_Cell_164(cells as *mut i16, numcells, tcells as *mut i16, numtcells)
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_clip_scatter(cell: i32, maxdist: i32) -> i32 {
    unsafe { Clip_Scatter_161(cell as i16, maxdist) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_ini_td_clip_move(cell: i32, facing: i32, dist: i32) -> i32 {
    unsafe { Clip_Move_162(cell as i16, facing as FacingType, dist) as i32 }
}
