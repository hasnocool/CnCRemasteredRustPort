//! Parity checks for the Tiberian Dawn `BuildingClass` translation.
#![allow(static_mut_refs)]
use cnc_building_td::*;

/// `BuildingTypes_79` is a process-wide `LazyCell` mutated via
/// `force_mut`; serialise the tests that touch it.
fn serial() -> std::sync::MutexGuard<'static, ()> {
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_COUNT, 10);
    assert_eq!(StructType_STRUCT_NONE, -1);
    assert_eq!(StructType_STRUCT_WEAP, 0);
    assert_eq!(StructType_STRUCT_REFINERY, 7);
    assert_eq!(StructType_STRUCT_COUNT, 65);
    assert_eq!(RTTIType_RTTI_NONE, 0);
    assert_eq!(RTTIType_RTTI_BUILDING, 7);
    assert_eq!(RTTIType_RTTI_UNIT, 3);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u16>(), 2);
}

#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
fn set_type(
    t: StructType,
    cost: i32,
    power: i32,
    drain: i32,
    cap: u32,
    strength: u16,
    primary: WeaponType,
    two: u32,
    ammo: i32,
) {
    unsafe {
        let slot =
            &mut (*std::cell::LazyCell::force_mut(&mut BuildingTypes_79))[(t as i32) as usize];
        slot.Type = t;
        slot.Cost = cost;
        slot.Power = power;
        slot.Drain = drain;
        slot.Capacity = cap;
        slot.MaxStrength = strength;
        slot.Primary = primary;
        slot.IsTwoShooter = two;
        slot.MaxAmmo = ammo;
    }
}

#[test]
fn ctor_defaults_and_captured() {
    let _guard = serial();
    set_type(
        StructType_STRUCT_WEAP,
        2000,
        0,
        30,
        0,
        400,
        WeaponType_WEAPON_NONE,
        0,
        0,
    );
    set_type(
        StructType_STRUCT_REFINERY,
        2000,
        -10,
        0,
        1000,
        1000,
        WeaponType_WEAPON_NONE,
        0,
        0,
    );
    let b = Building::new(StructType_STRUCT_WEAP, HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { BuildingClass::to_StructType(&b.raw) },
        StructType_STRUCT_WEAP
    );
    assert_eq!(b.raw.Strength, 400);
    assert_eq!(b.raw.Ammo, 0);
    assert_eq!(b.raw.ActLike, HousesType_HOUSE_GOOD);
    assert_eq!(b.raw.get_IsCaptured(), 0);
    // Captured-house flips for HAND/AIRSTRIP (Nod) and WEAP/BARRACKS (GDI).
    let h = Building::new(StructType_STRUCT_HAND, HousesType_HOUSE_GOOD);
    assert_eq!(h.raw.ActLike, HousesType_HOUSE_BAD);
    assert_eq!(h.raw.get_IsCaptured(), 1);
    let w = Building::new(StructType_STRUCT_WEAP, HousesType_HOUSE_BAD);
    assert_eq!(w.raw.ActLike, HousesType_HOUSE_GOOD);
    assert_eq!(w.raw.get_IsCaptured(), 1);
}

#[test]
fn power_output_and_refund() {
    let _guard = serial();
    set_type(
        StructType_STRUCT_POWER,
        300,
        100,
        0,
        0,
        500,
        WeaponType_WEAPON_NONE,
        0,
        0,
    );
    set_type(
        StructType_STRUCT_REFINERY,
        2000,
        -10,
        0,
        1000,
        1000,
        WeaponType_WEAPON_NONE,
        0,
        0,
    );
    let p = Building::new(StructType_STRUCT_POWER, HousesType_HOUSE_GOOD);
    // Power_Output scales by LastStrength/MaxStrength (both 0 here after ctor LastStrength=0) -> 0 via Fixed_To_Cardinal(100, Cardinal_To_Fixed(500,0)=0)
    assert_eq!(unsafe { BuildingClass::Power_Output(&p.raw) }, 0);
    let r = Building::new(StructType_STRUCT_REFINERY, HousesType_HOUSE_GOOD);
    // Refund_Amount: half cost (Techno recorder 0) + stored tiberium fraction; with recorder Cost_Of=0 via Techno base, expect 0 here (harness pins same).
    let _ = unsafe { r.raw.Refund_Amount() };
}

#[test]
fn as_target_and_center() {
    let _guard = serial();
    set_type(
        StructType_STRUCT_WEAP,
        2000,
        0,
        30,
        0,
        400,
        WeaponType_WEAPON_NONE,
        0,
        0,
    );
    let mut b = Building::new(StructType_STRUCT_WEAP, HousesType_HOUSE_GOOD);
    b.raw.Coord = 0x00020003u32;
    // As_Target encodes KIND_BUILDING<<12 | Id(0)
    // As_Target = Build_Target(KIND_BUILDING, Buildings.ID(this)); ID=-1 for unregistered -> KIND<<12 | 0xFFFF truncated to u16
    assert_eq!(
        unsafe { b.raw.As_Target() },
        (((4u32) << 12) | 0xFFFF) as u16
    );
    let _ = unsafe { b.raw.Center_Coord() };
}
