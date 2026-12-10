// Parity pins read off the shipped TD foot unit (`TIBERIANDAWN/FOOT.CPP`)
// and its closure (`FOOT.H`, `FTIMER.H` TICKS_PER_SECOND=15, stub helpers).
// Expectations are the shipped bodies' literal outcomes under the
// `footstub.cpp` recorder answers; the C++ differential harness
// (`cpp/harness/foot_td_diff.cpp`) pins the same values side by side.

use cnc_foot_td::{
    rec_game_active, rec_player_ptr, rec_record, rec_reset, rec_set_frame, rec_set_game_active,
    rec_set_game_to_play, rec_set_mplayer_bases, rec_set_mplayer_blitz,
    rec_set_options_death_announce, rec_set_player_ptr, rec_set_special_flag,
    set_record_goodie_check_return, set_record_irandom_return, set_record_target_legal_return,
    set_record_techno_can_demolish_return, set_record_techno_limbo_return, Coord_Cell_37,
    FacingType_FACING_E, FacingType_FACING_NONE, Foot, HouseClass, HousesType_HOUSE_GOOD,
    MissionType_MISSION_GUARD, MissionType_MISSION_HUNT, MissionType_MISSION_NONE,
    MissionType_MISSION_SLEEP, MoveType_MOVE_OK, RadioMessageType_RADIO_NEED_TO_MOVE,
    RadioMessageType_RADIO_ROGER, ResultType_RESULT_NONE, XY_Coord_131,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn foot_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

fn suite_body() {
    t_enums_are_shipped_values();
    t_normal_constructor_increments_house_units();
    t_default_constructor_skips_increment_without_house();
    t_destructor_decrements_only_while_game_active();
    t_set_speed_masks_to_a_byte();
    t_sort_y_offsets_by_shipped_constants();
    t_likely_coord_prefers_head_to_coord();
    t_stop_and_start_driver();
    t_mission_delays_are_shipped_constants();
    t_mission_guard_uses_irandom();
    t_mission_timed_hunt_waits_when_not_blitzing();
    t_mission_guard_area_retargets_archive();
    t_mission_enter_aborts_to_idle_without_contact();
    t_assign_mission_clears_path_and_sets_mission();
    t_override_and_restore_mission();
    t_detach_clears_matching_targets();
    t_detach_keeps_archive_under_special_flag();
    t_detach_all_removes_from_team();
    t_limbo_removes_from_team_and_forwards();
    t_sell_back_refunds_and_stuns();
    t_can_demolish_forwards_to_techno_recorder();
    t_can_enter_cell_and_offload_are_trivial();
    t_rescue_mission_rejects_illegal_and_same_target();
    t_death_announcement_speaks_for_enemy_house();
    t_per_cell_process_checks_goodies();
    t_receive_message_need_to_move_reports_navcom();
    t_unlimbo_places_and_clears_path();
    t_take_damage_returns_none_from_stub_techno();
    t_mark_and_basic_path_fail_under_stub_answers();
    t_stun_clears_navigation();
    t_player_ptr_fixture_round_trip();
}

fn xy(x: i32, y: i32) -> u32 {
    unsafe { XY_Coord_131(x, y) }
}

/// A leaked zeroed house fixture (the `PlayerPtr` stand-in).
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
    rec_set_special_flag(false);
    rec_set_mplayer_blitz(0);
    rec_set_mplayer_bases(0);
    set_record_target_legal_return(0);
    set_record_goodie_check_return(1);
    set_record_irandom_return(0);
    set_record_techno_limbo_return(1);
    set_record_techno_can_demolish_return(1);
    rec_set_game_to_play(0);
}

/// Point `PlayerPtr` at a fresh house with `cur` units; returns it.
fn setup_player(cur: u32) -> *mut HouseClass {
    let h = house(cur);
    rec_set_player_ptr(h);
    h
}

