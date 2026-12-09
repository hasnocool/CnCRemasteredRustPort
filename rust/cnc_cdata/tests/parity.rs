// read off the shipped unit, not guessed
//
// `REDALERT/CDATA.CPP` is 2938 own live lines and `TYPE.H:50-1668` is the
// shape they initialise. Every value below is the shipped spelling: the 402
// static entries (`CDATA.CPP:51-2458`), the fixed-heap `Init_Heap` /
// `_Watcom_Ugh_Hack` order (`:2551-2977`), the four constructor writes
// (`:2484-2505`), `From_Name` (`:3049-3058`), `Land_Type` (`:2999-3028`),
// `Occupy_List` (`:3081-3097`), `Init` (`:3119-3139`) and `Coord_Fixup`
// (`:3317-3320`). The enumerators are `DEFINES.H:1740-2153` / `:421-456` /
// `:2758-2768` / `:2926-2940` / `:2946-2960` / `:1171-1200`.

use cnc_cdata::{
    as_reference, construct_fresh, coord_fixup, create_and_place, create_calls,
    create_cell, create_one_of, create_type, destroy, from_name, heap_count,
    init_theater, land_type, name, occupy_list, one_time, snapshot,
    ArmorType_ARMOR_CONCRETE, ArmorType_ARMOR_NONE, HousesType_HOUSE_COUNT,
    HousesType_HOUSE_GOOD, HousesType_HOUSE_NONE, LandType_LAND_BEACH,
    LandType_LAND_CLEAR, LandType_LAND_COUNT, LandType_LAND_NONE,
    LandType_LAND_RIVER, LandType_LAND_ROUGH, LandType_LAND_WATER,
    RTTIType_RTTI_TEMPLATETYPE, TemplateTypeClass,
    TemplateType_TEMPLATE_CLEAR1, TemplateType_TEMPLATE_COUNT,
    TemplateType_TEMPLATE_FIRST, TemplateType_TEMPLATE_NONE,
    TemplateType_TEMPLATE_SHORE01, TemplateType_TEMPLATE_WATER,
    TemplateType_TEMPLATE_XTRA0016, TheaterType_THEATER_COUNT,
    TheaterType_THEATER_INTERIOR, TheaterType_THEATER_NONE,
    TheaterType_THEATER_SNOW, TheaterType_THEATER_TEMPERATE, SNAPSHOT_LEN,
};

// `Init`, the heap and the creation recorders mutate shared state, so every
// case holds this for its whole body.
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

fn entry(index: i32) -> *mut TemplateTypeClass {
    unsafe { as_reference(index as u16) }
}

fn field(type_: *const TemplateTypeClass, index: usize) -> i64 {
    unsafe { snapshot(type_)[index] }
}

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(TemplateType_TEMPLATE_CLEAR1, 0);
    assert_eq!(TemplateType_TEMPLATE_WATER, 1);
    assert_eq!(TemplateType_TEMPLATE_SHORE01, 3);
    assert_eq!(TemplateType_TEMPLATE_XTRA0016, 399);
    assert_eq!(TemplateType_TEMPLATE_COUNT, 400);
    assert_eq!(TemplateType_TEMPLATE_NONE, 65535);
    assert_eq!(TemplateType_TEMPLATE_FIRST, 0);
    assert_eq!(RTTIType_RTTI_TEMPLATETYPE, 23);
    assert_eq!(LandType_LAND_CLEAR, 0);
    assert_eq!(LandType_LAND_ROUGH, 7);
    assert_eq!(LandType_LAND_RIVER, 8);
    assert_eq!(LandType_LAND_COUNT, 9);
    assert_eq!(LandType_LAND_NONE, -1);
    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_CONCRETE, 4);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(TheaterType_THEATER_NONE, -1);
    assert_eq!(TheaterType_THEATER_TEMPERATE, 0);
    assert_eq!(TheaterType_THEATER_SNOW, 1);
    assert_eq!(TheaterType_THEATER_INTERIOR, 2);
    assert_eq!(TheaterType_THEATER_COUNT, 3);
}

