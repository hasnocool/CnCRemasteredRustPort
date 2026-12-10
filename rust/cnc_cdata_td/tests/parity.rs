// read off the shipped unit, not guessed
//
// `TIBERIANDAWN/CDATA.CPP` is 2489 own live lines and `TYPE.H:232-1606` is the
// shape they initialise. Every value below is the shipped spelling: the 217
// static entries in `Pointers` order (`CDATA.CPP:81-2241`), the nine
// constructor writes (`:2493-2505`), `From_Name` (`:2525-2534`),
// `Occupy_List` (`:2556-2574`) and `Init`'s `_makepath` + name token
// (`:2595-2613`). The enumerators are `DEFINES.H:1098-1328` / `:1971-1985` /
// `:1849-1857` / `:655-671` / `:1987-2008`.

use cnc_cdata_td::{
    alt_icons, as_reference, construct_fresh, create_and_place, create_calls, create_cell,
    create_one_of, create_type, destroy, from_name, init_theater, name, occupy_list, one_time,
    snapshot, ArmorType_ARMOR_CONCRETE, ArmorType_ARMOR_NONE, HousesType_HOUSE_COUNT,
    HousesType_HOUSE_GOOD, HousesType_HOUSE_NONE, LandType_LAND_BEACH, LandType_LAND_CLEAR,
    LandType_LAND_COUNT, LandType_LAND_ROAD, LandType_LAND_ROCK, LandType_LAND_WALL,
    LandType_LAND_WATER, TemplateTypeClass, TemplateType_TEMPLATE_CLEAR1,
    TemplateType_TEMPLATE_COUNT, TemplateType_TEMPLATE_FIRST, TemplateType_TEMPLATE_NONE,
    TemplateType_TEMPLATE_SHORE63, TemplateType_TEMPLATE_WATER, TemplateType_TEMPLATE_WATER2,
    TheaterType_THEATER_COUNT, TheaterType_THEATER_DESERT, TheaterType_THEATER_JUNGLE,
    TheaterType_THEATER_NONE, TheaterType_THEATER_TEMPERATE, TheaterType_THEATER_WINTER,
    SNAPSHOT_LEN,
};

// `Init` and the creation recorders mutate the shared table, so every case
// holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_str()
        .expect("the shipped name is ASCII")
        .to_owned()
}

fn entry(index: i32) -> *const TemplateTypeClass {
    unsafe { as_reference(index as u8) }
}

fn field(type_: *const TemplateTypeClass, index: usize) -> i64 {
    unsafe { snapshot(type_)[index] }
}

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(TemplateType_TEMPLATE_CLEAR1, 0);
    assert_eq!(TemplateType_TEMPLATE_WATER, 1);
    assert_eq!(TemplateType_TEMPLATE_WATER2, 2);
    assert_eq!(TemplateType_TEMPLATE_SHORE63, 215);
    assert_eq!(TemplateType_TEMPLATE_COUNT, 216);
    assert_eq!(TemplateType_TEMPLATE_NONE, 255);
    assert_eq!(TemplateType_TEMPLATE_FIRST, 0);
    assert_eq!(LandType_LAND_CLEAR, 0);
    assert_eq!(LandType_LAND_ROAD, 1);
    assert_eq!(LandType_LAND_WATER, 2);
    assert_eq!(LandType_LAND_ROCK, 3);
    assert_eq!(LandType_LAND_WALL, 4);
    assert_eq!(LandType_LAND_BEACH, 6);
    assert_eq!(LandType_LAND_COUNT, 7);
    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_CONCRETE, 4);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_COUNT, 10);
    assert_eq!(TheaterType_THEATER_NONE, -1);
    assert_eq!(TheaterType_THEATER_DESERT, 0);
    assert_eq!(TheaterType_THEATER_JUNGLE, 1);
    assert_eq!(TheaterType_THEATER_TEMPERATE, 2);
    assert_eq!(TheaterType_THEATER_WINTER, 3);
    assert_eq!(TheaterType_THEATER_COUNT, 4);
}

#[test]
fn the_layout_is_the_flattened_shipped_declaration() {
    let _serial = serial();
    // The translator expands each `unsigned:1` to a `u32`, so this is the
    // translated layout (the C++ harness pins 64 for the same declaration).
    assert_eq!(std::mem::size_of::<TemplateTypeClass>(), 96);
    assert_eq!(SNAPSHOT_LEN, 21);
    assert_eq!(unsafe { snapshot(entry(0)) }.len(), SNAPSHOT_LEN);
}

#[test]
fn the_table_is_the_216_shipped_entries() {
    let _serial = serial();
    for index in 0..216i32 {
        let type_ = entry(index);
        assert_eq!(field(type_, 13), index as i64, "entry {index} Type");
        assert_eq!(field(type_, 9), 0, "ARMOR_NONE");
        assert_eq!(field(type_, 10), 0, "MaxStrength");
        assert_eq!(field(type_, 12), 0, "no radar icon");
        let text = c_string(unsafe { name(type_) });
        assert!(!text.is_empty(), "entry {index} has no IniName");
        // `As_Reference` is stable: the same table slot each call.
        assert_eq!(type_, entry(index));
    }

    // `CDATA.CPP:81-2241`, a representative sample of the shipped rows.
    let sample = [
        (0, "CLEAR1", 15, 0, 0, 1, 1, 0),
        (1, "W1", 13, 2, 0, 1, 1, 2),
        (2, "W2", 12, 2, 0, 2, 2, 2),
        (3, "SH1", 12, 2, 0, 3, 3, 6),
        (10, "SH13", 12, 2, 0, 3, 3, 6),
        (40, "S28", 13, 3, 0, 2, 2, 3),
        (100, "D08", 13, 0, 0, 3, 2, 0),
        (150, "RV15", 1, 2, 0, 4, 3, 3),
        (200, "SH48", 1, 2, 0, 3, 3, 0),
        (210, "SH58", 1, 2, 0, 2, 3, 0),
        (215, "SH63", 1, 2, 0, 4, 1, 0),
    ];
    for (index, text, theater, land, fullname, width, height, altland) in sample {
        let type_ = entry(index);
        assert_eq!(c_string(unsafe { name(type_) }), text, "entry {index}");
        assert_eq!(field(type_, 14), theater, "entry {index} Theater");
        assert_eq!(field(type_, 15), land, "entry {index} Land");
        assert_eq!(field(type_, 16), fullname, "entry {index} FullName");
        assert_eq!(field(type_, 17), width, "entry {index} Width");
        assert_eq!(field(type_, 18), height, "entry {index} Height");
        assert_eq!(field(type_, 19), altland, "entry {index} AltLand");
    }
}

