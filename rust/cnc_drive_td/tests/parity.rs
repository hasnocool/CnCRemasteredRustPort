// Parity pins read off the shipped TD drive unit (`TIBERIANDAWN/DRIVE.CPP`)
// and its closure (`DRIVE.H` track tables, `UNIT.H` STEP_COUNT=28,
// TIBERIUM_STEP=25). Expectations are the shipped bodies' literal outcomes
// under the `drivestub.cpp` recorder answers; the C++ differential harness
// (`cpp/harness/drive_td_diff.cpp`) pins the same values side by side.

use cnc_drive_td::{
    rec_player_ptr, rec_record, rec_reset, rec_set_frame, rec_set_game_active, rec_set_player_ptr,
    rec_set_special, set_record_goodie_check_return, set_record_target_legal_return, set_unit_type,
    Coord_Cell_60, DirType_DIR_E, DirType_DIR_N, Drive, HouseClass, HousesType_HOUSE_GOOD,
    MissionType_MISSION_NONE, MoveType_MOVE_OK, SpeedType_SPEED_FLOAT, SpeedType_SPEED_HARVESTER,
    SpeedType_SPEED_TRACK, SpeedType_SPEED_WHEEL, UnitType_UNIT_HARVESTER, UnitType_UNIT_MTANK,
    XY_Coord_138,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn drive_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

fn xy(x: i32, y: i32) -> u32 {
    unsafe { XY_Coord_138(x, y) }
}

fn house(cur_units: u32) -> *mut HouseClass {
    let h: Box<HouseClass> = Box::new(unsafe { std::mem::zeroed() });
    let p = Box::into_raw(h);
    unsafe { (*p).CurUnits = cur_units };
    p
}

fn reset_all() {
    rec_reset();
    rec_set_frame(1000);
    rec_set_game_active(false);
    set_record_target_legal_return(0);
    set_record_goodie_check_return(1);
    rec_set_special(0, 0, 0);
    cnc_drive_td::rec_set_scenario(0);
    cnc_drive_td::rec_set_game_to_play(0);
}

fn setup_player(cur: u32) -> *mut HouseClass {
    let h = house(cur);
    rec_set_player_ptr(h);
    h
}

fn set_mtank() {
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        0,
        0,
        0,
        SpeedType_SPEED_TRACK,
        300,
        3,
        0,
        0,
        40,
    );
}

fn suite_body() {
    t_enums();
    t_normal_constructor();
    t_default_constructor();
    t_destructor();
    t_do_turn_plain();
    t_do_turn_three_point();
    t_force_track();
    t_tiberium_load_and_offload();
    t_smooth_turn();
    t_while_moving_not_driving();
    t_start_of_move_blocked();
    t_ai_idle();
    t_approach_forwards();
    t_assign_destination();
    t_overrun_non_crusher();
    t_per_cell_and_mark_track();
    t_exit_map_non_hover();
    t_ok_to_move_and_class_of();
}

fn t_enums() {
    let _s = serial();
    assert_eq!(SpeedType_SPEED_WHEEL, 3);
    assert_eq!(SpeedType_SPEED_FLOAT, 6);
    assert_eq!(SpeedType_SPEED_HARVESTER, 2);
    assert_eq!(UnitType_UNIT_HARVESTER, 10);
    assert_eq!(MoveType_MOVE_OK, 0);
    assert_eq!(MissionType_MISSION_NONE, -1);
}

fn t_normal_constructor() {
    let _s = serial();
    reset_all();
    let h = setup_player(5);
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        1,
        0,
        0,
        SpeedType_SPEED_TRACK,
        300,
        3,
        0,
        0,
        40,
    );
    let d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { (*h).CurUnits }, 6);
    assert!(d.class_nonnull());
    // IsTwoShooter set: IsSecondShot cleared by the shipped ctor.
    assert_eq!(d.is_second_shot(), 0);
    assert_eq!(d.track_number(), -1);
    assert_eq!(d.track_index(), 0);
    assert_eq!(d.speed_accum(), 0);
    assert_eq!(d.tiberium(), 0);
    assert_eq!(d.strength(), 300);
    assert_eq!(d.group(), 0xFF);
    assert_eq!(d.try_try_again(), 10);
    assert_eq!(d.to_unit_type(), UnitType_UNIT_MTANK);
    assert!(!d.class_of().is_null());
}

