// read off the shipped unit, not guessed
//
// `REDALERT/TDATA.CPP` is 550 own live lines and `TYPE.H:1534-1612` is the
// shape they initialise. Every value below is the shipped spelling: the
// thirty-five static entries in `Init_Heap` order (`TDATA.CPP:74-480`), the
// constructor's writes (`TDATA.CPP:499-545` over `OBJECT.CPP:2173-2204`),
// `Init_Heap` (`:590-640`), `Init` (`:670-704`), `From_Name` (`:719-732`), the
// two offset lists (`:850-887`), `Coord_Fixup` (`:913-916`) and the two
// creation routines (`:801-830`).
//
// The enumerations are `DEFINES.H:421-456` / `:2758-2767` / `:2163-2206` /
// `:1171-1195` / `:2946-2954`; the theater suffixes are `CONST.CPP:649-653`.

use cnc_tdata::{
    as_reference, construct_fresh, coord_fixup, create_and_place, create_one_of, create_record,
    delete_terrain, destroy, from_name, heap_count, heap_ptr, ini_name, init, init_heap,
    init_theater, last_theater, new_terrain, occupy_list, one_time, overlap_list, radar_calls,
    radar_record, reset_create, reset_radar, set_last_theater, snapshot, ArmorType_ARMOR_COUNT,
    ArmorType_ARMOR_NONE, ArmorType_ARMOR_STEEL, ArmorType_ARMOR_WOOD, RTTIType_RTTI_TERRAINTYPE,
    TerrainTypeClass, TerrainType_TERRAIN_COUNT, TerrainType_TERRAIN_FIRST,
    TerrainType_TERRAIN_MINE, TerrainType_TERRAIN_NONE, TerrainType_TERRAIN_TREE1,
    TheaterType_THEATER_COUNT, TheaterType_THEATER_INTERIOR, TheaterType_THEATER_NONE,
    TheaterType_THEATER_SNOW, TheaterType_THEATER_TEMPERATE, SNAPSHOT_LEN,
};

// `Init` writes the table's `ImageData` and `Init_Heap` fills the fixed heap,
// so every case holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
static HEAP: std::sync::Once = std::sync::Once::new();

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The heap is process-global and `Init_Heap` appends thirty-five slots, so it
/// runs exactly once.
fn ensure_heap() {
    HEAP.call_once(init_heap);
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_str()
        .expect("the shipped name is ASCII")
        .to_owned()
}

fn entry(index: i8) -> *mut TerrainTypeClass {
    unsafe { as_reference(index) }
}

fn field(terrain: *const TerrainTypeClass, index: usize) -> i64 {
    unsafe { snapshot(terrain)[index] }
}

const NAMES: [&str; 35] = [
    "T01", "T02", "T03", "T05", "T06", "T07", "T08", "T10", "T11", "T12", "T13", "T14", "T15",
    "T16", "T17", "TC01", "TC02", "TC03", "TC04", "TC05", "ICE01", "ICE02", "ICE03", "ICE04",
    "ICE05", "BOXES01", "BOXES02", "BOXES03", "BOXES04", "BOXES05", "BOXES06", "BOXES07",
    "BOXES08", "BOXES09", "MINE",
];