fn t_enums_are_shipped_values() {
    assert_eq!(MissionType_MISSION_NONE, -1);
    assert_eq!(MissionType_MISSION_SLEEP, 0);
    assert_eq!(MissionType_MISSION_GUARD, 4);
    assert_eq!(MissionType_MISSION_HUNT, 13);
    assert_eq!(RadioMessageType_RADIO_ROGER, 1);
    assert_eq!(FacingType_FACING_NONE, -1);
    assert_eq!(MoveType_MOVE_OK, 0);
    assert_eq!(ResultType_RESULT_NONE, 0);
    // `CONQUER_PATH_MAX` is 9 in the shipped `DEFINES.H`.
    let mut f = Foot::new_default();
    f.set_path(0, FacingType_FACING_E);
    assert_eq!(f.path(0), FacingType_FACING_E);
}

fn t_normal_constructor_increments_house_units() {
    let _s = serial();
    reset_all();
    let h = setup_player(5);
    let f = Foot::new(HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { (*h).CurUnits }, 6);
    assert_eq!(f.speed(), 0);
    assert_eq!(f.navcom(), 0);
    assert_eq!(f.suspended_navcom(), 0);
    assert_eq!(f.group(), 0xFF);
    assert_eq!(f.try_try_again(), 10); // PATH_RETRY
    assert_eq!(f.path(0), FacingType_FACING_NONE);
    assert_eq!(f.path_delay_started(), 1000);
    assert_eq!(f.path_delay_delay(), 0);
    assert_eq!(f.head_to_coord(), 0);
    assert!(!f.team_nonnull());
    assert!(!f.member_nonnull());
    assert!(f.house_nonnull());
}

fn t_default_constructor_skips_increment_without_house() {
    let _s = serial();
    reset_all();
    let h = setup_player(5);
    let f = Foot::new_default();
    assert_eq!(unsafe { (*h).CurUnits }, 5);
    assert!(!f.house_nonnull());
    assert_eq!(f.group(), 0xFF);
    assert_eq!(f.try_try_again(), 10);
    assert_eq!(f.speed(), 0);
}

fn t_destructor_decrements_only_while_game_active() {
    let _s = serial();
    reset_all();
    let h = setup_player(5);
    rec_set_game_active(true);
    assert!(rec_game_active());
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    assert_eq!(unsafe { (*h).CurUnits }, 6);
    f.destroy();
    assert_eq!(unsafe { (*h).CurUnits }, 5);

    reset_all();
    let h2 = setup_player(5);
    let mut f2 = Foot::new(HousesType_HOUSE_GOOD);
    f2.destroy();
    assert_eq!(unsafe { (*h2).CurUnits }, 6);
}

fn t_set_speed_masks_to_a_byte() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_speed_method(300);
    assert_eq!(f.speed(), 44);
    f.set_speed_method(-1);
    assert_eq!(f.speed(), 255);
    f.set_speed_method(0);
    assert_eq!(f.speed(), 0);
}

fn t_sort_y_offsets_by_shipped_constants() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_coord(xy(100, 200));
    // Not unloading, no radio contact: `Coord_Add(Coord, 0x00300000)`.
    assert_eq!(f.sort_y(), xy(100, 200) + 0x0030_0000);
    f.set_flag(7, 1); // IsUnloading
    assert_eq!(f.sort_y(), xy(100, 200) + 0x0100_0000);
}

fn t_likely_coord_prefers_head_to_coord() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_coord(xy(100, 200));
    assert_eq!(f.likely_coord(), xy(100, 200));
    f.set_head_to_coord(0x1234_5678);
    assert_eq!(f.likely_coord(), 0x1234_5678);
    assert_eq!(f.head_to_coord_method(), 0x1234_5678);
}

