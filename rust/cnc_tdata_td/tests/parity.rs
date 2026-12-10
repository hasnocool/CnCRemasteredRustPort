// read off the shipped unit, not guessed
//
// `TIBERIANDAWN/TDATA.CPP` is 784 own live lines and `TYPE.H:1360-1432` is the
// shape they initialise. Every value below is the shipped spelling: the
// thirty-two static entries in `Pointers` order (`TDATA.CPP:47-749`), the
// constructor's writes (`TDATA.CPP:803-838` over `OBJECT.CPP:113-139`),
// `Init` (`:848-887`), `From_Name` (`:895-909`), the two offset lists
// (`:1007-1026`), `Coord_Fixup` (`TYPE.H:1427`) and the two creation routines
// (`:975-1004`).
//
// The enumerations are `DEFINES.H:1338-1375` / `:2044-2055` / `:655-670` /
// `:1987-1996`; the theater suffixes are `CONST.CPP:282-287`.

use cnc_tdata_td::{
    as_reference, construct_fresh, coord_fixup, create_and_place, create_one_of, create_record,
    destroy, from_name, ini_name, init, init_theater, last_theater, occupy_list, one_time,
    overlap_list, radar_calls, radar_record, reset_create, reset_radar, set_last_theater, snapshot,
    ArmorType_ARMOR_COUNT, ArmorType_ARMOR_NONE, ArmorType_ARMOR_STEEL, ArmorType_ARMOR_WOOD,
    TerrainTypeClass, TerrainType_TERRAIN_COUNT, TerrainType_TERRAIN_FIRST,
    TerrainType_TERRAIN_NONE, TerrainType_TERRAIN_ROCK7, TerrainType_TERRAIN_TREE1,
    TheaterType_THEATER_COUNT, TheaterType_THEATER_DESERT, TheaterType_THEATER_JUNGLE,
    TheaterType_THEATER_NONE, TheaterType_THEATER_TEMPERATE, TheaterType_THEATER_WINTER,
    SNAPSHOT_LEN,
};

// `Init` writes the table's `ImageData`, so every case holds this for its
// whole body.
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

fn entry(index: i8) -> *const TerrainTypeClass {
    unsafe { as_reference(index) }
}

fn field(terrain: *const TerrainTypeClass, index: usize) -> i64 {
    unsafe { snapshot(terrain)[index] }
}

const NAMES: [&str; 32] = [
    "T01", "T02", "T03", "T04", "T05", "T06", "T07", "T08", "T09", "T10", "T11", "T12", "T13",
    "T14", "T15", "T16", "T17", "T18", "SPLIT2", "SPLIT3", "TC01", "TC02", "TC03", "TC04", "TC05",
    "ROCK1", "ROCK2", "ROCK3", "ROCK4", "ROCK5", "ROCK6", "ROCK7",
];

// `[Name, IsCrushable, IsStealthy, IsSelectable, IsLegalTarget,
// IsInsignificant, IsImmune, IsFlammable, IsSentient, Armor, MaxStrength,
// ImageData, RadarIcon, Type, IsDestroyable, IsTransformable, IsTiberiumSpawn,
// CenterBase, Theater]`, the shipped declaration order.
const ROW0: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 0, 1, 0, 0, 28639349, 12,
];
const ROW1: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 1, 1, 0, 0, 30736501, 12,
];
const ROW2: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 2, 1, 0, 0, 31457408, 12,
];
const ROW3: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 3, 1, 0, 0, 6291541, 1,
];
const ROW4: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 4, 1, 0, 0, 28639392, 12,
];
const ROW5: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 5, 1, 0, 0, 25821354, 12,
];
const ROW6: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 6, 1, 0, 0, 28639392, 12,
];
const ROW7: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 7, 1, 0, 0, 15335573, 13,
];
const ROW8: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 8, 1, 0, 0, 15335541, 1,
];
const ROW9: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 9, 1, 0, 0, 30015754, 12,
];
const ROW10: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 10, 1, 0, 0, 30736629, 12,
];
const ROW11: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 11, 1, 0, 0, 25165973, 12,
];
const ROW12: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 12, 1, 0, 0, 27918538, 12,
];
const ROW13: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 13, 1, 0, 0, 27918538, 12,
];
const ROW14: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 14, 1, 0, 0, 27918538, 12,
];
const ROW15: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 15, 1, 0, 0, 25165962, 12,
];
const ROW16: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 16, 1, 0, 0, 30736576, 12,
];
const ROW17: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 0, 1, 1, 1, 600, 0, 0, 17, 1, 0, 0, 27918688, 1,
];
const ROW18: [i64; 19] = [
    635, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 18, 0, 1, 1, 30736576, 12,
];
const ROW19: [i64; 19] = [
    635, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 19, 0, 1, 1, 30736576, 13,
];
const ROW20: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 20, 0, 0, 0, 28639530, 12,
];
const ROW21: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 21, 0, 0, 0, 28639637, 12,
];
const ROW22: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 22, 0, 0, 0, 24445280, 12,
];
const ROW23: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 23, 0, 0, 0, 34210261, 12,
];
const ROW24: [i64; 19] = [
    38, 0, 1, 0, 0, 1, 1, 0, 1, 1, 600, 0, 0, 24, 0, 0, 0, 40501770, 12,
];
const ROW25: [i64; 19] = [
    28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 25, 0, 0, 0, 28639584, 1,
];
const ROW26: [i64; 19] = [
    28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 26, 0, 0, 0, 16056576, 1,
];
const ROW27: [i64; 19] = [
    28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 27, 0, 0, 0, 27263189, 1,
];
const ROW28: [i64; 19] = [
    28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 28, 0, 0, 0, 13959296, 1,
];
const ROW29: [i64; 19] = [
    28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 29, 0, 0, 0, 13238453, 1,
];
const ROW30: [i64; 19] = [
    28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 30, 0, 0, 0, 27918634, 1,
];
const ROW31: [i64; 19] = [
    28, 0, 1, 0, 0, 1, 1, 0, 1, 3, 1000, 0, 0, 31, 0, 0, 0, 15336032, 1,
];

