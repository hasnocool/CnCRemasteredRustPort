//! `REDALERT/MPLAYER.CPP` — `Select_MPlayer_Game`, `Clear_Listbox`,
//! `Clear_Vector`, `Computer_Message` (empty in the shipped build),
//! `Surrender_Dialog` and `Abort_Dialog`.
//!
//! Measured with `tools/measure_units.py --defines shipped`
//! (ENGLISH;WIN32): 417 own live lines. The closure those lines reach
//! (flattened gadget hierarchy, graphic buffers, list/vector classes,
//! session/IPX state and the window layer) is carried by
//! `cpp/extracted/mplayer/mplayerstub.h`/`.cpp` — recorders over a
//! scripted key queue — translated with the unit so both halves of the
//! differential harness run the same closure. The TEN/MPATH option
//! readers and the `#ifdef NEVER` message garbling are compiled out of
//! the shipped build and contribute nothing here.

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

use std::ffi::{c_char, c_void};

pub use generated::GameEnum_GAME_GLYPHX_MULTIPLAYER as GAME_GLYPHX_MULTIPLAYER;
pub use generated::GameEnum_GAME_INTERNET as GAME_INTERNET;
pub use generated::GameEnum_GAME_IPX as GAME_IPX;
pub use generated::GameEnum_GAME_MODEM as GAME_MODEM;
pub use generated::GameEnum_GAME_MPATH as GAME_MPATH;
pub use generated::GameEnum_GAME_NORMAL as GAME_NORMAL;
pub use generated::GameEnum_GAME_NULL_MODEM as GAME_NULL_MODEM;
pub use generated::GameEnum_GAME_SKIRMISH as GAME_SKIRMISH;
pub use generated::GameEnum_GAME_TEN as GAME_TEN;

/// `KN_*` codes (`KEY.H`): `VK_*` values and `WWKEY_BTN_BIT`.
pub const KN_ESC: i32 = 0x1B;
pub const KN_RETURN: i32 = 0x0D;
pub const KN_LEFT: i32 = 0x25;
pub const KN_UP: i32 = 0x26;
pub const KN_RIGHT: i32 = 0x27;
pub const KN_DOWN: i32 = 0x28;
pub const KN_BUTTON: i32 = 0x8000;

/// Shipped `#define` text/flag ids (`CONQUER.H`, `DEFINES.H`), spelled
/// as literals by the translation.
pub const TXT_NONE: i32 = 0;
pub const TXT_CANCEL: i32 = 19;
pub const TXT_OK: i32 = 23;
pub const TXT_YES: i32 = 13;
pub const TXT_NO: i32 = 14;
pub const TXT_CONFIRM_EXIT: i32 = 159;
pub const TXT_SELECT_MPLAYER_GAME: i32 = 186;
pub const TXT_MODEM_SERIAL: i32 = 187;
pub const TXT_NETWORK: i32 = 188;
pub const TXT_SKIRMISH: i32 = 482;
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
        *SeenBuff_3_get_mut() = std::mem::zeroed();
        *HidPage_4_get_mut() = std::mem::zeroed();
        *CCPalette_5_get_mut() = std::mem::zeroed();
        Stub_Reset_20();
        *Session_9_get_mut() = std::mem::zeroed();
        *Ipx_10_get_mut() = std::mem::zeroed();
        *Map_7_get_mut() = std::mem::zeroed();
        *AllSurfaces_8_get_mut() = std::mem::zeroed();
        let keyboard: KeyboardClass = std::mem::zeroed();
        *Keyboard_6_get_mut() = Box::leak(Box::new(keyboard));
    }
}

/// A copy of the closure recorder.
pub fn stub_record() -> MplayerStubRecord {
    unsafe { std::ptr::read(StubRecord_1_get()) }
}

pub fn push_key(key: i32) {
    unsafe { Stub_PushKey_21(key) }
}

pub fn push_keys(keys: &[i32]) {
    for &k in keys {
        push_key(k);
    }
}

pub fn clear_keys() {
    unsafe { Stub_ClearKeys_22() }
}

