//! Parity pins read off the shipped TD reinforcement unit (`TIBERIANDAWN/REINF.CPP`)
//! over the stub closure: source determination, transport linking, placement
//! switches (shipping/north/air/beach), special/air creation.

use cnc_reinf_td::{
    aircraft_type_ptr, create_air, create_special, do_reinforcements, get_is_loaner, get_is_locked,
    house_ptr, new_object, queue_create, record_ptr, record_reset, set_aircraft_type,
    set_building_as_target_return, set_cell_generally_clear_return, set_docking_coord_return,
    set_find_docking_bay_return, set_greatest_threat_return, set_house, set_is_locked,
    set_map_calc_cell_return, set_map_cell_bounds, set_object_aircraft_class, set_object_type_ptr,
    set_object_unit_class, set_special_modern_balance, set_type, set_unit_type, set_unlimbo_return,
    teamtype_new, type_ptr, unit_type_ptr, AircraftType_AIRCRAFT_A10, AircraftType_AIRCRAFT_CARGO,
    AircraftType_AIRCRAFT_ORCA, AircraftType_AIRCRAFT_TRANSPORT, DirType_DIR_N, DirType_DIR_W,
    HousesType_HOUSE_GOOD, MissionType_MISSION_ATTACK, MissionType_MISSION_GUARD,
    MissionType_MISSION_HUNT, MissionType_MISSION_MOVE, MissionType_MISSION_UNLOAD,
    RTTIType_RTTI_AIRCRAFT, RTTIType_RTTI_AIRCRAFTTYPE, RTTIType_RTTI_BUILDING,
    RTTIType_RTTI_INFANTRY, RTTIType_RTTI_INFANTRYTYPE, RTTIType_RTTI_UNIT, RTTIType_RTTI_UNITTYPE,
    SourceType_SOURCE_EAST, SourceType_SOURCE_NORTH, SourceType_SOURCE_SOUTH,
    SpeedType_SPEED_TRACK, SpeedType_SPEED_WINGED, StructType_STRUCT_AIRSTRIP,
    TeamMissionType_TMISSION_MOVECELL, TeamMissionType_TMISSION_NONE,
    TeamMissionType_TMISSION_UNLOAD, UnitType_UNIT_GUNBOAT, UnitType_UNIT_HOVER,
    UnitType_UNIT_HTANK,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn rec() -> cnc_reinf_td::Record {
    unsafe { *record_ptr() }
}

fn cell_coord(cell: i32) -> u32 {
    // Shipped Cell_Coord form (stub INLINE.H): half-lepton offset.
    let x = ((cell & 0x7F) << 8) + 128;
    let y = (((cell >> 7) & 0x7F) << 8) + 128;
    ((y as u32) << 16) | (x as u32)
}

fn xy_coord(x: i32, y: i32) -> u32 {
    ((y as u32) << 16) | (x as u32)
}

fn setup_house(edge: cnc_reinf_td::SourceType) {
    set_house(
        HousesType_HOUSE_GOOD as usize,
        HousesType_HOUSE_GOOD,
        edge,
        true,
    );
}

#[test]
fn enums_are_shipped_values() {
    assert_eq!(AircraftType_AIRCRAFT_TRANSPORT, 0);
    assert_eq!(AircraftType_AIRCRAFT_A10, 1);
    assert_eq!(AircraftType_AIRCRAFT_CARGO, 3);
    assert_eq!(TeamMissionType_TMISSION_MOVECELL, 6);
    assert_eq!(TeamMissionType_TMISSION_UNLOAD, 11);
    assert_eq!(MissionType_MISSION_MOVE, 2);
    assert_eq!(MissionType_MISSION_GUARD, 4);
    assert_eq!(MissionType_MISSION_HUNT, 13);
    assert_eq!(MissionType_MISSION_UNLOAD, 15);
    assert_eq!(StructType_STRUCT_AIRSTRIP, 11);
    assert_eq!(RTTIType_RTTI_INFANTRY, 1);
    assert_eq!(RTTIType_RTTI_UNIT, 3);
    assert_eq!(RTTIType_RTTI_AIRCRAFT, 5);
    assert_eq!(RTTIType_RTTI_AIRCRAFTTYPE, 6);
    assert_eq!(UnitType_UNIT_HOVER, 13);
    assert_eq!(UnitType_UNIT_GUNBOAT, 15);
}

#[test]
fn north_placement_no_team() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_type(1, 0, SpeedType_SPEED_WINGED, 0, RTTIType_RTTI_INFANTRYTYPE);
    let obj = new_object(0, RTTIType_RTTI_INFANTRY);
    set_object_type_ptr(obj, 1);
    queue_create(obj);
    set_map_calc_cell_return(500);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).Class[0] = type_ptr(1);
        (*tt).DesiredNum[0] = 1;
        (*tt).MissionCount = 0;
    }
    assert!(do_reinforcements(tt));
    let r = rec();
    assert_eq!(r.TeamCtor_Calls, 0);
    assert_eq!(r.Unlimbo_Calls, 1);
    assert_eq!(r.Unlimbo_LastCoord, cell_coord(500));
    assert_eq!(r.Unlimbo_LastDir, DirType_DIR_N as i32);
    assert_eq!(r.AssignMission_LastMission, MissionType_MISSION_MOVE as i32);
    assert_eq!(r.AssignDest_LastTarget, 372); // Adjacent_Cell(500, FACING_N)
    assert_eq!(r.Commence_Calls, 1);
    assert_eq!(r.Speak_Calls, 1);
    assert_eq!(r.Speak_LastVox, 12);
    assert_eq!(r.Speak_LastCoord, cell_coord(500));
    assert_eq!(r.Speak_HouseNull, 1);
}

