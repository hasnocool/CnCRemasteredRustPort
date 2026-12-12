// Parity vs shipped TIBERIANDAWN/TEAM.CPP values (verified against
// cpp/harness/team_td_diff.cpp).
use cnc_team_td::*;
use std::ffi::c_void;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn reset() {
    init();
    rec_reset();
    target_reg_clear();
    buildings_clear();
    infantry_clear();
    units_clear();
    teamtypes_clear();
    frame_set(0);
    game_active_set(true);
    scenario_init_set(0);
    for i in 0..28 {
        waypoint_set(i, 0);
    }
    map_clear();
    unsafe {
        for i in 0..HousesType_HOUSE_COUNT as i32 {
            let h = house_pool(i);
            (*h).Class = std::ptr::null();
            (*h).IsHuman = 0;
            (*h).IsPlayerControl = 0;
            (*h).AllyFlag = false;
        }
    }
}
fn house(h: HousesType) -> *mut HouseClass {
    house_as_pointer(h)
}
fn teamtype_for(member_qty: u8, member_ty: *const TechnoTypeClass) -> *mut TeamTypeClass {
    let tt = teamtype_new();
    teamtypes_register(tt);
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).DesiredNum[0] = member_qty;
        (*tt).Class[0] = member_ty;
    }
    tt
}
fn foot_infantry(
    id: i32,
    h: *mut HouseClass,
    ty: *const TechnoTypeClass,
    cx: i32,
    cy: i32,
    risk: i32,
) -> *mut FootClass {
    let f = infantry_new(id);
    unsafe {
        (*f).IsActive = 1;
        (*f).Strength = 10;
        (*f).House = h;
        (*f).TypePtr = ty;
        (*f).Coord = xy_coord(cx * 256 + 128, cy * 256 + 128);
        (*f).RiskVal = risk;
        (*f).Class = ty as *const InfantryTypeClass;
    }
    f as *mut FootClass
}

#[test]
fn shipped_constants() {
    let _g = lock();
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_BAD, 1);
    assert_eq!(HousesType_HOUSE_NEUTRAL, 2);
    assert_eq!(HousesType_HOUSE_JP, 3);
    assert_eq!(HousesType_HOUSE_MULTI1, 4);
    assert_eq!(HousesType_HOUSE_MULTI6, 9);
    assert_eq!(HousesType_HOUSE_COUNT, 10);
    assert_eq!(MissionType_MISSION_NONE, -1);
    assert_eq!(MissionType_MISSION_SLEEP, 0);
    assert_eq!(MissionType_MISSION_ATTACK, 1);
    assert_eq!(MissionType_MISSION_MOVE, 2);
    assert_eq!(MissionType_MISSION_GUARD, 4);
    assert_eq!(MissionType_MISSION_STICKY, 5);
    assert_eq!(MissionType_MISSION_HUNT, 13);
    assert_eq!(MissionType_MISSION_TIMED_HUNT, 14);
    assert_eq!(MissionType_MISSION_UNLOAD, 15);
    assert_eq!(TeamMissionType_TMISSION_NONE, -1);
    assert_eq!(TeamMissionType_TMISSION_ATTACKBASE, 0);
    assert_eq!(TeamMissionType_TMISSION_ATTACKUNITS, 1);
    assert_eq!(TeamMissionType_TMISSION_RAMPAGE, 3);
    assert_eq!(TeamMissionType_TMISSION_DEFENDBASE, 4);
    assert_eq!(TeamMissionType_TMISSION_MOVE, 5);
    assert_eq!(TeamMissionType_TMISSION_MOVECELL, 6);
    assert_eq!(TeamMissionType_TMISSION_RETREAT, 7);
    assert_eq!(TeamMissionType_TMISSION_GUARD, 8);
    assert_eq!(TeamMissionType_TMISSION_LOOP, 9);
    assert_eq!(TeamMissionType_TMISSION_ATTACKTARCOM, 10);
    assert_eq!(TeamMissionType_TMISSION_UNLOAD, 11);
    assert_eq!(TeamMissionType_TMISSION_COUNT, 12);
    assert_eq!(RTTIType_RTTI_INFANTRY, 1);
    assert_eq!(RTTIType_RTTI_UNIT, 3);
    assert_eq!(RTTIType_RTTI_AIRCRAFT, 5);
    assert_eq!(RTTIType_RTTI_BUILDING, 7);
    assert_eq!(RTTIType_RTTI_TEAM, 19);
    assert_eq!(KindType_KIND_CELL, 1);
    assert_eq!(KindType_KIND_TEAM, 11);
    assert_eq!(unsafe { Number_32_get().len() }, 60);
    assert_eq!(unsafe { Success_33_get().len() }, 60);
}