fn t_stop_and_start_driver() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    assert!(!f.stop_driver());
    f.set_head_to_coord(777);
    f.set_speed_method(9);
    f.set_flag(6, 1); // IsDriving
    assert!(f.stop_driver());
    assert_eq!(f.head_to_coord(), 0);
    assert_eq!(f.speed(), 0);
    assert_eq!(f.flag(6), 0);

    // Goodie check passes (stub default): driving starts.
    let mut headto = xy(10, 20);
    assert!(f.start_driver(&mut headto));
    assert_eq!(f.head_to_coord(), xy(10, 20));
    assert_eq!(f.flag(6), 1);
    let r = rec_record();
    assert_eq!(r.GoodieCheck_Calls, 1);
    assert_eq!(r.GoodieCheck_LastObjNonNull, 1);
    assert_eq!(r.GoodieCheck_LastSteel, 0);

    // Goodie check fails: driver stops again.
    set_record_goodie_check_return(0);
    let mut headto2 = xy(30, 40);
    assert!(!f.start_driver(&mut headto2));
    assert_eq!(f.head_to_coord(), 0);
    assert_eq!(f.flag(6), 0);

    let mut zero = 0u32;
    assert!(!f.start_driver(&mut zero));
}

fn t_mission_delays_are_shipped_constants() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    // TICKS_PER_SECOND is 15 (`FTIMER.H`).
    assert_eq!(f.mission_move(), 18);
    assert_eq!(f.mission_capture(), 13);
    assert_eq!(f.mission_attack(), 17);
    assert_eq!(f.mission_hunt(), 20);
    assert_eq!(f.mission_enter(), 7);
}

fn t_mission_guard_uses_irandom() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_record_irandom_return(3);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    assert_eq!(f.mission_guard(), 18);
    let r = rec_record();
    assert_eq!(r.IRandom_Calls, 1);
    assert_eq!(r.IRandom_LastMin, 0);
    assert_eq!(r.IRandom_LastMax, 4);
}

fn t_mission_timed_hunt_waits_when_not_blitzing() {
    let _s = serial();
    reset_all();
    let h = setup_player(6);
    unsafe {
        (*h).MaxUnit = 0;
    }
    set_record_irandom_return(2);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    // Random_Pick is the stub's plain `return low`, so the delay is 15+0.
    assert_eq!(f.mission_timed_hunt(), 15);
    let r = rec_record();
    assert_eq!(r.IRandom_Calls, 2);
    assert_eq!(r.IRandom_LastMax, 4);
}

fn t_mission_guard_area_retargets_archive() {
    let _s = serial();
    reset_all();
    setup_player(0);
    set_record_irandom_return(1);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_coord(xy(100, 200));
    assert_eq!(f.mission_guard_area(), 16);
    // ArchiveTarget := As_Target(Coord_Cell(Coord)) = (KIND_CELL<<12)|cell.
    let cell = unsafe { Coord_Cell_37(xy(100, 200)) };
    assert_eq!(f.archive_target(), ((1u32 << 12) | (cell as u32)) as u16);
    assert_eq!(f.coord(), xy(100, 200));
    let r = rec_record();
    assert_eq!(r.TargetLegal_Calls, 6);
    assert_eq!(r.AsTargetCell_Calls, 1);
    assert_eq!(r.AsCoord_Calls, 1);
}

fn t_mission_enter_aborts_to_idle_without_contact() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_archive_target(55);
    f.set_mission_queue(MissionType_MISSION_NONE);
    assert_eq!(f.mission_enter(), 7);
    assert_eq!(f.archive_target(), 0);
    let r = rec_record();
    assert_eq!(r.AsTechno_Calls, 2);
    assert_eq!(r.AsTechno_Last, 0);
}

fn t_assign_mission_clears_path_and_sets_mission() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_path(0, FacingType_FACING_E);
    f.assign_mission(MissionType_MISSION_HUNT);
    assert_eq!(f.path(0), FacingType_FACING_NONE);
    assert_eq!(f.mission(), MissionType_MISSION_HUNT);
    f.assign_destination(99);
    assert_eq!(f.navcom(), 99);
}

fn t_override_and_restore_mission() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.assign_destination(33);
    f.override_mission(MissionType_MISSION_GUARD, 11, 22);
    assert_eq!(f.suspended_navcom(), 33);
    assert_eq!(f.mission(), MissionType_MISSION_GUARD);
    assert_eq!(f.suspended_mission(), MissionType_MISSION_GUARD);
    assert_eq!(f.navcom(), 22);
    // TechnoClass::Restore_Mission is the stub's plain false.
    assert!(!f.restore_mission());
    assert_eq!(f.navcom(), 22);
}

