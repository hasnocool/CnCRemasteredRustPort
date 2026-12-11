use cnc_cell::*;

use std::sync::Mutex;

/// Process-global state; every test holds this serial lock.
static SERIAL: Mutex<()> = Mutex::new(());

/// `CELL.CPP`: Map grid cell types.
/// Verify KindType enum values map to C++ definitions.
#[test]
fn kind_type_enum_values() {
    let _guard = SERIAL.lock().unwrap();
    // From CELL.CPP: KindType is derived from the map grid cell kind
    assert_eq!(KindType_KIND_NONE as u32, 0, "KIND_NONE should be 0");
    assert_eq!(KindType_KIND_CELL as u32, 1, "KIND_CELL should be 1");
    assert_eq!(KindType_KIND_UNIT as u32, 2, "KIND_UNIT should be 2");
    assert_eq!(
        KindType_KIND_INFANTRY as u32, 3,
        "KIND_INFANTRY should be 3"
    );
    assert_eq!(
        KindType_KIND_BUILDING as u32, 4,
        "KIND_BUILDING should be 4"
    );
    assert_eq!(KindType_KIND_TERRAIN as u32, 5, "KIND_TERRAIN should be 5");
    assert_eq!(
        KindType_KIND_AIRCRAFT as u32, 6,
        "KIND_AIRCRAFT should be 6"
    );
    assert_eq!(
        KindType_KIND_TEMPLATE as u32, 7,
        "KIND_TEMPLATE should be 7"
    );
    assert_eq!(KindType_KIND_BULLET as u32, 8, "KIND_BULLET should be 8");
    assert_eq!(
        KindType_KIND_ANIMATION as u32, 9,
        "KIND_ANIMATION should be 9"
    );
    assert_eq!(
        KindType_KIND_TRIGGER as u32, 10,
        "KIND_TRIGGER should be 10"
    );
    assert_eq!(KindType_KIND_TEAM as u32, 11, "KIND_TEAM should be 11");
    assert_eq!(
        KindType_KIND_TEAMTYPE as u32, 12,
        "KIND_TEAMTYPE should be 12"
    );
}

/// `CELL.CPP`: `Target_Kind_1` extracts kind from target word.
#[test]
fn target_kind_extracts_correctly() {
    let _guard = SERIAL.lock().unwrap();
    unsafe {
        let target: u16 = Build_Target_2(KindType_KIND_UNIT, 42);
        let kind = Target_Kind_1(target);
        assert_eq!(
            kind, KindType_KIND_UNIT,
            "Target_Kind_1 should extract KIND_UNIT from built target"
        );
    }
}

/// `CELL.CPP`: `Build_Target_2` constructs target word.
/// Layout (generated.rs:102-107): kind in bits 12+, payload in low 12 bits.
/// No payload extractor exists, so decode `target & 0x0FFF` directly.
#[test]
fn build_target_constructs_correctly() {
    let _guard = SERIAL.lock().unwrap();
    unsafe {
        let kind = KindType_KIND_BUILDING;
        let target = Build_Target_2(kind, 100);
        let extracted = Target_Kind_1(target);
        assert_eq!(
            extracted, kind,
            "Build_Target_2 + Target_Kind_1 should be inverse operations"
        );
        assert_eq!(
            target & 0x0FFF,
            100,
            "Build_Target_2 payload bits (low 12) should be 100"
        );
        assert_eq!(
            target,
            (((kind as u32) << 12) | 100) as u16,
            "Build_Target_2 should encode kind in high nibble and payload 100"
        );
    }
}

/// `CELL.CPP`: ObjectClass owner defaults to HOUSE_NONE.
#[test]
fn object_class_owner_defaults_none() {
    let _guard = SERIAL.lock().unwrap();
    assert_eq!(HousesType_HOUSE_NONE as i32, -1, "HOUSE_NONE should be -1");
    let obj: ObjectClass = unsafe { std::mem::zeroed() };
    assert_eq!(
        unsafe { obj.Owner() },
        HousesType_HOUSE_NONE,
        "ObjectClass::Owner() on zeroed instance should be HOUSE_NONE"
    );
}

/// `CELL.CPP`: TheaterType enum values.
#[test]
fn theater_type_enum_values() {
    let _guard = SERIAL.lock().unwrap();
    assert_eq!(
        TheaterType_THEATER_NONE as i32, -1,
        "THEATER_NONE should be -1"
    );
    assert_eq!(
        TheaterType_THEATER_TEMPERATE as i32, 0,
        "THEATER_TEMPERATE should be 0"
    );
    assert_eq!(
        TheaterType_THEATER_SNOW as i32, 1,
        "THEATER_SNOW should be 1"
    );
    assert_eq!(
        TheaterType_THEATER_INTERIOR as i32, 2,
        "THEATER_INTERIOR should be 2"
    );
    assert_eq!(
        TheaterType_THEATER_COUNT as i32, 3,
        "THEATER_COUNT should be 3"
    );
}
