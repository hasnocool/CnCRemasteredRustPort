// Parity pins read off the shipped unit, not guessed.
//
// `REDALERT/STARTUP.CPP` (WIN32/ENGLISH shipped build): DllMain :100-146,
// DLL_Startup :170-815, InitDDraw :819-948, Prog_End :969-995,
// Print_Error_Exit :1023-1031, Emergency_Exit :1053-1098,
// Read_Setup_Options :1127-1193, Get_OS_Version :1195-1214 (compiled
// out). The closure is the scripted stub in
// cpp/extracted/startup/startupstub.cpp, translated with the unit.

use cnc_startup::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn reset() {
    stub_reset();
    reset_globals();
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
    assert_eq!(*unsafe { ProgramInstance_79_get() }, 0x1234usize as *mut _);
    reset();
    assert!(dll_main(
        std::ptr::null_mut(),
        DLL_PROCESS_DETACH,
        std::ptr::null_mut()
    ));
    let r = stub_record();
    assert_eq!(r.MFCDFreeAllCalls, 1);
    assert_eq!(r.DLLShutdownCalls, 1);
    assert_eq!(r.FreeHeapsCalls, 1);
    reset();
    assert!(dll_main(
        std::ptr::null_mut(),
        DLL_THREAD_ATTACH,
        std::ptr::null_mut()
    ));
    assert_eq!(stub_record().MFCDFreeAllCalls, 0);
}

#[test]
fn dll_main_detach_releases_buffers() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    alloc_windows_timer(60, 0);
    alloc_shape_buffer();
    alloc_big_buffer();
    alloc_theater_buffer();
    assert!(dll_main(
        std::ptr::null_mut(),
        DLL_PROCESS_DETACH,
        std::ptr::null_mut()
    ));
    unsafe {
        assert!((*WindowsTimer_11_get()).is_null());
        assert!((*_ShapeBuffer_20_get()).is_null());
        assert!((*BigShapeBufferStart_36_get()).is_null());
        assert!((*TheaterShapeBufferStart_37_get()).is_null());
    }
}

#[test]
fn low_ram_and_network_path_refusals() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_ram_free(100);
    assert_eq!(dll_startup(""), 1); // EXIT_FAILURE
    assert_eq!(stub_record().RamFreeCalls, 1);
    assert_eq!(stub_record().MessageBoxCalls, 0);

    reset();
    assert_eq!(dll_startup("run f:\\projects\\c&c0 now"), 1);
    let r = stub_record();
    assert_eq!(r.MessageBoxCalls, 1);
    assert_eq!(r.LastMessageBoxType, MB_OK | MB_ICONSTOP);
}

#[test]
fn parse_failure_skips_everything() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_parse_result(false);
    assert_eq!(dll_startup(""), 0); // EXIT_SUCCESS
    let r = stub_record();
    assert_eq!(r.ParseCalls, 1);
    assert_eq!(r.TimerNews, 0);
    assert_eq!(r.MainGameCalls, 0);
}

#[test]
fn success_path_pins() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_screen_size(640, 400);
    set_video_results(&[true]);
    assert_eq!(dll_startup("-one -two"), 0);
    let r = stub_record();
    assert_eq!(r.MainGameCalls, 1);
    assert_eq!(r.MainGameArgc, 3);
    assert_eq!(r.VideoModeCalls, 1);
    assert_eq!(r.LastVideoWidth, 640);
    // Read_Setup_Options forces 3072 on both shipped branches.
    assert_eq!(r.LastVideoHeight, 3072);
    assert_eq!(r.LastCreateWidth, 640);
    assert_eq!(r.LastCreateHeight, 3072); // forced by Read_Setup_Options
    assert_eq!(r.IniPutBools, 1);
    assert_eq!(r.LastPutBoolValue, 0);
    assert_eq!(r.CheckWChatCalls, 0);
    assert_eq!(r.TimerNews, 1);
    assert_eq!(r.KeyboardNews, 1);
    assert_eq!(r.MouseNews, 1);
    assert_eq!(r.CompressedShapesCalls, 1);
    assert_eq!(memory_error_exit_kind(), 1); // Print_Error_End_Exit
    unsafe {
        assert_eq!(WindowList_33_get()[0], [3072, 3072]);
        assert_eq!(WindowList_33_get()[WINDOW_EDITOR as usize], [3072, 3072]);
        assert!(!(*WindowsTimer_11_get()).is_null());
    }
}

#[test]
fn video_failure_is_single_attempt_at_3072() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_screen_size(640, 400);
    set_video_results(&[false, false]);
    assert_eq!(dll_startup(""), 1);
    let r = stub_record();
    assert_eq!(r.VideoModeCalls, 1);
    assert_eq!(r.LastVideoHeight, 3072);
    assert_eq!(r.LastMessageBoxType, MB_ICONEXCLAMATION | MB_OK);
    assert_eq!(r.MainGameCalls, 0);
    assert_eq!(screen_height(), 3072);
}

