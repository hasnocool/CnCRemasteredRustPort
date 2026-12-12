//! `MapEditClass` placement routines from `REDALERT/MAPEDIT.CPP + included REDALERT/MAPEDSEL.CPP`,
//! translated.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the `cnc_mapedsel` precedent this unit
//! is translated with the guard defined in the stub header, so the
//! shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapedit/mapeditstub.h`) carries
//! the reached slice over a scripted recorder: the placement state
//! (`Objects`/`ObjCount`/`NumType`/`TypeOffset`, pending object and
//! house, base-building flag), `Prep_For_Add`-fed object-type
//! tables, pooled created objects with scripted
//! Unlimbo/Mark/Can_Enter_Cell results, the cell grid, the AI base
//! node list, scripted dialog controls with an input queue, and
//! drawing/mouse recorders. `tools/patch_mapedit_output.py`
//! flattens the class chains and stabilises the recorder names.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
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
    use crate::cnc_printf;
    use crate::cnc_snprintf;
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::VaArg;
    include!("generated.rs");
}

pub use generated::{
    BaseClass, BaseNodeClass, BuildingClass, CCINIClass, CellClass, GadgetClass, HouseClass,
    HousesType, InfantryClass, ListClass, MapEditClass, MapeditStubRecord, ObjectClass,
    ObjectTypeClass, TechnoClass, TemplateTypeClass, TriggerClass,
};

use std::ffi::{c_char, c_void, CString};

/// One variadic `Mono_Printf` argument slot.
pub enum VaArg {
    Int(i32),
    Long(i64),
    UInt(u64),
    Ptr(*mut c_void),
}
impl From<i32> for VaArg {
    fn from(v: i32) -> Self {
        VaArg::Int(v)
    }
}
impl From<i64> for VaArg {
    fn from(v: i64) -> Self {
        VaArg::Long(v)
    }
}
impl From<u64> for VaArg {
    fn from(v: u64) -> Self {
        VaArg::UInt(v)
    }
}
impl From<*mut c_void> for VaArg {
    fn from(v: *mut c_void) -> Self {
        VaArg::Ptr(v)
    }
}

/// `printf` shim for `Fatal`'s `printf("%s\n", txt)` (txt is an
/// int in the shipped source; the value is discarded).
pub unsafe fn cnc_printf(_fmt: *const c_char, _txt: i32) -> i32 {
    0
}

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// `snprintf` for the one generated site (`"H%d"` into IniName).
pub unsafe fn cnc_snprintf(dest: *mut c_char, size: usize, fmt: *const c_char, arg: i32) -> i32 {
    let f = std::ffi::CStr::from_ptr(fmt).to_string_lossy().into_owned();
    let text = if let Some(pos) = f.find("%d") {
        format!("{}{}{}", &f[..pos], arg, &f[pos + 2..])
    } else {
        f
    };
    let bytes = text.as_bytes();
    let n = bytes.len().min(size.saturating_sub(1));
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest as *mut u8, n);
    if size > 0 {
        *dest.add(n) = 0;
    }
    bytes.len() as i32
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (zero-initialised placement state).
pub struct MapEdit {
    raw: *mut MapEditClass,
}

