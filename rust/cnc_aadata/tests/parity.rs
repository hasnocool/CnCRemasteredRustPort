use cnc_aadata::*;

use std::sync::Mutex;

/// Process-global state; every test holds this serial lock.
static SERIAL: Mutex<()> = Mutex::new(());

/// Zero the fixed heap (`AircraftTypes_7` OnceLock cell) so `init_heap`
/// starts from empty regardless of test order. Caller holds `SERIAL`.
fn reset_heap() {
    unsafe {
        *AircraftTypes_7_get_mut() = TFixedIHeapClass::default();
    }
}

/// `AADATA.CPP:7-23`: 7 static aircraft type records.
/// Expect exactly 7 aircraft types initialized.
#[test]
fn seven_aircraft_types_initialized() {
    let _guard = SERIAL.lock().unwrap();
    reset_heap();
    init_heap();
    let count = heap_count();
    assert_eq!(
        count, 7,
        "AADATA.CPP:7 static records should initialize 7 aircraft types"
    );
}

/// `AADATA.CPP`: `AircraftTypeClass::Init_Heap` copies the 7 shipped records.
#[test]
fn init_heap_copies_seven_records() {
    let _guard = SERIAL.lock().unwrap();
    reset_heap();
    init_heap();
    let count = heap_count();
    // After init, heap should have 7 active entries
    assert_eq!(
        count, 7,
        "Init_Heap should copy 7 aircraft records onto the fixed heap"
    );
}

/// Verify AircraftType enum values match AADATA.CPP generated code.
#[test]
fn aircraft_type_constants_match_cpp() {
    let _guard = SERIAL.lock().unwrap();
    // From generated adata.raw.rs - the 7 aircraft types initialized in AADATA.CPP static init:
    // BadgerPlane(AircraftType_AIRCRAFT_BADGER), U2Plane(AircraftType_AIRCRAFT_U2), MigPlane(AircraftType_AIRCRAFT_MIG),
    // YakPlane(AircraftType_AIRCRAFT_YAK), TransportHeli(AircraftType_AIRCRAFT_TRANSPORT), AttackHeli(AircraftType_AIRCRAFT_LONGBOW), OrcaHeli(AircraftType_AIRCRAFT_HIND)
    // These are the 7 types from AADATA.CPP initialization order
    assert_eq!(
        AircraftType_AIRCRAFT_BADGER as i32, 1,
        "AircraftType_AIRCRAFT_BADGER should be 1"
    );
    assert_eq!(
        AircraftType_AIRCRAFT_U2 as i32, 2,
        "AircraftType_AIRCRAFT_U2 should be 2"
    );
    assert_eq!(
        AircraftType_AIRCRAFT_MIG as i32, 3,
        "AircraftType_AIRCRAFT_MIG should be 3"
    );
    assert_eq!(
        AircraftType_AIRCRAFT_YAK as i32, 4,
        "AircraftType_AIRCRAFT_YAK should be 4"
    );
    assert_eq!(
        AircraftType_AIRCRAFT_LONGBOW as i32, 5,
        "AircraftType_AIRCRAFT_LONGBOW should be 5"
    );
    assert_eq!(
        AircraftType_AIRCRAFT_HIND as i32, 6,
        "AircraftType_AIRCRAFT_HIND should be 6"
    );
    assert_eq!(
        AircraftType_AIRCRAFT_TRANSPORT as i32, 0,
        "AircraftType_AIRCRAFT_TRANSPORT should be 0"
    );
    assert_eq!(
        AircraftType_AIRCRAFT_COUNT as i32, 7,
        "AircraftType_AIRCRAFT_COUNT should be 7"
    );
}

/// Verify MissionType enum values match generated code.
#[test]
fn mission_type_constants_match_cpp() {
    let _guard = SERIAL.lock().unwrap();
    // From generated adata.raw.rs - values as produced by cpp2rust
    assert_eq!(
        MissionType_MISSION_NONE as i32, -1,
        "MISSION_NONE should be -1"
    );
    assert_eq!(
        MissionType_MISSION_SLEEP as i32, 0,
        "MISSION_SLEEP should be 0"
    );
    assert_eq!(
        MissionType_MISSION_ATTACK as i32, 1,
        "MISSION_ATTACK should be 1"
    );
    assert_eq!(
        MissionType_MISSION_MOVE as i32, 2,
        "MISSION_MOVE should be 2"
    );
    assert_eq!(
        MissionType_MISSION_QMOVE as i32, 3,
        "MISSION_QMOVE should be 3"
    );
    assert_eq!(
        MissionType_MISSION_RETREAT as i32, 4,
        "MISSION_RETREAT should be 4"
    );
    assert_eq!(
        MissionType_MISSION_GUARD as i32, 5,
        "MISSION_GUARD should be 5"
    );
    assert_eq!(
        MissionType_MISSION_STICKY as i32, 6,
        "MISSION_STICKY should be 6"
    );
    assert_eq!(
        MissionType_MISSION_ENTER as i32, 7,
        "MISSION_ENTER should be 7"
    );
    assert_eq!(
        MissionType_MISSION_CAPTURE as i32, 8,
        "MISSION_CAPTURE should be 8"
    );
    assert_eq!(
        MissionType_MISSION_HARVEST as i32, 9,
        "MISSION_HARVEST should be 9"
    );
    assert_eq!(
        MissionType_MISSION_GUARD_AREA as i32, 10,
        "MISSION_GUARD_AREA should be 10"
    );
    assert_eq!(
        MissionType_MISSION_RETURN as i32, 11,
        "MISSION_RETURN should be 11"
    );
    assert_eq!(
        MissionType_MISSION_STOP as i32, 12,
        "MISSION_STOP should be 12"
    );
    assert_eq!(
        MissionType_MISSION_AMBUSH as i32, 13,
        "MISSION_AMBUSH should be 13"
    );
    assert_eq!(
        MissionType_MISSION_HUNT as i32, 14,
        "MISSION_HUNT should be 14"
    );
    assert_eq!(
        MissionType_MISSION_UNLOAD as i32, 15,
        "MISSION_UNLOAD should be 15"
    );
    assert_eq!(
        MissionType_MISSION_SABOTAGE as i32, 16,
        "MISSION_SABOTAGE should be 16"
    );
    assert_eq!(
        MissionType_MISSION_CONSTRUCTION as i32, 17,
        "MISSION_CONSTRUCTION should be 17"
    );
    assert_eq!(
        MissionType_MISSION_DECONSTRUCTION as i32, 18,
        "MISSION_DECONSTRUCTION should be 18"
    );
    assert_eq!(
        MissionType_MISSION_REPAIR as i32, 19,
        "MISSION_REPAIR should be 19"
    );
    assert_eq!(
        MissionType_MISSION_RESCUE as i32, 20,
        "MISSION_RESCUE should be 20"
    );
    assert_eq!(
        MissionType_MISSION_MISSILE as i32, 21,
        "MISSION_MISSILE should be 21"
    );
    assert_eq!(
        MissionType_MISSION_HARMLESS as i32, 22,
        "MISSION_HARMLESS should be 22"
    );
    assert_eq!(
        MissionType_MISSION_COUNT as i32, 23,
        "MISSION_COUNT should be 23"
    );
}
