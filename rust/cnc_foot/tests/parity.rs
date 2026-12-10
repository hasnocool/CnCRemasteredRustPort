//! Parity pins for the Red Alert `FootClass` unit, read off the shipped
//! `REDALERT/FOOT.CPP` bodies and the closure's recorder answers (the
//! same values the C++ differential harness checks). RA specifics vs
//! the TD unit: `MISSION_NONE` is -1, `Sort_Y` adds via `Coord_Add`,
//! `Mission_Move` early-returns 1 when the nav queue is empty, and
//! `Sell_Back` ends in a literal `delete this`.

use cnc_foot::*;
use std::ptr;

const HOUSE_GOOD: i8 = 9;

unsafe fn fresh() -> *mut FootHandle {
    let f = cnc_foot_create(0, -1, HOUSE_GOOD);
    assert!(!f.is_null());
    cnc_foot_set_is_active(f, 1);
    f
}

unsafe fn rec() -> Record {
    let mut r = std::mem::zeroed::<Record>();
    cnc_foot_record_get(&mut r);
    r
}

#[test]
fn foot_parity_suite() {
    // One thread with a big stack: shipped bodies recurse through the
    // flattened base-class calls.
    let child = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| unsafe { suite() })
        .expect("spawn suite thread");
    child.join().expect("foot parity suite");
}

