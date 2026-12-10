//! Parity checks for the Red Alert `UnitClass` translation.
//! Expectations read off shipped `UNIT.CPP`/`UNIT.H`/`DEFINES.H`; the C++
//! differential harness drives the same sequences through shipped bodies.
use cnc_unit::*;

fn set_type(index: i32, f: impl Fn(&mut UnitTypeClass)) {
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_173);
        f(&mut *TFixedIHeapClass_UnitTypeClass_::Ptr_10(types, index));
    }
}

fn new_unit() -> Unit {
    set_type(0, |t| {
        t.Type = UnitType_UNIT_APC;
        t.MaxAmmo = 7;
        t.IsCloakable = 1;
        t.MaxStrength = 100;
        t.IsToHarvest = 0;
        t.MaxPassengers = 0;
    });
    unsafe { Unit::new(0, HousesType_HOUSE_GOOD) }
}

fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(StructType_STRUCT_COUNT, 87);
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(RTTIType_RTTI_UNIT, 28);
    assert_eq!(MissionType_MISSION_HUNT, 14);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
}

fn ctor_defaults() {
    let u = new_unit();
    assert_eq!(u.raw.Ammo, 7);
    assert_eq!(u.raw.IsCloakable, 1);
    assert_eq!(u.raw.Flagged, HousesType_HOUSE_NONE);
    assert_eq!(u.raw.Strength, 100);
    // Is_Two_Shooter recorder answers false, so the second shot is armed.
    assert_eq!(u.raw.IsSecondShot, 1);
    assert_eq!(u.raw.ShroudBits, 0xFFFF_FFFF);
    assert_eq!(u.raw.Tiberium, 0);
    assert_eq!(u.raw.Gold, 0);
    assert_eq!(u.raw.Gems, 0);
    assert_eq!(unsafe { UnitClass::to_UnitType(&u.raw) }, UnitType_UNIT_APC);
    assert_eq!(
        unsafe { AbstractClass::What_Am_I(&u.raw as *const UnitClass as *const AbstractClass) },
        RTTIType_RTTI_UNIT
    );
}

fn sort_y_and_as_target() {
    let mut u = new_unit();
    u.raw.Coord = 0x1234_5678;
    assert_eq!(
        unsafe { u.raw.Sort_Y() },
        0x1234_5678u32.wrapping_add(0x0080_0000)
    );
    assert_eq!(
        unsafe { ObjectClass::As_Target(&u.raw as *const UnitClass as *const ObjectClass) },
        (((KindType_KIND_CELL as u32) << 12)
            | (unsafe { Coord_Cell_72(0x1234_5678) } as u16 as u32)) as u16
    );
}

fn pip_and_crew() {
    let u = new_unit();
    // No passengers and an APC hull: the pip count falls through to 0.
    assert_eq!(unsafe { u.raw.Pip_Count() }, 0);
    set_type(0, |t| t.MaxPassengers = 2);
    // Transporter branch reads CargoClass::How_Many (empty hold): 0.
    assert_eq!(unsafe { u.raw.Pip_Count() }, 0);
    set_type(0, |t| t.MaxPassengers = 0);
    // No primary weapon: Percent_Chance recorder answers false -> C7.
    assert_eq!(unsafe { u.raw.Crew_Type() }, InfantryType_INFANTRY_C7);
}

fn flag_attach_remove_and_limbo() {
    let mut u = new_unit();
    assert_eq!(
        unsafe { UnitClass::Flag_Attach(&mut u.raw, HousesType_HOUSE_GOOD) },
        true
    );
    assert_eq!(u.raw.Flagged, HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { UnitClass::Flag_Attach(&mut u.raw, HousesType_HOUSE_BAD) },
        false
    );
    assert_eq!(unsafe { UnitClass::Flag_Remove(&mut u.raw) }, true);
    assert_eq!(u.raw.Flagged, HousesType_HOUSE_NONE);
    assert_eq!(unsafe { UnitClass::Flag_Remove(&mut u.raw) }, false);

    u.raw.Flagged = HousesType_HOUSE_GOOD;
    assert_eq!(unsafe { u.raw.Limbo() }, true);
    assert_eq!(u.raw.IsInLimbo, 1);
    assert_eq!(u.raw.Flagged, HousesType_HOUSE_NONE);
}

fn mission_early_outs() {
    let mut u = new_unit();
    // Non-harvester: shipped Mission_Harvest answers 15*30 ticks.
    assert_eq!(unsafe { u.raw.Mission_Harvest() }, 15 * 30);
    // Mission_Move defers to the Foot recorder.
    assert_eq!(unsafe { u.raw.Mission_Move() }, 0);
    assert_eq!(u.raw.IsHarvesting, 0);
}

fn parity_all() {
    pinned_shipped_values();
    ctor_defaults();
    sort_y_and_as_target();
    pip_and_crew();
    flag_attach_remove_and_limbo();
    mission_early_outs();
}

#[test]
fn parity() {
    parity_all();
}
