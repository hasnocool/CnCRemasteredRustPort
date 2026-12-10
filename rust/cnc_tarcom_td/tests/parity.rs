// read off the shipped function, not guessed
//
// `TIBERIANDAWN/TARCOM.CPP:74-172` and `TARCOM.H:40-64`. The AI body reads
// `Class->Primary`, tries `Can_Fire(TarCom, 0)` then `Can_Fire(TarCom, 1)`,
// fires through `TurretClass::Fire_At` and only then plays
// `weapon->Sound` at `Coord`. The `FIRE_FACING` branch either turns the body
// and turret together under `IsLockTurret`, or turns only `SecondaryFacing`
// with the shipped `Facing_Dir(Dir_Facing(dir))` quantisation for
// `UNIT_FTANK`. The final block turns an equipped turret, or the body of a
// tracked vehicle / `UNIT_BIKE` that is not driving and whose
// `PrimaryFacing.Difference(dir)` is non-zero. The enumerators are read off
// `DEFINES.H:193,437,655,1008,1806,2118,2162`; the direction conversions off
// `FUNCTION.H:739-740`.
//
// The recorders and the scenario are process-global (the differential harness
// needs that), so every test that runs the AI holds this for its whole body.

use cnc_tarcom_td::{
    config_apply, config_ref, record_ref, record_reset, CNC_TarCom_Config, DirType_DIR_E,
    DirType_DIR_N, DirType_DIR_NE, DirType_DIR_S, DirType_DIR_W, FacingClass,
    FireErrorType_FIRE_AMMO, FireErrorType_FIRE_CLOAKED, FireErrorType_FIRE_FACING,
    FireErrorType_FIRE_OK, FireErrorType_FIRE_RANGE, HousesType_HOUSE_BAD, HousesType_HOUSE_COUNT,
    HousesType_HOUSE_NONE, RTTIType_RTTI_INFANTRY, RTTIType_RTTI_UNIT, SpeedType_SPEED_TRACK,
    SpeedType_SPEED_WHEEL, TarCom, UnitType_UNIT_BIKE, UnitType_UNIT_COUNT, UnitType_UNIT_FTANK,
    UnitType_UNIT_JEEP, UnitType_UNIT_MSAM, UnitType_UNIT_MTANK, UnitType_UNIT_NONE,
    WeaponType_WEAPON_75MM, WeaponType_WEAPON_DRAGON, WeaponType_WEAPON_M60MG,
    WeaponType_WEAPON_NONE, WEAPON_COUNT,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn config() -> CNC_TarCom_Config {
    let mut c = CNC_TarCom_Config {
        WhatAmI: RTTIType_RTTI_UNIT as i32,
        DirectionTarCom: DirType_DIR_E as i32,
        DirectionNavCom: DirType_DIR_W as i32,
        TargetLegalTarCom: 1,
        TargetLegalNavCom: 0,
        FirePrimary: FireErrorType_FIRE_OK as i32,
        FireSecondary: FireErrorType_FIRE_OK as i32,
        FireAtResult: 1,
        UnitType: UnitType_UNIT_MTANK as i32,
        Primary: WeaponType_WEAPON_75MM as i32,
        Secondary: WeaponType_WEAPON_M60MG as i32,
        IsFireAnim: 1,
        IsLockTurret: 0,
        IsTurretEquipped: 1,
        Speed: SpeedType_SPEED_TRACK as i32,
        WeaponSound: [-1; WEAPON_COUNT],
    };
    c.WeaponSound[WeaponType_WEAPON_75MM as usize] = 11;
    c.WeaponSound[WeaponType_WEAPON_M60MG as usize] = 22;
    c
}

fn install(cfg: CNC_TarCom_Config) {
    *config_ref() = cfg;
    config_apply();
}

/// The object state the shipped body reads, in `base_state` order.
fn new_tarcom(cfg: &CNC_TarCom_Config) -> TarCom {
    install(*cfg);
    record_reset();
    let mut value = TarCom::new(cfg.UnitType as i8, HousesType_HOUSE_NONE);
    value.set_is_firing(1);
    value.set_is_rotating(0);
    value.set_is_driving(0);
    value.set_navcom(0);
    value.set_tarcom(0x1111);
    value.set_coord(0x1234_5678);
    value.set_primary_current(DirType_DIR_S);
    value.set_primary_desired(DirType_DIR_S);
    value.set_secondary_current(DirType_DIR_W);
    value.set_secondary_desired(DirType_DIR_W);
    value
}

#[test]
fn the_shipped_enumerators_are_pinned() {
    assert_eq!(UnitType_UNIT_NONE, -1);
    assert_eq!(UnitType_UNIT_MTANK, 1);
    assert_eq!(UnitType_UNIT_FTANK, 4);
    assert_eq!(UnitType_UNIT_MSAM, 12);
    assert_eq!(UnitType_UNIT_BIKE, 17);
    assert_eq!(UnitType_UNIT_COUNT, 22);

    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_COUNT, 10);

    assert_eq!(DirType_DIR_N, 0);
    assert_eq!(DirType_DIR_NE, 32);
    assert_eq!(DirType_DIR_E, 64);
    assert_eq!(DirType_DIR_S, 128);
    assert_eq!(DirType_DIR_W, 192);

    assert_eq!(FireErrorType_FIRE_OK, 0);
    assert_eq!(FireErrorType_FIRE_AMMO, 1);
    assert_eq!(FireErrorType_FIRE_FACING, 2);
    assert_eq!(FireErrorType_FIRE_RANGE, 8);
    assert_eq!(FireErrorType_FIRE_CLOAKED, 9);

    assert_eq!(RTTIType_RTTI_UNIT, 3);
    assert_eq!(WeaponType_WEAPON_NONE, -1);
    assert_eq!(WeaponType_WEAPON_75MM, 9);
    assert_eq!(WeaponType_WEAPON_M60MG, 16);
    assert_eq!(WEAPON_COUNT, 25);
}

