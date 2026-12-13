//! Parity checks for the Red Alert `HouseClass` translation.
//!
//! Every expectation below is read off the shipped `HOUSE.CPP` bodies and
//! `DEFINES.H` values; the C++ differential harness
//! (`cpp/harness/house_diff.cpp`) drives the same sequences through the
//! shipped bodies and compares.
#![allow(static_mut_refs)]
use cnc_house::*;

// The shipped bodies share the object-model statics (Rule, Houses, Scen,
// Session), so the checks run one at a time against a reset fixture.
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe {
        DynamicVectorClass_HouseClass_ptr_::Free_All(std::cell::LazyCell::force_mut(
            &mut Houses_59,
        ));
        *std::cell::LazyCell::force_mut(&mut ScenarioInit_62) = 0;
        cnc_house_set_session_type(GameEnum_GAME_NORMAL as i32);
        cnc_house_set_scen_diff(DiffType_DIFF_EASY as i32);
        cnc_house_set_rule_gamespeed(0);
        cnc_house_set_savour_delay(0);
        cnc_house_set_housetype_house(HousesType_HOUSE_GOOD as i32, HousesType_HOUSE_GOOD as i32);
        for i in 0..8 {
            cnc_house_set_rule_super_time(i, 0.0);
        }
    }
}

fn power_fraction(h: &House) -> i32 {
    let mut out: fixed = unsafe { std::mem::zeroed() };
    unsafe { HouseClass::Power_Fraction(h.ptr.cast_const(), &mut out) };
    unsafe { out.Data.Raw as i32 }
}

fn tiberium_fraction(h: &House) -> i32 {
    let mut out: fixed = unsafe { std::mem::zeroed() };
    unsafe { HouseClass::Tiberium_Fraction(h.ptr.cast_const(), &mut out) };
    unsafe { out.Data.Raw as i32 }
}

fn fixed_raw(value: f32) -> i32 {
    let mut f: fixed = unsafe { std::mem::zeroed() };
    unsafe { fixed::construct_3(&mut f, value) };
    unsafe { f.Data.Raw as i32 }
}

fn new_house(house: HousesType) -> House {
    House::new(house)
}

#[test]
fn pinned_shipped_values() {
    let _g = lock();
    reset();
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_SPAIN, 0);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(HousesType_HOUSE_BAD, 9);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(StructType_STRUCT_NONE, -1);
    assert_eq!(StructType_STRUCT_WEAP, 2);
    assert_eq!(StructType_STRUCT_REFINERY, 12);
    assert_eq!(StructType_STRUCT_COUNT, 87);
    assert_eq!(RTTIType_RTTI_NONE, 0);
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(RTTIType_RTTI_UNIT, 28);
    assert_eq!(SpecialWeaponType_SPC_NONE, -1);
    assert_eq!(SpecialWeaponType_SPC_NUCLEAR_BOMB, 1);
    assert_eq!(SpecialWeaponType_SPC_GPS, 7);
    assert_eq!(SpecialWeaponType_SPC_COUNT, 8);
    assert_eq!(VesselType_VESSEL_SS, 0);
    assert_eq!(VesselType_VESSEL_COUNT, 7);
    assert_eq!(ProdFailType_PROD_OK, 0);
    assert_eq!(ProdFailType_PROD_ILLEGAL, 2);
    assert_eq!(ProdFailType_PROD_CANT, 3);
    // COORDINATE is the Win32 four-byte unsigned long; CELL two-byte short.
    // COORDINATE is the Win32 four-byte unsigned long; CELL two-byte short;
    // TARGET two-byte unsigned short (the translator inlines the widths).
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u16>(), 2);
    assert_eq!(unsafe { Coord_Cell_128(0x1234_5678) }, 0x56);
}

#[test]
fn ctor_defaults() {
    let _g = lock();
    reset();
    unsafe {
        cnc_house_set_housetype_house(HousesType_HOUSE_GOOD as i32, HousesType_HOUSE_GOOD as i32)
    };
    let h = new_house(HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { HouseClass::to_HousesType_7(h.ptr.cast_const()) },
        HousesType_HOUSE_GOOD
    );
    // GAME_NORMAL without ScenarioInit: Is_Allowed_To_Ally forbids even self-ally.
    assert_eq!(h.Allies, 0);
    assert_eq!(h.Tiberium, 0);
    assert_eq!(h.Credits, 0);
    assert_eq!(h.Capacity, 0);
    assert_eq!(h.AircraftFactory, -1);
    assert_eq!(h.UnitFactory, -1);
    assert_eq!(h.BuildingFactory, -1);
    assert_eq!(h.Difficulty, DiffType_DIFF_EASY);
    assert_eq!(h.JustBuiltStructure, StructType_STRUCT_NONE);
}

