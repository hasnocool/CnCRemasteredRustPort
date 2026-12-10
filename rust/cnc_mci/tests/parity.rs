//! Parity pins for `REDALERT/MCI.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mci_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted MCI recorder.
//!
//! The shipped body sits under `#ifdef MCIMPEG` (commented out in
//! the shipped `DEFINES.H`); the stub header defines it, per the
//! assignment, so the shipped body is what runs here. Command and
//! capability constants below are the stub header's values (both
//! sides share that header).

use cnc_mci::*;
use std::ffi::{c_char, c_void, CStr};
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

const MCI_SYSINFO: u32 = 0x0904;
const MCI_INFO: u32 = 0x0905;
const MCI_GETDEVCAPS: u32 = 0x0906;
const MCI_CLOSE: u32 = 0x0804;
const CAP_DEVICE_TYPE: u64 = 1;
const CAP_CAN_PLAY: u64 = 3;
const CAP_USES_FILES: u64 = 9;

fn reset() {
    record_reset();
}

fn cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
}

fn buf_str(b: &[c_char]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..end].iter().map(|&c| c as u8 as char).collect()
}

#[test]
fn count_name_product() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut m = Mci::new();
        sysinfo_set(0, 3);
        device_name_set(1, c"mpegvideo".as_ptr());
        device_name_set(2, c"avivideo".as_ptr());

        assert_eq!(m.get_device_count(), 3);
        let rec = &*record_get();
        assert_eq!(rec.LastCommand, MCI_SYSINFO);
        assert_eq!(rec.LastDevice, u32::MAX); // MCI_ALL_DEVICE_ID
        assert_eq!(rec.SysinfoRetSize, 4); // sizeof(count)

        let mut buf = [0 as c_char; 64];
        assert!(m.get_device_name(2, buf.as_mut_ptr()));
        assert_eq!(buf_str(&buf), "avivideo");
        assert_eq!(rec.SysinfoNumber, 2);
        assert_eq!(rec.SysinfoRetSize, 63);

        info_set(0, c"Super Product".as_ptr());
        let mut buf2 = [0 as c_char; 64];
        assert!(m.get_product_name(55, buf2.as_mut_ptr()));
        assert_eq!(buf_str(&buf2), "Super Product");
        assert_eq!(rec.LastCommand, MCI_INFO);
        assert_eq!(rec.LastDevice, 55);

        // Failures: count collapses to 0, name/product report false.
        sysinfo_set(7, 0);
        assert_eq!(m.get_device_count(), 0);
        assert!(!m.get_device_name(1, buf.as_mut_ptr()));
        info_set(8, c"Super Product".as_ptr());
        assert!(!m.get_product_name(55, buf2.as_mut_ptr()));
    }
}

#[test]
fn open_close_capability() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut m = Mci::new();

        open_set(0, 55);
        assert_eq!(m.open_device(c"mpegvideo".as_ptr()), 55);
        open_set(4, 55);
        assert_eq!(m.open_device(c"mpegvideo".as_ptr()), 0);

        caps_set(0, CAP_CAN_PLAY as u32, 1);
        let mut result: u64 = 999;
        assert!(m.get_capability(55, CAP_CAN_PLAY, &mut result));
        assert_eq!(result, 1);
        assert_eq!((*record_get()).LastCommand, MCI_GETDEVCAPS);
        assert_eq!((*record_get()).CapsCalls, 1);

        caps_set(6, CAP_CAN_PLAY as u32, 1);
        assert!(!m.get_capability(55, CAP_CAN_PLAY, &mut result));
        assert_eq!(result, 1); // untouched on failure

        // CloseDevice(0) sends nothing; CloseDevice(id) sends MCI_CLOSE.
        close_set(0);
        let sends = (*record_get()).SendCalls;
        m.close_device(0);
        assert_eq!((*record_get()).SendCalls, sends);
        m.close_device(55);
        assert_eq!((*record_get()).SendCalls, sends + 1);
        assert_eq!((*record_get()).LastCommand, MCI_CLOSE);
        assert_eq!((*record_get()).LastDevice, 55);
    }
}

#[test]
fn device_type_names() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    let mut m = Mci::new();
    // Stub MCI_DEVTYPE_* ids 1..=11 in table order.
    let want = [
        "Animation",
        "CD Audio",
        "DAT",
        "Digital Video",
        "Other",
        "Overlay",
        "Scanner",
        "MIDI Sequencer",
        "VCR",
        "VideoDisc",
        "Wave Audio",
    ];
    for (i, w) in want.iter().enumerate() {
        assert_eq!(cstr(m.get_device_type_name((i + 1) as u64)), *w);
    }
    assert!(m.get_device_type_name(0).is_null());
    assert!(m.get_device_type_name(999).is_null());
}

