//! `TIBERIANDAWN/STARTUP.CPP` — `DllMain`, `DLL_Startup`, `Prog_End`,
//! `Print_Error_End_Exit`/`Print_Error_Exit`, `Delete_Swap_Files` and
//! `Read_Setup_Options`.
//!
//! Measured with `tools/measure_units.py --defines shipped`
//! (WIN32): 322 own live lines. The closure those lines reach
//! (file class, keyboard, timer, mouse, graphic buffers, IPX address,
//! palette and the Win32 entry calls) is carried by
//! `cpp/extracted/startup_td/startupstub.h`/`.cpp` — recorders over
//! scripted inputs — translated with the unit so both halves of the
//! differential harness run the same closure.
//!
//! `Prog_End` with `fatal=true` dereferences null (`*((int*)0) = 0`) by
//! design, which makes `Print_Error_End_Exit` uncallable in-process;
//! the harness pins the `RunningAsDLL` early-return path of
//! `Print_Error_Exit` instead.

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

/// Shipped `#define` values the translation spells as literals
/// (`DEFINES.H`, Win32 entry reasons).
pub const INIT_FREE_DISK_SPACE: i64 = 1024 * 4096;
pub const DLL_PROCESS_DETACH: u32 = 0;
pub const DLL_PROCESS_ATTACH: u32 = 1;
pub const DLL_THREAD_ATTACH: u32 = 2;
pub const DLL_THREAD_DETACH: u32 = 3;
pub const MB_OK: i32 = 0x0000;
pub const MB_ICONSTOP: i32 = 0x0010;
pub const MB_ICONEXCLAMATION: i32 = 0x0030;
pub const GBC_VIDEOMEM: i32 = GBCEnum_GBC_VIDEOMEM as i32;
pub const GBC_VISIBLE: i32 = GBCEnum_GBC_VISIBLE as i32;
pub use generated::GameEnum_GAME_GLYPHX_MULTIPLAYER as GAME_GLYPHX_MULTIPLAYER;
pub use generated::GameEnum_GAME_INTERNET as GAME_INTERNET;
pub use generated::GameEnum_GAME_IPX as GAME_IPX;
pub use generated::GameEnum_GAME_MODEM as GAME_MODEM;
pub use generated::GameEnum_GAME_NORMAL as GAME_NORMAL;
pub use generated::GameEnum_GAME_NULL_MODEM as GAME_NULL_MODEM;

use std::ffi::{c_char, c_void};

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

/// Which of the two shipped error exits `Memory_Error_Exit` names:
/// 0 = null, 1 = `Print_Error_End_Exit`, 2 = `Print_Error_Exit`.
pub fn memory_error_exit_kind() -> i32 {
    unsafe {
        match *Memory_Error_Exit_35_get() {
            None => 0,
            Some(f) if f as usize == Print_Error_End_Exit_109 as *const () as usize => 1,
            Some(f) if f as usize == Print_Error_Exit_110 as *const () as usize => 2,
            Some(_) => 3,
        }
    }
}

