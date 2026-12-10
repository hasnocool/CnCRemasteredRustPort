// Parity tests for REDALERT/HDATA.CPP.
//
// Every expectation is read off the shipped source, with the line cited. The
// shipped values are the whole risk: a carried-over shape still compiles, so
// the twenty objects, their remap identity and the INI replacement are pinned.
use cnc_hdata::*;
use std::ffi::CStr;

fn c(text: &'static [u8]) -> &'static CStr {
    CStr::from_bytes_with_nul(text).unwrap()
}

#[test]
fn the_type_layouts_are_the_shipped_ones() {
    // TYPE.H:50-107 and :102-179 with _MAX_EXT 256.
    assert_eq!(std::mem::size_of::<AbstractTypeClass>(), 36);
    assert_eq!(std::mem::size_of::<HouseTypeClass>(), 332);
    assert_eq!(MAX_EXT, 256);
    assert_eq!(HOUSE_COUNT, 20);
    assert_eq!(PCOLOR_COUNT, 11);
    assert_eq!(RTTI_HOUSETYPE, 12);
}

#[test]
fn the_twenty_house_objects_carry_the_shipped_fields() {
    // HDATA.CPP:48-240, in HOUSE_SPAIN..MULTI8 order.
    ensure_init();
    let names = [
        "Spain", "Greece", "USSR", "England", "Ukraine", "Germany", "France", "Turkey", "GoodGuy",
        "BadGuy", "Neutral", "Special", "Multi1", "Multi2", "Multi3", "Multi4", "Multi5", "Multi6",
        "Multi7", "Multi8",
    ];
    let full = [
        371, 374, 372, 369, 373, 370, 375, 376, 458, 459, 21, 22, 21, 21, 21, 21, 21, 21, 21, 21,
    ];
    let suffixes = [
        &b"SPN"[..],
        &b"GRE"[..],
        &b"RED"[..],
        &b"ENG"[..],
        &b"UKA"[..],
        &b"GER"[..],
        &b"FRA"[..],
        &b"TRK"[..],
        &b"GDI"[..],
        &b"NOD"[..],
        &b"CIV"[..],
        &b"JP"[..],
        &b"MP1"[..],
        &b"MP2"[..],
        &b"MP3"[..],
        &b"MP4"[..],
        &b"MP5"[..],
        &b"MP6"[..],
        &b"MP7"[..],
        &b"MP8"[..],
    ];
    let colors = [0, 1, 2, 3, 4, 6, 5, 7, 1, 2, 0, 0, 0, 1, 2, 3, 4, 6, 5, 7];
    let prefixes = b"SGUEKGFTGBCJMMMMMMMM";
    for (i, name) in names.iter().enumerate() {
        let h = as_reference(i as i32);
        assert_eq!(h.House as i32, i as i32, "house {i}");
        assert_eq!(ini_name(i as i32), name.as_bytes(), "ini name {i}");
        assert_eq!(h.FullName, full[i], "full name {i}");
        assert_eq!(suffix(i as i32), suffixes[i], "suffix {i}");
        assert_eq!(h.Lemon, 0);
        assert_eq!(h.RemapColor as i32, colors[i], "remap colour {i}");
        assert_eq!(h.Prefix as u8, prefixes[i], "prefix {i}");
        assert_eq!(biases(i as i32), [1; 7], "biases {i}");
    }
}

#[test]
fn every_house_points_at_the_remap_table_for_its_colour() {
    // HDATA.CPP:489-492; the stub's eleven tables carry colour+1 in byte 0.
    ensure_init();
    for i in 0..HOUSE_COUNT {
        let color = as_reference(i as i32).RemapColor as i32;
        assert_eq!(remap_table(i as i32)[0] as i32, color + 1, "house {i}");
    }
}

#[test]
fn from_name_is_case_insensitive_and_unknown_is_house_none() {
    // HDATA.CPP:416-433.
    ensure_init();
    assert_eq!(from_name(c(b"England\0")), 3);
    assert_eq!(from_name(c(b"germany\0")), 5);
    assert_eq!(from_name(c(b"USSR\0")), 2);
    assert_eq!(from_name(c(b"GoodGuy\0")), 8);
    assert_eq!(from_name(c(b"BadGuy\0")), 9);
    assert_eq!(from_name(c(b"Neutral\0")), 10);
    assert_eq!(from_name(c(b"Special\0")), 11);
    assert_eq!(from_name(c(b"Multi8\0")), 19);
    assert_eq!(from_name(c(b"nope\0")), -1);
}

#[test]
fn read_ini_replaces_all_seven_biases_when_present() {
    // HDATA.CPP:510-522.
    let mut ini = new_ini();
    ini_put(&mut ini, c(b"GoodGuy\0"), c(b"Firepower\0"), 0x00018000);
    ini_put(&mut ini, c(b"GoodGuy\0"), c(b"Groundspeed\0"), 0x00020000);
    ini_put(&mut ini, c(b"GoodGuy\0"), c(b"Airspeed\0"), 0x00008000);
    ini_put(&mut ini, c(b"GoodGuy\0"), c(b"Armor\0"), 0x00010000);
    ini_put(&mut ini, c(b"GoodGuy\0"), c(b"ROF\0"), 0x0000C000);
    ini_put(&mut ini, c(b"GoodGuy\0"), c(b"Cost\0"), 0x00014000);
    ini_put(&mut ini, c(b"GoodGuy\0"), c(b"BuildTime\0"), 0x00004000);
    let (present, values) = read_ini(8, &mut ini);
    assert!(present);
    assert_eq!(
        values,
        [0x18000, 0x20000, 0x8000, 0x10000, 0xC000, 0x14000, 0x4000]
    );

    // An absent section keeps every default and answers false.
    let mut none = new_ini();
    let (present, values) = read_ini(8, &mut none);
    assert!(!present);
    assert_eq!(values, [1; 7]);
}

#[test]
fn one_time_is_the_shipped_no_op() {
    // HDATA.CPP:450-452.
    ensure_init();
    one_time();
    one_time();
    assert_eq!(from_name(c(b"Spain\0")), 0);
}