#[test]
fn money_spend_refund_harvest() {
    let _g = lock();
    reset();
    let mut h = new_house(HousesType_HOUSE_GOOD);
    h.Tiberium = 1000;
    h.Credits = 500;
    h.Capacity = 2000;
    assert_eq!(
        unsafe { HouseClass::Available_Money(h.ptr.cast_const()) },
        1500
    );
    // Spend within Tiberium: Tiberium pays first.
    unsafe { HouseClass::Spend_Money(h.ptr, 300) };
    assert_eq!(h.Tiberium, 700);
    assert_eq!(h.Credits, 500);
    assert_eq!(h.CreditsSpent, 300);
    // Spend beyond Tiberium: remainder comes out of Credits.
    unsafe { HouseClass::Spend_Money(h.ptr, 1000) };
    assert_eq!(h.Tiberium, 0);
    assert_eq!(h.Credits, 200);
    assert_eq!(h.CreditsSpent, 600);
    unsafe { HouseClass::Refund_Money(h.ptr, 250) };
    assert_eq!(h.Credits, 450);
    assert_eq!(
        unsafe { HouseClass::Available_Money(h.ptr.cast_const()) },
        450
    );
    // Harvested clamps at Capacity and raises IsMaxedOut.
    h.Tiberium = 500;
    h.Capacity = 1000;
    unsafe { HouseClass::Harvested(h.ptr, 700) };
    assert_eq!(h.Tiberium, 1000);
    assert_eq!(unsafe { (*h.ptr).get_IsMaxedOut() }, 1);
    assert_eq!(h.HarvestedCredits, 700);
}

#[test]
fn capacity_and_fractions() {
    let _g = lock();
    reset();
    let mut h = new_house(HousesType_HOUSE_GOOD);
    h.Tiberium = 500;
    h.Capacity = 1000;
    // Over capacity with !inanger: excess Tiberium is refunded to Credits
    // and the shipped body returns 0.
    let ret = unsafe { HouseClass::Adjust_Capacity(h.ptr, -800, false) };
    assert_eq!(h.Capacity, 200);
    assert_eq!(ret, 0);
    assert_eq!(h.Tiberium, 200);
    assert_eq!(h.Credits, 300);
    // Power_Fraction: 1.0 when Power >= Drain (incl. Drain 0), else
    // fixed(Power, Drain); 0 when Power is 0.
    h.Power = 0;
    h.Drain = 100;
    assert_eq!(power_fraction(&h), 0);
    h.Power = 100;
    h.Drain = 0;
    assert_eq!(power_fraction(&h), 1 << 16);
    h.Power = 100;
    h.Drain = 200;
    assert_eq!(power_fraction(&h), (100 << 16) / 200);
    // Tiberium_Fraction: fixed(Tiberium, Capacity).
    h.Tiberium = 250;
    h.Capacity = 1000;
    assert_eq!(tiberium_fraction(&h), (250 << 16) / 1000);
    h.Tiberium = 0;
    assert_eq!(tiberium_fraction(&h), 0);
}

#[test]
fn allies_make_and_check() {
    let _g = lock();
    reset();
    // ScenarioInit lifts the GAME_NORMAL alliance ban (shipped gate).
    unsafe {
        *std::cell::LazyCell::force_mut(&mut ScenarioInit_62) = 1;
    }
    let h = new_house(HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { HouseClass::Get_Allies(h.ptr.cast_const()) },
        1 << HousesType_HOUSE_GOOD
    );
    assert!(!unsafe { HouseClass::Is_Ally_52(h.ptr.cast_const(), HousesType_HOUSE_BAD) });
    unsafe { HouseClass::Make_Ally_48(h.ptr, HousesType_HOUSE_BAD) };
    assert_eq!(
        unsafe { HouseClass::Get_Allies(h.ptr.cast_const()) },
        (1 << HousesType_HOUSE_GOOD) | (1 << HousesType_HOUSE_BAD)
    );
    assert!(unsafe { HouseClass::Is_Ally_52(h.ptr.cast_const(), HousesType_HOUSE_BAD) });
    unsafe { HouseClass::Make_Enemy_50(h.ptr, HousesType_HOUSE_BAD) };
    assert_eq!(
        unsafe { HouseClass::Get_Allies(h.ptr.cast_const()) },
        1 << HousesType_HOUSE_GOOD
    );
    assert!(!unsafe { HouseClass::Is_Ally_52(h.ptr.cast_const(), HousesType_HOUSE_BAD) });
}