/// The full observable snapshot (see `cpp/harness/startup_td_diff.cpp`
/// for the mirror-image reader).
pub fn snapshot_values() -> Vec<i64> {
    let mut v: Vec<i64> = Vec::new();
    unsafe {
        let r = &*StubRecord_2_get();
        let ints = [
            r.RamFreeCalls,
            r.ParseCalls,
            r.DiskCalls,
            r.ConfigReadCalls,
            r.CreateWindowCalls,
            r.AudioInitCalls,
            r.VideoModeCalls,
            r.MainGameCalls,
            r.SoundEndCalls,
            r.FreeHeapsCalls,
            r.DLLShutdownCalls,
            r.MFCDFreeAllCalls,
            r.GlyphXPrintCalls,
            r.MessageBoxCalls,
            r.PostMessageCalls,
            r.GetModuleFileNameCalls,
            r.CheckWChatCalls,
            r.CompressedShapesCalls,
            r.KeyboardNews,
            r.TimerNews,
            r.MouseNews,
            r.KeyboardChecks,
            r.KeyboardGets,
            r.IniLoads,
            r.IniSaves,
            r.IniPutBools,
            r.OptionsAdjustCalls,
            r.ClearCalls,
            r.SeenAttachCalls,
            r.SetSocketCalls,
            r.LastVideoWidth,
            r.LastVideoHeight,
            r.LastCreateWidth,
            r.LastCreateHeight,
            r.LastMessageBoxType,
            r.LastPostMessage,
            r.MainGameArgc,
        ];
        for x in ints {
            v.push(x as i64);
        }
        v.push(hash_bytes(&fixed_bytes(&r.LastGlyphX)));
        v.push(hash_bytes(&fixed_bytes(&r.MainGameArgv0)));
        v.push(hash_bytes(&fixed_bytes(&r.ExePathCopy)));
        v.push(hash_bytes(&fixed_bytes(&r.LastPutBoolSection)));
        v.push(hash_bytes(&fixed_bytes(&r.LastPutBoolEntry)));
        v.push(r.LastPutBoolValue as i64);
        let ints2 = [
            r.LoadAllocCalls,
            r.ProfileGetCalls,
            r.ProfileIntCalls,
            r.ProfileWriteCalls,
            r.RawSizeCalls,
            r.RawReadCalls,
            r.RawReadLastLen,
            r.RawWriteCalls,
            r.RawWriteLastLen,
        ];
        for x in ints2 {
            v.push(x as i64);
        }
        v.push(hash_bytes(&fixed_bytes(&r.RawWriteLastText)));
        let ints3 = [
            r.FindWindowCalls,
            r.SetForegroundCalls,
            r.ShowWindowCalls,
            r.MMXDetectCalls,
            r.InitMMXCalls,
            r.MixFreeAllCalls,
            r.UninitGameCalls,
            r.GetKeyCalls,
            r.KeyboardCheckCalls,
            r.KeyboardClearCalls,
            r.ConfigStructCalls,
        ];
        for x in ints3 {
            v.push(x as i64);
        }
        v.push(hash_bytes(&fixed_bytes(&r.LastFindWindowClass)));
        v.push(hash_bytes(&fixed_bytes(&r.LastFindWindowName)));
        v.push(r.QuitAfter as i64);
        v.push(*StubRamFreeValue_41_get() as i64);
        v.push(*StubParseResult_42_get() as i64);
        v.push(*StubDiskFreeValue_43_get() as i64);
        v.push(*StubConfigAvailable_1_get() as i64);
        v.push(*StubAudioResult_44_get() as i64);
        v.push(*StubDDEGameInfo_45_get() as i64);
        v.push(*StubVideoResultCount_47_get() as i64);
        v.push(*StubVideoResultIndex_48_get() as i64);
        v.push(*StubMessageBoxResult_54_get() as i64);
        v.push(*StubFindWindowResult_51_get() as i64);
        v.push(*StubMMXResult_50_get() as i64);
        v.push(*ScreenWidth_21_get() as i64);
        v.push(*ScreenHeight_22_get() as i64);
        v.push(*ReadyToQuit_24_get() as i64);
        v.push(*RunningAsDLL_25_get() as i64);
        v.push(*SpawnedFromWChat_27_get() as i64);
        v.push(*SoundOn_28_get() as i64);
        v.push(*MouseInstalled_29_get() as i64);
        v.push(*BreakoutAllowed_30_get() as i64);
        v.push(*SlowPalette_31_get() as i64);
        v.push(*AllowHardwareBlitFills_32_get() as i64);
        v.push(*VideoBackBufferAllowed_103_get() as i64);
        v.push(*ProgEndCalled_104_get() as i64);
        v.push(*IsV107_20_get() as i64);
        v.push(*IsBridge_4_get() as i64);
        v.push(*MMXAvailable_19_get() as i64);
        v.push(*GameToPlay_40_get() as i64);
        let bridge = &*BridgeNet_5_get();
        for &b in bridge.NetworkNumber.iter() {
            v.push(b as i64);
        }
        for &b in bridge.NodeAddress.iter() {
            v.push(b as i64);
        }
        v.push(Special_6_get().IsFromInstall as i64);
        v.push(Options_7_get().GameSpeed as i64);
        v.push(Options_7_get().AdjustCalls as i64);
        v.push(Ipx_8_get().Socket as i64);
        v.push(Ipx_8_get().Active as i64);
        v.push(Ipx_8_get().SetSocketCalls as i64);
        for row in *WindowList_33_get() {
            v.push(row[0] as i64);
            v.push(row[1] as i64);
        }
        v.push((*Memory_Error_34_get()).is_some() as i64);
        v.push(memory_error_exit_kind() as i64);
        v.push((*ProgramInstance_105_get()).is_null() as i64);
        v.push((*WindowsTimer_11_get()).is_null() as i64);
        v.push((*WWMouse_10_get()).is_null() as i64);
        v.push(0); // Kbd is a value object in TD; slot kept for layout
        v.push((*Palette_18_get()).is_null() as i64);
        for page in [
            &*VisiblePage_12_get(),
            &*HiddenPage_13_get(),
            &*SeenBuff_14_get(),
            &*HidPage_15_get(),
            &*ModeXBuff_16_get(),
        ] {
            v.push(page.Width as i64);
            v.push(page.Height as i64);
            v.push(page.Flags as i64);
            v.push(page.InitCalls as i64);
            v.push(page.AttachCalls as i64);
            v.push(page.ClearCalls as i64);
            v.push(page.BlitCalls as i64);
        }
    }
    v
}

