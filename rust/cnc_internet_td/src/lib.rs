//! The WChat/PlanetWestwood internet glue -- `TIBERIANDAWN/INTERNET.CPP`,
//! translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **198
//! own live lines**, classes `CCFileClass`/`RawFileClass`. The unit
//! is live under the shipped `WIN32` defines, so it is translated,
//! not documented away. `TcpipManagerClass` is declared by the
//! routed-away `tcpip.h` but no live line reaches it.
//!
//! Shipped shape pinned here and in `cpp/harness/internet_td_diff.cpp`:
//!
//! * `Check_From_WChat` stages the INI text from disk
//!   (`RawFileClass`) or from the DDE server, then reads
//!   `Internet.Address`/`Port`/`Host` with `"Error"` as the sentinel
//!   default: any sentinel hit returns early (freeing the staging
//!   buffer only on the disk path), otherwise the PlanetWestwood
//!   globals are overwritten and `Special.IsFromWChat` is set.
//! * `Read_Game_Options` stages the file (or the DDE text) and fills
//!   the flat MPlayer globals, `BuildLevel`/`Seed`, the timing pair
//!   and `Special` from `[Options]`/`[Internet]`/`[Timing]`; it
//!   always resets `Options.GameSpeed` and returns 1 (0 only when a
//!   named file is unavailable).
//! * `Just_Path` truncates at the last backslash.
//! * `Do_The_Internet_Menu_Thang` is LIVE in TD (the RA body is
//!   `#if (0)`): the connecting dialog over the SeenBuff/TextButton/
//!   CCMessageBox recorders, returning true when the DDE server
//!   delivers the spawn packet and false on cancel.
//!
//! **The closure** (`cpp/extracted/internet_td/internetstub.h`) is the
//! Session/Special/Options slice, the file and DDE recorders, the
//! INI readers over a miniature profile scan, the flat MPlayer
//! globals and the UI recorders, translated with the unit so the
//! Rust side owns the same recorder state the C++ harness reads.
//! `Emergency_Exit` is a recorder that returns (the shipped body
//! exits); both sides continue identically.
//!
//! `tools/patch_internet_td_output.py` reroutes `atol`/`strrchr`
//! onto crate helpers and restores the one-bit truncation on the
//! `IsCaptureTheFlag` INI write.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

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

    /// `atol`: leading whitespace/sign/digits, 0 when there are none.
    ///
    /// # Safety
    /// `s` must be NUL-terminated (or null, yielding 0).
    pub unsafe fn cnc_internet_atol(s: *const std::ffi::c_char) -> i64 {
        unsafe {
            if s.is_null() {
                return 0;
            }
            let mut p = s;
            while *p == b' ' as std::ffi::c_char
                || *p == b'\t' as std::ffi::c_char
                || *p == b'\n' as std::ffi::c_char
                || *p == b'\r' as std::ffi::c_char
            {
                p = p.add(1);
            }
            let mut sign: i64 = 1;
            if *p == b'-' as std::ffi::c_char {
                sign = -1;
                p = p.add(1);
            } else if *p == b'+' as std::ffi::c_char {
                p = p.add(1);
            }
            let mut value: i64 = 0;
            while *p >= b'0' as std::ffi::c_char && *p <= b'9' as std::ffi::c_char {
                value = value * 10 + (*p as i64 - b'0' as i64);
                p = p.add(1);
            }
            sign * value
        }
    }

    /// `strrchr`: pointer to the last `c` in `s`, or null.
    ///
    /// # Safety
    /// `s` must be NUL-terminated.
    pub unsafe fn cnc_internet_strrchr(s: *mut std::ffi::c_char, c: i32) -> *mut std::ffi::c_char {
        unsafe {
            if s.is_null() {
                return std::ptr::null_mut();
            }
            let needle = c as std::ffi::c_char;
            let mut last: *mut std::ffi::c_char = std::ptr::null_mut();
            let mut p = s;
            loop {
                if *p == needle {
                    last = p;
                }
                if *p == 0 {
                    break;
                }
                p = p.add(1);
            }
            last
        }
    }

    include!("generated.rs");
}

