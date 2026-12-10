// read off the shipped function, not guessed
//
// `REDALERT/TURRET.CPP:64-66,83-85,105-108` and `TURRET.H:40-52`. The unit is
// 10 own live lines: an empty destructor, an empty default constructor, and the
// normal constructor whose only body is `DriveClass(classid, house)`. The base
// initialisation is read off `REDALERT/DRIVE.CPP:462-471`; the enum values are
// read off `REDALERT/DEFINES.H:1171,1612`. The forward recorder stands in for
// the base constructor's own base, which is outside this unit's closure.

use cnc_turret::{
    base_record, base_reset, DriveClass, HousesType_HOUSE_COUNT, HousesType_HOUSE_MULTI8,
    HousesType_HOUSE_NONE, HousesType_HOUSE_SPAIN, HousesType_HOUSE_USSR, Turret, TurretClass,
    UnitType_UNIT_ANT3, UnitType_UNIT_COUNT, UnitType_UNIT_HTANK, UnitType_UNIT_MTANK,
    UnitType_UNIT_NONE, UnitType_UNIT_PHASE, UnitType_UNIT_RA_COUNT, UnitType_UNIT_TRUCK,
};

/// The forward recorder is process-global (the differential needs that), so
/// every test that constructs holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_enums_are_the_shipped_char_enumerators() {
    assert_eq!(UnitType_UNIT_NONE, -1);
    assert_eq!(UnitType_UNIT_HTANK, 0);
    assert_eq!(UnitType_UNIT_MTANK, 1);
    assert_eq!(UnitType_UNIT_TRUCK, 13);
    assert_eq!(UnitType_UNIT_ANT3, 16);
    assert_eq!(UnitType_UNIT_PHASE, 21);
    assert_eq!(UnitType_UNIT_COUNT, 22);
    assert_eq!(UnitType_UNIT_RA_COUNT, 17);

    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_SPAIN, 0);
    assert_eq!(HousesType_HOUSE_USSR, 2);
    assert_eq!(HousesType_HOUSE_MULTI8, 19);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
}

#[test]
fn the_flattened_layout_is_the_base_layout() {
    // u32, u32, i32, i16, two bytes of alignment, then five i32: 36 bytes.
    assert_eq!(std::mem::size_of::<DriveClass>(), 36);
    assert_eq!(std::mem::size_of::<TurretClass>(), 36);
}

#[test]
fn the_normal_constructor_initialises_the_base_and_forwards_the_pair() {
    let _serial = serial();
    base_reset();

    let turret = Turret::new(UnitType_UNIT_MTANK, HousesType_HOUSE_USSR);

    // `DRIVE.CPP:462-471`'s constructor body.
    assert_eq!(turret.is_harvesting(), 0);
    assert_eq!(turret.is_moebius(), 0);
    assert_eq!(turret.is_turret_locked_down(), 0);
    assert_eq!(turret.is_on_short_track(), 0);
    assert_eq!(turret.speed_accum(), 0);
    assert_eq!(turret.moebius_count_down(), 0);
    assert_eq!(turret.moebius_cell(), 0);
    assert_eq!(turret.track_number(), -1);
    assert_eq!(turret.track_index(), 0);

    let record = base_record();
    assert_eq!(record.Calls, 1);
    assert_eq!(record.LastClassId, UnitType_UNIT_MTANK as i32);
    assert_eq!(record.LastHouse, HousesType_HOUSE_USSR as i32);
}

#[test]
fn the_default_constructor_leaves_the_base_zeroed_and_forwards_nothing() {
    let _serial = serial();
    base_reset();

    let turret = Turret::new_default();

    assert_eq!(turret.is_harvesting(), 0);
    assert_eq!(turret.is_moebius(), 0);
    assert_eq!(turret.is_turret_locked_down(), 0);
    assert_eq!(turret.is_on_short_track(), 0);
    assert_eq!(turret.speed_accum(), 0);
    assert_eq!(turret.moebius_count_down(), 0);
    assert_eq!(turret.moebius_cell(), 0);
    assert_eq!(turret.track_number(), 0);
    assert_eq!(turret.track_index(), 0);

    let record = base_record();
    assert_eq!(
        record.Calls, 0,
        "the empty default constructor forwards nothing"
    );
    assert_eq!(record.LastClassId, -1);
    assert_eq!(record.LastHouse, -1);
}

#[test]
fn the_forwarded_pair_is_signed_char_exact() {
    let _serial = serial();
    base_reset();

    let turret = Turret::new(UnitType_UNIT_NONE, HousesType_HOUSE_NONE);
    assert_eq!(turret.track_number(), -1);

    let record = base_record();
    assert_eq!(record.Calls, 1);
    assert_eq!(record.LastClassId, -1);
    assert_eq!(record.LastHouse, -1);
}

#[test]
fn every_construction_forwards_exactly_once() {
    let _serial = serial();
    base_reset();

    for classid in [
        UnitType_UNIT_HTANK,
        UnitType_UNIT_TRUCK,
        UnitType_UNIT_PHASE,
    ] {
        for house in [HousesType_HOUSE_SPAIN, HousesType_HOUSE_MULTI8] {
            let _ = Turret::new(classid, house);
        }
    }

    let record = base_record();
    assert_eq!(record.Calls, 6);
    assert_eq!(record.LastClassId, UnitType_UNIT_PHASE as i32);
    assert_eq!(record.LastHouse, HousesType_HOUSE_MULTI8 as i32);
}
