//! `TeamClass` -- `TIBERIANDAWN/TEAM.CPP`, translated (1995 TD team AI).
//! Closure flattened in `cpp/extracted/team_td/`; base-field hoisting,
//! dropped `~TeamClass`, heap pool, target registry (TD TARGET encoding:
//! u16, kind<<12) and globals restored by `tools/patch_team_td_output.py`.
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
        let p = TeamClass::operator_new(0) as *mut TeamClass;
        if !p.is_null() {
            TeamClass::construct_1(p, ty, owner);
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
    (*p).Primary = WeaponType_WEAPON_NONE;
    (*p).IRTTI = RTTIType_RTTI_INFANTRYTYPE;
    p
}
pub fn unittype_new() -> *mut UnitTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<UnitTypeClass>() }));
    (*p).Primary = WeaponType_WEAPON_NONE;
    (*p).IRTTI = RTTIType_RTTI_UNITTYPE;
    p
}
pub fn aircrafttype_new() -> *mut AircraftTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<AircraftTypeClass>() }));
    (*p).Primary = WeaponType_WEAPON_NONE;
    (*p).IRTTI = RTTIType_RTTI_AIRCRAFTTYPE;
    p
}
pub fn buildingtype_new() -> *mut BuildingTypeClass {
    let p = Box::leak(Box::new(unsafe { std::mem::zeroed::<BuildingTypeClass>() }));
    (*p).Primary = WeaponType_WEAPON_NONE;
    (*p).IRTTI = RTTIType_RTTI_BUILDINGTYPE;
    p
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
    unsafe { &raw mut (*lc(&mut *&raw mut CNC_Houses_40))[i as usize] }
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
pub fn as_target_cell(cell: i16) -> u16 {
    unsafe { As_Target_36(cell) }
}
pub fn as_target_coord(coord: u32) -> u16 {
    unsafe { As_Target_45(coord) }
}
pub fn as_cell(target: u16) -> i16 {
    unsafe { As_Cell_39(target) }
}
pub fn as_coord(target: u16) -> u32 {
    unsafe { As_Coord_43(target) }
}
pub fn target_legal(target: u16) -> bool {
    unsafe { Target_Legal_35(target) }
}
pub fn as_techno(target: u16) -> *mut TechnoClass {
    unsafe { As_Techno_38(target, true) }
}
pub fn xy_coord(x: i32, y: i32) -> u32 {
    unsafe { XY_Coord_9(x, y) }
}
pub fn xy_cell(x: i32, y: i32) -> i16 {
    unsafe { XY_Cell_12(x, y) }
}
pub fn cell_coord(cell: i16) -> u32 {
    unsafe { Cell_Coord_13(cell) }
}
pub fn coord_cell(coord: u32) -> i16 {
    unsafe { Coord_Cell_14(coord) }
}
pub fn teams_count() -> i32 {
    unsafe { TeamHeap::Count(&raw const (*lc(&mut *&raw mut Teams_27))) }
}
pub fn teams_ptr(i: i32) -> *mut TeamClass {
    unsafe { TeamHeap::Ptr(&raw const (*lc(&mut *&raw mut Teams_27)), i) }
}
pub fn teams_id(p: *const TeamClass) -> i32 {
    unsafe { TeamHeap::ID(&raw const (*lc(&mut *&raw mut Teams_27)), p) }
}
pub fn teamtypes_clear() {
    unsafe {
        let h = lc(&mut *&raw mut TeamTypes_28);
        h.N = 0;
        for r in h.Regs.iter_mut() {
            *r = std::ptr::null_mut();
        }
    }
}
pub fn teamtypes_register(p: *mut TeamTypeClass) {
    unsafe { TeamTypeHeap::Register(&raw mut (*lc(&mut *&raw mut TeamTypes_28)), p) }
}
pub fn teamtypes_id(p: *const TeamTypeClass) -> i32 {
    unsafe { TeamTypeHeap::ID(&raw const (*lc(&mut *&raw mut TeamTypes_28)), p) }
}
pub fn team_number(i: i32) -> i32 {
    unsafe { (*Number_32_get_mut())[i as usize] as i32 }
}
pub fn team_success(i: i32) -> i32 {
    unsafe { (*Success_33_get_mut())[i as usize] as i32 }
}
pub fn team_success_set(i: i32, v: i32) {
    unsafe { (*Success_33_get_mut())[i as usize] = v as u8 }
}
pub fn frame_set(v: i32) {
    unsafe {
        *lc(&mut *&raw mut Frame_18) = v;
    }
}
pub fn frame_get() -> i32 {
    unsafe { *lc(&mut *&raw mut Frame_18) }
}
pub fn game_active_set(v: bool) {
    unsafe {
        *lc(&mut *&raw mut CNC_GameActive_48) = v;
    }
}
pub fn scenario_init_set(v: i32) {
    unsafe {
        *lc(&mut *&raw mut ScenarioInit_20) = v;
    }
}
pub fn waypoint_set(i: usize, cell: i16) {
    unsafe {
        (*lc(&mut *&raw mut Waypoint_21))[i] = cell;
    }
}
pub fn rec_reset() {
    unsafe {
        *lc(&mut *&raw mut CNC_RecN_23) = 0;
    }
}
pub fn rec_count() -> i32 {
    unsafe { *lc(&mut *&raw mut CNC_RecN_23) }
}
pub fn rec_kind(i: usize) -> i32 {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_22))[i].Kind }
}
pub fn rec_obj(i: usize) -> *mut c_void {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_22))[i].Obj }
}
pub fn rec_a(i: usize) -> i32 {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_22))[i].A }
}
pub fn rec_b(i: usize) -> i32 {
    unsafe { (*lc(&mut *&raw mut CNC_Rec_22))[i].B }
}
pub fn map_cell(cell: i16) -> *mut CellClass {
    unsafe { &raw mut (*lc(&mut *&raw mut Map_26)).Cells[((cell as u16) & 0x3FFF) as usize] }
}
pub fn buildings_register(p: *mut BuildingClass) {
    unsafe {
        let l = lc(&mut *&raw mut Buildings_29);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn buildings_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Buildings_29);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn buildings_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Buildings_29)).N }
}
pub fn buildings_ptr(i: i32) -> *mut BuildingClass {
    unsafe { (*lc(&mut *&raw mut Buildings_29)).P[i as usize] }
}
pub fn infantry_register(p: *mut InfantryClass) {
    unsafe {
        let l = lc(&mut *&raw mut Infantry_30);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn infantry_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Infantry_30);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn infantry_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Infantry_30)).N }
}
pub fn infantry_ptr(i: i32) -> *mut InfantryClass {
    unsafe { (*lc(&mut *&raw mut Infantry_30)).P[i as usize] }
}
pub fn units_register(p: *mut UnitClass) {
    unsafe {
        let l = lc(&mut *&raw mut Units_31);
        l.P[l.N as usize] = p;
        l.N += 1;
    }
}
pub fn units_clear() {
    unsafe {
        let l = lc(&mut *&raw mut Units_31);
        l.N = 0;
        for i in 0..64 {
            l.P[i] = std::ptr::null_mut();
        }
    }
}
pub fn units_count() -> i32 {
    unsafe { (*lc(&mut *&raw mut Units_31)).N }
}
pub fn units_ptr(i: i32) -> *mut UnitClass {
    unsafe { (*lc(&mut *&raw mut Units_31)).P[i as usize] }
}
pub fn team_member_first(t: *const TeamClass) -> *mut FootClass {
    unsafe { (*t).Member }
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
    if t.get_IsMoving() != 0 {
        flags |= 256;
    }
    if t.get_IsNextMission() != 0 {
        flags |= 512;
    }
    if t.get_Suspended() != 0 {
        flags |= 2048;
    }
    if t.IsActive != 0 {
        flags |= 4096;
    }
    let cls = t.Class as i64;
    let house = t.House as i64;
    let member = t.Member as i64;
    let mut q: i64 = 0;
    for i in 0..5 {
        q |= (t.Quantity[i] as i64) << (i * 8);
    }
    [
        cls,
        house,
        0,
        member,
        flags,
        t.Center as i64,
        t.ObjectiveCenter as i64,
        t.MissionTarget as i64,
        t.Target as i64,
        t.Total as i64,
        t.Risk as i64,
        0,
        t.CurrentMission as i64,
        q,
        t.RTTI as i64,
        t.ID as i64,
        TCountDownTimerClass::Time(&raw const t.SuspendTimer) as i64,
        TCountDownTimerClass::Time(&raw const t.TimeOut) as i64,
        t.SuspendTimer.DelayTime as i64,
        t.TimeOut.DelayTime as i64,
        0,
        0,
        0,
        0,
    ]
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
        **lc(&mut *&raw mut CNC_TargetReg_47) = [std::ptr::null_mut(); 131072];
    }
}
// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_team_td_init() {
    init()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_new(
    ty: *const TeamTypeClass,
    owner: *mut HouseClass,
) -> *mut TeamClass {
    team_new(ty, owner)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_destroy(ptr: *mut TeamClass) {
    team_destroy(ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_snapshot(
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
pub unsafe extern "C" fn cnc_team_td_ai(obj: *mut TeamClass) {
    TeamClass::AI(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_add(obj: *mut TeamClass, foot: *mut FootClass) -> i32 {
    TeamClass::Add(obj, foot, -1) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_remove(
    obj: *mut TeamClass,
    foot: *mut FootClass,
    typeindex: i32,
) -> i32 {
    TeamClass::Remove(obj, foot, typeindex) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_detach(obj: *mut TeamClass, target: u32, all: i32) {
    TeamClass::Detach(obj, target as u16, all != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_assign_mission_target(obj: *mut TeamClass, t: u32) {
    TeamClass::Assign_Mission_Target(obj, t as u16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_took_damage(
    obj: *mut TeamClass,
    foot: *mut FootClass,
    result: i32,
    source: *mut TechnoClass,
) {
    TeamClass::Took_Damage(obj, foot, result as ResultType, source)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_suspend_teams(priority: i32) {
    TeamClass::Suspend_Teams(priority)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_calc_center(
    obj: *const TeamClass,
    out_center: *mut i16,
    out_close: *mut i16,
) {
    TeamClass::Calc_Center(obj, out_center, out_close)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_is_a_member(obj: *const TeamClass, who: *const c_void) -> i32 {
    TeamClass::Is_A_Member(obj, who) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_force_active(obj: *mut TeamClass) {
    TeamClass::Force_Active(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_member(obj: *const TeamClass) -> *mut FootClass {
    team_member_first(obj)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_teams_count() -> i32 {
    teams_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teams_ptr(i: i32) -> *mut TeamClass {
    teams_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teams_id(p: *const TeamClass) -> i32 {
    teams_id(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtypes_register(p: *mut TeamTypeClass) {
    teamtypes_register(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtypes_id(p: *const TeamTypeClass) -> i32 {
    teamtypes_id(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtypes_clear() {
    unsafe {
        let h = lc(&mut *&raw mut TeamTypes_28);
        h.N = 0;
        for r in h.Regs.iter_mut() {
            *r = std::ptr::null_mut();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_number(i: i32) -> i32 {
    team_number(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_success(i: i32) -> i32 {
    team_success(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_success_set(i: i32, v: i32) {
    team_success_set(i, v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_new() -> *mut TeamTypeClass {
    teamtype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_delete(p: *mut TeamTypeClass) {
    teamtype_delete(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_mission(
    p: *mut TeamTypeClass,
    i: i32,
    mission: i32,
    argument: i32,
) {
    (*p).MissionList[i as usize].Mission = mission as TeamMissionType;
    (*p).MissionList[i as usize].Argument = argument;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_member(
    p: *mut TeamTypeClass,
    i: i32,
    desired: i32,
    cls: *const TechnoTypeClass,
) {
    (*p).DesiredNum[i as usize] = desired as u8;
    (*p).Class[i as usize] = cls;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_new(kind: i32, id: i32) -> *mut FootClass {
    match kind {
        1 => infantry_new(id) as *mut FootClass,
        3 => unit_new(id) as *mut FootClass,
        5 => aircraft_new(id) as *mut FootClass,
        _ => infantry_new(id) as *mut FootClass,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_building_new(id: i32) -> *mut BuildingClass {
    building_new(id)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_technotype_new(rtti: i32) -> *mut TechnoTypeClass {
    technotype_new(rtti as RTTIType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_infantrytype_new() -> *mut InfantryTypeClass {
    infantrytype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_unittype_new() -> *mut UnitTypeClass {
    unittype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_aircrafttype_new() -> *mut AircraftTypeClass {
    aircrafttype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_buildingtype_new() -> *mut BuildingTypeClass {
    buildingtype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_housetype_new(h: i32) -> *mut HouseTypeClass {
    housetype_new(h as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_house_as_pointer(h: i32) -> *mut HouseClass {
    house_as_pointer(h as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_house_pool(i: i32) -> *mut HouseClass {
    house_pool(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_register_target(obj: *mut c_void) {
    register_target(obj as *mut ObjectClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_as_target_cell(cell: i32) -> u32 {
    as_target_cell(cell as i16) as u32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_as_target_coord(coord: u32) -> u32 {
    as_target_coord(coord) as u32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_as_cell(target: u32) -> i32 {
    as_cell(target as u16) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_as_coord(target: u32) -> u32 {
    as_coord(target as u16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_target_legal(target: u32) -> i32 {
    target_legal(target as u16) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_as_techno(target: u32) -> *mut TechnoClass {
    as_techno(target as u16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_xy_coord(x: i32, y: i32) -> u32 {
    xy_coord(x, y)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_xy_cell(x: i32, y: i32) -> i32 {
    xy_cell(x, y) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_cell_coord(cell: i32) -> u32 {
    cell_coord(cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_coord_cell(coord: u32) -> i32 {
    coord_cell(coord) as i32
}
#[no_mangle]
pub extern "C" fn cnc_team_td_frame_set(v: i32) {
    frame_set(v)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_frame_get() -> i32 {
    frame_get()
}
#[no_mangle]
pub extern "C" fn cnc_team_td_game_active_set(v: i32) {
    game_active_set(v != 0)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_scenario_init_set(v: i32) {
    scenario_init_set(v)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_waypoint_set(i: i32, cell: i32) {
    waypoint_set(i as usize, cell as i16)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_rec_reset() {
    rec_reset()
}
#[no_mangle]
pub extern "C" fn cnc_team_td_rec_count() -> i32 {
    rec_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_rec_kind(i: i32) -> i32 {
    rec_kind(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_rec_obj(i: i32) -> *mut c_void {
    rec_obj(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_rec_a(i: i32) -> i32 {
    rec_a(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_rec_b(i: i32) -> i32 {
    rec_b(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_map_cell(cell: i32) -> *mut CellClass {
    map_cell(cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_buildings_register(p: *mut BuildingClass) {
    buildings_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_buildings_clear() {
    buildings_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_td_buildings_count() -> i32 {
    buildings_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_buildings_ptr(i: i32) -> *mut BuildingClass {
    buildings_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_infantry_register(p: *mut InfantryClass) {
    infantry_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_infantry_clear() {
    infantry_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_td_infantry_count() -> i32 {
    infantry_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_infantry_ptr(i: i32) -> *mut InfantryClass {
    infantry_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_units_register(p: *mut UnitClass) {
    units_register(p)
}
#[no_mangle]
pub extern "C" fn cnc_team_td_units_clear() {
    units_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_td_units_count() -> i32 {
    units_count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_units_ptr(i: i32) -> *mut UnitClass {
    units_ptr(i)
}
// -- field setters/getters for harness (C++ side uses direct fields) ----------
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_member(p: *mut FootClass) -> *mut FootClass {
    (*p).Member
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_id(p: *const FootClass) -> i32 {
    (*p).ID
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_rtti(p: *const FootClass) -> i32 {
    (*p).RTTI as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_coord(p: *const FootClass) -> u32 {
    (*p).Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_mission(p: *const FootClass) -> i32 {
    (*p).Mission as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_tarcom(p: *const FootClass) -> i32 {
    (*p).TarCom as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_navcom(p: *const FootClass) -> i32 {
    (*p).NavCom as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_is_initiated(p: *const FootClass) -> i32 {
    (*p).IsInitiated as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_coord(p: *mut FootClass, v: u32) {
    (*p).Coord = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_strength(p: *mut FootClass, v: i32) {
    (*p).Strength = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_active(p: *mut FootClass, v: i32) {
    (*p).IsActive = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_limbo(p: *mut FootClass, v: i32) {
    (*p).IsInLimbo = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_house(p: *mut FootClass, h: *mut HouseClass) {
    (*p).House = h;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_typeptr(
    p: *mut FootClass,
    t: *const TechnoTypeClass,
) {
    (*p).TypePtr = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_mission(p: *mut FootClass, v: i32) {
    (*p).Mission = v as MissionType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_tarcom(p: *mut FootClass, v: u32) {
    (*p).TarCom = v as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_navcom(p: *mut FootClass, v: u32) {
    (*p).NavCom = v as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_riskval(p: *mut FootClass, v: i32) {
    (*p).RiskVal = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_inradio(p: *mut FootClass, v: i32) {
    (*p).InRadio = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_greatest(p: *mut FootClass, v: u32) {
    (*p).GreatestThreatVal = v as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_safety(p: *mut FootClass, v: i32) {
    (*p).SafetyCell = v as i16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_attached(p: *mut FootClass, v: *mut FootClass) {
    (*p).Attached = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_owner(p: *mut FootClass, v: i32) {
    (*p).OwnerHouse = v as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_next(p: *mut FootClass, v: *mut c_void) {
    (*p).Next = v as *mut ObjectClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_initiated(p: *mut FootClass, v: i32) {
    (*p).IsInitiated = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_foot_set_loaner(p: *mut FootClass, v: i32) {
    (*p).IsALoaner = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_infantry_set_type(p: *mut InfantryClass, v: i32) {
    (*p).Type = v as InfantryType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_unit_set_type(p: *mut UnitClass, v: i32) {
    (*p).Type = v as UnitType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_building_set_type(p: *mut BuildingClass, v: i32) {
    (*p).Type = v as StructType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_infantry_set_class(
    p: *mut InfantryClass,
    t: *const InfantryTypeClass,
) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_unit_set_class(p: *mut UnitClass, t: *const UnitTypeClass) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_aircraft_set_class(
    p: *mut AircraftClass,
    t: *const AircraftTypeClass,
) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_building_set_class(
    p: *mut BuildingClass,
    t: *const BuildingTypeClass,
) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_aircraft_set_altitude(p: *mut AircraftClass, v: i32) {
    (*p).Altitude = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_aircraft_set_lzclear(p: *mut AircraftClass, v: i32) {
    (*p).LZClearVal = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_aircraft_set_newlz(p: *mut AircraftClass, v: u32) {
    (*p).NewLZVal = v as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_technotype_set_primary(p: *mut TechnoTypeClass, v: i32) {
    (*p).Primary = v as WeaponType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_technotype_set_threatrange(p: *mut TechnoTypeClass, v: i32) {
    (*p).ThreatRange = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_technotype_set_maxpass(p: *mut TechnoTypeClass, v: i32) {
    (*p).MaxPassengersVal = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_infantrytype_set_dog(p: *mut InfantryTypeClass, v: i32) {
    (*p).IsDog = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_aircrafttype_set_fixedwing(p: *mut AircraftTypeClass, v: i32) {
    (*p).IsFixedWing = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_active(p: *mut TeamTypeClass, v: i32) {
    (*p).IsActive = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_suicide(p: *mut TeamTypeClass, v: i32) {
    (*p).IsSuicide = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_reinforcable(p: *mut TeamTypeClass, v: i32) {
    (*p).IsReinforcable = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_transient(p: *mut TeamTypeClass, v: i32) {
    (*p).IsTransient = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_priority(p: *mut TeamTypeClass, v: i32) {
    (*p).RecruitPriority = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_house(p: *mut TeamTypeClass, v: i32) {
    (*p).House = v as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_classcount(p: *mut TeamTypeClass, v: i32) {
    (*p).ClassCount = v as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_teamtype_set_missioncount(p: *mut TeamTypeClass, v: i32) {
    (*p).MissionCount = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_house_set_class(p: *mut HouseClass, t: *const HouseTypeClass) {
    (*p).Class = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_house_set_human(p: *mut HouseClass, v: i32) {
    (*p).IsHuman = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_house_set_player(p: *mut HouseClass, v: i32) {
    (*p).IsPlayerControl = v as u32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_house_set_ally(p: *mut HouseClass, v: i32) {
    (*p).AllyFlag = v != 0;
}
/// `sizeof(TeamClass)` on the Rust side.
///
/// The Rust struct is flattened without the C++ vptr, so it is exactly
/// `sizeof(void *)` smaller than the C++ `sizeof(TeamClass)` the harness
/// measures. `TEAM.H`'s ten flag members share one packed `Bits: u32`
/// word, so every field after the flags sits at its shipped offset
/// (relative to the missing vptr); a translator regression that gave each
/// flag its own `u32` would inflate the struct by 36 bytes.
#[no_mangle]
pub extern "C" fn cnc_team_td_struct_size() -> usize {
    std::mem::size_of::<TeamClass>()
}

/// Byte offset of a named `TeamClass` field on the Rust side (index:
/// 0 Class, 1 House, 2 Bits, 3 Center, 4 Total). The harness compares
/// each against the C++ `offsetof` minus `sizeof(void *)`.
#[no_mangle]
pub extern "C" fn cnc_team_td_field_offset(field: i32) -> usize {
    match field {
        0 => std::mem::offset_of!(TeamClass, Class),
        1 => std::mem::offset_of!(TeamClass, House),
        2 => std::mem::offset_of!(TeamClass, Bits),
        3 => std::mem::offset_of!(TeamClass, Center),
        4 => std::mem::offset_of!(TeamClass, Total),
        _ => usize::MAX,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_flags(p: *mut TeamClass, mask: i64) {
    (*p).set_IsForcedActive((mask & 1 != 0) as u32);
    (*p).set_IsHasBeen((mask & 2 != 0) as u32);
    (*p).set_IsFullStrength((mask & 4 != 0) as u32);
    (*p).set_IsUnderStrength((mask & 8 != 0) as u32);
    (*p).set_IsReforming((mask & 16 != 0) as u32);
    (*p).set_IsLagging((mask & 32 != 0) as u32);
    (*p).set_IsAltered((mask & 64 != 0) as u32);
    (*p).set_IsMoving((mask & 256 != 0) as u32);
    (*p).set_IsNextMission((mask & 512 != 0) as u32);
    (*p).set_Suspended((mask & 2048 != 0) as u32);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_center(p: *mut TeamClass, v: i32) {
    (*p).Center = v as i16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_objective_center(p: *mut TeamClass, v: i32) {
    (*p).ObjectiveCenter = v as i16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_target(p: *mut TeamClass, v: u32) {
    (*p).Target = v as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_mission_target(p: *mut TeamClass, v: u32) {
    (*p).MissionTarget = v as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_current_mission(p: *mut TeamClass, v: i32) {
    (*p).CurrentMission = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_suspend_timer(p: *mut TeamClass, delay: i32) {
    TCountDownTimerClass::Set(&raw mut (*p).SuspendTimer, delay);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_team_set_timeout(p: *mut TeamClass, delay: i32) {
    TCountDownTimerClass::Set(&raw mut (*p).TimeOut, delay);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_team_td_cell_set_threat(cell: i32, v: i32) {
    (*map_cell(cell as i16)).ThreatVal = v;
}
#[no_mangle]
pub extern "C" fn cnc_team_td_map_clear() {
    map_clear()
}
#[no_mangle]
pub extern "C" fn cnc_team_td_target_reg_clear() {
    target_reg_clear()
}
