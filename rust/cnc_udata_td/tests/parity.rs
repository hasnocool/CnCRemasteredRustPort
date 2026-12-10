// read off the shipped unit, not guessed
//
// `TIBERIANDAWN/UDATA.CPP` is 1456 own live lines and `TYPE.H:858-1070` is the
// shape they initialise. Every value below is the shipped spelling: the
// twenty-two static records (`UDATA.CPP:52-1353`), the `Pointers` array
// (`:1359-1384`), the forty-eight-argument constructor (`:1406-1501` over
// `TECHNO.CPP:149-230`), `Occupy_List` (`:1523-1532`), `From_Name`
// (`:1552-1562`), `One_Time` (`:1640-1688`), the theater `Init`
// (`:1726-1755`), the two creation routines (`:1774-1804`),
// `Who_Can_Build_Me` (`:1831-1853`), `As_Reference` (`:1870-1873`),
// `Dimensions` (`:1894-1904`), `Repair_Cost` (`:1921-1924`), `Repair_Step`
// (`:1942-1945`) and `Max_Pips` (`:1964-1973`).
//
// The enumerations are `DEFINES.H:193-219` / `:485-517` / `:611-625` /
// `:655-670` / `:1414-1540` / `:1806-1845` / `:1849-1858` / `:1987-1996` /
// `:2118-2140` / `:2162-2176` / `:899-925` / `:1009-1040`.

use cnc_udata_td::{
    as_reference, construct_fresh, create_and_place, create_calls, create_one_of, create_record,
    destroy, dimensions, from_name, ini_name, init, init_theater, max_pips, occupy_list, one_time,
    repair_cost, repair_step, reset_create, snapshot, unlimbo_calls, unlimbo_record,
    who_can_build_me, AnimType_ANIM_ART_EXP1, AnimType_ANIM_NAPALM2, ArmorType_ARMOR_WOOD,
    DirType_DIR_MAX, DirType_DIR_N, HouseClass, HouseTypeClass, HousesType_HOUSE_BAD,
    HousesType_HOUSE_GOOD, MPHType_MPH_FAST, MPHType_MPH_MEDIUM, MPHType_MPH_MEDIUM_SLOW,
    MissionType_MISSION_DECONSTRUCTION, MissionType_MISSION_GUARD, MissionType_MISSION_HARVEST,
    MissionType_MISSION_HUNT, RTTIType_RTTI_UNITTYPE, SpeedType_SPEED_TRACK,
    TheaterType_THEATER_DESERT, TheaterType_THEATER_WINTER, UnitTypeClass, UnitType_UNIT_APC,
    UnitType_UNIT_COUNT, UnitType_UNIT_FIRST, UnitType_UNIT_GUNBOAT, UnitType_UNIT_HTANK,
    UnitType_UNIT_NONE, UnitType_UNIT_STEG, SNAPSHOT_LEN,
};

const NAMES: [&str; 22] = [
    "HTNK", "MTNK", "LTNK", "STNK", "FTNK", "VICE", "APC", "MSAM", "JEEP", "BGGY", "HARV", "ARTY",
    "MLRS", "LST", "MHQ", "BOAT", "MCV", "BIKE", "TRIC", "TREX", "RAPT", "STEG",
];