#[test]
fn target_encoding() {
    let _g = lock();
    reset();
    let cell = xy_cell(5, 7);
    let t = as_target_cell(cell);
    assert_eq!(t as i32, (1 << 12) | cell as i32);
    assert_eq!(as_cell(t), cell);
    assert!(target_legal(t));
    assert!(!target_legal(0));
    let f = infantry_new(42);
    let obj_t = ((KindType_KIND_INFANTRY as u32) << 12) | 42;
    unsafe {
        (*f).IsActive = 1;
    }
    assert!(target_legal(obj_t as u16));
    unsafe {
        (*f).IsActive = 0;
    }
    assert!(!target_legal(obj_t as u16));
}

#[test]
fn ctor_defaults() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let tt = teamtype_for(2, it as *const TechnoTypeClass);
    unsafe {
        assert_eq!((*tt).IsPrebuilt, 1);
        assert_eq!((*tt).IsReinforcable, 1);
        assert_eq!((*tt).IsSuicide, 0);
        assert_eq!((*tt).IsTransient, 0);
        assert_eq!((*tt).RecruitPriority, 7);
        assert_eq!((*tt).MissionCount, 0);
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_GUARD;
        (*tt).MissionList[0].Argument = 0;
    }
    let h = house(HousesType_HOUSE_GOOD);
    let tm = team_new(tt, h);
    unsafe {
        assert_eq!((*tm).RTTI, RTTIType_RTTI_NONE);
        assert_eq!((*tm).ID, 0);
        assert_eq!((*tm).IsActive, 1);
        assert_eq!((*tm).get_IsAltered(), 1);
        assert_eq!((*tm).get_IsUnderStrength(), 1);
        assert_eq!((*tm).get_IsForcedActive(), 0);
        assert_eq!((*tm).get_IsFullStrength(), 0);
        assert_eq!((*tm).get_IsMoving(), 0);
        assert_eq!((*tm).get_IsNextMission(), 1);
        assert_eq!((*tm).Center, 0);
        assert_eq!((*tm).Target, 0);
        assert_eq!((*tm).CurrentMission, -1);
        assert!((*tm).Member.is_null());
        assert_eq!((*tm).Total, 0);
    }
    let id = teamtypes_id(tt);
    assert!(id >= 0);
    assert_eq!(team_number(id), 1);
    assert_eq!(teams_count(), 1);
    team_destroy(tm);
    assert_eq!(team_number(id), 0);
}

#[test]
fn add_remove_chain() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let tt = teamtype_for(3, it as *const TechnoTypeClass);
    let h = house(HousesType_HOUSE_GOOD);
    let tm = team_new(tt, h);
    let f1 = foot_infantry(1, h, it as *const TechnoTypeClass, 10, 10, 3);
    let f2 = foot_infantry(2, h, it as *const TechnoTypeClass, 11, 10, 5);
    let f3 = foot_infantry(3, h, it as *const TechnoTypeClass, 12, 10, 7);
    unsafe {
        assert!(TeamClass::Add(tm, f1, -1));
        assert!(TeamClass::Add(tm, f2, -1));
        assert!(TeamClass::Add(tm, f3, -1));
        assert_eq!((*tm).Total, 3);
        assert_eq!((*tm).Risk, 15);
        assert_eq!((*tm).Quantity[0], 3);
        assert_eq!((*tm).Member, f3);
        assert_eq!((*f3).IsInitiated, 0);
        assert_eq!((*f1).IsInitiated, 1);
        // strength 0 rejected
        let bad = foot_infantry(4, h, it as *const TechnoTypeClass, 10, 10, 1);
        (*bad).Strength = 0;
        assert!(!TeamClass::Add(tm, bad, -1));
        // sticky mission rejected
        let bad2 = foot_infantry(5, h, it as *const TechnoTypeClass, 10, 10, 1);
        (*bad2).Mission = MissionType_MISSION_STICKY;
        assert!(!TeamClass::Add(tm, bad2, -1));
        // remove middle: chain f3 -> f1 remains
        assert!(TeamClass::Remove(tm, f2, -1));
        assert_eq!((*tm).Total, 2);
        assert_eq!((*tm).Risk, 10);
        assert_eq!((*f3).Member, f1);
        // remove initiated captain f1: f3 promoted, Center cleared
        (*tm).Center = 123;
        assert!(TeamClass::Remove(tm, f1, -1));
        assert_eq!((*f3).IsInitiated, 1);
        assert_eq!((*tm).Center, 0);
        // non-member remove is a true no-op
        assert!(TeamClass::Remove(tm, f1, -1));
        assert_eq!((*tm).Total, 1);
    }
    team_destroy(tm);
}

