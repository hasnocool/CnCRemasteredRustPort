// Parity pins read off the shipped RA reinforcement unit (`REDALERT/REINF.CPP`)
// over the stub closure: object queues, loaner rules, pop-out hosts, placement.

use cnc_reinf::{
    aircraft_type_ptr, create_air, create_group, create_special, do_reinforcements,
    get_is_initiated, get_is_loaner, get_passenger, get_scenario_init, house_ptr, need_to_take,
    new_object, obj_next_id, object_ptr, pop_group_out_of_object, queue_create, record_ptr,
    record_reset, register_aircraft, set_aircraft_type, set_cell_building, set_cell_unit,
    set_exit_object_return, set_get_quantity_return, set_house, set_is_tanya_dead,
    set_map_calc_cell_return, set_map_in_radar_return, set_next, set_object_aircraft_class,
    set_object_house, set_object_type_ptr, set_object_unit_class, set_passenger, set_strength,
    set_team_add_return, set_type, set_unlimbo_return, set_waypoint, teamtype_new, type_ptr,
    who_can_pop_out_of, AircraftType_AIRCRAFT_MIG, AircraftType_AIRCRAFT_TRANSPORT,
    AircraftType_AIRCRAFT_YAK, DirType_DIR_N, HousesType_HOUSE_BAD, HousesType_HOUSE_GOOD,
    InfantryType_INFANTRY_NONE, InfantryType_INFANTRY_TANYA, MissionType_MISSION_ATTACK,
    MissionType_MISSION_UNLOAD, RTTIType_RTTI_AIRCRAFT, RTTIType_RTTI_BUILDING,
    RTTIType_RTTI_INFANTRY, RTTIType_RTTI_UNIT, SourceType_SOURCE_EAST, SourceType_SOURCE_NONE,
    SourceType_SOURCE_NORTH, SpeedType_SPEED_WINGED, StructType_STRUCT_AIRSTRIP,
    TeamMissionType_TMISSION_ATT_WAYPT, TeamMissionType_TMISSION_NONE,
    TeamMissionType_TMISSION_UNLOAD,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn rec() -> cnc_reinf::Record {
    unsafe { *record_ptr() }
}

fn foot() -> i32 {
    new_object(0, RTTIType_RTTI_INFANTRY)
}

fn aircraft(air_type: i8) -> i32 {
    set_aircraft_type(
        air_type as usize,
        air_type as cnc_reinf::AircraftType,
        0,
        SpeedType_SPEED_WINGED,
    );
    let id = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(id, air_type as usize);
    id
}

#[test]
fn enums_are_shipped_values() {
    assert_eq!(AircraftType_AIRCRAFT_YAK, 4);
    assert_eq!(AircraftType_AIRCRAFT_MIG, 3);
    assert_eq!(AircraftType_AIRCRAFT_TRANSPORT, 0);
    assert_eq!(TeamMissionType_TMISSION_UNLOAD, 8);
    assert_eq!(TeamMissionType_TMISSION_ATT_WAYPT, 1);
    assert_eq!(MissionType_MISSION_UNLOAD, 15);
    assert_eq!(StructType_STRUCT_AIRSTRIP, 16);
    assert_eq!(InfantryType_INFANTRY_TANYA, 5);
    assert_eq!(RTTIType_RTTI_INFANTRY, 13);
}

#[test]
fn need_to_take_deficit_logic() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_NORTH,
        true,
    );
    set_get_quantity_return(1);
    // The air itself is a Yak owned by player house 0.
    let me = aircraft(AircraftType_AIRCRAFT_YAK);
    set_object_house(me, HousesType_HOUSE_GOOD as i32);
    // No other aircraft: deficit 1 > 0 -> take.
    assert!(need_to_take(
        object_ptr(me) as *const cnc_reinf::AircraftClass
    ));
    // Another owned non-loaner Yak exists: deficit 0 -> don't take.
    let other = aircraft(AircraftType_AIRCRAFT_YAK);
    set_object_house(other, HousesType_HOUSE_GOOD as i32);
    unsafe { (*(object_ptr(other) as *mut cnc_reinf::AircraftClass)).IsOwnedByPlayer = 1 };
    register_aircraft(other);
    assert!(!need_to_take(
        object_ptr(me) as *const cnc_reinf::AircraftClass
    ));
    let r = rec();
    assert_eq!(r.GetQuantity_Calls, 2);
    assert_eq!(r.GetQuantity_LastStruct, StructType_STRUCT_AIRSTRIP as i32);
    // Non-Yak/Mig -> false without quantity query.
    let heli = aircraft(AircraftType_AIRCRAFT_TRANSPORT);
    set_object_house(heli, HousesType_HOUSE_GOOD as i32);
    assert!(!need_to_take(
        object_ptr(heli) as *const cnc_reinf::AircraftClass
    ));
    assert_eq!(rec().GetQuantity_Calls, 2);
}