const EXPECTED_SNAPSHOT: [[i64; SNAPSHOT_LEN]; 22] = [
    [
        88, 0, 0, 1, 1, 0, 0, 0, 1, 3, 600, 0, 0, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 4, 1500, 13, 5,
        131072, 38, 80, 12, -1, 1017, 0, 11, 13, 1, 0, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1, 5, 0,
        13, 7, 0,
    ],
    [
        87, 0, 0, 1, 1, 0, 0, 0, 1, 3, 400, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 1, 0, 3, 800, 7, 3, 0,
        45, 62, 18, -1, 1017, 0, 10, -1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1, 5, 0, 13, 3, 0,
    ],
    [
        86, 0, 0, 1, 1, 0, 0, 0, 1, 3, 300, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 1, 0, 3, 600, 5, 3, 0,
        26, 56, 18, -1, 1018, 0, 9, -1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2, 1, 5, 0, 13, 2, 0,
    ],
    [
        85, 0, 1, 1, 1, 0, 0, 0, 1, 2, 110, 0, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 4, 900, 12, 5, 16,
        32, 81, 30, -1, 1018, 0, 4, -1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 3, 1, 5, 0, 13, 3, 0,
    ],
    [
        84, 0, 0, 1, 1, 0, 0, 0, 1, 3, 300, 0, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 4, 800, 9, 4, 16,
        32, 66, 18, -1, 1018, 0, 6, -1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 4, 1, 5, 0, 13, 10, 0,
    ],
    [
        651, 0, 1, 1, 1, 1, 0, 0, 1, 1, 150, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 4, 800, 1, 99, 0,
        36, 20, 18, -1, 1023, 0, 7, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 5, 1, 5, 0, 13, 9, 0,
    ],
    [
        110, 0, 0, 1, 1, 0, 0, 0, 1, 3, 200, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 0, 1, 4, 700, 5, 4,
        32768, 32, 15, 35, -1, 1019, 0, 16, -1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 6, 1, 5, 0, 13,
        3, 0,
    ],
    [
        92, 0, 0, 1, 1, 0, 0, 0, 1, 2, 100, 0, 0, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 4, 800, 11, 7,
        2097152, 90, 72, 18, -1, 1019, 0, 14, -1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 7, 1, 5, 0,
        4, 7, 0,
    ],
    [
        94, 0, 0, 1, 1, 0, 0, 0, 1, 2, 150, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 1, 0, 2, 400, 5, 2, 0,
        32, 41, 30, -1, 1017, 0, 16, -1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 8, 3, 10, 0, 13, 2, 0,
    ],
    [
        89, 0, 0, 1, 1, 0, 0, 0, 1, 2, 140, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 1, 0, 2, 300, 5, 4, 0,
        32, 42, 30, -1, 1018, 0, 16, -1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 3, 10, 0, 13, 2, 0,
    ],
    [
        98, 0, 0, 1, 1, 0, 0, 0, 1, 2, 600, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 1, 0, 2, 1400, 7, 2, 128,
        0, 85, 12, -1, 1019, 0, -1, -1, 1, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 10, 3, 5, 0, 8, 0, 0,
    ],
    [
        99, 0, 0, 1, 1, 0, 0, 0, 1, 2, 75, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 4, 450, 9, 6, 0,
        221, 73, 12, -1, 1018, 0, 15, -1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 11, 1, 2, 0, 13, 7,
        0,
    ],
    [
        100, 0, 0, 1, 1, 0, 0, 0, 1, 2, 120, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 1, 0, 4, 750, 98, 7, 4,
        80, 30, 18, 2, 1018, 0, 22, -1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 12, 1, 5, 0, 13, 3, 0,
    ],
    [
        107, 0, 0, 0, 0, 1, 1, 0, 1, 2, 400, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 3, 300, 99, 99, 0,
        0, 40, 30, -1, 1019, 0, -1, -1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 13, 5, 127, 0, 13, 0,
        0,
    ],
    [
        93, 0, 0, 1, 1, 0, 0, 0, 1, 2, 110, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 5, 600, 99, 99, 0,
        0, 100, 18, -1, 1019, 0, -1, -1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 14, 1, 5, 0, 13, 3, 0,
    ],
    [
        156, 0, 0, 1, 1, 1, 0, 0, 1, 3, 700, 0, 0, 1, 0, 1, 0, 1, 1, 0, 0, 1, 0, 5, 300, 99, 99, 0,
        205, 40, 8, -1, 1019, 0, 17, -1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 15, 6, 1, 14, 4, 0, 0,
    ],
    [
        157, 0, 0, 1, 1, 0, 0, 0, 1, 2, 600, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 2, 5000, 15, 7,
        2097152, 0, 86, 12, -1, 1019, 0, -1, -1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 16, 3, 5, 0,
        13, 0, 0,
    ],
    [
        158, 0, 0, 1, 1, 0, 0, 0, 1, 1, 160, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 2, 500, 5, 2, 0,
        32, 45, 40, -1, 1018, 0, 4, -1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 17, 3, 10, 0, 13, 2, 0,
    ],
    [
        235, 0, 1, 1, 1, 0, 0, 0, 1, 3, 700, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 5, 0, 99, 99, 0,
        80, 50, 8, -1, 8, 0, 23, -1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 18, 1, 5, 0, 4, 73, 0,
    ],
    [
        234, 0, 1, 1, 1, 0, 0, 0, 1, 3, 750, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 5, 0, 99, 99, 0,
        124, 50, 18, -1, 8, 0, 24, -1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 19, 1, 5, 0, 4, 74, 0,
    ],
    [
        236, 0, 1, 1, 1, 0, 0, 0, 1, 3, 180, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 5, 0, 99, 99, 0,
        124, 50, 40, -1, 8, 0, 24, -1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 20, 1, 5, 0, 4, 76, 0,
    ],
    [
        237, 0, 1, 1, 1, 0, 0, 0, 1, 3, 600, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 5, 0, 99, 99, 0,
        80, 50, 8, -1, 8, 0, 23, -1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 21, 1, 5, 0, 4, 75, 0,
    ],
];

