//! `Get_Scenario_Digest` and `Read_Scenario_INI_Write_INB` from
//! `REDALERT/INICODE.CPP`, translated.
//!
//! The scenario-digest helper (collect the `[DIGEST]` hex entries,
//! hex-decode, RSA-decrypt via `BigInt::exp_b_mod_c`, truncate the
//! INI text at `[DIGEST]`) and the scenario INI-to-INB converter:
//! read `<root>.INI` into the staging buffer, verify the SHA digest,
//! CRC the text, emit the binary header plus the `[Basic]` fields,
//! run every `Read_INI` fan-out (houses, teams, triggers, map,
//! terrain, units, aircraft, vessels, infantry, buildings, base,
//! overlays, smudges), assemble the briefing text, and write the
//! binary image to `<root>.INB`.
//!
//! The shipped body sits under `#ifdef TOFIX`, which no shipped
//! build defines (measured 0 own live lines with `--defines
//! shipped`); per the assignment this unit is translated with the
//! guard defined in the stub header (the `cnc_mcimovie`
//! precedent), so the shipped body reaches the translator
//! verbatim. `KEY_D`/`KEY_N` are defined nowhere in the shipped
//! tree; the stub supplies scripted values.
//!
//! **The closure** (`cpp/extracted/inicode/inicodestub.h`) carries
//! the reached surface over a scripted recorder: in-memory
//! `WWGetPrivateProfileString`/`Int` INI lookup (including the
//! key-enumeration walk the digest collector uses), `CCFileClass`
//! over a scripted file image with a written-bytes capture, the
//! `BigInt`/`SHAEngine` stub arithmetic, `Write_Bin_*` staging,
//! and the `Read_INI` recorder fan-out. The stub TU is translated
//! with the unit; this crate mirrors the record accessors.
//! `tools/patch_inicode_output.py` stabilises the recorder names,
//! reroutes the `snprintf` sites to `cnc_sprintf`, restores the
//! dropped `SHAEngine` constructor, and strips the NDEBUG assert.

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
    use crate::{cnc_strcat, cnc_strstr};
    include!("generated.rs");
}

pub use generated::{
    BaseClass, BigInt, BuildingClass, CCFileClass, HouseClass, HouseTypeClass, InicodeStubRecord,
    MapClass, SHAEngine, ScenarioClass, SessionClass, ThemeClass, WWMessageBoxClass,
};

use std::ffi::{c_char, c_void, CStr};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// `strcat`, which the normaliser names but `libcshim` does not carry
/// (the `cnc_ccini` precedent).
pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    unsafe {
        let mut end = dest;
        while *end != 0 {
            end = end.add(1);
        }
        let mut from = src;
        loop {
            let byte = *from;
            *end = byte;
            if byte == 0 {
                break;
            }
            end = end.add(1);
            from = from.add(1);
        }
        dest
    }
}

/// `strstr` (`cnc_support` has no substring search; the
/// `cnc_display_td` precedent).
pub unsafe fn cnc_strstr(s: *const c_char, needle: *const c_char) -> *mut c_char {
    unsafe {
        if s.is_null() || needle.is_null() {
            return std::ptr::null_mut();
        }
        let hay = CStr::from_ptr(s).to_bytes();
        let pat = CStr::from_ptr(needle).to_bytes();
        if pat.is_empty() {
            return s as *mut c_char;
        }
        if pat.len() > hay.len() {
            return std::ptr::null_mut();
        }
        for i in 0..=(hay.len() - pat.len()) {
            if &hay[i..i + pat.len()] == pat {
                return s.add(i) as *mut c_char;
            }
        }
        std::ptr::null_mut()
    }
}

// --- safe wrapper ------------------------------------------------------------

pub fn get_scenario_digest(digest: *mut c_char, buffer: *mut c_char) {
    init();
    unsafe { generated::Get_Scenario_Digest(digest, buffer) }
}

