//! Parity pins for the Red Alert `DriveClass` unit, read off the shipped
//! `REDALERT/DRIVE.CPP` bodies and the closure's recorder answers (the
//! same values the C++ differential harness checks). RA specifics vs
//! the TD unit: ctor is `(RTTIType, int, HousesType)` with
//! `TrackNumber = -1`, there are no `Class`/`SimLepton`/`Tiberium`
//! fields, `Ok_To_Move` always returns true, and the three-point turn
//! block is `#ifdef TOFIX` dead code (Do_Turn only sets desired).

use cnc_drive::*;

const HOUSE_GOOD: i8 = 9;

unsafe fn fresh() -> *mut DriveHandle {
    let d = cnc_drive_create(0, -1, HOUSE_GOOD);
    assert!(!d.is_null());
    cnc_drive_set_is_active(d, 1);
    d
}

#[test]
fn drive_parity_suite() {
    let child = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| unsafe { suite() })
        .expect("spawn suite thread");
    child.join().expect("drive parity suite");
}

unsafe fn suite() {
    // --- constructor defaults (DRIVE.CPP DriveClass ctor) ---
    cnc_drive_record_reset();
    let d = fresh();
    assert_eq!(cnc_drive_get_track_number(d), -1);
    assert_eq!(cnc_drive_get_track_index(d), 0);
    assert_eq!(cnc_drive_get_speed_accum(d), 0);
    assert_eq!(cnc_drive_get_group(d), 255);
    assert_eq!(cnc_drive_get_try_try_again(d), 10); // PATH_RETRY
    assert_eq!(cnc_drive_get_mission_value(d), MissionType_MISSION_NONE);
    assert_eq!(cnc_drive_get_is_second_shot(d), 0);
    assert_eq!(cnc_drive_get_speed_value(d), 0);
    assert_eq!(cnc_drive_get_strength(d), 0);
    cnc_drive_destroy(d);

    // --- Do_Turn (RA shipped: Set_Desired only) ---
    cnc_drive_record_reset();
    let d = fresh();
    cnc_drive_set_primary_facing(d, DirType_DIR_N, DirType_DIR_N);
    cnc_drive_do_turn(d, DirType_DIR_N);
    assert_eq!(cnc_drive_get_primary_desired(d), DirType_DIR_N);
    cnc_drive_do_turn(d, DirType_DIR_E);
    assert_eq!(cnc_drive_get_primary_desired(d), DirType_DIR_E);
    assert_eq!(cnc_drive_get_primary_current(d), DirType_DIR_N);
    assert_eq!(cnc_drive_get_track_number(d), -1);
    cnc_drive_destroy(d);

    // --- Force_Track: sets track/index, starts driver on coord ---
    cnc_drive_record_reset();
    let d = fresh();
    cnc_drive_force_track(d, 5, (10u32 << 16) | 20);
    assert_eq!(cnc_drive_get_track_number(d), 5);
    assert_eq!(cnc_drive_get_track_index(d), 0);
    assert_eq!(cnc_drive_get_head_to_coord(d), (10u32 << 16) | 20);
    assert_eq!(cnc_drive_get_flag(d, 6), 1); // IsDriving
    cnc_drive_destroy(d);

    // --- Ok_To_Move always true (DRIVE.CPP:1692) ---
    let d = fresh();
    assert_eq!(cnc_drive_ok_to_move(d, DirType_DIR_E), 1);
    assert_eq!(cnc_drive_ok_to_move(d, DirType_DIR_N), 1);
    cnc_drive_destroy(d);

    // --- While_Moving early-out clears SpeedAccum; Start_Of_Move
    //     early-out clears turret lockdown; AI idle is a no-op here ---
    cnc_drive_record_reset();
    let d = fresh();
    cnc_drive_set_speed_accum(d, 77);
    assert_eq!(cnc_drive_while_moving(d), 0);
    assert_eq!(cnc_drive_get_speed_accum(d), 0);
    cnc_drive_set_drive_flag(d, 2, 1); // IsTurretLockedDown
    assert_eq!(cnc_drive_start_of_move(d), 0);
    assert_eq!(cnc_drive_get_drive_flag(d, 2), 0);
    assert_eq!(rec_record().TargetLegal_Calls, 1); // DRIVE.CPP:905 Start_Of_Move
    cnc_drive_ai(d);
    assert_eq!(rec_record().TargetLegal_Calls, 2); // DRIVE.CPP:1362 AI idle (1361 short-circuits: Mission != GUARD)
    assert_eq!(cnc_drive_get_track_number(d), -1);
    cnc_drive_destroy(d);

    // --- Assign_Destination stores NavCom ---
    let d = fresh();
    cnc_drive_assign_destination(d, 99);
    assert_eq!(cnc_drive_get_navcom(d), 99);
    cnc_drive_destroy(d);

    // --- Smooth_Turn plain (track 0): dir unchanged ---
    cnc_drive_record_reset();
    let d = fresh();
    cnc_drive_set_head_to_coord(d, (1000u32 << 16) | 2000);
    cnc_drive_set_track_number(d, 0);
    let mut dir_out: u8 = DirType_DIR_E;
    let ret = cnc_drive_smooth_turn(d, (5u32 << 16) | 7, &mut dir_out);
    assert_eq!(dir_out, DirType_DIR_E);
    // XY_Coord(1000+5, 2000+7): TrackControl[0] has no transform flags.
    assert_eq!(ret, (1005u32 << 16) | 2007);
    cnc_drive_destroy(d);

    // --- Mark_Track marks the vehicle flag on the cell ---
    cnc_drive_record_reset();
    let d = fresh();
    cnc_drive_set_coord(d, (100u32 << 16) | 200);
    cnc_drive_mark_track(d, (10u32 << 16) | 20, MarkType_MARK_DOWN);
    // Coord_Cell (INLINE.H): ((coord>>8)&0xFF) | ((coord>>26)&0x3F).
    let head = (10u32 << 16) | 20;
    let cell = ((head >> 8) & 0xFF) | ((head >> 26) & 0x3F);
    assert_eq!(cnc_drive_map_cell_vehicle(cell as i16), 1);
    cnc_drive_destroy(d);
}
