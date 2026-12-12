//! `REDALERT/STARTUP.CPP` — `DllMain`, `DLL_Startup`, `InitDDraw`,
//! `Prog_End`, `Print_Error_End_Exit`/`Print_Error_Exit`,
//! `Emergency_Exit`, `Read_Setup_Options` and `Get_OS_Version`.
//!
//! Measured with `tools/measure_units.py --defines shipped`
//! (ENGLISH;WIN32): 323 own live lines. The closure those lines reach
//! (file/INI classes, keyboard, timer, mouse, graphic buffers, session,
//! IPX address, palette and the Win32 entry calls) is carried by
//! `cpp/extracted/startup/startupstub.h`/`.cpp` — recorders over
//! scripted inputs — translated with the unit so both halves of the
//! differential harness run the same closure.
//!
//! Two shipped behaviours are deliberately not exercised by the harness
//! because they terminate the process by design: `Prog_End` with
//! `fatal=true` dereferences null (`*((int*)0) = 0`), which makes
//! `Print_Error_End_Exit` uncallable in-process, and `Emergency_Exit`
//! with `RunningAsDLL == false` ends in `exit(code)`. The harness pins
//! the `RunningAsDLL` early-return path of the latter.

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
/// (`DEFINES.H`, `LANGUAGE.H`, Win32 entry reasons).
pub const INIT_FREE_DISK_SPACE: i64 = 8388608;
pub const WINDOW_EDITOR: i32 = 5;
pub const WINDOWWIDTH: usize = 0;
pub const WINDOWHEIGHT: usize = 1;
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
pub use generated::GameEnum_GAME_MPATH as GAME_MPATH;
pub use generated::GameEnum_GAME_NORMAL as GAME_NORMAL;
pub use generated::GameEnum_GAME_NULL_MODEM as GAME_NULL_MODEM;
pub use generated::GameEnum_GAME_SKIRMISH as GAME_SKIRMISH;
pub use generated::GameEnum_GAME_TEN as GAME_TEN;

use std::ffi::{c_char, c_void};

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn cstr_bytes(p: *const c_char) -> Vec<u8> {
    if p.is_null() {
        return Vec::new();
    }
    unsafe { std::ffi::CStr::from_ptr(p).to_bytes().to_vec() }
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
            Some(f) if f as usize == Print_Error_End_Exit_85 as *const () as usize => 1,
            Some(f) if f as usize == Print_Error_Exit_86 as *const () as usize => 2,
            Some(_) => 3,
        }
    }
}

/// The full observable snapshot (see `cpp/harness/startup_diff.cpp` for
/// the mirror-image reader).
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
            r.SetSocketCalls,
            r.ClearCalls,
            r.SeenAttachCalls,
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
        v.push(*StubRamFreeValue_40_get() as i64);
        v.push(*StubParseResult_41_get() as i64);
        v.push(*StubDiskFreeValue_42_get() as i64);
        v.push(*StubConfigAvailable_1_get() as i64);
        v.push(*StubAudioResult_43_get() as i64);
        v.push(*StubDDEGameInfo_44_get() as i64);
        v.push(*StubVideoResultCount_46_get() as i64);
        v.push(*StubVideoResultIndex_47_get() as i64);
        v.push(*ScreenWidth_21_get() as i64);
        v.push(*ScreenHeight_22_get() as i64);
        v.push(*ReadyToQuit_24_get() as i64);
        v.push(*RunningAsDLL_25_get() as i64);
        v.push(*RunningFromEditor_26_get() as i64);
        v.push(*SpawnedFromWChat_27_get() as i64);
        v.push(*SoundOn_28_get() as i64);
        v.push(*MouseInstalled_29_get() as i64);
        v.push(*BreakoutAllowed_30_get() as i64);
        v.push(*SlowPalette_31_get() as i64);
        v.push(*AllowHardwareBlitFills_32_get() as i64);
        v.push(*VideoBackBufferAllowed_80_get() as i64);
        v.push(*ProgEndCalled_81_get() as i64);
        let session = &*Session_5_get();
        v.push(session.Type as i64);
        v.push(session.AllowSolo as i64);
        v.push(session.IsBridge as i64);
        for &b in session.BridgeNet.NetworkNumber.iter() {
            v.push(b as i64);
        }
        for &b in session.BridgeNet.NodeAddress.iter() {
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
        v.push((*ProgramInstance_79_get()).is_null() as i64);
        v.push((*WindowsTimer_11_get()).is_null() as i64);
        v.push((*WWMouse_10_get()).is_null() as i64);
        v.push((*Keyboard_9_get()).is_null() as i64);
        v.push((*_ShapeBuffer_20_get()).is_null() as i64);
        v.push((*BigShapeBufferStart_36_get()).is_null() as i64);
        v.push((*TheaterShapeBufferStart_37_get()).is_null() as i64);
        // The shipped code deletes WindowsTimer/WWMouse without always
        // nulling the pointer, so their fields are not observable;
        // the slots stay zeroed for layout stability.
        v.push(0);
        v.push(0);
        v.push(0);
        v.push(0);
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
        v.push((*BlackPalette_17_get()).SetCalls as i64);
    }
    v
}

