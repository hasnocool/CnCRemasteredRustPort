//! Parity checks for the Tiberian Dawn `HouseClass` translation.
//!
//! Every expectation below is read off the shipped `HOUSE.CPP` bodies and
//! `DEFINES.H` values; the C++ differential harness
//! (`cpp/harness/house_td_diff.cpp`) drives the same sequences through the
//! shipped bodies and compares.
#![allow(static_mut_refs)]
use std::os::raw::c_char;

use cnc_house_td::*;

fn new_house(house: HousesType) -> House {
    House::new(house)
}

fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_BAD, 1);
    assert_eq!(HousesType_HOUSE_COUNT, 10);
    assert_eq!(StructType_STRUCT_NONE, -1);
    assert_eq!(StructType_STRUCT_WEAP, 0);
    assert_eq!(StructType_STRUCT_REFINERY, 7);
    assert_eq!(StructType_STRUCT_COUNT, 65);
    assert_eq!(RTTIType_RTTI_NONE, 0);
    assert_eq!(RTTIType_RTTI_BUILDING, 7);
    assert_eq!(RTTIType_RTTI_UNIT, 3);
    assert_eq!(ProdFailType_PROD_OK, 0);
    assert_eq!(ProdFailType_PROD_ILLEGAL, 2);
    assert_eq!(ProdFailType_PROD_CANT, 3);
    // COORDINATE is the Win32 four-byte unsigned long; CELL two-byte short.
    // COORDINATE is the Win32 four-byte unsigned long; CELL two-byte short;
    // TARGET two-byte unsigned short (the translator inlines the widths).
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u16>(), 2);
    assert_eq!(unsafe { Coord_Cell_84(0x1234_5678) }, 0x56);
}

fn ctor_defaults() {
    let h = new_house(HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { HouseClass::to_HousesType_6(&h.raw) },
        HousesType_HOUSE_GOOD
    );
    assert_eq!(h.raw.Allies, 1 << HousesType_HOUSE_GOOD);
    assert_eq!(h.raw.Tiberium, 0);
    assert_eq!(h.raw.Credits, 0);
    assert_eq!(h.raw.Capacity, 0);
    assert_eq!(h.raw.AircraftFactory, -1);
    assert_eq!(h.raw.UnitFactory, -1);
    assert_eq!(h.raw.BuildingFactory, -1);
    assert_eq!(h.raw.Difficulty, DiffType_DIFF_NORMAL);
    assert_eq!(h.raw.JustBuilt, StructType_STRUCT_NONE);
}

fn money_spend_refund_harvest() {
    let mut h = new_house(HousesType_HOUSE_GOOD);
    h.raw.Tiberium = 1000;
    h.raw.Credits = 500;
    h.raw.Capacity = 2000;
    assert_eq!(unsafe { HouseClass::Available_Money(&h.raw) }, 1500);
    // Spend within Tiberium: Tiberium pays first.
    unsafe { HouseClass::Spend_Money(&mut h.raw, 300) };
    assert_eq!(h.raw.Tiberium, 700);
    assert_eq!(h.raw.Credits, 500);
    assert_eq!(h.raw.CreditsSpent, 300);
    // Spend beyond Tiberium: remainder comes out of Credits.
    unsafe { HouseClass::Spend_Money(&mut h.raw, 1000) };
    assert_eq!(h.raw.Tiberium, 0);
    assert_eq!(h.raw.Credits, 200);
    assert_eq!(h.raw.CreditsSpent, 600);
    unsafe { HouseClass::Refund_Money(&mut h.raw, 250) };
    assert_eq!(h.raw.Credits, 450);
    assert_eq!(unsafe { HouseClass::Available_Money(&h.raw) }, 450);
    // Harvested clamps at Capacity and raises IsMaxedOut.
    h.raw.Tiberium = 500;
    h.raw.Capacity = 1000;
    unsafe { HouseClass::Harvested(&mut h.raw, 700) };
    assert_eq!(h.raw.Tiberium, 1000);
    assert_eq!(h.raw.get_IsMaxedOut(), 1);
    assert_eq!(h.raw.HarvestedCredits, 700);
}

fn capacity_and_fractions() {
    let mut h = new_house(HousesType_HOUSE_GOOD);
    h.raw.Tiberium = 500;
    h.raw.Capacity = 1000;
    // Over capacity with !inanger: excess Tiberium is refunded to Credits
    // and the shipped body returns 0.
    let ret = unsafe { HouseClass::Adjust_Capacity(&mut h.raw, -800, false) };
    assert_eq!(h.raw.Capacity, 200);
    assert_eq!(ret, 0);
    assert_eq!(h.raw.Tiberium, 200);
    assert_eq!(h.raw.Credits, 300);
    // Power_Fraction: 0x0100 when draining nothing, scaled otherwise.
    h.raw.Power = 0;
    h.raw.Drain = 100;
    assert_eq!(unsafe { HouseClass::Power_Fraction(&h.raw) }, 0);
    h.raw.Power = 100;
    h.raw.Drain = 0;
    assert_eq!(unsafe { HouseClass::Power_Fraction(&h.raw) }, 0x0100);
    h.raw.Power = 100;
    h.raw.Drain = 200;
    assert_eq!(unsafe { HouseClass::Power_Fraction(&h.raw) }, 128);
    // Tiberium_Fraction: Cardinal_To_Fixed(Capacity, Tiberium).
    h.raw.Tiberium = 250;
    h.raw.Capacity = 1000;
    assert_eq!(unsafe { HouseClass::Tiberium_Fraction(&mut h.raw) }, 64);
    h.raw.Tiberium = 0;
    assert_eq!(unsafe { HouseClass::Tiberium_Fraction(&mut h.raw) }, 0);
}