pub fn read_scenario_ini_write_inb(root: *mut c_char, fresh: bool) -> bool {
    init();
    unsafe { generated::Read_Scenario_INI_Write_INB(root, fresh) }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut InicodeStubRecord {
    init();
    unsafe { generated::CNC_INICODE_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_INICODE_Record_Reset() }
}

pub fn file_set(content: *const c_char) {
    unsafe { generated::CNC_INICODE_File_Set(content) }
}

pub fn ini_version_set(value: u64) {
    unsafe { generated::CNC_INICODE_IniVersion_Set(value as u32) }
}

pub fn theme_set(value: i32) {
    unsafe { generated::CNC_INICODE_Theme_Set(value) }
}

pub fn house_set(value: i32) {
    unsafe { generated::CNC_INICODE_House_Set(value) }
}

pub fn map_binary_set(result: i32) {
    unsafe { generated::CNC_INICODE_MapBinary_Set(result) }
}

pub fn bin_length_fail_set(value: i32) {
    unsafe { generated::CNC_INICODE_BinLengthFail_Set(value) }
}

pub fn house_credits_set(index: i32, credits: i64, initial: i64) {
    unsafe { generated::CNC_INICODE_HouseCredits_Set(index, credits as i32, initial as i32) }
}

/// Field pokes for the harness: 0 CarryOverMoney, 1 CarryOverPercent,
/// 2 CarryOverCap, 3 Percent, 4 Session.Type.
pub fn scen_set(field: i32, value: i64) {
    init();
    unsafe {
        match field {
            0 => (*generated::Scen_2_get_mut()).CarryOverMoney = value as i32,
            1 => (*generated::Scen_2_get_mut()).CarryOverPercent = value as i32,
            2 => (*generated::Scen_2_get_mut()).CarryOverCap = value as i32,
            3 => (*generated::Scen_2_get_mut()).Percent = value as i32,
            4 => (*generated::Session_4_get_mut()).Type = value as i32,
            _ => {}
        }
    }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_inicode_snapshot`).
pub const SNAPSHOT_LEN: usize = 66;

fn hash_cstr(ptr: *const c_char) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    hash_bytes(bytes)
}

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

/// The numeric snapshot: recorder counters, the scenario/session
/// globals (strings hashed), the player house state, then the
/// staging-buffer hash.
pub fn snapshot_values() -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let scen = &*generated::Scen_2_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        out[0] = r.GetStringCalls as i64;
        out[1] = r.GetIntCalls as i64;
        out[2] = r.MessageBoxCalls as i64;
        out[3] = r.LastMsg1 as i64;
        out[4] = r.LastMsg2 as i64;
        for i in 0..13 {
            out[5 + i] = r.ReadINICalls[i] as i64;
        }
        out[18] = r.CallBackCalls as i64;
        out[19] = r.AssignHousesCalls as i64;
        out[20] = r.CRCCalls as i64;
        out[21] = *generated::ScenarioCRC_1_get() as i64;
        out[22] = r.FileReadCalls as i64;
        out[23] = r.FileWriteCalls as i64;
        out[24] = r.FileOpenCalls as i64;
        out[25] = r.FileCloseCalls as i64;
        out[26] = r.FileCacheCalls as i64;
        out[27] = r.SetNameCalls as i64;
        out[28] = hash_cstr(r.LastFileName.as_ptr());
        out[29] = r.FileContentLen as i64;
        out[30] = r.WrittenLen as i64;
        out[31] = hash_bytes(&r.Written[..r.WrittenLen.max(0) as usize]);
        out[32] = r.BinLengthFail as i64;
        out[33] = r.MapBinaryCalls as i64;
        out[34] = r.MapBinaryResult as i64;
        out[35] = r.AllocCalls as i64;
        out[36] = r.ThemeValue as i64;
        out[37] = r.ThemeCalls as i64;
        out[38] = r.LastThemeNameHash;
        out[39] = r.HouseValue as i64;
        out[40] = r.HouseFromNameCalls as i64;
        out[41] = r.LastHouseNameHash;
        out[42] = r.IniVersion as i64;
        out[43] = r.PlayerHouseIdx as i64;
        out[44] = r.ErrorExitCalls as i64;
        out[45] = r.LastErrorHash;
        out[46] = hash_cstr(scen.IntroMovie.as_ptr());
        out[47] = hash_cstr(scen.BriefMovie.as_ptr());
        out[48] = hash_cstr(scen.WinMovie.as_ptr());
        out[49] = hash_cstr(scen.LoseMovie.as_ptr());
        out[50] = hash_cstr(scen.ActionMovie.as_ptr());
        out[51] = hash_cstr(scen.BriefingText.as_ptr());
        out[52] = scen.TransitTheme as i64;
        out[53] = scen.PlayerHouse as i64;
        out[54] = scen.CarryOverPercent as i64;
        out[55] = scen.CarryOverMoney as i64;
        out[56] = scen.CarryOverCap as i64;
        out[57] = scen.Percent as i64;
        out[58] = scen.IsToCarryOver as i64;
        out[59] = scen.IsToInherit as i64;
        out[60] = (*generated::Session_4_get()).Type as i64;
        let pp = *generated::PlayerPtr_6_get();
        out[61] = pp.is_null() as i64;
        if !pp.is_null() {
            out[62] = (*pp).IsHuman as i64;
            out[63] = (*pp).Credits as i64;
            out[64] = (*pp).Control.InitialCredits as i64;
        }
        out[65] = hash_cstr(generated::_staging_buffer_0_get().as_ptr());
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_get_scenario_digest(digest: *mut c_char, buffer: *mut c_char) {
    get_scenario_digest(digest, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_read_scenario_ini_write_inb(
    root: *mut c_char,
    fresh: i32,
) -> i32 {
    read_scenario_ini_write_inb(root, fresh != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_record_get() -> *mut InicodeStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_file_set(content: *const c_char) {
    file_set(content)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_ini_version_set(value: u64) {
    ini_version_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_theme_set(value: i32) {
    theme_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_house_set(value: i32) {
    house_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_map_binary_set(result: i32) {
    map_binary_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_bin_length_fail_set(value: i32) {
    bin_length_fail_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_house_credits_set(index: i32, credits: i64, initial: i64) {
    house_credits_set(index, credits, initial)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_scen_set(field: i32, value: i64) {
    scen_set(field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_snapshot(out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let values = snapshot_values();
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_sizeof() -> i32 {
    std::mem::size_of::<ScenarioClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_inicode_unused(_p: *mut c_void) {}
