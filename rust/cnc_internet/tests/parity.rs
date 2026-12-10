//! Parity pins for `INTERNET.CPP`, read off the shipped source. The
//! C++ differential harness (`cpp/harness/internet_diff.cpp`)
//! compares the same behaviour against the extraction over the
//! Session/file/DDE recorder stub.
//!
//! The recorder and the globals are process globals, so the
//! scenario runs as one sequential test.

use cnc_internet::{
    ccfile_set, check_from_wchat, dde_info_set, do_the_internet_menu_thang, expansion_cs_set,
    find_window_set, force_cd_set, get_cd_index_set, is_user_wchat_registered, just_path,
    planet_handle_get, planet_ip_get, planet_ip_set, planet_is_host_get, planet_is_host_set,
    planet_password_get, planet_port_get, planet_port_set, raw_set, read_game_options,
    record_get, record_reset, running_as_dll_set, scenario_count_set, scenario_set,
    snapshot_values, spawn_registration_app, spawn_wchat,
};
use std::ffi::{c_char, CStr};

fn cstr(ptr: *const c_char) -> String {
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn reset_globals() {
    planet_ip_set(b"206.154.108.87\0".as_ptr() as *const c_char);
    planet_port_set(1234);
    planet_is_host_set(false);
}

#[test]
fn sequential_scenario() {
    // Shipped initialisers (INTERNET.CPP:72-76), before any reset.
    assert_eq!(cstr(planet_handle_get()), "Handle");
    assert_eq!(cstr(planet_password_get()), "Password");
    assert_eq!(cstr(planet_ip_get()), "206.154.108.87");
    assert_eq!(planet_port_get(), 1234);
    assert!(!planet_is_host_get());

    // Just_Path truncates at the last backslash (INTERNET.CPP:444-453).
    let mut dest = [0i8; 48];
    just_path(
        b"C:\\FOO\\BAR.INI\0".as_ptr() as *mut c_char,
        dest.as_mut_ptr(),
    );
    assert_eq!(cstr(dest.as_ptr()), "C:\\FOO");
    let mut dest = [b'x' as c_char; 48];
    just_path(b"NOEXT\0".as_ptr() as *mut c_char, dest.as_mut_ptr());
    assert_eq!(cstr(dest.as_ptr()), "NOEXT");

    // The four shipped return-false stubs (INTERNET.CPP:473-969).
    let mut buf = [0i8; 32];
    assert!(!is_user_wchat_registered(buf.as_mut_ptr(), 32));
    assert!(!spawn_wchat(true));
    assert!(!spawn_wchat(false));
    assert!(!spawn_registration_app());
    assert!(!do_the_internet_menu_thang());

    // Check_From_WChat over the file path: sentinel-hit early return
    // on the missing Port keeps the new IP but not the port/host.
    record_reset();
    reset_globals();
    let text = b"[Internet]\nAddress=10.1.1.1\nHost=1\n\0";
    raw_set(1, (text.len() - 1) as i32, text.as_ptr(), text.len() as i32);
    check_from_wchat(b"WCHAT.INI\0".as_ptr() as *mut c_char);
    assert_eq!(cstr(planet_ip_get()), "10.1.1.1");
    assert_eq!(planet_port_get(), 1234);
    assert!(!planet_is_host_get());
    let snap = snapshot_values();
    assert_eq!(snap[27], 0); // Special.IsFromWChat not set on early return
    assert_eq!(unsafe { (*record_get()).RawCtorCalls }, 1);
    assert_eq!(unsafe { (*record_get()).ProfileStringCalls }, 2);

    // Full file read fills Session from [Options]/[Internet]/[Timing].
    record_reset();
    reset_globals();
    let ini = b"[Options]\nHandle=Ace\nColor=3\nSide=1\nCredits=5000\nBases=1\nTiberium=1\nCrates=1\nShadow=5\nBuildLevel=4\nUnitCount=7\nSeed=99\nCapFlag=3\nBuildRate=80\nScenario=Second Mission\nAI=2\n[Internet]\nGameID=4242\nStartTime=777\nHWND=305419896\n[Timing]\nMaxAhead=12\nSendRate=5\n\0";
    ccfile_set(1, ini.as_ptr(), ini.len() as i32);
    scenario_set(0, b"First Mission\0".as_ptr() as *const c_char);
    scenario_set(1, b"Second Mission\0".as_ptr() as *const c_char);
    scenario_set(2, b"Third Mission\0".as_ptr() as *const c_char);
    scenario_count_set(3);
    find_window_set(0xBEEF as *mut std::ffi::c_void);
    assert_eq!(
        read_game_options(b"GAME.INI\0".as_ptr() as *mut c_char),
        1
    );
    let snap = snapshot_values();
    assert_eq!(snap[0], 1); // ScenarioIndex
    assert_eq!(snap[2], 5000); // Credits
    assert_eq!(snap[9], 3); // ColorIdx (PCOLOR_GREEN)
    assert_eq!(snap[10], 3); // House = HOUSE_USSR + 1
    assert_eq!(snap[11], 12); // MaxAhead
    assert_eq!(snap[19], 1); // IsShadowGrow: 5 truncated to one bit
    assert_eq!(snap[22], 1); // IsCaptureTheFlag: 3 truncated to one bit
    assert_eq!(snap[5], 1); // Ghosts set by AIPlayers
    assert_eq!(snap[13], 0); // GameSpeed reset
    assert_eq!(snap[32], 1234); // port untouched by this reader
    assert_eq!(snap[33], 4242); // GameID
    assert_eq!(snap[35], 305419896); // WChatHWND
    assert_eq!(cstr(planet_ip_get()), "206.154.108.87");

    // Unavailable named file is the only 0 return.
    record_reset();
    reset_globals();
    ccfile_set(0, ini.as_ptr(), ini.len() as i32);
    assert_eq!(
        read_game_options(b"GAME.INI\0".as_ptr() as *mut c_char),
        0
    );

    // Host + missing scenario + CS CD not in drive: force, then the
    // recorder Emergency_Exit (RunningAsDLL false), then rescan.
    record_reset();
    reset_globals();
    planet_is_host_set(true);
    let cs_ini = b"[Options]\nHandle=Host\nScenario=Missing Mission\n\0";
    ccfile_set(1, cs_ini.as_ptr(), cs_ini.len() as i32);
    scenario_set(0, b"Alpha Mission\0".as_ptr() as *const c_char);
    scenario_count_set(1);
    expansion_cs_set(1);
    get_cd_index_set(5);
    force_cd_set(0);
    running_as_dll_set(false);
    assert_eq!(
        read_game_options(b"GAME.INI\0".as_ptr() as *mut c_char),
        1
    );
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.ForceCDCalls, 1);
    assert_eq!(rec.ForceCDLastArg, 2);
    assert_eq!(rec.EmergencyExitCalls, 1);
    assert_eq!(rec.EmergencyExitLastCode, 1);
    assert_eq!(rec.ReadScenarioDescriptionsCalls, 1);
    assert_eq!(snapshot_values()[17], 2); // RequiredCD

    // DDE path: name null reads the DDE staging, never the file.
    record_reset();
    reset_globals();
    dde_info_set(b"[Options]\nHandle=DDEPlayer\nCredits=123\0".as_ptr() as *const c_char);
    assert_eq!(read_game_options(std::ptr::null_mut()), 1);
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.CCFileReadCalls, 0);
    assert_eq!(rec.DDEGetInfoCalls, 1);
    assert_eq!(snapshot_values()[2], 123);
}
