//! Parity pins for `REDALERT/MCIMOVIE.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mcimovie_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted MCI recorder.
//!
//! The shipped body sits under `#ifdef MCIMPEG` (commented out in
//! the shipped `DEFINES.H`); the stub header defines it, per the
//! assignment, so the shipped body is what runs here.

use cnc_mcimovie::*;
use std::ffi::{c_char, c_void, CStr};
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

const MAINWIN: *mut c_void = 0x1234 as *mut c_void;
const PLAYWIN: *mut c_void = 0x5678 as *mut c_void;

fn reset() {
    record_reset();
}

fn cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

fn open_ok(m: &mut Movie) -> bool {
    open_set(0, 77);
    where_set(0, 10, 20, 110, 70);
    break_set(0);
    m.open(c"movie.mpg".as_ptr(), std::ptr::null())
}

#[test]
fn point_rect_win32_sizes() {
    assert_eq!(std::mem::size_of::<tagPOINT>(), 8);
    assert_eq!(std::mem::size_of::<tagRECT>(), 16);
    assert_eq!(
        std::mem::size_of::<tagPOINT>(),
        std::mem::size_of::<(i32, i32)>()
    );
}

#[test]
fn ctor_and_inactive_ops() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    let mut m = Movie::new(MAINWIN);
    let r = unsafe { &*m.raw() };
    assert_eq!(r.mMainWindow, MAINWIN);
    assert!(r.mMCIWindow.is_null());
    assert!(r.mName.is_null());
    assert_eq!(r.mDeviceID, 0);
    assert_eq!(r.mWidth, 0);
    assert_eq!(r.mHeight, 0);
    assert_eq!(m.get_width(), 0);
    assert_eq!(m.get_height(), 0);

    // Pause/Close/Play on a closed device fail without any MCI call.
    assert!(!m.pause());
    assert!(!m.close());
    assert!(!m.play(PLAYWIN));
    assert_eq!(unsafe { (*record_get()).SendCalls }, 0);
}

#[test]
fn open_success_default_device() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    let mut m = Movie::new(MAINWIN);
    assert!(open_ok(&mut m));
    let r = unsafe { &*m.raw() };
    assert_eq!(r.mDeviceID, 77);
    assert_eq!(r.mWidth, 100); // rect right-left = 110-10
    assert_eq!(r.mHeight, 50); // 70-20
    assert_eq!(cstr(r.mName), "movie.mpg");
    // Null device argument defaults to "mpegvideo" (shipped literal).
    assert_eq!(cstr(r.mOpenParm.lpstrDeviceType), "mpegvideo");
    assert_eq!(cstr(r.mOpenParm.lpstrElementName), "movie.mpg");
    assert_eq!(r.mOpenParm.dwCallback, 0);
    assert_eq!(m.get_width(), 100);
    assert_eq!(m.get_height(), 50);
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.SendCalls, 3); // OPEN, WHERE, BREAK (Close was a no-op)
    assert_eq!(rec.LastCommand, 0x080B); // MCI_BREAK
    assert_eq!(rec.LastDevice, 77);
    assert_eq!(rec.GetErrorStringCalls, 0);
}

#[test]
fn open_failures() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut m = Movie::new(MAINWIN);
        let r = &mut *m.raw();

        // MCI_OPEN failure: error string fetched, device id not latched.
        open_set(5, 77);
        assert!(!m.open(c"bad.mpg".as_ptr(), c"mpegvideo".as_ptr()));
        assert_eq!(r.mDeviceID, 0);
        assert_eq!(cstr(r.mName), "bad.mpg");
        assert_eq!((*record_get()).SendCalls, 1);
        assert_eq!((*record_get()).GetErrorStringCalls, 1);
        assert_eq!((*record_get()).LastErrorCode, 5);
        assert_eq!(cstr((*record_get()).LastErrorText.as_ptr()), "MCIERR 5");

        // MCI_WHERE failure: device id already latched, size stays 0.
        open_set(0, 77);
        where_set(9, 0, 0, 10, 10);
        assert!(!m.open(c"bad2.mpg".as_ptr(), std::ptr::null()));
        assert_eq!(r.mDeviceID, 77);
        assert_eq!(r.mWidth, 0);
        assert_eq!((*record_get()).LastErrorCode, 9);

        // MCI_BREAK failure is reported but Open still returns true.
        where_set(0, 0, 0, 64, 48);
        break_set(8);
        close_set(0);
        let errs_before = (*record_get()).GetErrorStringCalls;
        assert!(m.open(c"ok.mpg".as_ptr(), std::ptr::null()));
        assert_eq!(r.mWidth, 64);
        assert_eq!(r.mHeight, 48);
        assert_eq!((*record_get()).GetErrorStringCalls, errs_before + 1);
        assert_eq!((*record_get()).LastErrorCode, 8);
    }
}

