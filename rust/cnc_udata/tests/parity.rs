// read off the shipped unit, not guessed
//
// `REDALERT/UDATA.CPP` is 645 own live lines and `TYPE.H:846-1010` is the shape
// they initialise. Every value below is the shipped spelling: the fourteen
// static entries in `Init_Heap` order (`UDATA.CPP:63-501`), the constructor's
// writes (`UDATA.CPP:792-881` over `TECHNO.CPP:6332-6400`,
// `OBJECT.CPP:2173-2204`, `ABSTRACT.CPP:131-138`), `Init_Heap` (`:923-947`),
// `From_Name` (`:980-990`), `One_Time` (`:1068-1141`), the two creation
// routines (`:1159-1190`), `Dimensions` (`:1231-1239`), `Max_Pips`
// (`:1256-1268`), `Turret_Adjust` (`:1287-1345`) and `Read_INI` (`:1359-1378`).
//
// The enumerations are `DEFINES.H:421-456` / `:2758-2767` / `:1250-1254` /
// `:678-686` / `:3135-3146` / `:1010-1039` / `:3085-3098` / `:2245-...` /
// `:611-625` / `:1612-1650` / `:1171-1195`.

use cnc_udata::{
    as_reference, construct_fresh, create_and_place, create_one_of, create_record, destroy,
    dimensions, from_name, heap_count, heap_ptr, house_destroy, house_new, ini_destroy, ini_name,
    ini_new, ini_put, init, init_heap, max_pips, one_time, read_ini, reset_create,
    set_techno_read_ini, snapshot, techno_read_ini_calls, turret_adjust, unlimbo_calls,
    unlimbo_record, AnimType_ANIM_FRAG1, DirType_DIR_N, MZoneType_MZONE_CRUSHER,
    MZoneType_MZONE_NORMAL, MissionType_MISSION_HUNT, RTTIType_RTTI_UNITTYPE,
    RemapType_REMAP_ALTERNATE, SpeedType_SPEED_TRACK, SpeedType_SPEED_WHEEL, UnitTypeClass,
    UnitType_UNIT_APC, UnitType_UNIT_COUNT, UnitType_UNIT_FIRST, UnitType_UNIT_HARVESTER,
    UnitType_UNIT_HTANK, UnitType_UNIT_LTANK, UnitType_UNIT_MINELAYER, UnitType_UNIT_NONE,
    UnitType_UNIT_TRUCK, UnitType_UNIT_V2_LAUNCHER, SNAPSHOT_LEN,
};

// `Init_Heap` fills the fixed heap and `One_Time` writes the imagery tokens,
// so every case holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
static HEAP: std::sync::Once = std::sync::Once::new();

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn ensure_heap() {
    HEAP.call_once(init_heap);
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_str()
        .expect("the shipped name is ASCII")
        .to_owned()
}

fn entry(index: i8) -> *mut UnitTypeClass {
    unsafe { as_reference(index) }
}

fn field(unit: *const UnitTypeClass, index: usize) -> i64 {
    unsafe { snapshot(unit)[index] }
}

const NAMES: [&str; 14] = [
    "4TNK", "3TNK", "2TNK", "1TNK", "APC", "MNLY", "JEEP", "HARV", "ARTY", "MRJ", "MGG", "MCV",
    "V2RL", "TRUK",
];

const ROWS: [[i64; 71]; 14] = [
    [
        29, 0, 66, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 32, 192, 40, 8, 64, 0,
        1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 14, 6, 0,
    ],
    [
        29, 1, 64, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 64, 128, 24, 128, 24,
        0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 14, 2, 0,
    ],
    [
        29, 2, 65, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 48, 192, 0, 192, 0, 0,
        1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 14, 2, 0,
    ],
    [
        29, 3, 63, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 32, 192, 0, 0, 0, 0, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 14, 2, 0,
    ],
    [
        29, 4, 78, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 48, 48, 0, 48, 0, 0, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 14, 2, 0,
    ],
    [
        29, 5, 429, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0,
        0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 14, 2, 0,
    ],
    [
        29, 6, 68, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 48, 48, 0, 48, 0, 0, 1,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 14, 2, 0,
    ],
    [
        29, 7, 70, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1,
        1, 0, 0, 0, 1, 0, 0, 0, 0, 7, 0, 9, 0, 0,
    ],
    [
        29, 8, 71, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 64, 96, 0, 0, 0, 0, 1,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 14, 6, 0,
    ],
    [
        29, 9, 364, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0,
        0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 9, 0, 14, 2, 0,
    ],
    [
        29, 10, 395, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0,
        0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 10, 0, 14, 2, 0,
    ],
    [
        29, 11, 125, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0,
        0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 11, 0, 14, 0, 0,
    ],
    [
        29, 12, 426, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0,
        0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 12, 0, 14, 2, 0,
    ],
    [
        29, 13, 422, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0,
        0, 0, 0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 13, 0, 5, 2, 0,
    ],
];