fn t_detach_clears_matching_targets() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_archive_target(42);
    f.set_suspended_navcom(42);
    f.set_suspended_mission(MissionType_MISSION_HUNT);
    f.set_navcom(42);
    f.set_path(0, FacingType_FACING_E);
    f.detach(42, false);
    assert_eq!(f.archive_target(), 0);
    assert_eq!(f.suspended_navcom(), 0);
    assert_eq!(f.suspended_mission(), MissionType_MISSION_NONE);
    assert_eq!(f.navcom(), 0);
    assert_eq!(f.path(0), FacingType_FACING_NONE);
}

fn t_detach_keeps_archive_under_special_flag() {
    let _s = serial();
    reset_all();
    setup_player(0);
    rec_set_special_flag(true);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_archive_target(42);
    f.detach(42, false);
    assert_eq!(f.archive_target(), 42);
}

fn t_detach_all_removes_from_team() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    let team: Box<cnc_foot_td::TeamClass> = Box::new(unsafe { std::mem::zeroed() });
    let team_ptr = Box::into_raw(team);
    f.set_team(team_ptr);
    f.detach_all(true);
    assert!(!f.team_nonnull());
    let r = rec_record();
    assert_eq!(r.TeamRemove_Calls, 1);
    assert_eq!(r.TeamRemove_LastObjNonNull, 1);
    assert_eq!(r.TeamRemove_LastTypeIndex, -1);
}

fn t_limbo_removes_from_team_and_forwards() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    let team: Box<cnc_foot_td::TeamClass> = Box::new(unsafe { std::mem::zeroed() });
    let team_ptr = Box::into_raw(team);
    f.set_team(team_ptr);
    assert!(f.limbo());
    let r = rec_record();
    assert_eq!(r.TeamRemove_Calls, 1);
    assert_eq!(r.TechnoLimbo_Calls, 1);
    assert_eq!(r.TechnoLimbo_Return, 1);
}

fn t_sell_back_refunds_and_stuns() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_head_to_coord(5);
    f.sell_back(0);
    assert_eq!(f.head_to_coord(), 5);
    let r0 = rec_record();
    assert_eq!(r0.HouseRefund_Calls, 0);
    f.sell_back(1);
    assert_eq!(f.head_to_coord(), 0);
    assert_eq!(f.navcom(), 0);
    assert_eq!(f.path(0), FacingType_FACING_NONE);
    let r = rec_record();
    assert_eq!(r.HouseRefund_Calls, 1);
    assert_eq!(r.HouseRefund_LastMoney, 0); // Refund_Amount stub is plain 0
    assert_eq!(r.TechnoLimbo_Calls, 1);
    assert_eq!(r.TechnoDeleteThis_Calls, 1);
}

fn t_can_demolish_forwards_to_techno_recorder() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let f = Foot::new(HousesType_HOUSE_GOOD);
    // RTTI is the memset 0 (RTTI_NONE): the switch falls to TechnoClass.
    assert!(f.can_demolish());
    set_record_techno_can_demolish_return(0);
    assert!(!f.can_demolish());
    let r = rec_record();
    assert_eq!(r.TechnoCanDemolish_Calls, 2);
}

fn t_can_enter_cell_and_offload_are_trivial() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let f = Foot::new(HousesType_HOUSE_GOOD);
    assert_eq!(
        f.can_enter_cell(123, FacingType_FACING_NONE),
        MoveType_MOVE_OK
    );
    let mut f2 = Foot::new(HousesType_HOUSE_GOOD);
    assert_eq!(f2.offload_tiberium_bail(), 0);
}

fn t_rescue_mission_rejects_illegal_and_same_target() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    assert_eq!(f.rescue_mission(77), 0);
    set_record_target_legal_return(1);
    f.set_tarcom(77);
    // Already attacking it: -Risk(), and the stub Risk is plain 0.
    assert_eq!(f.rescue_mission(77), 0);
    let r = rec_record();
    assert_eq!(r.TargetLegal_Calls, 2);
}