pub use generated::{CNC_INTERNET_Record, GameOptionsClass, SessionClass, SpecialClass};

use std::ffi::{c_char, c_void};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- the shipped functions ---------------------------------------------------

/// `Check_From_WChat` (`INTERNET.CPP:109-221`).
pub fn check_from_wchat(name: *mut c_char) {
    init();
    unsafe { generated::Check_From_WChat_89(name) }
}

/// `Read_Game_Options` (`INTERNET.CPP:243-417`).
pub fn read_game_options(name: *mut c_char) -> i32 {
    init();
    unsafe { generated::Read_Game_Options_93(name) }
}

/// `Just_Path` (`INTERNET.CPP:444-453`).
pub fn just_path(path: *mut c_char, destpath: *mut c_char) {
    init();
    unsafe { generated::Just_Path_94(path, destpath) }
}

/// `Is_User_WChat_Registered` (`INTERNET.CPP:473-548`): shipped stub.
pub fn is_user_wchat_registered(buffer: *mut c_char, len: i32) -> bool {
    init();
    unsafe { generated::Is_User_WChat_Registered_95(buffer, len) }
}

/// `Spawn_WChat` (`INTERNET.CPP:568-697`): shipped stub.
pub fn spawn_wchat(can_launch: bool) -> bool {
    init();
    unsafe { generated::Spawn_WChat_96(can_launch) }
}

/// `Spawn_Registration_App` (`INTERNET.CPP:716-760`): shipped stub.
pub fn spawn_registration_app() -> bool {
    init();
    unsafe { generated::Spawn_Registration_App_97() }
}

/// `Do_The_Internet_Menu_Thang` (`INTERNET.CPP:780-969`): shipped stub.
pub fn do_the_internet_menu_thang() -> bool {
    init();
    unsafe { generated::Do_The_Internet_Menu_Thang_98() }
}

// --- recorder plumbing (the stub TU's C ABI) --------------------------------

/// The shared recorder (layout identical to `CNC_INTERNET_Record` in
/// `internetstub.h`).
pub fn record_get() -> *mut CNC_INTERNET_Record {
    init();
    unsafe { generated::CNC_INTERNET_Record_Get_50() }
}

/// Reset the recorder and the stub globals (`Session`, `Special`,
/// `Options`, the `EXTERNS.H` scalars, the DDE staging).
pub fn record_reset() {
    init();
    unsafe { generated::CNC_INTERNET_Record_Reset_51() }
}

/// `CNC_INTERNET_Raw_Set`.
pub fn raw_set(available: i32, size_val: i32, fill: *const u8, fill_len: i32) {
    unsafe { generated::CNC_INTERNET_Raw_Set_52(available, size_val, fill, fill_len) }
}

/// `CNC_INTERNET_CCFile_Set`.
pub fn ccfile_set(available: i32, fill: *const u8, fill_len: i32) {
    unsafe { generated::CNC_INTERNET_CCFile_Set_53(available, fill, fill_len) }
}

/// `CNC_INTERNET_DDE_Info_Set` (null clears the staging pointer).
pub fn dde_info_set(text: *const c_char) {
    unsafe { generated::CNC_INTERNET_DDE_Info_Set_54(text) }
}

/// `CNC_INTERNET_FindWindow_Set`.
pub fn find_window_set(result: *mut c_void) {
    unsafe { generated::CNC_INTERNET_FindWindow_Set_55(result) }
}

/// `CNC_INTERNET_ExpansionCS_Set`.
pub fn expansion_cs_set(present: i32) {
    unsafe { generated::CNC_INTERNET_ExpansionCS_Set_56(present) }
}

/// `CNC_INTERNET_CDDrive_Set`.
pub fn cd_drive_set(drive: i32) {
    unsafe { generated::CNC_INTERNET_CDDrive_Set_57(drive) }
}