pub fn set_main_loop_results(results: &[bool]) {
    let ints: Vec<i32> = results.iter().map(|&b| b as i32).collect();
    unsafe { Stub_SetMainLoopResults_23(ints.as_ptr(), ints.len() as i32) }
}

pub fn set_serial_result(value: GameEnum) {
    unsafe { *StubSerialResult_17_get_mut() = value as i32 }
}

pub fn set_ipx_active(value: bool) {
    unsafe { (*Ipx_10_get_mut()).Active = value as i32 }
}

pub fn set_session_type(value: GameEnum) {
    unsafe { (*Session_9_get_mut()).Type = value }
}

pub fn set_surfaces_restored(value: bool) {
    unsafe { (*AllSurfaces_8_get_mut()).SurfacesRestored = value as i32 }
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
        v.push((*Session_9_get()).Type as i64);
        v.push((*Ipx_10_get()).Active as i64);
        v.push((*AllSurfaces_8_get()).SurfacesRestored as i64);
        v.push((*VisiblePage_2_get()).Width as i64);
        v.push((*VisiblePage_2_get()).Height as i64);
        v.push(*StubSerialResult_17_get() as i64);
        v.push(*StubColorScheme_18_get() as i64);
        v.push(*StubKeyIndex_13_get() as i64);
        v.push(*StubKeyCount_12_get() as i64);
        v.push(*StubMainLoopResultIndex_16_get() as i64);
        v.push((*Map_7_get()).FlagRedrawCalls as i64);
        v.push((*Map_7_get()).RenderCalls as i64);
        v.push((*HidPage_4_get()).ClearCalls as i64);
        v.push((*CCPalette_5_get()).SetCalls as i64);
        v.push((*VisiblePage_2_get()).BlitCalls as i64);
        v.push((*SeenBuff_3_get()).BlitCalls as i64);
        let keyboard = *Keyboard_6_get();
        v.push(if keyboard.is_null() {
            -1
        } else {
            (*keyboard).ClearCalls as i64
        });
    }
    v
}

/// `Select_MPlayer_Game` (`MPLAYER.CPP:65-439`).
pub fn select_mplayer_game() -> GameEnum {
    unsafe { Select_MPlayer_Game_39() }
}

/// `Clear_Listbox` (`MPLAYER.CPP:460-474`).
pub fn clear_listbox(list: *mut ListClass) {
    unsafe { Clear_Listbox_41(list) }
}

/// `Clear_Vector` (`MPLAYER.CPP:492-504`).
pub fn clear_vector(vector: *mut DynamicVectorClass_NodeNameType_ptr_) {
    unsafe { Clear_Vector_42(vector) }
}

/// `Computer_Message` (`MPLAYER.CPP:522-575`): the shipped body is
/// inside `#ifdef NEVER`, so this is a no-op.
pub fn computer_message() {
    unsafe { Computer_Message_43() }
}

/// `Surrender_Dialog` (`MPLAYER.CPP:692-873`).
pub fn surrender_dialog(text: i32) -> i32 {
    unsafe { Surrender_Dialog_44(text) }
}

/// `Abort_Dialog` (`MPLAYER.CPP:891-1064`).
pub fn abort_dialog() -> i32 {
    unsafe { Abort_Dialog_47() }
}

/// A fresh empty list box for `Clear_Listbox`.
pub fn list_new() -> *mut ListClass {
    Box::into_raw(Box::new(ListClass::default()))
}

/// Append a malloc-owned copy of `text` (the shipped `delete []`
/// releases it through the C heap).
pub fn list_add(list: *mut ListClass, text: &str) {
    unsafe {
        if list.is_null() || (*list).ItemCount >= 64 {
            return;
        }
        let p = libcshim::cnc_malloc(text.len() + 1) as *mut c_char;
        std::ptr::copy_nonoverlapping(text.as_ptr(), p as *mut u8, text.len());
        *p.add(text.len()) = 0;
        (*list).Items[(*list).ItemCount as usize] = p as *mut c_void;
        (*list).ItemCount += 1;
    }
}