fn t_default_constructor() {
    let _s = serial();
    reset_all();
    let h = setup_player(5);
    let d = Drive::new_default();
    assert!(!d.class_nonnull());
    assert_eq!(d.sim_lepton_x(), 0);
    assert_eq!(d.sim_lepton_y(), 0);
    assert_eq!(d.group(), 0xFF);
    assert_eq!(d.try_try_again(), 10);
    assert_eq!(unsafe { (*h).CurUnits }, 5);
}

fn t_destructor() {
    let _s = serial();
    reset_all();
    let h = setup_player(5);
    set_mtank();
    rec_set_game_active(true);
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { (*h).CurUnits }, 6);
    d.destroy();
    assert_eq!(unsafe { (*h).CurUnits }, 5);
}

fn t_do_turn_plain() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.set_primary_facing(DirType_DIR_N, DirType_DIR_N);
    d.do_turn(DirType_DIR_N);
    assert_eq!(d.primary_desired(), DirType_DIR_N);
    d.do_turn(DirType_DIR_E);
    assert_eq!(d.primary_desired(), DirType_DIR_E);
    assert_eq!(d.primary_current(), DirType_DIR_N);
    assert_eq!(d.track_number(), -1);
}

fn t_do_turn_three_point() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        0,
        0,
        0,
        SpeedType_SPEED_WHEEL,
        300,
        3,
        0,
        0,
        40,
    );
    rec_set_special(0, 0, 1);
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.set_primary_facing(DirType_DIR_N, DirType_DIR_N);
    d.set_coord(xy(100, 200));
    d.do_turn(DirType_DIR_E);
    assert_eq!(d.track_number(), 2);
    assert_eq!(d.drive_flag(3), 1);
    assert_eq!(d.speed_value(), 255);
    assert_eq!(d.flag(6), 1);
    assert_eq!(d.head_to_coord(), xy(100, 200));
    assert_eq!(d.path(0), -1);
    let r = rec_record();
    assert_eq!(r.GoodieCheck_Calls, 1);
    assert_eq!(r.GoodieCheck_LastObjNonNull, 1);
    assert_eq!(r.GoodieCheck_LastSteel, 0);
}

fn t_force_track() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.force_track(5, xy(10, 20));
    assert_eq!(d.track_number(), 5);
    assert_eq!(d.track_index(), 0);
    assert_eq!(d.head_to_coord(), xy(10, 20));
    assert_eq!(d.flag(6), 1);
}

fn t_tiberium_load_and_offload() {
    let _s = serial();
    reset_all();
    let h = setup_player(0);
    set_mtank();
    set_unit_type(
        UnitType_UNIT_HARVESTER as usize,
        UnitType_UNIT_HARVESTER,
        0,
        0,
        0,
        SpeedType_SPEED_HARVESTER,
        300,
        3,
        0,
        0,
        40,
    );
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    assert_eq!(d.tiberium_load(), 0);
    assert!(d.ok_to_move(DirType_DIR_E));
    d.set_tiberium(3);
    unsafe {
        (*h).IsHuman = 1;
    }
    // FULL_LOAD_CREDITS / STEP_COUNT = 700 / 28 = 25.
    assert_eq!(d.offload_tiberium_bail(), 25);
    assert_eq!(d.tiberium(), 2);
    assert_eq!(d.offload_tiberium_bail(), 25);
    assert_eq!(d.tiberium(), 1);

    let mut hv = Drive::new(UnitType_UNIT_HARVESTER, HousesType_HOUSE_GOOD);
    hv.set_tiberium(14);
    // Cardinal_To_Fixed(28, 14) = (14 << 8) / 28 = 128 (stub plain body).
    assert_eq!(hv.tiberium_load(), 128);
}