// (ImageData, CameoData, MaxSize) after `One_Time`.
const TOKENS: [(i64, i64, i64); 22] = [
    (1259911373, 739646947, 8),
    (1956121081, 3933189463, 8),
    (987076609, 3614022287, 8),
    (143050567, 1635899445, 8),
    (1331213963, 1501425817, 8),
    (2131261143, 0, 8),
    (1489198047, 2847503869, 8),
    (2152910897, 983197375, 26),
    (2928691343, 1887098989, 8),
    (405043721, 4047372039, 8),
    (3936985029, 342478699, 8),
    (528601835, 376088337, 8),
    (2823028813, 2309185091, 26),
    (3882640055, 0, 8),
    (3331088069, 1092200427, 8),
    (3959069133, 0, 8),
    (1679013663, 3592110909, 8),
    (2665731811, 3029821537, 8),
    (1554850033, 0, 8),
    (910551049, 0, 8),
    (2158684971, 0, 8),
    (1609619793, 0, 8),
];

const INIT_TOKENS: [i64; 22] = [
    1528791361, 2474938107, 1093356637, 3798122953, 1536737111, 0, 1142396001, 2893836595,
    365137169, 1935084133, 1951599225, 528036933, 2290584743, 0, 2046766783, 0, 4211067681,
    2707799791, 0, 0, 0, 0,
];

const DIMS: [(i32, i32, i32, i32); 22] = [
    (6, 6, 4, 0),
    (6, 6, 3, 0),
    (6, 6, 3, 0),
    (6, 6, 13, 0),
    (6, 6, 4, 0),
    (6, 6, 8, 0),
    (6, 6, 6, 5),
    (20, 20, 13, 0),
    (6, 6, 4, 0),
    (6, 6, 3, 0),
    (6, 6, 4, 7),
    (6, 6, 10, 0),
    (20, 20, 10, 0),
    (6, 6, 1, 5),
    (6, 6, 9, 0),
    (46, 18, 0, 0),
    (6, 6, 13, 0),
    (6, 6, 5, 0),
    (6, 6, 0, 0),
    (6, 6, 0, 0),
    (6, 6, 0, 0),
    (6, 6, 0, 0),
];

// The table's statics are shared; every mutating case takes this lock.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

fn entry(index: i8) -> *const UnitTypeClass {
    init();
    unsafe { as_reference(index) }
}

fn field(unit: *const UnitTypeClass, index: usize) -> i64 {
    unsafe { snapshot(unit)[index] }
}

