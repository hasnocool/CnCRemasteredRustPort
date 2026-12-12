//! Parity checks for the Red Alert `VesselClass` translation.
//! Expectations read off shipped `VESSEL.CPP`/`VESSEL.H`/`DEFINES.H`; the C++
//! differential harness drives the same sequences through shipped bodies.
#![allow(static_mut_refs)]
use cnc_vessel::*;

fn set_type(index: i32, f: impl Fn(&mut VesselTypeClass)) {
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut VesselTypes_176);
        f(&mut *TFixedIHeapClass_VesselTypeClass_::Ptr_10(
            types, index,
        ));
    }
}

fn new_vessel() -> Vessel {
    set_type(0, |t| {
        t.Type = VesselType_VESSEL_SS;
        t.MaxAmmo = 7;
        t.set_IsCloakable(1);
        t.MaxStrength = 100;
        t.MaxPassengers = 0;
    });
    unsafe { Vessel::new(0, HousesType_HOUSE_GOOD) }
}

fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(StructType_STRUCT_COUNT, 87);
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(RTTIType_RTTI_VESSEL, 30);
    assert_eq!(VesselType_VESSEL_SS, 0);
    assert_eq!(VesselType_VESSEL_CARRIER, 6);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
}

fn ctor_defaults() {
    let v = new_vessel();
    assert_eq!(v.raw.Ammo, 7);
    assert_eq!(v.raw.get_IsCloakable(), 1);
    assert_eq!(v.raw.Strength, 100);
    // Is_Two_Shooter recorder answers false, so the second shot is armed.
    assert_eq!(v.raw.get_IsSecondShot(), 1);
    assert_eq!(v.raw.get_IsToSelfRepair(), 0);
    assert_eq!(v.raw.get_IsSelfRepairing(), 0);
    assert_eq!(
        unsafe { VesselClass::to_VesselType(&v.raw) },
        VesselType_VESSEL_SS
    );
    assert_eq!(
        unsafe { AbstractClass::What_Am_I(&v.raw as *const VesselClass as *const AbstractClass) },
        RTTIType_RTTI_VESSEL
    );
}

fn recloak_pulse() {
    let mut v = new_vessel();
    // Fresh PulseCountDown(0): Time() == 0, recloak allowed.
    assert!(unsafe { v.raw.Is_Allowed_To_Recloak() });
    v.raw.PulseCountDown.DelayTime = 100;
    v.raw.PulseCountDown.Started = 0;
    assert!(!unsafe { v.raw.Is_Allowed_To_Recloak() });
}

fn door_and_shape() {
    let mut v = new_vessel();
    assert_eq!(unsafe { VesselClass::Shape_Number(&v.raw) }, 0);
    unsafe { VesselClass::LST_Open_Door(&mut v.raw) };
    assert_eq!(v.raw.State, anon_55_IS_OPEN);
    unsafe { VesselClass::LST_Close_Door(&mut v.raw) };
    assert_eq!(v.raw.State, anon_55_IS_CLOSED);
}

fn can_enter_and_pip() {
    let v = new_vessel();
    // ScenarioInit is 0, In_Radar recorder answers false and leaving the
    // map is disallowed: shipped early-out answers MOVE_NO.
    eprintln!("can0");
    assert_eq!(
        unsafe { v.raw.Can_Enter_Cell(0, FacingType_FACING_NONE) },
        MoveType_MOVE_NO
    );
    // Out-of-range cell also answers MOVE_NO before any map access.
    eprintln!("can5000");
    assert_eq!(
        unsafe { v.raw.Can_Enter_Cell(5000, FacingType_FACING_NONE) },
        MoveType_MOVE_NO
    );
    // No passengers configured: Pip_Count falls through to 0.
    eprintln!("pip0");
    assert_eq!(unsafe { v.raw.Pip_Count() }, 0);
    set_type(0, |t| t.MaxPassengers = 2);
    // Transporter branch reads Attached_Object (empty hold): still 0.
    eprintln!("pip2");
    assert_eq!(unsafe { v.raw.Pip_Count() }, 0);
    set_type(0, |t| t.MaxPassengers = 0);
}

fn mission_early_outs() {
    let mut v = new_vessel();
    // Non-transport hull: Mission_Unload falls to the default delay (0
    // with the zeroed MissionControl entry).
    assert_eq!(unsafe { v.raw.Mission_Unload() }, 0);
    // Mission_Retreat: PICK_RETREAT_POINT -> TRAVEL, returns 1; the next
    // call stays in TRAVEL (Target_Legal recorder false) and returns the
    // zeroed MissionControl delay.
    v.raw.Status = 0;
    assert_eq!(unsafe { v.raw.Mission_Retreat() }, 1);
    assert_eq!(v.raw.Status as i32, 1);
    assert_eq!(v.raw.get_IsALoaner(), 1);
    assert_eq!(unsafe { v.raw.Mission_Retreat() }, 0);
    assert_eq!(v.raw.Status as i32, 0);
}

fn parity_all() {
    eprintln!("start");
    eprintln!("pinned_shipped_values");
    pinned_shipped_values();
    eprintln!("ctor_defaults");
    ctor_defaults();
    eprintln!("recloak_pulse");
    recloak_pulse();
    eprintln!("door_and_shape");
    door_and_shape();
    eprintln!("can_enter_and_pip");
    can_enter_and_pip();
    eprintln!("mission_early_outs");
    mission_early_outs();
}

#[test]
fn parity() {
    // Can_Enter_Cell first touches Map_119: LazyCell init returns the
    // 690 KiB MapClass by value, overflowing the default test-thread
    // stack in debug builds; run the suite on a large stack.
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(parity_all)
        .unwrap()
        .join()
        .unwrap();
}
