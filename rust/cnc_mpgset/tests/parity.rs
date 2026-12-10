//! Parity pins for `REDALERT/MPGSET.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mpgset_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body is live under `#ifdef DVD` (defined in the
//! shipped `DEFINES.H`); the inner `MCIMPEG` blocks stay off, so
//! the file constructor always yields the default (null) device
//! and the dialog list holds only the DirectX Media entry.

use cnc_mpgset::*;
use std::ffi::{c_char, CStr};

const KEY_OKAY: i32 = 100 | 0x8000;
const KEY_TEST: i32 = 101 | 0x8000;
const KEY_CANCEL: i32 = 102 | 0x8000;
const KN_ESC: i32 = 0x1B;
const KN_DOWN: i32 = 0x28;
const KN_RETURN: i32 = 0x0D;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

fn suite_body() {
    unsafe {
        // ctor from name + SetDeviceName.
        record_reset();
        let mut s = Settings::new(c"mpegvideo".as_ptr());
        assert_eq!(cstr(s.get_device_name()), "mpegvideo");
        s.set_device_name(std::ptr::null());
        assert!(s.get_device_name().is_null());
        s.set_device_name(c"avivideo".as_ptr());
        assert_eq!(cstr(s.get_device_name()), "avivideo");
        drop(s);
        assert_eq!((*record_get()).IniGetStringCalls, 0);

        // ctor from file: MCIMPEG off -> always the default device.
        record_reset();
        ini_load_set(1);
        ini_device_set(c"mpegvideo".as_ptr());
        let f = new_file(c"config.ini".as_ptr());
        let s = Settings::from_file(f);
        assert!(s.get_device_name().is_null());
        let snap = snapshot_values(s.raw());
        assert_eq!(snap[3], 1); // IniGetStringCalls
        assert_eq!(snap[4], hash_str("MovieSettings"));
        assert_eq!(snap[5], hash_str("Device"));
        drop(s);
        destroy_file(f);

        record_reset();
        ini_load_set(0);
        ini_device_set(c"mpegvideo".as_ptr());
        let f = new_file(c"config.ini".as_ptr());
        let s = Settings::from_file(f);
        assert!(s.get_device_name().is_null());
        assert_eq!(snapshot_values(s.raw())[3], 0); // Load failed: no Get_String
        drop(s);
        destroy_file(f);

        // Save paths.
        record_reset();
        ini_load_set(1);
        let mut s = Settings::new(c"mpegvideo".as_ptr());
        let f = new_file(c"out.ini".as_ptr());
        assert!(s.save(f));
        let snap = snapshot_values(s.raw());
        assert_eq!(snap[6], 1); // IniPutStringCalls
        assert_eq!(snap[9], hash_str("mpegvideo"));
        assert_eq!(snap[10], 1); // IniSaveCalls
        s.set_device_name(std::ptr::null());
        assert!(s.save(f));
        assert_eq!(snapshot_values(s.raw())[9], hash_str("Default"));
        ini_load_set(0);
        assert!(!s.save(f));
        let snap = snapshot_values(s.raw());
        assert_eq!(snap[6], 2); // unchanged by the failed save
        assert_eq!(snap[10], 2);
        drop(s);
        destroy_file(f);

        // Dialog OKAY: device cleared, "Default" saved to REDALERT.INI.
        record_reset();
        ini_load_set(1);
        let mut s = Settings::new(c"origdev".as_ptr());
        input_set(0, KEY_OKAY);
        s.dialog();
        assert!(s.get_device_name().is_null());
        let snap = snapshot_values(s.raw());
        assert_eq!(snap[40], 1); // RawFileCtorCalls
        assert_eq!(snap[41], hash_str("REDALERT.INI"));
        assert_eq!(snap[9], hash_str("Default"));
        assert_eq!(snap[10], 1);
        assert_eq!(snap[11], 1); // LoadTitleCalls
        assert_eq!(snap[12], 1); // DialogBoxCalls
        assert_eq!(
            (snap[13], snap[14], snap[15], snap[16]),
            (120, 140, 400, 200)
        );
        assert_eq!(snap[18], hash_str("Movie Settings"));
        assert_eq!(snap[19], 1); // FancyCalls
        assert_eq!(snap[20], 102); // TXT_NONE
        assert_eq!(snap[25], 3); // TPF_CENTER|TPF_TEXT
        assert_eq!(snap[30], 2); // MFCDCalls (BTN-UP/BTN-DN)
        assert_eq!(snap[31], hash_str("BTN-DN.SHP"));
        assert_eq!(snap[42], 3); // TextButtonCtorCalls
        assert_eq!(snap[43], 1); // ListCtorCalls
        assert_eq!(snap[44], 3); // AddTailCalls
        assert_eq!(snap[45], 1); // AddItemCalls
        assert_eq!(snap[46], hash_str("DirectX Media (Default)"));
        assert_eq!(snap[28], 1); // KeyboardClearCalls (init only)
        assert_eq!(snap[26], 1); // HideMouseCalls
        assert_eq!(snap[27], 1); // ShowMouseCalls
        assert_eq!(snap[32], 1); // CallBackCalls
        assert_eq!(snap[38], 1); // InputCalls
        drop(s);

        // Dialog ESC: original device restored, nothing saved.
        record_reset();
        ini_load_set(1);
        let mut s = Settings::new(c"origdev".as_ptr());
        input_set(0, KN_ESC);
        s.dialog();
        assert_eq!(cstr(s.get_device_name()), "origdev");
        let snap = snapshot_values(s.raw());
        assert_eq!(snap[40], 0);
        assert_eq!(snap[6], 0);
        drop(s);

        // Dialog TEST then OKAY: test clears + fades + queues CRUS theme.
        record_reset();
        ini_load_set(1);
        let mut s = Settings::new(c"origdev".as_ptr());
        input_set(0, KEY_TEST);
        input_set(1, KEY_OKAY);
        s.dialog();
        assert!(s.get_device_name().is_null());
        let snap = snapshot_values(s.raw());
        assert_eq!(snap[33], 1); // ThemeFadeCalls
        assert_eq!(snap[34], 1); // QueueSongCalls
        assert_eq!(snap[35], 1); // LastSong = THEME_CRUS
        assert_eq!(snap[36], 1); // VisibleClearCalls
        assert_eq!(snap[28], 2); // KeyboardClearCalls (init + test)
        assert_eq!(snap[11], 2); // LoadTitleCalls (redraw after test)
        assert_eq!(snap[32], 2); // CallBackCalls
        assert_eq!(snap[10], 1); // saved on OKAY
        drop(s);

        // DOWN + RETURN (acts as TEST) + ESC: original restored.
        record_reset();
        ini_load_set(1);
        let mut s = Settings::new(c"origdev".as_ptr());
        input_set(0, KN_DOWN);
        input_set(1, KN_RETURN);
        input_set(2, KN_ESC);
        s.dialog();
        assert_eq!(cstr(s.get_device_name()), "origdev");
        let snap = snapshot_values(s.raw());
        assert_eq!(snap[33], 1);
        assert_eq!(snap[38], 3);
        drop(s);

        // SurfacesRestored is consumed (cleared) on the first pass.
        record_reset();
        ini_load_set(1);
        surfaces_set(1);
        let mut s = Settings::new(std::ptr::null());
        input_set(0, KEY_CANCEL);
        s.dialog();
        assert_eq!(snapshot_values(s.raw())[47], 0);
        drop(s);
    }
}

#[test]
fn mpgset_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}
