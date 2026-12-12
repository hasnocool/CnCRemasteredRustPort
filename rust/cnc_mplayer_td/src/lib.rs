//! `TIBERIANDAWN/MPLAYER.CPP` — `Select_MPlayer_Game` (returns
//! `GAME_NORMAL` immediately; the dialog body is `#if (0)`),
//! `Read/Write_MultiPlayer_Settings` (empty, `#if (0)` bodies),
//! `Read/Free_Scenario_Descriptions`, `Computer_Message`,
//! `Garble_Message` and `Surrender_Dialog`.
//!
//! Measured with `tools/measure_units.py --defines shipped`
//! (ENGLISH;WIN32): 221 own live lines. The closure (flattened gadget
//! hierarchy, graphic buffers, CCFileClass INI store, houses/messages
//! state and the window layer) is carried by
//! `cpp/extracted/mplayer_td/mplayerstub.h`/`.cpp` — recorders over a
//! scripted key queue and seeded in-memory files — translated with the
//! unit so both halves of the differential harness run the same closure.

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
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{c_char, CString};

pub use generated::GameEnum_GAME_GLYPHX_MULTIPLAYER as GAME_GLYPHX_MULTIPLAYER;
pub use generated::GameEnum_GAME_INTERNET as GAME_INTERNET;
pub use generated::GameEnum_GAME_IPX as GAME_IPX;
pub use generated::GameEnum_GAME_MODEM as GAME_MODEM;
pub use generated::GameEnum_GAME_NORMAL as GAME_NORMAL;
pub use generated::GameEnum_GAME_NULL_MODEM as GAME_NULL_MODEM;

/// `KN_*` codes (`KEY.H`): `VK_*` values and `WWKEY_BTN_BIT`.
pub const KN_ESC: i32 = 0x101B;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_LEFT: i32 = 0x1025;
pub const KN_UP: i32 = 0x1026;
pub const KN_RIGHT: i32 = 0x1027;
pub const KN_DOWN: i32 = 0x1028;
pub const KN_BUTTON: i32 = 0x8000;

/// Shipped `#define` text/flag ids (`CONQUER.H`, `DEFINES.H`), spelled
/// as literals by the translation.
pub const TXT_NONE: i32 = 0;
pub const TXT_CANCEL: i32 = 27;
pub const TXT_OK: i32 = 37;
pub const TXT_SELECT_MPLAYER_GAME: i32 = 250;
pub const TXT_MODEM_SERIAL: i32 = 251;
pub const TXT_NETWORK: i32 = 252;
pub const TXT_FROM_COMPUTER: i32 = 613;
pub const TXT_COMP_MSG1: i32 = 614;
pub const TXT_SURRENDER: i32 = 659;
pub const TPF_BUTTON: i32 = 0x0116;
pub const TPF_TEXT: i32 = 0x0016;

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn fixed_bytes<const N: usize>(buf: &[c_char; N]) -> Vec<u8> {
    let mut out = Vec::new();
    for &c in buf.iter() {
        if c == 0 {
            break;
        }
        out.push(c as u8);
    }
    out
}

/// Reset the closure recorders, scripted queues and game globals.
pub fn stub_reset() {
    unsafe {
        *VisiblePage_2_get_mut() = std::mem::zeroed();
        *SeenBuff_4_get_mut() = std::mem::zeroed();
        *HidPage_5_get_mut() = std::mem::zeroed();
        *HiddenPage_3_get_mut() = std::mem::zeroed();
        *CCPalette_6_get_mut() = std::mem::zeroed();
        Stub_Reset_35();
        *Session_10_get_mut() = std::mem::zeroed();
        *Ipx_11_get_mut() = std::mem::zeroed();
        *Map_8_get_mut() = std::mem::zeroed();
        *AllSurfaces_9_get_mut() = std::mem::zeroed();
        let keyboard: KeyboardClass = std::mem::zeroed();
        *Keyboard_7_get_mut() = Box::leak(Box::new(keyboard));
    }
}