/// `CNC_INTERNET_GetCDIndex_Set`.
pub fn get_cd_index_set(result: i32) {
    unsafe { generated::CNC_INTERNET_GetCDIndex_Set_58(result) }
}

/// `CNC_INTERNET_ForceCD_Set`.
pub fn force_cd_set(result: i32) {
    unsafe { generated::CNC_INTERNET_ForceCD_Set_59(result) }
}

/// `CNC_INTERNET_Scenario_Set`.
pub fn scenario_set(index: i32, desc: *const c_char) {
    unsafe { generated::CNC_INTERNET_Scenario_Set_60(index, desc) }
}

/// `CNC_INTERNET_Scenario_Count_Set`.
pub fn scenario_count_set(count: i32) {
    unsafe { generated::CNC_INTERNET_Scenario_Count_Set_61(count) }
}

/// `CNC_INTERNET_Seen_Set`.
pub fn seen_set(width: i32, height: i32) {
    unsafe { generated::CNC_INTERNET_Seen_Set_75(width, height) }
}

/// `CNC_INTERNET_ButtonInput_Set`.
pub fn button_input_set(value: i32) {
    unsafe { generated::CNC_INTERNET_ButtonInput_Set_76(value) }
}

/// `CNC_INTERNET_MessageBox_Set`.
pub fn message_box_set(result1: i32, result2: i32) {
    unsafe { generated::CNC_INTERNET_MessageBox_Set_77(result1, result2) }
}

/// `CNC_INTERNET_KeyboardCheck_Set`.
pub fn keyboard_check_set(value: i32) {
    unsafe { generated::CNC_INTERNET_KeyboardCheck_Set_78(value) }
}

/// `CNC_INTERNET_Format_Set`.
pub fn format_set(width: i32, height: i32) {
    unsafe { generated::CNC_INTERNET_Format_Set_79(width, height) }
}

// --- module globals ------------------------------------------------------------

fn copy_cstr(dst: *mut c_char, src: *const c_char, cap: usize) {
    unsafe {
        if dst.is_null() || cap == 0 {
            return;
        }
        let mut i = 0usize;
        while i + 1 < cap {
            let ch = if src.is_null() { 0 } else { *src.add(i) };
            *dst.add(i) = ch;
            if ch == 0 {
                return;
            }
            i += 1;
        }
        *dst.add(cap - 1) = 0;
    }
}

/// `PlanetWestwoodHandle` (`INTERNET.CPP`).
pub fn planet_handle_get() -> *const c_char {
    init();
    unsafe { generated::PlanetWestwoodHandle_80_get().as_ptr() }
}

/// Set `PlanetWestwoodHandle`.
pub fn planet_handle_set(value: *const c_char) {
    init();
    unsafe {
        copy_cstr(
            generated::PlanetWestwoodHandle_80_get_mut().as_mut_ptr(),
            value,
            7,
        );
    }
}

/// `PlanetWestwoodPassword` (`INTERNET.CPP`).
pub fn planet_password_get() -> *const c_char {
    init();
    unsafe { generated::PlanetWestwoodPassword_81_get().as_ptr() }
}

/// Set `PlanetWestwoodPassword`.
pub fn planet_password_set(value: *const c_char) {
    init();
    unsafe {
        copy_cstr(
            generated::PlanetWestwoodPassword_81_get_mut().as_mut_ptr(),
            value,
            9,
        );
    }
}

/// `PlanetWestwoodIPAddress` (`INTERNET.CPP`).
pub fn planet_ip_get() -> *const c_char {
    init();
    unsafe { generated::PlanetWestwoodIPAddress_12_get().as_ptr() }
}

/// Set `PlanetWestwoodIPAddress`.
pub fn planet_ip_set(value: *const c_char) {
    init();
    unsafe {
        copy_cstr(
            generated::PlanetWestwoodIPAddress_12_get_mut().as_mut_ptr(),
            value,
            40,
        );
    }
}