#[test]
fn config_unavailable_game_and_editor() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_config_available(false);
    set_screen_size(640, 400);
    assert_eq!(dll_startup(""), 0);
    assert_eq!(stub_record().KeyboardGets, 1);
    assert_eq!(stub_record().MainGameCalls, 0);

    reset();
    set_config_available(false);
    set_running_from_editor(true);
    set_screen_size(640, 400);
    assert_eq!(dll_startup(""), 0);
    assert_eq!(stub_record().KeyboardGets, 0);
}

#[test]
fn dde_intro_and_slow_palette_reads() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_dde_game_info(true);
    set_screen_size(640, 400);
    set_video_results(&[true]);
    assert_eq!(dll_startup(""), 0);
    assert_eq!(stub_record().CheckWChatCalls, 1);

    reset();
    ini_set("Intro", "PlayIntro", "false");
    set_screen_size(640, 400);
    set_video_results(&[true]);
    assert_eq!(dll_startup(""), 0);
    assert_eq!(stub_record().IniPutBools, 0);
    unsafe { assert_eq!(Special_6_get().IsFromInstall, 0) }

    reset();
    ini_set("Options", "SlowPalette", "true");
    set_screen_size(640, 400);
    set_video_results(&[true]);
    assert_eq!(dll_startup(""), 0);
    unsafe { assert!(*SlowPalette_31_get()) }
}

#[test]
fn init_ddraw_pins() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_screen_size(800, 600);
    assert!(init_ddraw());
    unsafe {
        let visible = &*VisiblePage_12_get();
        assert_eq!(visible.Flags, GBC_VISIBLE | GBC_VIDEOMEM);
        assert_eq!(visible.InitCalls, 1);
        let hidden = &*HiddenPage_13_get();
        assert_eq!(hidden.Flags, GBC_VIDEOMEM);
        assert_eq!(SeenBuff_14_get().Width, 3072);
    }
}

#[test]
fn prog_end_paths() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_session_type(GAME_GLYPHX_MULTIPLAYER);
    prog_end(Some("bye"), false);
    let r = stub_record();
    assert_eq!(r.GlyphXPrintCalls, 2);
    assert_eq!(r.SoundEndCalls, 0);
    assert!(!prog_end_called());

    reset();
    alloc_windows_timer(60, 0);
    alloc_wwmouse(48, 48);
    prog_end(None, false);
    let r = stub_record();
    assert_eq!(r.GlyphXPrintCalls, 1);
    assert_eq!(r.SoundEndCalls, 1);
    assert!(prog_end_called());
    unsafe {
        assert!((*WindowsTimer_11_get()).is_null());
        assert!((*WWMouse_10_get()).is_null());
    }
}

#[test]
fn print_error_exit_and_emergency_dll_return() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    set_running_as_dll(true);
    print_error_exit("oops");
    assert_eq!(stub_record().GlyphXPrintCalls, 1);

    reset();
    set_running_as_dll(true);
    set_ready_to_quit(9);
    emergency_exit(7);
    unsafe { assert_eq!(*ReadyToQuit_24_get(), 9) }
    assert_eq!(stub_record().PostMessageCalls, 0);
}

#[test]
fn read_setup_options_pins() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    ini_set("Options", "VideoBackBuffer", "false");
    ini_set("Options", "HardwareFills", "false");
    ini_set("Options", "Socket", "5");
    ini_set("Options", "DestNet", "1.2.3.4.5.6");
    read_setup_options();
    unsafe {
        assert!(!*VideoBackBufferAllowed_80_get());
        assert!(!*AllowHardwareBlitFills_32_get());
        assert_eq!(Ipx_8_get().Socket, 0x4005);
        let session = &*Session_5_get();
        assert_eq!(session.IsBridge, 1);
        assert_eq!(session.BridgeNet.NetworkNumber, [1, 2, 3, 4]);
        assert_eq!(session.BridgeNet.NodeAddress, [0xff; 6]);
    }
    assert_eq!(screen_height(), 3072);

    reset();
    ini_set("Options", "DestNet", "1.2.3");
    read_setup_options();
    unsafe {
        assert_eq!(Session_5_get().IsBridge, 0);
        assert!(*VideoBackBufferAllowed_80_get());
    }
}

#[test]
fn get_os_version_is_noop() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    let before = snapshot_values();
    get_os_version();
    assert_eq!(snapshot_values(), before);
}

#[test]
fn shipped_constant_pins() {
    assert_eq!(INIT_FREE_DISK_SPACE, 8388608);
    assert_eq!(GAME_GLYPHX_MULTIPLAYER, 8);
    assert_eq!(GAME_SKIRMISH, 5);
    assert_eq!(WINDOW_EDITOR, 5);
    assert_eq!(DLL_PROCESS_ATTACH, 1);
    assert_eq!(DLL_PROCESS_DETACH, 0);
}