/// A copy of the closure recorder.
pub fn stub_record() -> MplayerStubRecord {
    unsafe { std::ptr::read(StubRecord_1_get()) }
}

pub fn push_key(key: i32) {
    unsafe { Stub_PushKey_36(key) }
}

pub fn push_keys(keys: &[i32]) {
    for &k in keys {
        push_key(k);
    }
}

pub fn clear_keys() {
    unsafe { Stub_ClearKeys_37() }
}

pub fn set_main_loop_results(results: &[bool]) {
    let ints: Vec<i32> = results.iter().map(|&b| b as i32).collect();
    unsafe { Stub_SetMainLoopResults_38(ints.as_ptr(), ints.len() as i32) }
}

pub fn set_serial_result(value: GameEnum) {
    unsafe { *StubSerialResult_18_get_mut() = value as i32 }
}

pub fn set_ipx_active(value: bool) {
    unsafe { (*Ipx_11_get_mut()).Active = value as i32 }
}

pub fn set_session_type(value: GameEnum) {
    unsafe { (*Session_10_get_mut()).Type = value }
}

pub fn set_surfaces_restored(value: bool) {
    unsafe { (*AllSurfaces_9_get_mut()).SurfacesRestored = value as i32 }
}

pub fn set_visible_page(width: i32, height: i32) {
    unsafe {
        (*VisiblePage_2_get_mut()).Width = width;
        (*VisiblePage_2_get_mut()).Height = height;
    }
}

/// The full observable snapshot (see `cpp/harness/mplayer_diff.cpp`).
pub fn snapshot_values() -> Vec<i64> {
    let mut v: Vec<i64> = Vec::new();
    unsafe {
        let r = &*StubRecord_1_get();
        let ints = [
            r.SetLogicPageCalls,
            r.HideMouseCalls,
            r.ShowMouseCalls,
            r.CallBackCalls,
            r.MainLoopCalls,
            r.LoadTitleCalls,
            r.DialogBoxCalls,
            r.DrawCaptionCalls,
            r.FancyTextIntCalls,
            r.FancyTextStrCalls,
            r.TextStringCalls,
            r.SerialDialogCalls,
            r.TurnOnCalls,
            r.TurnOffCalls,
            r.AddTailCalls,
            r.FlagListRedrawCalls,
            r.FlagRedrawCalls,
            r.DrawMeCalls,
            r.InputCalls,
            r.KeyboardClearCalls,
            r.PaletteSetCalls,
            r.ButtonCtorCalls,
            r.LastDialogX,
            r.LastDialogY,
            r.LastDialogW,
            r.LastDialogH,
            r.LastCaptionText,
            r.LastCaptionX,
            r.LastCaptionY,
            r.LastCaptionW,
            r.LastFancyTextId,
            r.LastFancyX,
            r.LastFancyY,
            r.LastFancyFlags,
            r.LastTurnOnId,
            r.LastTurnOffId,
            r.LastDrawMeId,
            r.LastDrawMeForced,
            r.LastButtonId,
            r.LastButtonText,
            r.LastButtonX,
            r.LastButtonY,
            r.LastButtonW,
            r.LastButtonH,
            r.LastAddTailThisId,
            r.LastAddTailObjectId,
            r.LastTextStringId,
        ];
        for x in ints {
            v.push(x as i64);
        }
        v.push(hash_bytes(&fixed_bytes(&r.LastFancyText)));
        v.push((*Session_10_get()).Type as i64);
        v.push((*Ipx_11_get()).Active as i64);
        v.push((*AllSurfaces_9_get()).SurfacesRestored as i64);
        v.push((*VisiblePage_2_get()).Width as i64);
        v.push((*VisiblePage_2_get()).Height as i64);
        v.push(*StubSerialResult_18_get() as i64);
        v.push(*StubColorScheme_19_get() as i64);
        v.push(*StubKeyIndex_14_get() as i64);
        v.push(*StubKeyCount_13_get() as i64);
        v.push(*StubMainLoopResultIndex_17_get() as i64);
        v.push((*Map_8_get()).FlagRedrawCalls as i64);
        v.push((*Map_8_get()).RenderCalls as i64);
        v.push((*HidPage_5_get()).ClearCalls as i64);
        v.push((*CCPalette_6_get()).SetCalls as i64);
        v.push((*VisiblePage_2_get()).BlitCalls as i64);
        v.push((*SeenBuff_4_get()).BlitCalls as i64);
        let keyboard = *Keyboard_7_get();
        v.push(if keyboard.is_null() {
            -1
        } else {
            (*keyboard).ClearCalls as i64
        });
        v.push(r.SetScenarioNameCalls as i64);
        v.push(r.LastScenarioNum as i64);
        v.push(r.AddMessageCalls as i64);
        v.push(r.LastMessageColor as i64);
        v.push(r.LastMessageFlags as i64);
        v.push(r.LastMessageDuration as i64);
        v.push(hash_bytes(&fixed_bytes(&r.LastMessageText)));
        v.push(r.IRandomCalls as i64);
        v.push(r.SimIRandomCalls as i64);
        v.push(r.FileReadCalls as i64);
        v.push(r.FileAvailableCalls as i64);
        v.push((*HiddenPage_3_get()).ClearCalls as i64);
        v.push((*MPlayerScenarios_26_get()).ItemCount as i64);
        v.push((*MPlayerFilenum_27_get()).ItemCount as i64);
        v.push(*MPlayerMax_22_get() as i64);
        v.push(hash_bytes(&fixed_bytes(&*LastMessage_24_get())));
    }
    v
}