impl MapEdit {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MapEditClass>() }));
        unsafe {
            (*raw).LastHouse = 8; // HOUSE_GOOD (shipped ctor)
            (*raw).PendingHouse = -1; // HOUSE_NONE (MouseClass field)
            for w in generated::Scen_25_get_mut().Waypoint.iter_mut() {
                *w = -1;
            }
            generated::Scen_25_get_mut().Waypoint[0] = 0; // WAYPT_HOME
            *generated::ActiveEditor_53_get_mut() = raw;
        }
        Self { raw }
    }

    pub fn raw(&self) -> *mut MapEditClass {
        self.raw
    }

    pub fn placement_dialog(&mut self) -> i32 {
        unsafe { MapEditClass::Placement_Dialog(self.raw) }
    }

    pub fn start_placement(&mut self) {
        unsafe { MapEditClass::Start_Placement(self.raw) }
    }

    pub fn place_object(&mut self) -> i32 {
        unsafe { MapEditClass::Place_Object(self.raw) }
    }

    pub fn cancel_placement(&mut self) {
        unsafe { MapEditClass::Cancel_Placement(self.raw) }
    }

    pub fn place_next(&mut self) {
        unsafe { MapEditClass::Place_Next(self.raw) }
    }

    pub fn place_prev(&mut self) {
        unsafe { MapEditClass::Place_Prev(self.raw) }
    }

    pub fn place_next_category(&mut self) {
        unsafe { MapEditClass::Place_Next_Category(self.raw) }
    }

    pub fn place_prev_category(&mut self) {
        unsafe { MapEditClass::Place_Prev_Category(self.raw) }
    }

    pub fn place_home(&mut self) {
        unsafe { MapEditClass::Place_Home(self.raw) }
    }

    pub fn toggle_house(&mut self) {
        unsafe { MapEditClass::Toggle_House(self.raw) }
    }

    pub fn set_house_buttons(&mut self, house: i8, base_id: i32) {
        unsafe { MapEditClass::Set_House_Buttons(self.raw, house, std::ptr::null_mut(), base_id) }
    }

    pub fn start_trigger_placement(&mut self) {
        unsafe { MapEditClass::Start_Trigger_Placement(self.raw) }
    }

    pub fn stop_trigger_placement(&mut self) {
        unsafe { MapEditClass::Stop_Trigger_Placement(self.raw) }
    }

    pub fn place_trigger(&mut self) {
        unsafe { MapEditClass::Place_Trigger(self.raw) }
    }

    pub fn start_base_building(&mut self) {
        unsafe { MapEditClass::Start_Base_Building(self.raw) }
    }

    pub fn cancel_base_building(&mut self) {
        unsafe { MapEditClass::Cancel_Base_Building(self.raw) }
    }

    pub fn build_base_to(&mut self, percent: i32) {
        unsafe { MapEditClass::Build_Base_To(self.raw, percent) }
    }

    pub fn one_time(&mut self) {
        unsafe { (*self.raw).One_Time() }
    }

    pub fn init_io(&mut self) {
        unsafe { (*self.raw).Init_IO() }
    }

    pub fn ai(&mut self, input: &mut i32, x: i32, y: i32) {
        unsafe { (*self.raw).AI(input, x, y) }
    }

    pub fn draw_it(&mut self, forced: bool) {
        unsafe { (*self.raw).Draw_It(forced) }
    }

    pub fn scroll_map(&mut self, facing: i32, distance: &mut i32, really: bool) -> bool {
        unsafe { (*self.raw).Scroll_Map(facing, distance, really) }
    }

    pub fn read_ini(&mut self) {
        unsafe {
            let mut ini = Box::new(std::mem::zeroed::<CCINIClass>());
            (*self.raw).Read_INI(&raw mut *ini)
        }
    }

    pub fn write_ini(&mut self) {
        unsafe {
            let mut ini = Box::new(std::mem::zeroed::<CCINIClass>());
            (*self.raw).Write_INI(&raw mut *ini)
        }
    }

    pub fn detach(&mut self, obj: *mut ObjectClass) {
        unsafe { (*self.raw).Detach(obj) }
    }

    pub fn get_waypoint_name(&mut self, buf: *mut c_char) -> bool {
        unsafe { MapEditClass::Get_Waypoint_Name(self.raw, buf) }
    }

    pub fn update_waypoint(&mut self, idx: i32) {
        unsafe { MapEditClass::Update_Waypoint(self.raw, idx) }
    }

    pub fn add_to_list(&mut self, obj: *const ObjectTypeClass) -> bool {
        unsafe { MapEditClass::Add_To_List(self.raw, obj) }
    }

    pub fn main_menu(&mut self) {
        unsafe { MapEditClass::Main_Menu(self.raw) }
    }

    pub fn ai_menu(&mut self) {
        unsafe { MapEditClass::AI_Menu(self.raw) }
    }

    pub fn mouse_moved(&mut self) -> bool {
        unsafe { MapEditClass::Mouse_Moved(self.raw) }
    }

    pub fn fatal(&mut self, txt: i32) {
        unsafe { MapEditClass::Fatal(self.raw, txt) }
    }

    pub fn verify_house(&mut self, house: i8, objtype: *const ObjectTypeClass) -> bool {
        unsafe { MapEditClass::Verify_House(self.raw, house, objtype) }
    }

    pub fn cycle_house(&mut self, cur: i8, objtype: *const ObjectTypeClass) -> i8 {
        unsafe { MapEditClass::Cycle_House(self.raw, cur, objtype) }
    }

    pub fn select_object(&mut self) -> i32 {
        unsafe { MapEditClass::Select_Object(self.raw) }
    }

    pub fn select_next(&mut self) {
        unsafe { MapEditClass::Select_Next(self.raw) }
    }

    pub fn popup_controls(&mut self) {
        unsafe { MapEditClass::Popup_Controls(self.raw) }
    }

    pub fn grab_object(&mut self) {
        unsafe { MapEditClass::Grab_Object(self.raw) }
    }

    pub fn move_grabbed_object(&mut self) -> i32 {
        unsafe { MapEditClass::Move_Grabbed_Object(self.raw) }
    }

    pub fn change_house(&mut self, house: i8) -> bool {
        unsafe { MapEditClass::Change_House(self.raw, house) }
    }

    pub fn clear_list(&mut self) {
        unsafe { MapEditClass::Clear_List(self.raw) }
    }
}

impl Drop for MapEdit {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapeditStubRecord {
    init();
    unsafe { generated::CNC_MAPEDIT_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDIT_Record_Reset() }
}

pub fn prep_for_add(category: i32) {
    init();
    unsafe { generated::ObjectTypeClass::Prep_For_Add_Category(category) }
}

pub fn type_count_set(category: i32, count: i32) {
    unsafe { generated::CNC_MAPEDIT_TypeCount_Set(category, count) }
}

pub fn object_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_Object_Set(idx, field, value) }
}

pub fn object_occupy_set(idx: i32, pos: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_Object_Occupy_Set(idx, pos, value) }
}

pub fn object_name_set(idx: i32, name: &str) {
    let n = match CString::new(name) {
        Ok(n) => n,
        Err(_) => return,
    };
    unsafe { generated::CNC_MAPEDIT_Object_Name_Set(idx, n.as_ptr()) }
}

pub fn input_set(pos: i32, key: i32) {
    unsafe { generated::CNC_MAPEDIT_Input_Set(pos, key) }
}

pub fn list_index_set(idx: i32) {
    unsafe { generated::CNC_MAPEDIT_ListIndex_Set(idx) }
}

pub fn cell_set(cell: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_Cell_Set(cell, field, value) }
}

pub fn pooled_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_Pooled_Set(idx, field, value) }
}

pub fn base_node_set(pos: i32, ty: i32, cell: i64) {
    unsafe { generated::CNC_MAPEDIT_BaseNode_Set(pos, ty, cell) }
}

pub fn base_house_set(house: i32) {
    unsafe { generated::CNC_MAPEDIT_BaseHouse_Set(house) }
}

pub fn base_built_set(pos: i32, built: i32) {
    unsafe { generated::CNC_MAPEDIT_BaseBuilt_Set(pos, built) }
}

pub fn scen_percent_set(percent: i32) {
    unsafe { generated::CNC_MAPEDIT_ScenPercent_Set(percent) }
}

pub fn verify_house_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_VerifyHouse_Set(result) }
}

pub fn cycle_house_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_CycleHouse_Set(result) }
}

