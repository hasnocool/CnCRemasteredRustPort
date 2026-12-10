// Parity pins read off the shipped TD turret unit (`TIBERIANDAWN/TURRET.CPP`)
// and its closure bodies (`FACING.CPP`, `COORD.CPP` tables). Coordinate
// expectations are the shipped Move_Point table results for the inputs used.

use cnc_turret_td::{
    record_get, record_reset, set_bullet_homing, set_frame, set_record_as_coord_value,
    set_record_drive_can_fire_return, set_record_drive_fire_at_return_null,
    set_record_drive_unlimbo_return, set_unit_type, set_weapon, BulletType_BULLET_FLAME,
    BulletType_BULLET_HE, DirType_DIR_E, DirType_DIR_N, DirType_DIR_S, DirType_DIR_W,
    FireErrorType_FIRE_FACING, FireErrorType_FIRE_MOVING, FireErrorType_FIRE_OK,
    FireErrorType_FIRE_ROTATING, HousesType_HOUSE_BAD, HousesType_HOUSE_GOOD, Turret,
    UnitType_UNIT_APC, UnitType_UNIT_ARTY, UnitType_UNIT_FTANK, UnitType_UNIT_GUNBOAT,
    UnitType_UNIT_HTANK, UnitType_UNIT_LTANK, UnitType_UNIT_MSAM, UnitType_UNIT_MTANK,
    WeaponType_WEAPON_105MM, WeaponType_WEAPON_75MM, XY_Coord_5,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn xy(x: i32, y: i32) -> u32 {
    unsafe { XY_Coord_5(x, y) }
}

/// Register a unit type row and point a fresh turret at it.
fn make(classid: i8, house: i8) -> Turret {
    Turret::new(classid, house)
}

#[test]
fn enums_are_shipped_values() {
    assert_eq!(UnitType_UNIT_MSAM, 12);
    assert_eq!(UnitType_UNIT_GUNBOAT, 15);
    assert_eq!(BulletType_BULLET_FLAME, 8);
    assert_eq!(DirType_DIR_E, 64);
    assert_eq!(DirType_DIR_W, 192);
    assert_eq!(FireErrorType_FIRE_ROTATING, 4);
    assert_eq!(FireErrorType_FIRE_MOVING, 7);
}

#[test]
fn normal_constructor_forwards_and_zeroes_reload() {
    let _s = serial();
    record_reset();
    set_frame(1000);
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        1,
    );
    let t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    let r = record_get();
    assert_eq!(r.DriveCtor_Calls, 1);
    assert_eq!(r.DriveCtor_LastClassId, UnitType_UNIT_MTANK as i32);
    assert_eq!(r.DriveCtor_LastHouse, HousesType_HOUSE_GOOD as i32);
    assert_eq!(t.reload_started(), 1000);
    assert_eq!(t.reload_delay(), 0);
    assert_eq!(t.reload_time(), 0);
    assert_eq!(t.secondary_current(), DirType_DIR_N);
    assert_eq!(t.secondary_desired(), DirType_DIR_N);
    assert_eq!(t.primary_current(), DirType_DIR_N);
}

#[test]
fn default_constructor_zeroes_without_forwarding() {
    let _s = serial();
    record_reset();
    set_frame(1000);
    let t = Turret::new_default();
    let r = record_get();
    assert_eq!(r.DriveCtor_Calls, 0);
    assert_eq!(t.reload_delay(), 0);
    assert_eq!(t.secondary_current(), DirType_DIR_N);
}

#[test]
fn ok_to_move_lock_turret_branches() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        1,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    // Rotating + locked: cannot move.
    t.set_is_rotating(1);
    assert!(!t.ok_to_move(DirType_DIR_E));
    // Not rotating, desired differs: set desired, cannot move.
    t.set_is_rotating(0);
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    assert!(!t.ok_to_move(DirType_DIR_E));
    assert_eq!(t.secondary_desired(), DirType_DIR_E);
    assert_eq!(t.secondary_current(), DirType_DIR_N);
    // Already facing desired: can move.
    assert!(t.ok_to_move(DirType_DIR_N));
}

#[test]
fn ok_to_move_without_lock_always_true() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t.set_is_rotating(1);
    assert!(t.ok_to_move(DirType_DIR_W));
    assert_eq!(t.secondary_desired(), DirType_DIR_N);
}

#[test]
fn ai_radar_rotates_and_marks() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        0,
        0,
        1,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    t.ai();
    let r = record_get();
    assert_eq!(r.DriveAI_Calls, 1);
    assert_eq!(r.Mark_Calls, 1);
    assert_eq!(r.Mark_Last, 2); // MARK_CHANGE
    assert_eq!(t.secondary_current(), 8);
    assert_eq!(t.secondary_desired(), 8);
}