/// Reset every game global the unit touches to its zero state
/// (object pointers dropped to null without running destructors).
pub fn reset_globals() {
    unsafe {
        *Session_5_get_mut() = std::mem::zeroed();
        *Special_6_get_mut() = std::mem::zeroed();
        *Options_7_get_mut() = std::mem::zeroed();
        *Ipx_8_get_mut() = std::mem::zeroed();
        *WindowList_33_get_mut() = std::mem::zeroed();
        *NewConfig_4_get_mut() = std::mem::zeroed();
        *Memory_Error_34_get_mut() = None;
        *Memory_Error_Exit_35_get_mut() = None;
        *WindowsTimer_11_get_mut() = std::ptr::null_mut();
        *WWMouse_10_get_mut() = std::ptr::null_mut();
        *Keyboard_9_get_mut() = std::ptr::null_mut();
        *_ShapeBuffer_20_get_mut() = std::ptr::null_mut();
        *BigShapeBufferStart_36_get_mut() = std::ptr::null_mut();
        *TheaterShapeBufferStart_37_get_mut() = std::ptr::null_mut();
        *ProgramInstance_79_get_mut() = std::ptr::null_mut();
        *ProgEndCalled_81_get_mut() = false;
        *VideoBackBufferAllowed_80_get_mut() = true;
        *ScreenWidth_21_get_mut() = 0;
        *ScreenHeight_22_get_mut() = 0;
        *ReadyToQuit_24_get_mut() = 0;
        *RunningAsDLL_25_get_mut() = false;
        *RunningFromEditor_26_get_mut() = false;
        *SpawnedFromWChat_27_get_mut() = false;
        *SoundOn_28_get_mut() = false;
        *MouseInstalled_29_get_mut() = 0;
        *BreakoutAllowed_30_get_mut() = false;
        *SlowPalette_31_get_mut() = false;
        *AllowHardwareBlitFills_32_get_mut() = false;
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
        *BlackPalette_17_get_mut() = std::mem::zeroed();
    }
}

/// Reset the closure recorders and scripted inputs to their defaults.
pub fn stub_reset() {
    unsafe { Stub_Reset_55() }
}

/// A copy of the closure recorder.
pub fn stub_record() -> StartupStubRecord {
    unsafe { std::ptr::read(StubRecord_2_get()) }
}

pub fn set_ram_free(value: i32) {
    unsafe { *StubRamFreeValue_40_get_mut() = value }
}

pub fn set_parse_result(value: bool) {
    unsafe { *StubParseResult_41_get_mut() = value }
}

pub fn set_disk_free(value: i32) {
    unsafe { *StubDiskFreeValue_42_get_mut() = value }
}

pub fn set_config_available(value: bool) {
    unsafe { *StubConfigAvailable_1_get_mut() = value }
}

pub fn set_audio_result(value: bool) {
    unsafe { *StubAudioResult_43_get_mut() = value }
}

pub fn set_dde_game_info(value: bool) {
    unsafe { *StubDDEGameInfo_44_get_mut() = value }
}

pub fn set_video_results(results: &[bool]) {
    let ints: Vec<i32> = results.iter().map(|&b| b as i32).collect();
    unsafe {
        Stub_SetVideoResults_54(ints.as_ptr(), ints.len() as i32);
    }
}