pub fn house_null_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_HouseNull_Set(value) }
}

pub fn can_enter_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_CanEnter_Set(result) }
}

pub fn spot_free_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_SpotFree_Set(result) }
}

pub fn closest_spot_set(coord: i64) {
    unsafe { generated::CNC_MAPEDIT_ClosestSpot_Set(coord) }
}

pub fn pixel_coord_set(coord: i64) {
    unsafe { generated::CNC_MAPEDIT_PixelCoord_Set(coord) }
}

pub fn cell_object_set(idx: i32) {
    unsafe { generated::CNC_MAPEDIT_CellObject_Set(idx) }
}

pub fn click_cell_set(cell: i32) {
    unsafe { generated::CNC_MAPEDIT_ClickCell_Set(cell) }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDIT_Mouse_Set(x, y) }
}

pub fn find_or_make_set(is_null: i32) {
    unsafe { generated::CNC_MAPEDIT_FindOrMake_Set(is_null) }
}

pub fn trigger_set(idx: i32, attaches: i32) {
    unsafe { generated::CNC_MAPEDIT_Trigger_Set(idx, attaches) }
}

pub fn overpass_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_Overpass_Set(value) }
}

pub fn cur_trigger_set(idx: i32) {
    unsafe { generated::CNC_MAPEDIT_CurTrigger_Set(idx) }
}

pub fn do_menu_set(result: i32, unknown_key: i32) {
    unsafe { generated::CNC_MAPEDIT_DoMenu_Set(result, unknown_key) }
}

pub fn main_loop_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_MainLoop_Set(result) }
}

pub fn wwmessagebox_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_WWMessageBoxResult_Set(result) }
}

pub fn placement_dialog_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_PlacementDialogResult_Set(result) }
}

pub fn place_object_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_PlaceObjectResult_Set(result) }
}

pub fn new_scenario_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_NewScenarioResult_Set(result) }
}

pub fn load_scenario_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_LoadScenarioResult_Set(result) }
}

pub fn save_scenario_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_SaveScenarioResult_Set(result) }
}

pub fn size_map_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_SizeMapResult_Set(result) }
}

pub fn scenario_dialog_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_ScenarioDialogResult_Set(result) }
}

pub fn select_trigger_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_SelectTriggerResult_Set(result) }
}

pub fn select_team_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_SelectTeamResult_Set(result) }
}

pub fn team_members_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_TeamMembersResult_Set(result) }
}

pub fn scroll_map_result_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_ScrollMapResult_Set(result) }
}

pub fn tick_count_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TickCount_Set(value) }
}

pub fn down_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_Down_Set(value) }
}

pub fn debug_map_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_DebugMap_Set(value) }
}

pub fn session_type_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_SessionType_Set(value) }
}

pub fn base_node_building_set(pos: i32, pooled_idx: i32) {
    unsafe { generated::CNC_MAPEDIT_BaseNodeBuilding_Set(pos, pooled_idx) }
}

pub fn pooled_name_set(idx: i32, name: &str) {
    let n = match CString::new(name) {
        Ok(n) => n,
        Err(_) => return,
    };
    unsafe { generated::CNC_MAPEDIT_PooledName_Set(idx, n.as_ptr()) }
}

pub fn current_add(idx: i32) {
    unsafe { generated::CNC_MAPEDIT_Current_Add(idx) }
}

pub fn debug_flag_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_DebugFlag_Set(value) }
}

pub fn scen_waypoint_set(idx: i32, cell: i64) {
    unsafe { generated::CNC_MAPEDIT_ScenWaypoint_Set(idx, cell) }
}

pub fn next_object_set(idx: i32) {
    unsafe { generated::CNC_MAPEDIT_NextObject_Set(idx) }
}

pub fn house_flag_home_set(house: i32, cell: i64) {
    unsafe { generated::CNC_MAPEDIT_HouseFlagHome_Set(house, cell) }
}

/// Field pokes: 0 LastChoice, 1 LastHouse, 2 PendingHouse,
/// 3 BaseBuilding, 4 ZoneCell, 5 ZoneOffset, 6 TacPixelX,
/// 7 TacPixelY, 8 TacticalCoord, 9 TotalValue, 10 CurTriggerIdx,
/// 11 PendingObjectIdx (-1 = null), 12 PendingObjectPtrTemplate
/// (allocates a created-object copy of pooled script `value`),
/// 13 ObjCount (direct), 14 LastChoice alias kept for clarity.
pub fn set_field(m: *mut MapEditClass, field: i32, value: i64) {
    init();
    unsafe {
        match field {
            0 => (*m).LastChoice = value as i32,
            1 => (*m).LastHouse = value as i8,
            2 => (*m).PendingHouse = value as i8,
            3 => (*m).BaseBuilding = value as u32,
            4 => (*m).ZoneCell = value as i32,
            5 => (*m).ZoneOffset = value as i16,
            6 => (*m).TacPixelX = value as i32,
            7 => (*m).TacPixelY = value as i32,
            8 => (*m).TacticalCoord = value as i32,
            9 => (*m).TotalValue = value as i32,
            10 => {
                (*m).CurTrigger = if value < 0 {
                    std::ptr::null_mut()
                } else {
                    &raw mut generated::TriggerTable_20_get_mut()[value as usize]
                }
            }
            11 => {
                (*m).PendingObject = if value < 0 {
                    std::ptr::null()
                } else {
                    &raw const generated::ObjectTable_56_get_mut()[value as usize]
                        as *const ObjectTypeClass
                }
            }
            12 => {
                let objtype = &raw const generated::ObjectTable_56_get_mut()[value as usize]
                    as *const ObjectTypeClass;
                let house = generated::HouseClass::As_Pointer((*m).PendingHouse as i32);
                (*m).PendingObjectPtr = generated::ObjectTypeClass::Create_One_Of(objtype, house);
            }
            13 => (*m).ObjCount = value as i32,
            14 => (*m).Changed = value as u32,
            15 => (*m).LMouseDown = value as u32,
            16 => (*m).GrabOffset = value as i32,
            17 => {
                let objtype = &raw const generated::ObjectTable_56_get_mut()[value as usize]
                    as *const ObjectTypeClass;
                let house = generated::HouseClass::As_Pointer((*m).PendingHouse as i32);
                (*m).GrabbedObject = generated::ObjectTypeClass::Create_One_Of(objtype, house);
            }
            18 => (*m).CurrentCell = value as i32,
            19 => (*m).LastClickTime = value as u32,
            20 => {
                (*m).CurTeam = if value < 0 {
                    std::ptr::null_mut()
                } else {
                    Box::leak(Box::new(std::mem::zeroed::<generated::TeamTypeClass>()))
                }
            }
            21 => (*m).TacLeptonWidth = value as i16,
            22 => (*m).TacLeptonHeight = value as i16,
            _ => {}
        }
    }
}