#[test]
fn create_group_links_transports_and_passengers() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_NORTH,
        false,
    );
    set_type(0, 4, SpeedType_SPEED_WINGED); // transport type (maxpass 4)
    set_type(1, 0, SpeedType_SPEED_WINGED); // plain type
    let transport = aircraft(AircraftType_AIRCRAFT_TRANSPORT);
    let passenger = foot();
    let plain = foot();
    queue_create(transport);
    queue_create(passenger);
    queue_create(plain);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 2;
        (*tt).Members[0].Class = type_ptr(0);
        (*tt).Members[0].Quantity = 1;
        (*tt).Members[1].Class = type_ptr(1);
        (*tt).Members[1].Quantity = 2;
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_UNLOAD;
    }
    let group = create_group(tt);
    assert_eq!(group, object_ptr(transport) as *mut cnc_reinf::FootClass);
    // Transport Next points at the passenger+plain chain head (plain linked last).
    assert_eq!(obj_next_id(transport), -1);
    assert_eq!(obj_next_id(plain), passenger);
    assert_eq!(obj_next_id(passenger), -1);
    let r = rec();
    assert_eq!(r.TeamCtor_Calls, 1);
    assert_eq!(r.TeamForceActive_Calls, 1);
    assert_eq!(r.TeamAdd_Calls, 3);
    assert_eq!(r.Attach_Calls, 1);
    assert_eq!(r.Attach_LastThisId, transport);
    assert_eq!(r.Attach_LastFootId, plain);
    assert_eq!(get_is_initiated(transport), 1);
    assert_eq!(get_scenario_init(), 0);
    // Unload mission + aircraft transport with passengers: loaner set.
    assert_eq!(get_is_loaner(transport), 1);
}

#[test]
fn create_group_empty_deletes_team() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_NORTH,
        false,
    );
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).Members[0].Class = type_ptr(0);
        (*tt).Members[0].Quantity = 1;
    }
    // Queue empty -> Create_One_Of returns null -> group null, team deleted.
    assert!(create_group(tt).is_null());
    assert_eq!(rec().DeleteTeam_Calls, 1);
}

#[test]
fn pop_group_out_of_building_and_unit() {
    let _s = serial();
    record_reset();
    // Building host: Exit_Object==2 keeps, else deletes.
    let host_b = new_object(3, RTTIType_RTTI_BUILDING);
    let a = foot();
    let b = foot();
    set_next(a, b);
    set_exit_object_return(2);
    assert!(pop_group_out_of_object(
        object_ptr(a) as *mut cnc_reinf::FootClass,
        object_ptr(host_b) as *mut cnc_reinf::TechnoClass
    ));
    let r = rec();
    assert_eq!(r.ExitObject_Calls, 2);
    assert_eq!(r.DeleteFoot_Calls, 0);
    // Exit_Object != 2 deletes both, quantity 0 -> false.
    let c = foot();
    let d = foot();
    set_next(c, d);
    set_exit_object_return(1);
    assert!(!pop_group_out_of_object(
        object_ptr(c) as *mut cnc_reinf::FootClass,
        object_ptr(host_b) as *mut cnc_reinf::TechnoClass
    ));
    assert_eq!(rec().DeleteFoot_Calls, 2);
    // Unit host: Attach + unload mission.
    let host_u = new_object(2, RTTIType_RTTI_UNIT);
    let e = foot();
    assert!(pop_group_out_of_object(
        object_ptr(e) as *mut cnc_reinf::FootClass,
        object_ptr(host_u) as *mut cnc_reinf::TechnoClass
    ));
    let r = rec();
    assert_eq!(r.Attach_Calls, 1);
    assert_eq!(
        r.AssignMission_LastMission,
        MissionType_MISSION_UNLOAD as i32
    );
}