#[test]
fn the_layout_is_the_flattened_shipped_declaration() {
    let _serial = serial();
    // The translator expands each `unsigned:1` to a `u32`, so this is the
    // translated layout (the C++ harness pins 328 for the declaration).
    assert_eq!(std::mem::size_of::<TemplateTypeClass>(), 360);
    assert_eq!(SNAPSHOT_LEN, 20);
    assert_eq!(unsafe { snapshot(entry(0)) }.len(), SNAPSHOT_LEN);
    assert_eq!(heap_count(), 400);
}

#[test]
fn the_table_is_the_400_shipped_entries() {
    let _serial = serial();
    for index in 0..400i32 {
        let type_ = entry(index);
        assert_eq!(field(type_, 16), index as i64, "entry {index} Type");
        assert_eq!(field(type_, 0), RTTIType_RTTI_TEMPLATETYPE as i64);
        assert_eq!(field(type_, 1), index as i64, "entry {index} ID");
        assert_eq!(field(type_, 11), ArmorType_ARMOR_NONE as i64);
        assert_eq!(field(type_, 12), 0, "MaxStrength");
        assert_eq!(field(type_, 15), 0, "no radar icon");
        let text = c_string(unsafe { name(type_) });
        assert!(!text.is_empty(), "entry {index} has no IniName");
        assert_eq!(type_, entry(index), "stable heap slot");
    }

    // `CDATA.CPP:51-2458`, a representative sample of the shipped rows:
    // `{index, IniName, Theater, FullName}`.
    let sample = [
        (0, "CLEAR1", 7, 29),
        (1, "W1", 3, 30),
        (2, "W2", 3, 30),
        (3, "SH01", 3, 377),
        (10, "SH08", 3, 377),
        (40, "SH38", 3, 377),
        (100, "B4", 3, 32),
        (150, "S16", 3, 32),
        (200, "D28", 3, 31),
        (399, "XTRA0016", 4, 464),
    ];
    for (index, text, theater, fullname) in sample {
        let type_ = entry(index);
        assert_eq!(c_string(unsafe { name(type_) }), text, "entry {index}");
        assert_eq!(field(type_, 2), fullname, "entry {index} FullName");
        assert_eq!(field(type_, 17), theater, "entry {index} Theater");
    }
}

#[test]
fn from_name_is_the_shipped_case_insensitive_lookup() {
    let _serial = serial();
    assert_eq!(from_name(c"CLEAR1".as_ptr()), 0);
    assert_eq!(from_name(c"clear1".as_ptr()), 0);
    assert_eq!(from_name(c"D01".as_ptr()), 173);
    assert_eq!(from_name(c"XTRA0016".as_ptr()), 399);
    assert_eq!(from_name(c"nope".as_ptr()), 65535);
    assert_eq!(from_name(std::ptr::null()), 65535);
}

#[test]
fn init_loads_only_the_temperate_templates() {
    let _serial = serial();
    init_theater(TheaterType_THEATER_TEMPERATE);
    let mut loaded = 0;
    for index in 0..400i32 {
        let type_ = entry(index);
        let theater = field(type_, 17) as i32;
        let image = field(type_, 13);
        if theater & 1 != 0 {
            assert_ne!(image, 0, "entry {index} did not load");
            assert_eq!(field(type_, 18), 4, "entry {index} Width");
            assert_eq!(field(type_, 19), 3, "entry {index} Height");
            loaded += 1;
        } else {
            assert_eq!(image, 0, "entry {index} loaded out of theater");
            assert_eq!(field(type_, 18), 0, "entry {index} Width");
            assert_eq!(field(type_, 19), 0, "entry {index} Height");
        }
        assert_eq!(field(type_, 15), 0, "RadarIcon untouched");
    }
    assert!(loaded > 0);
    // The FNV-1a token of `<IniName>.TEM`.
    assert_eq!(field(entry(0), 13), 2021006097);
    assert_eq!(field(entry(1), 13), 3163779917);
    assert_eq!(field(entry(3), 13), 4103150601);
    assert_eq!(field(entry(399), 13), 0);
}

