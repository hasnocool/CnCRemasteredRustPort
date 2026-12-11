// Parity vs shipped TIBERIANDAWN/AADATA.CPP table (values read off source).
use cnc_aadata_td::*;
use std::ffi::CString;
use std::sync::Mutex;

/// Process-global state (`init`, resolution factor, last theater); every
/// global-touching test holds this serial lock.
static SERIAL: Mutex<()> = Mutex::new(());
fn snap(t: i32) -> [i64; 45] {
    init();
    unsafe { snapshot(as_reference(t as AircraftType)) }
}
#[test]
fn counts_and_names() {
    let _guard = SERIAL.lock().unwrap();
    assert_eq!(AircraftType_AIRCRAFT_COUNT, 5);
    let names = ["TRAN", "A10", "HELI", "C17", "ORCA"];
    for (i, n) in names.iter().enumerate() {
        let p = unsafe { as_reference(i as AircraftType) };
        let ini = unsafe { std::ffi::CStr::from_ptr((*p).IniName.as_ptr()) }
            .to_str()
            .unwrap();
        assert_eq!(ini, *n);
    }
}
#[test]
fn from_name_cases() {
    let _guard = SERIAL.lock().unwrap();
    init();
    for (s, want) in [
        ("TRAN", 0),
        ("A10", 1),
        ("HELI", 2),
        ("C17", 3),
        ("ORCA", 4),
        ("tran", 0),
        ("XXXX", -1),
        ("", -1),
    ] {
        let c = CString::new(s).unwrap();
        assert_eq!(from_name(c.as_ptr()) as i32, want, "{s}");
    }
    assert_eq!(from_name(std::ptr::null()) as i32, -1);
}
#[test]
fn shipped_table_fields() {
    let _guard = SERIAL.lock().unwrap();
    // enum order: TRANSPORT, A10, HELICOPTER, CARGO, ORCA
    let expect: [(usize, i64); 0] = [];
    let _ = expect;
    let t = snap(0);
    assert_eq!((t[0], t[24], t[10], t[31], t[34]), (95, 1500, 90, 0, -1));
    assert_eq!((t[22], t[38], t[39], t[37], t[36]), (1, 1, 1, 1, 0));
    assert_eq!((t[26], t[25], t[27], t[32], t[30]), (6, 98, 512, 1019, 30));
    assert_eq!((t[28], t[29], t[9], t[41]), (0, 80, 2, 5));
    let a = snap(1);
    assert_eq!((a[0], a[24], a[10], a[31], a[34]), (96, 800, 60, 3, 19));
    assert_eq!((a[28], a[29], a[32], a[36], a[38]), (360, 1, 1019, 1, 0));
    assert_eq!((a[26], a[25], a[20], a[3]), (99, 0, 0, 0));
    let h = snap(2);
    assert_eq!((h[0], h[24], h[10], h[31], h[34]), (108, 1200, 125, 15, 1));
    assert_eq!((h[28], h[32], h[13], h[18], h[9]), (32, 1018, 1, 1, 3));
    let c = snap(3);
    assert_eq!((c[0], c[24], c[10], c[34]), (97, 800, 25, -1));
    assert_eq!((c[22], c[36], c[4], c[32]), (1, 1, 0, 1019));
    let o = snap(4);
    assert_eq!((o[0], o[24], o[10], o[31], o[34]), (109, 1200, 125, 6, 4));
    assert_eq!((o[28], o[32], o[13], o[9], o[41]), (32, 1017, 1, 3, 4));
    for i in 0..5 {
        let s = snap(i);
        assert_eq!(s[40], i as i64);
        assert_eq!(s[42], 13); // MISSION_HUNT
        assert_eq!(s[43], 6); // RTTI_AIRCRAFTTYPE
        assert_eq!(s[8], 1); // IsSentient
        assert_eq!(s[2], 1); // IsStealthy
        assert_eq!(s[21], 1); // IsCrew
        assert_eq!(s[35], -1); // Secondary WEAPON_NONE
    }
}
#[test]
fn derived_values() {
    let _guard = SERIAL.lock().unwrap();
    init();
    let costs = [13, 10, 8, 26, 8];
    for i in 0..5 {
        let p = unsafe { as_reference(i as AircraftType) };
        assert_eq!(unsafe { repair_cost(p) }, costs[i as usize]);
        assert_eq!(unsafe { repair_step(p) }, 2);
        assert_eq!(unsafe { max_pips(p) }, 5);
        let (mut w, mut h) = (0, 0);
        unsafe { dimensions(p, &mut w, &mut h) };
        assert_eq!((w, h), (21, 20));
    }
}
#[test]
fn lists() {
    let _guard = SERIAL.lock().unwrap();
    init();
    let p = unsafe { as_reference(0 as AircraftType) };
    let occ = unsafe { std::slice::from_raw_parts(occupy_list(p), 2) };
    assert_eq!(occ, &[0, 32767]);
    let ovl = unsafe { std::slice::from_raw_parts(overlap_list(p), 9) };
    assert_eq!(ovl, &[-127, -128, -129, -1, 1, 127, 128, 129, 32767]);
}
#[test]
fn one_time_and_init() {
    let _guard = SERIAL.lock().unwrap();
    init();
    set_resolution_factor(0);
    one_time();
    for i in 0..5 {
        let p = unsafe { as_reference(i as AircraftType) };
        assert_ne!(unsafe { (*p).CameoData }, std::ptr::null());
        assert_ne!(unsafe { (*p).ImageData }, std::ptr::null());
    }
    assert_ne!(lrotor_data(), 0);
    assert_ne!(rrotor_data(), 0);
    assert_ne!(lrotor_data(), rrotor_data());
    set_last_theater(AircraftType_AIRCRAFT_TRANSPORT as TheaterType);
    set_resolution_factor(1);
    set_last_theater(TheaterType_THEATER_DESERT);
    init_theater(TheaterType_THEATER_WINTER);
    assert_eq!(last_theater(), TheaterType_THEATER_DESERT);
}
#[test]
fn create_one_of_records() {
    let _guard = SERIAL.lock().unwrap();
    init();
    reset_recorder();
    let p = unsafe { as_reference(2 as AircraftType) };
    let _ = unsafe { create_one_of(p, HousesType_HOUSE_GOOD) };
    assert_eq!((rec_type(), rec_house()), (2, 0));
}
