// read off the shipped function, not guessed
//
// `TIBERIANDAWN/HDATA.CPP:48-315`, `TYPE.H:137-225`, with the enumerations
// read off `DEFINES.H:655-697`, the text ids off `CONQUER.H:49-52` and the
// remap bytes off `CONST.CPP:294-427`. The ten statics, `From_Name`,
// `One_Time` and `As_Reference` are pinned to the shipped values; the
// differential harness compares the same values against the C++ side.

use std::ffi::{c_char, CStr, CString};

use cnc_hdata_td::*;

fn text(value: &str) -> CString {
    CString::new(value).unwrap()
}

fn suffix(house: &HouseTypeClass) -> String {
    let bytes: Vec<u8> = house
        .Suffix
        .iter()
        .map(|b| *b as u8)
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8(bytes).unwrap()
}

fn ini_name(house: &HouseTypeClass) -> String {
    unsafe { CStr::from_ptr(house.IniName) }
        .to_str()
        .unwrap()
        .to_owned()
}

fn house(index: i32) -> &'static HouseTypeClass {
    unsafe { &*as_reference(index) }
}

#[test]
fn the_enumerations_are_the_shipped_values() {
    assert_eq!(HOUSE_COUNT, 10);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_BAD, 1);
    assert_eq!(HousesType_HOUSE_NEUTRAL, 2);
    assert_eq!(HousesType_HOUSE_JP, 3);
    assert_eq!(HousesType_HOUSE_MULTI1, 4);
    assert_eq!(HousesType_HOUSE_MULTI6, 9);
    assert_eq!(HousesType_HOUSE_FIRST, HousesType_HOUSE_GOOD);

    assert_eq!(PlayerColorType_REMAP_NONE, -1);
    assert_eq!(REMAP_GOLD, PlayerColorType_REMAP_GOLD as i32);
    assert_eq!(REMAP_LTBLUE, PlayerColorType_REMAP_LTBLUE as i32);
    assert_eq!(REMAP_RED, PlayerColorType_REMAP_RED as i32);
    assert_eq!(REMAP_GREEN, PlayerColorType_REMAP_GREEN as i32);
    assert_eq!(REMAP_ORANGE, PlayerColorType_REMAP_ORANGE as i32);
    assert_eq!(REMAP_BLUE, PlayerColorType_REMAP_BLUE as i32);
}

#[test]
fn the_layout_is_the_shipped_field_order() {
    // House 1 + padding 7, IniName 8, FullName 4, Suffix 4, Lemon 4,
    // Color 1, BrightColor 1, padding 6, RemapTable 8, RemapColor 1,
    // Prefix 1, padding 2, seven 4-byte biases: 72 bytes.
    assert_eq!(std::mem::size_of::<HouseTypeClass>(), 72);
    assert_eq!(cnc_hdata_td_sizeof_house(), 72);
}

#[test]
fn the_ten_static_houses_are_the_shipped_table() {
    // house, INI name, full name, suffix, lemon, colour, bright colour,
    // remap colour, remap table identity, voice prefix. `One_Time` has run,
    // so `HouseJP` carries COLOR_BAD 123 / COLOR_BRIGHT_BAD 127.
    let expected = [
        (0, "GoodGuy", 33, "GDI", 180u8, 176u8, 0, 0, b'G'),
        (1, "BadGuy", 34, "NOD", 123, 127, 1, 5, b'B'),
        (2, "Neutral", 35, "CIV", 205, 202, 0, 6, b'C'),
        (3, "Special", 36, "JP", 123, 127, 0, 6, b'J'),
        (4, "Multi1", 35, "MP1", 205, 202, 1, 5, b'M'),
        (5, "Multi2", 35, "MP2", 205, 202, 4, 3, b'M'),
        (6, "Multi3", 35, "MP3", 205, 202, 3, 4, b'M'),
        (7, "Multi4", 35, "MP4", 205, 202, 5, 2, b'M'),
        (8, "Multi5", 35, "MP5", 205, 202, 0, 0, b'M'),
        (9, "Multi6", 35, "MP6", 205, 202, 2, 1, b'M'),
    ];

    for (index, name, full, ext, color, bright, remap_color, table, prefix) in
        expected
    {
        let object = house(index);
        assert_eq!(object.House as i32, index);
        assert_eq!(ini_name(object), name);
        assert_eq!(object.FullName, full);
        assert_eq!(suffix(object), ext);
        assert_eq!(object.Lemon, 0);
        assert_eq!(object.Color, color);
        assert_eq!(object.BrightColor, bright);
        assert_eq!(object.RemapColor as i32, remap_color);
        assert_eq!(object.RemapTable, remap_table(table as i32));
        assert_eq!(object.Prefix as u8, prefix);
        assert_eq!(object.FirepowerBias, 1.0);
        assert_eq!(object.GroundspeedBias, 1.0);
        assert_eq!(object.AirspeedBias, 1.0);
        assert_eq!(object.ArmorBias, 1.0);
        assert_eq!(object.ROFBias, 1.0);
        assert_eq!(object.CostBias, 1.0);
        assert_eq!(object.BuildSpeedBias, 1.0);
    }
}