#[test]
fn who_can_pop_out_prefers_unit_then_building() {
    let _s = serial();
    record_reset();
    set_type(0, 2, SpeedType_SPEED_WINGED);
    set_unit_type_row();
    let building = new_object(3, RTTIType_RTTI_BUILDING);
    set_strength(building, 5);
    let unit = new_object(2, RTTIType_RTTI_UNIT);
    set_strength(unit, 5);
    set_object_unit_class(unit, 0);
    // Origin cell 1000 (x=104? cell 1000 = x 104, y 7): building at origin only.
    set_cell_building(1000, building);
    let cand = who_can_pop_out_of(1000);
    assert_eq!(cand, object_ptr(building) as *mut cnc_reinf::TechnoClass);
    // Unit at east neighbor (1001) wins immediately.
    set_cell_unit(1001, unit);
    let cand2 = who_can_pop_out_of(1000);
    assert_eq!(cand2, object_ptr(unit) as *mut cnc_reinf::TechnoClass);
    // Dead building (strength 0) -> none.
    record_reset();
    let dead = new_object(3, RTTIType_RTTI_BUILDING);
    set_strength(dead, 0);
    set_cell_building(1000, dead);
    assert!(who_can_pop_out_of(1000).is_null());
}

fn set_unit_type_row() {
    cnc_reinf::set_unit_type(0, cnc_reinf::UnitType_UNIT_HTANK, 2, SpeedType_SPEED_WINGED);
}

#[test]
fn do_reinforcements_mission_hack_and_placement() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_NORTH,
        true,
    );
    set_type(1, 0, SpeedType_SPEED_WINGED);
    let obj = foot();
    set_object_type_ptr(obj, 1);
    queue_create(obj);
    set_map_calc_cell_return(500);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).Origin = -1;
        (*tt).ClassCount = 1;
        (*tt).Members[0].Class = type_ptr(1);
        (*tt).Members[0].Quantity = 1;
        (*tt).MissionCount = 0;
    }
    assert!(do_reinforcements(tt));
    // Hack: mission 0 became ATT_WAYPT with origin value.
    assert_eq!(unsafe { (*tt).MissionCount }, 1);
    assert_eq!(
        unsafe { (*tt).MissionList[0].Mission },
        TeamMissionType_TMISSION_ATT_WAYPT
    );
    let r = rec();
    assert_eq!(r.Unlimbo_Calls, 1);
    assert_eq!(
        r.AssignMission_LastMission,
        cnc_reinf::MissionType_MISSION_GUARD as i32
    );
    assert_eq!(r.Commence_Calls, 1);
    assert_eq!(r.Speak_Calls, 1);
    assert_eq!(r.Speak_LastVox, 11);
    assert_eq!(get_scenario_init(), 0);
}

#[test]
fn do_reinforcements_infantry_pops_out_of_building() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_NORTH,
        true,
    );
    set_type(1, 0, SpeedType_SPEED_WINGED);
    let inf = new_object(4, RTTIType_RTTI_INFANTRY);
    queue_create(inf);
    let host = new_object(3, RTTIType_RTTI_BUILDING);
    set_strength(host, 5);
    set_waypoint(3, 1000);
    set_cell_building(1000, host);
    set_exit_object_return(2);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).Origin = 3;
        (*tt).ClassCount = 1;
        (*tt).Members[0].Class = type_ptr(1);
        (*tt).Members[0].Quantity = 1;
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_UNLOAD;
    }
    assert!(do_reinforcements(tt));
    let r = rec();
    assert_eq!(r.ExitObject_Calls, 1);
    assert_eq!(r.Unlimbo_Calls, 0);
}