pub fn list_count(list: *const ListClass) -> i32 {
    unsafe {
        if list.is_null() {
            0
        } else {
            (*list).ItemCount
        }
    }
}

pub fn list_free(list: *mut ListClass) {
    unsafe {
        if !list.is_null() {
            drop(Box::from_raw(list));
        }
    }
}

/// A fresh empty node-name vector for `Clear_Vector`.
pub fn vector_new() -> *mut DynamicVectorClass_NodeNameType_ptr_ {
    Box::into_raw(Box::new(DynamicVectorClass_NodeNameType_ptr_::default()))
}

pub fn vector_add(vector: *mut DynamicVectorClass_NodeNameType_ptr_, name: &str) {
    unsafe {
        if vector.is_null() || (*vector).ItemCount >= 64 {
            return;
        }
        let c = std::ffi::CString::new(name.split('\0').next().unwrap_or("")).unwrap();
        let node = Stub_NewNodeName_26(c.as_ptr());
        (*vector).Items[(*vector).ItemCount as usize] = node;
        (*vector).ItemCount += 1;
    }
}

pub fn vector_count(vector: *const DynamicVectorClass_NodeNameType_ptr_) -> i32 {
    unsafe {
        if vector.is_null() {
            0
        } else {
            (*vector).ItemCount
        }
    }
}

pub fn vector_free(vector: *mut DynamicVectorClass_NodeNameType_ptr_) {
    unsafe {
        if !vector.is_null() {
            drop(Box::from_raw(vector));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_reset() {
    stub_reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_snapshot(out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let values = snapshot_values();
    let n = (values.len() as i32).min(len);
    for i in 0..n {
        *out.add(i as usize) = values[i as usize];
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_push_key(key: i32) {
    push_key(key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_clear_keys() {
    clear_keys();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_set_main_loop_results(results: *const i32, count: i32) {
    unsafe {
        let slice = if results.is_null() || count <= 0 {
            &[][..]
        } else {
            std::slice::from_raw_parts(results, count as usize)
        };
        let bools: Vec<bool> = slice.iter().map(|&v| v != 0).collect();
        set_main_loop_results(&bools);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_set_serial_result(value: i32) {
    set_serial_result(value as GameEnum);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_set_ipx_active(value: i32) {
    set_ipx_active(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_set_session_type(value: i32) {
    set_session_type(value as GameEnum);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_set_surfaces_restored(value: i32) {
    set_surfaces_restored(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_set_visible_page(width: i32, height: i32) {
    set_visible_page(width, height);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_select_game() -> i32 {
    select_mplayer_game() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_surrender_dialog(text: i32) -> i32 {
    surrender_dialog(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_abort_dialog() -> i32 {
    abort_dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_computer_message() {
    computer_message();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_list_new() -> *mut c_void {
    list_new() as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_list_add(list: *mut c_void, text: *const c_char) {
    if list.is_null() || text.is_null() {
        return;
    }
    let s = std::ffi::CStr::from_ptr(text).to_string_lossy();
    list_add(list as *mut ListClass, &s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_list_count(list: *const c_void) -> i32 {
    list_count(list as *const ListClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_list_free(list: *mut c_void) {
    list_free(list as *mut ListClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_clear_listbox(list: *mut c_void) {
    clear_listbox(list as *mut ListClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_vector_new() -> *mut c_void {
    vector_new() as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_vector_add(vector: *mut c_void, name: *const c_char) {
    if vector.is_null() || name.is_null() {
        return;
    }
    let s = std::ffi::CStr::from_ptr(name).to_string_lossy();
    vector_add(vector as *mut DynamicVectorClass_NodeNameType_ptr_, &s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_vector_count(vector: *const c_void) -> i32 {
    vector_count(vector as *const DynamicVectorClass_NodeNameType_ptr_)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_vector_free(vector: *mut c_void) {
    vector_free(vector as *mut DynamicVectorClass_NodeNameType_ptr_);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mplayer_clear_vector(vector: *mut c_void) {
    clear_vector(vector as *mut DynamicVectorClass_NodeNameType_ptr_);
}
