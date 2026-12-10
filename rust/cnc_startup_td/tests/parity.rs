// Parity pins read off the shipped unit, not guessed.
//
// `TIBERIANDAWN/STARTUP.CPP` (WIN32 shipped build): DllMain,
// DLL_Startup, Prog_End, Print_Error_Exit, Delete_Swap_Files and
// Read_Setup_Options. The closure is the scripted stub in
// cpp/extracted/startup_td/startupstub.cpp, translated with the unit.

use cnc_startup_td::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn reset() {
    stub_reset();
    reset_globals();
}

fn setup_success() {
    set_screen_size(640, 400);
    set_video_results(&[true]);
}

#[test]
fn dll_main_attach_detach_and_thread() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    assert!(dll_main(
        0x1234usize as *mut _,
        DLL_PROCESS_ATTACH,
        std::ptr::null_mut()
    ));
    assert_eq!(unsafe { *ProgramInstance_105_get() }, 0x1234usize as *mut _);
    reset();
    assert!(dll_main(
        std::ptr::null_mut(),
        DLL_PROCESS_DETACH,
        std::ptr::null_mut()
    ));
    let r = stub_record();
    assert_eq!(r.DLLShutdownCalls, 1);
    assert_eq!(r.MixFreeAllCalls, 1);
    assert_eq!(r.UninitGameCalls, 1);
    reset();
    assert!(dll_main(
        std::ptr::null_mut(),
        DLL_THREAD_ATTACH,
        std::ptr::null_mut()
    ));
    assert_eq!(stub_record().DLLShutdownCalls, 0);
}

#[test]
fn dll_main_detach_releases_timer() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    alloc_windows_timer(60, 0);
    assert!(dll_main(
        std::ptr::null_mut(),
        DLL_PROCESS_DETACH,
        std::ptr::null_mut()
    ));
    assert!(unsafe { (*WindowsTimer_11_get()).is_null() });
}

#[test]
fn low_ram_returns_failure() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_ram_free(100);
    assert_eq!(dll_startup(""), 1);
    assert_eq!(stub_record().RamFreeCalls, 1);
}

#[test]
fn already_running_returns_success() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_cc95_already_running(true);
    assert_eq!(dll_startup(""), 0);
    let r = stub_record();
    assert_eq!(r.FindWindowCalls, 1);
    assert_eq!(r.SetForegroundCalls, 0);
}

#[test]
fn parse_failure_returns_success_no_timer() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_parse_result(false);
    assert_eq!(dll_startup(""), 0);
    let r = stub_record();
    assert_eq!(r.TimerNews, 0);
    assert_eq!(r.KeyboardGets, 0);
}

#[test]
fn config_unavailable_waits_on_keyboard() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_config_available(false);
    setup_success();
    assert_eq!(dll_startup(""), 0);
    let r = stub_record();
    assert_eq!(r.TimerNews, 1);
    assert_eq!(r.KeyboardGets, 1);
    assert_eq!(r.MainGameCalls, 0);
}

#[test]
fn success_path_pins() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    setup_success();
    assert_eq!(dll_startup("-one -two"), 0);
    let r = stub_record();
    assert_eq!(r.MainGameCalls, 1);
    assert_eq!(r.LastVideoHeight, 1536);
    assert_eq!(screen_height(), 1536);
    assert!(unsafe { *SlowPalette_31_get() });
    assert_eq!(unsafe { Special_6_get().IsFromInstall }, 1);
    assert_eq!(memory_error_exit_kind(), 1);
    assert!(unsafe { !(*WWMouse_10_get()).is_null() });
}

#[test]
fn video_failure_returns_failure() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_screen_size(640, 400);
    set_video_results(&[false]);
    assert_eq!(dll_startup(""), 1);
    let r = stub_record();
    assert_eq!(r.VideoModeCalls, 1);
    assert_eq!(r.MainGameCalls, 0);
}

#[test]
fn prog_end_normal() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    alloc_windows_timer(60, 0);
    alloc_wwmouse(48, 48);
    prog_end(Some("bye"), false);
    let r = stub_record();
    assert_eq!(r.SoundEndCalls, 1);
    assert_eq!(r.GlyphXPrintCalls, 2);
    assert!(prog_end_called());
    assert!(unsafe { (*WindowsTimer_11_get()).is_null() });
    assert!(unsafe { (*WWMouse_10_get()).is_null() });
}

#[test]
fn print_error_exit_dll_returns() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_running_as_dll(true);
    print_error_exit("oops");
    assert_eq!(stub_record().GlyphXPrintCalls, 0);
}

#[test]
fn delete_swap_files_is_noop() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    delete_swap_files();
    let r = stub_record();
    assert_eq!(r.RamFreeCalls, 0);
    assert_eq!(r.MainGameCalls, 0);
}

#[test]
fn read_setup_options_full() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_raw_content(
        "[Options]\nVideoBackBuffer=0\nHardwareFills=0\nSocket=5\nDestNet=1.2.3.4.5.6\n",
    );
    read_setup_options();
    assert!(!unsafe { *VideoBackBufferAllowed_103_get() });
    assert!(!unsafe { *AllowHardwareBlitFills_32_get() });
    assert_eq!(unsafe { Ipx_8_get().Socket }, 0x4005);
    assert_eq!(unsafe { *IsBridge_4_get() }, 1);
    let bridge = unsafe { BridgeNet_5_get() };
    assert_eq!(bridge.NetworkNumber[0], 1);
    assert_eq!(bridge.NetworkNumber[3], 4);
    assert_eq!(bridge.NodeAddress[5], 0xff);
    assert_eq!(screen_height(), 1536);
}

#[test]
fn read_setup_options_defaults() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    read_setup_options();
    assert!(unsafe { *VideoBackBufferAllowed_103_get() });
    assert_eq!(unsafe { Ipx_8_get().Socket }, 0);
    assert_eq!(screen_height(), 1536);
}

#[test]
fn read_setup_options_unavailable() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_config_available(false);
    read_setup_options();
    assert_eq!(stub_record().ProfileIntCalls, 0);
    assert!(unsafe { *VideoBackBufferAllowed_103_get() });
}

#[test]
fn intro_off_clears_install() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_raw_content("[Intro]\nPlayIntro=No\n");
    setup_success();
    assert_eq!(dll_startup(""), 0);
    assert_eq!(unsafe { Special_6_get().IsFromInstall }, 0);
    assert!(stub_record().ProfileWriteCalls >= 1);
}