#[test]
fn create_special_defaults_and_failure_delete() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_EAST,
        true,
    );
    set_type(1, 0, SpeedType_SPEED_WINGED);
    let obj = foot();
    set_object_type_ptr(obj, 1);
    queue_create(obj);
    set_map_calc_cell_return(500);
    let ok = create_special(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        type_ptr(1),
        std::ptr::null(),
        TeamMissionType_TMISSION_NONE,
        0,
    );
    assert!(ok);
    let r = rec();
    // Default mission path calls Calculated_Cell(Edge) then Do_Reinforcements'
    // 4-arg Calculated_Cell (origin -1 from the transient type's default).
    assert_eq!(r.MapCalcCell_Calls, 2);
    assert_eq!(r.MapCalcCell_LastOrigin, -1);
    assert_eq!(r.MapCalcCell_LastSource, SourceType_SOURCE_EAST as i32);
    assert_eq!(r.Unlimbo_Calls, 1);
    // Failure (empty queue) deletes the transient team type.
    let ok2 = create_special(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        type_ptr(1),
        std::ptr::null(),
        TeamMissionType_TMISSION_NONE,
        0,
    );
    assert!(!ok2);
    assert_eq!(rec().DeleteTeamType_Calls, 1);
}

#[test]
fn create_air_placement_and_tanya() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_NORTH,
        true,
    );
    set_aircraft_type(
        AircraftType_AIRCRAFT_YAK as usize,
        AircraftType_AIRCRAFT_YAK,
        0,
        SpeedType_SPEED_WINGED,
    );
    let jet = aircraft(AircraftType_AIRCRAFT_YAK);
    queue_create(jet);
    set_map_calc_cell_return(700);
    let placed = create_air(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        AircraftType_AIRCRAFT_YAK,
        1,
        MissionType_MISSION_ATTACK,
        55,
        66,
        InfantryType_INFANTRY_NONE,
    );
    assert_eq!(placed, 1);
    assert_eq!(get_is_loaner(jet), 1);
    let r = rec();
    assert_eq!(r.Unlimbo_Calls, 1);
    assert_eq!(
        r.AssignMission_LastMission,
        MissionType_MISSION_ATTACK as i32
    );
    assert_eq!(r.AssignDest_LastTarget, 66);
    assert_eq!(r.AssignTarget_LastTarget, 55);
    assert_eq!(r.Commence_Calls, 1);
    // Tanya dead -> number forced 0 -> returns 0, creates nothing.
    set_is_tanya_dead(true);
    let before = rec().CreateOneOf_Calls;
    let placed2 = create_air(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        AircraftType_AIRCRAFT_YAK,
        2,
        MissionType_MISSION_ATTACK,
        0,
        0,
        InfantryType_INFANTRY_TANYA,
    );
    assert_eq!(placed2, 0);
    assert_eq!(rec().CreateOneOf_Calls, before);
}

#[test]
fn create_air_unlimbo_failure_returns_count_minus_one() {
    let _s = serial();
    record_reset();
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        SourceType_SOURCE_NORTH,
        true,
    );
    let jet = aircraft(AircraftType_AIRCRAFT_YAK);
    queue_create(jet);
    set_map_calc_cell_return(700);
    set_unlimbo_return(0);
    let placed = create_air(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        AircraftType_AIRCRAFT_YAK,
        1,
        MissionType_MISSION_ATTACK,
        0,
        0,
        InfantryType_INFANTRY_NONE,
    );
    assert_eq!(placed, -1); // shipped: sub(0) decremented then returned
    assert_eq!(rec().DeleteFoot_Calls, 1); // dynamic type is Foot-derived
    let _ = aircraft_type_ptr(0);
    let _ = DirType_DIR_N;
    let _ = SourceType_SOURCE_NONE;
}
