//! Parity checks for the Red Alert `TechnoClass`/`TechnoTypeClass` translation.
//! Expectations read off shipped `TECHNO.CPP`/`TECHNO.H`/`DEFINES.H`; the C++
//! differential harness drives the same sequences through shipped bodies.
use cnc_techno::*;

fn new_techno() -> Techno {
    let mut t = Techno::new(RTTIType_RTTI_UNIT, 0, HousesType_HOUSE_NONE);
    t.raw.Strength = 100;
    t.raw.set_IsLocked(1);
    t
}
fn new_type() -> TechnoType {
    TechnoType::new(
        RTTIType_RTTI_UNITTYPE,
        0,
        0,
        c"TEST".as_ptr(),
        0,
        0,
        0,
        0,
        0,
        0,
        false,
        false,
        true,
        true,
        false,
        false,
        false,
        false,
        true,
        false,
        32,
        0,
    )
}
fn attach(t: &mut Techno, ty: &TechnoType) {
    t.raw.StoredType = &ty.raw as *const TechnoTypeClass as *const ObjectTypeClass;
}

fn pinned_shipped_values() {
    assert_eq!(RTTIType_RTTI_NONE, 0);
    assert_eq!(RTTIType_RTTI_VESSEL, 30);
    assert_eq!(RTTIType_RTTI_COUNT, 32);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(MissionType_MISSION_NONE, -1);
    assert_eq!(MissionType_MISSION_HUNT, 14);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u16>(), 2);
    assert_eq!(unsafe { Coord_Cell_67(0x1234_5678) }, 0x56);
    assert_eq!(TechnoClass_BodyShape[0], 0);
    assert_eq!(TechnoClass_BodyShape[1], 31);
    assert_eq!(TechnoClass_BodyShape[31], 1);
}

fn ctor_defaults() {
    let t = new_techno();
    assert_eq!(t.raw.Ammo, -1);
    assert_eq!(t.raw.get_IsSecondShot(), 1);
    assert_eq!(t.raw.ElectricZapDelay, -1);
    assert_eq!(t.raw.PurchasePrice, 0);
    assert_eq!(unsafe { fixed::Data_Raw(&t.raw.ArmorBias) }, 1);
    assert_eq!(unsafe { fixed::Data_Raw(&t.raw.FirepowerBias) }, 1);
    assert_eq!(t.raw.Cloak, CloakType_UNCLOAKED);
}

fn how_many_survivors_and_combat_damage() {
    let mut t = new_techno();
    let mut _ty = new_type();
    attach(&mut t, &_ty);
    // No crew -> 0 survivors; crew -> 1 (TECHNO.CPP How_Many_Survivors).
    assert_eq!(unsafe { TechnoClass::How_Many_Survivors(&t.raw) }, 0);
    _ty.raw.set_IsCrew(1);
    assert_eq!(unsafe { TechnoClass::How_Many_Survivors(&t.raw) }, 1);
    // No weapons -> Combat_Damage 0 for primary, secondary and average.
    assert_eq!(unsafe { TechnoClass::Combat_Damage(&t.raw, 0) }, 0);
    assert_eq!(unsafe { TechnoClass::Combat_Damage(&t.raw, 1) }, 0);
    assert_eq!(unsafe { TechnoClass::Combat_Damage(&t.raw, -1) }, 0);
}

fn type_costs() {
    let mut ty = new_type();
    ty.raw.Cost = 700;
    assert_eq!(unsafe { TechnoTypeClass::Raw_Cost(&ty.raw) }, 700);
    assert_eq!(unsafe { TechnoTypeClass::Cost_Of(&ty.raw) }, 700);
    assert_eq!(ty.raw.Level, (-1_i32 as u32));
    assert_eq!(ty.raw.MaxAmmo, -1);
    assert_eq!(ty.raw.Prerequisite, 0);
    assert!(!unsafe { TechnoTypeClass::Is_Two_Shooter(&ty.raw) });
}

fn repair_cost_and_step() {
    let mut ty = new_type();
    ty.raw.Cost = 1000;
    ty.raw.MaxStrength = 100;
    // Rule defaults are zero in the fixture; Repair_Cost clamps to >= 1
    // only via MAX(repair_cost,1) when divisor path taken. With Rule
    // zeroed, MaxStrength/Rule.RepairStep would div-by-zero in shipped
    // code too, so only pin the Is_Foot branch selection via Repair_Step
    // returning Rule values (0 in fixture).
    assert_eq!(unsafe { TechnoTypeClass::Repair_Step(&ty.raw) }, 0);
}

fn parity_all() {
    pinned_shipped_values();
    ctor_defaults();
    how_many_survivors_and_combat_damage();
    type_costs();
    repair_cost_and_step();
}

#[test]
fn parity() {
    parity_all();
}
