//! `TeamClass` -- `REDALERT/TEAM.CPP`, translated (1431 own live lines shipped).
//! Closure flattened in `cpp/extracted/team/`; base-field hoisting, dropped
//! `~TeamClass`, heap pool, target registry and globals restored by
//! `tools/patch_team_output.py`.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
pub use cnc_support::postfix;
#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::c_void;

fn lc<T>(p: &mut std::cell::LazyCell<T>) -> &mut T {
    std::cell::LazyCell::force_mut(p)
}
pub fn init() {
    unsafe { TeamClass::Init() }
}
/// Shipped `new TeamClass(type, owner)`: heap allocate + Set_Active + ctor.
pub fn team_new(ty: *const TeamTypeClass, owner: *mut HouseClass) -> *mut TeamClass {
    unsafe {
        let p = TeamClass::operator_new_5(0) as *mut TeamClass;
        if !p.is_null() {
            TeamClass::construct_2(p, ty, owner);
        }
        p
    }
}
/// Shipped `delete team`: ~TeamClass + operator delete (pool free).
pub fn team_destroy(ptr: *mut TeamClass) {
    unsafe {
        if !ptr.is_null() {
            TeamClass::destruct(ptr);
            TeamClass::operator_delete(ptr as *mut c_void);
        }
    }
}
pub fn teamtype_new() -> *mut TeamTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<TeamTypeClass>() }));
    unsafe { TeamTypeClass::construct_default(p) };
    p
}
pub fn teamtype_delete(ptr: *mut TeamTypeClass) {
    unsafe {
        if !ptr.is_null() {
            drop(Box::from_raw(ptr));
        }
    }
}
pub fn technotype_new(rtti: RTTIType) -> *mut TechnoTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<TechnoTypeClass>() }));
    unsafe {
        TechnoTypeClass::construct_default(p);
        (*p).IRTTI = rtti;
    }
    p
}
pub fn infantrytype_new() -> *mut InfantryTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<InfantryTypeClass>() }));

    (*p).IRTTI = RTTIType_RTTI_INFANTRYTYPE;
    (*p).Speed = SpeedType_SPEED_NONE;

    p
}
pub fn unittype_new() -> *mut UnitTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<UnitTypeClass>() }));

    (*p).IRTTI = RTTIType_RTTI_UNITTYPE;
    (*p).Speed = SpeedType_SPEED_NONE;

    p
}
pub fn aircrafttype_new() -> *mut AircraftTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<AircraftTypeClass>() }));

    (*p).IRTTI = RTTIType_RTTI_AIRCRAFTTYPE;
    (*p).Speed = SpeedType_SPEED_NONE;

    p
}
pub fn vesseltype_new() -> *mut VesselTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<VesselTypeClass>() }));

    (*p).IRTTI = RTTIType_RTTI_VESSELTYPE;
    (*p).Speed = SpeedType_SPEED_NONE;

    p
}
pub fn buildingtype_new() -> *mut BuildingTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<BuildingTypeClass>() }));

    (*p).IRTTI = RTTIType_RTTI_BUILDINGTYPE;
    (*p).Speed = SpeedType_SPEED_NONE;

    p
}
pub fn weapon_new() -> *mut WeaponTypeClass {
    Box::leak(Box::new(WeaponTypeClass {}))
}
pub fn housetype_new(h: HousesType) -> *mut HouseTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<HouseTypeClass>() }));
    unsafe {
        HouseTypeClass::construct_default(p);
        (*p).House = h;
    }
    p
}
pub fn house_as_pointer(h: HousesType) -> *mut HouseClass {
    unsafe { HouseClass::As_Pointer(h) }
}
pub fn house_pool(i: i32) -> *mut HouseClass {
    unsafe { &raw mut (*lc(&mut *&raw mut CNC_Houses_38))[i as usize] }
}
pub fn trigger_new() -> *mut TriggerClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<TriggerClass>() }));
    unsafe {
        let t: CCPtr_TriggerTypeClass_ = std::mem::zeroed();
        TriggerClass::construct_1(p, &raw const t);
    }
    p
}
pub fn infantry_new(id: i32) -> *mut InfantryClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<InfantryClass>() }));
    unsafe {
        InfantryClass::construct(p, id);
    }
    register_target(p as *mut InfantryClass as *mut ObjectClass);
    p
}
pub fn unit_new(id: i32) -> *mut UnitClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<UnitClass>() }));
    unsafe {
        UnitClass::construct(p, id);
    }
    register_target(p as *mut UnitClass as *mut ObjectClass);
    p
}
pub fn aircraft_new(id: i32) -> *mut AircraftClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<AircraftClass>() }));
    unsafe {
        AircraftClass::construct(p, id);
    }
    register_target(p as *mut AircraftClass as *mut ObjectClass);
    p
}
pub fn vessel_new(id: i32) -> *mut VesselClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<VesselClass>() }));
    unsafe {
        VesselClass::construct(p, id);
    }
    register_target(p as *mut VesselClass as *mut ObjectClass);
    p
}
pub fn building_new(id: i32) -> *mut BuildingClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<BuildingClass>() }));
    unsafe {
        BuildingClass::construct(p, id);
    }
    register_target(p as *mut BuildingClass as *mut ObjectClass);
    p
}
pub fn register_target(obj: *mut ObjectClass) {
    unsafe { CNC_Register_41(obj) }
}
pub fn as_target_cell(cell: i16) -> i32 {
    unsafe { As_Target_38(cell) }
}
pub fn as_target_coord(coord: u32) -> i32 {
    unsafe { As_Target_45(coord) }
}
pub fn as_cell(target: i32) -> i16 {
    unsafe { As_Cell_42(target) }
}
pub fn as_coord(target: i32) -> u32 {
    unsafe { As_Coord_43(target) }
}
pub fn target_legal(target: i32) -> bool {
    unsafe { Target_Legal_41(target) }
}
pub fn as_techno(target: i32) -> *mut TechnoClass {
    unsafe { As_Techno_46(target, true) }
}
pub fn xy_coord(x: i32, y: i32) -> u32 {
    unsafe { XY_Coord_8(x, y) }
}
pub fn xy_cell(x: i32, y: i32) -> i16 {
    unsafe { XY_Cell_11(x, y) }
}
pub fn cell_coord(cell: i16) -> u32 {
    unsafe { Cell_Coord_12(cell) }
}
pub fn coord_cell(coord: u32) -> i16 {
    unsafe { Coord_Cell_13(coord) }
}
pub fn teams_count() -> i32 {
    unsafe { TeamHeap::Count(&raw const (*lc(&mut *&raw mut Teams_31))) }
}
pub fn teams_ptr(i: i32) -> *mut TeamClass {
    unsafe { TeamHeap::Ptr(&raw const (*lc(&mut *&raw mut Teams_31)), i) }
}
pub fn teams_id(p: *const TeamClass) -> i32 {
    unsafe { TeamHeap::ID(&raw const (*lc(&mut *&raw mut Teams_31)), p) }
}
pub fn frame_set(v: i32) {
    unsafe {
        *lc(&mut *&raw mut Frame_16) = v;
    }
}
pub fn frame_get() -> i32 {
    unsafe { *lc(&mut *&raw mut Frame_16) }
}
pub fn game_active_set(v: bool) {
    unsafe {
        *lc(&mut *&raw mut CNC_GameActive_48) = v;
    }
}
pub fn scenario_init_set(v: i32) {
    unsafe {
        *lc(&mut *&raw mut ScenarioInit_18) = v;
    }
}
pub fn session_type_set(v: GameEnum) {
    unsafe {
        (*lc(&mut *&raw mut Session_30)).Type = v;
    }
}
pub fn rule_set(stray: i32, suspend_delay: i32, patrol_time: i32, iron: i32) {
    unsafe {
        let r = lc(&mut *&raw mut Rule_29);
        r.StrayDistance = stray;
        r.SuspendDelay = suspend_delay;
        r.PatrolTime = patrol_time;
        r.IronCurtainDuration = iron;
    }
}
pub fn mission_recruitable_set(m: i32, v: bool) {
    unsafe {
        (*lc(&mut *&raw mut CNC_MissionRecruitable_22))[m as usize] = v;
    }
}
pub fn mission_recruitable_reset() {
    unsafe {
        *lc(&mut *&raw mut CNC_MissionRecruitable_22) = [true; 64];
    }
}
pub fn scen_waypoint_set(i: usize, cell: i16) {
    unsafe {
        (*lc(&mut *&raw mut Scen_28)).Waypoint[i] = cell;
    }
}
pub fn rec_reset() {
    unsafe {
        *lc(&mut *&raw mut CNC_RecN_20) = 0;
    }
}
pub fn rec_count() -> i32 {
    unsafe { *lc(&mut *&raw mut CNC_RecN_20) }
}
pub fn rec_kind(i: usize) -> i32 {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_19))[i].Kind }
}
pub fn rec_obj(i: usize) -> *mut c_void {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_19))[i].Obj }
}
pub fn rec_a(i: usize) -> i32 {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_19))[i].A }
}
pub fn rec_b(i: usize) -> i32 {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_19))[i].B }
}
pub fn map_cell(cell: i16) -> *mut CellClass {
    unsafe { &raw mut (*lc(&mut *&raw mut Map_26)).Cells[((cell as u16) & 0x3FFF) as usize] }
}
pub fn team_form_data(house: i32) -> *mut TeamFormDataStruct {
    unsafe { &raw mut (*lc(&mut *&raw mut TeamFormData_27))[house as usize] }
}
pub fn buildings_register(p: *mut BuildingClass) {
    unsafe {
        let l = lc(&mut *&raw mut Buildings_32);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn buildings_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Buildings_32);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn buildings_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Buildings_32)).N }
}
pub fn buildings_ptr(i: i32) -> *mut BuildingClass {
    unsafe { (*lc(&mut *&raw mut Buildings_32)).P[i as usize] }
}
pub fn infantry_register(p: *mut InfantryClass) {
    unsafe {
        let l = lc(&mut *&raw mut Infantry_33);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn infantry_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Infantry_33);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn infantry_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Infantry_33)).N }
}
pub fn infantry_ptr(i: i32) -> *mut InfantryClass {
    unsafe { (*lc(&mut *&raw mut Infantry_33)).P[i as usize] }
}
pub fn units_register(p: *mut UnitClass) {
    unsafe {
        let l = lc(&mut *&raw mut Units_34);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn units_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Units_34);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn units_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Units_34)).N }
}
pub fn units_ptr(i: i32) -> *mut UnitClass {
    unsafe { (*lc(&mut *&raw mut Units_34)).P[i as usize] }
}
pub fn aircraft_register(p: *mut AircraftClass) {
    unsafe {
        let l = lc(&mut *&raw mut Aircraft_35);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn aircraft_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Aircraft_35);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn aircraft_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Aircraft_35)).N }
}
pub fn aircraft_ptr(i: i32) -> *mut AircraftClass {
    unsafe { (*lc(&mut *&raw mut Aircraft_35)).P[i as usize] }
}
pub fn vessels_register(p: *mut VesselClass) {
    unsafe {
        let l = lc(&mut *&raw mut Vessels_36);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn vessels_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Vessels_36);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn vessels_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Vessels_36)).N }
}
pub fn vessels_ptr(i: i32) -> *mut VesselClass {
    unsafe { (*lc(&mut *&raw mut Vessels_36)).P[i as usize] }
}
pub fn logictriggers_register(p: *mut TriggerClass) {
    unsafe {
        let l = lc(&mut *&raw mut LogicTriggers_37);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn logictriggers_clear() {
    unsafe {
        let l = lc(&mut *&raw mut LogicTriggers_37);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn logictriggers_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut LogicTriggers_37)).N }
}
pub fn logictriggers_ptr(i: i32) -> *mut TriggerClass {
    unsafe { (*lc(&mut *&raw mut LogicTriggers_37)).P[i as usize] }
}
pub fn team_member_first(t: *const TeamClass) -> *mut FootClass {
    unsafe { SmartPtr_FootClass_::to_pmutFootClass(&raw const (*t).Member) }
}
pub const SNAPSHOT_LEN: usize = 24;
/// # Safety: `obj` live.
pub unsafe fn snapshot(obj: *const TeamClass) -> [i64; SNAPSHOT_LEN] {
    let t = &*obj;
    let mut flags: i64 = 0;
    if t.get_IsForcedActive() != 0 {
        flags |= 1;
    }
    if t.get_IsHasBeen() != 0 {
        flags |= 2;
    }
    if t.get_IsFullStrength() != 0 {
        flags |= 4;
    }
    if t.get_IsUnderStrength() != 0 {
        flags |= 8;
    }
    if t.get_IsReforming() != 0 {
        flags |= 16;
    }
    if t.get_IsLagging() != 0 {
        flags |= 32;
    }
    if t.get_IsAltered() != 0 {
        flags |= 64;
    }
    if t.get_JustAltered() != 0 {
        flags |= 128;
    }
    if t.get_IsMoving() != 0 {
        flags |= 256;
    }
    if t.get_IsNextMission() != 0 {
        flags |= 512;
    }
    if t.get_IsLeaveMap() != 0 {
        flags |= 1024;
    }
    if t.get_Suspended() != 0 {
        flags |= 2048;
    }
    if t.IsActive != 0 {
        flags |= 4096;
    }
    let cls = t.Class.Ptr as i64;
    let house = CCPtr_HouseClass_::to_pmutHouseClass(&raw const t.House) as i64;
    let trig = CCPtr_TriggerClass_::to_pmutTriggerClass(&raw const t.Trigger) as i64;
    let member = team_member_first(obj) as i64;
    let mut q: i64 = 0;
    for i in 0..5 {
        q |= (t.Quantity[i] as i64) << (i * 8);
    }
    [
        cls,
        house,
        trig,
        member,
        flags,
        t.Zone as i64,
        t.ClosestMember as i64,
        t.MissionTarget as i64,
        t.Target as i64,
        t.Total as i64,
        t.Risk as i64,
        t.Formation as i64,
        t.CurrentMission as i64,
        q,
        t.RTTI as i64,
        t.ID as i64,
        CDTimerClass_FrameTimerClass_::Value(&raw const t.SuspendTimer) as i64,
        CDTimerClass_FrameTimerClass_::Value(&raw const t.TimeOut) as i64,
        t.SuspendTimer.DelayTime as i64,
        t.TimeOut.DelayTime as i64,
        0,
        0,
        0,
        0,
    ]
}
// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_team_init() {
    init()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_new(
    ty: *const TeamTypeClass,
    owner: *mut HouseClass,
) -> *mut TeamClass {
    team_new(ty, owner)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_destroy(ptr: *mut TeamClass) {
    team_destroy(ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_snapshot(
    obj: *const TeamClass,
    out: *mut i64,
    length: usize,
) -> usize {
    let s = snapshot(obj);
    let n = length.min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = s[i];
    }
    SNAPSHOT_LEN
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_ai(obj: *mut TeamClass) {
    TeamClass::AI(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_add(obj: *mut TeamClass, foot: *mut FootClass) -> i32 {
    TeamClass::Add(obj, foot) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_can_add(
    obj: *const TeamClass,
    foot: *mut FootClass,
    out_index: *mut i32,
) -> i32 {
    let mut idx: i32 = -1;
    let r = TeamClass::Can_Add(obj, foot, &mut idx);
    if !out_index.is_null() {
        *out_index = idx;
    }
    r as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_remove(
    obj: *mut TeamClass,
    foot: *mut FootClass,
    typeindex: i32,
) -> i32 {
    TeamClass::Remove(obj, foot, typeindex) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_detach(obj: *mut TeamClass, target: i32, all: i32) {
    TeamClass::Detach(obj, target, all != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_assign_mission_target(obj: *mut TeamClass, t: i32) {
    TeamClass::Assign_Mission_Target(obj, t)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_took_damage(
    obj: *mut TeamClass,
    foot: *mut FootClass,
    result: i32,
    source: *mut TechnoClass,
) {
    TeamClass::Took_Damage(obj, foot, result as ResultType, source)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_is_leaving_map(obj: *const TeamClass) -> i32 {
    TeamClass::Is_Leaving_Map(obj) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_has_entered_map(obj: *const TeamClass) -> i32 {
    TeamClass::Has_Entered_Map(obj) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_scan_limit(obj: *mut TeamClass) {
    TeamClass::Scan_Limit(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_suspend_teams(priority: i32, house: *const HouseClass) {
    TeamClass::Suspend_Teams(priority, house)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_calc_center(
    obj: *const TeamClass,
    out_center: *mut i32,
    out_close: *mut i32,
) {
    TeamClass::Calc_Center(obj, out_center, out_close)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_is_a_member(obj: *const TeamClass, who: *const c_void) -> i32 {
    TeamClass::Is_A_Member(obj, who) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_force_active(obj: *mut TeamClass) {
    TeamClass::Force_Active(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_is_empty(obj: *const TeamClass) -> i32 {
    TeamClass::Is_Empty(obj) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_member(obj: *const TeamClass) -> *mut FootClass {
    team_member_first(obj)
}
#[no_mangle]
pub extern "C" fn cnc_team_teams_count() -> i32 {
    teams_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teams_ptr(i: i32) -> *mut TeamClass {
    teams_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teams_id(p: *const TeamClass) -> i32 {
    teams_id(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_new() -> *mut TeamTypeClass {
    teamtype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_delete(p: *mut TeamTypeClass) {
    teamtype_delete(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_set_mission(
    p: *mut TeamTypeClass,
    i: i32,
    mission: i32,
    value: i32,
) {
    (*p).MissionList[i as usize].Mission = mission as TeamMissionType;
    (*p).MissionList[i as usize].Data.Value = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_set_member(
    p: *mut TeamTypeClass,
    i: i32,
    qty: i32,
    cls: *const TechnoTypeClass,
) {
    (*p).Members[i as usize].Quantity = qty;
    (*p).Members[i as usize].Class = cls;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_set_trigger_type(
    p: *mut TeamTypeClass,
    t: *mut TriggerTypeClass,
) {
    (*p).Trigger.Ptr = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_trigger_type(
    p: *const TeamTypeClass,
) -> *mut TriggerTypeClass {
    (*p).Trigger.Ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_new(kind: i32, id: i32) -> *mut FootClass {
    match kind {
        13 => infantry_new(id) as *mut FootClass,
        28 => unit_new(id) as *mut FootClass,
        1 => aircraft_new(id) as *mut FootClass,
        30 => vessel_new(id) as *mut FootClass,
        _ => infantry_new(id) as *mut FootClass,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_building_new(id: i32) -> *mut BuildingClass {
    building_new(id)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_technotype_new(rtti: i32) -> *mut TechnoTypeClass {
    technotype_new(rtti as RTTIType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_infantrytype_new() -> *mut InfantryTypeClass {
    infantrytype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_unittype_new() -> *mut UnitTypeClass {
    unittype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_aircrafttype_new() -> *mut AircraftTypeClass {
    aircrafttype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_vesseltype_new() -> *mut VesselTypeClass {
    vesseltype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_buildingtype_new() -> *mut BuildingTypeClass {
    buildingtype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_weapon_new() -> *mut WeaponTypeClass {
    weapon_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_housetype_new(h: i32) -> *mut HouseTypeClass {
    housetype_new(h as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_house_as_pointer(h: i32) -> *mut HouseClass {
    house_as_pointer(h as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_house_pool(i: i32) -> *mut HouseClass {
    house_pool(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_trigger_new() -> *mut TriggerClass {
    trigger_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_register_target(obj: *mut c_void) {
    register_target(obj as *mut ObjectClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_as_target_cell(cell: i32) -> i32 {
    as_target_cell(cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_as_target_coord(coord: u32) -> i32 {
    as_target_coord(coord)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_as_cell(target: i32) -> i32 {
    as_cell(target) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_as_coord(target: i32) -> u32 {
    as_coord(target)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_target_legal(target: i32) -> i32 {
    target_legal(target) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_as_techno(target: i32) -> *mut TechnoClass {
    as_techno(target)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_xy_coord(x: i32, y: i32) -> u32 {
    xy_coord(x, y)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_xy_cell(x: i32, y: i32) -> i32 {
    xy_cell(x, y) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_cell_coord(cell: i32) -> u32 {
    cell_coord(cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_coord_cell(coord: u32) -> i32 {
    coord_cell(coord) as i32
}
#[no_mangle]
pub extern "C" fn cnc_team_frame_set(v: i32) {
    frame_set(v)
}
#[no_mangle]
pub extern "C" fn cnc_team_frame_get() -> i32 {
    frame_get()
}
#[no_mangle]
pub extern "C" fn cnc_team_game_active_set(v: i32) {
    game_active_set(v != 0)
}
#[no_mangle]
pub extern "C" fn cnc_team_scenario_init_set(v: i32) {
    scenario_init_set(v)
}
#[no_mangle]
pub extern "C" fn cnc_team_session_type_set(v: i32) {
    session_type_set(v as GameEnum)
}
#[no_mangle]
pub extern "C" fn cnc_team_rule_set(stray: i32, sd: i32, patrol: i32, iron: i32) {
    rule_set(stray, sd, patrol, iron)
}
#[no_mangle]
pub extern "C" fn cnc_team_mission_recruitable_set(m: i32, v: i32) {
    mission_recruitable_set(m, v != 0)
}
#[no_mangle]
pub extern "C" fn cnc_team_mission_recruitable_reset() {
    mission_recruitable_reset()
}
#[no_mangle]
pub extern "C" fn cnc_team_scen_waypoint_set(i: i32, cell: i32) {
    scen_waypoint_set(i as usize, cell as i16)
}
#[no_mangle]
pub extern "C" fn cnc_team_rec_reset() {
    rec_reset()
}
#[no_mangle]
pub extern "C" fn cnc_team_rec_count() -> i32 {
    rec_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_rec_kind(i: i32) -> i32 {
    rec_kind(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_rec_obj(i: i32) -> *mut c_void {
    rec_obj(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_rec_a(i: i32) -> i32 {
    rec_a(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_rec_b(i: i32) -> i32 {
    rec_b(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_map_cell(cell: i32) -> *mut CellClass {
    map_cell(cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_form_data(house: i32) -> *mut TeamFormDataStruct {
    team_form_data(house)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_buildings_register(p: *mut BuildingClass) {
    buildings_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_buildings_clear() {
    buildings_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_buildings_count() -> i32 {
    buildings_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_buildings_ptr(i: i32) -> *mut BuildingClass {
    buildings_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_infantry_register(p: *mut InfantryClass) {
    infantry_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_infantry_clear() {
    infantry_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_infantry_count() -> i32 {
    infantry_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_infantry_ptr(i: i32) -> *mut InfantryClass {
    infantry_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_units_register(p: *mut UnitClass) {
    units_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_units_clear() {
    units_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_units_count() -> i32 {
    units_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_units_ptr(i: i32) -> *mut UnitClass {
    units_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_aircraft_register(p: *mut AircraftClass) {
    aircraft_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_aircraft_clear() {
    aircraft_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_aircraft_count() -> i32 {
    aircraft_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_aircraft_ptr(i: i32) -> *mut AircraftClass {
    aircraft_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_vessels_register(p: *mut VesselClass) {
    vessels_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_vessels_clear() {
    vessels_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_vessels_count() -> i32 {
    vessels_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_vessels_ptr(i: i32) -> *mut VesselClass {
    vessels_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_logictriggers_register(p: *mut TriggerClass) {
    logictriggers_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_logictriggers_clear() {
    logictriggers_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_logictriggers_count() -> i32 {
    logictriggers_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_logictriggers_ptr(i: i32) -> *mut TriggerClass {
    logictriggers_ptr(i)
}
// -- field setters/getters for harness (C++ side uses direct fields) ----------
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_member(p: *mut FootClass) -> *mut FootClass {
    (*p).Member
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_id(p: *const FootClass) -> i32 {
    (*p).ID
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_rtti(p: *const FootClass) -> i32 {
    (*p).RTTI as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_coord(p: *const FootClass) -> u32 {
    (*p).Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_mission(p: *const FootClass) -> i32 {
    (*p).Mission as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_tarcom(p: *const FootClass) -> i32 {
    (*p).TarCom
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_navcom(p: *const FootClass) -> i32 {
    (*p).NavCom
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_is_initiated(p: *const FootClass) -> i32 {
    (*p).IsInitiated as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_group(p: *const FootClass) -> i32 {
    (*p).Group
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_xoff(p: *const FootClass) -> i32 {
    (*p).XFormOffset
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_yoff(p: *const FootClass) -> i32 {
    (*p).YFormOffset
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_is_formation_move(p: *const FootClass) -> i32 {
    (*p).IsFormationMove as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_iron(p: *const FootClass) -> i32 {
    (*p).IronCurtainCountDown
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_is_scan_limited(p: *const FootClass) -> i32 {
    (*p).IsScanLimited as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_coord(p: *mut FootClass, v: u32) {
    (*p).Coord = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_strength(p: *mut FootClass, v: i32) {
    (*p).Strength = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_active(p: *mut FootClass, v: i32) {
    (*p).IsActive = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_limbo(p: *mut FootClass, v: i32) {
    (*p).IsInLimbo = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_locked(p: *mut FootClass, v: i32) {
    (*p).IsLocked = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_house(p: *mut FootClass, h: *mut HouseClass) {
    (*p).House.Ptr = h;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_typeptr(p: *mut FootClass, t: *const TechnoTypeClass) {
    (*p).TypePtr = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_mission(p: *mut FootClass, v: i32) {
    (*p).Mission = v as MissionType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_tarcom(p: *mut FootClass, v: i32) {
    (*p).TarCom = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_navcom(p: *mut FootClass, v: i32) {
    (*p).NavCom = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_riskval(p: *mut FootClass, v: i32) {
    (*p).RiskVal = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_ammo(p: *mut FootClass, v: i32) {
    (*p).Ammo = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_inradio(p: *mut FootClass, v: i32) {
    (*p).InRadio = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_weapon(p: *mut FootClass, v: i32) {
    (*p).WeaponEquipped = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_greatest(p: *mut FootClass, v: i32) {
    (*p).GreatestThreatVal = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_canenter(p: *mut FootClass, v: i32) {
    (*p).CanEnterResult = v as MoveType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_safety(p: *mut FootClass, v: i32) {
    (*p).SafetyCell = v as i16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_adjust(p: *mut FootClass, v: i32) {
    (*p).AdjustDestCell = v as i16;
    (*p).HasAdjustDest = true;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_attached(p: *mut FootClass, v: *mut FootClass) {
    (*p).Attached = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_owner(p: *mut FootClass, v: i32) {
    (*p).OwnerHouse = v as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_next(p: *mut FootClass, v: *mut c_void) {
    (*p).Next = v as *mut ObjectClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_foot_set_initiated(p: *mut FootClass, v: i32) {
    (*p).IsInitiated = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_infantry_set_type(p: *mut InfantryClass, v: i32) {
    (*p).Type = v as InfantryType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_unit_set_type(p: *mut UnitClass, v: i32) {
    (*p).Type = v as UnitType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_vessel_set_type(p: *mut VesselClass, v: i32) {
    (*p).Type = v as VesselType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_building_set_type(p: *mut BuildingClass, v: i32) {
    (*p).Type = v as StructType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_infantry_set_class(
    p: *mut InfantryClass,
    t: *const InfantryTypeClass,
) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_unit_set_class(p: *mut UnitClass, t: *const UnitTypeClass) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_aircraft_set_class(
    p: *mut AircraftClass,
    t: *const AircraftTypeClass,
) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_vessel_set_class(p: *mut VesselClass, t: *const VesselTypeClass) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_building_set_class(
    p: *mut BuildingClass,
    t: *const BuildingTypeClass,
) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_aircraft_set_height(p: *mut AircraftClass, v: i32) {
    (*p).Height = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_technotype_set_weapon(
    p: *mut TechnoTypeClass,
    w: *mut WeaponTypeClass,
) {
    (*p).PrimaryWeapon = w;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_technotype_set_speed(p: *mut TechnoTypeClass, v: i32) {
    (*p).Speed = v as SpeedType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_technotype_set_maxspeed(p: *mut TechnoTypeClass, v: i32) {
    (*p).MaxSpeed = v as MPHType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_technotype_set_threatrange(p: *mut TechnoTypeClass, v: i32) {
    (*p).ThreatRange = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_technotype_set_maxpass(p: *mut TechnoTypeClass, v: i32) {
    (*p).MaxPassengersVal = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_infantrytype_set_dog(p: *mut InfantryTypeClass, v: i32) {
    (*p).IsDog = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_aircrafttype_set_fixedwing(p: *mut AircraftTypeClass, v: i32) {
    (*p).IsFixedWing = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_active(p: *mut TeamTypeClass, v: i32) {
    (*p).IsActive = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_suicide(p: *mut TeamTypeClass, v: i32) {
    (*p).IsSuicide = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_reinforcable(p: *mut TeamTypeClass, v: i32) {
    (*p).IsReinforcable = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_priority(p: *mut TeamTypeClass, v: i32) {
    (*p).RecruitPriority = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_house(p: *mut TeamTypeClass, v: i32) {
    (*p).House = v as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_origin(p: *mut TeamTypeClass, v: i32) {
    (*p).Origin = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_classcount(p: *mut TeamTypeClass, v: i32) {
    (*p).ClassCount = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_set_missioncount(p: *mut TeamTypeClass, v: i32) {
    (*p).MissionCount = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_teamtype_number(p: *const TeamTypeClass) -> i32 {
    (*p).Number
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_house_set_class(p: *mut HouseClass, t: *const HouseTypeClass) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_house_set_human(p: *mut HouseClass, v: i32) {
    (*p).IsHuman = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_house_set_player(p: *mut HouseClass, v: i32) {
    (*p).IsPlayerControl = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_house_set_ally(p: *mut HouseClass, v: i32) {
    (*p).AllyFlag = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_trigger_set_attachcount(p: *mut TriggerClass, v: i32) {
    (*p).AttachCount = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_trigger_set_spring(p: *mut TriggerClass, v: i32) {
    (*p).SpringResult = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_trigger_set_target(p: *mut TriggerClass, v: i32) {
    (*p).TargetVal = v;
}
/// `sizeof(TeamClass)` on the Rust side.
///
/// The Rust struct is flattened without the C++ vptr, so it is exactly
/// `sizeof(void *)` smaller than the C++ `sizeof(TeamClass)` the harness
/// measures. `TEAM.H`'s twelve flag members share one packed `Bits: u32`
/// word, so every field after the flags sits at its shipped offset
/// (relative to the missing vptr); a translator regression that gave each
/// flag its own `u32` would inflate the struct by 44 bytes.
#[no_mangle]
pub extern "C" fn cnc_team_struct_size() -> usize {
    std::mem::size_of::<TeamClass>()
}

/// Byte offset of a named `TeamClass` field on the Rust side (index:
/// 0 Class, 1 House, 2 Bits, 3 Zone, 4 Total). The harness compares
/// each against the C++ `offsetof` minus `sizeof(void *)`.
#[no_mangle]
pub extern "C" fn cnc_team_field_offset(field: i32) -> usize {
    match field {
        0 => std::mem::offset_of!(TeamClass, Class),
        1 => std::mem::offset_of!(TeamClass, House),
        2 => std::mem::offset_of!(TeamClass, Bits),
        3 => std::mem::offset_of!(TeamClass, Zone),
        4 => std::mem::offset_of!(TeamClass, Total),
        _ => usize::MAX,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_flags(p: *mut TeamClass, mask: i64) {
    (*p).set_IsForcedActive((mask & 1 != 0) as u32);
    (*p).set_IsHasBeen((mask & 2 != 0) as u32);
    (*p).set_IsFullStrength((mask & 4 != 0) as u32);
    (*p).set_IsUnderStrength((mask & 8 != 0) as u32);
    (*p).set_IsReforming((mask & 16 != 0) as u32);
    (*p).set_IsLagging((mask & 32 != 0) as u32);
    (*p).set_IsAltered((mask & 64 != 0) as u32);
    (*p).set_JustAltered((mask & 128 != 0) as u32);
    (*p).set_IsMoving((mask & 256 != 0) as u32);
    (*p).set_IsNextMission((mask & 512 != 0) as u32);
    (*p).set_IsLeaveMap((mask & 1024 != 0) as u32);
    (*p).set_Suspended((mask & 2048 != 0) as u32);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_zone(p: *mut TeamClass, v: i32) {
    (*p).Zone = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_target(p: *mut TeamClass, v: i32) {
    (*p).Target = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_mission_target(p: *mut TeamClass, v: i32) {
    (*p).MissionTarget = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_closest(p: *mut TeamClass, v: i32) {
    (*p).ClosestMember = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_current_mission(p: *mut TeamClass, v: i32) {
    (*p).CurrentMission = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_formation(p: *mut TeamClass, v: i32) {
    (*p).Formation = v as FormationType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_suspend_timer(p: *mut TeamClass, delay: u32) {
    let f = frame_get() as u32;
    (*p).SuspendTimer.DelayTime = delay;
    (*p).SuspendTimer.Started = f;
    (*p).SuspendTimer.WasStarted = true;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_timeout(p: *mut TeamClass, delay: u32) {
    let f = frame_get() as u32;
    (*p).TimeOut.DelayTime = delay;
    (*p).TimeOut.Started = f;
    (*p).TimeOut.WasStarted = true;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_set_trigger(p: *mut TeamClass, t: *mut TriggerClass) {
    (*p).Trigger.Ptr = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_trigger(p: *const TeamClass) -> *mut TriggerClass {
    (*p).Trigger.Ptr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_cell_set_ttype(cell: i32, v: i32) {
    (*map_cell(cell as i16)).TType = v as TemplateType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_cell_set_obj(cell: i32, v: *mut c_void) {
    (*map_cell(cell as i16)).Obj = v as *mut ObjectClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_cell_set_bldg(cell: i32, v: *mut BuildingClass) {
    (*map_cell(cell as i16)).Bldg = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_cell_set_threat(cell: i32, v: i32) {
    (*map_cell(cell as i16)).ThreatVal = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_cell_set_inradar(cell: i32, v: i32) {
    (*map_cell(cell as i16)).InRadarVal = v != 0;
}
#[no_mangle]
pub extern "C" fn cnc_team_map_clear() {
    unsafe {
        let m = lc(&mut *&raw mut Map_26);
        for c in m.Cells.iter_mut() {
            *c = std::mem::zeroed();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_form_speed(house: i32, group: i32) -> i32 {
    (*team_form_data(house)).TeamSpeed[group as usize] as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_form_maxspeed(house: i32, group: i32) -> i32 {
    (*team_form_data(house)).TeamMaxSpeed[group as usize] as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_team_form_clear() {
    unsafe {
        *lc(&mut *&raw mut TeamFormData_27) = std::mem::zeroed();
    }
}
#[no_mangle]
pub extern "C" fn cnc_team_target_reg_clear() {
    unsafe {
        **lc(&mut *&raw mut CNC_TargetReg_40) = [std::ptr::null_mut(); 32768];
    }
}
pub fn map_clear() {
    unsafe {
        let m = lc(&mut *&raw mut Map_26);
        for c in m.Cells.iter_mut() {
            *c = std::mem::zeroed();
        }
    }
}
pub fn target_reg_clear() {
    unsafe {
        **lc(&mut *&raw mut CNC_TargetReg_40) = [std::ptr::null_mut(); 32768];
    }
}
pub fn team_form_clear() {
    unsafe {
        *lc(&mut *&raw mut TeamFormData_27) = std::mem::zeroed();
    }
}
