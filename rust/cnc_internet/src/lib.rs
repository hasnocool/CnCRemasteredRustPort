//! The WChat/PlanetWestwood internet glue -- `REDALERT/INTERNET.CPP` /
//! `INTERNET.H`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **198
//! own live lines**, classes `CCFileClass`/`RawFileClass`. The unit
//! is live under the shipped `WIN32` defines (the whole file sits
//! under `#ifdef WIN32`; the protocol defines alone measure it
//! compiled out), so it is translated, not documented away.
//! `TcpipManagerClass` is declared by the routed-away `tcpip.h` but
//! no live line reaches it.
//!
//! Shipped shape pinned here and in `cpp/harness/internet_diff.cpp`:
//!
//! * `Check_From_WChat` (`INTERNET.CPP:109-221`) stages the INI text
//!   from disk (`RawFileClass`) or from the DDE server, then reads
//!   `Internet.Address`/`Port`/`Host` with `"Error"` as the sentinel
//!   default: any sentinel hit returns early (freeing the staging
//!   buffer only on the disk path), otherwise the PlanetWestwood
//!   globals are overwritten and `Special.IsFromWChat` is set.
//!   `Host` is true iff the value contains a `'1'`.
//! * `Read_Game_Options` (`INTERNET.CPP:243-417`) stages the file (or
//!   the DDE text), fills `Session`/`Special` and the timing globals
//!   from `[Options]`/`[Internet]`/`[Timing]`, matches the scenario
//!   description against `Session.Scenarios`, and -- host only, on a
//!   miss -- forces the Counterstrike CD (`RequiredCD = 2`,
//!   `Emergency_Exit` when the force fails and not running as a DLL)
//!   and rescans. It always resets `Options.GameSpeed`, mirrors the
//!   timing pair into both `Session` and the `WChat*` globals, frees
//!   the staging buffer on the disk path, and returns 1 (0 only when
//!   a named file is unavailable).
//! * `Just_Path` (`INTERNET.CPP:444-453`) truncates at the last
//!   backslash.
//! * `Is_User_WChat_Registered`, `Spawn_WChat`,
//!   `Spawn_Registration_App` and `Do_The_Internet_Menu_Thang` are
//!   the shipped `return false;` stubs (`INTERNET.CPP:473-548,
//!   568-697, 716-760, 780-969`): their `#if (0)` bodies stay dead
//!   and are not resurrected.
//! * The module globals (`INTERNET.CPP:72-85`) keep their shipped
//!   initialisers (`PlanetWestwoodIPAddress` =
//!   `"206.154.108.87"`, port 1234).
//!
//! **The closure** (`cpp/extracted/internet/internetstub.h`) is the
//! Session/Special/Options slice, the file and DDE recorders, and
//! the INI readers over a miniature profile scan, translated with
//! the unit so the Rust side owns the same recorder state the C++
//! harness reads. `Emergency_Exit` is a recorder that returns (the
//! shipped body exits); both sides continue identically.
//!
//! `tools/patch_internet.py` reroutes `atol`/`strrchr` onto crate
//! helpers and restores the one-bit truncation on the two INI
//! writes into `SpecialClass`.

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
    unsafe { generated::Check_From_WChat_48(name) }
}

/// `Read_Game_Options` (`INTERNET.CPP:243-417`).
pub fn read_game_options(name: *mut c_char) -> i32 {
    init();
    unsafe { generated::Read_Game_Options_52(name) }
}

/// `Just_Path` (`INTERNET.CPP:444-453`).
pub fn just_path(path: *mut c_char, destpath: *mut c_char) {
    init();
    unsafe { generated::Just_Path_53(path, destpath) }
}

/// `Is_User_WChat_Registered` (`INTERNET.CPP:473-548`): shipped stub.
pub fn is_user_wchat_registered(buffer: *mut c_char, len: i32) -> bool {
    init();
    unsafe { generated::Is_User_WChat_Registered_54(buffer, len) }
}

/// `Spawn_WChat` (`INTERNET.CPP:568-697`): shipped stub.
pub fn spawn_wchat(can_launch: bool) -> bool {
    init();
    unsafe { generated::Spawn_WChat_55(can_launch) }
}