/// Reset every game global the unit touches to its zero state
/// (object pointers dropped to null without running destructors).
pub fn reset_globals() {
    unsafe {
        *BridgeNet_5_get_mut() = std::mem::zeroed();
        *Special_6_get_mut() = std::mem::zeroed();
        *Options_7_get_mut() = std::mem::zeroed();
        *Ipx_8_get_mut() = std::mem::zeroed();
        *WindowList_33_get_mut() = std::mem::zeroed();
        *NewConfig_3_get_mut() = std::mem::zeroed();
        *Memory_Error_34_get_mut() = None;
        *Memory_Error_Exit_35_get_mut() = None;
        *WindowsTimer_11_get_mut() = std::ptr::null_mut();
        *WWMouse_10_get_mut() = std::ptr::null_mut();
        *Kbd_9_get_mut() = std::mem::zeroed();
        *ProgramInstance_105_get_mut() = std::ptr::null_mut();
        *Palette_18_get_mut() = std::ptr::null_mut();
        *ProgEndCalled_104_get_mut() = false;
        *VideoBackBufferAllowed_103_get_mut() = true;
        *ScreenWidth_21_get_mut() = 0;
        *ScreenHeight_22_get_mut() = 0;
        *ReadyToQuit_24_get_mut() = false;
        *RunningAsDLL_25_get_mut() = false;
        *SpawnedFromWChat_27_get_mut() = false;
        *CC95AlreadyRunning_26_get_mut() = 0;
        *SoundOn_28_get_mut() = false;
        *MouseInstalled_29_get_mut() = 0;
        *BreakoutAllowed_30_get_mut() = false;
        *SlowPalette_31_get_mut() = false;
        *AllowHardwareBlitFills_32_get_mut() = false;
        *IsV107_20_get_mut() = false;
        *IsBridge_4_get_mut() = 0;
        *MMXAvailable_19_get_mut() = false;
        *GameToPlay_40_get_mut() = GAME_NORMAL;
        *MainWindow_23_get_mut() = std::ptr::null_mut();
        for page in [
            VisiblePage_12_get_mut(),
            HiddenPage_13_get_mut(),
            SeenBuff_14_get_mut(),
            HidPage_15_get_mut(),
            ModeXBuff_16_get_mut(),
        ] {
            *page = std::mem::zeroed();
        }
    }
}

/// Reset the closure recorders and scripted inputs to their defaults.
pub fn stub_reset() {
    unsafe { Stub_Reset_56() }
}

/// A copy of the closure recorder.
pub fn stub_record() -> StartupStubRecord {
    unsafe { std::ptr::read(StubRecord_2_get()) }
}

pub fn set_ram_free(value: i32) {
    unsafe { *StubRamFreeValue_41_get_mut() = value }
}

pub fn set_parse_result(value: bool) {
    unsafe { *StubParseResult_42_get_mut() = value }
}

pub fn set_disk_free(value: i32) {
    unsafe { *StubDiskFreeValue_43_get_mut() = value }
}

pub fn set_config_available(value: bool) {
    unsafe { *StubConfigAvailable_1_get_mut() = value }
}

pub fn set_audio_result(value: bool) {
    unsafe { *StubAudioResult_44_get_mut() = value }
}

pub fn set_dde_game_info(value: bool) {
    unsafe { *StubDDEGameInfo_45_get_mut() = value }
}