/// `PlanetWestwoodPortNumber` (`INTERNET.CPP`).
pub fn planet_port_get() -> i64 {
    init();
    unsafe { *generated::PlanetWestwoodPortNumber_13_get() as i64 }
}

/// Set `PlanetWestwoodPortNumber`.
pub fn planet_port_set(value: i64) {
    init();
    unsafe { *generated::PlanetWestwoodPortNumber_13_get_mut() = value as i32 };
}

/// `PlanetWestwoodIsHost` (`INTERNET.CPP`).
pub fn planet_is_host_get() -> bool {
    init();
    unsafe { *generated::PlanetWestwoodIsHost_14_get() }
}

/// Set `PlanetWestwoodIsHost`.
pub fn planet_is_host_set(value: bool) {
    init();
    unsafe { *generated::PlanetWestwoodIsHost_14_get_mut() = value };
}

/// `PlanetWestwoodGameID` (`INTERNET.CPP:77`).
/// Set `PlanetWestwoodGameID`.
pub fn planet_game_id_set(value: u64) {
    init();
    unsafe { *generated::PlanetWestwoodGameID_82_get_mut() = value as u32 };
}

pub fn planet_game_id_get() -> u64 {
    init();
    unsafe { *generated::PlanetWestwoodGameID_82_get() as u64 }
}

/// `PlanetWestwoodStartTime` (`INTERNET.CPP:78`).
/// Set `PlanetWestwoodStartTime`.
pub fn planet_start_time_set(value: u64) {
    init();
    unsafe { *generated::PlanetWestwoodStartTime_83_get_mut() = value as u32 };
}

pub fn planet_start_time_get() -> u64 {
    init();
    unsafe { *generated::PlanetWestwoodStartTime_83_get() as u64 }
}

/// `WChatHWND` (`INTERNET.CPP:79`).
/// Set `WChatHWND`.
pub fn wchat_hwnd_set(value: *mut c_void) {
    init();
    unsafe { *generated::WChatHWND_84_get_mut() = value };
}

pub fn wchat_hwnd_get() -> *mut c_void {
    init();
    unsafe { *generated::WChatHWND_84_get() }
}

/// `GameStatisticsPacketSent` (`INTERNET.CPP`).
/// Set `GameStatisticsPacketSent`.
pub fn stats_sent_set(value: bool) {
    init();
    unsafe { *generated::GameStatisticsPacketSent_36_get_mut() = value };
}

pub fn stats_sent_get() -> bool {
    init();
    unsafe { *generated::GameStatisticsPacketSent_36_get() }
}

/// `WChatMaxAhead` (`INTERNET.CPP`).
/// Set `WChatMaxAhead`.
pub fn wchat_max_ahead_set(value: i32) {
    init();
    unsafe { *generated::WChatMaxAhead_87_get_mut() = value };
}

pub fn wchat_max_ahead_get() -> i32 {
    init();
    unsafe { *generated::WChatMaxAhead_87_get() }
}

/// `WChatSendRate` (`INTERNET.CPP`).
/// Set `WChatSendRate`.
pub fn wchat_send_rate_set(value: i32) {
    init();
    unsafe { *generated::WChatSendRate_88_get_mut() = value };
}

pub fn wchat_send_rate_get() -> i32 {
    init();
    unsafe { *generated::WChatSendRate_88_get() }
}

/// `SpawnedFromWChat` (`INTERNET.CPP`).
pub fn spawned_from_wchat_get() -> bool {
    init();
    unsafe { *generated::SpawnedFromWChat_37_get() }
}

/// Set `SpawnedFromWChat`.
pub fn spawned_from_wchat_set(value: bool) {
    init();
    unsafe { *generated::SpawnedFromWChat_37_get_mut() = value };
}

/// `BuildLevel` (`EXTERNS.H:325`, stub storage).
pub fn build_level_get() -> i32 {
    init();
    unsafe { *generated::BuildLevel_3_get() }
}

/// `Seed` (`EXTERNS.H:360`, stub storage).
pub fn seed_get() -> i32 {
    init();
    unsafe { *generated::Seed_4_get() }
}