unsafe fn suite() {
    // --- constructor defaults (FOOT.CPP FootClass ctor) ---
    cnc_foot_record_reset();
    let f = fresh();
    assert_eq!(cnc_foot_get_speed_value(f), 0);
    assert_eq!(cnc_foot_get_group(f), 255);
    assert_eq!(cnc_foot_get_path(f, 0), -1); // FACING_NONE
    assert_eq!(cnc_foot_get_try_try_again(f), 10); // PATH_RETRY
    assert_eq!(cnc_foot_get_mission_value(f), MissionType_MISSION_NONE);
    assert_eq!(cnc_foot_get_path_delay_started(f), 0);
    assert_eq!(cnc_foot_get_path_delay_delay(f), 0);
    cnc_foot_destroy(f);

    // --- Set_Speed masks to a byte (FOOT.CPP:222) ---
    let f = fresh();
    cnc_foot_set_speed(f, 300);
    assert_eq!(cnc_foot_get_speed_value(f), 44);
    cnc_foot_set_speed(f, -1);
    assert_eq!(cnc_foot_get_speed_value(f), 255);
    cnc_foot_destroy(f);

    // --- Sort_Y offsets (FOOT.CPP Sort_Y): Coord_Add per axis ---
    let f = fresh();
    let coord = (100u32 << 16) | 200;
    cnc_foot_set_coord(f, coord);
    assert_eq!(cnc_foot_sort_y(f), 9699528); // +0x00300000
    cnc_foot_set_flag(f, 7, 1); // IsUnloading
    assert_eq!(cnc_foot_sort_y(f), 23331016); // +0x01000000
    cnc_foot_set_flag(f, 7, 0);
    assert_eq!(cnc_foot_sort_y(f), 9699528);
    cnc_foot_destroy(f);

    // --- Likely_Coord prefers HeadToCoord ---
    let f = fresh();
    cnc_foot_set_coord(f, 4242);
    assert_eq!(cnc_foot_likely_coord(f), 4242);
    cnc_foot_set_head_to_coord(f, 777);
    assert_eq!(cnc_foot_likely_coord(f), 777);
    cnc_foot_destroy(f);

    // --- Stop_Driver / Start_Driver ---
    cnc_foot_record_reset();
    let f = fresh();
    assert_eq!(cnc_foot_stop_driver(f), 0);
    cnc_foot_set_head_to_coord(f, 777);
    cnc_foot_set_speed(f, 9);
    cnc_foot_set_flag(f, 6, 1); // IsDriving
    assert_eq!(cnc_foot_stop_driver(f), 1);
    assert_eq!(cnc_foot_get_head_to_coord(f), 0);
    assert_eq!(cnc_foot_get_speed_value(f), 0);
    assert_eq!(cnc_foot_get_flag(f, 6), 0);
    let mut headto = (10u32 << 16) | 20;
    cnc_foot_set_goodie_check_return(1);
    assert_eq!(cnc_foot_start_driver(f, &mut headto), 1);
    assert_eq!(cnc_foot_get_head_to_coord(f), headto);
    assert_eq!(cnc_foot_get_flag(f, 6), 1);
    cnc_foot_set_goodie_check_return(0);
    let mut headto2 = (30u32 << 16) | 40;
    assert_eq!(cnc_foot_start_driver(f, &mut headto2), 0);
    assert_eq!(cnc_foot_get_flag(f, 6), 0);
    let mut zero = 0u32;
    assert_eq!(cnc_foot_start_driver(f, &mut zero), 0);
    cnc_foot_destroy(f);

    // --- Mission_Move RA early-out: empty nav queue -> idle, ret 1 ---
    cnc_foot_record_reset();
    cnc_foot_set_target_legal_return(0);
    let f = fresh();
    cnc_foot_set_mission_value(f, MissionType_MISSION_MOVE);
    assert_eq!(cnc_foot_mission_move(f), 1);
    assert!(rec().TargetLegal_Calls >= 1);
    cnc_foot_destroy(f);
    cnc_foot_set_target_legal_return(0);

    // --- Navigation queue list (FOOT.CPP Queue/Clear_Navigation_List) ---
    // With the recorder answering "legal" for every target, the scan
    // runs off the end of the 10-slot queue and nothing is inserted:
    // 1 (target) + 10 (scan) + 1 (NavCom guard check) calls.
    cnc_foot_record_reset();
    cnc_foot_set_target_legal_return(1);
    let f = fresh();
    cnc_foot_set_nav_queue(f, 0, 77);
    cnc_foot_set_nav_queue(f, 1, 66);
    cnc_foot_queue_navigation_list(f, 88);
    assert_eq!(cnc_foot_get_nav_queue(f, 0), 77);
    assert_eq!(rec().TargetLegal_Calls, 12);
    cnc_foot_clear_navigation_list(f);
    assert_eq!(cnc_foot_get_nav_queue(f, 0), 0);
    assert_eq!(cnc_foot_get_nav_queue(f, 1), 0);
    cnc_foot_destroy(f);
    // With "illegal" answers the target itself is rejected at once.
    cnc_foot_record_reset();
    let f = fresh();
    cnc_foot_queue_navigation_list(f, 88);
    assert_eq!(rec().TargetLegal_Calls, 1);
    assert_eq!(cnc_foot_get_nav_queue(f, 0), 0);
    cnc_foot_destroy(f);

    // --- Adjust_Dest identity without formation move ---
    let f = fresh();
    assert_eq!(cnc_foot_adjust_dest(f, 1234), 1234);
    cnc_foot_destroy(f);

    // --- Is_Allowed_To_Leave_Map / Is_On_Priority_Mission ---
    // RA shipped form (FOOT.CPP:2445): `if (!IsLocked) return false;`
    // then the loaner/team check. Pin the shipped truth table.
    let f = fresh();
    cnc_foot_set_is_locked(f, 0);
    assert_eq!(cnc_foot_is_allowed_to_leave_map(f), 0);
    cnc_foot_set_is_locked(f, 1);
    assert_eq!(cnc_foot_is_allowed_to_leave_map(f), 0); // not a loaner, team invalid
    cnc_foot_set_is_a_loaner(f, 1);
    assert_eq!(cnc_foot_is_allowed_to_leave_map(f), 1);
    cnc_foot_set_mission_value(f, MissionType_MISSION_ENTER);
    assert_eq!(cnc_foot_is_on_priority_mission(f), 1);
    cnc_foot_set_mission_value(f, MissionType_MISSION_MOVE);
    assert_eq!(cnc_foot_is_on_priority_mission(f), 0);
    cnc_foot_destroy(f);

    // --- Is_Recruitable reads MissionControl[Mission] ---
    let house = cnc_foot_house_create();
    let other = cnc_foot_house_create();
    let f = fresh();
    cnc_foot_set_house(f, house as *mut _);
    cnc_foot_set_mission_value(f, MissionType_MISSION_MOVE);
    cnc_foot_set_mission_recruitable(MissionType_MISSION_MOVE as usize, 0);
    assert_eq!(cnc_foot_is_recruitable(f, house as *const _), 0);
    cnc_foot_set_mission_recruitable(MissionType_MISSION_MOVE as usize, 1);
    assert_eq!(cnc_foot_is_recruitable(f, house as *const _), 1);
    assert_eq!(cnc_foot_is_recruitable(f, other as *const _), 0);
    cnc_foot_destroy(f);
    let _ = Box::from_raw(house);
    let _ = Box::from_raw(other);

    // --- Death_Announcement speaks for a human house in glyphx ---
    cnc_foot_record_reset();
    cnc_foot_set_game_to_play(GameEnum_GAME_GLYPHX_MULTIPLAYER);
    let house = cnc_foot_house_create();
    cnc_foot_house_set_is_human(house, 1);
    let f = fresh();
    cnc_foot_set_house(f, house as *mut _);
    cnc_foot_death_announcement(f, ptr::null());
    assert_eq!(rec().Speak_Calls, 1);
    assert_eq!(rec().Speak_LastVox, VoxType_VOX_UNIT_LOST as i32); // not a vessel
    cnc_foot_destroy(f);
    let _ = Box::from_raw(house);
    cnc_foot_set_game_to_play(0);

    // --- Sell_Back: control 0 is a no-op; control 1 refunds, limbos,
    //     and frees the object inside the call (RA `delete this`). ---
    cnc_foot_record_reset();
    let f = fresh();
    cnc_foot_set_head_to_coord(f, 5);
    cnc_foot_sell_back(f, 0);
    assert_eq!(rec().HouseRefund_Calls, 0);
    assert_eq!(cnc_foot_get_head_to_coord(f), 5);
    cnc_foot_destroy(f);

    cnc_foot_record_reset();
    let f = fresh();
    cnc_foot_set_head_to_coord(f, 5);
    cnc_foot_sell_back(f, 1); // frees f
    assert_eq!(rec().HouseRefund_Calls, 1);
    assert_eq!(rec().HouseRefund_LastMoney, 0);
    assert_eq!(rec().TechnoLimbo_Calls, 1);
}