fn t_smooth_turn() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.set_head_to_coord(xy(1000, 2000));
    d.set_track_number(0);
    let mut dir = DirType_DIR_E;
    // TrackControl[0].Flag == F_ (0): pure offset add over Head_To_Coord.
    let got = d.smooth_turn(xy(5, 7), &mut dir);
    assert_eq!(got, xy(1000 + 5, 2000 + 7));
    assert_eq!(dir, DirType_DIR_E);
    // TrackControl[8] is F_T|F_X|F_Y|F_D: swap, then negate both axes.
    d.set_track_number(8);
    let mut dir2 = DirType_DIR_E;
    let got2 = d.smooth_turn(xy(5, 7), &mut dir2);
    assert_eq!(got2, xy(1000 - 7, 2000 - 5));
    assert_eq!(dir2, 0);
}

fn t_while_moving_not_driving() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.set_speed_accum(77);
    assert!(!d.while_moving());
    assert_eq!(d.speed_accum(), 0);
}

fn t_start_of_move_blocked() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.set_drive_flag(2, 1);
    assert!(!d.start_of_move());
    assert_eq!(d.drive_flag(2), 0);
}

fn t_ai_idle() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_unit_type(
        UnitType_UNIT_MTANK as usize,
        UnitType_UNIT_MTANK,
        0,
        0,
        0,
        SpeedType_SPEED_FLOAT,
        300,
        3,
        0,
        0,
        40,
    );
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.ai();
    assert_eq!(d.track_number(), -1);
    let r = rec_record();
    assert_eq!(r.TargetLegal_Calls, 1);
    assert_eq!(r.TargetLegal_Last, 0);
}

fn t_approach_forwards() {
    let _s = serial();
    reset_all();
    let h = setup_player(0);
    set_mtank();
    unsafe {
        (*h).IsHuman = 1;
    }
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.approach_target();
    let r = rec_record();
    assert_eq!(r.FootApproach_Calls, 1);
}

fn t_assign_destination() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.set_flag(6, 1);
    d.set_path(0, 2);
    d.assign_destination(99);
    assert_eq!(d.navcom(), 99);
    assert_eq!(d.path(0), -1);
    d.assign_destination(99);
    assert_eq!(d.navcom(), 99);
}

fn t_overrun_non_crusher() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.overrun_square(100, true);
    d.overrun_square(100, false);
    let r = rec_record();
    assert_eq!(r.Incoming_Calls, 0);
    assert_eq!(r.OverlayCreate_Calls, 0);
    assert_eq!(r.RecordKill_Calls, 0);
}

fn t_per_cell_and_mark_track() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.set_coord(xy(100, 200));
    d.per_cell_process(false);
    let r = rec_record();
    assert_eq!(r.GetTrigger_Calls, 1);
    assert_eq!(r.GoodieCheck_Calls, 1);
    assert_eq!(r.GoodieCheck_LastSteel, 1);
    d.mark_track(0, 1);
    let cell = unsafe { Coord_Cell_60(xy(10, 20)) };
    d.mark_track(xy(10, 20), 1);
    assert_eq!(
        unsafe { cnc_drive_td::cnc_drive_td_map_cell_vehicle(cell) },
        1
    );
    d.mark_track(xy(10, 20), 0);
    assert_eq!(
        unsafe { cnc_drive_td::cnc_drive_td_map_cell_vehicle(cell) },
        0
    );
}

fn t_exit_map_non_hover() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let mut d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    d.exit_map();
    assert_eq!(d.drive_flag(1), 0);
    assert_eq!(d.navcom(), 0);
}

fn t_ok_to_move_and_class_of() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_mtank();
    let d = Drive::new(UnitType_UNIT_MTANK, HousesType_HOUSE_GOOD);
    assert!(d.ok_to_move(DirType_DIR_N));
    assert!(d.ok_to_move(0));
    assert!(!d.class_of().is_null());
    assert_eq!(d.to_unit_type(), UnitType_UNIT_MTANK);
    assert!(!rec_player_ptr().is_null());
}