#[test]
fn the_direction_helpers_are_the_shipped_bodies() {
    // `FUNCTION.H:739`: ((unsigned char)(facing + 0x10) & 0xFF) >> 5.
    unsafe {
        use cnc_tarcom_td::{Dir_Facing_0, Facing_Dir_1};
        assert_eq!(Dir_Facing_0(0), 0);
        assert_eq!(Dir_Facing_0(31), 1);
        assert_eq!(Dir_Facing_0(32), 1);
        assert_eq!(Dir_Facing_0(64), 2);
        assert_eq!(Dir_Facing_0(83), 3);
        assert_eq!(Dir_Facing_0(255), 0);
        assert_eq!(Facing_Dir_1(0), 0);
        assert_eq!(Facing_Dir_1(2), 64);
        assert_eq!(Facing_Dir_1(3), 96);
        assert_eq!(Facing_Dir_1(7), 224);
    }
}

#[test]
fn the_facing_class_is_the_shipped_set_desired_difference() {
    let mut facing: FacingClass = unsafe { std::mem::zeroed() };
    unsafe {
        assert_eq!(FacingClass::Set_Desired(&raw mut facing, 83), 1);
        assert_eq!(FacingClass::Desired(&raw const facing), 83);
        assert_eq!(FacingClass::Set_Desired(&raw mut facing, 83), 0);
        assert_eq!(FacingClass::Set_Current(&raw mut facing, 200), 1);
        // `(signed char)(facing - CurrentFacing)`.
        assert_eq!(FacingClass::Difference(&raw const facing, 83), -117);
        assert_eq!(FacingClass::Difference(&raw const facing, 200), 0);
    }
}