#[test]
fn ai_turret_rotation_adjusts_toward_desired() {
    let _s = serial();
    record_reset();
    // ROT=3 -> rate 4; secondary at N desired E(64): diff 64, adjust +4.
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_E);
    t.ai();
    assert_eq!(t.secondary_current(), 4);
    assert_eq!(t.is_rotating(), 1);
}

#[test]
fn ai_turret_locked_down_faces_body() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t.set_is_turret_locked_down(1);
    t.set_primary_facing(DirType_DIR_E, DirType_DIR_E);
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    t.ai();
    assert_eq!(t.secondary_desired(), DirType_DIR_E);
}

#[test]
fn fire_at_msam_sets_reload_450() {
    let _s = serial();
    record_reset();
    set_frame(2000);
    set_unit_type(
        UnitType_UNIT_MSAM as usize,
        UnitType_UNIT_MSAM,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    set_weapon(0, BulletType_BULLET_HE);
    set_record_drive_fire_at_return_null(0);
    set_record_drive_can_fire_return(0);
    let mut t = make(UnitType_UNIT_MSAM, HousesType_HOUSE_BAD);
    let bullet = t.fire_at(42, 0);
    assert!(!bullet.is_null());
    assert_eq!(t.reload_started(), 2000);
    assert_eq!(t.reload_delay(), 450);
    assert_eq!(t.reload_time(), 450);
    let r = record_get();
    assert_eq!(r.DriveFireAt_Calls, 1);
    assert_eq!(r.DriveFireAt_LastTarget, 42);
}

#[test]
fn fire_at_non_msam_leaves_reload() {
    let _s = serial();
    record_reset();
    set_frame(2000);
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    set_record_drive_fire_at_return_null(0);
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    let bullet = t.fire_at(7, 1);
    assert!(!bullet.is_null());
    assert_eq!(t.reload_delay(), 0);
}

#[test]
fn fire_at_blocked_by_can_fire() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MSAM as usize,
        UnitType_UNIT_MSAM,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    set_record_drive_can_fire_return(1); // FIRE_AMMO
    let mut t = make(UnitType_UNIT_MSAM, HousesType_HOUSE_GOOD);
    let bullet = t.fire_at(7, 0);
    assert!(bullet.is_null());
    assert_eq!(record_get().DriveFireAt_Calls, 0);
    assert_eq!(t.reload_delay(), 0);
}

#[test]
fn can_fire_moving_branch() {
    let _s = serial();
    record_reset();
    // Not turret equipped + legal navcom -> FIRE_MOVING.
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        0,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    assert_eq!(t.can_fire(5, 0), FireErrorType_FIRE_MOVING);
}

#[test]
fn can_fire_rotating_branch_and_homing_bypass() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    set_weapon(0, BulletType_BULLET_HE);
    set_bullet_homing(BulletType_BULLET_HE as usize, 0);
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t.set_is_rotating(1);
    t.set_is_firing(0);
    assert_eq!(t.can_fire(5, 0), FireErrorType_FIRE_ROTATING);
    // Homing bypasses the rotating check; facing aligned (diff 0) -> FIRE_OK via drive.
    set_bullet_homing(BulletType_BULLET_HE as usize, 1);
    t.set_secondary_facing(0, 0);
    t.set_coord(xy(1000, 2000));
    set_record_as_coord_value(xy(1000, 2000));
    assert_eq!(t.can_fire(5, 0), FireErrorType_FIRE_OK);
}

#[test]
fn can_fire_facing_branch() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    set_weapon(0, BulletType_BULLET_HE);
    set_bullet_homing(BulletType_BULLET_HE as usize, 0);
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t.set_coord(xy(1000, 2000));
    set_record_as_coord_value(xy(1000, 2100)); // south
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    assert_eq!(t.can_fire(5, 0), FireErrorType_FIRE_FACING);
}

#[test]
fn can_fire_flame_diff_zeroed_when_primary_aligned() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_FTANK as usize,
        UnitType_UNIT_FTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    set_weapon(0, BulletType_BULLET_FLAME);
    set_bullet_homing(BulletType_BULLET_FLAME as usize, 0);
    let mut t = make(UnitType_UNIT_FTANK, HousesType_HOUSE_GOOD);
    t.set_coord(xy(1000, 2000));
    set_record_as_coord_value(xy(1000, 2100)); // DIR_S
    t.set_primary_facing(DirType_DIR_S, DirType_DIR_S);
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    // Flame + Dir_Facing(dir)==Dir_Facing(primary) -> diff 0 -> FIRE_OK.
    assert_eq!(t.can_fire(5, 0), FireErrorType_FIRE_OK);
}