#[test]
fn one_time_is_the_shipped_empty_body() {
    let _serial = serial();
    let before: Vec<i64> = (0..400).map(|i| field(entry(i), 13)).collect();
    one_time();
    let after: Vec<i64> = (0..400).map(|i| field(entry(i), 13)).collect();
    assert_eq!(before, after);
}

#[test]
fn occupy_list_walks_the_control_map() {
    let _serial = serial();
    init_theater(TheaterType_THEATER_TEMPERATE);
    let list = unsafe { occupy_list(TemplateType_TEMPLATE_CLEAR1) };
    assert!(!list.is_null());
    assert_eq!(unsafe { *list }, 0);
    assert_eq!(unsafe { *list.add(1) }, 1);
    assert_eq!(unsafe { *list.add(11) }, 259);
    assert_eq!(unsafe { *list.add(12) }, 32767);
}

#[test]
fn land_type_reads_the_control_map() {
    let _serial = serial();
    assert_eq!(unsafe { land_type(TemplateType_TEMPLATE_CLEAR1, 0) }, 0);
    assert_eq!(unsafe { land_type(TemplateType_TEMPLATE_CLEAR1, 5) }, 0);
}

#[test]
fn coord_fixup_is_the_shipped_whole_cell_reduction() {
    let _serial = serial();
    assert_eq!(
        unsafe { coord_fixup(TemplateType_TEMPLATE_CLEAR1, 0x12345678) },
        0x12005600
    );
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    let type_ = unsafe {
        construct_fresh(
            TemplateType_TEMPLATE_WATER,
            5,
            c"ABCDEFGHIJKLMNOPQRSTUVWXYZ".as_ptr(),
            42,
        )
    };
    assert!(!type_.is_null());
    assert_eq!(
        c_string(unsafe { name(type_) }),
        "ABCDEFGHIJKLMNOPQRSTUVW"
    );
    let values = unsafe { snapshot(type_) };
    assert_eq!(values[0], 23, "RTTI_TEMPLATETYPE");
    assert_eq!(values[1], 1, "ID");
    assert_eq!(values[2], 42, "FullName");
    assert_eq!(&values[3..11], &[0, 1, 0, 0, 1, 1, 0, 0], "base flags");
    assert_eq!(values[11], 0, "ARMOR_NONE");
    assert_eq!(values[12], 0, "MaxStrength");
    assert_eq!(values[13], 0, "no image");
    assert_eq!(values[14], 0, "no dimension data");
    assert_eq!(values[15], 0, "no radar icon");
    assert_eq!(values[16], 1, "TEMPLATE_WATER");
    assert_eq!(values[17], 5, "Theater");
    assert_eq!(values[18], 0, "Width");
    assert_eq!(values[19], 0, "Height");
    unsafe { destroy(type_) };
}

#[test]
fn the_creation_routines_record_their_arguments() {
    let _serial = serial();
    let before = create_calls();
    let placed = unsafe {
        create_and_place(TemplateType_TEMPLATE_CLEAR1, 1234, HousesType_HOUSE_GOOD)
    };
    assert!(placed);
    let created = unsafe { create_one_of(TemplateType_TEMPLATE_CLEAR1, std::ptr::null_mut()) };
    assert!(!created.is_null());
    assert_eq!(create_calls(), before + 2);
    assert_eq!(create_type(before as usize), 0);
    assert_eq!(create_cell(before as usize), 1234);
    assert_eq!(create_type(before as usize + 1), 0);
    assert_eq!(create_cell(before as usize + 1), -1);
}