/// `Spawn_Registration_App` (`INTERNET.CPP:716-760`): shipped stub.
pub fn spawn_registration_app() -> bool {
    init();
    unsafe { generated::Spawn_Registration_App_56() }
}

/// `Do_The_Internet_Menu_Thang` (`INTERNET.CPP:780-969`): shipped stub.
pub fn do_the_internet_menu_thang() -> bool {
    init();
    unsafe { generated::Do_The_Internet_Menu_Thang_57() }
}

// --- recorder plumbing (the stub TU's C ABI) --------------------------------

/// The shared recorder (layout identical to `CNC_INTERNET_Record` in
/// `internetstub.h`).
pub fn record_get() -> *mut CNC_INTERNET_Record {
    init();
    unsafe { generated::CNC_INTERNET_Record_Get_25() }
}

/// Reset the recorder and the stub globals (`Session`, `Special`,
/// `Options`, the `EXTERNS.H` scalars, the DDE staging).
pub fn record_reset() {
    init();
    unsafe { generated::CNC_INTERNET_Record_Reset_26() }
}

/// `CNC_INTERNET_Raw_Set`.
pub fn raw_set(available: i32, size_val: i32, fill: *const u8, fill_len: i32) {
    unsafe { generated::CNC_INTERNET_Raw_Set_27(available, size_val, fill, fill_len) }
}

/// `CNC_INTERNET_CCFile_Set`.
pub fn ccfile_set(available: i32, fill: *const u8, fill_len: i32) {
    unsafe { generated::CNC_INTERNET_CCFile_Set_28(available, fill, fill_len) }
}

/// `CNC_INTERNET_DDE_Info_Set` (null clears the staging pointer).
pub fn dde_info_set(text: *const c_char) {
    unsafe { generated::CNC_INTERNET_DDE_Info_Set_29(text) }
}

/// `CNC_INTERNET_FindWindow_Set`.
pub fn find_window_set(result: *mut c_void) {
    unsafe { generated::CNC_INTERNET_FindWindow_Set_30(result) }
}

/// `CNC_INTERNET_ExpansionCS_Set`.
pub fn expansion_cs_set(present: i32) {
    unsafe { generated::CNC_INTERNET_ExpansionCS_Set_31(present) }
}

/// `CNC_INTERNET_CDDrive_Set`.
pub fn cd_drive_set(drive: i32) {
    unsafe { generated::CNC_INTERNET_CDDrive_Set_32(drive) }
}

/// `CNC_INTERNET_GetCDIndex_Set`.
pub fn get_cd_index_set(result: i32) {
    unsafe { generated::CNC_INTERNET_GetCDIndex_Set_33(result) }
}

/// `CNC_INTERNET_ForceCD_Set`.
pub fn force_cd_set(result: i32) {
    unsafe { generated::CNC_INTERNET_ForceCD_Set_34(result) }
}

/// `CNC_INTERNET_Scenario_Set`.
pub fn scenario_set(index: i32, desc: *const c_char) {
    unsafe { generated::CNC_INTERNET_Scenario_Set_35(index, desc) }
}