#[test]
fn the_enumerators_are_the_shipped_ones() {
    init();
    assert_eq!(UnitType_UNIT_NONE, -1);
    assert_eq!(UnitType_UNIT_HTANK, 0);
    assert_eq!(UnitType_UNIT_STEG, 21);
    assert_eq!(UnitType_UNIT_COUNT, 22);
    assert_eq!(UnitType_UNIT_FIRST, 0);
    assert_eq!(RTTIType_RTTI_UNITTYPE, 4);
    assert_eq!(MissionType_MISSION_GUARD, 4);
    assert_eq!(MissionType_MISSION_HARVEST, 8);
    assert_eq!(MissionType_MISSION_HUNT, 13);
    assert_eq!(MissionType_MISSION_DECONSTRUCTION, 18);
    assert_eq!(SpeedType_SPEED_TRACK, 1);
    assert_eq!(MPHType_MPH_MEDIUM, 18);
    assert_eq!(MPHType_MPH_FAST, 40);
    assert_eq!(DirType_DIR_N, 0);
    assert_eq!(DirType_DIR_MAX, 254);
    assert_eq!(TheaterType_THEATER_DESERT, 0);
    assert_eq!(TheaterType_THEATER_WINTER, 3);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_BAD, 1);
    assert_eq!(ArmorType_ARMOR_WOOD, 1);
    assert_eq!(AnimType_ANIM_NAPALM2, 9);
}

#[test]
fn the_table_is_the_twenty_two_shipped_entries() {
    let _guard = serial();
    init();
    assert_eq!(SNAPSHOT_LEN, 55);
    for index in 0..22 {
        let unit = entry(index);
        assert_eq!(c_string(unsafe { ini_name(unit) }), NAMES[index as usize]);
        // `One_Time`/`Init` mutate `ImageData`, `CameoData` and `MaxSize`
        // (indices 11, 33 and 54); those are pinned by their own cases below.
        let got = unsafe { snapshot(unit) };
        let want = EXPECTED_SNAPSHOT[index as usize];
        for field in 0..SNAPSHOT_LEN {
            if field == 11 || field == 33 || field == 54 {
                continue;
            }
            assert_eq!(got[field], want[field], "entry {index} field {field}");
        }
    }
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    init();
    assert_eq!(unsafe { from_name(c"HTNK".as_ptr()) }, UnitType_UNIT_HTANK);
    assert_eq!(unsafe { from_name(c"mcv".as_ptr()) }, 16);
    assert_eq!(unsafe { from_name(c"STEG".as_ptr()) }, UnitType_UNIT_STEG);
    assert_eq!(unsafe { from_name(c"nope".as_ptr()) }, UnitType_UNIT_NONE);
    assert_eq!(unsafe { from_name(std::ptr::null()) }, UnitType_UNIT_NONE);
}

#[test]
fn one_time_loads_every_shape_and_sets_max_size() {
    let _guard = serial();
    init();
    one_time();
    for index in 0..22 {
        let unit = entry(index);
        let (image, cameo, max_size) = TOKENS[index as usize];
        assert_eq!(field(unit, 11), image);
        assert_eq!(field(unit, 33), cameo);
        assert_eq!(field(unit, 54), max_size);
    }
}

#[test]
fn init_loads_the_theater_cameos() {
    let _guard = serial();
    init();
    init_theater(TheaterType_THEATER_DESERT);
    for index in 0..22 {
        assert_eq!(field(entry(index), 33), INIT_TOKENS[index as usize]);
    }
}

#[test]
fn occupy_list_is_the_shipped_gunboat_list() {
    init();
    let list = unsafe { occupy_list(entry(UnitType_UNIT_GUNBOAT)) };
    let values: Vec<i16> = (0..4).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(values, vec![0, -1, 1, 32767]);
    let list = unsafe { occupy_list(entry(UnitType_UNIT_HTANK)) };
    let values: Vec<i16> = (0..2).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(values, vec![0, 32767]);
}

#[test]
fn dimensions_repair_and_pips_are_the_shipped_answers() {
    let _guard = serial();
    init();
    one_time();
    for index in 0..22 {
        let unit = entry(index);
        let (width, height, cost, pips) = DIMS[index as usize];
        let mut got_width = 0;
        let mut got_height = 0;
        unsafe { dimensions(unit, &mut got_width, &mut got_height) };
        assert_eq!((got_width, got_height), (width, height));
        assert_eq!(unsafe { repair_cost(unit) }, cost);
        assert_eq!(unsafe { repair_step(unit) }, 4);
        assert_eq!(unsafe { max_pips(unit) }, pips);
    }
}