#[test]
fn ground_transport_attach_and_guard() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_type(0, 0, SpeedType_SPEED_WINGED, 1, RTTIType_RTTI_UNITTYPE);
    set_type(1, 0, SpeedType_SPEED_WINGED, 0, RTTIType_RTTI_INFANTRYTYPE);
    set_unit_type(0, UnitType_UNIT_HTANK, 0, SpeedType_SPEED_TRACK, 0);
    let transport = new_object(2, RTTIType_RTTI_UNIT);
    set_object_unit_class(transport, 0);
    set_object_type_ptr(transport, 0);
    let p1 = new_object(0, RTTIType_RTTI_INFANTRY);
    let p2 = new_object(0, RTTIType_RTTI_INFANTRY);
    queue_create(transport);
    queue_create(p1);
    queue_create(p2);
    set_map_calc_cell_return(500);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 2;
        (*tt).Class[0] = type_ptr(0);
        (*tt).DesiredNum[0] = 1;
        (*tt).Class[1] = type_ptr(1);
        (*tt).DesiredNum[1] = 2;
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_UNLOAD;
    }
    assert!(do_reinforcements(tt));
    let r = rec();
    assert_eq!(r.TeamCtor_Calls, 1);
    assert_eq!(r.TeamCtor_LastHouseId, HousesType_HOUSE_GOOD as i32);
    assert_eq!(r.TeamAdd_Calls, 3);
    assert_eq!(r.Attach_Calls, 1);
    assert_eq!(r.Attach_LastThisId, transport);
    assert_eq!(r.Attach_LastFootId, p2);
    assert_eq!(get_is_loaner(transport), 0);
    assert_eq!(
        r.AssignMission_LastMission,
        MissionType_MISSION_GUARD as i32
    );
}

#[test]
fn air_cargo_hunt_and_a10_shared_target() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_aircraft_type(
        AircraftType_AIRCRAFT_CARGO as usize,
        AircraftType_AIRCRAFT_CARGO,
        0,
        SpeedType_SPEED_WINGED,
        1,
        10,
        1,
    );
    let cargo = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(cargo, AircraftType_AIRCRAFT_CARGO as usize);
    queue_create(cargo);
    set_map_calc_cell_return(500);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).Class[0] = aircraft_type_ptr(AircraftType_AIRCRAFT_CARGO as usize)
            as *const cnc_reinf_td::TechnoTypeClass;
        (*tt).DesiredNum[0] = 1;
        (*tt).MissionCount = 0;
    }
    assert!(do_reinforcements(tt));
    let r = rec();
    assert_eq!(r.FindDockingBay_Calls, 1);
    assert_eq!(
        r.FindDockingBay_LastStruct,
        StructType_STRUCT_AIRSTRIP as i32
    );
    assert_eq!(r.AssignMission_LastMission, MissionType_MISSION_HUNT as i32);

    // A10 pair: greatest-threat target computed once, shared.
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_aircraft_type(
        AircraftType_AIRCRAFT_A10 as usize,
        AircraftType_AIRCRAFT_A10,
        0,
        SpeedType_SPEED_WINGED,
        0,
        10,
        1,
    );
    let a1 = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(a1, AircraftType_AIRCRAFT_A10 as usize);
    let a2 = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(a2, AircraftType_AIRCRAFT_A10 as usize);
    queue_create(a1);
    queue_create(a2);
    set_map_calc_cell_return(500);
    set_greatest_threat_return(777);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).Class[0] = aircraft_type_ptr(AircraftType_AIRCRAFT_A10 as usize)
            as *const cnc_reinf_td::TechnoTypeClass;
        (*tt).DesiredNum[0] = 2;
        (*tt).MissionCount = 0;
    }
    assert!(do_reinforcements(tt));
    let r = rec();
    assert_eq!(r.GreatestThreat_Calls, 1);
    assert_eq!(r.AssignTarget_Calls, 2);
    assert_eq!(r.AssignTarget_LastTarget, 777);
}