pub fn add_to_list_idx(m: *mut MapEditClass, idx: i32) -> bool {
    init();
    unsafe {
        let obj =
            &raw const generated::ObjectTable_56_get_mut()[idx as usize] as *const ObjectTypeClass;
        MapEditClass::Add_To_List(m, obj)
    }
}

pub fn verify_house_idx(m: *mut MapEditClass, house: i8, idx: i32) -> bool {
    init();
    unsafe {
        let obj =
            &raw const generated::ObjectTable_56_get_mut()[idx as usize] as *const ObjectTypeClass;
        MapEditClass::Verify_House(m, house, obj)
    }
}

pub fn cycle_house_idx(m: *mut MapEditClass, cur: i8, idx: i32) -> i8 {
    init();
    unsafe {
        let obj =
            &raw const generated::ObjectTable_56_get_mut()[idx as usize] as *const ObjectTypeClass;
        MapEditClass::Cycle_House(m, cur, obj)
    }
}

pub fn grabbed_set_pooled(m: *mut MapEditClass, idx: i32) {
    init();
    unsafe {
        (*m).GrabbedObject =
            &raw mut generated::PooledObjects_58_get_mut()[idx as usize] as *mut ObjectClass;
    }
}

pub fn current_obj0(m: *mut MapEditClass) -> *mut ObjectClass {
    init();
    let _ = m;
    unsafe {
        let cur = generated::CurrentObject_50_get();
        if cur.Count_ > 0 {
            cur.Items[0]
        } else {
            std::ptr::null_mut()
        }
    }
}

pub fn buttons_set_basegauge(m: *mut MapEditClass) {
    init();
    unsafe {
        *generated::Buttons_51_get_mut() = (*m).BaseGauge as *mut generated::GadgetClass;
    }
}

