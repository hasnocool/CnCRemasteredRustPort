//! Parity checks for the Red Alert `AircraftClass` translation.
//!
//! Every expectation below is read off the shipped `AIRCRAFT.CPP` bodies
//! and `DEFINES.H` values; the C++ differential harness
//! (`cpp/harness/aircraft_diff.cpp`) drives the same sequences through
//! the shipped bodies and compares.
#![allow(static_mut_refs)]
use cnc_aircraft::*;

fn new_air(type_: AircraftType, house: HousesType) -> Aircraft {
    unsafe { Aircraft::new(type_, house) }
}

fn set_type_field(index: usize, f: impl Fn(&mut AircraftTypeClass)) {
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut AircraftTypes_184);
        f(&mut *TFixedIHeapClass_AircraftTypeClass_::Ptr_10(
            types,
            index as i32,
        ));
    }
}

fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(StructType_STRUCT_NONE, -1);
    assert_eq!(StructType_STRUCT_COUNT, 87);
    assert_eq!(RTTIType_RTTI_NONE, 0);
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(RTTIType_RTTI_AIRCRAFT, 1);
    assert_eq!(AircraftType_AIRCRAFT_TRANSPORT, 0);
    assert_eq!(AircraftType_AIRCRAFT_BADGER, 1);
    assert_eq!(AircraftType_AIRCRAFT_HIND, 6);
    assert_eq!(LayerType_LAYER_GROUND, 0);
    assert_eq!(LayerType_LAYER_TOP, 2);
    assert_eq!(DirType_DIR_N, 0);
    assert_eq!(DirType_DIR_NE, 32);
    assert_eq!(DirType_DIR_E, 64);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u16>(), 2);
    assert_eq!(unsafe { Coord_Cell_72(0x1234_5678) }, 0x56);
}

fn ctor_defaults() {
    set_type_field(6, |t| {
        t.Type = AircraftType_AIRCRAFT_HIND;
        t.MaxAmmo = 6;
        t.MaxStrength = 100;
        t.set_IsFixedWing(0);
        t.MaxPassengers = 0;
    });
    let air = new_air(AircraftType_AIRCRAFT_HIND, HousesType_HOUSE_GOOD);
    assert_eq!(air.raw.Ammo, 6);
    assert_eq!(air.raw.Height, 256); // FLIGHT_LEVEL (OBJECT.H)
    assert_eq!(air.raw.Strength, 100);
    assert!(!air.raw.Passenger);
    assert_eq!(air.raw.get_IsSecondShot(), 1);
    assert_eq!(
        unsafe { AircraftClass::to_AircraftType(&air.raw) },
        AircraftType_AIRCRAFT_HIND
    );
    assert_eq!(
        unsafe {
            AbstractClass::What_Am_I(&air.raw as *const AircraftClass as *const AbstractClass)
        },
        RTTIType_RTTI_AIRCRAFT
    );
    assert_eq!(
        unsafe { ObjectClass::As_Target(&air.raw as *const AircraftClass as *const ObjectClass) },
        ((KindType_KIND_CELL as u32) << 12) as u16
    );
}

fn coords_sort_and_target() {
    set_type_field(6, |t| {
        t.Type = AircraftType_AIRCRAFT_HIND;
        t.MaxAmmo = 6;
    });
    let mut air = new_air(AircraftType_AIRCRAFT_HIND, HousesType_HOUSE_GOOD);
    air.raw.Coord = 0x0001_0002;
    assert_eq!(unsafe { air.raw.Sort_Y() }, 0x0081_0002);
    // RA AircraftClass has no Target_Coord override: the ObjectClass
    // recorder answers Coord unchanged.
    assert_eq!(
        unsafe {
            ObjectClass::Target_Coord(&air.raw as *const AircraftClass as *const ObjectClass)
        },
        0x0001_0002
    );
}

