//! Save/load -- `TIBERIANDAWN/SAVELOAD.CPP`, translated.
//! Closure flattened in `cpp/extracted/saveload_td/` (in-memory files,
//! recorder heaps); patch restores globals/collaborators and sizeof parity.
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
pub fn save_version() -> u64 {
    44 + 0x01000003u64
        + (std::mem::size_of::<AircraftClass>()
            + std::mem::size_of::<AircraftTypeClass>()
            + std::mem::size_of::<AnimClass>()
            + std::mem::size_of::<AnimTypeClass>()
            + std::mem::size_of::<BuildingClass>()
            + std::mem::size_of::<BuildingTypeClass>()
            + std::mem::size_of::<BulletClass>()
            + std::mem::size_of::<BulletTypeClass>()
            + std::mem::size_of::<HouseClass>()
            + std::mem::size_of::<HouseTypeClass>()
            + std::mem::size_of::<InfantryClass>()
            + std::mem::size_of::<InfantryTypeClass>()
            + std::mem::size_of::<OverlayClass>()
            + std::mem::size_of::<OverlayTypeClass>()
            + std::mem::size_of::<SmudgeClass>()
            + std::mem::size_of::<SmudgeTypeClass>()
            + std::mem::size_of::<TeamClass>()
            + std::mem::size_of::<TeamTypeClass>()
            + std::mem::size_of::<TemplateClass>()
            + std::mem::size_of::<TemplateTypeClass>()
            + std::mem::size_of::<TerrainClass>()
            + std::mem::size_of::<TerrainTypeClass>()
            + std::mem::size_of::<UnitClass>()
            + std::mem::size_of::<UnitTypeClass>()
            + std::mem::size_of::<MouseClass>()
            + std::mem::size_of::<CellClass>()
            + std::mem::size_of::<FactoryClass>()
            + std::mem::size_of::<BaseClass>()
            + std::mem::size_of::<LayerClass>()
            + 512
            + 56) as u64
}
pub fn heap_names_init() {
    unsafe {
        CNC_HeapNames_Init();
    }
}
pub fn rec_clear() {
    unsafe {
        CNC_REC_N = 0;
    }
}
pub fn rec_count() -> usize {
    unsafe { CNC_REC_N }
}
pub fn rec_at(i: usize) -> *const c_char {
    unsafe {
        let log = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_REC_LOG);
        if i < CNC_REC_N {
            log[i].as_ptr()
        } else {
            std::ptr::null()
        }
    }
}
pub fn file_new() -> *mut FileClass {
    Box::leak(Box::new(FileClass::default()))
}
pub fn file_put(name: *const c_char, data: *const u8, len: i64) {
    unsafe { CNC_File_Put(name, data, len) }
}
pub fn file_get(name: *const c_char, buf: *mut u8, cap: i64) -> i64 {
    unsafe { CNC_File_Get(name, buf, cap) }
}
pub fn file_clear() {
    unsafe { CNC_File_ClearAll() }
}
pub fn file_exists(name: *const c_char) -> bool {
    unsafe {
        let files = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MEMFILES);
        for f in files.iter() {
            if f.Used {
                let mut eq = true;
                let mut k = 0;
                loop {
                    let a = *name.add(k);
                    let b = f.Name[k];
                    if a != b {
                        eq = false;
                        break;
                    }
                    if a == 0 {
                        break;
                    }
                    k += 1;
                }
                if eq {
                    return true;
                }
            }
        }
        false
    }
}
pub fn set_fail_open(v: bool) {
    unsafe {
        CNC_FAIL_OPEN = v as i32;
    }
}
pub fn set_fail_write(v: bool) {
    unsafe {
        CNC_FAIL_WRITE = v as i32;
    }
}
pub fn set_force_cd(v: bool) {
    unsafe {
        CNC_FORCE_CD = v as i32;
    }
}
pub fn heap_fail_save(index: i32, v: bool) {
    unsafe {
        CNC_HeapNames_Init();
        let heaps: [*mut HeapStub; 15] = [
            std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10),
            std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11),
            std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12),
            std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13),
            std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14),
            std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15),
            std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16),
            std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17),
            std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18),
            std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19),
            std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20),
            std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21),
            std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22),
            std::cell::LazyCell::force_mut(&mut *&raw mut Units_23),
            std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24),
        ];
        if index >= 0 && index < 15 {
            (*heaps[index as usize]).FailSave = v;
        }
    }
}
pub fn heap_fail_load(index: i32, v: bool) {
    unsafe {
        CNC_HeapNames_Init();
        let heaps: [*mut HeapStub; 15] = [
            std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10),
            std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11),
            std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12),
            std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13),
            std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14),
            std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15),
            std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16),
            std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17),
            std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18),
            std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19),
            std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20),
            std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21),
            std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22),
            std::cell::LazyCell::force_mut(&mut *&raw mut Units_23),
            std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24),
        ];
        if index >= 0 && index < 15 {
            (*heaps[index as usize]).FailLoad = v;
        }
    }
}
pub fn heap_fail_clear() {
    unsafe {
        CNC_HeapNames_Init();
        for index in 0..15 {
            heap_fail_save(index, false);
            heap_fail_load(index, false);
        }
    }
}
pub fn set_scenario(v: u32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27) = v;
    }
}
pub fn scenario() -> u32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27) }
}
pub fn set_frame(v: i64) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_28) = v;
    }
}
pub fn frame() -> i64 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_28) }
}
pub fn set_player_house(h: HousesType) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26) = HouseClass::As_Pointer(h);
    }
}
pub fn player_house() -> *mut HouseClass {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26) }
}
pub fn set_player_ptr(p: *mut HouseClass) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26) = p;
    }
}
pub fn set_running_dll(v: bool) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_42) = v;
    }
}
pub fn required_cd() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43) }
}
pub fn set_required_cd(v: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43) = v;
    }
}
pub fn set_game_to_play(v: GameType) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_44) = v;
    }
}
pub fn scenario_init() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_45) }
}
pub fn whom() -> HousesType {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Whom_46) }
}
pub fn scen_player() -> ScenarioPlayerType {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_47) }
}
pub fn scenario_name() -> *const c_char {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_48)).as_ptr() }
}
pub fn selection_add(vec: usize, ptr: *mut ObjectClass) {
    unsafe {
        let cur = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25);
        cur.Vecs[vec].Items[cur.Vecs[vec].N as usize] = ptr;
        cur.Vecs[vec].N += 1;
    }
}
pub fn selection_count(vec: usize) -> i32 {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Vecs[vec].N }
}
pub fn selection_get(vec: usize, i: usize) -> *mut ObjectClass {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Vecs[vec].Items[i] }
}
pub fn selection_set(vec: usize, i: usize, p: *mut ObjectClass) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Vecs[vec].Items[i] = p;
    }
}
pub fn selection_clear() {
    unsafe {
        let cur = std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25);
        for v in cur.Vecs.iter_mut() {
            v.N = 0;
        }
    }
}
pub fn object_new() -> *mut ObjectClass {
    Box::leak(Box::new(ObjectClass::default()))
}
pub fn map_pending_ptr() -> *mut ObjectClass {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).PendingObjectPtr }
}
pub fn set_map_pending_ptr(p: *mut ObjectClass) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).PendingObjectPtr = p;
    }
}
pub fn map_pending() -> *mut ObjectTypeClass {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).PendingObject }
}
// -- C ABI -------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn cnc_saveload_td_version() -> u64 {
    save_version()
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_heap_init() {
    heap_names_init();
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_rec_clear() {
    rec_clear();
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_rec_count() -> i32 {
    rec_count() as i32
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_rec_at(i: i32) -> *const c_char {
    rec_at(i as usize)
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_file_new() -> *mut FileClass {
    file_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_file_put(n: *const c_char, d: *const u8, l: i64) {
    file_put(n, d, l);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_file_get(n: *const c_char, b: *mut u8, c: i64) -> i64 {
    file_get(n, b, c)
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_file_clear() {
    file_clear();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_file_exists(n: *const c_char) -> i32 {
    file_exists(n) as i32
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_fail_open_set(v: i32) {
    set_fail_open(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_fail_write_set(v: i32) {
    set_fail_write(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_force_cd_set(v: i32) {
    set_force_cd(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_heap_fail_save(i: i32, v: i32) {
    heap_fail_save(i, v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_heap_fail_load(i: i32, v: i32) {
    heap_fail_load(i, v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_heap_fail_clear() {
    heap_fail_clear();
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_save_game_id(id: i32, descr: *mut c_char) -> i32 {
    Save_Game_50(id, descr) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_save_game_name(
    name: *const c_char,
    descr: *const c_char,
) -> i32 {
    Save_Game_52(name, descr) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_load_game_id(id: i32) -> i32 {
    Load_Game_58(id) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_load_game_name(name: *const c_char) -> i32 {
    Load_Game_59(name) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_save_misc(file: *mut FileClass) -> i32 {
    Save_Misc_Values_57(file) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_load_misc(file: *mut FileClass) -> i32 {
    Load_Misc_Values_64(file) as i32
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_code_pointers() {
    unsafe { Code_All_Pointers_53() }
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_decode_pointers() {
    unsafe { Decode_All_Pointers_54() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_read_object(
    ptr: *mut c_void,
    size: i32,
    file: *mut FileClass,
    has_vtable: i32,
) -> i32 {
    Read_Object_71(ptr, size, file, has_vtable != 0) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_write_object(
    ptr: *mut c_void,
    size: i32,
    file: *mut FileClass,
) -> i32 {
    Write_Object_72(ptr, size, file) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_get_savefile_info(
    id: i32,
    buf: *mut c_char,
    scenp: *mut u32,
    housep: *mut HousesType,
) -> i32 {
    Get_Savefile_Info_73(id, buf, scenp, housep) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_technotype_to_target(ptr: *const TechnoTypeClass) -> u16 {
    TechnoType_To_Target_75(ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_target_to_technotype(t: u16) -> *const TechnoTypeClass {
    Target_To_TechnoType_76(t)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_get_vtable(
    ptr: *mut c_void,
    base_size: i32,
) -> *mut c_void {
    Get_VTable_77(ptr, base_size)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_set_vtable(
    ptr: *mut c_void,
    base_size: i32,
    v: *mut c_void,
) {
    Set_VTable_78(ptr, base_size, v);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_set_scenario(v: u32) {
    set_scenario(v);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_scenario() -> u32 {
    scenario()
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_set_frame(v: i64) {
    set_frame(v);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_frame() -> i64 {
    frame()
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_set_player_house(h: i32) {
    set_player_house(h as HousesType);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_player_house() -> *mut HouseClass {
    player_house()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_set_player_ptr(p: *mut HouseClass) {
    set_player_ptr(p);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_set_running_dll(v: i32) {
    set_running_dll(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_required_cd() -> i32 {
    required_cd()
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_set_required_cd(v: i32) {
    set_required_cd(v);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_set_game_to_play(v: i32) {
    set_game_to_play(v as GameType);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_scenario_init() -> i32 {
    scenario_init()
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_whom() -> i32 {
    whom() as i32
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_scen_player() -> i32 {
    scen_player() as i32
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_scenario_name() -> *const c_char {
    scenario_name()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_selection_add(v: i32, p: *mut ObjectClass) {
    selection_add(v as usize, p);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_selection_count(v: i32) -> i32 {
    selection_count(v as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_selection_get(v: i32, i: i32) -> *mut ObjectClass {
    selection_get(v as usize, i as usize)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_selection_set(v: i32, i: i32, p: *mut ObjectClass) {
    selection_set(v as usize, i as usize, p);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_selection_clear() {
    selection_clear();
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_object_new() -> *mut ObjectClass {
    object_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_object_set_target(p: *mut ObjectClass, t: u16) {
    (*p).ITarget = t;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_object_set_type(
    p: *mut ObjectClass,
    t: *mut ObjectTypeClass,
) {
    (*p).IOType = t;
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_object_type_new() -> *mut ObjectTypeClass {
    Box::leak(Box::new(ObjectTypeClass::default()))
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_map_pending_ptr() -> *mut ObjectClass {
    map_pending_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_set_map_pending_ptr(p: *mut ObjectClass) {
    set_map_pending_ptr(p);
}
#[no_mangle]
pub extern "C" fn cnc_saveload_td_map_pending() -> *mut ObjectTypeClass {
    map_pending()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_house_as_pointer(h: i32) -> *mut HouseClass {
    HouseClass::As_Pointer(h as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_house_set_active(p: *mut HouseClass, v: i32) {
    (*p).IsActive = v != 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_house_set_actlike(p: *mut HouseClass, v: i32) {
    (*p).ActLike = v as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_house_set_credits(p: *mut HouseClass, v: i32) {
    (*p).Credits = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_house_set_remap(p: *mut HouseClass, v: i32) {
    (*p).RemapColor = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_house_get(p: *const HouseClass, f: i32) -> i64 {
    match f {
        0 => (*p).ActLike as i64,
        1 => (*p).IsActive as i64,
        2 => (*p).Credits as i64,
        3 => (*p).RemapColor as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_global_set(field: i32, value: i64) {
    match field {
        0 => *std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_37) = value as i32,
        1 => *std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_38) = value as i32,
        2 => *std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_39) = value as u32,
        3 => *std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_41) = value as i32,
        4 => *std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_35) = value as ScenarioDirType,
        5 => *std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_36) = value as ScenarioVarType,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_global_get(field: i32) -> i64 {
    match field {
        0 => *std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_37) as i64,
        1 => *std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_38) as i64,
        2 => *std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_39) as i64,
        3 => *std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_41) as i64,
        4 => *std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_35) as i64,
        5 => *std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_36) as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_array_set(field: i32, index: i32, value: i64) {
    match field {
        0 => {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_34))[index as usize] =
                value as i16
        }
        1 => {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Views_40))[index as usize] =
                value as i16
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_array_get(field: i32, index: i32) -> i64 {
    match field {
        0 => (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_34))[index as usize] as i64,
        1 => (*std::cell::LazyCell::force_mut(&mut *&raw mut Views_40))[index as usize] as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_str_set(field: i32, value: *const c_char) {
    let arr: &mut [c_char; 512] = match field {
        0 => std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_29),
        1 => std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_30),
        2 => std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_31),
        3 => std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_32),
        _ => std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_33),
    };
    let mut i = 0;
    while i < 511 && !value.is_null() && (*value.add(i)) != 0 {
        arr[i] = *value.add(i);
        i += 1;
    }
    arr[i] = 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_saveload_td_str_get(field: i32) -> *const c_char {
    match field {
        0 => (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_29)).as_ptr(),
        1 => (*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_30)).as_ptr(),
        2 => (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_31)).as_ptr(),
        3 => (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_32)).as_ptr(),
        _ => (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_33)).as_ptr(),
    }
}