/// `CNC_INTERNET_Scenario_Count_Set`.
pub fn scenario_count_set(count: i32) {
    unsafe { generated::CNC_INTERNET_Scenario_Count_Set_36(count) }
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

/// `PlanetWestwoodHandle` (`INTERNET.CPP:72`).
pub fn planet_handle_get() -> *const c_char {
    init();
    unsafe { generated::PlanetWestwoodHandle_38_get().as_ptr() }
}

/// Set `PlanetWestwoodHandle`.
pub fn planet_handle_set(value: *const c_char) {
    init();
    unsafe {
        copy_cstr(
            generated::PlanetWestwoodHandle_38_get_mut().as_mut_ptr(),
            value,
            7,
        );
    }
}

/// `PlanetWestwoodPassword` (`INTERNET.CPP:73`).
pub fn planet_password_get() -> *const c_char {
    init();
    unsafe { generated::PlanetWestwoodPassword_39_get().as_ptr() }
}

/// Set `PlanetWestwoodPassword`.
pub fn planet_password_set(value: *const c_char) {
    init();
    unsafe {
        copy_cstr(
            generated::PlanetWestwoodPassword_39_get_mut().as_mut_ptr(),
            value,
            9,
        );
    }
}

/// `PlanetWestwoodIPAddress` (`INTERNET.CPP:74`).
pub fn planet_ip_get() -> *const c_char {
    init();
    unsafe { generated::PlanetWestwoodIPAddress_11_get().as_ptr() }
}

/// Set `PlanetWestwoodIPAddress`.
pub fn planet_ip_set(value: *const c_char) {
    init();
    unsafe {
        copy_cstr(
            generated::PlanetWestwoodIPAddress_11_get_mut().as_mut_ptr(),
            value,
            40,
        );
    }
}

/// `PlanetWestwoodPortNumber` (`INTERNET.CPP:75`).
pub fn planet_port_get() -> i64 {
    init();
    unsafe { *generated::PlanetWestwoodPortNumber_12_get() as i64 }
}

/// Set `PlanetWestwoodPortNumber`.
pub fn planet_port_set(value: i64) {
    init();
    unsafe { *generated::PlanetWestwoodPortNumber_12_get_mut() = value as i32 };
}

/// `PlanetWestwoodIsHost` (`INTERNET.CPP:76`).
pub fn planet_is_host_get() -> bool {
    init();
    unsafe { *generated::PlanetWestwoodIsHost_13_get() }
}

/// Set `PlanetWestwoodIsHost`.
pub fn planet_is_host_set(value: bool) {
    init();
    unsafe { *generated::PlanetWestwoodIsHost_13_get_mut() = value };
}

/// `PlanetWestwoodGameID` (`INTERNET.CPP:77`).
/// Set `PlanetWestwoodGameID`.
pub fn planet_game_id_set(value: u64) {
    init();
    unsafe { *generated::PlanetWestwoodGameID_40_get_mut() = value as u32 };
}

pub fn planet_game_id_get() -> u64 {
    init();
    unsafe { *generated::PlanetWestwoodGameID_40_get() as u64 }
}

/// `PlanetWestwoodStartTime` (`INTERNET.CPP:78`).
/// Set `PlanetWestwoodStartTime`.
pub fn planet_start_time_set(value: u64) {
    init();
    unsafe { *generated::PlanetWestwoodStartTime_41_get_mut() = value as u32 };
}

pub fn planet_start_time_get() -> u64 {
    init();
    unsafe { *generated::PlanetWestwoodStartTime_41_get() as u64 }
}

/// `WChatHWND` (`INTERNET.CPP:79`).
/// Set `WChatHWND`.
pub fn wchat_hwnd_set(value: *mut c_void) {
    init();
    unsafe { *generated::WChatHWND_42_get_mut() = value };
}

pub fn wchat_hwnd_get() -> *mut c_void {
    init();
    unsafe { *generated::WChatHWND_42_get() }
}

/// `GameStatisticsPacketSent` (`INTERNET.CPP:80`).
/// Set `GameStatisticsPacketSent`.
pub fn stats_sent_set(value: bool) {
    init();
    unsafe { *generated::GameStatisticsPacketSent_43_get_mut() = value };
}

pub fn stats_sent_get() -> bool {
    init();
    unsafe { *generated::GameStatisticsPacketSent_43_get() }
}

/// `ConnectionLost` (`INTERNET.CPP:81`).
/// Set `ConnectionLost`.
pub fn connection_lost_set(value: bool) {
    init();
    unsafe { *generated::ConnectionLost_44_get_mut() = value };
}

pub fn connection_lost_get() -> bool {
    init();
    unsafe { *generated::ConnectionLost_44_get() }
}

/// `WChatMaxAhead` (`INTERNET.CPP:82`).
/// Set `WChatMaxAhead`.
pub fn wchat_max_ahead_set(value: i32) {
    init();
    unsafe { *generated::WChatMaxAhead_45_get_mut() = value };
}

pub fn wchat_max_ahead_get() -> i32 {
    init();
    unsafe { *generated::WChatMaxAhead_45_get() }
}

/// `WChatSendRate` (`INTERNET.CPP:83`).
/// Set `WChatSendRate`.
pub fn wchat_send_rate_set(value: i32) {
    init();
    unsafe { *generated::WChatSendRate_46_get_mut() = value };
}

pub fn wchat_send_rate_get() -> i32 {
    init();
    unsafe { *generated::WChatSendRate_46_get() }
}

/// `SpawnedFromWChat` (`INTERNET.CPP:84`).
pub fn spawned_from_wchat_get() -> bool {
    init();
    unsafe { *generated::SpawnedFromWChat_37_get() }
}

/// `ShowCommand` (`INTERNET.CPP:85`).
/// Set `ShowCommand`.
pub fn show_command_set(value: i32) {
    init();
    unsafe { *generated::ShowCommand_47_get_mut() = value };
}

pub fn show_command_get() -> i32 {
    init();
    unsafe { *generated::ShowCommand_47_get() }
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

/// One `i64` per numeric snapshot slot (see `cnc_internet_snapshot`).
pub const SNAPSHOT_LEN: usize = 43;

/// The numeric snapshot: Session options/scalars, the EXTERNS.H
/// scalars, the thirteen Special flags, then the module globals.
pub fn snapshot_values() -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let s = &*generated::Session_0_get();
        let sp = &*generated::Special_1_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        out[0] = s.Options.ScenarioIndex as i64;
        out[1] = s.Options.Bases as i64;
        out[2] = s.Options.Credits as i64;
        out[3] = s.Options.Tiberium as i64;
        out[4] = s.Options.Goodies as i64;
        out[5] = s.Options.Ghosts as i64;
        out[6] = s.Options.UnitCount as i64;
        out[7] = s.Options.AIPlayers as i64;
        out[8] = s.PrefColor as i64;
        out[9] = s.ColorIdx as i64;
        out[10] = s.House as i64;
        out[11] = s.MaxAhead as i64;
        out[12] = s.FrameSendRate as i64;
        out[13] = generated::Options_2_get().GameSpeed as i64;
        out[14] = *generated::BuildLevel_3_get() as i64;
        out[15] = *generated::Seed_4_get() as i64;
        out[16] = *generated::UnitBuildPenalty_5_get() as i64;
        out[17] = *generated::RequiredCD_6_get() as i64;
        out[18] = *generated::RunningAsDLL_7_get() as i64;
        out[19] = sp.IsShadowGrow as i64;
        out[20] = sp.IsSpeedBuild as i64;
        out[21] = sp.IsFromInstall as i64;
        out[22] = sp.IsCaptureTheFlag as i64;
        out[23] = sp.IsInert as i64;
        out[24] = sp.IsThreePoint as i64;
        out[25] = sp.IsTGrowth as i64;
        out[26] = sp.IsTSpread as i64;
        out[27] = sp.IsFromWChat as i64;
        out[28] = sp.UseMCVDeploy as i64;
        out[29] = sp.IsMCVDeploy as i64;
        out[30] = sp.IsEarlyWin as i64;
        out[31] = sp.ModernBalance as i64;
        out[32] = *generated::PlanetWestwoodPortNumber_12_get() as i64;
        out[33] = *generated::PlanetWestwoodGameID_40_get() as i64;
        out[34] = *generated::PlanetWestwoodStartTime_41_get() as i64;
        out[35] = *generated::WChatHWND_42_get() as i64;
        out[36] = *generated::GameStatisticsPacketSent_43_get() as i64;
        out[37] = *generated::ConnectionLost_44_get() as i64;
        out[38] = *generated::WChatMaxAhead_45_get() as i64;
        out[39] = *generated::WChatSendRate_46_get() as i64;
        out[40] = *generated::SpawnedFromWChat_37_get() as i64;
        out[41] = *generated::ShowCommand_47_get() as i64;
        out[42] = *generated::PlanetWestwoodIsHost_13_get() as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_check_from_wchat(name: *mut c_char) {
    check_from_wchat(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_read_game_options(name: *mut c_char) -> i32 {
    read_game_options(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_just_path(path: *mut c_char, destpath: *mut c_char) {
    just_path(path, destpath)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_is_user_wchat_registered(
    buffer: *mut c_char,
    len: i32,
) -> i32 {
    is_user_wchat_registered(buffer, len) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_spawn_wchat(can_launch: i32) -> i32 {
    spawn_wchat(can_launch != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_spawn_registration_app() -> i32 {
    spawn_registration_app() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_do_the_internet_menu_thang() -> i32 {
    do_the_internet_menu_thang() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_record_get() -> *mut CNC_INTERNET_Record {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_raw_set(
    available: i32,
    size_val: i32,
    fill: *const u8,
    fill_len: i32,
) {
    raw_set(available, size_val, fill, fill_len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_ccfile_set(available: i32, fill: *const u8, fill_len: i32) {
    ccfile_set(available, fill, fill_len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_dde_info_set(text: *const c_char) {
    dde_info_set(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_find_window_set(result: *mut c_void) {
    find_window_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_expansion_cs_set(present: i32) {
    expansion_cs_set(present)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_cd_drive_set(drive: i32) {
    cd_drive_set(drive)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_get_cd_index_set(result: i32) {
    get_cd_index_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_force_cd_set(result: i32) {
    force_cd_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_scenario_set(index: i32, desc: *const c_char) {
    scenario_set(index, desc)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_scenario_count_set(count: i32) {
    scenario_count_set(count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_handle_get() -> *const c_char {
    planet_handle_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_handle_set(value: *const c_char) {
    planet_handle_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_password_get() -> *const c_char {
    planet_password_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_password_set(value: *const c_char) {
    planet_password_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_ip_get() -> *const c_char {
    planet_ip_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_ip_set(value: *const c_char) {
    planet_ip_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_port_get() -> i64 {
    planet_port_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_port_set(value: i64) {
    planet_port_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_is_host_get() -> i32 {
    planet_is_host_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_is_host_set(value: i32) {
    planet_is_host_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_game_id_get() -> u64 {
    planet_game_id_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_start_time_get() -> u64 {
    planet_start_time_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_wchat_hwnd_get() -> *mut c_void {
    wchat_hwnd_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_stats_sent_get() -> i32 {
    stats_sent_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_connection_lost_get() -> i32 {
    connection_lost_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_wchat_max_ahead_get() -> i32 {
    wchat_max_ahead_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_wchat_send_rate_get() -> i32 {
    wchat_send_rate_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_spawned_from_wchat_get() -> i32 {
    spawned_from_wchat_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_spawned_from_wchat_set(value: i32) {
    spawned_from_wchat_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_show_command_get() -> i32 {
    show_command_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_build_level_get() -> i32 {
    build_level_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_seed_get() -> i32 {
    seed_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_unit_build_penalty_get() -> i32 {
    unit_build_penalty_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_required_cd_get() -> i32 {
    required_cd_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_running_as_dll_get() -> i32 {
    running_as_dll_get() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_running_as_dll_set(value: i32) {
    running_as_dll_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_game_speed_get() -> u32 {
    game_speed_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_game_speed_set(value: u32) {
    game_speed_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_game_id_set(value: u64) {
    planet_game_id_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_planet_start_time_set(value: u64) {
    planet_start_time_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_wchat_hwnd_set(value: *mut c_void) {
    wchat_hwnd_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_stats_sent_set(value: i32) {
    stats_sent_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_connection_lost_set(value: i32) {
    connection_lost_set(value != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_wchat_max_ahead_set(value: i32) {
    wchat_max_ahead_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_wchat_send_rate_set(value: i32) {
    wchat_send_rate_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_show_command_set(value: i32) {
    show_command_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_snapshot(out: *mut i64, len: i32) -> i32 {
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
pub unsafe extern "C" fn cnc_internet_session_handle_get() -> *const c_char {
    init();
    unsafe { generated::Session_0_get().Handle.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_session_game_name_get() -> *const c_char {
    init();
    unsafe { generated::Session_0_get().GameName.as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_internet_session_scenario_description_get() -> *const c_char {
    init();
    unsafe {
        generated::Session_0_get()
            .Options
            .ScenarioDescription
            .as_ptr()
    }
}