pub fn set_exe_path(path: &str) {
    let c = std::ffi::CString::new(path).unwrap_or_default();
    unsafe {
        let dst = StubExePath_48_get_mut().as_mut_ptr();
        std::ptr::copy_nonoverlapping(c.as_ptr(), dst, path.len().min(255));
        *dst.add(path.len().min(255)) = 0;
    }
}

pub fn ini_clear() {
    unsafe { Stub_INI_Clear_51() }
}

pub fn ini_set(section: &str, entry: &str, value: &str) {
    let s = std::ffi::CString::new(section).unwrap_or_default();
    let e = std::ffi::CString::new(entry).unwrap_or_default();
    let v = std::ffi::CString::new(value).unwrap_or_default();
    unsafe { Stub_INI_Set_52(s.as_ptr(), e.as_ptr(), v.as_ptr()) }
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

pub fn set_running_from_editor(value: bool) {
    unsafe { *RunningFromEditor_26_get_mut() = value }
}

pub fn set_session_type(value: GameEnum) {
    unsafe { (*Session_5_get_mut()).Type = value }
}

pub fn set_special_from_install(value: bool) {
    unsafe { (*Special_6_get_mut()).IsFromInstall = value as i32 }
}

pub fn set_ready_to_quit(value: i32) {
    unsafe { *ReadyToQuit_24_get_mut() = value }
}

pub fn set_main_window(window: *mut c_void) {
    unsafe { *MainWindow_23_get_mut() = window }
}

pub fn prog_end_called() -> bool {
    unsafe { *ProgEndCalled_81_get() }
}

pub fn screen_height() -> i32 {
    unsafe { *ScreenHeight_22_get() }
}

/// Allocate a `_ShapeBuffer` block the shipped `delete []` can release.
pub fn alloc_shape_buffer() -> *mut c_void {
    unsafe {
        let p = libcshim::cnc_malloc(32) as *mut u8;
        *_ShapeBuffer_20_get_mut() = p;
        p as *mut c_void
    }
}

/// Allocate a `BigShapeBufferStart` block the shipped `Free` releases.
pub fn alloc_big_buffer() -> *mut c_void {
    unsafe {
        let p = libcshim::cnc_malloc(32);
        *BigShapeBufferStart_36_get_mut() = p as *mut c_char;
        p
    }
}

/// Allocate a `TheaterShapeBufferStart` block the shipped `Free` releases.
pub fn alloc_theater_buffer() -> *mut c_void {
    unsafe {
        let p = libcshim::cnc_malloc(32);
        *TheaterShapeBufferStart_37_get_mut() = p as *mut c_char;
        p
    }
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

/// `DllMain` (`STARTUP.CPP:100-146`).
pub fn dll_main(instance: *mut c_void, reason: u32, reserved: *mut c_void) -> bool {
    unsafe { DllMain_82(instance, reason, reserved) != 0 }
}

/// `DLL_Startup` (`STARTUP.CPP:170-815`, WIN32 spelling).
pub fn dll_startup(command_line: &str) -> i32 {
    let c = std::ffi::CString::new(command_line).unwrap_or_default();
    unsafe { DLL_Startup_83(c.as_ptr()) }
}

/// `InitDDraw` (`STARTUP.CPP:819-948`).
pub fn init_ddraw() -> bool {
    unsafe { InitDDraw_87() }
}

/// `Prog_End` (`STARTUP.CPP:969-995`). `fatal=true` dereferences null in
/// the shipped code; callers must not pass it in-process.
pub fn prog_end(why: Option<&str>, fatal: bool) {
    let c = why.map(|s| std::ffi::CString::new(s).unwrap_or_default());
    let ptr = c.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null());
    unsafe { Prog_End_88(ptr, fatal) }
}

/// `Print_Error_Exit` (`STARTUP.CPP:1023-1031`).
pub fn print_error_exit(text: &str) {
    let c = std::ffi::CString::new(text).unwrap_or_default();
    unsafe { Print_Error_Exit_86(c.as_ptr() as *mut c_char) }
}

/// `Print_Error_End_Exit` (`STARTUP.CPP:1013-1020`). It calls
/// `Prog_End(text, true)`, which dereferences null by design, so this
/// wrapper exists for completeness and must not be called in-process.
pub fn print_error_end_exit(text: &str) {
    let c = std::ffi::CString::new(text).unwrap_or_default();
    unsafe { Print_Error_End_Exit_85(c.as_ptr() as *mut c_char) }
}

/// `Emergency_Exit` (`STARTUP.CPP:1053-1098`).
pub fn emergency_exit(code: i32) {
    unsafe { Emergency_Exit_89(code) }
}

/// `Read_Setup_Options` (`STARTUP.CPP:1127-1193`) over a fresh
/// `RawFileClass(CONFIG_FILE_NAME)`.
pub fn read_setup_options() {
    unsafe {
        let mut boxed: RawFileClass = std::mem::zeroed();
        RawFileClass::construct_1(&raw mut boxed, c"REDALERT.INI".as_ptr());
        Read_Setup_Options_84(&raw mut boxed);
    }
}

/// `Get_OS_Version` (`STARTUP.CPP:1195-1214`): the shipped body is
/// compiled out, so this is a no-op.
pub fn get_os_version() {
    unsafe { Get_OS_Version_92() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_reset() {
    stub_reset();
    reset_globals();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_snapshot(out: *mut i64, len: i32) -> i32 {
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
pub unsafe extern "C" fn cnc_startup_set_ram_free(value: i32) {
    set_ram_free(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_parse_result(value: i32) {
    set_parse_result(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_disk_free(value: i32) {
    set_disk_free(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_config_available(value: i32) {
    set_config_available(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_audio_result(value: i32) {
    set_audio_result(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_dde_game_info(value: i32) {
    set_dde_game_info(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_video_results(results: *const i32, count: i32) {
    unsafe {
        let slice = if results.is_null() || count <= 0 {
            &[][..]
        } else {
            std::slice::from_raw_parts(results, count as usize)
        };
        let bools: Vec<bool> = slice.iter().map(|&v| v != 0).collect();
        set_video_results(&bools);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_exe_path(path: *const c_char) {
    if path.is_null() {
        return;
    }
    let text = std::ffi::CStr::from_ptr(path).to_string_lossy();
    set_exe_path(&text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_ini_clear() {
    ini_clear();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_ini_set(
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) {
    unsafe {
        let s = std::ffi::CStr::from_ptr(section).to_string_lossy();
        let e = std::ffi::CStr::from_ptr(entry).to_string_lossy();
        let v = std::ffi::CStr::from_ptr(value).to_string_lossy();
        ini_set(&s, &e, &v);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_screen(width: i32, height: i32) {
    set_screen_size(width, height);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_running_as_dll(value: i32) {
    set_running_as_dll(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_running_from_editor(value: i32) {
    set_running_from_editor(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_session_type(value: i32) {
    set_session_type(value as GameEnum);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_special_from_install(value: i32) {
    set_special_from_install(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_ready_to_quit(value: i32) {
    set_ready_to_quit(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_set_main_window(window: *mut c_void) {
    set_main_window(window);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_alloc_shape_buffer() -> *mut c_void {
    alloc_shape_buffer()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_alloc_big_buffer() -> *mut c_void {
    alloc_big_buffer()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_alloc_theater_buffer() -> *mut c_void {
    alloc_theater_buffer()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_alloc_windows_timer(freq: i32, partial: i32) {
    alloc_windows_timer(freq, partial);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_alloc_wwmouse(x: i32, y: i32) {
    alloc_wwmouse(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_dll_main(
    instance: *mut c_void,
    reason: u32,
    reserved: *mut c_void,
) -> i32 {
    dll_main(instance, reason, reserved) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_dll_startup(command_line: *const c_char) -> i32 {
    if command_line.is_null() {
        return dll_startup("");
    }
    let text = std::ffi::CStr::from_ptr(command_line).to_string_lossy();
    dll_startup(&text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_init_ddraw() -> i32 {
    init_ddraw() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_prog_end(why: *const c_char, fatal: i32) {
    let text = if why.is_null() {
        None
    } else {
        Some(std::ffi::CStr::from_ptr(why).to_string_lossy().into_owned())
    };
    prog_end(text.as_deref(), fatal != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_print_error_exit(text: *mut c_char) {
    let bytes = cstr_bytes(text);
    let s = String::from_utf8_lossy(&bytes).into_owned();
    print_error_exit(&s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_emergency_exit(code: i32) {
    emergency_exit(code);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_read_setup_options() {
    read_setup_options();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_startup_get_os_version() {
    get_os_version();
}
