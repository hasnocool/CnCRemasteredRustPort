// read off the shipped unit, not guessed
//
// `REDALERT/IDATA.CPP` is 1046 own live lines and `TYPE.H:1113-1255` is the
// shape they initialise. Every value below is the shipped spelling: the
// twenty-four static records (`IDATA.CPP:495-1029`), `Init_Heap`
// (`:1173-1210`), the eighteen-argument constructor (`:1047-1130` over
// `TECHNO.CPP:6332-6400`), `Create_One_Of` (`:1228-1231`),
// `Create_And_Place` (`:1252-1266`), `Occupy_List` (`:1285-1290`),
// `From_Name` (`:1371-1381`), `One_Time` (`:1399-1437`), `Full_Name`
// (`:1461-1470`), `As_Reference` (`:1485-1488`), `Read_INI` (`:1506-1518`)
// and `Dimensions` (`:1521-1529`).
//
// The enumerations are `DEFINES.H:421-456` / `:1561-1601` / `:2350-2380` /
// `:2390-2395` / `:2545-2568` / `:655-680`.

use cnc_idata::{
    as_reference, construct_fresh, create_and_place, create_calls, create_one_of,
    create_record, destroy, dimensions, from_name, full_name, heap_count,
    ini_calls, ini_default, ini_entry, ini_section, ini_name, init, init_heap,
    occupy_list, one_time, read_ini, reset_create, reset_ini, snapshot,
    unlimbo_calls, unlimbo_record, CCINIClass, DoType_DO_COUNT,
    HousesType_HOUSE_GOOD, HousesType_HOUSE_USSR, InfantryTypeClass,
    InfantryType_INFANTRY_CHAN, InfantryType_INFANTRY_COUNT,
    InfantryType_INFANTRY_DOG, InfantryType_INFANTRY_E1,
    InfantryType_INFANTRY_FIRST, InfantryType_INFANTRY_NONE,
    PipEnum_PIP_CIVILIAN, PipEnum_PIP_COMMANDO, PipEnum_PIP_ENGINEER,
    PipEnum_PIP_FULL, RemapType_REMAP_NORMAL, RTTIType_RTTI_INFANTRYTYPE,
    SpeedType_SPEED_FOOT, SNAPSHOT_LEN,
};

const NAMES: [&str; 24] = [
    "E1", "E2", "E3", "E4", "E6", "E7", "SPY", "THF", "MEDI", "GNRL", "DOG", "C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10", "EINSTEIN", "DELPHI", "CHAN",
];

const EXPECTED_SNAPSHOT: [[i64; SNAPSHOT_LEN]; 24] = [
    [14, 0, 72, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 2, 1276842187662322100, 1279410356294861846, 0],
    [14, 1, 73, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 14, 6, 7514113537056781636, 7516681705689321382, 0],
    [14, 2, 74, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 2, 1, 3, 3, -8313010807042425276, -8310442638409885530, 0],
    [14, 3, 75, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 3, 1, 2, 0, -9043495470032114236, -9040927301399574490, 0],
    [14, 4, 288, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 5, 3, 3, 1272181072149669801, 1272181072149669801, 0],
    [14, 5, 407, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 5, 7, 2, 2, 5905473783440734621, 5905473783440734621, 0],
    [14, 6, 289, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 5, 3, 3, 4671348934519210010, 4671348934519210010, 0],
    [14, 7, 363, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 5, 3, 3, 8442313456310183461, 8442313456310183461, 0],
    [14, 8, 404, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 8, 5, 25, 25, 4189539848148311579, 4189539848148311579, 0],
    [14, 9, 406, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 9, 5, 2, 2, 5254898946335657130, 5254898946335657130, 0],
    [14, 10, 416, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 21, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 1, 1, 1, -3027456848678929666, -3027456848678929666, 0],
    [14, 11, 161, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 11, 6, 2, 0, 8091351923618942190, -8539432646972872473, 0],
    [14, 12, 162, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 12, 6, 2, 0, 8091351923618942190, -8539432646972872473, 1],
    [14, 13, 163, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 13, 6, 2, 0, 8091351923618942190, -8539432646972872473, 0],
    [14, 14, 164, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 14, 6, 2, 0, 8091351923618942190, -8539432646972872473, 2],
    [14, 15, 165, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 15, 6, 2, 0, 8091351923618942190, -8539432646972872473, 3],
    [14, 16, 166, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 16, 6, 2, 0, 8091351923618942190, -8539432646972872473, 4],
    [14, 17, 167, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 17, 6, 2, 0, 8091351923618942190, -8539432646972872473, 5],
    [14, 18, 168, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 18, 6, 2, 0, 8091351923618942190, -8539432646972872473, 6],
    [14, 19, 169, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 19, 6, 2, 0, 8091351923618942190, -8539432646972872473, 7],
    [14, 20, 300, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 20, 5, 2, 0, 8091351923618942190, -8539432646972872473, 8],
    [14, 21, 170, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 21, 5, 0, 0, 5172430325628631621, 5172430325628631621, 0],
    [14, 22, 308, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 22, 5, 2, 0, 8091351923618942190, -8539432646972872473, 0],
    [14, 23, 323, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1, 0, 0, 8, 0, 0, 0, 0, 53, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 23, 5, 2, 0, 5172430325628631621, 5172430325628631621, 0],
];

