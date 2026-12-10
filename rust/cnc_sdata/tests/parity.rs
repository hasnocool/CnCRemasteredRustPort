// read off the shipped unit, not guessed
//
// `REDALERT/SDATA.CPP` is 234 own live lines and `TYPE.H:1995-2049` is the
// shape they initialise. Every value below is the shipped spelling: the
// fifteen static records (`SDATA.CPP:47-180`), `Init_Heap`'s copies
// (`:278-300`), the constructor's eleven writes (`:216-230` over
// `OBJECT.CPP:2173-2204`), `From_Name` (`:319-337`), `Occupy_List`
// (`:349-363`), `Init`'s `_makepath` name plus `MFCD::Retrieve` token
// (`:379-390`), `Draw_It` (`:521-532`) and the two creation routines
// (`:473-503`).
//
// The enumerations are `DEFINES.H:421-456` / `:2216-2236` / `:2758-2767` /
// `:655-680` / `:2946-2954`; the theater suffixes are `CONST.CPP:649-653`.

use cnc_sdata::{
    as_reference, create_and_place, create_calls, create_one_of, create_record, draw_calls,
    draw_it, draw_record, from_name, graphic_name_first, heap_count, ini_name, init, init_heap,
    init_theater, occupy_list, one_time, reset_create, reset_draw, set_last_theater, snapshot,
    RTTIType_RTTI_SMUDGETYPE, SmudgeTypeClass, SmudgeType_SMUDGE_BIB1, SmudgeType_SMUDGE_BIB2,
    SmudgeType_SMUDGE_BIB3, SmudgeType_SMUDGE_COUNT, SmudgeType_SMUDGE_CRATER1,
    SmudgeType_SMUDGE_CRATER2, SmudgeType_SMUDGE_CRATER6, SmudgeType_SMUDGE_FIRST,
    SmudgeType_SMUDGE_NONE, SmudgeType_SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH6,
    TheaterType_THEATER_COUNT, TheaterType_THEATER_INTERIOR, TheaterType_THEATER_NONE,
    TheaterType_THEATER_SNOW, TheaterType_THEATER_TEMPERATE, SNAPSHOT_LEN,
};

// `Init_Heap` fills the shared heap once; every case then reads it.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
static HEAP: std::sync::Once = std::sync::Once::new();

fn ensure_heap() {
    HEAP.call_once(|| {
        init();
        init_heap();
    });
}

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

fn entry(index: i8) -> *mut SmudgeTypeClass {
    ensure_heap();
    unsafe { as_reference(index) }
}

fn field(smudge: *const SmudgeTypeClass, index: usize) -> i64 {
    unsafe { snapshot(smudge)[index] }
}

const NAMES: [&str; 15] = [
    "CR1", "CR2", "CR3", "CR4", "CR5", "CR6", "SC1", "SC2", "SC3", "SC4", "SC5", "SC6", "BIB1",
    "BIB2", "BIB3",
];

// `[RTTI, ID, FullName, IsCrushable, IsStealthy, IsSelectable, IsLegalTarget,
// IsInsignificant, IsImmune, IsSentient, IsFootprint, Armor, MaxStrength,
// ImageData, DimensionData, RadarIcon, Type, Width, Height, IsCrater, IsBib]`,
// the shipped declaration order.
const CRATER: [i64; 21] = [
    18, 0, 49, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0,
];
const SCORCH: [i64; 21] = [
    18, 6, 50, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 6, 1, 1, 0, 0,
];
const BIB1: [i64; 21] = [
    18, 12, 171, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 12, 4, 2, 0, 1,
];
const BIB2: [i64; 21] = [
    18, 13, 171, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 13, 3, 2, 0, 1,
];
const BIB3: [i64; 21] = [
    18, 14, 171, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 14, 2, 2, 0, 1,
];

// `SDATA.CPP:379-390`: the `TEM` suffix token of `<IniName>TEM`.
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
    assert_eq!(RTTIType_RTTI_SMUDGETYPE, 18);
    assert_eq!(TheaterType_THEATER_NONE, -1);
    assert_eq!(TheaterType_THEATER_TEMPERATE, 0);
    assert_eq!(TheaterType_THEATER_SNOW, 1);
    assert_eq!(TheaterType_THEATER_INTERIOR, 2);
    assert_eq!(TheaterType_THEATER_COUNT, 3);
    assert_eq!(cnc_sdata::ArmorType_ARMOR_NONE, 0);
}

#[test]
fn init_heap_fills_the_fifteen_shipped_records() {
    let _guard = serial();
    ensure_heap();
    assert_eq!(heap_count(), 15);
}