fn layer_and_pose() {
    set_type_field(6, |t| {
        t.Type = AircraftType_AIRCRAFT_HIND;
        t.set_IsFixedWing(0);
    });
    let air = new_air(AircraftType_AIRCRAFT_HIND, HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { air.raw.In_Which_Layer() }, LayerType_LAYER_GROUND);
    set_type_field(6, |t| t.set_IsFixedWing(1));
    assert_eq!(unsafe { air.raw.In_Which_Layer() }, LayerType_LAYER_TOP);
    set_type_field(6, |t| t.set_IsFixedWing(0));
    assert_eq!(unsafe { AircraftClass::Pose_Dir(&air.raw) }, DirType_DIR_NE);
    set_type_field(6, |t| t.set_IsFixedWing(1));
    assert_eq!(unsafe { AircraftClass::Pose_Dir(&air.raw) }, DirType_DIR_E);
    set_type_field(6, |t| {
        t.set_IsFixedWing(0);
        t.Type = AircraftType_AIRCRAFT_TRANSPORT;
    });
    assert_eq!(unsafe { AircraftClass::Pose_Dir(&air.raw) }, DirType_DIR_N);
    set_type_field(6, |t| t.Type = AircraftType_AIRCRAFT_HIND);
}

fn pip_count_recorders() {
    set_type_field(6, |t| {
        t.Type = AircraftType_AIRCRAFT_HIND;
        t.MaxAmmo = 6;
        t.MaxPassengers = 0;
    });
    let mut air = new_air(AircraftType_AIRCRAFT_HIND, HousesType_HOUSE_GOOD);
    air.raw.Ammo = 0;
    assert_eq!(unsafe { air.raw.Pip_Count() }, 0);
    air.raw.Ammo = 3;
    // Max_Pips recorder answers 0, so the shipped `if (!retval)` bump
    // makes a loaded aircraft report one pip.
    assert_eq!(unsafe { air.raw.Pip_Count() }, 1);
    set_type_field(6, |t| t.MaxPassengers = 1);
    assert_eq!(unsafe { air.raw.Pip_Count() }, 0);
    set_type_field(6, |t| t.MaxPassengers = 0);
}

fn shape_number_recorder() {
    set_type_field(6, |t| {
        t.Type = AircraftType_AIRCRAFT_HIND;
        t.Rotation = 32;
    });
    let air = new_air(AircraftType_AIRCRAFT_HIND, HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { AircraftClass::Shape_Number(&air.raw) }, 0);
    // Spied_By touches the map cell under the aircraft; the C++
    // differential harness (release staticlib) drives that case.
    set_type_field(6, |t| t.Rotation = 0);
}

fn mission_retreat_cases() {
    set_type_field(6, |t| {
        t.Type = AircraftType_AIRCRAFT_HIND;
        t.set_IsFixedWing(0);
    });
    let mut air = new_air(AircraftType_AIRCRAFT_HIND, HousesType_HOUSE_GOOD);
    air.raw.Height = 0;
    assert_eq!(air.raw.Status, 0);
    // Helicopter TAKE_OFF case: Process_Take_Off at Height 0 answers
    // false, so the mission returns 1 with Status/Height unchanged.
    assert_eq!(unsafe { air.raw.Mission_Retreat() }, 1);
    assert_eq!(air.raw.Height, 0);
    assert_eq!(air.raw.Status, 0);
    // Fixed-wing case climbs one lepton per call and returns 3.
    set_type_field(6, |t| t.set_IsFixedWing(1));
    assert_eq!(unsafe { air.raw.Mission_Retreat() }, 3);
    assert_eq!(air.raw.Height, 1);
    set_type_field(6, |t| t.set_IsFixedWing(0));
}

#[test]
fn parity_all() {
    pinned_shipped_values();
    ctor_defaults();
    coords_sort_and_target();
    layer_and_pose();
    pip_count_recorders();
    shape_number_recorder();
    mission_retreat_cases();
}