// (ImageData, CameoData) after `One_Time`.
const TOKENS: [(i64, i64); 24] = [
    (3661716597, 416450293),
    (1441591137, 926650037),
    (3141705899, 3778098663),
    (3550428895, 1781664631),
    (4244359989, 4064382393),
    (1696890303, 3091907163),
    (759067975, 2356251443),
    (2471582495, 999200315),
    (339313163, 1875775571),
    (2404464705, 1280678293),
    (2449402763, 1198522695),
    (3724316059, 2821310935),
    (2316660059, 342597219),
    (2128902757, 3302285733),
    (1160524645, 220450409),
    (2252905967, 3086024331),
    (2693622863, 1644251879),
    (148713033, 862780217),
    (2841660713, 1031154413),
    (4044535539, 2392720351),
    (4205949501, 2040749901),
    (3574438807, 698155023),
    (2560447747, 1081467389),
    (485731659, 2946809863),
];

// (width, height, Full_Name).
const DIMS: [(i32, i32, i32); 24] = [
    (14, 20, 72),
    (14, 20, 73),
    (14, 20, 74),
    (14, 20, 75),
    (14, 20, 288),
    (14, 20, 407),
    (14, 20, 289),
    (14, 20, 363),
    (14, 20, 404),
    (14, 20, 406),
    (14, 20, 416),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 21),
    (14, 20, 300),
    (14, 20, 170),
    (14, 20, 308),
    (14, 20, 21),
];

const INI_ENTRIES: [&str; 3] = [
    "Infiltrate", "C4", "IsCanine",
];

const INI_DEFAULTS: [i32; 3] = [
    0, 0, 0,
];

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

fn entry(index: i8) -> *mut InfantryTypeClass {
    ensure_heap();
    unsafe { as_reference(index) }
}

fn field(infantry: *const InfantryTypeClass, index: usize) -> i64 {
    unsafe { snapshot(infantry)[index] }
}

#[test]
fn the_enumerators_are_the_shipped_ones() {
    init();
    assert_eq!(InfantryType_INFANTRY_NONE, -1);
    assert_eq!(InfantryType_INFANTRY_E1, 0);
    assert_eq!(InfantryType_INFANTRY_DOG, 10);
    assert_eq!(InfantryType_INFANTRY_CHAN, 23);
    assert_eq!(InfantryType_INFANTRY_COUNT, 24);
    assert_eq!(InfantryType_INFANTRY_FIRST, 0);
    assert_eq!(RTTIType_RTTI_INFANTRYTYPE, 14);
    assert_eq!(SpeedType_SPEED_FOOT, 0);
    assert_eq!(RemapType_REMAP_NORMAL, 1);
    assert_eq!(PipEnum_PIP_FULL, 1);
    assert_eq!(PipEnum_PIP_ENGINEER, 5);
    assert_eq!(PipEnum_PIP_CIVILIAN, 6);
    assert_eq!(PipEnum_PIP_COMMANDO, 7);
    assert_eq!(DoType_DO_COUNT, 21);
    assert_eq!(HousesType_HOUSE_USSR, 2);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
}

#[test]
fn init_heap_fills_the_twenty_four_shipped_records() {
    let _guard = serial();
    ensure_heap();
    assert_eq!(heap_count(), 24);
    assert_eq!(SNAPSHOT_LEN, 70);
}

#[test]
fn the_table_is_the_twenty_four_shipped_entries() {
    let _guard = serial();
    ensure_heap();
    for index in 0..24 {
        let infantry = entry(index);
        assert_eq!(
            c_string(unsafe { ini_name(infantry) }),
            NAMES[index as usize]
        );
        // `One_Time` mutates `ImageData` and `CameoData` (indices 13 and 43);
        // those are pinned by their own case below.
        let got = unsafe { snapshot(infantry) };
        let want = EXPECTED_SNAPSHOT[index as usize];
        for field in 0..SNAPSHOT_LEN {
            if field == 13 || field == 43 {
                continue;
            }
            assert_eq!(got[field], want[field], "entry {index} field {field}");
        }
    }
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    ensure_heap();
    assert_eq!(from_name(c"e1".as_ptr()), InfantryType_INFANTRY_E1);
    assert_eq!(from_name(c"DOG".as_ptr()), InfantryType_INFANTRY_DOG);
    assert_eq!(from_name(c"C10".as_ptr()), 20);
    assert_eq!(from_name(c"nope".as_ptr()), InfantryType_INFANTRY_NONE);
    assert_eq!(from_name(std::ptr::null()), InfantryType_INFANTRY_NONE);
}