pub fn set_video_results(results: &[bool]) {
    let ints: Vec<i32> = results.iter().map(|&b| b as i32).collect();
    unsafe {
        Stub_SetVideoResults_55(ints.as_ptr(), ints.len() as i32);
    }
}

pub fn set_exe_path(path: &str) {
    let c = std::ffi::CString::new(path).unwrap_or_default();
    unsafe {
        let dst = StubExePath_49_get_mut().as_mut_ptr();
        std::ptr::copy_nonoverlapping(c.as_ptr(), dst, path.len().min(255));
        *dst.add(path.len().min(255)) = 0;
    }
}

/// Install the raw profile text the `WWGetPrivateProfile*` readers scan.
pub fn set_raw_content(text: &str) {
    let c = std::ffi::CString::new(text).unwrap_or_default();
    unsafe { Stub_SetRawContent_94(c.as_ptr()) }
}

pub fn set_screen_size(width: i32, height: i32) {
    unsafe {
        *ScreenWidth_21_get_mut() = width;
        *ScreenHeight_22_get_mut() = height;
    }
}

pub fn set_running_as_dll(value: bool) {
    unsafe { *RunningAsDLL_25_get_mut() = value }
}

pub fn set_cc95_already_running(value: bool) {
    unsafe { *CC95AlreadyRunning_26_get_mut() = value as i32 }
}

pub fn set_spawned_from_wchat(value: bool) {
    unsafe { *SpawnedFromWChat_27_get_mut() = value }
}

pub fn set_game_type(value: GameEnum) {
    unsafe { *GameToPlay_40_get_mut() = value }
}

pub fn set_special_from_install(value: bool) {
    unsafe { (*Special_6_get_mut()).IsFromInstall = value as i32 }
}

pub fn set_ready_to_quit(value: bool) {
    unsafe { *ReadyToQuit_24_get_mut() = value }
}

pub fn set_main_window(window: *mut c_void) {
    unsafe { *MainWindow_23_get_mut() = window }
}

pub fn prog_end_called() -> bool {
    unsafe { *ProgEndCalled_104_get() }
}

pub fn screen_height() -> i32 {
    unsafe { *ScreenHeight_22_get() }
}

/// Install a timer object the shipped `delete` can release.
pub fn alloc_windows_timer(freq: i32, partial: i32) {
    unsafe {
        let mut boxed: WinTimerClass = std::mem::zeroed();
        WinTimerClass::construct_1(&raw mut boxed, freq, partial);
        let raw = Box::into_raw(Box::new(boxed));
        *WindowsTimer_11_get_mut() = raw;
    }
}

/// Install a mouse object the shipped `delete` can release.
pub fn alloc_wwmouse(x: i32, y: i32) {
    unsafe {
        let mut boxed: WWMouseClass = std::mem::zeroed();
        WWMouseClass::construct_1(&raw mut boxed, std::ptr::null_mut(), x, y);
        let raw = Box::into_raw(Box::new(boxed));
        *WWMouse_10_get_mut() = raw;
    }
}

/// `DllMain` (`STARTUP.CPP`).
pub fn dll_main(instance: *mut c_void, reason: u32, reserved: *mut c_void) -> bool {
    unsafe { DllMain_106(instance, reason, reserved) != 0 }
}

/// `DLL_Startup` (`STARTUP.CPP`, WIN32 spelling).
pub fn dll_startup(command_line: &str) -> i32 {
    let c = std::ffi::CString::new(command_line).unwrap_or_default();
    unsafe { DLL_Startup_107(c.as_ptr()) }
}

/// `Prog_End` (`STARTUP.CPP`). `fatal=true` dereferences null in the
/// shipped code; callers must not pass it in-process.
pub fn prog_end(why: Option<&str>, fatal: bool) {
    let c = why.map(|s| std::ffi::CString::new(s).unwrap_or_default());
    let ptr = c.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null());
    unsafe { Prog_End_111(ptr, fatal) }
}

/// `Print_Error_Exit` (`STARTUP.CPP`).
pub fn print_error_exit(text: &str) {
    let c = std::ffi::CString::new(text).unwrap_or_default();
    unsafe { Print_Error_Exit_110(c.as_ptr() as *mut c_char) }
}

