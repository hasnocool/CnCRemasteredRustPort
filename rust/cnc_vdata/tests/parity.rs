// read off the shipped unit, not guessed
//
// `REDALERT/VDATA.CPP` is 230 own live lines and `TYPE.H:1024-1091` is the
// shape they initialise. Every value below is the shipped spelling: the five
// static records (`VDATA.CPP:47-180`), `Init_Heap`'s copies (`:312-330`), the
// fourteen-argument constructor (`:200-260` over `TECHNO.CPP:6332-6400`),
// `As_Reference` (`:349-352`), `One_Time`'s tokens and `MaxSize` (`:555-590`),
// `Turret_Adjust` (`:606-638`), `Overlap_List` (`:648-666`), `Dimensions`
// (`:533-537`), `From_Name` (`:678-692`), `Max_Pips` (`:706-709`) and the two
// creation routines (`:482-516`).
//
// The enumerations are `DEFINES.H:421-456` / `:1672-1694` / `:1010-1039` /
// `:3135-3146` / `:3085-3098` / `:655-680`.

use cnc_vdata::{
    as_reference, construct_fresh, create_and_place, create_calls, create_one_of, create_record,
    destroy, dimensions, from_name, heap_count, ini_name, init, init_heap, max_pips, one_time,
    overlap_list, reset_create, snapshot, turret_adjust, unlimbo_calls, unlimbo_record,
    DirType_DIR_MAX, DirType_DIR_N, DirType_DIR_S, HousesType_HOUSE_BAD, HousesType_HOUSE_GOOD,
    HousesType_HOUSE_NONE, MissionType_MISSION_GUARD, RTTIType_RTTI_VESSELTYPE,
    RemapType_REMAP_NORMAL, SpeedType_SPEED_FLOAT, VesselTypeClass, VesselType_VESSEL_CA,
    VesselType_VESSEL_COUNT, VesselType_VESSEL_DD, VesselType_VESSEL_FIRST, VesselType_VESSEL_NONE,
    VesselType_VESSEL_PT, VesselType_VESSEL_SS, VesselType_VESSEL_TRANSPORT, SNAPSHOT_LEN,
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

fn entry(index: i8) -> *mut VesselTypeClass {
    ensure_heap();
    unsafe { as_reference(index) }
}

fn field(vessel: *const VesselTypeClass, index: usize) -> i64 {
    unsafe { snapshot(vessel)[index] }
}

const NAMES: [&str; 5] = ["SS", "DD", "CA", "LST", "PT"];
const TEXT_IDS: [i64; 5] = [379, 380, 381, 382, 383];
// `[TurretEquipped, Rotation, TurretOffset]` per entry (`VDATA.CPP:55-140`).
const TURRET: [(i64, i64, i64); 5] = [(0, 8, 14), (1, 8, 14), (1, 8, 14), (0, 0, 0), (1, 8, 14)];
// `VDATA.CPP:555-590`: the `<IniName>.SHP` token.
const TOKENS: [i64; 5] = [3277606709, 1806494559, 784890795, 3882640055, 3148380323];

#[test]
fn the_enumerators_are_the_shipped_ones() {
    init();
    assert_eq!(VesselType_VESSEL_NONE, -1);
    assert_eq!(VesselType_VESSEL_SS, 0);
    assert_eq!(VesselType_VESSEL_DD, 1);
    assert_eq!(VesselType_VESSEL_CA, 2);
    assert_eq!(VesselType_VESSEL_TRANSPORT, 3);
    assert_eq!(VesselType_VESSEL_PT, 4);
    assert_eq!(VesselType_VESSEL_COUNT, 5);
    assert_eq!(VesselType_VESSEL_FIRST, 0);
    assert_eq!(RTTIType_RTTI_VESSELTYPE, 31);
    assert_eq!(MissionType_MISSION_GUARD, 5);
    assert_eq!(SpeedType_SPEED_FLOAT, 4);
    assert_eq!(RemapType_REMAP_NORMAL, 1);
    assert_eq!(DirType_DIR_N, 0);
    assert_eq!(DirType_DIR_S, 128);
    assert_eq!(DirType_DIR_MAX, 255);
    assert_eq!(cnc_vdata::AnimType_ANIM_FBALL1, 0);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(HousesType_HOUSE_BAD, 9);
}

#[test]
fn init_heap_fills_the_five_shipped_records() {
    let _guard = serial();
    ensure_heap();
    assert_eq!(heap_count(), 5);
    assert_eq!(SNAPSHOT_LEN, 61);
}

#[test]
fn the_table_is_the_five_shipped_entries() {
    let _guard = serial();
    ensure_heap();
    for index in 0..5 {
        let vessel = entry(index);
        assert_eq!(c_string(unsafe { ini_name(vessel) }), NAMES[index as usize]);
        assert_eq!(field(vessel, 1), index as i64);
        assert_eq!(field(vessel, 0), 31);
        assert_eq!(field(vessel, 2), TEXT_IDS[index as usize]);
        assert_eq!(field(vessel, 16), 1);
        assert_eq!(field(vessel, 35), 0xFFFF_FFFF);
        assert_eq!(field(vessel, 40), 4);
        assert_eq!(field(vessel, 56), index as i64);
        assert_eq!(field(vessel, 58), 5);
        assert_eq!(field(vessel, 59), 0);
        let (turret, rotation, offset) = TURRET[index as usize];
        assert_eq!(field(vessel, 23), turret);
        assert_eq!(field(vessel, 44), rotation);
        assert_eq!(field(vessel, 57), offset);
        assert_eq!(field(vessel, 41), -1);
        assert_eq!(field(vessel, 55), 0);
    }
}

#[test]
fn from_name_is_case_insensitive_and_returns_none_for_a_miss() {
    ensure_heap();
    assert_eq!(unsafe { from_name(c"ss".as_ptr()) }, VesselType_VESSEL_SS);
    assert_eq!(unsafe { from_name(c"CA".as_ptr()) }, VesselType_VESSEL_CA);
    assert_eq!(
        unsafe { from_name(c"LST".as_ptr()) },
        VesselType_VESSEL_TRANSPORT
    );
    assert_eq!(unsafe { from_name(c"pt".as_ptr()) }, VesselType_VESSEL_PT);
    assert_eq!(
        unsafe { from_name(c"nope".as_ptr()) },
        VesselType_VESSEL_NONE
    );
    assert_eq!(
        unsafe { from_name(std::ptr::null()) },
        VesselType_VESSEL_NONE
    );
}

#[test]
fn one_time_loads_every_shape_and_sets_max_size() {
    let _guard = serial();
    ensure_heap();
    one_time();
    for index in 0..5 {
        assert_eq!(field(entry(index), 13), TOKENS[index as usize]);
        assert_eq!(field(entry(index), 60), 26);
    }
}

#[test]
fn turret_adjust_is_the_shipped_switch() {
    ensure_heap();
    let cases: [(i8, i32, i32); 5] = [
        (VesselType_VESSEL_SS, 100, 100),
        (VesselType_VESSEL_DD, 100, 100),
        (VesselType_VESSEL_CA, 100, 86),
        (VesselType_VESSEL_TRANSPORT, 100, 100),
        (VesselType_VESSEL_PT, 100, 95),
    ];
    for (index, x, y) in cases {
        let mut got_x = 100;
        let mut got_y = 100;
        unsafe { turret_adjust(entry(index), DirType_DIR_N, &mut got_x, &mut got_y) };
        assert_eq!((got_x, got_y), (x, y));
    }
}

#[test]
fn overlap_list_is_the_shipped_offset_list() {
    ensure_heap();
    let list = unsafe { overlap_list(entry(VesselType_VESSEL_SS)) };
    let values: Vec<i16> = (0..17).map(|i| unsafe { *list.add(i) }).collect();
    assert_eq!(
        values,
        vec![-3, -2, -1, 1, 2, 3, -128, -129, -127, -130, -126, 128, 129, 127, 130, 126, 32767]
    );
}

#[test]
fn dimensions_and_max_pips_are_the_shipped_answers() {
    ensure_heap();
    for index in 0..5 {
        let mut width = 0;
        let mut height = 0;
        unsafe { dimensions(entry(index), &mut width, &mut height) };
        assert_eq!((width, height), (48, 48));
        assert_eq!(unsafe { max_pips(entry(index)) }, 0);
    }
}

#[test]
fn create_one_of_constructs_the_shipped_type_and_house() {
    let _guard = serial();
    ensure_heap();
    reset_create();
    let mut house_type: cnc_vdata::HouseTypeClass = unsafe { std::mem::zeroed() };
    house_type.House = HousesType_HOUSE_GOOD;
    let mut house: cnc_vdata::HouseClass = unsafe { std::mem::zeroed() };
    house.Class = &mut house_type;
    let object = unsafe { create_one_of(entry(VesselType_VESSEL_DD), (&raw mut house).cast()) };
    assert!(!object.is_null());
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (1, 8));
}