#[test]
fn device_description_full_and_failures() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut m = Mci::new();
        let mut caps: MCIDevice = std::mem::zeroed();

        open_set(0, 55);
        info_set(0, c"Prod X".as_ptr());
        caps_set(0, CAP_DEVICE_TYPE as u32, 4); // stub DIGITAL_VIDEO id
        caps_set(0, 2, 0); // CAN_EJECT
        caps_set(0, CAP_CAN_PLAY as u32, 1);
        caps_set(0, 4, 0); // CAN_RECORD
        caps_set(0, 5, 1); // CAN_SAVE
        caps_set(0, 6, 1); // COMPOUND_DEVICE -> usesDevElem
        caps_set(0, 7, 1); // HAS_AUDIO
        caps_set(0, 8, 0); // HAS_VIDEO
        caps_set(0, CAP_USES_FILES as u32, 1);
        close_set(0);

        assert!(m.get_device_description(c"mpegvideo".as_ptr(), &mut caps));
        assert_eq!(buf_str(&caps.name), "mpegvideo");
        assert_eq!(buf_str(&caps.description), "Prod X");
        assert_eq!(caps.type_, 4);
        assert!(!caps.canEject);
        assert!(caps.canPlay);
        assert!(!caps.canRecord);
        assert!(caps.canSave);
        assert!(caps.usesDevElem);
        assert!(caps.hasAudio);
        assert!(!caps.hasVideo);
        assert!(caps.reqElemFile);
        // 1 open + 1 info + 9 caps + 1 close.
        assert_eq!((*record_get()).CapsCalls, 9);
        assert_eq!((*record_get()).LastCommand, MCI_CLOSE);

        // Open failure: name is still copied, everything else untouched.
        let mut caps2: MCIDevice = std::mem::zeroed();
        open_set(3, 55);
        assert!(!m.get_device_description(c"nope".as_ptr(), &mut caps2));
        assert_eq!(buf_str(&caps2.name), "nope");
        assert_eq!(caps2.type_, 0);
        assert!(!caps2.canPlay);

        // Capability failure: still returns true, caps stay zeroed,
        // but the product description was fetched.
        let mut caps3: MCIDevice = std::mem::zeroed();
        open_set(0, 55);
        caps_set(6, CAP_CAN_PLAY as u32, 1);
        assert!(m.get_device_description(c"mpegvideo".as_ptr(), &mut caps3));
        assert_eq!(buf_str(&caps3.description), "Prod X");
        assert_eq!(caps3.type_, 0);
        assert!(!caps3.canPlay);
    }
}

static ENUM_NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ENUM_STOP: Mutex<i64> = Mutex::new(0);

unsafe fn enum_cb(d: *mut MCIDevice, _ctx: *mut c_void) -> bool {
    let name = buf_str(&(*d).name);
    let mut names = ENUM_NAMES.lock().unwrap();
    names.push(name);
    let stop = *ENUM_STOP.lock().unwrap();
    stop == 0 || (names.len() as i64) < stop
}

#[test]
fn enumerate_devices_paths() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut m = Mci::new();
        sysinfo_set(0, 2);
        device_name_set(1, c"dev-one".as_ptr());
        device_name_set(2, c"dev-two".as_ptr());
        open_set(0, 55);
        info_set(0, c"Prod".as_ptr());
        caps_set(0, CAP_CAN_PLAY as u32, 1);
        close_set(0);

        ENUM_NAMES.lock().unwrap().clear();
        *ENUM_STOP.lock().unwrap() = 0;
        assert!(m.enumerate_devices(Some(enum_cb), std::ptr::null_mut()));
        assert_eq!(
            *ENUM_NAMES.lock().unwrap(),
            vec!["dev-one".to_string(), "dev-two".to_string()]
        );

        // Callback returning false stops after the first device,
        // but EnumerateDevices still returns true.
        ENUM_NAMES.lock().unwrap().clear();
        *ENUM_STOP.lock().unwrap() = 1;
        assert!(m.enumerate_devices(Some(enum_cb), std::ptr::null_mut()));
        assert_eq!(ENUM_NAMES.lock().unwrap().len(), 1);

        // Zero devices: no callbacks, still true.
        sysinfo_set(0, 0);
        ENUM_NAMES.lock().unwrap().clear();
        *ENUM_STOP.lock().unwrap() = 0;
        assert!(m.enumerate_devices(Some(enum_cb), std::ptr::null_mut()));
        assert!(ENUM_NAMES.lock().unwrap().is_empty());
    }
}