fn allies_make_and_check() {
    let mut h = new_house(HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { HouseClass::Get_Allies(&h.raw) },
        1 << HousesType_HOUSE_GOOD
    );
    assert!(!unsafe { HouseClass::Is_Ally_26(&h.raw, HousesType_HOUSE_BAD) });
    unsafe { HouseClass::Make_Ally_22(&mut h.raw, HousesType_HOUSE_BAD) };
    assert_eq!(
        unsafe { HouseClass::Get_Allies(&h.raw) },
        (1 << HousesType_HOUSE_GOOD) | (1 << HousesType_HOUSE_BAD)
    );
    assert!(unsafe { HouseClass::Is_Ally_26(&h.raw, HousesType_HOUSE_BAD) });
    unsafe { HouseClass::Make_Enemy_24(&mut h.raw, HousesType_HOUSE_BAD) };
    assert_eq!(
        unsafe { HouseClass::Get_Allies(&h.raw) },
        1 << HousesType_HOUSE_GOOD
    );
    assert!(!unsafe { HouseClass::Is_Ally_26(&h.raw, HousesType_HOUSE_BAD) });
}

fn handicap_applies_rule_diff() {
    unsafe {
        cnc_house_td_set_game_to_play(0);
        cnc_house_td_set_rule_diff(
            DiffType_DIFF_NORMAL as i32,
            1.5,
            0.5,
            2.0,
            0.25,
            3.0,
            0.75,
            1.25,
            42.0,
            7.0,
        );
    }
    let mut h = new_house(HousesType_HOUSE_GOOD);
    let old = unsafe { HouseClass::Assign_Handicap(&mut h.raw, DiffType_DIFF_NORMAL) };
    assert_eq!(old, DiffType_DIFF_NORMAL);
    assert_eq!(h.raw.Difficulty, DiffType_DIFF_NORMAL);
    assert_eq!(h.raw.FirepowerBias, 1.5);
    assert_eq!(h.raw.GroundspeedBias, 0.5);
    assert_eq!(h.raw.AirspeedBias, 2.0);
    assert_eq!(h.raw.ArmorBias, 0.25);
    assert_eq!(h.raw.ROFBias, 3.0);
    assert_eq!(h.raw.CostBias, 0.75);
    assert_eq!(h.raw.BuildSpeedBias, 1.25);
    assert_eq!(h.raw.RepairDelay, 42.0);
    assert_eq!(h.raw.BuildDelay, 7.0);
}

fn flag_to_win_sets_borrowed_timer() {
    let mut h = new_house(HousesType_HOUSE_GOOD);
    assert!(unsafe { HouseClass::Flag_To_Win(&mut h.raw) });
    assert_eq!(h.raw.get_IsToWin(), 1);
    // IsV107 is false in the fixture: TICKS_PER_SECOND * 1.
    assert_eq!(h.raw.BorrowedTime.DelayTime, 15);
}

fn production_factory_gates() {
    let mut h = new_house(HousesType_HOUSE_GOOD);
    // No factory assigned (-1 from the ctor): CANT for known RTTIs,
    // ILLEGAL for an unlisted one.
    assert_eq!(
        unsafe { HouseClass::Begin_Production_7(&mut h.raw, RTTIType_RTTI_UNIT, 0) },
        ProdFailType_PROD_CANT
    );
    assert_eq!(
        unsafe { HouseClass::Suspend_Production(&mut h.raw, RTTIType_RTTI_UNIT) },
        ProdFailType_PROD_CANT
    );
    assert_eq!(
        unsafe { HouseClass::Abandon_Production(&mut h.raw, RTTIType_RTTI_UNIT) },
        ProdFailType_PROD_CANT
    );
    assert_eq!(
        unsafe { HouseClass::Suspend_Production(&mut h.raw, RTTIType_RTTI_NONE) },
        ProdFailType_PROD_ILLEGAL
    );
    assert_eq!(h.raw.UnitFactory, -1);
    // Factory_Counter/Count round-trip through the house fields.
    unsafe {
        *HouseClass::Factory_Counter(&mut h.raw, RTTIType_RTTI_UNIT) = 3;
    }
    assert_eq!(
        unsafe { HouseClass::Factory_Count(&h.raw, RTTIType_RTTI_UNIT) },
        3
    );
    // Factory_Counter reads the *Factories counts (0 from the ctor).
    assert_eq!(
        unsafe { HouseClass::Factory_Count(&h.raw, RTTIType_RTTI_BUILDING) },
        0
    );
}

