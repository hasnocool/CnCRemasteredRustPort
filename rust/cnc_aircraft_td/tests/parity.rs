//! Parity checks for the Tiberian Dawn `AircraftClass` translation.
//!
//! Every expectation below is read off the shipped `AIRCRAFT.CPP` bodies
//! and `DEFINES.H` values; the C++ differential harness
//! (`cpp/harness/aircraft_td_diff.cpp`) drives the same sequences through
//! the shipped bodies and compares.
#![allow(static_mut_refs)]
use cnc_aircraft_td::*;

fn new_air(type_: AircraftType, house: HousesType) -> Aircraft {
    unsafe { Aircraft::new(type_, house) }
}

fn set_type_field(index: usize, f: impl Fn(&mut AircraftTypeClass)) {
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut AircraftTypes_111);
        f(&mut types[index]);
    }
}

fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_COUNT, 10);
    assert_eq!(StructType_STRUCT_NONE, -1);
    assert_eq!(StructType_STRUCT_COUNT, 65);
    assert_eq!(RTTIType_RTTI_NONE, 0);
    assert_eq!(RTTIType_RTTI_BUILDING, 7);
    assert_eq!(RTTIType_RTTI_AIRCRAFT, 5);
    assert_eq!(AircraftType_AIRCRAFT_TRANSPORT, 0);
    assert_eq!(AircraftType_AIRCRAFT_CARGO, 3);
    assert_eq!(AircraftType_AIRCRAFT_ORCA, 4);
    assert_eq!(LayerType_LAYER_GROUND, 0);
    assert_eq!(LayerType_LAYER_TOP, 2);
    assert_eq!(DirType_DIR_N, 0);
    assert_eq!(DirType_DIR_NE, 32);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u16>(), 2);
    assert_eq!(unsafe { Coord_Cell_84(0x1234_5678) }, 0x56);
}

fn ctor_defaults() {
    set_type_field(4, |t| {
        t.Type = AircraftType_AIRCRAFT_ORCA;
        t.MaxAmmo = 6;
        t.IsFixedWing = 0;
        t.IsTransporter = 0;
    });
    let air = new_air(AircraftType_AIRCRAFT_ORCA, HousesType_HOUSE_GOOD);
    assert_eq!(air.raw.Ammo, 6);
    assert_eq!(air.raw.Altitude, 24); // FLIGHT_LEVEL
    assert_eq!(
        unsafe { AircraftClass::to_AircraftType(&air.raw) },
        AircraftType_AIRCRAFT_ORCA
    );
    assert_eq!(unsafe { air.raw.What_Am_I() }, RTTIType_RTTI_AIRCRAFT);
    assert_eq!(unsafe { AircraftClass::Validate(&air.raw) }, 0);
    assert_eq!(unsafe { air.raw.As_Target() }, 0xFFFF);
}

fn coords_sort_and_target() {
    set_type_field(4, |t| {
        t.Type = AircraftType_AIRCRAFT_ORCA;
        t.MaxAmmo = 6;
    });
    let mut air = new_air(AircraftType_AIRCRAFT_ORCA, HousesType_HOUSE_GOOD);
    air.raw.Coord = 0x0001_0002;
    assert_eq!(unsafe { air.raw.Sort_Y() }, 0x0081_0002);
    assert_eq!(unsafe { air.raw.Target_Coord() }, 0x0001_00EA);
}

fn layer_and_pose() {
    set_type_field(4, |t| {
        t.Type = AircraftType_AIRCRAFT_ORCA;
        t.IsFixedWing = 0;
    });
    let mut air = new_air(AircraftType_AIRCRAFT_ORCA, HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { air.raw.In_Which_Layer() }, LayerType_LAYER_TOP);
    air.raw.Altitude = 0;
    assert_eq!(unsafe { air.raw.In_Which_Layer() }, LayerType_LAYER_GROUND);
    set_type_field(4, |t| t.IsFixedWing = 1);
    assert_eq!(unsafe { air.raw.In_Which_Layer() }, LayerType_LAYER_TOP);
    set_type_field(4, |t| t.IsFixedWing = 0);
    assert_eq!(unsafe { AircraftClass::Pose_Dir(&air.raw) }, DirType_DIR_NE);
    set_type_field(4, |t| t.Type = AircraftType_AIRCRAFT_TRANSPORT);
    assert_eq!(unsafe { AircraftClass::Pose_Dir(&air.raw) }, DirType_DIR_N);
    set_type_field(4, |t| t.Type = AircraftType_AIRCRAFT_ORCA);
}

fn pip_count_recorders() {
    set_type_field(4, |t| {
        t.Type = AircraftType_AIRCRAFT_ORCA;
        t.MaxAmmo = 6;
        t.IsTransporter = 0;
    });
    let mut air = new_air(AircraftType_AIRCRAFT_ORCA, HousesType_HOUSE_GOOD);
    air.raw.Ammo = 0;
    assert_eq!(unsafe { air.raw.Pip_Count() }, 0);
    air.raw.Ammo = 3;
    assert_eq!(unsafe { air.raw.Pip_Count() }, 1);
    set_type_field(4, |t| t.IsTransporter = 1);
    assert_eq!(unsafe { air.raw.Pip_Count() }, 0);
    set_type_field(4, |t| t.IsTransporter = 0);
}

fn mission_retreat_takeoff_case() {
    set_type_field(4, |t| {
        t.Type = AircraftType_AIRCRAFT_ORCA;
        t.IsFixedWing = 0;
    });
    let mut air = new_air(AircraftType_AIRCRAFT_ORCA, HousesType_HOUSE_GOOD);
    air.raw.Altitude = 0;
    assert_eq!(air.raw.Status, 0);
    assert_eq!(unsafe { air.raw.Mission_Retreat() }, 1);
    assert_eq!(air.raw.Altitude, 0);
    assert_eq!(air.raw.Status, 0);
}

#[test]
fn parity_all() {
    pinned_shipped_values();
    ctor_defaults();
    coords_sort_and_target();
    layer_and_pose();
    pip_count_recorders();
    mission_retreat_takeoff_case();
}