#[test]
fn the_flattened_layout_is_the_closure_layout() {
    // Pointer, three u32, two u16, FacingClass (two u8), u32, FacingClass.
    assert_eq!(std::mem::size_of::<cnc_tarcom_td::TarComClass>(), 40);
    assert_eq!(std::mem::offset_of!(cnc_tarcom_td::TarComClass, Class), 0);
    assert_eq!(
        std::mem::offset_of!(cnc_tarcom_td::TarComClass, IsFiring),
        8
    );
    assert_eq!(
        std::mem::offset_of!(cnc_tarcom_td::TarComClass, IsRotating),
        12
    );
    assert_eq!(
        std::mem::offset_of!(cnc_tarcom_td::TarComClass, IsDriving),
        16
    );
    assert_eq!(std::mem::offset_of!(cnc_tarcom_td::TarComClass, NavCom), 20);
    assert_eq!(std::mem::offset_of!(cnc_tarcom_td::TarComClass, TarCom), 22);
    assert_eq!(
        std::mem::offset_of!(cnc_tarcom_td::TarComClass, PrimaryFacing),
        24
    );
    assert_eq!(std::mem::offset_of!(cnc_tarcom_td::TarComClass, Coord), 28);
    assert_eq!(
        std::mem::offset_of!(cnc_tarcom_td::TarComClass, SecondaryFacing),
        32
    );
}

#[test]
fn the_normal_constructor_forwards_and_applies_the_descriptor() {
    let _serial = serial();
    let mut cfg = config();
    cfg.UnitType = UnitType_UNIT_MSAM as i32;
    cfg.Primary = WeaponType_WEAPON_DRAGON as i32;
    install(cfg);
    record_reset();

    let value = TarCom::new(UnitType_UNIT_MSAM, HousesType_HOUSE_BAD);

    let record = record_ref();
    assert_eq!(record.BaseConstructCalls, 1);
    assert_eq!(record.BaseConstructClass, UnitType_UNIT_MSAM as i32);
    assert_eq!(record.BaseConstructHouse, HousesType_HOUSE_BAD as i32);

    assert_eq!(value.is_firing(), 0);
    assert_eq!(value.is_rotating(), 0);
    assert_eq!(value.is_driving(), 0);
    assert_eq!(value.navcom(), 0);
    assert_eq!(value.tarcom(), 0);
    assert_eq!(value.primary_current(), 0);
    assert_eq!(value.primary_desired(), 0);
    assert_eq!(value.secondary_current(), 0);
    assert_eq!(value.secondary_desired(), 0);
    assert_eq!(value.class_type(), UnitType_UNIT_MSAM);
    assert_eq!(value.class_primary(), WeaponType_WEAPON_DRAGON);
}

#[test]
fn weapon_none_skips_the_fire_switch() {
    let _serial = serial();
    let mut cfg = config();
    cfg.Primary = WeaponType_WEAPON_NONE as i32;
    let mut value = new_tarcom(&cfg);
    value.set_tarcom(0);

    value.ai();

    let r = record_ref();
    assert_eq!(r.BaseAICalls, 1);
    assert_eq!(r.CanFireCalls, 0);
    assert_eq!(r.FireAtCalls, 0);
    assert_eq!(r.SoundCalls, 0);
    assert_eq!(r.DirectionCalls, 0);
    assert_eq!(r.TargetLegalCalls, 1); // the final Target_Legal(TarCom)
    assert_eq!(r.WhatAmICalls, 0);
    assert_eq!(value.is_firing(), 1);
    assert_eq!(value.primary_desired(), DirType_DIR_S);
    assert_eq!(value.secondary_desired(), DirType_DIR_W);
}

#[test]
fn fire_ok_fires_the_primary_and_plays_its_sound() {
    let _serial = serial();
    let mut cfg = config();
    cfg.WhatAmI = RTTIType_RTTI_INFANTRY as i32;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);

    value.ai();

    let r = record_ref();
    assert_eq!(r.BaseAICalls, 1);
    assert_eq!(r.CanFireCalls, 1);
    assert_eq!(r.CanFireWhich[0], 0);
    assert_eq!(r.CanFireResult[0], FireErrorType_FIRE_OK as i32);
    assert_eq!(r.FireAtCalls, 1);
    assert_eq!(r.FireAtWhich[0], 0);
    assert_eq!(r.FireAtTarget[0], 0x1111);
    assert_eq!(r.FireAtResult[0], 1);
    assert_eq!(r.SoundCalls, 1);
    assert_eq!(r.SoundVoc[0], 11);
    assert_eq!(r.SoundCoord[0], 0x1234_5678);
    assert_eq!(r.WhatAmICalls, 1);
    assert_eq!(r.WhatAmIResult, RTTIType_RTTI_INFANTRY as i32);
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(r.DirectionTarget[0], 0x1111);
    assert_eq!(r.DirectionResult[0], 83);
    assert_eq!(r.TargetLegalCalls, 1);

    // What_Am_I is not RTTI_UNIT: the shipped body clears IsFiring.
    assert_eq!(value.is_firing(), 0);
    assert_eq!(value.primary_desired(), DirType_DIR_S);
    assert_eq!(value.secondary_desired(), 83); // the final block
}