fn t_death_announcement_speaks_for_enemy_house() {
    let _s = serial();
    reset_all();
    let h = setup_player(0);
    unsafe {
        (*h).IsHuman = 1;
    }
    // GAME_GLYPHX_MULTIPLAYER is 5 in the shipped GameEnum.
    rec_set_game_to_play(cnc_foot_td::GameEnum_GAME_GLYPHX_MULTIPLAYER);
    rec_set_options_death_announce(1);
    let other = house(0);
    unsafe {
        (*other).IsHuman = 1;
    }
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_house(other);
    f.death_announcement(std::ptr::null());
    let r = rec_record();
    assert_eq!(r.Speak_Calls, 1);
    assert_eq!(r.Speak_LastHouseNonNull, 1);
    // VOX_ENEMY_UNIT in the shipped VoxType ordering.
    assert_eq!(r.Speak_LastVox, cnc_foot_td::VoxType_VOX_ENEMY_UNIT as i32);
}

fn t_per_cell_process_checks_goodies() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_coord(xy(100, 200));
    f.per_cell_process(true);
    let r = rec_record();
    assert_eq!(r.GetTrigger_Calls, 1);
    assert_eq!(r.GoodieCheck_Calls, 1);
    assert_eq!(r.GoodieCheck_LastObjNonNull, 1);
    assert_eq!(r.GoodieCheck_LastSteel, 1);
}

fn t_receive_message_need_to_move_reports_navcom() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_navcom(77);
    let mut param: i64 = -1;
    let ret = f.receive_message(
        std::ptr::null_mut(),
        RadioMessageType_RADIO_NEED_TO_MOVE,
        &mut param,
    );
    assert_eq!(ret, RadioMessageType_RADIO_ROGER);
    assert_eq!(param, 77);
    let r = rec_record();
    assert_eq!(r.TargetLegal_Calls, 1);
    assert_eq!(r.TargetLegal_Last, 77);
}

fn t_unlimbo_places_and_clears_path() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_path(0, FacingType_FACING_E);
    assert!(f.unlimbo(999, 32));
    assert_eq!(f.coord(), 999);
    assert_eq!(f.path(0), FacingType_FACING_NONE);
}

fn t_take_damage_returns_none_from_stub_techno() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    let mut damage = 10i32;
    let ret = f.take_damage(&mut damage, 5, 0, std::ptr::null_mut());
    assert_eq!(ret, ResultType_RESULT_NONE);
    assert_eq!(damage, 10);
}

fn t_mark_and_basic_path_fail_under_stub_answers() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_coord(xy(100, 200));
    // TechnoClass::Mark is the stub's plain false, so FootClass::Mark
    // never reaches the map refresh calls.
    assert!(!f.mark(2));
    let r = rec_record();
    assert_eq!(r.MapPickUp_Calls, 0);
    assert_eq!(r.MapRefresh_Calls, 0);
    // Illegal NavCom: Basic_Path bails false with Path[0] cleared.
    f.set_path(0, FacingType_FACING_E);
    assert!(!f.basic_path());
    assert_eq!(f.path(0), FacingType_FACING_NONE);
}

fn t_stun_clears_navigation() {
    let _s = serial();
    reset_all();
    setup_player(0);
    let mut f = Foot::new(HousesType_HOUSE_GOOD);
    f.set_navcom(55);
    f.set_path(0, FacingType_FACING_E);
    f.set_head_to_coord(9);
    f.stun();
    assert_eq!(f.navcom(), 0);
    assert_eq!(f.path(0), FacingType_FACING_NONE);
    assert_eq!(f.head_to_coord(), 0);
}

fn t_player_ptr_fixture_round_trip() {
    let _s = serial();
    reset_all();
    let h = setup_player(3);
    assert_eq!(rec_player_ptr(), h);
    assert_eq!(unsafe { (*h).CurUnits }, 3);
}
