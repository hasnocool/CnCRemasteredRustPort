//! Parity pins for `TIBERIANDAWN/INTERNET.CPP`, read off the shipped
//! source. The C++ differential harness
//! (`cpp/harness/internet_td_diff.cpp`) compares the same behaviour
//! against the extraction over the recorder stub.
//!
//! The recorder and the globals are process globals, so the
//! scenario runs as one sequential test.

use cnc_internet_td::{
    button_input_set, ccfile_set, check_from_wchat, dde_info_set, do_the_internet_menu_thang,
    find_window_set, format_set, is_user_wchat_registered, just_path, message_box_set,
    planet_handle_get, planet_ip_get, planet_ip_set, planet_is_host_get, planet_is_host_set,
    planet_password_get, planet_port_get, planet_port_set, raw_set, read_game_options, record_get,
    record_reset, seen_set, snapshot_values, spawn_registration_app, spawn_wchat,
    spawned_from_wchat_set,
};
use std::ffi::{c_char, CStr};

fn cstr(ptr: *const c_char) -> String {
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn reset_globals() {
    planet_ip_set(c"206.154.108.87".as_ptr() as *const c_char);
    planet_port_set(1234);
    planet_is_host_set(false);
}

#[test]
fn sequential_scenario() {
    // Shipped initialisers, before any reset.
    assert_eq!(cstr(planet_handle_get()), "Handle");
    assert_eq!(cstr(planet_password_get()), "Password");
    assert_eq!(cstr(planet_ip_get()), "206.154.108.87");
    assert_eq!(planet_port_get(), 1234);
    assert!(!planet_is_host_get());

    // Just_Path truncates at the last backslash.
    let mut dest = [0i8; 48];
    just_path(
        c"C:\\FOO\\BAR.INI".as_ptr() as *mut c_char,
        dest.as_mut_ptr(),
    );
    assert_eq!(cstr(dest.as_ptr()), "C:\\FOO");
    let mut dest = [b'x' as c_char; 48];
    just_path(c"NOEXT".as_ptr() as *mut c_char, dest.as_mut_ptr());
    assert_eq!(cstr(dest.as_ptr()), "NOEXT");

    // Shipped return-false stubs.
    let mut buf = [0i8; 32];
    assert!(!is_user_wchat_registered(buf.as_mut_ptr(), 32));
    assert!(!spawn_wchat(true));
    assert!(!spawn_wchat(false));
    assert!(!spawn_registration_app());

    // Check_From_WChat over the file path: sentinel-hit early return
    // on the missing Port keeps the new IP but not the port/host.
    record_reset();
    reset_globals();
    let text = b"[Internet]\nAddress=10.1.1.1\nHost=1\n\0";
    raw_set(1, (text.len() - 1) as i32, text.as_ptr(), text.len() as i32);
    check_from_wchat(c"WCHAT.INI".as_ptr() as *mut c_char);
    assert_eq!(cstr(planet_ip_get()), "10.1.1.1");
    assert_eq!(planet_port_get(), 1234);
    assert!(!planet_is_host_get());
    let snap = snapshot_values();
    assert_eq!(snap[28], 0); // Special.IsFromWChat not set on early return
    assert_eq!(unsafe { (*record_get()).RawCtorCalls }, 1);
    assert_eq!(unsafe { (*record_get()).ProfileStringCalls }, 2);

    // Full file read fills the flat MPlayer globals.
    record_reset();
    reset_globals();
    let ini = b"[Options]\nHandle=Ace\nColor=3\nSide=1\nCredits=5000\nBases=1\nTiberium=1\nCrates=1\nBuildLevel=4\nUnitCount=7\nSeed=99\nCaptureTheFlag=3\nScenario=2\nAI=2\n[Internet]\nGameID=4242\nStartTime=777\nHWND=305419896\nMaxPlayers=6\n[Timing]\nMaxAhead=12\nSendRate=5\n\0";
    ccfile_set(1, ini.as_ptr(), ini.len() as i32);
    find_window_set(0xBEEF as *mut std::ffi::c_void);
    assert_eq!(read_game_options(c"GAME.INI".as_ptr() as *mut c_char), 1);
    let snap = snapshot_values();
    assert_eq!(snap[0], 2); // ScenarioIdx
    assert_eq!(snap[6], 5000); // MPlayerCredits
    assert_eq!(snap[2], 3); // MPlayerColorIdx
    assert_eq!(snap[4], 1); // MPlayerHouse = HOUSE_GREECE
    assert_eq!(snap[11], 12); // MPlayerMaxAhead
    assert_eq!(snap[23], 1); // IsCaptureTheFlag: 3 truncated to one bit
    assert_eq!(snap[9], 2); // MPlayerGhosts from AI
    assert_eq!(snap[19], 0); // GameSpeed reset
    assert_eq!(snap[33], 1234); // port untouched by this reader
    assert_eq!(snap[34], 4242); // GameID
    assert_eq!(snap[36], 305419896); // WChatHWND
    assert_eq!(snap[43], 6); // InternetMaxPlayers
    assert_eq!(cstr(planet_ip_get()), "206.154.108.87");

    // Unavailable named file is the only 0 return.
    record_reset();
    reset_globals();
    ccfile_set(0, ini.as_ptr(), ini.len() as i32);
    assert_eq!(read_game_options(c"GAME.INI".as_ptr() as *mut c_char), 0);

    // DDE path: name null reads the DDE staging, never the file.
    record_reset();
    reset_globals();
    dde_info_set(c"[Options]\nHandle=DDEPlayer\nCredits=123".as_ptr() as *const c_char);
    assert_eq!(read_game_options(std::ptr::null_mut()), 1);
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.CCFileReadCalls, 0);
    assert_eq!(rec.DDEGetInfoCalls, 1);
    assert_eq!(snapshot_values()[6], 123); // MPlayerCredits

    // Live menu thang: DDE spawn packet ready returns true.
    record_reset();
    reset_globals();
    seen_set(640, 400);
    format_set(120, 80);
    spawned_from_wchat_set(true);
    dde_info_set(c"[Internet]\nAddress=1.2.3.4\n".as_ptr() as *const c_char);
    assert!(do_the_internet_menu_thang());
    let rec = unsafe { &*record_get() };
    assert!(rec.FancyCalls >= 1);
    assert!(rec.TextButtonCtorCalls >= 1);

    // Live menu thang: ESC cancels through the DDE failure packet.
    record_reset();
    reset_globals();
    seen_set(640, 400);
    format_set(120, 80);
    spawned_from_wchat_set(true);
    button_input_set(27); // KN_ESC
    assert!(!do_the_internet_menu_thang());
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.SendDDECalls, 1);
    assert_eq!(rec.SendDDELastLen, 5);

    // Registration explainer declined (nonzero result) returns false.
    record_reset();
    reset_globals();
    seen_set(640, 400);
    format_set(120, 80);
    message_box_set(0, 1);
    assert!(!do_the_internet_menu_thang());
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.MessageBoxCalls, 1);
    assert_eq!(rec.MessageBoxLastText, 729); // TXT_EXPLAIN_REGISTRATION
}