pub fn new_list() -> *mut ListClass {
    init();
    let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<ListClass>() }));
    unsafe {
        generated::ListClass::construct(
            raw,
            101,
            0,
            0,
            60,
            128,
            generated::TextPrintType_TPF_EFNT,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    raw
}

pub fn destroy_list(ptr: *mut ListClass) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

pub fn set_house_list(m: *mut MapEditClass, list: *mut ListClass) {
    unsafe { (*m).HouseList = list };
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapedit_snapshot`).
pub const SNAPSHOT_LEN: usize = 273;

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_seq_i32(seq: &[i32]) -> i64 {
    let mut h: u64 = 5381;
    for &v in seq {
        h = h.wrapping_mul(33).wrapping_add(v as u64);
    }
    h as i64
}

fn hash_buf(buf: &[c_char]) -> i64 {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    hash_bytes(&buf[..end].iter().map(|&c| c as u8).collect::<Vec<_>>())
}

fn object_table_index(ptr: *const ObjectTypeClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::ObjectTable_56_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TemplateTypeClass>();
        if off < 64 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn house_index(ptr: *mut HouseClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::HouseTable_60_get().as_ptr() as usize;
        ((ptr as usize - base) / std::mem::size_of::<HouseClass>()) as i64
    }
}

fn pooled_index(ptr: *mut ObjectClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::PooledObjects_58_get().as_ptr() as usize;
        let off = (ptr as usize).wrapping_sub(base);
        let sz = std::mem::size_of::<ObjectClass>();
        if off < 8 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

/// The numeric snapshot: MapEdit placement fields, then the
/// recorder counters.
pub fn snapshot_values(m: *const MapEditClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[0] = this.ObjCount as i64;
            out[1] = this.LastChoice as i64;
            out[2] = this.LastHouse as i64;
            out[3] = this.PendingHouse as i64;
            out[4] = this.BaseBuilding as i64;
            out[5] = object_table_index(this.PendingObject);
            out[6] = this.PendingObjectPtr.is_null() as i64;
            if !this.PendingObjectPtr.is_null() {
                out[7] = (*this.PendingObjectPtr).TemplateIdx as i64;
                out[8] = (*this.PendingObjectPtr).Coord as i64;
                out[9] = (*this.PendingObjectPtr).IsTechnoFlag as i64;
                out[10] = house_index((*(this.PendingObjectPtr as *mut TechnoClass)).House);
            } else {
                out[7] = -1;
                out[10] = -1;
            }
            out[11] = this.CurTrigger.is_null() as i64;
            out[12] = if this.CurTrigger.is_null() {
                -1
            } else {
                (*this.CurTrigger).Idx as i64
            };
            out[13] = this.ZoneCell as i64;
            out[14] = this.ZoneOffset as i64;
            out[15] = this.TacPixelX as i64;
            out[16] = this.TacPixelY as i64;
            out[17] = this.TacticalCoord as i64;
            out[18] = this.TotalValue as i64;
            out[19] = if this.HouseList.is_null() {
                -99
            } else {
                (*this.HouseList).SelectedIndex as i64
            };
            out[20] = this.HouseList.is_null() as i64;
            for i in 0..9 {
                out[21 + i] = this.NumType[i] as i64;
                out[30 + i] = this.TypeOffset[i] as i64;
            }
            for i in 0..4 {
                let o = this.Objects[i];
                out[39 + i] = if o.is_null() { -99 } else { (*o).RTTI_ as i64 };
            }
            if !this.Objects[0].is_null() {
                out[43] = (*this.Objects[0]).Type as i64;
                out[44] = (*this.Objects[0]).Width as i64;
                out[162] = hash_buf(&(*this.Objects[0]).FullNameBuf);
                out[163] = (*this.Objects[0]).Occupy[0] as i64;
                out[164] = (*this.Objects[0]).Occupy[1] as i64;
            }
            let base = &*generated::Base_24_get();
            out[45] =
                generated::DynamicVectorClass_BaseNodeClass_::Count(&raw const base.Nodes) as i64;
            out[46] = base.House as i64;
            out[47] = generated::Scen_25_get().Percent as i64;
            out[48] = *generated::ScenarioInit_33_get() as i64;
            let cell0 = &generated::CellTable_23_get()[0];
            out[151] = cell0.TType as i64;
            out[152] = cell0.TIcon as i64;
            out[153] = cell0.Overlay as i64;
            out[154] = cell0.OverlayData as i64;
            out[155] = cell0.Smudge as i64;
            out[156] = if cell0.Trigger.Ptr.is_null() {
                -1
            } else {
                (*cell0.Trigger.Ptr).Idx as i64
            };
            out[157] = pooled_index(cell0.Occupier);
            if out[45] > 0 {
                out[158] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_6(
                    &raw mut (*generated::Base_24_get_mut()).Nodes,
                    0,
                ))
                .Type as i64;
                out[159] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_6(
                    &raw mut (*generated::Base_24_get_mut()).Nodes,
                    0,
                ))
                .Cell as i64;
            }
            if out[45] > 1 {
                out[160] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_6(
                    &raw mut (*generated::Base_24_get_mut()).Nodes,
                    1,
                ))
                .Type as i64;
                out[161] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_6(
                    &raw mut (*generated::Base_24_get_mut()).Nodes,
                    1,
                ))
                .Cell as i64;
            }
            out[165] = -1;
            if !this.PendingObjectPtr.is_null() {
                out[165] = if (*this.PendingObjectPtr).Trigger.Ptr.is_null() {
                    -1
                } else {
                    (*(*this.PendingObjectPtr).Trigger.Ptr).Idx as i64
                };
            }
            out[166] = r.ListCurrentIndex as i64;
            out[167] = r.InputPos as i64;
            out[168] = this.TacLeptonWidth as i64;
            out[169] = this.TacLeptonHeight as i64;
        }
        out[49] = r.ClearListCalls as i64;
        for i in 0..9 {
            out[50 + i] = r.PrepForAddCalls[i] as i64;
        }
        out[59] = r.CreateOneOfCalls as i64;
        out[60] = r.LastCreateHouse as i64;
        out[61] = r.UnlimboCalls as i64;
        out[62] = r.LastUnlimboCoord as i64;
        out[63] = r.UnlimboScenarioInit as i64;
        out[64] = r.MarkCalls as i64;
        out[65] = r.LastMark as i64;
        out[66] = r.LastMarkIdx as i64;
        out[67] = r.CanEnterCalls as i64;
        out[68] = r.LastCanEnterCell as i64;
        out[69] = r.CellOccupierCalls as i64;
        out[70] = r.RecalcCalls as i64;
        out[71] = r.WallUpdateCalls as i64;
        out[72] = r.ConcreteCalcCalls as i64;
        out[73] = r.SetOccupyBitCalls as i64;
        out[74] = r.LastSetOccupyCoord;
        out[75] = r.SpotFreeCalls as i64;
        out[76] = r.ClosestCalls as i64;
        out[77] = r.SetCursorPosCalls as i64;
        out[78] = r.SetCursorShapeCalls as i64;
        out[79] = r.LastCursorShapeNull as i64;
        out[80] = r.LastCursorShapeFirst as i64;
        out[81] = r.DefaultMouseCalls as i64;
        out[82] = r.LastDefaultMouse as i64;
        out[83] = r.OverrideMouseCalls as i64;
        out[84] = r.LastOverrideMouse as i64;
        out[85] = r.HidClearCalls as i64;
        out[86] = r.FlagRedrawCalls as i64;
        out[87] = r.LastFlagRedraw as i64;
        out[88] = r.RenderCalls as i64;
        out[89] = r.OverpassCalls as i64;
        out[90] = r.OverpassValue as i64;
        out[91] = r.VerifyHouseCalls as i64;
        out[92] = r.LastVerifyHouse as i64;
        out[93] = r.CycleHouseCalls as i64;
        out[94] = r.LastCycleHouse as i64;
        out[95] = r.HouseAsPointerCalls as i64;
        out[96] = r.LastHouseArg as i64;
        out[97] = r.InputCalls as i64;
        out[98] = r.AddTailCalls as i64;
        out[99] = r.DrawAllCalls as i64;
        out[100] = r.TurnOnCalls as i64;
        out[101] = r.TurnOffCalls as i64;
        out[102] = r.ListAddItemCalls as i64;
        out[103] = r.ListCtorCalls as i64;
        out[104] = r.TextButtonCtorCalls as i64;
        out[105] = r.MFCDRetrieveCalls as i64;
        out[106] = r.DialogBoxCalls as i64;
        out[107] = r.LastDialogX as i64;
        out[108] = r.LastDialogY as i64;
        out[109] = r.LastDialogW as i64;
        out[110] = r.LastDialogH as i64;
        out[111] = r.DrawCaptionCalls as i64;
        out[112] = r.LastCaptionId as i64;
        out[113] = r.DrawBoxCalls as i64;
        out[114] = r.LastDrawBoxStyle as i64;
        out[115] = r.ChangeWindowCalls as i64;
        out[116] = r.LastWindow as i64;
        out[117] = r.SetLogicPageCalls as i64;
        out[118] = r.HideMouseCalls as i64;
        out[119] = r.ShowMouseCalls as i64;
        out[120] = r.CallBackCalls as i64;
        out[121] = r.FancyTextCalls as i64;
        out[122] = r.LastFancyFlags as i64;
        out[123] = r.FillRectCalls as i64;
        out[124] = r.DrawLineCalls as i64;
        out[125] = r.GetColorSchemeCalls as i64;
        out[126] = r.WWMessageBoxCalls as i64;
        out[127] = r.FindOrMakeCalls as i64;
        out[128] = r.ObjectDeleteCalls as i64;
        out[129] = r.LastDeletedTemplate as i64;
        out[130] = hash_buf(&r.LastFancyText);
        out[131] = hash_buf(&r.LastMessageBoxText);
        out[132] = hash_buf(&r.LastMFCDName);
        out[133] = r.DisplayCalls as i64;
        out[134] = r.LastDisplayX as i64;
        out[135] = r.LastDisplayY as i64;
        out[136] = r.LastDisplayWindow as i64;
        out[137] = r.LastDisplayHouse as i64;
        out[138] = r.OccupyListCalls as i64;
        out[139] = r.FullNameCalls as i64;
        out[140] = r.AttachCalls as i64;
        out[141] = r.ClickCellCalcCalls as i64;
        out[142] = r.CellObjectCalls as i64;
        out[143] = r.BaseIsBuiltCalls as i64;
        out[144] = r.BaseGetBuildingCalls as i64;
        out[145] = generated::WindowList_34_get()[0][0] as i64;
        out[146] = generated::WindowList_34_get()[0][1] as i64;
        out[147] = generated::WindowList_34_get()[0][2] as i64;
        out[148] = generated::WindowList_34_get()[0][3] as i64;
        out[149] = *generated::WinW_35_get() as i64;
        out[150] = *generated::WinH_36_get() as i64;
        if !m.is_null() {
            let this = &*m;
            out[170] = this.Changed as i64;
            out[171] = this.LMouseDown as i64;
            out[172] = if this.CurTeam.is_null() {
                -1
            } else {
                (*this.CurTeam).Idx as i64
            };
            out[173] = if this.GrabbedObject.is_null() {
                -1
            } else {
                (*this.GrabbedObject).Idx as i64
            };
            out[174] = this.GrabOffset as i64;
            out[175] = this.LastClickTime as i64;
            out[176] = hash_buf(generated::HealthBuf_54_get());
            out[177] = this.MissionList.is_null() as i64;
            out[178] = if this.MissionList.is_null() {
                -99
            } else {
                (*this.MissionList).SelectedIndex as i64
            };
            out[179] = if this.HealthGauge.is_null() {
                -99
            } else {
                (*this.HealthGauge).Value as i64
            };
            out[180] = if this.HealthGauge.is_null() {
                -99
            } else {
                (*this.HealthGauge).Maximum as i64
            };
            out[181] = if this.FacingDial.is_null() {
                -99
            } else {
                (*this.FacingDial).Direction as i64
            };
            out[182] = if this.BaseGauge.is_null() {
                -99
            } else {
                (*this.BaseGauge).Value as i64
            };
            out[183] = if this.BaseGauge.is_null() {
                -99
            } else {
                (*this.BaseGauge).Maximum as i64
            };
            out[184] = if this.Sellable.is_null() {
                -99
            } else {
                (*this.Sellable).OnOff as i64
            };
            out[185] = if this.Rebuildable.is_null() {
                -99
            } else {
                (*this.Rebuildable).OnOff as i64
            };
            out[186] = this.MapArea.is_null() as i64;
            out[187] = this.HealthText.is_null() as i64;
            out[188] = this.BaseLabel.is_null() as i64;
            out[189] = generated::CurrentObject_50_get().Count_ as i64;
            out[190] = if generated::CurrentObject_50_get().Count_ > 0 {
                (*generated::CurrentObject_50_get().Items[0]).Idx as i64
            } else {
                -1
            };
            out[195] = generated::Scen_25_get().Waypoint[0] as i64;
            out[196] = generated::Scen_25_get().Waypoint[1] as i64;
            out[197] = generated::Scen_25_get().CarryOverMoney as i64;
            out[198] = generated::Buttons_51_get().is_null() as i64;
            out[199] = generated::Session_40_get().Type as i64;
        }
        out[191] = *generated::Debug_Map_41_get() as i64;
        out[192] = generated::TickCountClass::operator_call(generated::TickCount_44_get()) as i64;
        out[193] = *generated::UnknownKey_67_get() as i64;
        out[194] = *generated::Frame_45_get() as i64;
        out[200] = r.StubPlacementDialogCalls as i64;
        out[201] = r.StubStartPlacementCalls as i64;
        out[202] = r.StubPlaceObjectCalls as i64;
        out[203] = r.StubCancelPlacementCalls as i64;
        out[204] = r.StubPlaceNextCalls as i64;
        out[205] = r.StubPlacePrevCalls as i64;
        out[206] = r.StubPlaceNextCategoryCalls as i64;
        out[207] = r.StubPlacePrevCategoryCalls as i64;
        out[208] = r.StubPlaceHomeCalls as i64;
        out[209] = r.StubToggleHouseCalls as i64;
        out[210] = r.StubSetHouseButtonsCalls as i64;
        out[211] = r.StubStartTriggerPlacementCalls as i64;
        out[212] = r.StubStopTriggerPlacementCalls as i64;
        out[213] = r.StubPlaceTriggerCalls as i64;
        out[214] = r.StubStartBaseBuildingCalls as i64;
        out[215] = r.StubCancelBaseBuildingCalls as i64;
        out[216] = r.StubBuildBaseToCalls as i64;
        out[217] = r.LastBuildBasePercent as i64;
        out[218] = r.StubNewScenarioCalls as i64;
        out[219] = r.StubLoadScenarioCalls as i64;
        out[220] = r.StubSaveScenarioCalls as i64;
        out[221] = r.StubSizeMapCalls as i64;
        out[222] = r.StubScenarioDialogCalls as i64;
        out[223] = r.StubHandleTriggersCalls as i64;
        out[224] = r.StubSelectTriggerCalls as i64;
        out[225] = r.StubHandleTeamsCalls as i64;
        out[226] = r.StubSelectTeamCalls as i64;
        out[227] = r.StubTeamMembersCalls as i64;
        out[228] = r.DoMenuCalls as i64;
        out[229] = r.DoMenuResult as i64;
        out[230] = r.StartScenarioCalls as i64;
        out[231] = r.GoEditorCalls as i64;
        out[232] = r.LastGoEditorValue as i64;
        out[233] = r.EmergencyExitCalls as i64;
        out[234] = r.MonoPrintfCalls as i64;
        out[235] = r.MonoClearCalls as i64;
        out[236] = r.FlagCellCalls as i64;
        out[237] = r.TextStringCalls as i64;
        out[238] = r.MainLoopCalls as i64;
        out[239] = r.PaletteSetCalls as i64;
        out[240] = r.MouseOneTimeCalls as i64;
        out[241] = r.MouseInitIOCalls as i64;
        out[242] = r.MouseAICalls as i64;
        out[243] = r.MouseDrawItCalls as i64;
        out[244] = r.MouseReadINICalls as i64;
        out[245] = r.MouseWriteINICalls as i64;
        out[246] = r.MouseScrollMapCalls as i64;
        out[247] = r.UnselectAllCalls as i64;
        out[248] = r.SetTacticalCalls as i64;
        out[249] = r.LastTacticalCoord as i64;
        out[250] = r.AddButtonCalls as i64;
        out[251] = hash_seq_i32(&r.AddSeq[..r.AddSeqLen.max(0) as usize]);
        out[252] = r.RemoveButtonCalls as i64;
        out[253] = hash_seq_i32(&r.RemoveSeq[..r.RemoveSeqLen.max(0) as usize]);
        out[254] = r.SelectCalls as i64;
        out[255] = r.LastSelectedIdx as i64;
        out[256] = r.NextObjectCalls as i64;
        out[257] = r.EditCtorCalls as i64;
        out[258] = r.EditSetFocusCalls as i64;
        out[259] = r.ControlFlagRedrawCalls as i64;
        out[260] = r.MapFlagRedrawCalls as i64;
        out[261] = r.GaugeSetValueCalls as i64;
        out[262] = r.LastGaugeValue as i64;
        out[263] = r.MissionNameCalls as i64;
        out[264] = r.DownResult as i64;
        out[265] = r.UnselectCalls as i64;
        out[266] = r.ClearOccupyCalls as i64;
        out[267] = r.LastClearOccupyCoord;
        out[268] = r.LastMoveFacing as i64;
        out[269] = r.LastCursorPosCell as i64;
        out[270] = hash_buf(&r.LastStartScenarioName);
        out[271] = r.WWMessageBoxResult as i64;
        out[272] = r.TickCountValue as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEdit::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEdit));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_placement_dialog(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).placement_dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_start_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).start_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).place_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cancel_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).cancel_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_next(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_next()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_prev(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_prev()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_next_category(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_next_category()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_prev_category(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_prev_category()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_home(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_home()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_toggle_house(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).toggle_house()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_set_house_buttons(ptr: *mut c_void, house: i32, base_id: i32) {
    (*(ptr as *mut MapEdit)).set_house_buttons(house as i8, base_id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_start_trigger_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).start_trigger_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_stop_trigger_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).stop_trigger_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_trigger(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_trigger()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_start_base_building(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).start_base_building()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cancel_base_building(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).cancel_base_building()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_build_base_to(ptr: *mut c_void, percent: i32) {
    (*(ptr as *mut MapEdit)).build_base_to(percent)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_clear_list(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).clear_list()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_record_get() -> *mut MapeditStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_type_count_set(category: i32, count: i32) {
    type_count_set(category, count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_object_set(idx: i32, field: i32, value: i64) {
    object_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_object_occupy_set(idx: i32, pos: i32, value: i64) {
    object_occupy_set(idx, pos, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_object_name_set(idx: i32, name: *const c_char) {
    if name.is_null() {
        return;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return,
    };
    object_name_set(idx, n)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_input_set(pos: i32, key: i32) {
    input_set(pos, key)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_list_index_set(idx: i32) {
    list_index_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cell_set(cell: i32, field: i32, value: i64) {
    cell_set(cell, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_pooled_set(idx: i32, field: i32, value: i64) {
    pooled_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_base_node_set(pos: i32, ty: i32, cell: i64) {
    base_node_set(pos, ty, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_base_house_set(house: i32) {
    base_house_set(house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_base_built_set(pos: i32, built: i32) {
    base_built_set(pos, built)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_scen_percent_set(percent: i32) {
    scen_percent_set(percent)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_verify_house_set(result: i32) {
    verify_house_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cycle_house_set(result: i32) {
    cycle_house_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_house_null_set(value: i32) {
    house_null_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_can_enter_set(result: i32) {
    can_enter_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_spot_free_set(result: i32) {
    spot_free_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_closest_spot_set(coord: i64) {
    closest_spot_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_pixel_coord_set(coord: i64) {
    pixel_coord_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cell_object_set(idx: i32) {
    cell_object_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_click_cell_set(cell: i32) {
    click_cell_set(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_find_or_make_set(is_null: i32) {
    find_or_make_set(is_null)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_trigger_set(idx: i32, attaches: i32) {
    trigger_set(idx, attaches)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cur_trigger_set(idx: i32) {
    cur_trigger_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_overpass_set(value: i32) {
    overpass_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_set_field(ptr: *mut c_void, field: i32, value: i64) {
    set_field((*(ptr as *mut MapEdit)).raw, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_new_list() -> *mut c_void {
    new_list() as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_destroy_list(ptr: *mut c_void) {
    destroy_list(ptr as *mut ListClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_set_house_list(ptr: *mut c_void, list: *mut c_void) {
    set_house_list((*(ptr as *mut MapEdit)).raw, list as *mut ListClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_one_time(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).one_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_init_io(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).init_io()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_ai(ptr: *mut c_void, input: *mut i32, x: i32, y: i32) {
    (*(ptr as *mut MapEdit)).ai(&mut *input, x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_draw_it(ptr: *mut c_void, forced: i32) {
    (*(ptr as *mut MapEdit)).draw_it(forced != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_scroll_map(
    ptr: *mut c_void,
    facing: i32,
    distance: *mut i32,
    really: i32,
) -> i32 {
    (*(ptr as *mut MapEdit)).scroll_map(facing, &mut *distance, really != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_read_ini(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).read_ini()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_write_ini(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).write_ini()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_detach(ptr: *mut c_void, obj: *mut c_void) {
    (*(ptr as *mut MapEdit)).detach(obj as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_get_waypoint_name(ptr: *mut c_void, buf: *mut c_char) -> i32 {
    (*(ptr as *mut MapEdit)).get_waypoint_name(buf) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_update_waypoint(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEdit)).update_waypoint(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_add_to_list(ptr: *mut c_void, obj: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).add_to_list(obj as *const ObjectTypeClass) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_main_menu(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).main_menu()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_ai_menu(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).ai_menu()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_mouse_moved(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).mouse_moved() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_fatal(ptr: *mut c_void, txt: i32) {
    (*(ptr as *mut MapEdit)).fatal(txt)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_verify_house(
    ptr: *mut c_void,
    house: i32,
    objtype: *mut c_void,
) -> i32 {
    (*(ptr as *mut MapEdit)).verify_house(house as i8, objtype as *const ObjectTypeClass) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cycle_house(
    ptr: *mut c_void,
    cur: i32,
    objtype: *mut c_void,
) -> i32 {
    (*(ptr as *mut MapEdit)).cycle_house(cur as i8, objtype as *const ObjectTypeClass) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_select_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).select_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_select_next(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).select_next()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_popup_controls(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).popup_controls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_grab_object(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).grab_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_move_grabbed_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).move_grabbed_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_change_house(ptr: *mut c_void, house: i32) -> i32 {
    (*(ptr as *mut MapEdit)).change_house(house as i8) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_do_menu_set(result: i32, unknown_key: i32) {
    do_menu_set(result, unknown_key)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_main_loop_set(result: i32) {
    main_loop_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_wwmessagebox_result_set(result: i32) {
    wwmessagebox_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_placement_dialog_result_set(result: i32) {
    placement_dialog_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_place_object_result_set(result: i32) {
    place_object_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_new_scenario_result_set(result: i32) {
    new_scenario_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_load_scenario_result_set(result: i32) {
    load_scenario_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_save_scenario_result_set(result: i32) {
    save_scenario_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_size_map_result_set(result: i32) {
    size_map_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_scenario_dialog_result_set(result: i32) {
    scenario_dialog_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_select_trigger_result_set(result: i32) {
    select_trigger_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_select_team_result_set(result: i32) {
    select_team_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_team_members_result_set(result: i32) {
    team_members_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_scroll_map_result_set(result: i32) {
    scroll_map_result_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_tick_count_set(value: i32) {
    tick_count_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_down_set(value: i32) {
    down_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_debug_map_set(value: i32) {
    debug_map_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_session_type_set(value: i32) {
    session_type_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_base_node_building_set(pos: i32, pooled_idx: i32) {
    base_node_building_set(pos, pooled_idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_house_flag_home_set(house: i32, cell: i64) {
    house_flag_home_set(house, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_pooled_name_set(idx: i32, name: *const c_char) {
    if name.is_null() {
        return;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return,
    };
    pooled_name_set(idx, n)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_current_add(idx: i32) {
    current_add(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_debug_flag_set(value: i32) {
    debug_flag_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_scen_waypoint_set(idx: i32, cell: i64) {
    scen_waypoint_set(idx, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_add_to_list_idx(ptr: *mut c_void, idx: i32) -> i32 {
    add_to_list_idx((*(ptr as *mut MapEdit)).raw, idx) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_verify_house_idx(
    ptr: *mut c_void,
    house: i32,
    idx: i32,
) -> i32 {
    verify_house_idx((*(ptr as *mut MapEdit)).raw, house as i8, idx) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_cycle_house_idx(ptr: *mut c_void, cur: i32, idx: i32) -> i32 {
    cycle_house_idx((*(ptr as *mut MapEdit)).raw, cur as i8, idx) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_grabbed_set_pooled(ptr: *mut c_void, idx: i32) {
    grabbed_set_pooled((*(ptr as *mut MapEdit)).raw, idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_current_obj0(ptr: *mut c_void) -> *mut c_void {
    current_obj0((*(ptr as *mut MapEdit)).raw) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_buttons_set_basegauge(ptr: *mut c_void) {
    buttons_set_basegauge((*(ptr as *mut MapEdit)).raw)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_prep_for_add(category: i32) {
    prep_for_add(category)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_next_object_set(idx: i32) {
    next_object_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut MapEdit)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_unused(_p: *mut c_void) {}