#[test]
fn a_fire_ok_secondary_fires_with_its_own_sound() {
    let _serial = serial();
    let mut cfg = config();
    cfg.FirePrimary = FireErrorType_FIRE_RANGE as i32;
    cfg.FireSecondary = FireErrorType_FIRE_OK as i32;
    let mut value = new_tarcom(&cfg);

    value.ai();

    let r = record_ref();
    assert_eq!(r.CanFireCalls, 2);
    assert_eq!(r.CanFireWhich[0], 0);
    assert_eq!(r.CanFireResult[0], FireErrorType_FIRE_RANGE as i32);
    assert_eq!(r.CanFireWhich[1], 1);
    assert_eq!(r.CanFireResult[1], FireErrorType_FIRE_OK as i32);
    assert_eq!(r.FireAtCalls, 1);
    assert_eq!(r.FireAtWhich[0], 1);
    assert_eq!(r.SoundCalls, 1);
    assert_eq!(r.SoundVoc[0], 22);
    assert_eq!(value.is_firing(), 1); // RTTI_UNIT and IsFireAnim are true
    assert_eq!(value.secondary_desired(), DirType_DIR_E);
}

#[test]
fn fire_facing_lock_turns_body_and_turret_together() {
    let _serial = serial();
    let mut cfg = config();
    cfg.FirePrimary = FireErrorType_FIRE_FACING as i32;
    cfg.FireSecondary = FireErrorType_FIRE_RANGE as i32;
    cfg.IsLockTurret = 1;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);
    value.set_tarcom(0);

    value.ai();

    let r = record_ref();
    assert_eq!(r.CanFireCalls, 2);
    assert_eq!(r.FireAtCalls, 0);
    assert_eq!(r.SoundCalls, 0);
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(r.DirectionTarget[0], 0);
    assert_eq!(r.DirectionResult[0], 83);
    assert_eq!(r.TargetLegalCalls, 2); // NavCom, then the final TarCom
    assert_eq!(r.DoUncloakCalls, 0);
    assert_eq!(value.primary_desired(), 83);
    assert_eq!(value.secondary_desired(), 83);
    assert_eq!(value.is_firing(), 1);
}

#[test]
fn fire_facing_units_quantise_the_turret_for_the_flame_tank() {
    let _serial = serial();
    let mut cfg = config();
    cfg.FirePrimary = FireErrorType_FIRE_FACING as i32;
    cfg.FireSecondary = FireErrorType_FIRE_RANGE as i32;
    cfg.UnitType = UnitType_UNIT_FTANK as i32;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);
    value.set_tarcom(0);

    value.ai();

    let r = record_ref();
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(r.DirectionResult[0], 83);
    assert_eq!(value.primary_desired(), DirType_DIR_S); // body is not turned
    assert_eq!(value.secondary_desired(), 96); // Facing_Dir(Dir_Facing(83))
    assert_eq!(r.TargetLegalCalls, 1);
}

#[test]
fn fire_cloaked_clears_firing_and_uncloaks() {
    let _serial = serial();
    let mut cfg = config();
    cfg.FirePrimary = FireErrorType_FIRE_CLOAKED as i32;
    cfg.FireSecondary = FireErrorType_FIRE_RANGE as i32;
    let mut value = new_tarcom(&cfg);
    value.set_tarcom(0);

    value.ai();

    let r = record_ref();
    assert_eq!(r.CanFireCalls, 2);
    assert_eq!(r.FireAtCalls, 0);
    assert_eq!(r.DoUncloakCalls, 1);
    assert_eq!(r.TargetLegalCalls, 1);
    assert_eq!(value.is_firing(), 0);
    assert_eq!(value.secondary_desired(), DirType_DIR_W);
}