// `[RTTI, ID, FullName, IsCrushable, IsStealthy, IsSelectable, IsLegalTarget,
// IsInsignificant, IsImmune, IsSentient, IsFootprint, Armor, MaxStrength,
// ImageData, DimensionData, RadarIcon, Type, CenterBase, Theater, IsWaterBased]`,
// the shipped declaration order.
const ROW0: [i64; 20] = [
    25, 0, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 0, 28639349, 3, 0,
];
const ROW1: [i64; 20] = [
    25, 1, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 1, 30736501, 3, 0,
];
const ROW2: [i64; 20] = [
    25, 2, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 2, 31457408, 3, 0,
];
const ROW3: [i64; 20] = [
    25, 3, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 3, 28639392, 3, 0,
];
const ROW4: [i64; 20] = [
    25, 4, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 4, 25886891, 3, 0,
];
const ROW5: [i64; 20] = [
    25, 5, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 5, 28639392, 3, 0,
];
const ROW6: [i64; 20] = [
    25, 6, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 6, 15401109, 3, 0,
];
const ROW7: [i64; 20] = [
    25, 7, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 7, 30081291, 3, 0,
];
const ROW8: [i64; 20] = [
    25, 8, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 8, 30736629, 3, 0,
];
const ROW9: [i64; 20] = [
    25, 9, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 9, 25165973, 3, 0,
];
const ROW10: [i64; 20] = [
    25, 10, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 10, 27984075, 3, 0,
];
const ROW11: [i64; 20] = [
    25, 11, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 11, 27984075, 3, 0,
];
const ROW12: [i64; 20] = [
    25, 12, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 12, 27984075, 3, 0,
];
const ROW13: [i64; 20] = [
    25, 13, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 13, 25165963, 3, 0,
];
const ROW14: [i64; 20] = [
    25, 14, 24, 0, 1, 0, 0, 1, 0, 1, 1, 1, 800, 0, 0, 0, 14, 30736576, 3, 0,
];
const ROW15: [i64; 20] = [
    25, 15, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 15, 28639531, 3, 0,
];
const ROW16: [i64; 20] = [
    25, 16, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 16, 28639637, 3, 0,
];
const ROW17: [i64; 20] = [
    25, 17, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 17, 24445280, 3, 0,
];
const ROW18: [i64; 20] = [
    25, 18, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 18, 34275797, 3, 0,
];
const ROW19: [i64; 20] = [
    25, 19, 24, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 19, 40567307, 3, 0,
];
const ROW20: [i64; 20] = [
    25, 20, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 20, 16777472, 2, 1,
];
const ROW21: [i64; 20] = [
    25, 21, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 21, 16777344, 2, 1,
];
const ROW22: [i64; 20] = [
    25, 22, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 22, 8388864, 2, 1,
];
const ROW23: [i64; 20] = [
    25, 23, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 23, 8388736, 2, 1,
];
const ROW24: [i64; 20] = [
    25, 24, 480, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 24, 8388736, 2, 1,
];
const ROW25: [i64; 20] = [
    25, 25, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 25, 16777344, 4, 0,
];
const ROW26: [i64; 20] = [
    25, 26, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 26, 16777344, 4, 0,
];
const ROW27: [i64; 20] = [
    25, 27, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 27, 16777344, 4, 0,
];
const ROW28: [i64; 20] = [
    25, 28, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 28, 16777344, 4, 0,
];
const ROW29: [i64; 20] = [
    25, 29, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 29, 16777344, 4, 0,
];
const ROW30: [i64; 20] = [
    25, 30, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 30, 16777344, 4, 0,
];
const ROW31: [i64; 20] = [
    25, 31, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 31, 16777344, 4, 0,
];
const ROW32: [i64; 20] = [
    25, 32, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 32, 16777344, 4, 0,
];
const ROW33: [i64; 20] = [
    25, 33, 220, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 33, 16777344, 4, 0,
];
const ROW34: [i64; 20] = [
    25, 34, 505, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 34, 16777344, 3, 0,
];

const ROWS: [[i64; 20]; 35] = [
    ROW0, ROW1, ROW2, ROW3, ROW4, ROW5, ROW6, ROW7, ROW8, ROW9, ROW10, ROW11, ROW12, ROW13, ROW14,
    ROW15, ROW16, ROW17, ROW18, ROW19, ROW20, ROW21, ROW22, ROW23, ROW24, ROW25, ROW26, ROW27,
    ROW28, ROW29, ROW30, ROW31, ROW32, ROW33, ROW34,
];

const OCCUPY: [&[i32]; 35] = [
    &[128],
    &[128],
    &[128],
    &[128],
    &[128],
    &[128],
    &[0],
    &[128, 129],
    &[128, 129],
    &[128],
    &[128],
    &[128, 129],
    &[128, 129],
    &[128],
    &[128],
    &[128, 129],
    &[1, 128, 129],
    &[0, 1, 128, 129],
    &[128, 129, 130, 256],
    &[2, 128, 129, 130, 257, 258],
    &[0, 1, 128, 129],
    &[0, 128],
    &[0, 1],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
    &[0],
];

const OVERLAP: [&[i32]; 35] = [
    &[0, 129],
    &[0, 129],
    &[0, 129],
    &[0, 129],
    &[0, 129],
    &[0, 129],
    &[1],
    &[0, 1],
    &[0, 1],
    &[0, 129],
    &[0, 1, 129],
    &[0, 1],
    &[0, 1],
    &[0, 129],
    &[0, 129],
    &[0, 1, 130],
    &[0, 2, 130],
    &[2],
    &[0, 1, 2, 131, 257, 258],
    &[0, 1, 131, 256, 259],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
];

// `TDATA.CPP:670-704`: the `TEM` suffix token of `<IniName>TEM`.
const TOKENS: [i64; 35] = [
    2999442923, 1286697769, 1733603637, 1122661239, 1100634741, 1305620849, 3058747335, 4143090729,
    1982061357, 3158025871, 3582751075, 1886757645, 398340097, 3323300547, 2158162679, 242798295,
    1927436525, 459807329, 3390093551, 3814818755, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    157858781,
];

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(TerrainType_TERRAIN_NONE, -1);
    assert_eq!(TerrainType_TERRAIN_FIRST, 0);
    assert_eq!(TerrainType_TERRAIN_TREE1, 0);
    assert_eq!(TerrainType_TERRAIN_MINE, 34);
    assert_eq!(TerrainType_TERRAIN_COUNT, 35);
    assert_eq!(TheaterType_THEATER_NONE, -1);
    assert_eq!(TheaterType_THEATER_TEMPERATE, 0);
    assert_eq!(TheaterType_THEATER_SNOW, 1);
    assert_eq!(TheaterType_THEATER_INTERIOR, 2);
    assert_eq!(TheaterType_THEATER_COUNT, 3);
    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_WOOD, 1);
    assert_eq!(ArmorType_ARMOR_STEEL, 3);
    assert_eq!(ArmorType_ARMOR_COUNT, 5);
    assert_eq!(RTTIType_RTTI_TERRAINTYPE, 25);
    assert_eq!(SNAPSHOT_LEN, 20);
}