#[test]
fn pause_close_paths() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut m = Movie::new(MAINWIN);
        assert!(open_ok(&mut m));

        pause_set(0);
        assert!(m.pause());
        assert_eq!((*record_get()).LastCommand, 0x0809); // MCI_PAUSE

        pause_set(3);
        assert!(!m.pause());

        // Close failure still clears the device id (shipped order).
        close_set(4);
        assert!(!m.close());
        assert_eq!((*m.raw()).mDeviceID, 0);
        assert_eq!((*record_get()).LastErrorCode, 4);
        // And a second Close is the inactive no-op.
        let sends = (*record_get()).SendCalls;
        assert!(!m.close());
        assert_eq!((*record_get()).SendCalls, sends);
    }
}

#[test]
fn play_paths() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut m = Movie::new(MAINWIN);
        assert!(open_ok(&mut m));
        let r = &mut *m.raw();

        // Attach failure: Play still returns true, nothing played.
        window_set(2);
        let sends = (*record_get()).SendCalls;
        assert!(m.play(PLAYWIN));
        assert_eq!(r.mMCIWindow, PLAYWIN);
        assert_eq!((*record_get()).SendCalls, sends + 1); // WINDOW only
        assert_eq!((*record_get()).LastCommand, 0x0902); // MCI_WINDOW

        // Size failure (MCI_PUT): returns true, still nothing played.
        window_set(0);
        client_rect_set(0, 0, 320, 240);
        screen_offset_set(5, 7);
        put_set(1);
        assert!(m.play(PLAYWIN));
        assert_eq!((*record_get()).GetClientRectCalls, 1);
        assert_eq!((*record_get()).ClientToScreenCalls, 2);
        assert_eq!((*record_get()).LastCommand, 0x0903); // MCI_PUT
        assert_eq!(r.mDeviceID, 77);

        // Play-send failure: returns false, device left open.
        put_set(0);
        play_set(6);
        assert!(!m.play(PLAYWIN));
        assert_eq!(r.mDeviceID, 77);
        assert_eq!(r.mPlayParm.dwCallback, 0);

        // Success: plays, then Close() runs inside Play.
        play_set(0);
        close_set(0);
        assert!(m.play(PLAYWIN));
        assert_eq!(r.mDeviceID, 0);
        assert_eq!(r.mMCIWindow, PLAYWIN);
    }
}

#[test]
fn get_width_gated_on_device() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    let m = Movie::new(MAINWIN);
    let r = unsafe { &mut *m.raw() };
    r.mWidth = 640;
    r.mHeight = 480;
    // No device: shipped getters return 0 regardless of stored size.
    assert_eq!(m.get_width(), 0);
    assert_eq!(m.get_height(), 0);
    r.mDeviceID = 9;
    assert_eq!(m.get_width(), 640);
    assert_eq!(m.get_height(), 480);
}

#[test]
fn reopen_replaces_name_and_drop_closes() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        close_set(0);
        {
            let mut m = Movie::new(MAINWIN);
            assert!(open_ok(&mut m));
            assert_eq!(cstr((*m.raw()).mName), "movie.mpg");
            // Re-open: Close() runs first, old name freed and replaced.
            where_set(0, 0, 0, 32, 32);
            break_set(0);
            assert!(m.open(c"second.mpg".as_ptr(), c"avi".as_ptr()));
            assert_eq!(cstr((*m.raw()).mName), "second.mpg");
            assert_eq!(cstr((*m.raw()).mOpenParm.lpstrDeviceType), "avi");
            assert_eq!((*m.raw()).mWidth, 32);
        }
        // Drop ran Close() on the still-open device.
        assert_eq!((*record_get()).LastCommand, 0x0804); // MCI_CLOSE
    }
}