#[test]
fn air_cargo_docking_modern_balance() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_aircraft_type(
        AircraftType_AIRCRAFT_CARGO as usize,
        AircraftType_AIRCRAFT_CARGO,
        0,
        SpeedType_SPEED_WINGED,
        1,
        10,
        1,
    );
    set_map_calc_cell_return(500);
    set_map_cell_bounds(0, 0, 128, 128);
    set_special_modern_balance(true);
    set_docking_coord_return(xy_coord(30000, 1000));
    set_building_as_target_return(4242);
    let building = new_object(3, RTTIType_RTTI_BUILDING);
    set_find_docking_bay_return(building);
    let cargo = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(cargo, AircraftType_AIRCRAFT_CARGO as usize);
    queue_create(cargo);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).Class[0] = aircraft_type_ptr(AircraftType_AIRCRAFT_CARGO as usize)
            as *const cnc_reinf_td::TechnoTypeClass;
        (*tt).DesiredNum[0] = 1;
        (*tt).MissionCount = 1;
        (*tt).MissionList[0].Mission = TeamMissionType_TMISSION_UNLOAD;
    }
    assert!(do_reinforcements(tt));
    assert_eq!(unsafe { (*tt).MissionList[0].Argument }, 4242);
    let r = rec();
    assert_eq!(r.DockingCoord_Calls, 1);
    assert_eq!(r.BuildingAsTarget_Calls, 1);
    // spawn_x = 30000 + (10*1000*75)/(45*10) = 31666 <= border 32896: no delay.
    assert_eq!(r.SetReinfDelay_Calls, 0);
    assert_eq!(r.Unlimbo_LastCoord, xy_coord(31666, 1000));
    assert_eq!(r.Unlimbo_LastDir, DirType_DIR_W as i32);
}

#[test]
fn shipping_gunboat() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_unit_type(
        UnitType_UNIT_GUNBOAT as usize,
        UnitType_UNIT_GUNBOAT,
        0,
        SpeedType_SPEED_TRACK,
        0,
    );
    let boat = new_object(2, RTTIType_RTTI_UNIT);
    set_object_unit_class(boat, UnitType_UNIT_GUNBOAT as usize);
    queue_create(boat);
    set_map_calc_cell_return(600);
    set_map_cell_bounds(10, 20, 128, 128);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).Class[0] =
            unit_type_ptr(UnitType_UNIT_GUNBOAT as usize) as *const cnc_reinf_td::TechnoTypeClass;
        (*tt).DesiredNum[0] = 1;
        (*tt).MissionCount = 1;
    }
    assert!(do_reinforcements(tt));
    assert_eq!(get_is_loaner(boat), 1);
    let r = rec();
    assert_eq!(r.Unlimbo_LastCoord, cell_coord(600));
    assert_eq!(r.Unlimbo_LastDir, DirType_DIR_W as i32);
    assert_eq!(
        r.AssignMission_LastMission,
        MissionType_MISSION_GUARD as i32
    );
    // As_Target(XY_Cell(10-1, Cell_Y(Coord_Cell(0)))) = (1<<12)|9
    assert_eq!(r.AssignDest_LastTarget, 4105);
}

#[test]
fn beach_hover_unlocks_and_unloads() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_unit_type(
        UnitType_UNIT_HOVER as usize,
        UnitType_UNIT_HOVER,
        0,
        SpeedType_SPEED_TRACK,
        1,
    );
    let hover = new_object(2, RTTIType_RTTI_UNIT);
    set_object_unit_class(hover, UnitType_UNIT_HOVER as usize);
    set_is_locked(hover, 1);
    queue_create(hover);
    set_map_calc_cell_return(700);
    set_map_cell_bounds(10, 20, 128, 128);
    let tt = teamtype_new();
    unsafe {
        (*tt).House = HousesType_HOUSE_GOOD;
        (*tt).ClassCount = 1;
        (*tt).Class[0] =
            unit_type_ptr(UnitType_UNIT_HOVER as usize) as *const cnc_reinf_td::TechnoTypeClass;
        (*tt).DesiredNum[0] = 1;
        (*tt).MissionCount = 0;
    }
    assert!(do_reinforcements(tt));
    assert_eq!(get_is_locked(hover), 0);
    let r = rec();
    // edge = XY_Cell(Cell_X(700)=60, 20+128) -> cell 2620
    assert_eq!(r.Unlimbo_LastCoord, cell_coord(2620));
    assert_eq!(
        r.AssignMission_LastMission,
        MissionType_MISSION_UNLOAD as i32
    );
    assert_eq!(r.AssignDest_LastTarget, (1 << 12) | 700);
}