/// `Print_Error_End_Exit` (`STARTUP.CPP`). It calls `Prog_End()` with
/// the shipped defaults, so this wrapper exists for completeness and
/// must not be called in-process (fatal store dereferences null).
pub fn print_error_end_exit(text: &str) {
    let c = std::ffi::CString::new(text).unwrap_or_default();
    unsafe { Print_Error_End_Exit_109(c.as_ptr() as *mut c_char) }
}

/// `Delete_Swap_Files` (`STARTUP.CPP`): the shipped body is empty.
pub fn delete_swap_files() {
    unsafe { Delete_Swap_Files_112() }
}

/// `Read_Setup_Options` (`STARTUP.CPP`) over a fresh
/// `RawFileClass("CONQUER.INI")`.
pub fn read_setup_options() {
    unsafe {
        let mut boxed: RawFileClass = std::mem::zeroed();
        RawFileClass::construct_1(&raw mut boxed, c"CONQUER.INI".as_ptr());
        Read_Setup_Options_108(&raw mut boxed);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_reset() {
    stub_reset();
    reset_globals();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_snapshot(out: *mut i64, len: i32) -> i32 {
    let values = snapshot_values();
    let n = values.len() as i32;
    if !out.is_null() && len > 0 {
        let count = (n.min(len)) as usize;
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, count);
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_ram_free(value: i32) {
    set_ram_free(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_parse_result(value: i32) {
    set_parse_result(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_disk_free(value: i32) {
    set_disk_free(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_config_available(value: i32) {
    set_config_available(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_audio_result(value: i32) {
    set_audio_result(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_dde_game_info(value: i32) {
    set_dde_game_info(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_video_results(results: *const i32, count: i32) {
    if results.is_null() || count <= 0 {
        set_video_results(&[]);
        return;
    }
    let slice = std::slice::from_raw_parts(results, count as usize);
    let bools: Vec<bool> = slice.iter().map(|&x| x != 0).collect();
    set_video_results(&bools);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_exe_path(path: *const c_char) {
    if path.is_null() {
        return;
    }
    let s = std::ffi::CStr::from_ptr(path).to_string_lossy();
    set_exe_path(&s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_raw_content(text: *const c_char) {
    if text.is_null() {
        return;
    }
    let s = std::ffi::CStr::from_ptr(text).to_string_lossy();
    set_raw_content(&s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_screen(width: i32, height: i32) {
    set_screen_size(width, height);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_running_as_dll(value: i32) {
    set_running_as_dll(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_cc95_already_running(value: i32) {
    set_cc95_already_running(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_spawned_from_wchat(value: i32) {
    set_spawned_from_wchat(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_game_type(value: i32) {
    let g = match value {
        1 => GAME_MODEM,
        2 => GAME_NULL_MODEM,
        3 => GAME_IPX,
        4 => GAME_INTERNET,
        5 => GAME_GLYPHX_MULTIPLAYER,
        _ => GAME_NORMAL,
    };
    set_game_type(g);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_special_from_install(value: i32) {
    set_special_from_install(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_ready_to_quit(value: i32) {
    set_ready_to_quit(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_set_main_window(window: *mut c_void) {
    set_main_window(window);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_alloc_windows_timer(freq: i32, partial: i32) {
    alloc_windows_timer(freq, partial);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_alloc_wwmouse(x: i32, y: i32) {
    alloc_wwmouse(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_dll_main(
    instance: *mut c_void,
    reason: u32,
    reserved: *mut c_void,
) -> i32 {
    dll_main(instance, reason, reserved) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_dll_startup(command_line: *const c_char) -> i32 {
    if command_line.is_null() {
        return dll_startup("");
    }
    let s = std::ffi::CStr::from_ptr(command_line).to_string_lossy();
    dll_startup(&s)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_prog_end(why: *const c_char, fatal: i32) {
    if why.is_null() {
        prog_end(None, fatal != 0);
    } else {
        let s = std::ffi::CStr::from_ptr(why).to_string_lossy();
        prog_end(Some(&s), fatal != 0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_print_error_exit(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    let s = std::ffi::CStr::from_ptr(text).to_string_lossy();
    print_error_exit(&s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_print_error_end_exit(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    let s = std::ffi::CStr::from_ptr(text).to_string_lossy();
    print_error_end_exit(&s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_delete_swap_files() {
    delete_swap_files();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_td_read_setup_options() {
    read_setup_options();
}
