//! `MapEditClass` routines from `TIBERIANDAWN/MAPEDIT.CPP` plus the
//! included `TIBERIANDAWN/MAPEDSEL.CPP`, translated.
//!
//! The scenario-editor core: construction, `One_Time` popup-control
//! creation, `Init_IO`, the `AI` editor loop (placement, trigger
//! placement, waypoint/flag keys, popup-control buttons), `Draw_It`,
//! `Mouse_Moved`, `Main_Menu`/`AI_Menu`, `Verify_House`/`Cycle_House`,
//! and the object-selection routines from MAPEDSEL (`Select_Object`,
//! `Select_Next`, `Popup_Controls`, `Grab_Object`,
//! `Move_Grabbed_Object`, `Change_House`).
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the `cnc_mapedit` (RA) precedent this
//! unit is translated with the guard defined in the stub header,
//! so the shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapedit_td/mapedittdstub.h`)
//! carries the reached slice over a scripted recorder: the
//! MouseClass/MapClass state, pooled created objects and type
//! tables with scripted results, the cell grid and AI base node
//! list, recorder stubs for the placement/dialog/team methods
//! owned by the sibling units, and drawing/mouse recorders. The
//! stub TU is translated with the unit; this crate mirrors the
//! record accessors. `tools/patch_mapedit_td_output.py` flattens
//! the class chains and stabilises the recorder names.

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    BaseClass, BaseNodeClass, BaseNodeList, BuildingClass, CellClass, ControlClass, Dial8Class,
    FacingClass, GadgetClass, GaugeClass, HouseClass, InfantryClass, ListClass, MapEditClass,
    MapeditTdStubRecord, MissionClass, MouseClass, ObjectClass, ObjectTypeClass, RemapControlType,
    SelectedObjectsType, TechnoClass, TechnoTypeClass, TextButtonClass, TextLabelClass,
    TriColorGaugeClass, TriggerClass, UnitClass,
};

use std::ffi::{c_char, c_void};

/// TD `HousesType` (plain int in the stub closure).
pub type HousesType = i32;