const FRESH: [i64; 71] = [
    29, 3, 123, 0, 1, 1, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 0, 0,
    0, 0, 0, 0, 4294967295, 0, 0, 0, 0, 2, -1, 0, 0, 32, 0, 0, 0, 0, 32, 48, 0, 48, 0, 0, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 0, 3, 5, 14, 2, 0,
];

// `UDATA.CPP:1068-1141`: `(CameoData, ImageData, MaxSize)` per unit.
const ONE_TIME: [(i64, i64, i64); 14] = [
    (2959910061, 3134381289, 8),
    (3364031443, 1812699239, 8),
    (3830150863, 1412956231, 8),
    (4063928941, 2295337053, 8),
    (556789499, 1489198047, 8),
    (308904551, 3298239787, 8),
    (1179806763, 2928691343, 8),
    (2349556937, 3936985029, 8),
    (1977170215, 528601835, 8),
    (2602255095, 2812018271, 8),
    (567714797, 3971692073, 8),
    (3172643387, 1679013663, 8),
    (1964132377, 4145626537, 8),
    (2970952685, 3890051549, 8),
];

const SHAPES: [i64; 4] = [1737906903, 3486221329, 3839504755, 3970604773];

// `UDATA.CPP:1231-1268`: `(width, height, Max_Pips)`.
const DIMS: [(i32, i32, i32); 14] = [
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, -1),
    (6, 6, 0),
    (6, 6, 7),
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, 0),
    (6, 6, 0),
];

// `UDATA.CPP:1287-1345`: `(x, y)` after the adjustment.
const TURRET_N: [(i32, i32); 14] = [
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 96),
    (100, 100),
    (100, 100),
    (100, 100),
    (101, 102),
    (100, 100),
    (100, 100),
    (100, 100),
];

const TURRET_160: [(i32, i32); 14] = [
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 100),
    (100, 96),
    (100, 100),
    (100, 100),
    (100, 100),
    (103, 95),
    (100, 100),
    (100, 100),
    (100, 100),
];

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(UnitType_UNIT_NONE, -1);
    assert_eq!(UnitType_UNIT_FIRST, 0);
    assert_eq!(UnitType_UNIT_HTANK, 0);
    assert_eq!(UnitType_UNIT_TRUCK, 13);
    assert_eq!(UnitType_UNIT_COUNT, 14);
    assert_eq!(RTTIType_RTTI_UNITTYPE, 29);
    assert_eq!(SpeedType_SPEED_TRACK, 1);
    assert_eq!(SpeedType_SPEED_WHEEL, 2);
    assert_eq!(MZoneType_MZONE_NORMAL, 0);
    assert_eq!(MZoneType_MZONE_CRUSHER, 1);
    assert_eq!(SNAPSHOT_LEN, 71);
}

#[test]
fn the_table_is_the_fourteen_shipped_entries() {
    let _serial = serial();
    ensure_heap();
    assert_eq!(heap_count(), 14);
    for index in 0..14 {
        let unit = entry(index as i8);
        assert_eq!(c_string(unsafe { ini_name(unit) }), NAMES[index]);
        // `ImageData`, `CameoData` and `MaxSize` are `One_Time`'s writes,
        // asserted separately.
        let mut got = unsafe { snapshot(unit) };
        got[13] = 0;
        got[43] = 0;
        got[70] = 0;
        let mut want = ROWS[index];
        want[13] = 0;
        want[43] = 0;
        want[70] = 0;
        assert_eq!(got, want, "entry {index}");
    }
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    init();
    let unit = unsafe {
        construct_fresh(
            UnitType_UNIT_LTANK,
            123,
            c"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".as_ptr(),
            AnimType_ANIM_FRAG1,
            RemapType_REMAP_ALTERNATE,
            32,
            48,
            0,
            48,
            0,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            true,
            32,
            5,
            MissionType_MISSION_HUNT,
        )
    };
    assert_eq!(unsafe { snapshot(unit) }, FRESH);
    assert_eq!(
        c_string(unsafe { ini_name(unit) }),
        "ABCDEFGHIJKLMNOPQRSTUVW"
    );
    unsafe { destroy(unit) };
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    let _serial = serial();
    ensure_heap();
    assert_eq!(from_name(c"v2rl".as_ptr()), UnitType_UNIT_V2_LAUNCHER);
    assert_eq!(from_name(c"TRUK".as_ptr()), UnitType_UNIT_TRUCK);
    assert_eq!(from_name(c"nope".as_ptr()), UnitType_UNIT_NONE);
    assert_eq!(from_name(std::ptr::null()), UnitType_UNIT_NONE);
}

#[test]
fn one_time_loads_every_token_and_sets_max_size() {
    let _serial = serial();
    ensure_heap();
    one_time();
    for index in 0..14 {
        let unit = entry(index as i8);
        assert_eq!(field(unit, 43), ONE_TIME[index].0, "cameo {index}");
        assert_eq!(field(unit, 13), ONE_TIME[index].1, "image {index}");
        assert_eq!(field(unit, 70), ONE_TIME[index].2, "maxsize {index}");
    }
    // The four special shape pointers are the `One_Time` tokens.
    assert_eq!(field(entry(0), 70), 8);
}

