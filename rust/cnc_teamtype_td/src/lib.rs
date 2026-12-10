//! `TeamTypeClass` -- `TIBERIANDAWN/TEAMTYPE.CPP`, translated.
//! Closure flattened in `cpp/extracted/teamtype_td/`; heap-new semantics,
//! ctor, heaps and INI store restored by `tools/patch_teamtype_td_output.py`.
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
use std::ffi::{c_char, c_void};
pub const SNAPSHOT_LEN: usize = 68;
pub fn init() {
    unsafe { TeamTypeClass::Init() }
}
pub fn teamtype_new() -> *mut TeamTypeClass {
    unsafe {
        let p = TeamTypeClass::operator_new(0) as *mut TeamTypeClass;
        if !p.is_null() {
            TeamTypeClass::construct_0(p);
        }
        p
    }
}
pub fn teamtype_delete(ptr: *mut TeamTypeClass) {
    unsafe { TeamTypeClass::operator_delete(ptr as *mut c_void) }
}
pub fn mission_from_name(name: *const c_char) -> TeamMissionType {
    unsafe { TeamTypeClass::Mission_From_Name(name) }
}
pub fn name_from_mission(order: TeamMissionType) -> *const c_char {
    unsafe { TeamTypeClass::Name_From_Mission(order) }
}
pub fn as_pointer(name: *mut c_char) -> *mut TeamTypeClass {
    unsafe { TeamTypeClass::As_Pointer(name) }
}
pub fn heap_count() -> i32 {
    unsafe {
        TeamTypeHeap::Count(&*std::cell::LazyCell::force_mut(
            &mut *&raw mut TeamTypes_13,
        ))
    }
}
pub fn heap_ptr(index: i32) -> *mut TeamTypeClass {
    unsafe {
        TeamTypeHeap::Ptr(
            &*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13),
            index,
        )
    }
}
pub fn heap_id(ptr: *const TeamTypeClass) -> i32 {
    unsafe {
        TeamTypeHeap::ID(
            &*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13),
            ptr,
        )
    }
}
pub fn set_scenario_init(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5) = v;
    }
}
pub fn scenario_init() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5) }
}
pub fn set_number(index: usize, v: u8) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Number_3))[index] = v;
    }
}
pub fn get_number(index: usize) -> u8 {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Number_3))[index] }
}
pub fn ini_set(section: *const c_char, entry: *const c_char, value: *const c_char) {
    unsafe { CNC_INI_Set(section, entry, value) }
}
pub fn ini_clear() {
    unsafe {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        for e in store.iter_mut() {
            e.Used = false;
        }
    }
}
pub fn ini_get(section: *const c_char, entry: *const c_char) -> *const c_char {
    unsafe {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        for e in store.iter() {
            if e.Used
                && cnc_stricmp_pub(e.Section.as_ptr(), section) == 0
                && cnc_stricmp_pub(e.Entry.as_ptr(), entry) == 0
            {
                return e.Value.as_ptr();
            }
        }
        std::ptr::null()
    }
}
pub fn team_new() -> *mut TeamClass {
    Box::leak(Box::new(TeamClass::default()))
}
pub fn trigger_new() -> *mut TriggerClass {
    Box::leak(Box::new(TriggerClass::default()))
}
pub fn teams_register(index: usize, ptr: *mut TeamClass) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_15)).P[index] = ptr;
    }
}
pub fn teams_set_count(v: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_15)).ActiveCount = v;
    }
}
pub fn triggers_register(index: usize, ptr: *mut TriggerClass) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_14)).P[index] = ptr;
    }
}
pub fn triggers_set_count(v: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_14)).ActiveCount = v;
    }
}
pub fn rec_count() -> usize {
    unsafe { CNC_TEAM_REC_N }
}
pub fn rec_reset() {
    unsafe {
        CNC_TEAM_REC_N = 0;
    }
}
pub fn rec_a(i: usize) -> *mut c_void {
    unsafe { CNC_TEAM_REC_A[i] }
}
pub fn rec_b(i: usize) -> *mut c_void {
    unsafe { CNC_TEAM_REC_B[i] }
}
/// # Safety: `obj` live.
pub unsafe fn snapshot(obj: *const TeamTypeClass) -> [i64; SNAPSHOT_LEN] {
    let a = &*obj;
    let mut o = [0i64; SNAPSHOT_LEN];
    o[0] = a.IsActive as i64;
    o[1] = a.IsRoundAbout as i64;
    o[2] = a.IsLearning as i64;
    o[3] = a.IsSuicide as i64;
    o[4] = a.IsAutocreate as i64;
    o[5] = a.IsMercenary as i64;
    o[6] = a.IsPrebuilt as i64;
    o[7] = a.IsReinforcable as i64;
    o[8] = a.IsTransient as i64;
    o[9] = a.RecruitPriority as i64;
    o[10] = a.InitNum as i64;
    o[11] = a.MaxAllowed as i64;
    o[12] = a.Fear as i64;
    o[13] = a.House as i64;
    o[14] = a.MissionCount as i64;
    o[15] = a.ClassCount as i64;
    for i in 0..5 {
        o[16 + i] = a.DesiredNum[i] as i64;
        o[21 + i] = a.Class[i].is_null() as i64;
    }
    for i in 0..20 {
        o[26 + i * 2] = a.MissionList[i].Mission as i64;
        o[27 + i * 2] = a.MissionList[i].Argument as i64;
    }
    o[66] = heap_id(obj) as i64;
    o[67] = TeamTypeClass::As_Target(obj) as i64;
    o
}
// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_init() {
    init()
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_new() -> *mut TeamTypeClass {
    teamtype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_delete(ptr: *mut TeamTypeClass) {
    teamtype_delete(ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_snapshot(
    obj: *const TeamTypeClass,
    out: *mut i64,
    length: usize,
) -> usize {
    if out.is_null() || length < SNAPSHOT_LEN {
        return 0;
    }
    let v = snapshot(obj);
    for (i, x) in v.iter().enumerate() {
        *out.add(i) = *x;
    }
    SNAPSHOT_LEN
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_ini_name(obj: *const TeamTypeClass) -> *const c_char {
    (*obj).IniName.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_class_ini_name(
    obj: *const TeamTypeClass,
    i: i32,
) -> *const c_char {
    let c = (*obj).Class[i as usize];
    if c.is_null() {
        std::ptr::null()
    } else {
        (*c).IniName.as_ptr()
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_class_rtti(obj: *const TeamTypeClass, i: i32) -> i32 {
    let c = (*obj).Class[i as usize];
    if c.is_null() {
        -1
    } else {
        (*c).IRTTI as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_fill_in(
    obj: *mut TeamTypeClass,
    name: *mut c_char,
    entry: *mut c_char,
) {
    TeamTypeClass::Fill_In(obj, name, entry);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_read_ini(buffer: *mut c_char) {
    TeamTypeClass::Read_INI(buffer);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_read_old_ini(buffer: *mut c_char) {
    TeamTypeClass::Read_Old_INI(buffer);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_write_ini(buffer: *mut c_char, refresh: i32) {
    TeamTypeClass::Write_INI(buffer, refresh != 0);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_mission_from_name(name: *const c_char) -> i32 {
    mission_from_name(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_name_from_mission(order: i32) -> *const c_char {
    name_from_mission(order as TeamMissionType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_as_pointer(name: *mut c_char) -> *mut TeamTypeClass {
    as_pointer(name)
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_heap_count() -> i32 {
    heap_count()
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_heap_ptr(i: i32) -> *mut TeamTypeClass {
    heap_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_heap_id(p: *const TeamTypeClass) -> i32 {
    heap_id(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_remove(obj: *mut TeamTypeClass) {
    TeamTypeClass::Remove(obj);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_create_one_of(
    obj: *const TeamTypeClass,
) -> *mut TeamClass {
    TeamTypeClass::Create_One_Of(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_as_target(obj: *const TeamTypeClass) -> i32 {
    TeamTypeClass::As_Target(obj) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_destroy_all_of(obj: *const TeamTypeClass) {
    TeamTypeClass::Destroy_All_Of(obj);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_suggested_new_team(
    house: *mut HouseClass,
    u: i64,
    i: i64,
    alerted: i32,
) -> *const TeamTypeClass {
    TeamTypeClass::Suggested_New_Team(house, u, i, alerted != 0)
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_scenario_init_set(v: i32) {
    set_scenario_init(v);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_number_set(i: i32, v: i32) {
    set_number(i as usize, v as u8);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_ini_set(
    s: *const c_char,
    e: *const c_char,
    v: *const c_char,
) {
    ini_set(s, e, v);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_ini_clear() {
    ini_clear();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_ini_get(
    s: *const c_char,
    e: *const c_char,
) -> *const c_char {
    ini_get(s, e)
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_team_new() -> *mut TeamClass {
    team_new()
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_trigger_new() -> *mut TriggerClass {
    trigger_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_team_set_class(
    p: *mut TeamClass,
    c: *const TeamTypeClass,
) {
    (*p).Class = c;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_trigger_set_team(
    p: *mut TriggerClass,
    t: *mut TeamTypeClass,
) {
    (*p).Team = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_trigger_team(
    p: *const TriggerClass,
) -> *mut TeamTypeClass {
    (*p).Team
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_teams_register(i: i32, p: *mut TeamClass) {
    teams_register(i as usize, p);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_teams_count_set(v: i32) {
    teams_set_count(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_triggers_register(i: i32, p: *mut TriggerClass) {
    triggers_register(i as usize, p);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_triggers_count_set(v: i32) {
    triggers_set_count(v);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_rec_count() -> i32 {
    rec_count() as i32
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_td_rec_reset() {
    rec_reset();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_rec_a(i: i32) -> *mut c_void {
    rec_a(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_rec_b(i: i32) -> *mut c_void {
    rec_b(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_td_house_as_pointer(h: i32) -> *mut HouseClass {
    HouseClass::As_Pointer(h as HousesType)
}