#[test]
fn fire_data_distances_and_moves() {
    let _s = serial();
    record_reset();
    // HTANK which=0: move N 64, dist 192.
    set_unit_type(
        UnitType_UNIT_HTANK as usize,
        UnitType_UNIT_HTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let t = make(UnitType_UNIT_HTANK, HousesType_HOUSE_GOOD);
    let mut t = t;
    t.set_coord(xy(1000, 2000));
    let d = t.fire_data(0);
    assert_eq!(d.Distance, 192);
    assert_eq!(d.Center, xy(1000, 1937));
    let d1 = t.fire_data(1);
    assert_eq!(d1.Distance, 8);
    // ARTY dist 96 move N 64; FTANK dist 48 no move; LTANK 192/N32; MTANK 192/N48; APC 48/N48.
    for (unit, want_dist) in [
        (UnitType_UNIT_ARTY, 96),
        (UnitType_UNIT_FTANK, 48),
        (UnitType_UNIT_LTANK, 192),
        (UnitType_UNIT_MTANK, 192),
        (UnitType_UNIT_APC, 48),
    ] {
        set_unit_type(unit as usize, unit, 1, 0, 0, 3, 0, 0, 0);
        let mut u = make(unit, HousesType_HOUSE_GOOD);
        u.set_coord(xy(1000, 2000));
        assert_eq!(u.fire_data(0).Distance, want_dist, "unit {}", unit);
    }
    // GUNBOAT: Pixel2Lepton[TurretOffset=12]=0x80 along primary facing E.
    set_unit_type(
        UnitType_UNIT_GUNBOAT as usize,
        UnitType_UNIT_GUNBOAT,
        1,
        0,
        0,
        3,
        12,
        0,
        0,
    );
    let mut g = make(UnitType_UNIT_GUNBOAT, HousesType_HOUSE_GOOD);
    g.set_coord(xy(1000, 2000));
    g.set_primary_facing(DirType_DIR_E, DirType_DIR_E);
    let gd = g.fire_data(0);
    assert_eq!(gd.Distance, 96);
    assert_eq!(gd.Center, xy(1127, 2000));
}

#[test]
fn fire_coord_ftank_second_shot_lateral() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_FTANK as usize,
        UnitType_UNIT_FTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_FTANK, HousesType_HOUSE_GOOD);
    t.set_coord(xy(1000, 2000));
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    t.set_is_second_shot(1);
    assert_eq!(t.fire_coord(0), xy(1031, 1953));
    t.set_is_second_shot(0);
    assert_eq!(t.fire_coord(0), xy(968, 1953));
}

#[test]
fn fire_coord_htank_secondary() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_HTANK as usize,
        UnitType_UNIT_HTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_HTANK, HousesType_HOUSE_GOOD);
    t.set_coord(xy(1000, 2000));
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    t.set_is_second_shot(1);
    assert_eq!(t.fire_coord(1), xy(1063, 1930));
    t.set_is_second_shot(0);
    assert_eq!(t.fire_coord(0), xy(960, 1747));
}

#[test]
fn unlimbo_sets_secondary_only_on_success() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    set_record_drive_unlimbo_return(1);
    assert!(t.unlimbo(12345, DirType_DIR_E));
    assert_eq!(t.secondary_current(), DirType_DIR_E);
    assert_eq!(t.secondary_desired(), DirType_DIR_E);
    set_record_drive_unlimbo_return(0);
    assert!(!t.unlimbo(999, DirType_DIR_W));
    assert_eq!(t.secondary_current(), DirType_DIR_E);
    let r = record_get();
    assert_eq!(r.DriveUnlimbo_Calls, 2);
    assert_eq!(r.DriveUnlimbo_LastCoord, 999);
    assert_eq!(r.DriveUnlimbo_LastDir, DirType_DIR_W as i32);
}

#[test]
fn fire_direction_non_turret_and_turret() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        0,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t.set_primary_facing(DirType_DIR_E, DirType_DIR_E);
    assert_eq!(t.fire_direction(), DirType_DIR_E);
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t2 = make(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    t2.set_secondary_facing(DirType_DIR_W, DirType_DIR_W);
    assert_eq!(t2.fire_direction(), DirType_DIR_W);
}

#[test]
fn fire_direction_msam_adjustment() {
    let _s = serial();
    record_reset();
    set_unit_type(
        UnitType_UNIT_MSAM as usize,
        UnitType_UNIT_MSAM,
        1,
        0,
        0,
        3,
        0,
        0,
        0,
    );
    let mut t = make(UnitType_UNIT_MSAM, HousesType_HOUSE_GOOD);
    // Secondary at DIR_N: diff to E = 64, to W = -64(abs 64); diff=64;
    // adj = Fixed_To_Cardinal(0, 0) = 0 -> returns secondary (N).
    t.set_secondary_facing(DirType_DIR_N, DirType_DIR_N);
    assert_eq!(t.fire_direction(), DirType_DIR_N);
    // Secondary at 32 (NE): diffE=32, diffW=-96 abs96 -> diff=32;
    // diffN = -32 abs32; adj=Fixed_To_Cardinal(32, 32)= (32*32+128)>>8 = 4;
    // diffN<0 -> 32-4=28.
    t.set_secondary_facing(32, 32);
    assert_eq!(t.fire_direction(), 28);
}