const ROWS: [[i64; 19]; 32] = [
    ROW0, ROW1, ROW2, ROW3, ROW4, ROW5, ROW6, ROW7, ROW8, ROW9, ROW10, ROW11, ROW12, ROW13, ROW14,
    ROW15, ROW16, ROW17, ROW18, ROW19, ROW20, ROW21, ROW22, ROW23, ROW24, ROW25, ROW26, ROW27,
    ROW28, ROW29, ROW30, ROW31,
];

const OCCUPY: [&[i32]; 32] = [
    &[64],
    &[64],
    &[64],
    &[0],
    &[64],
    &[64],
    &[64],
    &[0],
    &[0],
    &[64, 65],
    &[64, 65],
    &[64],
    &[64],
    &[64, 65],
    &[64, 65],
    &[64],
    &[64],
    &[65],
    &[64],
    &[64],
    &[64, 65],
    &[1, 64, 65],
    &[0, 1, 64, 65],
    &[64, 65, 66, 128],
    &[2, 64, 65, 66, 129, 130],
    &[64, 65],
    &[0, 1],
    &[64, 65],
    &[0],
    &[0],
    &[64, 65, 66],
    &[0, 1, 2, 3],
];

const OVERLAP: [&[i32]; 32] = [
    &[0, 65],
    &[0, 65],
    &[0, 65],
    &[],
    &[0, 65],
    &[0, 65],
    &[0, 65],
    &[1],
    &[1],
    &[0, 1],
    &[0, 1],
    &[0, 65],
    &[0, 1, 65],
    &[0, 1],
    &[0, 1],
    &[0, 65],
    &[0, 65],
    &[0, 1, 2, 64, 66],
    &[0, 1, 65],
    &[0, 1, 65],
    &[0, 1, 66],
    &[0, 2, 66],
    &[2],
    &[0, 1, 2, 67, 129, 130],
    &[0, 1, 67, 128, 131],
    &[0, 1, 2, 66],
    &[2],
    &[0, 1, 66],
    &[1],
    &[1],
    &[0, 1],
    &[4],
];

// `TDATA.CPP:848-887`: the `TEM` suffix token of `<IniName>TEM`.
const TOKENS: [i64; 32] = [
    2999442923, 1286697769, 1733603637, 0, 1122661239, 1100634741, 1305620849, 3058747335, 0,
    4143090729, 1982061357, 3158025871, 3582751075, 1886757645, 398340097, 3323300547, 2158162679,
    0, 2932027719, 1023528019, 242798295, 1927436525, 459807329, 3390093551, 3814818755, 0, 0, 0,
    0, 0, 0, 0,
];

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(TerrainType_TERRAIN_NONE, -1);
    assert_eq!(TerrainType_TERRAIN_FIRST, 0);
    assert_eq!(TerrainType_TERRAIN_TREE1, 0);
    assert_eq!(TerrainType_TERRAIN_ROCK7, 31);
    assert_eq!(TerrainType_TERRAIN_COUNT, 32);
    assert_eq!(TheaterType_THEATER_NONE, -1);
    assert_eq!(TheaterType_THEATER_DESERT, 0);
    assert_eq!(TheaterType_THEATER_JUNGLE, 1);
    assert_eq!(TheaterType_THEATER_TEMPERATE, 2);
    assert_eq!(TheaterType_THEATER_WINTER, 3);
    assert_eq!(TheaterType_THEATER_COUNT, 4);
    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_WOOD, 1);
    assert_eq!(ArmorType_ARMOR_STEEL, 3);
    assert_eq!(ArmorType_ARMOR_COUNT, 5);
    assert_eq!(SNAPSHOT_LEN, 19);
}

