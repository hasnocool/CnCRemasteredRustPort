//! Parity checks for the Red Alert `BuildingClass` translation.
#![allow(static_mut_refs)]
use cnc_building::*;

#[test]
fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(HousesType_HOUSE_BAD, 9);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(StructType_STRUCT_NONE, -1);
    assert_eq!(StructType_STRUCT_WEAP, 2);
    assert_eq!(StructType_STRUCT_REFINERY, 12);
    assert_eq!(StructType_STRUCT_POWER, 17);
    assert_eq!(StructType_STRUCT_COUNT, 84);
    assert_eq!(RTTIType_RTTI_NONE, 0);
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(RTTIType_RTTI_UNIT, 28);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u16>(), 2);
}

fn set_type(t: StructType, cost: i32, power: i32, drain: i32, cap: u32, strength: u16, ammo: i32) {
    unsafe {
        cnc_building_set_building_type(
            t as i32,
            cost,
            power,
            drain,
            cap,
            strength as i32,
            WeaponType_WEAPON_NONE as i32,
            0,
            ammo,
            0,
            0,
            0,
        );
    }
}

fn type_slot(t: StructType) -> *mut BuildingTypeClass {
    unsafe {
        let vec = std::cell::LazyCell::force_mut(&mut BuildingTypes_109);
        *DynamicVectorClass_BuildingTypeClass_ptr_::Ptr_6(vec, t as i32)
    }
}

// One sequential test: the type vector and house stubs are process globals,
// so parallel cases would race each other.
#[test]
fn ctor_and_queries() {
    set_type(StructType_STRUCT_WEAP, 2000, 0, 30, 0, 400, 0);
    set_type(StructType_STRUCT_REFINERY, 2000, -10, 0, 1000, 1000, 0);
    set_type(StructType_STRUCT_POWER, 300, 100, 0, 0, 500, 0);

    let mut b = Building::new(StructType_STRUCT_WEAP, HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { BuildingClass::to_StructType(&b.raw) },
        StructType_STRUCT_WEAP
    );
    assert_eq!(b.raw.Strength, 400);
    assert_eq!(b.raw.Ammo, 0);
    assert_eq!(b.raw.ActLike, HousesType_HOUSE_GOOD);
    assert_eq!(b.raw.get_IsCaptured(), 0);
    assert_eq!(b.raw.get_IsAllowedToSell(), 1);
    assert_eq!(b.raw.get_IsSecondShot(), 1);
    assert_eq!(b.raw.BState, BStateType_BSTATE_NONE);

    // RA ctor has no TD-style captured-house flip: ActLike follows the house.
    let w = Building::new(StructType_STRUCT_WEAP, HousesType_HOUSE_BAD);
    assert_eq!(w.raw.ActLike, HousesType_HOUSE_BAD);
    assert_eq!(w.raw.get_IsCaptured(), 0);

    // Power_Output scales by LastStrength/MaxStrength (ctor zeroes it).
    let mut p = Building::new(StructType_STRUCT_POWER, HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { BuildingClass::Power_Output(&p.raw) }, 0);
    p.raw.LastStrength = 500;
    assert_eq!(unsafe { BuildingClass::Power_Output(&p.raw) }, 100);

    // Center_Coord adds CenterOffset[Size]; Size is 0 here, offset 8388736.
    b.raw.Coord = 0x0002_0003;
    let center = unsafe { b.raw.Center_Coord() };
    assert_eq!(center, 0x0002_0003u32.wrapping_add(8388736));

    // Target_Coord falls back to Center_Coord when FoundationFace is NONE.
    unsafe {
        (*type_slot(StructType_STRUCT_WEAP)).FoundationFace = FacingType_FACING_NONE;
    }
    assert_eq!(unsafe { b.raw.Target_Coord() }, center);

    assert_eq!(unsafe { b.raw.Pip_Count() }, 0);
    assert!(!unsafe { b.raw.Can_Demolish() });
    assert!(!unsafe { b.raw.Can_Capture() });
    assert_eq!(unsafe { b.raw.Fire_Direction() }, DirType_DIR_N);
    assert_eq!(
        unsafe { TechnoClass::Refund_Amount(&b.raw as *const BuildingClass as *const TechnoClass) },
        0
    );
    let expected_target = (((KindType_KIND_CELL as u32) << 12)
        | (unsafe { Coord_Cell_53(b.raw.Coord) } as u16 as u32)) as u16;
    assert_eq!(
        unsafe { ObjectClass::As_Target(&b.raw as *const BuildingClass as *const ObjectClass) },
        expected_target
    );

    // Can_Capture flips with IsCaptureable; restore the slot afterwards.
    unsafe {
        (*type_slot(StructType_STRUCT_WEAP)).set_IsCaptureable(1);
    }
    assert!(unsafe { b.raw.Can_Capture() });
    unsafe {
        (*type_slot(StructType_STRUCT_WEAP)).set_IsCaptureable(0);
        (*type_slot(StructType_STRUCT_WEAP)).FoundationFace = 0;
    }

    // C ABI round trip.
    unsafe {
        let raw = cnc_building_new(StructType_STRUCT_POWER as i32, HousesType_HOUSE_GOOD as i32);
        assert_eq!(cnc_building_to_struct(raw), StructType_STRUCT_POWER as i32);
        assert_eq!(cnc_building_get_strength(raw), 500);
        assert_eq!(cnc_building_power_output(raw), 0);
        cnc_building_set_strength(raw, 250);
        assert_eq!(cnc_building_get_strength(raw), 250);
        cnc_building_set_coord(raw, 0x1234);
        assert_eq!(cnc_building_get_coord(raw), 0x1234);
        assert_eq!(cnc_building_get_actlike(raw), HousesType_HOUSE_GOOD as i32);
        assert_eq!(cnc_building_get_is_captured(raw), 0);
        assert_eq!(cnc_building_get_bstate(raw), BStateType_BSTATE_NONE as i32);
        cnc_building_destroy(raw);
    }
}