#[test]
fn a_tracked_flame_tank_turns_its_body_through_the_quantiser() {
    let _serial = serial();
    let mut cfg = config();
    cfg.Primary = WeaponType_WEAPON_NONE as i32;
    cfg.IsTurretEquipped = 0;
    cfg.UnitType = UnitType_UNIT_FTANK as i32;
    cfg.Speed = SpeedType_SPEED_TRACK as i32;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);

    value.ai();

    let r = record_ref();
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(r.DirectionTarget[0], 0x1111);
    assert_eq!(r.DirectionResult[0], 83);
    assert_eq!(r.TargetLegalCalls, 2); // TarCom, then NavCom
    assert_eq!(value.primary_desired(), 96);
    assert_eq!(value.secondary_desired(), DirType_DIR_W);
}

#[test]
fn a_bike_turns_even_on_wheels() {
    let _serial = serial();
    let mut cfg = config();
    cfg.Primary = WeaponType_WEAPON_NONE as i32;
    cfg.IsTurretEquipped = 0;
    cfg.UnitType = UnitType_UNIT_BIKE as i32;
    cfg.Speed = SpeedType_SPEED_WHEEL as i32;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);

    value.ai();

    let r = record_ref();
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(r.TargetLegalCalls, 2);
    assert_eq!(value.primary_desired(), 83);
}

#[test]
fn a_wheeled_jeep_does_not_consult_navcom() {
    let _serial = serial();
    let mut cfg = config();
    cfg.Primary = WeaponType_WEAPON_NONE as i32;
    cfg.IsTurretEquipped = 0;
    cfg.UnitType = UnitType_UNIT_JEEP as i32;
    cfg.Speed = SpeedType_SPEED_WHEEL as i32;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);

    value.ai();

    let r = record_ref();
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(r.TargetLegalCalls, 1); // only the final TarCom
    assert_eq!(value.primary_desired(), DirType_DIR_S);
}

#[test]
fn a_zero_facing_difference_does_not_turn() {
    let _serial = serial();
    let mut cfg = config();
    cfg.Primary = WeaponType_WEAPON_NONE as i32;
    cfg.IsTurretEquipped = 0;
    cfg.Speed = SpeedType_SPEED_TRACK as i32;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);
    value.set_primary_current(83);
    value.set_primary_desired(83);

    value.ai();

    let r = record_ref();
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(r.TargetLegalCalls, 2);
    assert_eq!(value.primary_desired(), 83);
}

#[test]
fn the_equipped_turret_follows_the_target() {
    let _serial = serial();
    let mut cfg = config();
    cfg.Primary = WeaponType_WEAPON_NONE as i32;
    cfg.IsTurretEquipped = 1;
    cfg.DirectionTarCom = 83;
    let mut value = new_tarcom(&cfg);

    value.ai();

    let r = record_ref();
    assert_eq!(r.TargetLegalCalls, 1);
    assert_eq!(r.DirectionCalls, 1);
    assert_eq!(value.primary_desired(), DirType_DIR_S);
    assert_eq!(value.secondary_desired(), 83);
}

/// Keep the unused import warning honest: these are the shipped `FireErrorType`
/// enumerators the unit's switch deliberately leaves unhandled.
#[test]
fn unhandled_fire_errors_do_nothing() {
    let _serial = serial();
    let mut cfg = config();
    cfg.FirePrimary = FireErrorType_FIRE_AMMO as i32;
    cfg.FireSecondary = FireErrorType_FIRE_RANGE as i32;
    let mut value = new_tarcom(&cfg);
    value.set_tarcom(0);

    value.ai();

    let r = record_ref();
    assert_eq!(r.CanFireCalls, 2);
    assert_eq!(r.FireAtCalls, 0);
    assert_eq!(r.SoundCalls, 0);
    assert_eq!(r.DoUncloakCalls, 0);
    assert_eq!(r.TargetLegalCalls, 1);
    assert_eq!(value.is_firing(), 1);
    assert_eq!(value.primary_desired(), DirType_DIR_S);
    assert_eq!(value.secondary_desired(), DirType_DIR_W);
}
