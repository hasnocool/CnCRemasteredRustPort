// read off the shipped unit, not guessed
//
// `TIBERIANDAWN/SDATA.CPP` is 203 own live lines and `TYPE.H:1952-2005` is the
// shape they initialise. Every value below is the shipped spelling: the
// fifteen static entries in `Pointers` order (`SDATA.CPP:47-180`), the
// constructor's twelve writes (`SDATA.CPP:216-225` over `OBJECT.CPP:113-139`),
// `From_Name` (`:242-258`), `Occupy_List` (`:272-283`), `Init`'s `_makepath`
// name plus `MixFileClass::Retrieve` token (`:302-311`), `Draw_It` (`:443-454`)
// and the two creation routines (`:395-425`).
//
// The enumerations are `DEFINES.H:1386-1404` / `:2044-2055` / `:655-670` /
// `:1987-1996`; the theater suffixes are `CONST.CPP:282-287`.

use cnc_sdata_td::{
    as_reference, construct_fresh, create_and_place, create_calls, create_one_of, create_record,
    destroy, draw_calls, draw_it, draw_record, from_name, ini_name, init, init_theater,
    occupy_list, one_time, reset_create, reset_draw, set_last_theater, snapshot, SmudgeTypeClass,
    SmudgeType_SMUDGE_BIB1, SmudgeType_SMUDGE_BIB2, SmudgeType_SMUDGE_BIB3,
    SmudgeType_SMUDGE_COUNT, SmudgeType_SMUDGE_CRATER1, SmudgeType_SMUDGE_CRATER2,
    SmudgeType_SMUDGE_CRATER6, SmudgeType_SMUDGE_FIRST, SmudgeType_SMUDGE_NONE,
    SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6, TheaterType_THEATER_COUNT,
    TheaterType_THEATER_DESERT, TheaterType_THEATER_NONE, TheaterType_THEATER_TEMPERATE,
    TheaterType_THEATER_WINTER, SNAPSHOT_LEN,
};

// `Init` writes the table's `ImageData`, so every case holds this for its
// whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

fn entry(index: i8) -> *const SmudgeTypeClass {
    unsafe { as_reference(index) }
}

fn field(smudge: *const SmudgeTypeClass, index: usize) -> i64 {
    unsafe { snapshot(smudge)[index] }
}

const NAMES: [&str; 15] = [
    "CR1", "CR2", "CR3", "CR4", "CR5", "CR6", "SC1", "SC2", "SC3", "SC4", "SC5", "SC6", "BIB1",
    "BIB2", "BIB3",
];

// `[Name, IsCrushable, IsStealthy, IsSelectable, IsLegalTarget,
// IsInsignificant, IsImmune, IsFlammable, IsSentient, Armor, MaxStrength,
// ImageData, RadarIcon, Type, FullName, Width, Height, IsCrater, IsBib]`, the
// shipped declaration order.
const CRATER: [i64; 19] = [70, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0];
const SCORCH: [i64; 19] = [71, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 6, 0, 1, 1, 0, 0];
const BIB1: [i64; 19] = [228, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 12, 0, 4, 2, 0, 1];
const BIB2: [i64; 19] = [228, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 13, 0, 3, 2, 0, 1];
const BIB3: [i64; 19] = [228, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 14, 0, 2, 2, 0, 1];

// `SDATA.CPP:302-311`: the `TEM` suffix token of `<IniName>TEM`.
const TOKENS: [i64; 15] = [
    3291161191, 2052077117, 1552126961, 3556310847, 3013460179, 3573799833, 2872597453, 3144105655,
    55749763, 3009581037, 1258523881, 698081059, 1842655841, 664037795, 1625646807,
];

#[test]
fn the_enumerators_are_the_shipped_ones() {
    init();
    assert_eq!(SmudgeType_SMUDGE_NONE, -1);
    assert_eq!(SmudgeType_SMUDGE_CRATER1, 0);
    assert_eq!(SmudgeType_SMUDGE_SCORCH1, 6);
    assert_eq!(SmudgeType_SMUDGE_BIB1, 12);
    assert_eq!(SmudgeType_SMUDGE_BIB3, 14);
    assert_eq!(SmudgeType_SMUDGE_COUNT, 15);
    assert_eq!(SmudgeType_SMUDGE_FIRST, 0);
    assert_eq!(TheaterType_THEATER_NONE, -1);
    assert_eq!(TheaterType_THEATER_DESERT, 0);
    assert_eq!(TheaterType_THEATER_TEMPERATE, 2);
    assert_eq!(TheaterType_THEATER_WINTER, 3);
    assert_eq!(TheaterType_THEATER_COUNT, 4);
    assert_eq!(cnc_sdata_td::ArmorType_ARMOR_NONE, 0);
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    assert_eq!(SNAPSHOT_LEN, 19);
    let fresh = unsafe {
        construct_fresh(
            SmudgeType_SMUDGE_BIB1,
            c"ABCDEFGHI".as_ptr(),
            7,
            3,
            2,
            true,
            false,
        )
    };
    let values = unsafe { snapshot(fresh) };
    assert_eq!(c_string(unsafe { ini_name(fresh) }), "ABCDEFGH");
    assert_eq!(values[0], 7);
    assert_eq!(values[13], 12);
    assert_eq!((values[15], values[16]), (3, 2));
    assert_eq!((values[17], values[18]), (0, 1));
    unsafe { destroy(fresh) };
}