/// `printf` shim for `Fatal`'s `printf("%s\n", txt)` (txt is an
/// int in the shipped source; the value is discarded).
pub unsafe fn cnc_printf(_fmt: *const c_char, _txt: i32) -> i32 {
    0
}

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (zero-initialised editor state;
/// shipped ctor defaults applied by `new`).
pub struct MapEditTd {
    raw: *mut MapEditClass,
}

impl MapEditTd {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MapEditClass>() }));
        unsafe {
            // Shipped MapEditClass ctor defaults (MAPEDIT.CPP).
            (*raw).ScenVar = generated::ScenarioVarType_SCEN_VAR_A;
            (*raw).ObjCount = 0;
            (*raw).LastChoice = 0;
            (*raw).LastHouse = 0; // HOUSE_GOOD
            (*raw).GrabbedObject = std::ptr::null_mut();
            for i in 0..8 {
                (*raw).NumType[i] = 0;
                (*raw).TypeOffset[i] = 0;
            }
            (*raw).PendingHouse = -1; // HOUSE_NONE (MouseClass ctor)
            for i in 0..28 {
                (*raw).Waypoint[i] = -1;
            }
            (*raw).Waypoint[26] = 0; // WAYPT_HOME
            (*raw).CurrentCell = 0;
            (*raw).CurTrigger = std::ptr::null_mut();
            (*raw).Changed = 0;
            (*raw).LMouseDown = 0;
            (*raw).BaseBuilding = 0;
            (*raw).BasePercent = 100;
        }
        Self { raw }
    }

    pub fn raw(&self) -> *mut MapEditClass {
        self.raw
    }

    pub fn one_time(&mut self) {
        unsafe { MapEditClass::One_Time(self.raw) }
    }

    pub fn init_io(&mut self) {
        unsafe { MapEditClass::Init_IO(self.raw) }
    }

    pub fn ai(&mut self, input: &mut i32, x: i32, y: i32) {
        unsafe { MapEditClass::AI(self.raw, input, x, y) }
    }

    pub fn draw_it(&mut self, forced: bool) {
        unsafe { MapEditClass::Draw_It(self.raw, forced) }
    }

    pub fn scroll_map(&mut self, facing: i32, distance: &mut i32, really: bool) -> bool {
        unsafe { MapEditClass::Scroll_Map(self.raw, facing, distance, really) }
    }

    pub fn read_ini(&mut self, buffer: *mut c_char) {
        unsafe { MapEditClass::Read_INI(self.raw, buffer) }
    }

    pub fn write_ini(&mut self, buffer: *mut c_char) {
        unsafe { MapEditClass::Write_INI(self.raw, buffer) }
    }

    pub fn detach(&mut self, obj: *mut ObjectClass) {
        unsafe { MapEditClass::Detach(self.raw, obj) }
    }

    pub fn clear_list(&mut self) {
        unsafe { MapEditClass::Clear_List(self.raw) }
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

    pub fn verify_house(&mut self, house: HousesType, objtype: *const ObjectTypeClass) -> bool {
        unsafe { MapEditClass::Verify_House(self.raw, house, objtype) }
    }

    pub fn cycle_house(&mut self, cur: HousesType, objtype: *const ObjectTypeClass) -> HousesType {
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

    pub fn change_house(&mut self, house: HousesType) -> bool {
        unsafe { MapEditClass::Change_House(self.raw, house) }
    }

    pub fn set_field(&mut self, field: i32, value: i64) {
        unsafe {
            let this = &mut *self.raw;
            match field {
                0 => this.Changed = value as i32,
                1 => this.LMouseDown = value as i32,
                2 => this.BaseBuilding = value as i32,
                3 => this.BasePercent = value as i32,
                4 => this.LastHouse = value as HousesType,
                5 => this.LastChoice = value as i32,
                6 => this.CurrentCell = value as i32,
                7 => this.TacPixelX = value as i32,
                8 => this.TacPixelY = value as i32,
                9 => this.TacLeptonWidth = value as i16,
                10 => this.TacLeptonHeight = value as i16,
                11 => this.TacticalCoord = value as i32,
                12 => this.ZoneCell = value as i32,
                13 => this.TotalValue = value as i32,
                14 => this.CarryOverMoney = value as i32,
                15 => this.PendingHouse = value as HousesType,
                16 => this.LastClickTime = value as u32,
                17 => this.GrabOffset = value as i32,
                _ => {}
            }
        }
    }

    pub fn set_pending_object(&mut self, type_idx: i32) {
        init();
        unsafe {
            (*self.raw).PendingObject = if type_idx < 0 {
                std::ptr::null()
            } else {
                let table = generated::TypeTable_49_get();
                table.as_ptr().add(type_idx as usize) as *const ObjectTypeClass
            };
        }
    }

    pub fn set_grabbed_object(&mut self, pooled_idx: i32) {
        init();
        unsafe {
            (*self.raw).GrabbedObject = if pooled_idx < 0 {
                std::ptr::null_mut()
            } else {
                let table = generated::PooledObjects_50_get_mut();
                &raw mut table[pooled_idx as usize] as *mut ObjectClass
            };
        }
    }

    pub fn set_cur_trigger(&mut self, idx: i32) {
        init();
        unsafe {
            (*self.raw).CurTrigger = if idx < 0 {
                std::ptr::null_mut()
            } else {
                let table = generated::TriggerTable_52_get_mut();
                &mut table[idx as usize] as *mut TriggerClass
            };
        }
    }

    pub fn set_waypoint(&mut self, idx: i32, cell: i32) {
        unsafe {
            if idx >= 0 && idx < 28 {
                (*self.raw).Waypoint[idx as usize] = cell;
            }
        }
    }
}

impl Drop for MapEditTd {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapeditTdStubRecord {
    init();
    unsafe { generated::CNC_MAPEDIT_TD_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDIT_TD_Record_Reset() }
}

pub fn object_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_Object_Set(idx, field, value) }
}

