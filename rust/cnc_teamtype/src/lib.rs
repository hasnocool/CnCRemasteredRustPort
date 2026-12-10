//! `TeamTypeClass` -- `REDALERT/TEAMTYPE.CPP`, translated.
//! Closure flattened in `cpp/extracted/teamtype/`; heap-new semantics,
//! ctor, heaps and CCINIClass store restored by
//! `tools/patch_teamtype_output.py`. Live shipped lines exclude the
//! `CHEAT_KEYS`/`SCENARIO_EDITOR` editor sections (Draw_It/Edit/
//! Description), measured 327 own live lines.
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
pub const SNAPSHOT_LEN: usize = 70;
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
pub fn heap_count() -> i32 {
    unsafe {
        TeamTypeHeap::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
        )
    }
}
pub fn heap_ptr(index: i32) -> *mut TeamTypeClass {
    unsafe {
        TeamTypeHeap::Ptr(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            index,
        )
    }
}
pub fn heap_id(ptr: *const TeamTypeClass) -> i32 {
    unsafe {
        TeamTypeHeap::ID(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            ptr,
        )
    }
}
pub fn set_scenario_init(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_7) = v;
    }
}
pub fn scenario_init() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_7) }
}
pub fn set_new_ini_format(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_6) = v;
    }
}
pub fn new_ini_format() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_6) }
}
pub fn set_random_pick(v: i32) {
    unsafe {
        CNC_RANDOM_PICK_VALUE = v;
        CNC_RANDOM_PICK_SET = true;
    }
}
pub fn ini_set(section: *const c_char, entry: *const c_char, value: *const c_char) {
    unsafe { CNC_INI_Set(section, entry, value) }
}
pub fn ini_clear() {
    unsafe { CNC_INI_ClearAll() }
}
pub fn ini_new() -> *mut CCINIClass {
    Box::leak(Box::new(CCINIClass::default()))
}
pub fn team_new() -> *mut TeamClass {
    Box::leak(Box::new(unsafe { std::mem::zeroed() }))
}
pub fn teams_register(index: usize, ptr: *mut TeamClass) {
    unsafe {
        let teams = std::cell::LazyCell::force_mut(&mut *&raw mut Teams_21);
        (*teams).P[index] = ptr;
    }
}
pub fn teams_set_count(v: i32) {
    unsafe {
        let teams = std::cell::LazyCell::force_mut(&mut *&raw mut Teams_21);
        (*teams).ActiveCount = v;
    }
}
pub fn teams_count() -> i32 {
    unsafe {
        let teams = std::cell::LazyCell::force_mut(&mut *&raw mut Teams_21);
        (*teams).ActiveCount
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
    o[2] = a.IsSuicide as i64;
    o[3] = a.IsAutocreate as i64;
    o[4] = a.IsPrebuilt as i64;
    o[5] = a.IsReinforcable as i64;
    o[6] = a.IsTransient as i64;
    o[7] = a.RecruitPriority as i64;
    o[8] = a.InitNum as i64;
    o[9] = a.MaxAllowed as i64;
    o[10] = a.Fear as i64;
    o[11] = a.House as i64;
    o[12] = a.Trigger.ID as i64;
    o[13] = a.Origin as i64;
    o[14] = a.Number as i64;
    o[15] = a.MissionCount as i64;
    o[16] = a.ClassCount as i64;
    o[17] = a.Name as i64;
    o[18] = a.ID as i64;
    o[19] = a.IRTTI as i64;
    for i in 0..20 {
        o[20 + i * 2] = a.MissionList[i].Mission as i64;
        o[21 + i * 2] = a.MissionList[i].Data.Value as i64;
    }
    for i in 0..5 {
        o[60 + i * 2] = a.Members[i].Quantity as i64;
        o[61 + i * 2] = if a.Members[i].Class.is_null() {
            -1
        } else {
            (*a.Members[i].Class).IType as i64
        };
    }
    o
}
// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_teamtype_init() {
    init()
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_new() -> *mut TeamTypeClass {
    teamtype_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_delete(ptr: *mut TeamTypeClass) {
    teamtype_delete(ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_snapshot(
    obj: *const TeamTypeClass,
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
pub unsafe extern "C" fn cnc_teamtype_ini_name(obj: *const TeamTypeClass) -> *const c_char {
    (*obj).IniName.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_class_ini_name(
    obj: *const TeamTypeClass,
    i: i32,
) -> *const c_char {
    let c = (*obj).Members[i as usize].Class;
    if c.is_null() {
        return std::ptr::null();
    }
    (*c).IniName.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_class_rtti(obj: *const TeamTypeClass, i: i32) -> i32 {
    let c = (*obj).Members[i as usize].Class;
    if c.is_null() {
        return -1;
    }
    (*c).IRTTI as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_fill_in(
    obj: *mut TeamTypeClass,
    name: *mut c_char,
    entry: *mut c_char,
) {
    TeamTypeClass::Fill_In(obj, name, entry);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_read_ini(ini: *mut CCINIClass) {
    TeamTypeClass::Read_INI(ini);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_write_ini(ini: *mut CCINIClass) {
    TeamTypeClass::Write_INI(ini);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_build_ini_entry(obj: *mut TeamTypeClass, buf: *mut c_char) {
    TeamTypeClass::Build_INI_Entry(obj, buf);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_mission_from_name(name: *const c_char) -> i32 {
    TeamTypeClass::Mission_From_Name(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_name_from_mission(order: i32) -> *const c_char {
    TeamTypeClass::Name_From_Mission(order as TeamMissionType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_as_pointer(name: *const c_char) -> *mut TeamTypeClass {
    TeamTypeClass::As_Pointer(name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_from_name(name: *const c_char) -> *mut TeamTypeClass {
    TeamTypeClass::From_Name(name)
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_heap_count() -> i32 {
    heap_count()
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_heap_ptr(i: i32) -> *mut TeamTypeClass {
    heap_ptr(i)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_heap_id(p: *const TeamTypeClass) -> i32 {
    heap_id(p)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_create_one_of(obj: *const TeamTypeClass) -> *mut TeamClass {
    TeamTypeClass::Create_One_Of(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_destroy_all_of(obj: *const TeamTypeClass) {
    TeamTypeClass::Destroy_All_Of(obj);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_suggested_new_team(
    house: *mut HouseClass,
    a: i64,
    u: i64,
    i: i64,
    v: i64,
    alerted: i32,
) -> *const TeamTypeClass {
    TeamTypeClass::Suggested_New_Team(house, a, u, i, v, alerted != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_detach(obj: *mut TeamTypeClass, target: i64) {
    TeamTypeClass::Detach(obj, target, true);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_mission_needs(tm: i32) -> i32 {
    TeamMission_Needs_24(tm as TeamMissionType) as i32
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_scenario_init_set(v: i32) {
    set_scenario_init(v);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_new_ini_format_set(v: i32) {
    set_new_ini_format(v);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_random_pick_set(v: i32) {
    set_random_pick(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_ini_set(
    s: *const c_char,
    e: *const c_char,
    v: *const c_char,
) {
    ini_set(s, e, v);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_ini_clear() {
    ini_clear();
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_ini_new() -> *mut CCINIClass {
    ini_new()
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_team_new() -> *mut TeamClass {
    team_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_team_set_class(p: *mut TeamClass, c: *const TeamTypeClass) {
    (*p).Class = c;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_teams_register(i: i32, p: *mut TeamClass) {
    teams_register(i as usize, p);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_teams_count_set(v: i32) {
    teams_set_count(v);
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_teams_count() -> i32 {
    teams_count()
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_rec_count() -> i32 {
    rec_count() as i32
}
#[no_mangle]
pub extern "C" fn cnc_teamtype_rec_reset() {
    rec_reset();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_rec_a(i: i32) -> *mut c_void {
    rec_a(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_rec_b(i: i32) -> *mut c_void {
    rec_b(i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_house_as_pointer(h: i32) -> *mut HouseClass {
    HouseClass::As_Pointer(h as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_trigger_ptr(id: i32) -> *mut TriggerTypeClass {
    TriggerTypeHeap::Ptr(
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_20)),
        id,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_build_target(kind: i32, value: i32) -> i64 {
    Build_Target_3(kind as RTTIType, value)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_teamtype_ini_get(
    s: *const c_char,
    e: *const c_char,
    buf: *mut c_char,
    len: i32,
) -> i32 {
    let ini = ini_new();
    if CCINIClass::Get_String(ini, s, e, std::ptr::null(), buf, len) {
        1
    } else {
        0
    }
}