#[test]
fn the_table_is_the_thirty_two_shipped_entries() {
    let _serial = serial();
    init();
    for index in 0..32 {
        let terrain = entry(index as i8);
        assert_eq!(c_string(unsafe { ini_name(terrain) }), NAMES[index]);
        // `ImageData` is the theater `Init`'s write, asserted separately; the
        // rest of the row is the shipped construction.
        let mut got = unsafe { snapshot(terrain) };
        got[11] = 0;
        assert_eq!(got, ROWS[index], "entry {index}");
    }
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    init();
    let occupy = [64i16, 32767];
    let overlap = [0i16, 65, 32767];
    let terrain = unsafe {
        construct_fresh(
            TerrainType_TERRAIN_TREE1,
            1,
            2752544,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            c"ABCDEFGHIJ".as_ptr(),
            7,
            800,
            ArmorType_ARMOR_STEEL,
            occupy.as_ptr(),
            overlap.as_ptr(),
        )
    };
    assert_eq!(
        unsafe { snapshot(terrain) },
        [7, 1, 1, 1, 1, 1, 1, 1, 1, 3, 800, 0, 0, 0, 1, 1, 1, 2752544, 1]
    );
    assert_eq!(c_string(unsafe { ini_name(terrain) }), "ABCDEFGH");
    unsafe { destroy(terrain) };
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    let _serial = serial();
    init();
    assert_eq!(
        unsafe { from_name(c"t01".as_ptr()) },
        TerrainType_TERRAIN_TREE1
    );
    assert_eq!(
        unsafe { from_name(c"ROCK7".as_ptr()) },
        TerrainType_TERRAIN_ROCK7
    );
    assert_eq!(
        unsafe { from_name(c"nope".as_ptr()) },
        TerrainType_TERRAIN_NONE
    );
    assert_eq!(
        unsafe { from_name(std::ptr::null()) },
        TerrainType_TERRAIN_NONE
    );
}

#[test]
fn the_offset_lists_are_the_shipped_ones() {
    let _serial = serial();
    init();
    for index in 0..32 {
        let terrain = entry(index as i8);
        let occupy = unsafe { occupy_list(terrain) };
        let overlap = unsafe { overlap_list(terrain) };
        let mut got = Vec::new();
        let mut cursor = 0;
        while unsafe { *occupy.add(cursor) } != 32767 {
            got.push(unsafe { *occupy.add(cursor) } as i32);
            cursor += 1;
        }
        assert_eq!(got, OCCUPY[index], "occupy {index}");
        let mut got = Vec::new();
        let mut cursor = 0;
        while unsafe { *overlap.add(cursor) } != 32767 {
            got.push(unsafe { *overlap.add(cursor) } as i32);
            cursor += 1;
        }
        assert_eq!(got, OVERLAP[index], "overlap {index}");
    }
}

#[test]
fn init_loads_every_theater_token() {
    let _serial = serial();
    set_last_theater(TheaterType_THEATER_NONE);
    init_theater(TheaterType_THEATER_TEMPERATE);
    for (index, &token) in TOKENS.iter().enumerate() {
        assert_eq!(field(entry(index as i8), 11), token, "token {index}");
    }
}

#[test]
fn init_is_gated_by_last_theater() {
    let _serial = serial();
    set_last_theater(TheaterType_THEATER_TEMPERATE);
    reset_radar();
    init_theater(TheaterType_THEATER_TEMPERATE);
    assert_eq!(radar_calls(), 0);
    assert_eq!(last_theater(), TheaterType_THEATER_TEMPERATE);
}

#[test]
fn init_records_the_shipped_radar_request() {
    let _serial = serial();
    set_last_theater(TheaterType_THEATER_NONE);
    reset_radar();
    init_theater(TheaterType_THEATER_TEMPERATE);
    assert_eq!(radar_calls(), 22);
    assert_eq!(
        radar_record(0),
        (TOKENS[0] as i32, 0, 1, 3),
        "the first theater entry is T01"
    );
    // `Get_Radar_Icon` answers NULL, so the icon stays null.
    assert_eq!(field(entry(0), 12), 0);
}

#[test]
fn create_one_of_constructs_the_shipped_type_and_cell() {
    let _serial = serial();
    init();
    reset_create();
    let object = unsafe { create_one_of(entry(1), std::ptr::null_mut()) };
    assert!(!object.is_null());
    assert_eq!(create_record(0), (1, -1));
}

#[test]
fn create_and_place_uses_the_shipped_cell() {
    let _serial = serial();
    init();
    reset_create();
    let placed = unsafe { create_and_place(entry(27), 0x0081, 0) };
    assert!(placed);
    assert_eq!(create_record(0), (27, 0x0081));
}

#[test]
fn coord_fixup_keeps_the_shipped_byte_pairs() {
    let _serial = serial();
    init();
    let terrain = entry(0);
    assert_eq!(unsafe { coord_fixup(terrain, 0x1234_5678) }, 0x1200_5600);
    assert_eq!(unsafe { coord_fixup(terrain, 0xFF00_FF00) }, 0xFF00_FF00);
}

#[test]
fn one_time_is_the_shipped_empty_body() {
    let _serial = serial();
    one_time();
}