#[test]
fn the_table_is_the_fifteen_shipped_entries() {
    let _guard = serial();
    init();
    for index in 0..15 {
        let smudge = entry(index);
        assert_eq!(c_string(unsafe { ini_name(smudge) }), NAMES[index as usize]);
        assert_eq!(field(smudge, 13), index as i64);
    }
    // `Init` may already have stored the image tokens in another case; the
    // table's own values are everything except `ImageData`.
    let pinned = |smudge: *const SmudgeTypeClass, want: &[i64; 19]| {
        let got = unsafe { snapshot(smudge) };
        assert_eq!(&got[..11], &want[..11]);
        assert_eq!(&got[12..], &want[12..]);
    };
    pinned(entry(0), &CRATER);
    pinned(entry(6), &SCORCH);
    pinned(entry(12), &BIB1);
    pinned(entry(13), &BIB2);
    pinned(entry(14), &BIB3);
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    init();
    assert_eq!(
        unsafe { from_name(c"cr1".as_ptr()) },
        SmudgeType_SMUDGE_CRATER1
    );
    assert_eq!(
        unsafe { from_name(c"BIB3".as_ptr()) },
        SmudgeType_SMUDGE_BIB3
    );
    assert_eq!(
        unsafe { from_name(c"sc6".as_ptr()) },
        SmudgeType_SMUDGE_SCORCH6
    );
    assert_eq!(
        unsafe { from_name(c"ScOrCh6".as_ptr()) },
        SmudgeType_SMUDGE_NONE
    );
    assert_eq!(
        unsafe { from_name(c"nope".as_ptr()) },
        SmudgeType_SMUDGE_NONE
    );
    assert_eq!(
        unsafe { from_name(std::ptr::null()) },
        SmudgeType_SMUDGE_NONE
    );
}

#[test]
fn occupy_list_is_the_shipped_offset_list() {
    init();
    let list = unsafe { occupy_list(entry(SmudgeType_SMUDGE_BIB1)) };
    let values: Vec<i16> = (0..9).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(values, vec![0, 64, 1, 65, 2, 66, 3, 67, 32767]);
    let list = unsafe { occupy_list(entry(SmudgeType_SMUDGE_BIB3)) };
    let values: Vec<i16> = (0..5).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(values, vec![0, 64, 1, 65, 32767]);
}

#[test]
fn init_loads_every_theater_token() {
    let _guard = serial();
    init();
    set_last_theater(TheaterType_THEATER_NONE);
    init_theater(TheaterType_THEATER_TEMPERATE);
    for index in 0..15 {
        assert_eq!(field(entry(index), 11), TOKENS[index as usize]);
    }
    assert_eq!(field(entry(SmudgeType_SMUDGE_CRATER1), 11), TOKENS[0]);
}

#[test]
fn init_is_gated_by_last_theater() {
    let _guard = serial();
    init();
    set_last_theater(TheaterType_THEATER_TEMPERATE);
    let before = field(entry(SmudgeType_SMUDGE_CRATER2), 11);
    init_theater(TheaterType_THEATER_TEMPERATE);
    assert_eq!(field(entry(SmudgeType_SMUDGE_CRATER2), 11), before);
}

#[test]
fn draw_it_records_the_shipped_draw() {
    let _guard = serial();
    init();
    set_last_theater(TheaterType_THEATER_NONE);
    init_theater(TheaterType_THEATER_TEMPERATE);
    reset_draw();
    unsafe { draw_it(entry(SmudgeType_SMUDGE_CRATER1), 10, 20, 3) };
    assert_eq!(draw_calls(), 1);
    let (shape, number, x, y, window, flags, theater) = draw_record(0);
    assert_eq!(shape as u32, TOKENS[0] as u32);
    assert_eq!((number, x, y, window), (3, 10, 20, 2));
    assert_eq!(flags, 16);
    assert_eq!(theater, 1);
    // The shipped body clears `IsTheaterShape` after the draw.
    assert!(!unsafe { *cnc_sdata_td::IsTheaterShape_5_get() });
}

#[test]
fn create_one_of_constructs_the_shipped_type_and_coordinate() {
    let _guard = serial();
    init();
    reset_create();
    let object = unsafe { create_one_of(entry(SmudgeType_SMUDGE_CRATER2), std::ptr::null_mut()) };
    assert!(!object.is_null());
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (1, 0xFFFF_FFFF));
}

#[test]
fn create_and_place_uses_the_shipped_cell_coord() {
    let _guard = serial();
    init();
    reset_create();
    let placed = unsafe { create_and_place(entry(SmudgeType_SMUDGE_BIB2), 0x0081, -1) };
    assert!(placed);
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (13, 0x0280_0180));
}

#[test]
fn one_time_is_the_shipped_empty_body() {
    let _guard = serial();
    init();
    one_time();
    // `SDATA.CPP:467-469` writes nothing; the table is unchanged.
    assert_eq!(field(entry(SmudgeType_SMUDGE_CRATER6), 13), 5);
}