#[test]
fn assign_mission_target_clears() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let tt = teamtype_for(1, it as *const TechnoTypeClass);
    let h = house(HousesType_HOUSE_GOOD);
    let tm = team_new(tt, h);
    let f = foot_infantry(7, h, it as *const TechnoTypeClass, 10, 10, 1);
    let oldt = as_target_cell(xy_cell(20, 20));
    let newt = as_target_cell(xy_cell(30, 30));
    unsafe {
        assert!(TeamClass::Add(tm, f, -1));
        (*f).TarCom = oldt;
        (*f).NavCom = oldt;
        (*tm).Target = oldt;
        (*tm).MissionTarget = oldt;
        rec_reset();
        TeamClass::Assign_Mission_Target(tm, newt);
        assert_eq!((*f).Mission, MissionType_MISSION_GUARD);
        assert_eq!((*f).TarCom, 0);
        assert_eq!((*f).NavCom, 0);
        assert_eq!((*tm).Target, newt);
        assert_eq!((*tm).MissionTarget, newt);
        // override: legal Target != MissionTarget keeps Target
        let ovr = as_target_cell(xy_cell(40, 40));
        (*tm).Target = ovr;
        let new2 = as_target_cell(xy_cell(50, 50));
        TeamClass::Assign_Mission_Target(tm, new2);
        assert_eq!((*tm).Target, ovr);
        assert_eq!((*tm).MissionTarget, new2);
    }
    team_destroy(tm);
}

#[test]
fn calc_center_values() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let tt = teamtype_for(3, it as *const TechnoTypeClass);
    let h = house(HousesType_HOUSE_GOOD);
    let tm = team_new(tt, h);
    let f1 = foot_infantry(11, h, it as *const TechnoTypeClass, 10, 10, 1);
    let f2 = foot_infantry(12, h, it as *const TechnoTypeClass, 14, 10, 1);
    let f3 = foot_infantry(13, h, it as *const TechnoTypeClass, 100, 100, 1);
    unsafe {
        assert!(TeamClass::Add(tm, f1, -1));
        assert!(TeamClass::Add(tm, f2, -1));
        assert!(TeamClass::Add(tm, f3, -1));
        (*f2).IsInitiated = 1;
        (*tm).Target = as_target_cell(xy_cell(20, 10));
        let mut center: i16 = -1;
        let mut obj: i16 = -1;
        TeamClass::Calc_Center(tm, &mut center, &mut obj);
        // initiated members: f1 (first added) + f2; average x=(10+14)/2=12, y=10
        assert_eq!(center, xy_cell(12, 10));
        // closest initiated member to Target cell (20,10) is f2 at (14,10)
        assert_eq!(obj, xy_cell(14, 10));
    }
    team_destroy(tm);
}

#[test]
fn ai_recruit_and_guard() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let tt = teamtype_for(2, it as *const TechnoTypeClass);
    unsafe {
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_GUARD;
        (*tt).MissionList[0].Argument = 0;
    }
    let h = house(HousesType_HOUSE_GOOD);
    let tm = team_new(tt, h);
    let f1 = foot_infantry(21, h, it as *const TechnoTypeClass, 12, 12, 2);
    let f2 = foot_infantry(22, h, it as *const TechnoTypeClass, 14, 12, 2);
    infantry_register(f1 as *mut InfantryClass);
    infantry_register(f2 as *mut InfantryClass);
    unsafe {
        (*(f1 as *mut InfantryClass)).Class = it;
        (*(f2 as *mut InfantryClass)).Class = it;
        (*tm).set_Suspended(1);
        (*tm).set_IsNextMission(1);
        (*tm).set_IsAltered(1);
        (*tm).set_IsUnderStrength(1);
        TCountDownTimerClass::Set(&raw mut (*tm).SuspendTimer, 1000);
        rec_reset();
        TeamClass::AI(tm);
        // suspended gate: nothing recruited, no records
        assert_eq!((*tm).Total, 0);
        assert_eq!(rec_count(), 0);
        frame_set(2000);
        TeamClass::AI(tm);
        TeamClass::AI(tm);
        assert_eq!((*tm).Total, 2);
        assert_eq!((*tm).get_IsMoving(), 1);
        assert_eq!((*tm).get_IsFullStrength(), 1);
        assert_eq!((*tm).get_Suspended(), 0);
        assert_eq!((*f1).Mission, MissionType_MISSION_GUARD);
        // gesture record: DO_GESTURE1 (Random_Pick low = 1)
        let mut saw_gesture = false;
        for i in 0..rec_count() {
            if rec_kind(i as usize) == 7 && rec_a(i as usize) == DoType_DO_GESTURE1 as i32 {
                saw_gesture = true;
            }
        }
        assert!(saw_gesture);
    }
    team_destroy(tm);
}

