// Parity vs shipped REDALERT/TEAM.CPP values (verified against cpp/harness/team_diff.cpp).
use cnc_team::*;
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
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
    aircraft_clear();
    vessels_clear();
    logictriggers_clear();
    mission_recruitable_reset();
    frame_set(0);
    game_active_set(true);
    scenario_init_set(0);
    session_type_set(GameEnum_GAME_NORMAL);
    rule_set(2, 0, 1, 0);
    for i in 0..256 {
        scen_waypoint_set(i, 0);
    }
    map_clear();
    team_form_clear();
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
fn infantry_type(maxspeed: MPHType) -> *mut InfantryTypeClass {
    let t = infantrytype_new();
    unsafe {
        (*t).MaxSpeed = maxspeed;
    }
    t
}
fn teamtype_for(
    house_ty: HousesType,
    member_qty: i32,
    member_ty: *const TechnoTypeClass,
) -> *mut TeamTypeClass {
    let tt = teamtype_new();
    unsafe {
        (*tt).House = house_ty;
        (*tt).ClassCount = 1;
        (*tt).Members[0].Quantity = member_qty;
        (*tt).Members[0].Class = member_ty;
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
        (*f).House.Ptr = h;
        (*f).TypePtr = ty;
        (*f).Coord = xy_coord(cx * 256 + 128, cy * 256 + 128);
        (*f).RiskVal = risk;
        (*f).Class = ty as *const InfantryTypeClass;
    }
    f as *mut FootClass
}
#[test]
fn ctor_defaults() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let ht = housetype_new(HousesType_HOUSE_SPAIN);
    unsafe {
        (*h).Class = ht;
    }
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 2, it as *const TechnoTypeClass);
    unsafe {
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_GUARD;
    }
    let t = team_new(tt, h);
    unsafe {
        assert_eq!((*t).get_IsUnderStrength(), 1);
        assert_eq!((*t).get_IsAltered(), 1);
        assert_eq!((*t).get_IsNextMission(), 1);
        assert_eq!((*t).IsActive, 1);
        assert_eq!((*t).Total, 0);
        assert_eq!((*t).Zone, 0);
        assert_eq!((*t).CurrentMission, -1);
        assert_eq!((*tt).Number, 1);
        assert_eq!(teams_id(t), 0);
    }
    assert_eq!(teams_count(), 1);
    // Origin waypoint -> Zone = As_Target(waypoint cell)
    let tt2 = teamtype_for(HousesType_HOUSE_SPAIN, 1, it as *const TechnoTypeClass);
    scen_waypoint_set(3, xy_cell(5, 7));
    unsafe {
        (*tt2).Origin = 3;
    }
    let t2 = team_new(tt2, h);
    unsafe {
        assert_eq!((*t2).Zone, as_target_cell(xy_cell(5, 7)));
        assert_eq!((*tt2).Number, 1);
    }
    assert_eq!(teams_count(), 2);
}
#[test]
fn can_add_gates() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 1, it as *const TechnoTypeClass);
    let t = team_new(tt, h);
    let good = foot_infantry(100, h, it as *const TechnoTypeClass, 10, 10, 3);
    let mut idx = -9;
    assert!(unsafe { TeamClass::Can_Add(t, good, &mut idx) });
    assert_eq!(idx, 0);
    let bad = foot_infantry(110, h, it as *const TechnoTypeClass, 10, 10, 3);
    unsafe {
        (*bad).IsActive = 0;
    }
    assert!(!unsafe { TeamClass::Can_Add(t, bad, &mut idx) });
    let bad2 = foot_infantry(120, h, it as *const TechnoTypeClass, 10, 10, 3);
    unsafe {
        (*bad2).IsInLimbo = 1;
    }
    assert!(!unsafe { TeamClass::Can_Add(t, bad2, &mut idx) });
    let h2 = house(HousesType_HOUSE_USSR);
    let bad3 = foot_infantry(130, h2, it as *const TechnoTypeClass, 10, 10, 3);
    assert!(!unsafe { TeamClass::Can_Add(t, bad3, &mut idx) });
    let bad4 = foot_infantry(140, h, it as *const TechnoTypeClass, 10, 10, 3);
    unsafe {
        (*bad4).Mission = MissionType_MISSION_ATTACK;
    }
    mission_recruitable_set(MissionType_MISSION_ATTACK as i32, false);
    assert!(!unsafe { TeamClass::Can_Add(t, bad4, &mut idx) });
    let ut = unittype_new();
    let bad5 = foot_infantry(150, h, ut as *const TechnoTypeClass, 10, 10, 3);
    assert!(!unsafe { TeamClass::Can_Add(t, bad5, &mut idx) });
    let at = aircrafttype_new();
    let ac = aircraft_new(160);
    let wp = weapon_new();
    unsafe {
        (*at).PrimaryWeapon = wp;
        (*ac).IsActive = 1;
        (*ac).Strength = 10;
        (*ac).House.Ptr = h;
        (*ac).TypePtr = at as *const TechnoTypeClass;
        (*ac).Ammo = 0;
        (*ac).Class = at;
    }
    assert!(!unsafe { TeamClass::Can_Add(t, ac as *mut FootClass, &mut idx) });
    assert!(unsafe { TeamClass::Add(t, good) });
    let g2 = foot_infantry(170, h, it as *const TechnoTypeClass, 11, 11, 4);
    assert!(!unsafe { TeamClass::Can_Add(t, g2, &mut idx) });
    unsafe {
        assert_eq!((*t).Total, 1);
        assert_eq!((*t).Quantity[0], 1);
    }
}
#[test]
fn add_remove_chain() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 3, it as *const TechnoTypeClass);
    let t = team_new(tt, h);
    let mut f = [std::ptr::null_mut::<FootClass>(); 3];
    for (i, slot) in f.iter_mut().enumerate() {
        *slot = foot_infantry(
            200 + i as i32,
            h,
            it as *const TechnoTypeClass,
            10 + i as i32,
            10,
            3 + 2 * i as i32,
        );
    }
    for member in f {
        assert!(unsafe { TeamClass::Add(t, member) });
    }
    unsafe {
        assert_eq!((*t).Total, 3);
        assert_eq!((*t).Risk, 3 + 5 + 7);
        assert_eq!((*t).Quantity[0], 3);
        // chain head = last added; only first-added initiated
        assert_eq!((*t).Member.Ptr, f[2]);
        assert_eq!((*f[2]).Member, f[1]);
        assert_eq!((*f[1]).Member, f[0]);
        assert_eq!((*f[0]).Member, std::ptr::null_mut());
        assert_eq!((*f[0]).IsInitiated, 1);
        assert_eq!((*f[1]).IsInitiated, 0);
        assert_eq!((*f[2]).IsInitiated, 0);
    }
    assert!(unsafe { TeamClass::Remove(t, f[1], -1) });
    unsafe {
        assert_eq!((*t).Total, 2);
        assert_eq!((*t).Risk, 15 - 5);
        assert_eq!((*t).Quantity[0], 2);
        assert_eq!((*f[2]).Member, f[0]);
        assert_eq!((*f[1]).Member, std::ptr::null_mut());
        assert_eq!((*f[1]).Team.Ptr, std::ptr::null_mut());
        assert_eq!((*f[1]).Mission, MissionType_MISSION_GUARD);
    }
    assert!(unsafe { TeamClass::Remove(t, f[0], -1) });
    unsafe {
        // no initiated members left -> head promoted to captain
        assert_eq!((*f[2]).IsInitiated, 1);
        assert_eq!((*t).Total, 1);
        assert_eq!((*t).Zone, 0);
    }
    // removing a non-member succeeds as no-op
    assert!(unsafe { TeamClass::Remove(t, f[1], -1) });
    unsafe {
        assert_eq!((*t).Total, 1);
    }
}
#[test]
fn assign_mission_target_clears() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 2, it as *const TechnoTypeClass);
    let t = team_new(tt, h);
    let f = foot_infantry(300, h, it as *const TechnoTypeClass, 10, 10, 1);
    let oldt = as_target_cell(xy_cell(20, 20));
    let newt = as_target_cell(xy_cell(30, 30));
    assert!(unsafe { TeamClass::Add(t, f) });
    unsafe {
        (*f).TarCom = oldt;
        (*f).NavCom = oldt;
        (*t).Target = oldt;
        (*t).MissionTarget = oldt;
    }
    rec_reset();
    unsafe {
        TeamClass::Assign_Mission_Target(t, newt);
    }
    unsafe {
        assert_eq!((*f).TarCom, 0);
        assert_eq!((*f).NavCom, 0);
        assert_eq!((*t).Target, newt);
        assert_eq!((*t).MissionTarget, newt);
    }
    assert_eq!(rec_count(), 3);
    assert_eq!(rec_kind(0), 1); // Assign_Mission(GUARD)
    assert_eq!(rec_a(0), MissionType_MISSION_GUARD as i32);
    assert_eq!(rec_kind(1), 3); // Assign_Destination(NONE)
    assert_eq!(rec_kind(2), 2); // Assign_Target(NONE)
                                // override: legal Target != MissionTarget -> only MissionTarget changes
    let ovr = as_target_cell(xy_cell(40, 40));
    let new2 = as_target_cell(xy_cell(50, 50));
    unsafe {
        (*t).Target = ovr;
        TeamClass::Assign_Mission_Target(t, new2);
    }
    unsafe {
        assert_eq!((*t).Target, ovr);
        assert_eq!((*t).MissionTarget, new2);
    }
}
#[test]
fn calc_center_values() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 3, it as *const TechnoTypeClass);
    unsafe {
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_GUARD;
    }
    let t = team_new(tt, h);
    let f1 = foot_infantry(400, h, it as *const TechnoTypeClass, 10, 10, 1);
    let f2 = foot_infantry(410, h, it as *const TechnoTypeClass, 14, 10, 1);
    let f3 = foot_infantry(420, h, it as *const TechnoTypeClass, 100, 100, 1);
    assert!(unsafe { TeamClass::Add(t, f1) });
    assert!(unsafe { TeamClass::Add(t, f2) });
    assert!(unsafe { TeamClass::Add(t, f3) });
    unsafe {
        (*f2).IsInitiated = 1;
        (*t).Target = as_target_cell(xy_cell(20, 10));
    }
    let (mut center, mut close) = (0i32, 0i32);
    unsafe {
        TeamClass::Calc_Center(t, &mut center, &mut close);
    }
    // initiated f1(10,10)+f2(14,10) avg -> cell (12,10); closest to target (20,10) is f2 cell (14,10)
    assert_eq!(center, 150996238);
    assert_eq!(close, 150996238);
}
#[test]
fn ai_recruit_and_formation() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 2, it as *const TechnoTypeClass);
    unsafe {
        (*tt).MissionCount = 2;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_FORMATION;
        (*tt).MissionList[0].Data.Formation = FormationType_FORMATION_WEDGE_N;
        (*tt).MissionList[1].Mission = TeamMissionType_TMISSION_GUARD;
    }
    let t = team_new(tt, h);
    let f1 = foot_infantry(500, h, it as *const TechnoTypeClass, 12, 12, 2);
    let f2 = foot_infantry(501, h, it as *const TechnoTypeClass, 14, 12, 2);
    unsafe {
        (*f1).OwnerHouse = HousesType_HOUSE_SPAIN;
        (*f2).OwnerHouse = HousesType_HOUSE_SPAIN;
    }
    infantry_register(f1 as *mut InfantryClass);
    infantry_register(f2 as *mut InfantryClass);
    // suspended gate: AI is a no-op while timer runs
    unsafe {
        (*t).set_Suspended(1);
        (*t).SuspendTimer.DelayTime = 1000;
        (*t).SuspendTimer.Started = 0;
        (*t).SuspendTimer.WasStarted = true;
    }
    rec_reset();
    unsafe {
        TeamClass::AI(t);
    }
    assert_eq!(rec_count(), 0);
    unsafe {
        assert_eq!((*t).Total, 0);
    }
    frame_set(2000);
    for _ in 0..4 {
        unsafe {
            TeamClass::AI(t);
        }
    }
    unsafe {
        assert_eq!((*t).Total, 2);
        assert_eq!((*t).Formation, FormationType_FORMATION_WEDGE_N);
        assert_eq!((*t).CurrentMission, 0);
        // wedge_n offsets in chain order (head=f2 first): ydir=-1,xdir=0 -> f2 (0,-1), f1 (-2,1)
        assert_eq!((*f2).Group, (*t).ID + 10);
        assert_eq!((*f2).XFormOffset, 0);
        assert_eq!((*f2).YFormOffset, -1);
        assert_eq!((*f1).XFormOffset, -2);
        assert_eq!((*f1).YFormOffset, 1);
        assert_eq!((*f1).IsFormationMove, 1);
        assert_eq!((*f2).IsFormationMove, 1);
        assert_eq!((*f1).FormationSpeed, SpeedType_SPEED_FOOT);
        assert_eq!((*f1).FormationMaxSpeed, MPHType_MPH_SLOW_ISH);
    }
    let gid = unsafe { (*t).ID + 10 };
    assert_eq!(
        unsafe { (*team_form_data(HousesType_HOUSE_SPAIN as i32)).TeamSpeed[gid as usize] },
        SpeedType_SPEED_FOOT
    );
    assert_eq!(
        unsafe { (*team_form_data(HousesType_HOUSE_SPAIN as i32)).TeamMaxSpeed[gid as usize] },
        MPHType_MPH_SLOW_ISH
    );
}
#[test]
fn detach_scan_limit_enter_leave() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 1, it as *const TechnoTypeClass);
    unsafe {
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_MOVE;
        (*tt).MissionList[0].Data.Value = 5;
    }
    let t = team_new(tt, h);
    let f = foot_infantry(600, h, it as *const TechnoTypeClass, 10, 10, 1);
    assert!(unsafe { TeamClass::Add(t, f) });
    let trg = trigger_new();
    let dt = as_target_cell(xy_cell(9, 9));
    unsafe {
        (*trg).TargetVal = dt;
        (*t).Trigger.Ptr = trg;
        (*t).set_IsMoving(1);
        (*t).set_IsNextMission(1);
        (*t).CurrentMission = 0;
        (*t).Target = dt;
        (*t).MissionTarget = dt;
    }
    scen_waypoint_set(5, xy_cell(30, 30));
    assert!(unsafe { TeamClass::Is_Leaving_Map(t) });
    assert!(!unsafe { TeamClass::Has_Entered_Map(t) });
    unsafe {
        (*f).IsLocked = 1;
    }
    assert!(unsafe { TeamClass::Has_Entered_Map(t) });
    unsafe {
        TeamClass::Detach(t, dt, true);
    }
    unsafe {
        assert_eq!((*t).Target, 0);
        assert_eq!((*t).MissionTarget, 0);
        assert_eq!((*t).Trigger.Ptr, std::ptr::null_mut());
    }
    unsafe {
        TeamClass::Scan_Limit(t);
    }
    unsafe {
        assert_eq!((*f).TarCom, 0);
        assert_eq!((*f).IsScanLimited, 1);
    }
}
#[test]
fn took_damage_switches_target() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 1, it as *const TechnoTypeClass);
    let t = team_new(tt, h);
    let f = foot_infantry(600, h, it as *const TechnoTypeClass, 10, 10, 1);
    assert!(unsafe { TeamClass::Add(t, f) });
    let src = unit_new(610);
    unsafe {
        (*src).IsActive = 1;
        (*src).Strength = 10;
        (*src).House.Ptr = h;
        (*src).TypePtr = it as *const TechnoTypeClass;
        (*src).Coord = xy_coord(15 * 256 + 128, 15 * 256 + 128);
        (*t).set_IsMoving(1);
        (*t).Target = 0;
        TeamClass::Took_Damage(t, f, ResultType_RESULT_LIGHT, src as *mut TechnoClass);
        assert_eq!((*t).Target, ((28i32) << 24) | 610);
    }
    // suicide teams never switch
    unsafe {
        (*tt).IsSuicide = 1;
        (*t).Target = 0;
        TeamClass::Took_Damage(t, f, ResultType_RESULT_LIGHT, src as *mut TechnoClass);
        assert_eq!((*t).Target, 0);
    }
}
#[test]
fn suspend_teams_priority() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let mk = |prio: i32, id: i32| {
        let tt = teamtype_for(HousesType_HOUSE_SPAIN, 1, it as *const TechnoTypeClass);
        unsafe {
            (*tt).RecruitPriority = prio;
        }
        let t = team_new(tt, h);
        let f = foot_infantry(id, h, it as *const TechnoTypeClass, 10, 10, 1);
        assert!(unsafe { TeamClass::Add(t, f) });
        (t, f)
    };
    let (low, lf) = mk(3, 700);
    let (high, _hf) = mk(9, 701);
    rule_set(2, 3, 1, 0);
    unsafe {
        TeamClass::Suspend_Teams(5, h);
    }
    unsafe {
        assert_eq!((*low).get_Suspended(), 1);
        assert_eq!((*low).Total, 0);
        assert_eq!((*low).SuspendTimer.DelayTime, 3 * 900);
        assert_eq!((*high).get_Suspended(), 0);
        assert_eq!((*high).Total, 1);
        assert_eq!((*lf).Team.Ptr, std::ptr::null_mut());
    }
}
#[test]
fn empty_team_deleted_by_ai() {
    let _g = lock();
    reset();
    let h = house(HousesType_HOUSE_SPAIN);
    let it = infantry_type(MPHType_MPH_SLOW_ISH);
    let tt = teamtype_for(HousesType_HOUSE_SPAIN, 1, it as *const TechnoTypeClass);
    let t = team_new(tt, h);
    let f = foot_infantry(800, h, it as *const TechnoTypeClass, 10, 10, 1);
    assert!(unsafe { TeamClass::Add(t, f) });
    assert!(unsafe { TeamClass::Remove(t, f, -1) });
    unsafe {
        (*t).set_IsHasBeen(1);
    }
    assert_eq!(teams_count(), 1);
    unsafe {
        TeamClass::AI(t);
    }
    assert_eq!(teams_count(), 0);
}