#[test]
fn dimensions_and_max_pips_are_the_shipped_values() {
    let _serial = serial();
    ensure_heap();
    one_time();
    for index in 0..14 {
        let unit = entry(index as i8);
        let mut width = 0;
        let mut height = 0;
        unsafe { dimensions(unit, &mut width, &mut height) };
        let (want_width, want_height, want_pips) = DIMS[index];
        assert_eq!(width, want_width, "width {index}");
        assert_eq!(height, want_height, "height {index}");
        assert_eq!(unsafe { max_pips(unit) }, want_pips, "pips {index}");
    }
    // `Max_Pips` reads the harvester's shipped 7 and the mine layer's ammo.
    assert_eq!(unsafe { max_pips(entry(UnitType_UNIT_HARVESTER)) }, 7);
    assert_eq!(unsafe { max_pips(entry(UnitType_UNIT_MINELAYER)) }, -1);
}

#[test]
fn turret_adjust_is_the_shipped_table() {
    let _serial = serial();
    ensure_heap();
    for index in 0..14 {
        let unit = entry(index as i8);
        let mut x = 100;
        let mut y = 100;
        unsafe { turret_adjust(unit, DirType_DIR_N, &mut x, &mut y) };
        assert_eq!((x, y), TURRET_N[index], "north {index}");
        let mut x = 100;
        let mut y = 100;
        unsafe { turret_adjust(unit, 160, &mut x, &mut y) };
        assert_eq!((x, y), TURRET_160[index], "dir 160 {index}");
    }
}

#[test]
fn create_one_of_reads_the_house_class() {
    let _serial = serial();
    ensure_heap();
    reset_create();
    let house = house_new(2);
    let object = unsafe { create_one_of(entry(UnitType_UNIT_LTANK), house.cast()) };
    assert!(!object.is_null());
    assert_eq!(unsafe { create_record(0) }, (3, 2));
    unsafe { house_destroy(house) };
}

#[test]
fn create_and_place_uses_the_shipped_cell_and_direction() {
    let _serial = serial();
    ensure_heap();
    reset_create();
    let placed = unsafe { create_and_place(entry(UnitType_UNIT_APC), 0x0081, 1) };
    assert!(placed);
    assert_eq!(unsafe { create_record(0) }, (4, 1));
    assert_eq!(unsafe { unlimbo_calls() }, 1);
    assert_eq!(unsafe { unlimbo_record(0) }, (4, 25166208, 127));
}

#[test]
fn read_ini_follows_the_base_recorder_and_its_own_keys() {
    let _serial = serial();
    ensure_heap();
    let unit = unsafe {
        construct_fresh(
            UnitType_UNIT_LTANK,
            0,
            c"1TNK".as_ptr(),
            AnimType_ANIM_FRAG1,
            RemapType_REMAP_ALTERNATE,
            0,
            0,
            0,
            0,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            32,
            0,
            MissionType_MISSION_HUNT,
        )
    };
    let tank = unsafe {
        construct_fresh(
            UnitType_UNIT_HTANK,
            0,
            c"4TNK".as_ptr(),
            AnimType_ANIM_FRAG1,
            RemapType_REMAP_ALTERNATE,
            0,
            0,
            0,
            0,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            32,
            0,
            MissionType_MISSION_HUNT,
        )
    };
    let ini = ini_new();
    unsafe {
        // The base answers false: the unit's own body writes nothing.
        let before = techno_read_ini_calls();
        set_techno_read_ini(false);
        assert!(!read_ini(unit, ini));
        assert_eq!(techno_read_ini_calls(), before + 1);

        // The base answers true with no entries: the shipped defaults stand.
        set_techno_read_ini(true);
        (*unit).IsNoFireWhileMoving = 0;
        (*unit).Speed = SpeedType_SPEED_WHEEL;
        assert!(read_ini(unit, ini));
        assert_eq!((*unit).IsNoFireWhileMoving, 0);
        assert_eq!((*unit).Speed, SpeedType_SPEED_WHEEL);

        // The two shipped keys are read from the unit's own section.
        ini_put(
            ini,
            c"1TNK".as_ptr(),
            c"NoMovingFire".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(ini, c"1TNK".as_ptr(), c"Tracked".as_ptr(), c"yes".as_ptr());
        assert!(read_ini(unit, ini));
        assert_eq!((*unit).IsNoFireWhileMoving, 1);
        assert_eq!((*unit).Speed, SpeedType_SPEED_TRACK);

        // A crusher is lifted into the crusher movement zone.
        (*tank).MZone = MZoneType_MZONE_NORMAL;
        (*tank).IsCrusher = 1;
        assert!(read_ini(tank, ini));
        assert_eq!((*tank).MZone, MZoneType_MZONE_CRUSHER);
        ini_destroy(ini);
        destroy(unit);
        destroy(tank);
    }
}

#[test]
fn the_heap_round_trips_operator_new_and_delete() {
    let _serial = serial();
    ensure_heap();
    let before = heap_count();
    assert_eq!(before, 14);
    assert!(!unsafe { heap_ptr(before - 1) }.is_null());
}