/// `UnitBuildPenalty` (`EXTERNS.H:480`, stub storage).
pub fn unit_build_penalty_get() -> i32 {
    init();
    unsafe { *generated::UnitBuildPenalty_5_get() }
}

/// `RequiredCD` (`EXTERNS.H:419`, stub storage).
pub fn required_cd_get() -> i32 {
    init();
    unsafe { *generated::RequiredCD_6_get() }
}

/// `RunningAsDLL` (`FUNCTION.H:1021`, stub storage).
pub fn running_as_dll_get() -> bool {
    init();
    unsafe { *generated::RunningAsDLL_7_get() }
}

/// Set `RunningAsDLL`.
pub fn running_as_dll_set(value: bool) {
    init();
    unsafe { *generated::RunningAsDLL_7_get_mut() = value };
}

/// `Options.GameSpeed` (stub storage).
pub fn game_speed_get() -> u32 {
    init();
    unsafe { generated::Options_2_get().GameSpeed }
}

/// Set `Options.GameSpeed`.
pub fn game_speed_set(value: u32) {
    init();
    unsafe { generated::Options_2_get_mut().GameSpeed = value };
}

// --- snapshots -----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_internet_td_snapshot`).
pub const SNAPSHOT_LEN: usize = 67;

fn hash_cstr(p: *const c_char) -> i64 {
    let mut h: u64 = 5381;
    if p.is_null() {
        return h as i64;
    }
    unsafe {
        let mut q = p;
        while *q != 0 {
            h = h.wrapping_mul(33).wrapping_add(*q as u8 as u64);
            q = q.add(1);
        }
    }
    h as i64
}