pub fn type_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_Type_Set(idx, field, value) }
}

pub fn type_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDIT_TD_TypeName_Set(idx, name) }
}

pub fn cell_set(cell: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_Cell_Set(cell, field, value) }
}

pub fn cell_trigger_set(cell: i32, tidx: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_CellTrigger_Set(cell, tidx) }
}

pub fn house_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_House_Set(idx, field, value) }
}

pub fn house_count_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_HouseCount_Set(value) }
}

pub fn base_node_set(pos: i32, pooled_idx: i32, coord: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_BaseNode_Set(pos, pooled_idx, coord) }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_Mouse_Set(x, y) }
}

pub fn tick_set(value: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_Tick_Set(value) }
}

pub fn frame_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_Frame_Set(value) }
}

pub fn unknown_key_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_UnknownKey_Set(value) }
}

pub fn debug_set(which: i32, value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_Debug_Set(which, value) }
}

pub fn scen_player_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_ScenPlayer_Set(value) }
}

pub fn scenario_init_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_ScenarioInit_Set(value) }
}

pub fn do_menu_set(pos: i32, result: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_DoMenu_Set(pos, result) }
}

pub fn message_box_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_MessageBox_Set(result) }
}

pub fn ww_get_profile_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_WWGetProfile_Set(result) }
}

pub fn keyboard_down_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_KeyboardDown_Set(result) }
}

pub fn click_cell_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_ClickCell_Set(value) }
}

pub fn cell_object_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_CellObject_Set(value) }
}

pub fn pixel_coord_set(value: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_PixelCoord_Set(value) }
}

pub fn spot_free_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_SpotFree_Set(result) }
}

pub fn closest_spot_set(value: i64) {
    unsafe { generated::CNC_MAPEDIT_TD_ClosestSpot_Set(value) }
}

pub fn can_enter_set(result: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_CanEnter_Set(result) }
}

pub fn list_index_set(value: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_ListIndex_Set(value) }
}

pub fn map_cell_set(x: i32, y: i32, w: i32, h: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_MapCell_Set(x, y, w, h) }
}

pub fn scenario_name_set(name: *const c_char) {
    unsafe { generated::CNC_MAPEDIT_TD_ScenarioName_Set(name) }
}

pub fn result_set(which: i32, result: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_Result_Set(which, result) }
}

pub fn current_object_set(idx: i32, count: i32) {
    unsafe { generated::CNC_MAPEDIT_TD_CurrentObject_Set(idx, count) }
}

pub fn pooled_ptr(idx: i32) -> *mut ObjectClass {
    init();
    unsafe { generated::CNC_MAPEDIT_TD_Pooled_Ptr(idx) }
}