#[test]
fn one_time_loads_every_shape() {
    let _guard = serial();
    ensure_heap();
    one_time();
    for index in 0..24 {
        let (image, cameo) = TOKENS[index as usize];
        assert_eq!(field(entry(index), 13), image);
        assert_eq!(field(entry(index), 43), cameo);
    }
}

#[test]
fn dimensions_and_full_name_are_the_shipped_answers() {
    ensure_heap();
    for index in 0..24 {
        let infantry = entry(index);
        let (width, height, name) = DIMS[index as usize];
        let mut got_width = 0;
        let mut got_height = 0;
        unsafe { dimensions(infantry, &mut got_width, &mut got_height) };
        assert_eq!((got_width, got_height), (width, height));
        assert_eq!(unsafe { full_name(infantry) }, name);
    }
}

#[test]
fn occupy_list_is_the_shipped_single_cell() {
    ensure_heap();
    let list = unsafe { occupy_list(entry(InfantryType_INFANTRY_E1)) };
    let values: Vec<i16> = (0..2).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(values, vec![0, 32767]);
}

#[test]
fn create_one_of_constructs_the_shipped_type_and_house() {
    let _guard = serial();
    ensure_heap();
    reset_create();
    let mut house_type: cnc_idata::HouseTypeClass = unsafe { std::mem::zeroed() };
    house_type.House = HousesType_HOUSE_USSR;
    let mut house: cnc_idata::HouseClass = unsafe { std::mem::zeroed() };
    house.Class = &mut house_type;
    let object = unsafe {
        create_one_of(entry(InfantryType_INFANTRY_E1), (&raw mut house).cast())
    };
    assert!(!object.is_null());
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (0, 2));
}

#[test]
fn create_and_place_uses_the_shipped_cell_coord_and_direction() {
    let _guard = serial();
    ensure_heap();
    reset_create();
    let placed = unsafe {
        create_and_place(entry(InfantryType_INFANTRY_DOG), 0x0081, HousesType_HOUSE_GOOD)
    };
    assert!(placed);
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (10, 8));
    assert_eq!(unlimbo_calls(), 1);
    assert_eq!(unlimbo_record(0), (10, 0x0180_0180, 64));
}

#[test]
fn read_ini_reads_the_four_shipped_overrides() {
    let _guard = serial();
    ensure_heap();
    reset_ini();
    let mut ini: CCINIClass = unsafe { std::mem::zeroed() };
    let read = unsafe {
        read_ini(entry(InfantryType_INFANTRY_DOG), &raw mut ini)
    };
    assert!(read);
    assert_eq!(ini_calls(), 4);
    assert_eq!(ini_section(0), "DOG");
    assert_eq!(ini_entry(0), "Fraidycat");
    assert_eq!(ini_default(0), 0);
    for index in 0..3 {
        assert_eq!(ini_entry(index + 1), INI_ENTRIES[index]);
        assert_eq!(ini_default(index + 1), INI_DEFAULTS[index]);
    }
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    ensure_heap();
    let fresh = unsafe {
        construct_fresh(
            InfantryType_INFANTRY_E1,
            72,
            c"E1".as_ptr(),
            53,
            16,
            false, true, false, false, false, false, PipEnum_PIP_FULL,
            std::ptr::null(), std::ptr::null(), 2, 2, std::ptr::null(), 0,
        )
    };
    assert_eq!(c_string(unsafe { ini_name(fresh) }), "E1");
    let values = unsafe { snapshot(fresh) };
    assert_eq!(values[0], 14);
    assert_eq!(values[1], 0);
    assert_eq!(values[2], 72);
    assert_eq!(values[3], 1);
    assert_eq!(values[4], 1);
    assert_eq!(values[5], 1);
    assert_eq!(values[6], 1);
    assert_eq!(values[11], 0);
    assert_eq!(values[16], 1);
    assert_eq!(values[21], 0);
    assert_eq!(values[24], 0);
    assert_eq!(values[35], -1);
    assert_eq!(values[40], 0);
    assert_eq!(values[55], 0);
    assert_eq!(values[56], 1);
    assert_eq!(values[63], 0);
    assert_eq!(values[64], 1);
    assert_eq!(values[65], 2);
    assert_eq!(values[66], 2);
    assert_eq!(values[67], 0);
    assert_eq!(values[68], 0);
    assert_eq!(values[69], 0);
    unsafe { destroy(fresh) };
}