#[test]
fn create_one_of_constructs_the_shipped_type_and_house() {
    let _guard = serial();
    init();
    reset_create();
    let mut house_type: HouseTypeClass = unsafe { std::mem::zeroed() };
    house_type.House = HousesType_HOUSE_GOOD;
    let mut house: HouseClass = unsafe { std::mem::zeroed() };
    house.Class = &mut house_type;
    let object = unsafe { create_one_of(entry(UnitType_UNIT_HTANK), (&raw mut house).cast()) };
    assert!(!object.is_null());
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (0, 0));
}

#[test]
fn create_and_place_uses_the_shipped_cell_coord_and_random_pick() {
    let _guard = serial();
    init();
    reset_create();
    let placed =
        unsafe { create_and_place(entry(UnitType_UNIT_APC), 0x0081, HousesType_HOUSE_BAD) };
    assert!(placed);
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (6, 1));
    assert_eq!(unlimbo_calls(), 1);
    assert_eq!(unlimbo_record(0), (6, 0x0280_0180, 127));
}

#[test]
fn who_can_build_me_walks_the_shipped_factory_rules() {
    let _guard = serial();
    init();
    cnc_udata_td::buildings_clear();
    let index = unsafe {
        cnc_udata_td::buildings_add(
            false,
            true,
            false,
            HousesType_HOUSE_GOOD,
            MissionType_MISSION_GUARD,
            HousesType_HOUSE_GOOD,
            RTTIType_RTTI_UNITTYPE,
        )
    };
    assert_eq!(index, 0);
    assert_eq!(cnc_udata_td::buildings_count(), 1);
    let unit = entry(UnitType_UNIT_HTANK);
    let found = unsafe { who_can_build_me(unit, false, false, HousesType_HOUSE_GOOD) };
    assert!(!found.is_null());
    let wrong = unsafe { who_can_build_me(unit, false, false, HousesType_HOUSE_BAD) };
    assert!(wrong.is_null());
    let legal = unsafe { who_can_build_me(unit, false, true, HousesType_HOUSE_GOOD) };
    assert!(!legal.is_null());
    cnc_udata_td::buildings_clear();
    unsafe {
        cnc_udata_td::buildings_add(
            false,
            true,
            false,
            HousesType_HOUSE_GOOD,
            MissionType_MISSION_DECONSTRUCTION,
            HousesType_HOUSE_GOOD,
            RTTIType_RTTI_UNITTYPE,
        )
    };
    let deconstructing = unsafe { who_can_build_me(unit, false, false, HousesType_HOUSE_GOOD) };
    assert!(deconstructing.is_null());
    cnc_udata_td::buildings_clear();
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    init();
    let fresh = unsafe {
        construct_fresh(
            UnitType_UNIT_HTANK,
            88,
            c"HTNK".as_ptr(),
            AnimType_ANIM_ART_EXP1,
            5,
            131072,
            true,
            true,
            false,
            false,
            false,
            false,
            true,
            false,
            false,
            true,
            true,
            false,
            false,
            true,
            true,
            true,
            true,
            true,
            false,
            false,
            false,
            true,
            true,
            false,
            false,
            false,
            -1,
            600,
            4,
            1500,
            13,
            80,
            80,
            1017,
            cnc_udata_td::WeaponType_WEAPON_120MM,
            cnc_udata_td::WeaponType_WEAPON_MAMMOTH_TUSK,
            cnc_udata_td::ArmorType_ARMOR_STEEL,
            SpeedType_SPEED_TRACK,
            MPHType_MPH_MEDIUM_SLOW,
            5,
            0,
            MissionType_MISSION_HUNT,
        )
    };
    assert_eq!(c_string(unsafe { ini_name(fresh) }), "HTNK");
    assert_eq!(unsafe { snapshot(fresh) }, EXPECTED_SNAPSHOT[0]);
    unsafe { destroy(fresh) };
}