pub fn type_ptr(idx: i32) -> *const ObjectTypeClass {
    init();
    unsafe { generated::CNC_MAPEDIT_TD_Type_Ptr(idx) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapedit_td_snapshot`).
pub const SNAPSHOT_LEN: usize = 275;

fn hash_cstr(ptr: *const c_char) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let bytes = unsafe { std::ffi::CStr::from_ptr(ptr) }.to_bytes();
    hash_bytes(bytes)
}

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_buf(buf: &[c_char]) -> i64 {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    hash_bytes(&buf[..end].iter().map(|&c| c as u8).collect::<Vec<_>>())
}

fn hash_seq(seq: &[i32]) -> i64 {
    let mut h: u64 = 5381;
    for &v in seq {
        h = h.wrapping_mul(33).wrapping_add(v as u64);
    }
    h as i64
}

fn pooled_index(ptr: *const ObjectClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::PooledObjects_50_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<UnitClass>();
        if off < 8 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn type_index(ptr: *const ObjectTypeClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::TypeTable_49_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TechnoTypeClass>();
        if off < 64 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn trigger_index(ptr: *const TriggerClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::TriggerTable_52_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TriggerClass>();
        if off < 8 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn house_index(ptr: *const HouseClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::HouseTable_51_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<HouseClass>();
        if off < 16 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

/// The numeric snapshot: MapEdit placement fields, then the
/// recorder counters and last-call arguments (strings hashed).
pub fn snapshot_values(m: *const MapEditClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[0] = this.ScenVar as i64;
            out[1] = this.ObjCount as i64;
            out[2] = this.LastChoice as i64;
            out[3] = this.LastHouse as i64;
            out[4] = pooled_index(this.GrabbedObject);
            out[5] = this.GrabOffset as i64;
            out[6] = this.LastClickTime as i64;
            out[7] = this.CurTrigger.is_null() as i64;
            out[8] = trigger_index(this.CurTrigger);
            out[9] = this.CurTeam.is_null() as i64;
            out[10] = this.Changed as i64;
            out[11] = this.LMouseDown as i64;
            out[12] = this.BaseBuilding as i64;
            out[13] = this.BasePercent as i64;
            for i in 0..8 {
                out[14 + i] = this.NumType[i] as i64;
                out[22 + i] = this.TypeOffset[i] as i64;
            }
            for i in 0..4 {
                out[30 + i] = type_index(this.Objects[i]);
            }
            out[34] = this.GDIButton.is_null() as i64;
            out[35] = this.MissionList.is_null() as i64;
            out[36] = this.HealthGauge.is_null() as i64;
            out[37] = this.FacingDial.is_null() as i64;
            out[38] = this.MapArea.is_null() as i64;
            out[39] = this.HealthText.is_null() as i64;
            out[40] = this.BaseGauge.is_null() as i64;
            out[41] = this.BaseLabel.is_null() as i64;
            out[42] = this.CurrentCell as i64;
            out[43] = this.TacticalCoord as i64;
            out[44] = this.ZoneCell as i64;
            out[45] = this.TacPixelX as i64;
            out[46] = this.TacPixelY as i64;
            out[47] = this.TacLeptonWidth as i64;
            out[48] = this.TacLeptonHeight as i64;
            out[49] = this.PendingObject.is_null() as i64;
            out[50] = type_index(this.PendingObject);
            out[51] = this.PendingHouse as i64;
            out[52] = this.TotalValue as i64;
            out[53] = this.CarryOverMoney as i64;
            out[54] = this.Waypoint[0] as i64;
            out[55] = this.Waypoint[26] as i64;
            out[56] = this.Waypoint[27] as i64;
        }
        {
            let cell0 = &generated::CellTable_23_get()[0];
            out[57] = cell0.IsWaypoint as i64;
            out[58] = cell0.IsTrigger as i64;
            out[59] = cell0.TType as i64;
            out[60] = trigger_index(cell0.Trigger);
            out[61] = pooled_index(cell0.Occupier);
        }
        {
            let cur = generated::CurrentObject_25_get();
            out[62] = cur.Count_ as i64;
            out[63] = if cur.Count_ > 0 {
                pooled_index(cur.Items[0])
            } else {
                -1
            };
            if cur.Count_ > 0 && !cur.Items[0].is_null() {
                let o = &*cur.Items[0];
                out[64] = o.RTTI as i64;
                out[65] = o.Coord as i64;
                out[66] = o.Strength as i64;
                out[67] = o.Mission as i64;
                out[68] = o.OwnerHouse as i64;
                out[69] = type_index(o.TypePtr as *const ObjectTypeClass);
                out[70] = trigger_index(o.Trigger);
                let t = &*(cur.Items[0] as *const TechnoClass);
                out[71] = t.PrimaryFacing.Value as i64;
                out[72] = house_index(t.House);
                let u = &*(cur.Items[0] as *const UnitClass);
                out[73] = u.SecondaryFacing.Value as i64;
            }
        }
        {
            let base = generated::Base_24_get();
            out[74] = base.Nodes.Count_ as i64;
            if base.Nodes.Count_ > 0 {
                out[75] = pooled_index(base.Nodes.Items[0].Building as *const ObjectClass);
                out[76] = base.Nodes.Items[0].Coord as i64;
            }
        }
        out[77] = *generated::Debug_Map_40_get() as i64;
        out[78] = *generated::Debug_Flag_41_get() as i64;
        out[79] = *generated::Debug_Passable_42_get() as i64;
        out[80] = *generated::ScenarioInit_37_get() as i64;
        out[81] = *generated::Frame_38_get() as i64;
        out[82] = *generated::UnknownKey_39_get() as i64;
        out[83] = *generated::ScenPlayer_19_get() as i64;
        out[84] = hash_buf(generated::HealthBuf_35_get());
        out[100] = r.MouseOneTimeCalls as i64;
        out[101] = r.MouseInitIOCalls as i64;
        out[102] = r.MouseAICalls as i64;
        out[103] = r.LastMouseAIInput as i64;
        out[104] = r.MouseDrawItCalls as i64;
        out[105] = r.MouseReadINICalls as i64;
        out[106] = r.MouseWriteINICalls as i64;
        out[107] = r.MouseScrollMapCalls as i64;
        out[108] = r.RenderCalls as i64;
        out[109] = r.UnselectAllCalls as i64;
        out[110] = r.SetTacticalCalls as i64;
        out[111] = r.LastTacticalCoord;
        out[112] = r.SetCursorPosCalls as i64;
        out[113] = r.LastCursorPosCell as i64;
        out[114] = r.ControlCtorCalls as i64;
        out[115] = r.TextButtonCtorCalls as i64;
        out[116] = r.ListCtorCalls as i64;
        out[117] = r.GaugeCtorCalls as i64;
        out[118] = r.TriColorCtorCalls as i64;
        out[119] = r.DialCtorCalls as i64;
        out[120] = r.TextLabelCtorCalls as i64;
        out[121] = r.GaugeSetValueCalls as i64;
        out[122] = r.LastGaugeValue as i64;
        out[123] = r.GaugeSetMaximumCalls as i64;
        out[124] = r.LastGaugeMaximum as i64;
        out[125] = r.ThumbCalls as i64;
        out[126] = r.RedLimitCalls as i64;
        out[127] = r.YellowLimitCalls as i64;
        out[128] = r.AddItemCalls as i64;
        out[129] = r.LastAddItemHash;
        out[130] = r.ListIndexOverride as i64;
        out[131] = r.AddButtonCalls as i64;
        out[132] = r.RemoveButtonCalls as i64;
        out[133] = hash_seq(&r.AddSeq[..r.AddSeqLen.max(0) as usize]);
        out[134] = hash_seq(&r.RemoveSeq[..r.RemoveSeqLen.max(0) as usize]);
        out[135] = r.DoMenuCalls as i64;
        out[136] = r.DoMenuPos as i64;
        out[137] = r.LastDoMenuHash;
        out[138] = r.MessageBoxCalls as i64;
        out[139] = r.MessageBoxResult as i64;
        out[140] = r.LastMessageHash;
        out[141] = r.GoEditorCalls as i64;
        out[142] = r.LastGoEditorValue as i64;
        out[143] = r.ProgEndCalls as i64;
        out[144] = r.StartScenarioCalls as i64;
        out[145] = hash_cstr(r.LastStartScenarioName.as_ptr());
        out[146] = r.WWGetProfileCalls as i64;
        out[147] = r.WWGetProfileResult as i64;
        out[148] = r.LastWWGetSectionHash;
        out[149] = r.LastWWGetKeyHash;
        out[150] = r.WWWriteProfileCalls as i64;
        out[151] = r.LastWWWriteValue as i64;
        out[152] = r.SetHouseButtonsCalls as i64;
        out[153] = r.LastHouseButtonsHouse as i64;
        out[154] = r.LastHouseButtonsBase as i64;
        out[155] = r.StubPlacementDialogCalls as i64;
        out[156] = r.PlacementDialogResult as i64;
        out[157] = r.StubStartPlacementCalls as i64;
        out[158] = r.StubPlaceObjectCalls as i64;
        out[159] = r.PlaceObjectResult as i64;
        out[160] = r.StubCancelPlacementCalls as i64;
        out[161] = r.StubPlaceNextCalls as i64;
        out[162] = r.StubPlacePrevCalls as i64;
        out[163] = r.StubPlaceNextCategoryCalls as i64;
        out[164] = r.StubPlacePrevCategoryCalls as i64;
        out[165] = r.StubPlaceHomeCalls as i64;
        out[166] = r.StubToggleHouseCalls as i64;
        out[167] = r.StubStartTriggerPlacementCalls as i64;
        out[168] = r.StubStopTriggerPlacementCalls as i64;
        out[169] = r.StubPlaceTriggerCalls as i64;
        out[170] = r.StubStartBaseBuildingCalls as i64;
        out[171] = r.StubCancelBaseBuildingCalls as i64;
        out[172] = r.StubBuildBaseToCalls as i64;
        out[173] = r.LastBuildBasePercent as i64;
        out[174] = r.StubNewScenarioCalls as i64;
        out[175] = r.NewScenarioResult as i64;
        out[176] = r.StubLoadScenarioCalls as i64;
        out[177] = r.LoadScenarioResult as i64;
        out[178] = r.StubSaveScenarioCalls as i64;
        out[179] = r.SaveScenarioResult as i64;
        out[180] = r.StubSizeMapCalls as i64;
        out[181] = r.SizeMapResult as i64;
        out[182] = r.LastSizeMapX as i64;
        out[183] = r.LastSizeMapY as i64;
        out[184] = r.LastSizeMapW as i64;
        out[185] = r.LastSizeMapH as i64;
        out[186] = r.StubScenarioDialogCalls as i64;
        out[187] = r.ScenarioDialogResult as i64;
        out[188] = r.StubHandleTriggersCalls as i64;
        out[189] = r.StubSelectTriggerCalls as i64;
        out[190] = r.SelectTriggerResult as i64;
        out[191] = r.StubEditTriggerCalls as i64;
        out[192] = r.EditTriggerResult as i64;
        out[193] = r.StubImportTriggersCalls as i64;
        out[194] = r.ImportTriggersResult as i64;
        out[195] = r.StubImportTeamsCalls as i64;
        out[196] = r.ImportTeamsResult as i64;
        out[197] = r.StubHandleTeamsCalls as i64;
        out[198] = r.StubSelectTeamCalls as i64;
        out[199] = r.SelectTeamResult as i64;
        out[200] = r.StubEditTeamCalls as i64;
        out[201] = r.EditTeamResult as i64;
        out[202] = r.StubTeamMembersCalls as i64;
        out[203] = r.TeamMembersResult as i64;
        out[204] = r.LastTeamMembersHouse as i64;
        out[205] = r.StubDrawMemberCalls as i64;
        out[206] = r.StubBuildMissionListCalls as i64;
        out[207] = r.SelectCalls as i64;
        out[208] = r.LastSelectedIdx as i64;
        out[209] = r.UnselectCalls as i64;
        out[210] = r.LastUnselectedIdx as i64;
        out[211] = r.MarkCalls as i64;
        out[212] = r.LastMark as i64;
        out[213] = r.LastMarkIdx as i64;
        out[214] = r.CanEnterCalls as i64;
        out[215] = r.LastCanEnterCell as i64;
        out[216] = r.CanEnterResult as i64;
        out[217] = r.MoveCalls as i64;
        out[218] = r.LastMoveFacing as i64;
        out[219] = r.LastMoveIdx as i64;
        out[220] = r.ObjectDeleteCalls as i64;
        out[221] = r.LastDeletedIdx as i64;
        out[222] = r.OccupyCalls as i64;
        out[223] = r.LastOccupyCoord;
        out[224] = r.SpotFreeCalls as i64;
        out[225] = r.SpotFreeResult as i64;
        out[226] = r.ClosestCalls as i64;
        out[227] = r.ClosestResult;
        out[228] = r.ClickCellCalcCalls as i64;
        out[229] = r.ClickCellResult as i64;
        out[230] = r.CellObjectCalls as i64;
        out[231] = r.CellObjectResult as i64;
        out[232] = r.PixelCoordResult;
        out[233] = r.DefaultMouseCalls as i64;
        out[234] = r.LastDefaultMouse as i64;
        out[235] = r.OverrideMouseCalls as i64;
        out[236] = r.LastOverrideMouse as i64;
        out[237] = r.FlagRedrawCalls as i64;
        out[238] = r.FlagCellCalls as i64;
        out[239] = r.LastFlagCell as i64;
        out[240] = r.HidClearCalls as i64;
        out[241] = r.FillRectCalls as i64;
        out[242] = r.LastFillX1 as i64;
        out[243] = r.LastFillY1 as i64;
        out[244] = r.LastFillX2 as i64;
        out[245] = r.LastFillY2 as i64;
        out[246] = r.LastFillColor as i64;
        out[247] = r.FancyCalls as i64;
        out[248] = r.LastFancyTextHash;
        out[249] = r.LastFancyX as i64;
        out[250] = r.LastFancyY as i64;
        out[251] = r.LastFancyBack as i64;
        out[252] = r.LastFancyFlags as i64;
        out[253] = r.LastFancyQuant;
        out[254] = r.HideMouseCalls as i64;
        out[255] = r.ShowMouseCalls as i64;
        out[256] = r.CallBackCalls as i64;
        out[257] = r.HouseAsPointerCalls as i64;
        out[258] = r.LastHouseArg as i64;
        out[259] = r.FlagAttachCalls as i64;
        out[260] = r.LastFlagAttachCell as i64;
        out[261] = r.FlagAttachUnit as i64;
        out[262] = r.FlagRemoveCalls as i64;
        out[263] = r.KeyboardDownCalls as i64;
        out[264] = r.KeyboardDownResult as i64;
        out[265] = r.TextStringCalls as i64;
        out[266] = r.LastTextStringId as i64;
        out[267] = r.MissionNameCalls as i64;
        out[268] = r.HouseCount as i64;
        out[269] = r.TickValue;
        out[270] = *generated::MapCellX_45_get() as i64;
        out[271] = *generated::MapCellY_46_get() as i64;
        out[272] = *generated::MapCellWidth_47_get() as i64;
        out[273] = *generated::MapCellHeight_48_get() as i64;
        out[274] = hash_cstr(generated::ScenarioName_44_get().as_ptr());
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEditTd::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEditTd));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_one_time(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).one_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_init_io(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).init_io()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_ai(ptr: *mut c_void, input: *mut i32, x: i32, y: i32) {
    (*(ptr as *mut MapEditTd)).ai(&mut *input, x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_draw_it(ptr: *mut c_void, forced: i32) {
    (*(ptr as *mut MapEditTd)).draw_it(forced != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_scroll_map(
    ptr: *mut c_void,
    facing: i32,
    distance: *mut i32,
    really: i32,
) -> i32 {
    (*(ptr as *mut MapEditTd)).scroll_map(facing, &mut *distance, really != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_read_ini(ptr: *mut c_void, buffer: *mut c_char) {
    (*(ptr as *mut MapEditTd)).read_ini(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_write_ini(ptr: *mut c_void, buffer: *mut c_char) {
    (*(ptr as *mut MapEditTd)).write_ini(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_detach(ptr: *mut c_void, obj: *mut c_void) {
    (*(ptr as *mut MapEditTd)).detach(obj as *mut ObjectClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_clear_list(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).clear_list()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_add_to_list(ptr: *mut c_void, obj: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditTd)).add_to_list(obj as *const ObjectTypeClass) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_main_menu(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).main_menu()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_ai_menu(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).ai_menu()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_mouse_moved(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditTd)).mouse_moved() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_verify_house(
    ptr: *mut c_void,
    house: i32,
    objtype: *mut c_void,
) -> i32 {
    (*(ptr as *mut MapEditTd)).verify_house(house as HousesType, objtype as *const ObjectTypeClass)
        as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_cycle_house(
    ptr: *mut c_void,
    cur: i32,
    objtype: *mut c_void,
) -> i32 {
    (*(ptr as *mut MapEditTd)).cycle_house(cur as HousesType, objtype as *const ObjectTypeClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_select_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditTd)).select_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_select_next(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).select_next()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_popup_controls(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).popup_controls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_grab_object(ptr: *mut c_void) {
    (*(ptr as *mut MapEditTd)).grab_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_move_grabbed_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditTd)).move_grabbed_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_change_house(ptr: *mut c_void, house: i32) -> i32 {
    (*(ptr as *mut MapEditTd)).change_house(house as HousesType) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_set_field(ptr: *mut c_void, field: i32, value: i64) {
    (*(ptr as *mut MapEditTd)).set_field(field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_set_pending_object(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditTd)).set_pending_object(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_set_grabbed_object(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditTd)).set_grabbed_object(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_set_cur_trigger(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditTd)).set_cur_trigger(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_set_waypoint(ptr: *mut c_void, idx: i32, cell: i32) {
    (*(ptr as *mut MapEditTd)).set_waypoint(idx, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_record_get() -> *mut MapeditTdStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_object_set(idx: i32, field: i32, value: i64) {
    object_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_type_set(idx: i32, field: i32, value: i64) {
    type_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_type_name_set(idx: i32, name: *const c_char) {
    type_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_cell_set(cell: i32, field: i32, value: i64) {
    cell_set(cell, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_cell_trigger_set(cell: i32, tidx: i32) {
    cell_trigger_set(cell, tidx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_house_set(idx: i32, field: i32, value: i64) {
    house_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_house_count_set(value: i32) {
    house_count_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_base_node_set(pos: i32, pooled_idx: i32, coord: i64) {
    base_node_set(pos, pooled_idx, coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_tick_set(value: i64) {
    tick_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_frame_set(value: i32) {
    frame_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_unknown_key_set(value: i32) {
    unknown_key_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_debug_set(which: i32, value: i32) {
    debug_set(which, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_scen_player_set(value: i32) {
    scen_player_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_scenario_init_set(value: i32) {
    scenario_init_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_do_menu_set(pos: i32, result: i32) {
    do_menu_set(pos, result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_message_box_set(result: i32) {
    message_box_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_ww_get_profile_set(result: i32) {
    ww_get_profile_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_keyboard_down_set(result: i32) {
    keyboard_down_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_click_cell_set(value: i32) {
    click_cell_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_cell_object_set(value: i32) {
    cell_object_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_pixel_coord_set(value: i64) {
    pixel_coord_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_spot_free_set(result: i32) {
    spot_free_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_closest_spot_set(value: i64) {
    closest_spot_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_can_enter_set(result: i32) {
    can_enter_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_list_index_set(value: i32) {
    list_index_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_map_cell_set(x: i32, y: i32, w: i32, h: i32) {
    map_cell_set(x, y, w, h)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_scenario_name_set(name: *const c_char) {
    scenario_name_set(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_result_set(which: i32, result: i32) {
    result_set(which, result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_current_object_set(idx: i32, count: i32) {
    current_object_set(idx, count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_pooled_ptr(idx: i32) -> *mut c_void {
    pooled_ptr(idx) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_type_ptr(idx: i32) -> *mut c_void {
    type_ptr(idx) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut MapEditTd)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedit_td_unused(_p: *mut c_void) {}