#[test]
fn the_table_is_the_thirty_five_shipped_entries() {
    let _serial = serial();
    ensure_heap();
    assert_eq!(heap_count(), 35);
    for index in 0..35 {
        let terrain = entry(index as i8);
        assert_eq!(c_string(unsafe { ini_name(terrain) }), NAMES[index]);
        // `ImageData` is the theater `Init`'s write, asserted separately.
        let mut got = unsafe { snapshot(terrain) };
        got[13] = 0;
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
            3,
            2752544,
            true,
            true,
            c"ABCDEFGHIJKLMNOPQRSTUVWXYZ".as_ptr(),
            7,
            occupy.as_ptr(),
            overlap.as_ptr(),
        )
    };
    assert_eq!(
        unsafe { snapshot(terrain) },
        [25, 0, 7, 0, 1, 0, 0, 1, 1, 1, 1, 1, 800, 0, 0, 0, 0, 2752544, 3, 1]
    );
    assert_eq!(
        c_string(unsafe { ini_name(terrain) }),
        "ABCDEFGHIJKLMNOPQRSTUVW"
    );
    unsafe { destroy(terrain) };
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    let _serial = serial();
    ensure_heap();
    assert_eq!(
        unsafe { from_name(c"t01".as_ptr()) },
        TerrainType_TERRAIN_TREE1
    );
    assert_eq!(
        unsafe { from_name(c"MINE".as_ptr()) },
        TerrainType_TERRAIN_MINE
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
    ensure_heap();
    for index in 0..35 {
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
    ensure_heap();
    set_last_theater(TheaterType_THEATER_NONE);
    init_theater(TheaterType_THEATER_TEMPERATE);
    for (index, &token) in TOKENS.iter().enumerate() {
        assert_eq!(field(entry(index as i8), 13), token, "token {index}");
    }
}

#[test]
fn init_is_gated_by_last_theater() {
    let _serial = serial();
    ensure_heap();
    set_last_theater(TheaterType_THEATER_TEMPERATE);
    reset_radar();
    init_theater(TheaterType_THEATER_TEMPERATE);
    assert_eq!(radar_calls(), 0);
    assert_eq!(last_theater(), TheaterType_THEATER_TEMPERATE);
}

#[test]
fn init_records_the_shipped_radar_request() {
    let _serial = serial();
    ensure_heap();
    set_last_theater(TheaterType_THEATER_NONE);
    reset_radar();
    init_theater(TheaterType_THEATER_TEMPERATE);
    assert_eq!(radar_calls(), 21);
    assert_eq!(radar_record(0), (TOKENS[0] as i32, 0, 1, 3));
    assert_eq!(field(entry(0), 15), 0);
}

#[test]
fn create_one_of_constructs_the_shipped_type_and_cell() {
    let _serial = serial();
    ensure_heap();
    reset_create();
    let object = unsafe { create_one_of(entry(1), std::ptr::null_mut()) };
    assert!(!object.is_null());
    assert_eq!(create_record(0), (1, -1));
}

#[test]
fn create_and_place_uses_the_shipped_cell() {
    let _serial = serial();
    ensure_heap();
    reset_create();
    let placed = unsafe { create_and_place(entry(34), 0x0081, 0) };
    assert!(placed);
    assert_eq!(create_record(0), (34, 0x0081));
}

#[test]
fn coord_fixup_keeps_the_shipped_byte_pairs() {
    let _serial = serial();
    ensure_heap();
    let terrain = entry(0);
    assert_eq!(unsafe { coord_fixup(terrain, 0x1234_5678) }, 0x1200_5600);
    assert_eq!(unsafe { coord_fixup(terrain, 0xFF00_FF00) }, 0xFF00_FF00);
}

#[test]
fn the_heap_round_trips_operator_new_and_delete() {
    let _serial = serial();
    ensure_heap();
    let before = heap_count();
    assert_eq!(before, 35);
    let pointer = unsafe { new_terrain() };
    assert!(!pointer.is_null());
    assert_eq!(heap_count(), before + 1);
    assert_eq!(unsafe { heap_ptr(before) }, pointer);
    unsafe { delete_terrain(pointer) };
    assert_eq!(heap_count(), before);
}

#[test]
fn one_time_is_the_shipped_empty_body() {
    let _serial = serial();
    one_time();
}