/// `Select_MPlayer_Game` (`MPLAYER.CPP:68-473`): the shipped body
/// returns `GAME_NORMAL` immediately (dialog is `#if (0)`).
pub fn select_mplayer_game() -> GameEnum {
    unsafe { Select_MPlayer_Game_67() }
}

/// `Read_MultiPlayer_Settings` (`MPLAYER.CPP:491-835`): `#if (0)` body.
pub fn read_multiplayer_settings() {
    unsafe { Read_MultiPlayer_Settings_68() }
}

/// `Write_MultiPlayer_Settings` (`MPLAYER.CPP:853-957`): `#if (0)` body.
pub fn write_multiplayer_settings() {
    unsafe { Write_MultiPlayer_Settings_69() }
}

/// `Read_Scenario_Descriptions` (`MPLAYER.CPP:975-1032`).
pub fn read_scenario_descriptions() {
    unsafe { Read_Scenario_Descriptions_70() }
}

/// `Free_Scenario_Descriptions` (`MPLAYER.CPP:1050-1078`).
pub fn free_scenario_descriptions() {
    unsafe { Free_Scenario_Descriptions_72() }
}

/// `Computer_Message` (`MPLAYER.CPP:1096-1147`).
pub fn computer_message() {
    unsafe { Computer_Message_73() }
}

/// `Surrender_Dialog` (`MPLAYER.CPP:1250-1417`).
pub fn surrender_dialog() -> i32 {
    unsafe { Surrender_Dialog_77() }
}

pub fn set_house(index: i32, human: bool, defeated: bool, remap: i32) {
    unsafe {
        let h = HouseClass::As_Pointer(index as HousesType);
        (*h).IsHuman = human as u32;
        (*h).IsDefeated = defeated as u32;
        (*h).RemapColor = remap;
    }
}

pub fn set_mplayer_max(value: i32) {
    unsafe {
        *MPlayerMax_22_get_mut() = value;
    }
}

pub fn set_last_message(text: &str) {
    unsafe {
        let buf = LastMessage_24_get_mut();
        for i in 0..buf.len() {
            buf[i] = 0;
        }
        for (i, b) in text.bytes().enumerate() {
            if i < buf.len() - 1 {
                buf[i] = b as c_char;
            }
        }
    }
}