#[test]
fn from_name_is_the_shipped_case_insensitive_lookup() {
    let _serial = serial();
    assert_eq!(unsafe { from_name(c"CLEAR1".as_ptr()) }, 0);
    assert_eq!(unsafe { from_name(c"clear1".as_ptr()) }, 0);
    assert_eq!(unsafe { from_name(c"Water".as_ptr()) }, 255);
    assert_eq!(unsafe { from_name(c"D01".as_ptr()) }, 93);
    assert_eq!(unsafe { from_name(c"SH63".as_ptr()) }, 215);
    assert_eq!(unsafe { from_name(c"nope".as_ptr()) }, 255);
    assert_eq!(unsafe { from_name(std::ptr::null()) }, 255);
}

#[test]
fn init_loads_only_the_temperate_templates() {
    let _serial = serial();
    init_theater(TheaterType_THEATER_TEMPERATE);
    let mut loaded = 0;
    for index in 0..216i32 {
        let type_ = entry(index);
        let theater = field(type_, 14) as i32;
        let image = field(type_, 11);
        if theater & (1 << 2) != 0 {
            assert_ne!(image, 0, "entry {index} did not load");
            loaded += 1;
        } else {
            assert_eq!(image, 0, "entry {index} loaded out of theater");
        }
        assert_eq!(field(type_, 12), 0, "RadarIcon untouched");
    }
    assert!(loaded > 0);
    // The FNV-1a token of `<IniName>.TEM`.
    assert_eq!(field(entry(0), 11), 2021006097);
    assert_eq!(field(entry(1), 11), 3163779917);
    assert_eq!(field(entry(3), 11), 1539007941);
    assert_eq!(field(entry(150), 11), 0);
}

#[test]
fn one_time_is_the_shipped_empty_body() {
    let _serial = serial();
    let before: Vec<i64> = (0..216).map(|i| field(entry(i), 11)).collect();
    one_time();
    let after: Vec<i64> = (0..216).map(|i| field(entry(i), 11)).collect();
    assert_eq!(before, after);
}

#[test]
fn occupy_list_walks_the_control_map() {
    let _serial = serial();
    let list = unsafe { occupy_list(TemplateType_TEMPLATE_CLEAR1) };
    assert!(!list.is_null());
    assert_eq!(unsafe { *list }, 0);
    assert_eq!(unsafe { *list.add(1) }, 32767);

    let list = unsafe { occupy_list(TemplateType_TEMPLATE_WATER) };
    assert_eq!(unsafe { *list }, 0);
    assert_eq!(unsafe { *list.add(1) }, 32767);
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    let type_ = unsafe {
        construct_fresh(
            TemplateType_TEMPLATE_WATER,
            5,
            c"ABCDEFGHI".as_ptr(),
            42,
            LandType_LAND_WATER,
            3,
            2,
            LandType_LAND_BEACH,
            c"ALT".as_ptr(),
        )
    };
    assert!(!type_.is_null());
    assert_eq!(c_string(unsafe { name(type_) }), "ABCDEFGH");
    assert_eq!(c_string(unsafe { alt_icons(type_) }), "ALT");
    let values = unsafe { snapshot(type_) };
    assert_eq!(values[0], 42, "Name");
    assert_eq!(&values[1..9], &[0, 1, 0, 0, 1, 1, 0, 0], "base flags");
    assert_eq!(values[9], 0, "ARMOR_NONE");
    assert_eq!(values[10], 0, "MaxStrength");
    assert_eq!(values[11], 0, "no image");
    assert_eq!(values[12], 0, "no radar icon");
    assert_eq!(values[13], 1, "TEMPLATE_WATER");
    assert_eq!(values[14], 5, "Theater");
    assert_eq!(values[15], 2, "LAND_WATER");
    // The derived `FullName` field is not written by the shipped constructor;
    // the base `Name` (snapshot slot 0) carries the argument.
    assert_eq!(values[16], 0, "derived FullName");
    assert_eq!(values[17], 3, "Width");
    assert_eq!(values[18], 2, "Height");
    assert_eq!(values[19], 6, "LAND_BEACH");
    unsafe { destroy(type_) };
}

#[test]
fn the_creation_routines_record_their_arguments() {
    let _serial = serial();
    let before = create_calls();
    let placed =
        unsafe { create_and_place(TemplateType_TEMPLATE_CLEAR1, 1234, HousesType_HOUSE_GOOD) };
    assert!(placed);
    let created = unsafe { create_one_of(TemplateType_TEMPLATE_CLEAR1, std::ptr::null_mut()) };
    assert!(!created.is_null());
    assert_eq!(create_calls(), before + 2);
    assert_eq!(create_type(before as usize), 0);
    assert_eq!(create_cell(before as usize), 1234);
    assert_eq!(create_type(before as usize + 1), 0);
    assert_eq!(create_cell(before as usize + 1), -1);
}