#[test]
fn create_special_east_and_failure() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_EAST);
    set_type(1, 0, SpeedType_SPEED_WINGED, 0, RTTIType_RTTI_INFANTRYTYPE);
    let obj = new_object(0, RTTIType_RTTI_INFANTRY);
    set_object_type_ptr(obj, 1);
    queue_create(obj);
    set_map_calc_cell_return(500);
    assert!(create_special(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        type_ptr(1),
        std::ptr::null(),
        TeamMissionType_TMISSION_NONE,
        0,
    ));
    let r = rec();
    assert_eq!(r.TeamCtor_Calls, 1);
    assert_eq!(r.Unlimbo_LastDir, 2 << 5); // FACING_E via Facing_Dir(source<<1)
                                           // Second call with empty queue fails and deletes the team type.
    assert!(!create_special(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        type_ptr(1),
        std::ptr::null(),
        TeamMissionType_TMISSION_NONE,
        0,
    ));
    assert_eq!(rec().DeleteTeamType_Calls, 1);
}

#[test]
fn create_special_south_hover_scan() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_SOUTH);
    set_type(1, 0, SpeedType_SPEED_WINGED, 0, RTTIType_RTTI_INFANTRYTYPE);
    set_unit_type(
        UnitType_UNIT_HOVER as usize,
        UnitType_UNIT_HOVER,
        0,
        SpeedType_SPEED_TRACK,
        1,
    );
    set_map_calc_cell_return(700);
    set_map_cell_bounds(10, 20, 5, 128);
    set_cell_generally_clear_return(0);
    let inf = new_object(0, RTTIType_RTTI_INFANTRY);
    queue_create(inf);
    let hov = new_object(2, RTTIType_RTTI_UNIT);
    set_object_unit_class(hov, UnitType_UNIT_HOVER as usize);
    queue_create(hov);
    assert!(create_special(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        type_ptr(1),
        std::ptr::null(),
        TeamMissionType_TMISSION_NONE,
        0,
    ));
    let r = rec();
    // Scan x=10..13, first check false each time (short-circuit).
    assert_eq!(r.CellGenerallyClear_Calls, 4);
    // Hover assigned as transport -> beach placement of the hover.
    assert_eq!(r.Unlimbo_LastCoord, cell_coord(2620));
}

#[test]
fn create_air_success_and_failure() {
    let _s = serial();
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_aircraft_type(
        AircraftType_AIRCRAFT_ORCA as usize,
        AircraftType_AIRCRAFT_ORCA,
        0,
        SpeedType_SPEED_WINGED,
        0,
        10,
        1,
    );
    set_map_calc_cell_return(700);
    let j1 = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(j1, AircraftType_AIRCRAFT_ORCA as usize);
    let j2 = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(j2, AircraftType_AIRCRAFT_ORCA as usize);
    queue_create(j1);
    queue_create(j2);
    let n = create_air(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        AircraftType_AIRCRAFT_ORCA,
        2,
        MissionType_MISSION_ATTACK,
        55,
        66,
    );
    assert_eq!(n, 2);
    assert_eq!(get_is_loaner(j1), 1);
    let r = rec();
    assert_eq!(r.AssignDest_Calls, 2);
    assert_eq!(r.AssignDest_LastTarget, 66);
    assert_eq!(r.AssignTarget_Calls, 2);
    assert_eq!(r.AssignTarget_LastTarget, 55);
    assert_eq!(r.Commence_Calls, 2);

    // Unlimbo failure deletes the aircraft and returns the placed count (0).
    record_reset();
    setup_house(SourceType_SOURCE_NORTH);
    set_unlimbo_return(0);
    let j3 = new_object(1, RTTIType_RTTI_AIRCRAFT);
    set_object_aircraft_class(j3, AircraftType_AIRCRAFT_ORCA as usize);
    queue_create(j3);
    let n = create_air(
        house_ptr(HousesType_HOUSE_GOOD as usize),
        AircraftType_AIRCRAFT_ORCA,
        1,
        MissionType_MISSION_ATTACK,
        0,
        0,
    );
    // Shipped TD bug: sub-- from 0 returns -1 on first placement failure.
    assert_eq!(n, -1);
    assert_eq!(rec().DeleteFoot_Calls, 1);
}