#[test]
fn the_remap_tables_are_the_shipped_bytes() {
    // `CONST.CPP:294-427`: the coloured tables differ only in the 176..191
    // window; Gold and None are the identity.
    let at_180 = [180u8, 122, 136, 29, 159, 204, 180];
    for (id, value) in at_180.iter().enumerate() {
        let table = remap_data(id as i32).expect("a shipped table id");
        assert_eq!(table[180], *value);
        assert_eq!(cnc_hdata_td_remap_table(id as i32), table.as_ptr());
    }
    assert!(remap_data(7).is_none());
    assert!(cnc_hdata_td_remap_table(-1).is_null());
}

#[test]
fn from_name_is_case_insensitive_and_unknown_is_none() {
    for (name, expected) in [
        ("GoodGuy", 0),
        ("goodguy", 0),
        ("BADGUY", 1),
        ("Neutral", 2),
        ("Special", 3),
        ("MULTI6", 9),
        ("nope", -1),
    ] {
        let value = text(name);
        assert_eq!(unsafe { from_name(value.as_ptr()) }, expected, "{name}");
    }
    assert_eq!(unsafe { from_name(std::ptr::null()) }, -1);
}

#[test]
fn as_reference_is_the_pointers_table() {
    for index in 0..HOUSE_COUNT {
        let first = unsafe { as_reference(index) };
        let second = unsafe { as_reference(index) };
        assert_eq!(first, second);
        assert_eq!(first, unsafe { cnc_hdata_td_house(index) });
        assert_eq!(unsafe { (*first).House as i32 }, index);
    }
    assert!(unsafe { cnc_hdata_td_house(HOUSE_COUNT) }.is_null());
    assert!(unsafe { cnc_hdata_td_house(-1) }.is_null());
}

#[test]
fn the_constructor_is_the_shipped_body() {
    let remap = remap_data(REMAP_LTBLUE).unwrap().as_ptr();
    let mut raw: HouseTypeClass = unsafe { std::mem::zeroed() };
    unsafe {
        HouseTypeClass::construct(
            &mut raw,
            7,
            c"Custom".as_ptr(),
            99,
            c"ABCD".as_ptr(),
            5,
            10,
            20,
            REMAP_LTBLUE as c_char,
            remap,
            b'Q' as c_char,
        );
    }

    assert_eq!(raw.House, 7);
    assert_eq!(ini_name(&raw), "Custom");
    assert_eq!(raw.FullName, 99);
    // `strncpy(Suffix, ext, 3); Suffix[3] = '\0';` -- the fourth byte drops.
    assert_eq!(suffix(&raw), "ABC");
    assert_eq!(raw.Lemon, 5);
    assert_eq!(raw.Color, 10);
    assert_eq!(raw.BrightColor, 20);
    assert_eq!(raw.RemapTable, remap);
    assert_eq!(raw.RemapColor as i32, REMAP_LTBLUE);
    assert_eq!(raw.Prefix as u8, b'Q');
    assert_eq!(raw.FirepowerBias, 1.0);
    assert_eq!(raw.GroundspeedBias, 1.0);
    assert_eq!(raw.AirspeedBias, 1.0);
    assert_eq!(raw.ArmorBias, 1.0);
    assert_eq!(raw.ROFBias, 1.0);
    assert_eq!(raw.CostBias, 1.0);
    assert_eq!(raw.BuildSpeedBias, 1.0);
}

#[test]
fn one_time_paints_the_special_house_with_the_bad_colours() {
    unsafe { one_time() };
    let object = house(HousesType_HOUSE_JP as i32);
    assert_eq!(object.Color, 123);
    assert_eq!(object.BrightColor, 127);
    // The other houses keep their constructor colours.
    assert_eq!(house(HousesType_HOUSE_GOOD as i32).Color, 180);
    assert_eq!(house(HousesType_HOUSE_BAD as i32).Color, 123);
    assert_eq!(house(HousesType_HOUSE_NEUTRAL as i32).Color, 205);

    assert_eq!(cnc_hdata_td_count(), HOUSE_COUNT);
    let value = text("special");
    assert_eq!(unsafe { cnc_hdata_td_from_name(value.as_ptr()) }, 3);
    cnc_hdata_td_one_time();
}