#[test]
fn detach_and_took_damage() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let tt = teamtype_for(1, it as *const TechnoTypeClass);
    let h = house(HousesType_HOUSE_GOOD);
    let tm = team_new(tt, h);
    let f = foot_infantry(31, h, it as *const TechnoTypeClass, 10, 10, 1);
    let src = {
        let u = unit_new(32);
        unsafe {
            (*u).IsActive = 1;
            (*u).Strength = 10;
            (*u).House = h;
            (*u).TypePtr = it as *const TechnoTypeClass;
            (*u).Coord = xy_coord(15 * 256 + 128, 15 * 256 + 128);
            (*u).Class = it as *const UnitTypeClass;
        }
        u as *mut FootClass
    };
    let cell_t = as_target_cell(xy_cell(9, 9));
    unsafe {
        assert!(TeamClass::Add(tm, f, -1));
        (*tm).set_IsMoving(1);
        (*tm).Target = cell_t;
        (*tm).MissionTarget = cell_t;
        TeamClass::Detach(tm, cell_t, true);
        assert_eq!((*tm).Target, 0);
        assert_eq!((*tm).MissionTarget, 0);
        // took damage from non-member source retargets
        TeamClass::Took_Damage(tm, f, ResultType_RESULT_LIGHT, src as *mut TechnoClass);
        assert_eq!(
            (*tm).Target,
            AbstractClass::As_Target(src as *const AbstractClass)
        );
        // member source does not retarget
        (*tm).Target = 0;
        TeamClass::Took_Damage(tm, f, ResultType_RESULT_LIGHT, f as *mut TechnoClass);
        assert_eq!((*tm).Target, 0);
        // RESULT_NONE does not retarget
        TeamClass::Took_Damage(tm, f, ResultType_RESULT_NONE, src as *mut TechnoClass);
        assert_eq!((*tm).Target, 0);
        assert!(TeamClass::Is_A_Member(tm, f as *const c_void));
        assert!(!TeamClass::Is_A_Member(tm, src as *const c_void));
    }
    team_destroy(tm);
}

#[test]
fn suspend_teams_priority() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let h = house(HousesType_HOUSE_GOOD);
    let mut teams = Vec::new();
    for prio in [3i32, 9] {
        let tt = teamtype_for(1, it as *const TechnoTypeClass);
        unsafe {
            (*tt).RecruitPriority = prio;
        }
        let tm = team_new(tt, h);
        let f = foot_infantry(40 + prio, h, it as *const TechnoTypeClass, 10, 10, 1);
        unsafe {
            assert!(TeamClass::Add(tm, f, -1));
        }
        teams.push(tm);
    }
    unsafe { TeamClass::Suspend_Teams(5) };
    unsafe {
        // low priority (3 < 5): members removed, suspended 2 ticks/min = 1800
        assert_eq!((*teams[0]).Total, 0);
        assert_eq!((*teams[0]).get_Suspended(), 1);
        assert_eq!((*teams[0]).SuspendTimer.DelayTime, 1800);
        assert_eq!((*teams[0]).get_IsAltered(), 1);
        // high priority untouched
        assert_eq!((*teams[1]).Total, 1);
        assert_eq!((*teams[1]).get_Suspended(), 0);
    }
    for tm in teams {
        team_destroy(tm);
    }
}

#[test]
fn empty_human_team_deleted_by_ai() {
    let _g = lock();
    reset();
    let it = infantrytype_new();
    let tt = teamtype_for(1, it as *const TechnoTypeClass);
    let h = house(HousesType_HOUSE_GOOD);
    unsafe {
        (*h).IsHuman = 1;
    }
    let tm = team_new(tt, h);
    assert_eq!(teams_count(), 1);
    unsafe { TeamClass::AI(tm) };
    // Total==0 + IsAltered + human house -> Delete_This
    assert_eq!(teams_count(), 0);
}