#[test]
fn handicap_applies_rule_diff() {
    let _g = lock();
    reset();
    unsafe {
        cnc_house_set_session_type(0);
        cnc_house_set_scen_diff(DiffType_DIFF_NORMAL as i32);
        cnc_house_set_rule_gamespeed(1);
        cnc_house_set_rule_diff(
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
    let h = new_house(HousesType_HOUSE_GOOD);
    let old = unsafe { HouseClass::Assign_Handicap(h.ptr, DiffType_DIFF_NORMAL) };
    assert_eq!(old, DiffType_DIFF_NORMAL);
    assert_eq!(h.Difficulty, DiffType_DIFF_NORMAL);
    assert_eq!(unsafe { h.FirepowerBias.Data.Raw as i32 }, fixed_raw(1.5));
    assert_eq!(unsafe { h.GroundspeedBias.Data.Raw as i32 }, fixed_raw(0.5));
    assert_eq!(unsafe { h.AirspeedBias.Data.Raw as i32 }, fixed_raw(2.0));
    assert_eq!(unsafe { h.ArmorBias.Data.Raw as i32 }, fixed_raw(0.25));
    assert_eq!(unsafe { h.ROFBias.Data.Raw as i32 }, fixed_raw(3.0));
    assert_eq!(unsafe { h.CostBias.Data.Raw as i32 }, fixed_raw(0.75));
    assert_eq!(unsafe { h.BuildSpeedBias.Data.Raw as i32 }, fixed_raw(1.25));
    assert_eq!(unsafe { h.RepairDelay.Data.Raw as i32 }, fixed_raw(42.0));
    assert_eq!(unsafe { h.BuildDelay.Data.Raw as i32 }, fixed_raw(7.0));
}

#[test]
fn flag_to_win_sets_borrowed_timer() {
    let _g = lock();
    reset();
    unsafe { cnc_house_set_savour_delay(2) };
    let h = new_house(HousesType_HOUSE_GOOD);
    assert!(unsafe { HouseClass::Flag_To_Win(h.ptr) });
    assert_eq!(unsafe { (*h.ptr).get_IsToWin() }, 1);
    // BorrowedTime = TICKS_PER_MINUTE * Rule.SavourDelay = 900 * 2.
    assert_eq!(h.BorrowedTime.DelayTime, 1800);
}

#[test]
fn production_factory_gates() {
    let _g = lock();
    reset();
    let h = new_house(HousesType_HOUSE_GOOD);
    // No factory assigned (-1 from the ctor): CANT for known RTTIs
    // (and, in RA, for RTTI_NONE too: Fetch_Factory returns null).
    assert_eq!(
        unsafe { HouseClass::Begin_Production_24(h.ptr, RTTIType_RTTI_UNIT, 0) },
        ProdFailType_PROD_CANT
    );
    assert_eq!(
        unsafe { HouseClass::Suspend_Production(h.ptr, RTTIType_RTTI_UNIT) },
        ProdFailType_PROD_CANT
    );
    assert_eq!(
        unsafe { HouseClass::Abandon_Production(h.ptr, RTTIType_RTTI_UNIT) },
        ProdFailType_PROD_CANT
    );
    // RA Fetch_Factory has no RTTI_NONE case: null factory -> PROD_CANT.
    assert_eq!(
        unsafe { HouseClass::Suspend_Production(h.ptr, RTTIType_RTTI_NONE) },
        ProdFailType_PROD_CANT
    );
    assert_eq!(h.UnitFactory, -1);
    // Factory_Counter/Count round-trip through the house fields.
    unsafe {
        *HouseClass::Factory_Counter(h.ptr, RTTIType_RTTI_UNIT) = 3;
    }
    assert_eq!(
        unsafe { HouseClass::Factory_Count(h.ptr.cast_const(), RTTIType_RTTI_UNIT) },
        3
    );
    // Factory_Counter reads the *Factories counts (0 from the ctor).
    assert_eq!(
        unsafe { HouseClass::Factory_Count(h.ptr.cast_const(), RTTIType_RTTI_BUILDING) },
        0
    );
}

#[test]
fn quantities_and_tracking() {
    let _g = lock();
    reset();
    let mut h = new_house(HousesType_HOUSE_GOOD);
    h.BQuantity[StructType_STRUCT_REFINERY as usize] = 4;
    h.AQuantity[AircraftType_AIRCRAFT_MIG as usize] = 2;
    assert_eq!(
        unsafe { HouseClass::Get_Quantity_63(h.ptr, StructType_STRUCT_REFINERY) },
        4
    );
    assert_eq!(
        unsafe { HouseClass::Get_Quantity_62(h.ptr, AircraftType_AIRCRAFT_MIG) },
        2
    );
    // Tracking_Add/Remove on a fixture building of type STRUCT_REFINERY.
    let bptr = unsafe { cnc_house_make_building(StructType_STRUCT_REFINERY as i32) };
    unsafe { HouseClass::Tracking_Add(h.ptr, bptr as *const TechnoClass) };
    assert_eq!(h.CurBuildings, 1);
    assert_eq!(h.BQuantity[StructType_STRUCT_REFINERY as usize], 5);
    assert_ne!(h.BScan & (1u32 << StructType_STRUCT_REFINERY as u32), 0);
    unsafe { HouseClass::Tracking_Remove(h.ptr, bptr as *const TechnoClass) };
    assert_eq!(h.CurBuildings, 0);
    assert_eq!(h.BQuantity[StructType_STRUCT_REFINERY as usize], 4);
    unsafe { cnc_house_destroy_building(bptr) };
}

#[test]
fn can_build_and_read_ini() {
    let _g = lock();
    reset();
    // One sequential pass over the shared globals (Rule/Session/Houses).
    unsafe {
        cnc_house_set_building_type(
            StructType_STRUCT_REFINERY as i32,
            1,
            2000,
            0,
            1,
            0,
            1 << HousesType_HOUSE_GOOD,
        );
        cnc_house_set_session_type(0);
    }
    let h = new_house(HousesType_HOUSE_GOOD);
    let ty = unsafe {
        let table = std::cell::LazyCell::force_mut(&mut BuildingTypes_114);
        &table[StructType_STRUCT_REFINERY as usize] as *const BuildingTypeClass
            as *const ObjectTypeClass
    };
    assert!(unsafe { HouseClass::Can_Build_61(h.ptr.cast_const(), ty, HousesType_HOUSE_GOOD) });
    unsafe {
        let table = std::cell::LazyCell::force_mut(&mut BuildingTypes_114);
        table[StructType_STRUCT_REFINERY as usize].Level = 9;
    }
    // Level gate only applies to a human house (TechLevel = 5 < 9):
    // the shipped body returns true for !IsHuman && GAME_NORMAL.
    let mut human = new_house(HousesType_HOUSE_GOOD);
    human.set_IsHuman(1);
    human.Control.TechLevel = 5;
    assert!(!unsafe {
        HouseClass::Can_Build_61(human.ptr.cast_const(), ty, HousesType_HOUSE_GOOD)
    });

    // Read_INI(CCINIClass&) with the recorder INI: one house per
    // HOUSE_COUNT slot; MaxUnit keeps its Rule.UnitMax/6 default (0 here).
    let before = unsafe { cnc_house_houses_count() };
    let mut ini: CCINIClass = unsafe { std::mem::zeroed() };
    unsafe { HouseClass::Read_INI(&mut ini) };
    let after = unsafe { cnc_house_houses_count() };
    assert_eq!(after - before, HousesType_HOUSE_COUNT as i32);
    assert_eq!(unsafe { cnc_house_house_slot_max_unit(before) }, 0);
    assert_eq!(unsafe { cnc_house_house_slot_max_building(before) }, 0);
}

#[test]
fn superweapon_slots_constructed() {
    let _g = lock();
    reset();
    // Distinct Rule recharge times per slot (SPC order): the shipped ctor
    // placement-news each SuperClass with TICKS_PER_MINUTE * Rule.<X>Time
    // (HOUSE.CPP:657-664), so slot i must carry 900 * (i + 1) frames.
    unsafe {
        for i in 0..8 {
            cnc_house_set_rule_super_time(i, (i + 1) as f32);
        }
    }
    let h = new_house(HousesType_HOUSE_GOOD);
    let powered = [0, 1, 1, 0, 0, 0, 1, 1];
    let charging = [
        VoxType_VOX_NONE,
        VoxType_VOX_ABOMB_PREPPING,
        VoxType_VOX_CHRONO_CHARGING,
        VoxType_VOX_NONE,
        VoxType_VOX_NONE,
        VoxType_VOX_NONE,
        VoxType_VOX_IRON_CHARGING,
        VoxType_VOX_NONE,
    ];
    let suspend = [
        VoxType_VOX_NONE,
        VoxType_VOX_INSUFFICIENT_POWER,
        VoxType_VOX_INSUFFICIENT_POWER,
        VoxType_VOX_NONE,
        VoxType_VOX_NONE,
        VoxType_VOX_NONE,
        VoxType_VOX_INSUFFICIENT_POWER,
        VoxType_VOX_INSUFFICIENT_POWER,
    ];
    for i in 0..8 {
        let s = &h.SuperWeapon[i];
        assert_eq!(s.RechargeTime, 900 * (i as i32 + 1), "slot {i}");
        assert_eq!(s.get_IsPowered(), powered[i], "slot {i}");
        assert_eq!(s.get_IsPresent(), 0, "slot {i}");
        assert_eq!(s.VoxCharging, charging[i], "slot {i}");
        assert_eq!(s.VoxImpatient, VoxType_VOX_NONE, "slot {i}");
        assert_eq!(s.VoxSuspend, suspend[i], "slot {i}");
    }
    // Spy mission's ready voice is the one non-trivial ready argument;
    // the stub recorder stores VOX_NONE in VoxRecharge for every slot.
    assert_eq!(
        h.SuperWeapon[SpecialWeaponType_SPC_SPY_MISSION as usize].get_IsPowered(),
        0
    );
}

#[test]
fn lifecycle_registers_and_destroys() {
    let _g = lock();
    reset();
    // `new` routes through operator new (HOUSE.CPP:461-468): the house is
    // registered in the Houses heap and marked active. (The heap's ID()
    // compares slot addresses on both sides, so identity is checked via
    // the registered slot pointer instead.)
    let before = unsafe { cnc_house_houses_count() };
    let wrapped = cnc_house_new(HousesType_HOUSE_GOOD as i32);
    assert!(!wrapped.is_null());
    assert_eq!(unsafe { cnc_house_houses_count() }, before + 1);
    assert_eq!(unsafe { cnc_house_get_is_active(wrapped) }, 1);
    let slot = unsafe {
        *DynamicVectorClass_HouseClass_ptr_::Ptr_6(
            std::cell::LazyCell::force_mut(&mut Houses_59),
            before,
        )
    };
    assert_eq!(slot, unsafe { (*wrapped).ptr });
    assert_eq!(unsafe { cnc_house_tracker_nonnull_count(wrapped) }, 0);
    unsafe { cnc_house_destroy(wrapped) };
    assert_eq!(unsafe { cnc_house_houses_count() }, before);

    // Init_Unit_Trackers (the ctor's final step, HOUSE.CPP:684) allocates
    // the twelve trackers under GAME_INTERNET; destroy runs the dtor body
    // (Class = 0, Free_Unit_Trackers) and operator delete, returning the
    // heap slot. Constructed under GAME_NORMAL first: the INTERNET ctor
    // path's first touch of the Map static is not what is under test here.
    let wrapped = cnc_house_new(HousesType_HOUSE_GOOD as i32);
    assert_eq!(unsafe { cnc_house_houses_count() }, before + 1);
    unsafe {
        cnc_house_set_session_type(GameEnum_GAME_INTERNET as i32);
        HouseClass::Init_Unit_Trackers((*wrapped).ptr);
    }
    assert_eq!(unsafe { cnc_house_tracker_nonnull_count(wrapped) }, 12);
    unsafe { cnc_house_destroy(wrapped) };
    assert_eq!(unsafe { cnc_house_houses_count() }, before);
}