/// The numeric snapshot: flat MPlayer globals, the EXTERNS.H scalars,
/// the thirteen Special flags, the module globals, then the TD UI
/// recorder counters.
pub fn snapshot_values() -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let sp = &*generated::Special_1_get();
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        out[0] = *generated::ScenarioIdx_34_get() as i64;
        out[1] = *generated::Scenario_35_get() as i64;
        out[2] = *generated::MPlayerColorIdx_22_get() as i64;
        out[3] = *generated::MPlayerPrefColor_23_get() as i64;
        out[4] = *generated::MPlayerHouse_24_get() as i64;
        out[5] = *generated::MPlayerBases_26_get() as i64;
        out[6] = *generated::MPlayerCredits_27_get() as i64;
        out[7] = *generated::MPlayerTiberium_28_get() as i64;
        out[8] = *generated::MPlayerGoodies_29_get() as i64;
        out[9] = *generated::MPlayerGhosts_30_get() as i64;
        out[10] = *generated::MPlayerUnitCount_31_get() as i64;
        out[11] = *generated::MPlayerMaxAhead_32_get() as i64;
        out[12] = *generated::FrameSendRate_33_get() as i64;
        out[13] = *generated::MPlayerLocalID_25_get() as i64;
        out[14] = *generated::BuildLevel_3_get() as i64;
        out[15] = *generated::Seed_4_get() as i64;
        out[16] = *generated::UnitBuildPenalty_5_get() as i64;
        out[17] = *generated::RequiredCD_6_get() as i64;
        out[18] = *generated::RunningAsDLL_7_get() as i64;
        out[19] = generated::Options_2_get().GameSpeed as i64;
        out[20] = sp.IsShadowGrow as i64;
        out[21] = sp.IsSpeedBuild as i64;
        out[22] = sp.IsFromInstall as i64;
        out[23] = sp.IsCaptureTheFlag as i64;
        out[24] = sp.IsInert as i64;
        out[25] = sp.IsThreePoint as i64;
        out[26] = sp.IsTGrowth as i64;
        out[27] = sp.IsTSpread as i64;
        out[28] = sp.IsFromWChat as i64;
        out[29] = sp.UseMCVDeploy as i64;
        out[30] = sp.IsMCVDeploy as i64;
        out[31] = sp.IsEarlyWin as i64;
        out[32] = sp.ModernBalance as i64;
        out[33] = *generated::PlanetWestwoodPortNumber_13_get() as i64;
        out[34] = *generated::PlanetWestwoodGameID_82_get() as i64;
        out[35] = *generated::PlanetWestwoodStartTime_83_get() as i64;
        out[36] = *generated::WChatHWND_84_get() as i64;
        out[37] = *generated::GameStatisticsPacketSent_36_get() as i64;
        out[38] = *generated::WChatMaxAhead_87_get() as i64;
        out[39] = *generated::WChatSendRate_88_get() as i64;
        out[40] = *generated::SpawnedFromWChat_37_get() as i64;
        out[41] = *generated::PlanetWestwoodIsHost_14_get() as i64;
        out[42] = *generated::UseVirtualSubnetServer_85_get() as i64;
        out[43] = *generated::InternetMaxPlayers_86_get() as i64;
        out[44] = hash_cstr(generated::MPlayerName_20_get().as_ptr());
        out[45] = hash_cstr(generated::MPlayerGameName_21_get().as_ptr());
        out[46] = r.FancyCalls as i64;
        out[47] = r.FormatCalls as i64;
        out[48] = r.DialogCalls as i64;
        out[49] = r.CaptionCalls as i64;
        out[50] = r.LoadTitleCalls as i64;
        out[51] = r.BlitCalls as i64;
        out[52] = r.SetPaletteCalls as i64;
        out[53] = r.SetLogicPageCalls as i64;
        out[54] = r.HideMouseCalls as i64;
        out[55] = r.ShowMouseCalls as i64;
        out[56] = r.SendDDECalls as i64;
        out[57] = r.SendDDELastLen as i64;
        out[58] = r.SendDDELastType as i64;
        out[59] = r.TextButtonCtorCalls as i64;
        out[60] = r.TextButtonDrawCalls as i64;
        out[61] = r.TextButtonInputCalls as i64;
        out[62] = r.MessageBoxCalls as i64;
        out[63] = r.MessageBoxLastText as i64;
        out[64] = r.KeyboardCheckCalls as i64;
        out[65] = r.ClearCalls as i64;
        out[66] = (*generated::LogicPage_17_get()).is_null() as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_check_from_wchat(name: *mut c_char) {
    check_from_wchat(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_read_game_options(name: *mut c_char) -> i32 {
    read_game_options(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_just_path(path: *mut c_char, destpath: *mut c_char) {
    just_path(path, destpath)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_is_user_wchat_registered(
    buffer: *mut c_char,
    len: i32,
) -> i32 {
    is_user_wchat_registered(buffer, len) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_spawn_wchat(can_launch: i32) -> i32 {
    spawn_wchat(can_launch != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_spawn_registration_app() -> i32 {
    spawn_registration_app() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_do_the_internet_menu_thang() -> i32 {
    do_the_internet_menu_thang() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_record_get() -> *mut CNC_INTERNET_Record {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_raw_set(
    available: i32,
    size_val: i32,
    fill: *const u8,
    fill_len: i32,
) {
    raw_set(available, size_val, fill, fill_len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_ccfile_set(
    available: i32,
    fill: *const u8,
    fill_len: i32,
) {
    ccfile_set(available, fill, fill_len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_dde_info_set(text: *const c_char) {
    dde_info_set(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_find_window_set(result: *mut c_void) {
    find_window_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_expansion_cs_set(present: i32) {
    expansion_cs_set(present)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_cd_drive_set(drive: i32) {
    cd_drive_set(drive)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_get_cd_index_set(result: i32) {
    get_cd_index_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_force_cd_set(result: i32) {
    force_cd_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_scenario_set(index: i32, desc: *const c_char) {
    scenario_set(index, desc)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_scenario_count_set(count: i32) {
    scenario_count_set(count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_handle_get() -> *const c_char {
    planet_handle_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_handle_set(value: *const c_char) {
    planet_handle_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_password_get() -> *const c_char {
    planet_password_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_password_set(value: *const c_char) {
    planet_password_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_ip_get() -> *const c_char {
    planet_ip_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_ip_set(value: *const c_char) {
    planet_ip_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_port_get() -> i64 {
    planet_port_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_port_set(value: i64) {
    planet_port_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_is_host_get() -> i32 {
    planet_is_host_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_is_host_set(value: i32) {
    planet_is_host_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_game_id_get() -> u64 {
    planet_game_id_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_start_time_get() -> u64 {
    planet_start_time_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_wchat_hwnd_get() -> *mut c_void {
    wchat_hwnd_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_stats_sent_get() -> i32 {
    stats_sent_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_wchat_max_ahead_get() -> i32 {
    wchat_max_ahead_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_wchat_send_rate_get() -> i32 {
    wchat_send_rate_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_spawned_from_wchat_get() -> i32 {
    spawned_from_wchat_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_spawned_from_wchat_set(value: i32) {
    spawned_from_wchat_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_build_level_get() -> i32 {
    build_level_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_seed_get() -> i32 {
    seed_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_unit_build_penalty_get() -> i32 {
    unit_build_penalty_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_required_cd_get() -> i32 {
    required_cd_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_running_as_dll_get() -> i32 {
    running_as_dll_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_running_as_dll_set(value: i32) {
    running_as_dll_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_game_speed_get() -> u32 {
    game_speed_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_game_speed_set(value: u32) {
    game_speed_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_game_id_set(value: u64) {
    planet_game_id_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_planet_start_time_set(value: u64) {
    planet_start_time_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_wchat_hwnd_set(value: *mut c_void) {
    wchat_hwnd_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_stats_sent_set(value: i32) {
    stats_sent_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_wchat_max_ahead_set(value: i32) {
    wchat_max_ahead_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_wchat_send_rate_set(value: i32) {
    wchat_send_rate_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_snapshot(out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len < SNAPSHOT_LEN as i32 {
        return -1;
    }
    let values = snapshot_values();
    unsafe {
        for (i, v) in values.iter().enumerate() {
            *out.add(i) = *v;
        }
    }
    SNAPSHOT_LEN as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_session_handle_get() -> *const c_char {
    init();
    unsafe { generated::Session_0_get().Handle.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_session_game_name_get() -> *const c_char {
    init();
    unsafe { generated::Session_0_get().GameName.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_session_scenario_description_get() -> *const c_char {
    init();
    unsafe {
        generated::Session_0_get()
            .Options
            .ScenarioDescription
            .as_ptr()
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_seen_set(width: i32, height: i32) {
    seen_set(width, height)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_button_input_set(value: i32) {
    button_input_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_message_box_set(result1: i32, result2: i32) {
    message_box_set(result1, result2)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_keyboard_check_set(value: i32) {
    keyboard_check_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_format_set(width: i32, height: i32) {
    format_set(width, height)
}

/// `UseVirtualSubnetServer` (unit global).
pub fn use_virtual_subnet_set(value: bool) {
    init();
    unsafe { *generated::UseVirtualSubnetServer_85_get_mut() = value };
}

/// `InternetMaxPlayers` (unit global).
pub fn internet_max_players_set(value: i32) {
    init();
    unsafe { *generated::InternetMaxPlayers_86_get_mut() = value };
}

/// `MPlayerName` (flat global).
pub fn mplayer_name_get() -> *const c_char {
    init();
    unsafe { generated::MPlayerName_20_get().as_ptr() }
}

/// `MPlayerGameName` (flat global).
pub fn mplayer_game_name_get() -> *const c_char {
    init();
    unsafe { generated::MPlayerGameName_21_get().as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_use_virtual_subnet_set(value: i32) {
    use_virtual_subnet_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_internet_max_players_set(value: i32) {
    internet_max_players_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_mplayer_name_get() -> *const c_char {
    mplayer_name_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_td_mplayer_game_name_get() -> *const c_char {
    mplayer_game_name_get()
}
