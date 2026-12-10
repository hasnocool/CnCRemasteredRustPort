use cnc_techno_td::*;
use std::os::raw::c_char;

fn make_type() -> TechnoType {
    TechnoType::new(
        777,
        c"TEST".as_ptr(),
        3,
        9000,
        true,
        false,
        true,
        false,
        false,
        true,
        false,
        true,
        true,
        false,
        false,
        false,
        false,
        true,
        true,
        true,
        false,
        12,
        350,
        20,
        7,
        600,
        2,
        99,
        25,
        5,
        1 as WeaponType,
        WeaponType_WEAPON_NONE,
        ArmorType_ARMOR_ALUMINUM,
    )
}

fn set_player_fixture() -> *mut HouseClass {
    let house = unsafe { cnc_techno_td_make_house(0) };
    unsafe {
        cnc_techno_td_set_player_ptr(house);
        cnc_techno_td_set_game_to_play(GameEnum_GAME_NORMAL as i32);
        cnc_techno_td_set_weapon(1, 10, 0x70, 5);
        cnc_techno_td_set_house_fields(house, 1, 1, DiffType_DIFF_NORMAL as i32, 3, 1.5, 100, 50);
        cnc_techno_td_set_rule_diff(0, 0);
    }
    house
}

fn type_ctor_fields_and_costs() {
    let _player = set_player_fixture();
    let ty = make_type();
    let raw = &ty.raw;
    assert_eq!(raw.Cost, 600);
    assert_eq!(raw.Pre, 9000);
    assert_eq!(raw.Level, 3);
    assert_eq!(raw.Scenario, 2);
    assert_eq!(raw.SightRange, 7);
    assert_eq!(raw.MaxAmmo, 12);
    assert_eq!(raw.Primary, 1 as WeaponType);
    assert_eq!(raw.Secondary, WeaponType_WEAPON_NONE);
    assert_eq!(raw.Risk, 14);
    assert_eq!(raw.Reward, 25);
    assert_eq!(raw.Ownable, 5);
    assert_eq!(raw.Name, 777);
    assert_eq!(raw.MaxStrength, 350);
    assert_eq!(raw.IsTransporter, 0);
    assert_eq!(raw.IsBuildable, 1);
    assert_eq!(unsafe { TechnoTypeClass::Cost_Of(raw) }, 600);
    assert_eq!(unsafe { TechnoTypeClass::Raw_Cost(raw) }, 600);
    assert_eq!(unsafe { TechnoTypeClass::Repair_Cost(raw) }, 0);
    assert_eq!(unsafe { TechnoTypeClass::Repair_Step(raw) }, 0);
    assert_eq!(unsafe { TechnoTypeClass::Get_Ownable(raw) }, 5);
    assert_eq!(unsafe { TechnoTypeClass::Max_Passengers(raw) }, 0);
    assert_eq!(
        unsafe { TechnoTypeClass::Time_To_Build(raw, HousesType_HOUSE_GOOD) },
        2400
    );
    assert!(unsafe { TechnoTypeClass::Get_Cameo_Data(raw) }.is_null());
    assert_eq!(unsafe { TechnoTypeClass::Legal_Placement(raw, -1) }, 0);
}

fn transporter_passengers() {
    let ty = TechnoType::new(
        778,
        c"TR".as_ptr(),
        1,
        0,
        false,
        false,
        false,
        true,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        0,
        100,
        0,
        0,
        100,
        0,
        0,
        0,
        0,
        WeaponType_WEAPON_NONE,
        WeaponType_WEAPON_NONE,
        ArmorType_ARMOR_NONE,
    );
    assert_eq!(unsafe { TechnoTypeClass::Max_Passengers(&ty.raw) }, 5);
    assert_eq!(ty.raw.Risk, 0);
}

fn techno_ctor_defaults_and_queries() {
    let _player = set_player_fixture();
    let ty = make_type();
    let techno = Techno::new(HousesType_HOUSE_GOOD);
    let raw = &techno.raw;
    assert_eq!(raw.Ammo, -1);
    assert_eq!(raw.Arm, 0);
    assert_eq!(raw.TarCom, 0);
    assert_eq!(raw.SuspendedTarCom, 0);
    assert_eq!(raw.ArchiveTarget, 0);
    assert_eq!(raw.LineCount, 0);
    assert_eq!(raw.PurchasePrice, 0);
    assert_eq!(raw.Cloak, CloakType_UNCLOAKED);
    assert_eq!(raw.CloakingDevice.Stage, 1);
    assert_eq!(raw.IsOwnedByPlayer, 1);
    assert_eq!(raw.IsALemon, 0);
    assert!(!raw.House.is_null());
    assert_eq!(unsafe { (&*raw).Owner() }, HousesType_HOUSE_GOOD);
    assert!(unsafe { TechnoClass::Is_Techno(raw) });
    assert_eq!(unsafe { TechnoClass::Tiberium_Load(raw) }, 0);
    assert_eq!(unsafe { TechnoClass::Pip_Count(raw) }, 0);
    assert_eq!(unsafe { TechnoClass::Fire_Direction(raw) }, DirType_DIR_N);
    assert_eq!(
        unsafe { FacingClass::Current(&raw.PrimaryFacing) },
        DirType_DIR_N
    );
    let _ = ty;
}

fn risk_value_rearm() {
    let _player = set_player_fixture();
    let ty = make_type();
    let mut techno = Techno::new(HousesType_HOUSE_GOOD);
    techno.raw.ClassOf = &ty.raw as *const TechnoTypeClass as *const ObjectTypeClass;
    assert_eq!(unsafe { TechnoClass::Risk(&techno.raw) }, 14);
    assert_eq!(unsafe { TechnoClass::Value(&techno.raw) }, 39);
    assert_eq!(unsafe { TechnoClass::Rearm_Delay(&techno.raw, true) }, 10);
    assert_eq!(unsafe { TechnoClass::Get_Ownable(&techno.raw) }, 5);
}

fn cloak_and_discovery() {
    let player = set_player_fixture();
    let mut techno = Techno::new(HousesType_HOUSE_GOOD);
    assert!(!unsafe { TechnoClass::Is_Cloaked_53(&techno.raw, HousesType_HOUSE_BAD) });
    techno.raw.Cloak = CloakType_CLOAKED;
    assert!(unsafe { TechnoClass::Is_Cloaked_53(&techno.raw, HousesType_HOUSE_BAD) });

    let other = unsafe { cnc_techno_td_make_house(2) };
    unsafe {
        TechnoClass::Set_Discovered_By_Player(&mut techno.raw, other);
        assert_eq!(techno.raw.IsDiscoveredByPlayerMask, 4);
        assert!(TechnoClass::Is_Discovered_By_Player(&techno.raw, other));
        assert!(!TechnoClass::Is_Discovered_By_Player(
            &techno.raw,
            std::ptr::null_mut()
        ));
        assert!(TechnoClass::Is_Owned_By_Player(
            &techno.raw,
            std::ptr::null_mut()
        ));
        TechnoClass::Clear_Discovered_By_Players(&mut techno.raw);
        assert_eq!(techno.raw.IsDiscoveredByPlayerMask, 0);
        TechnoClass::Set_Discovered_By_Player(&mut techno.raw, player);
        assert_eq!(techno.raw.IsDiscoveredByPlayer, 1);
        cnc_techno_td_destroy_house(other);
    }
}

#[test]
fn parity_all() {
    type_ctor_fields_and_costs();
    transporter_passengers();
    techno_ctor_defaults_and_queries();
    risk_value_rearm();
    cloak_and_discovery();
}