fn quantities_and_tracking() {
    let mut h = new_house(HousesType_HOUSE_GOOD);
    h.raw.BQuantity[StructType_STRUCT_REFINERY as usize] = 4;
    h.raw.AQuantity[AircraftType_AIRCRAFT_ORCA as usize] = 2;
    assert_eq!(
        unsafe { HouseClass::Get_Quantity_119(&mut h.raw, StructType_STRUCT_REFINERY) },
        4
    );
    assert_eq!(
        unsafe { HouseClass::Get_Quantity_118(&mut h.raw, AircraftType_AIRCRAFT_ORCA) },
        2
    );
    // Tracking_Add/Remove on a fixture building of type STRUCT_REFINERY.
    let bptr = unsafe { cnc_house_td_make_building(StructType_STRUCT_REFINERY as i32) };
    unsafe { HouseClass::Tracking_Add(&mut h.raw, bptr as *const TechnoClass) };
    assert_eq!(h.raw.CurBuildings, 1);
    assert_eq!(h.raw.BQuantity[StructType_STRUCT_REFINERY as usize], 5);
    assert_ne!(h.raw.BScan & (1u32 << StructType_STRUCT_REFINERY as u32), 0);
    unsafe { HouseClass::Tracking_Remove(&mut h.raw, bptr as *const TechnoClass) };
    assert_eq!(h.raw.CurBuildings, 0);
    assert_eq!(h.raw.BQuantity[StructType_STRUCT_REFINERY as usize], 4);
    unsafe { cnc_house_td_destroy_building(bptr) };
}

fn can_build_and_read_ini() {
    // One sequential pass over the shared globals (Rule/BuildLevel/Houses).
    unsafe {
        cnc_house_td_set_building_type(
            StructType_STRUCT_REFINERY as i32,
            1,
            2000,
            0,
            1,
            0,
            1 << HousesType_HOUSE_GOOD,
        );
        let table = std::cell::LazyCell::force_mut(&mut BuildingTypes_71);
        table[StructType_STRUCT_REFINERY as usize].Ownable = 1 << HousesType_HOUSE_GOOD;
        cnc_house_td_set_build_level(5);
        cnc_house_td_set_game_to_play(0);
    }
    let h = new_house(HousesType_HOUSE_GOOD);
    assert!(unsafe {
        HouseClass::Can_Build_32(&h.raw, StructType_STRUCT_REFINERY, HousesType_HOUSE_GOOD)
    });
    unsafe {
        let table = std::cell::LazyCell::force_mut(&mut BuildingTypes_71);
        table[StructType_STRUCT_REFINERY as usize].Scenario = 9;
    }
    // Level gate only applies outside GAME_NORMAL for a computer house:
    // the shipped body returns true for !IsHuman && GAME_NORMAL, so flip
    // the fixture to a human house to reach the level test.
    let mut human = new_house(HousesType_HOUSE_GOOD);
    human.raw.set_IsHuman(1);
    assert!(!unsafe {
        HouseClass::Can_Build_32(
            &human.raw,
            StructType_STRUCT_REFINERY,
            HousesType_HOUSE_GOOD,
        )
    });
    unsafe {
        let table = std::cell::LazyCell::force_mut(&mut BuildingTypes_71);
        table[StructType_STRUCT_REFINERY as usize].set_IsBuildable(0);
    }
    assert!(!unsafe {
        HouseClass::Can_Build_32(&h.raw, StructType_STRUCT_REFINERY, HousesType_HOUSE_GOOD)
    });

    // Read_INI(char*) with the recorder INI: each house slot gets the
    // EACH_*_MAX defaults raised to the shipped 150 floor.
    let before = unsafe { cnc_house_td_houses_count() };
    let mut buffer = [0 as c_char; 16];
    unsafe { HouseClass::Read_INI(buffer.as_mut_ptr()) };
    let after = unsafe { cnc_house_td_houses_count() };
    assert_eq!(after - before, 10);
    assert_eq!(unsafe { cnc_house_td_house_slot_max_unit(before) }, 150);
    assert_eq!(unsafe { cnc_house_td_house_slot_max_building(before) }, 150);
}

#[test]
fn parity_all() {
    // One sequential pass: the shipped bodies share the object-model
    // statics (Rule, Houses, BuildLevel), so the checks must not race.
    pinned_shipped_values();
    ctor_defaults();
    money_spend_refund_harvest();
    capacity_and_fractions();
    allies_make_and_check();
    handicap_applies_rule_diff();
    flag_to_win_sets_borrowed_timer();
    production_factory_gates();
    quantities_and_tracking();
    can_build_and_read_ini();
}