#[test]
fn the_table_is_the_fifteen_shipped_entries() {
    let _guard = serial();
    ensure_heap();
    for index in 0..15 {
        let smudge = entry(index);
        assert_eq!(c_string(unsafe { ini_name(smudge) }), NAMES[index as usize]);
        assert_eq!(field(smudge, 1), index as i64);
        assert_eq!(field(smudge, 0), 18);
        assert_eq!(unsafe { graphic_name_first(smudge) }, 0);
    }
    let pinned = |smudge: *const SmudgeTypeClass, want: &[i64; 21]| {
        let got = unsafe { snapshot(smudge) };
        assert_eq!(&got[..13], &want[..13]);
        assert_eq!(&got[15..], &want[15..]);
    };
    pinned(entry(0), &CRATER);
    pinned(entry(6), &SCORCH);
    pinned(entry(12), &BIB1);
    pinned(entry(13), &BIB2);
    pinned(entry(14), &BIB3);
    assert_eq!(SNAPSHOT_LEN, 21);
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    ensure_heap();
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
        unsafe { from_name(std::ptr::null()) },
        SmudgeType_SMUDGE_NONE
    );
}

#[test]
fn occupy_list_is_the_shipped_offset_list() {
    ensure_heap();
    let list = unsafe { occupy_list(entry(SmudgeType_SMUDGE_BIB1)) };
    let values: Vec<i16> = (0..9).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(values, vec![0, 128, 1, 129, 2, 130, 3, 131, 32767]);
    let list = unsafe { occupy_list(entry(SmudgeType_SMUDGE_BIB3)) };
    let values: Vec<i16> = (0..5).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(values, vec![0, 128, 1, 129, 32767]);
}

#[test]
fn init_loads_every_theater_token() {
    let _guard = serial();
    ensure_heap();
    set_last_theater(TheaterType_THEATER_NONE);
    init_theater(TheaterType_THEATER_TEMPERATE);
    for index in 0..15 {
        assert_eq!(field(entry(index), 13), TOKENS[index as usize]);
    }
}

#[test]
fn init_is_gated_by_last_theater() {
    let _guard = serial();
    ensure_heap();
    set_last_theater(TheaterType_THEATER_TEMPERATE);
    let before = field(entry(SmudgeType_SMUDGE_CRATER2), 13);
    init_theater(TheaterType_THEATER_TEMPERATE);
    assert_eq!(field(entry(SmudgeType_SMUDGE_CRATER2), 13), before);
}

#[test]
fn draw_it_records_the_shipped_draw() {
    let _guard = serial();
    ensure_heap();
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
    assert!(!unsafe { *cnc_sdata::IsTheaterShape_5_get() });
}

#[test]
fn create_one_of_constructs_the_shipped_type_and_coordinate() {
    let _guard = serial();
    ensure_heap();
    reset_create();
    let object = unsafe { create_one_of(entry(SmudgeType_SMUDGE_CRATER2), std::ptr::null_mut()) };
    assert!(!object.is_null());
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (1, 0xFFFF_FFFF));
}

#[test]
fn create_and_place_uses_the_shipped_cell_coord() {
    let _guard = serial();
    ensure_heap();
    reset_create();
    let placed = unsafe { create_and_place(entry(SmudgeType_SMUDGE_BIB2), 0x0081, -1) };
    assert!(placed);
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (13, 0x0180_0180));
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    ensure_heap();
    let fresh = unsafe {
        cnc_sdata::construct_fresh(
            SmudgeType_SMUDGE_BIB1,
            c"ABCDEFGHIJKLMNOPQRSTUVWXYZ".as_ptr(),
            7,
            3,
            2,
            true,
            false,
        )
    };
    let values = unsafe { snapshot(fresh) };
    assert_eq!(
        c_string(unsafe { ini_name(fresh) }),
        "ABCDEFGHIJKLMNOPQRSTUVW"
    );
    assert_eq!(values[2], 7);
    assert_eq!(values[0], 18);
    assert_eq!(values[1], 12);
    assert_eq!((values[16], values[17], values[18]), (12, 3, 2));
    assert_eq!((values[19], values[20]), (0, 1));
    unsafe { cnc_sdata::destroy(fresh) };
}

#[test]
fn one_time_is_the_shipped_empty_body() {
    let _guard = serial();
    ensure_heap();
    one_time();
    assert_eq!(field(entry(SmudgeType_SMUDGE_CRATER6), 16), 5);
}