#[test]
fn create_and_place_uses_the_shipped_cell_coord_and_random_pick() {
    let _guard = serial();
    ensure_heap();
    reset_create();
    let placed =
        unsafe { create_and_place(entry(VesselType_VESSEL_CA), 0x0081, HousesType_HOUSE_BAD) };
    assert!(placed);
    assert_eq!(create_calls(), 1);
    assert_eq!(create_record(0), (2, 9));
    assert_eq!(unlimbo_calls(), 1);
    assert_eq!(unlimbo_record(0), (2, 0x0180_0180, 127));
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    ensure_heap();
    let fresh = unsafe {
        construct_fresh(
            VesselType_VESSEL_DD,
            380,
            c"DD".as_ptr(),
            cnc_vdata::AnimType_ANIM_FBALL1,
            0,
            0,
            0,
            0,
            0,
            false,
            true,
            true,
            8,
            14,
        )
    };
    let values = unsafe { snapshot(fresh) };
    assert_eq!(c_string(unsafe { ini_name(fresh) }), "DD");
    assert_eq!(values[0], 31);
    assert_eq!(values[1], 1);
    assert_eq!(values[2], 380);
    assert_eq!(values[16], 1);
    assert_eq!(values[22], 0);
    assert_eq!(values[23], 1);
    assert_eq!(values[24], 1);
    assert_eq!(values[25], 0);
    assert_eq!(values[26], 1);
    assert_eq!(values[29], 0);
    assert_eq!(values[35], 0xFFFF_FFFF);
    assert_eq!(values[40], 4);
    assert_eq!(values[41], -1);
    assert_eq!(values[44], 8);
    assert_eq!(values[56], 1);
    assert_eq!(values[57], 14);
    assert_eq!(values[58], 5);
    assert_eq!(values[60], 0);
    unsafe { destroy(fresh) };
}