pub fn set_random(value: u64) {
    unsafe { CNC_MPlayer_Random_Set_64(value as u32) }
}

pub fn file_put(name: &str, data: &[u8]) {
    let n = CString::new(name.split('\0').next().unwrap_or("")).unwrap();
    unsafe { CNC_File_Put_57(n.as_ptr(), data.as_ptr(), data.len() as i32) }
}

pub fn file_clear() {
    unsafe { CNC_File_ClearAll_59() }
}

pub fn file_exists(name: &str) -> bool {
    let n = CString::new(name.split('\0').next().unwrap_or("")).unwrap();
    unsafe { CNC_File_Exists_60(n.as_ptr()) != 0 }
}

pub fn scenarios_count() -> i32 {
    unsafe { (*MPlayerScenarios_26_get()).ItemCount }
}

pub fn filenum_count() -> i32 {
    unsafe { (*MPlayerFilenum_27_get()).ItemCount }
}

pub fn description_at(index: i32) -> String {
    unsafe {
        let d = MPlayerDescriptions_25_get();
        let row = &d[index as usize];
        let bytes = fixed_bytes(row);
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_reset() {
    stub_reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_snapshot(out: *mut i64, len: i32) -> i32 {
    let values = snapshot_values();
    let count = values.len().min(len.max(0) as usize);
    for i in 0..count {
        *out.add(i) = values[i];
    }
    values.len() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_push_key(key: i32) {
    push_key(key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_clear_keys() {
    clear_keys();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_main_loop_results(results: *const i32, count: i32) {
    let mut bools = Vec::new();
    for i in 0..count.max(0) {
        bools.push(*results.add(i as usize) != 0);
    }
    set_main_loop_results(&bools);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_serial_result(value: i32) {
    set_serial_result(value as GameEnum);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_ipx_active(value: i32) {
    set_ipx_active(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_session_type(value: i32) {
    set_session_type(value as GameEnum);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_surfaces_restored(value: i32) {
    set_surfaces_restored(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_visible_page(width: i32, height: i32) {
    set_visible_page(width, height);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_select_game() -> i32 {
    select_mplayer_game() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_read_settings() {
    read_multiplayer_settings();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_write_settings() {
    write_multiplayer_settings();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_read_scenarios() {
    read_scenario_descriptions();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_free_scenarios() {
    free_scenario_descriptions();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_surrender_dialog() -> i32 {
    surrender_dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_computer_message() {
    computer_message();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_house(
    index: i32,
    human: i32,
    defeated: i32,
    remap: i32,
) {
    set_house(index, human != 0, defeated != 0, remap);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_mplayer_max(value: i32) {
    set_mplayer_max(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_last_message(text: *const c_char) {
    let s = unsafe { std::ffi::CStr::from_ptr(text).to_str().unwrap_or("") };
    set_last_message(s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_random(value: u64) {
    set_random(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_file_put(name: *const c_char, data: *const u8, len: i64) {
    let n = unsafe { std::ffi::CStr::from_ptr(name).to_str().unwrap_or("") };
    let bytes = unsafe { std::slice::from_raw_parts(data, len.max(0) as usize) };
    file_put(n, bytes);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_file_clear() {
    file_clear();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_file_exists(name: *const c_char) -> i32 {
    let n = unsafe { std::ffi::CStr::from_ptr(name).to_str().unwrap_or("") };
    file_exists(n) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_scenarios_count() -> i32 {
    scenarios_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_filenum_count() -> i32 {
    filenum_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_description_at(index: i32) -> *const c_char {
    unsafe { MPlayerDescriptions_25_get()[index as usize].as_ptr() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_td_set_seen_page(width: i32, height: i32) {
    (*SeenBuff_4_get_mut()).Width = width;
    (*SeenBuff_4_get_mut()).Height = height;
}
